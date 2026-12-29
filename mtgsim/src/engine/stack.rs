use crate::oracle::characteristics::{has_permanent_type, has_subtype};
use crate::engine::actions::{ActionContext, ZoneChangeAct};
use crate::engine::resolve::ResolutionContext;
use crate::events::cause::{EventCause, GameRule, GeneratedBy};
use crate::events::event::GameEvent;
use crate::state::battlefield::CastFacts;
use crate::state::game_state::{GameState, ResolvingObject, StackEntry};
use crate::types::replacement::EnterMods;
use crate::types::card_types::{EnchantmentType, Subtype};
use crate::types::ids::{ObjectId, ObjectOrPlayerId};
use crate::types::zones::Zone;
use crate::decision::provider::DecisionProvider;

impl GameState {
    /// Resolve the top entry on the stack (rule 608).
    ///
    /// Called when all players pass in succession and the stack is non-empty
    /// (rule 405.5 / 117.4).
    ///
    /// Steps:
    /// 1. Read the top ObjectId. It stays on the stack: CR 608.2 keeps a
    ///    resolving spell there for the whole of its resolution.
    /// 2. Take its StackEntry.
    /// 3. Re-validate targets (608.2b) — fizzle if all illegal.
    /// 4. Resolve the effect via resolve_effect_with_announced_targets().
    /// 5. Post-resolution: instant or sorcery to its owner's graveyard and the
    ///    ability removed (608.2n), permanent spell onto the battlefield
    ///    (608.3a/c) — through `change_zone` like anything else, which is also
    ///    what takes it off the stack `Vec`.
    /// 6. Emit `AbilityResolved` if it was an ability.
    pub fn resolve_top_of_stack(&mut self, dp: &dyn DecisionProvider) -> Result<(), String> {
        if self.stack.is_empty() {
            return Err("Cannot resolve: stack is empty".to_string());
        }

        // The top of the stack (last element = top, LIFO), read rather than
        // popped. CR 608.2 leaves it there until 608.2n or 608.3a moves it, so
        // the removal belongs to the zone change at the end of this function —
        // or, on the ability path, to the two explicit `retain`s below, since an
        // ability ceasing to exist is not a zone change.
        let object_id = *self.stack.last().unwrap();

        // Read before the `StackEntry` it lives on is taken; a finished spell
        // goes to its owner's graveyard regardless (CR 608.2n). **Two
        // controllers (CR 110.2b):** the effective one follows the instructions
        // (CR 608.2c); the *default*, the caster, is what `PermanentState.controller`
        // holds for Layer 2 to modify (`base_controller`). Writing the effective
        // one there double-counts a steal once its row stops (CR 800.4c).
        let effective_controller =
            crate::oracle::characteristics::get_effective_controller(self, object_id)
                .ok_or_else(|| format!("No controller for resolving object {}", object_id))?;

        let entry = self.take_stack_entry(object_id)
            .ok_or_else(|| format!("No StackEntry for object {}", object_id))?;

        // CR 110.2b's default. `StackEntry.controller` is written once at
        // CR 601.2a / 602.2a and never mutated — a control-changing effect on
        // the spell goes through the continuous-effects registry, not this
        // field — so it *is* "the player who put that spell onto the stack".
        let default_controller = entry.controller;

        // Carry CR 110.2b's default controller across the resolution: it lives
        // on the `StackEntry` taken above, and `init_zone_state` needs it after
        // that entry is gone. Cleared on every path out, including the error
        // ones — that is what `resolve_taken` exists to make single-sited.
        self.resolving = Some(ResolvingObject {
            id: object_id,
            default_controller,
            cast: entry.cast_from.map(|from| CastFacts {
                by: default_controller,
                from,
                mana_spent: entry.mana_spent,
            }),
            cost_choices: entry.cost_choices.clone(),
            x_value: entry.x_value,
            choices: crate::state::kept_choices::KeptChoices::NONE,
            announced: entry.announced.clone(),
            identity: entry.ability_ref,
            trigger: entry.trigger.clone(),
            began_at: self.events.next_seq(),
            #[cfg(debug_assertions)]
            binding_reads_noted: std::cell::Cell::default(),
        });
        // `resolving` is a layer-walk input (`compute::base_controller`'s
        // third arm), so both writes bump.
        self.bump_layer_epoch();
        let result = self.resolve_taken(object_id, entry, effective_controller, dp);
        self.resolving = None;
        self.bump_layer_epoch();
        // The window held the resolution's records for its own later
        // instructions to read; nothing reads them now.
        self.flush_window_unless_nested();
        result
    }

    /// The body of [`Self::resolve_top_of_stack`], after the `StackEntry` is taken.
    ///
    /// Split out only so that `resolving` has exactly one place to be cleared.
    fn resolve_taken(
        &mut self,
        object_id: crate::types::ids::ObjectId,
        entry: crate::state::game_state::StackEntry,
        controller: crate::types::ids::PlayerId,
        dp: &dyn DecisionProvider,
    ) -> Result<(), String> {
        // --- The intervening "if" (rule 608.2a) ---
        // First, ahead of 608.2b's target check: a triggered ability whose
        // clause is false "is removed from the stack and does nothing" — no
        // fizzle, no resolution, no `AbilityResolved`. "You" is the player who
        // controlled the source as it triggered (CR 109.5, 603.3a), whatever
        // has become of the source since, and the source and "it" are read as
        // they last existed once they have left (CR 113.7a, 608.2h).
        // CR 113.6b's statement is printed as the intervening "if" (Bridge from
        // Below's "if this card is in your graveyard"), so it is asked with it.
        if let Some(binding) = &entry.trigger {
            let source = entry.this_object();
            let left_its_stated_zone = binding
                .stated_zones
                .is_some_and(|zones| !self.objects.get(&source).is_some_and(|object| zones.contains(object.zone)));
            let condition_is_false = binding.def.intervening_if.as_ref().is_some_and(|condition| {
                let objects = self.condition_objects(entry.ability_ref.map(|identity| identity.source), Some(binding));
                !crate::engine::layers::condition::settled_holds(condition, self, source, Some(entry.controller), objects)
            });
            if left_its_stated_zone || condition_is_false {
                self.ability_leaves_the_stack(object_id);
                return Ok(());
            }
        }

        // --- Re-validate targets (rule 608.2b; 608.3b for a permanent spell) ---
        // Against what each instance recorded it was chosen against (an Aura's
        // enchant ability). **Once, as the spell begins to resolve** (608.2b):
        // Plague Spores destroying the creature does not make the land illegal
        // after. `None` is "doesn't resolve". "Another target" is other than the
        // text's "this": the spell, or the permanent with the ability (CR 113.7a).
        let this_object = entry.this_object();
        let named = self.condition_objects(entry.ability_ref.map(|identity| identity.source), entry.trigger.as_ref());
        let Some(surviving) = self.surviving_targets(&entry.announced, controller, this_object, named) else {
            // Every target of every instance is illegal — the spell or ability
            // doesn't resolve (CR 608.2b).
            self.handle_fizzle(object_id, &entry, controller, dp)?;
            return Ok(());
        };
        // An effect's own survivors are the resolution's targets; a modal
        // effect's go with each chosen mode.
        let (own, modes) = match surviving {
            crate::engine::announcement::SurvivingTargets::Targets(own) => (own, Vec::new()),
            crate::engine::announcement::SurvivingTargets::Modes(modes) => (crate::engine::targeting::ChosenTargets::NONE, modes),
        };

        // --- Resolve the effect (rule 608.2c-m) ---
        let ctx = ResolutionContext {
            source: object_id,
            ability_source: entry.ability_ref.map(|identity| identity.source),
            controller,
            // CR 113.3: a spell's instructions, or an activated or a triggered
            // ability's.
            generated_by: match (entry.is_spell, &entry.trigger) {
                (true, _) => GeneratedBy::Spell,
                (false, Some(_)) => GeneratedBy::TriggeredAbility,
                (false, None) => GeneratedBy::ActivatedAbility,
            },
            targets: own,
            // A resolving spell or ability replaced nothing, so CR 615.5's
            // "that much" has no answer here — see `ResolutionContext::replaced_event`.
            replaced_event: None,
            trigger: entry.trigger.clone(),
        };
        // CR 603.2h at resolution: an instance whose action its controller has
        // already taken this turn resolves and does nothing (Nykthos Paragon's
        // fourth ruling); otherwise it acts, and that takes the action.
        let action_gate = entry
            .trigger
            .as_ref()
            .filter(|binding| binding.def.limit == Some(crate::types::triggers::TriggerLimit::DoThisOnlyOnceEachTurn))
            .and(entry.ability_ref)
            .map(|identity| (identity, entry.controller));
        if action_gate.is_none_or(|key| !self.history.action_taken_this_turn.contains(&key)) {
            let answer =
                self.resolve_effect_with_announced_targets(&entry.effect, &entry.announced, &modes, &ctx, dp)?;
            #[cfg(debug_assertions)]
            if let (Some(binding), Some(resolving)) = (&entry.trigger, &self.resolving) {
                binding_reads_are_named(binding, resolving.binding_reads_noted.get(), object_id);
            }
            // CR 603.2h asks whether the action was *taken*: a declined "may"
            // leaves the gate open (Nykthos Paragon's first and third rulings).
            if let Some(key) = action_gate
                && answer == Some(crate::types::effects::CostAnswer::Does)
            {
                self.history.action_taken_this_turn.insert(key);
            }
        }

        // --- Post-resolution (rule 608.2n) ---
        // The zone change goes through the chokepoint like every other one;
        // `resolving` is what makes the object's presence on the stack expected
        // rather than a second removal. Not optional for v1 Commander: a commander
        // permanent spell resolves through here, and CR 903.9b has to be able to
        // offer the command zone instead. Each move is a rule's (CR 608.2n,
        // 608.3a, 608.3e), not the spell's effect: no keyword action, so `Put`.
        let rule = |rule| ActionContext::game_rule(dp, rule);
        if !self.objects.contains_key(&object_id) {
            // CR 800.4a — the resolving object left the game during its own
            // resolution, because its owner did (a spell that makes its own
            // controller lose in a multiplayer game). CR 608.2m keeps the
            // resolution whole and this is only its CR 608.2n tail: there is no
            // card left to put anywhere. The ability announcement below still
            // stands — the ability resolved.
        } else if entry.is_spell {
            self.get_object(object_id)?;
            let is_permanent_type = has_permanent_type(self, object_id);

            if is_permanent_type {
                // CR 608.3c, 303.4f: an Aura spell enters attached to its target.
                // The fizzle check (608.2b, 608.3b) at the top of this function
                // guarantees the target is still legal. An Aura spell targets
                // only what its enchant ability names (CR 303.4a), so its host
                // is the one instance its announcement holds.
                let attached_to = if has_subtype(self, object_id, &Subtype::Enchantment(EnchantmentType::Aura)) {
                    match entry.announced.targets().next().and_then(|inst| inst.as_resolved_targets().next()) {
                        Some(ObjectOrPlayerId::Object(host)) => Some(host),
                        _ => return Err(format!(
                            "Aura {object_id} resolved from stack with no Object target: the fizzle check should have caught it"
                        )),
                    }
                } else {
                    None
                };
                // CR 608.3a: enters under its CR 110.2b *default* controller, a
                // steal's Layer 2 row still applying on top (CR 400.7a). The
                // entry's performer announces it, and the attach with it.
                let controller = self.default_enter_controller(object_id)?;
                let enters = EnterMods { attached_to, ..EnterMods::NONE };
                let resolves = rule(GameRule::PermanentSpellResolves);
                self.propose_entry(object_id, Some(Zone::Stack), controller, Some(ZoneChangeAct::Put), enters, &resolves)?;
                // CR 608.3e — "if a permanent spell resolves but its controller
                // can't put it onto the battlefield, that player puts it into
                // its owner's graveyard." The entry was refused (CR 614.17d) or
                // dropped (CR 614.6) and the card is still on the stack; an
                // entry *substituted* by a zone change took it elsewhere and
                // needs nothing.
                if self.get_object(object_id)?.zone == Zone::Stack {
                    self.change_zone(object_id, Zone::Graveyard, ZoneChangeAct::Put, &rule(GameRule::PermanentSpellCantEnter))?;
                }
            } else if self.get_object(object_id)?.zone == Zone::Stack {
                // Instant/sorcery: to its owner's graveyard as the final part
                // of resolution (CR 608.2n) — if it is still on the stack.
                // CR 608.2m: a spell that left the stack while resolving
                // "will continue to resolve fully", and Stunning Reversal's
                // "Exile Stunning Reversal" is such a spell; the graveyard
                // trip is for a card that is still there to make it.
                self.change_zone(object_id, Zone::Graveyard, ZoneChangeAct::Put, &rule(GameRule::SpellResolves))?;
            }
        } else {
            // Ability: removed from the stack (CR 608.2n), with no
            // destination zone; every other exit from this function is a zone
            // change, and `move_object` does it for them.
            self.ability_leaves_the_stack(object_id);
        }

        // --- Emit event ---
        // A spell finishing resolution is already recorded: the `ZoneChange`
        // above, caused by CR 608.2n's or 608.3's rule, says where it went. An
        // ability leaves no zone change, so this is where it is announced —
        // durably, by what it *is* (CR 603.7h), because the ephemeral object
        // CR 608.2n just destroyed identifies nothing afterward.
        if let Some(identity) = entry.ability_ref {
            self.emit_event(
                GameEvent::AbilityResolved { identity, controller: entry.controller },
                EventCause::GameRule(GameRule::AbilityResolves),
            )?;
        }

        Ok(())
    }

    /// An ability leaving the stack, which takes it out of the game: an
    /// ability is no card and has no zone to go to (CR 113.7a, 608.2n). Off
    /// the stack, its entry taken if it still has one, and out of the store.
    /// Returns the entry, which a countering announces.
    pub(crate) fn ability_leaves_the_stack(&mut self, ability: ObjectId) -> Option<StackEntry> {
        let on_the_stack = self.stack.iter().position(|&id| id == ability);
        if let Some(at) = on_the_stack {
            self.stack.remove(at);
        }
        let entry = self.take_stack_entry(ability);
        self.remove_object(ability);
        entry
    }

    /// Handle a spell/ability that fizzles (all targets now illegal).
    ///
    /// The object is still on self.stack when this is called (CR 608.2). Spells
    /// go to their owner's graveyard, which is the zone change that removes them;
    /// abilities cease to exist and take themselves off the stack here.
    /// `controller` is the one read before its entry was taken.
    fn handle_fizzle(
        &mut self,
        object_id: crate::types::ids::ObjectId,
        entry: &crate::state::game_state::StackEntry,
        controller: crate::types::ids::PlayerId,
        dp: &dyn DecisionProvider,
    ) -> Result<(), String> {
        let spell = self.existence_for_record(object_id)?;
        if entry.is_spell {
            // CR 608.2b — it doesn't resolve, and this is a real zone change,
            // the rule's and no resolution's: the spell never resolved.
            self.change_zone(
                object_id,
                Zone::Graveyard,
                ZoneChangeAct::Put,
                &ActionContext::game_rule(dp, GameRule::TargetsIllegal),
            )?;
        } else {
            // Ability: no destination zone — the completed-ability arm's way
            // out of `resolve_taken`.
            self.ability_leaves_the_stack(object_id);
        }

        // An ability by its identity, as `resolve_taken` announces one: the
        // object just removed names nothing to a reader of the record.
        let fizzled = match entry.ability_ref {
            Some(identity) => GameEvent::AbilityFizzled { identity, controller },
            None => GameEvent::SpellFizzled { spell, controller },
        };
        self.emit_event(fizzled, EventCause::GameRule(GameRule::TargetsIllegal))?;

        Ok(())
    }
}

/// A triggered ability's resolution read only facts of its entry its def
/// names. CR 603.3b's and 603.7b's elisions treat two entries that agree on
/// what the def names as one game (`plans/elisions.md` §3), so a fact read
/// and not named is a premise of theirs broken; checked in debug builds, where
/// every test and debug game asks it.
#[cfg(debug_assertions)]
fn binding_reads_are_named(
    binding: &crate::types::triggers::TriggerBinding,
    read: crate::engine::triggers::binding_reads::TriggerBindingReads,
    resolving: crate::types::ids::ObjectId,
) {
    let named = binding.def.trigger_binding_reads();
    debug_assert!(
        named.contains(read),
        "{} resolved reading facts of its entry its def does not name (read {read:?}, named {named:?}): \
         `trigger_binding_reads` is missing a fact, and CR 603.3b's elision may order two entries that differ in it",
        resolving,
    );
}

#[cfg(test)]
mod tests {
    use crate::cards::authoring::spell_ability;
    use crate::cards::printings::{forest, mind_rot};
    use crate::test_support::{AtEachPrompt, place_on_battlefield, put_in_hand};
    use crate::decision::question::{Reask, Question, DecisionOption};
    use crate::engine::targeting::TargetInstance;
    use crate::types::replacement::EnterMods;
    use crate::types::ids::ObjectOrPlayerId;
    use crate::objects::card_data::CardDataBuilder;
    use crate::objects::object::GameObject;
    use crate::state::game_state::{GameState, StackEntry};
    use crate::types::card_types::CardType;
    use crate::types::effects::{AmountExpr, Effect, EffectPrimitive, EffectRecipient, PlayerSet, ObjectOrPlayerFilter, TargetCount};
    use crate::types::mana::{ManaCost, ManaSpent, ManaType};
    use crate::types::zones::Zone;
    use crate::test_support::{aura_enchanting_a_creature as make_aura, test_dp};
    use crate::cards::printings::lightning_bolt as make_bolt;

    fn make_recall() -> std::sync::Arc<crate::objects::card_data::CardData> {
        CardDataBuilder::new("Ancestral Recall")
            .card_type(CardType::Instant)
            .color(crate::types::colors::Color::Blue)
            .mana_cost(ManaCost::build(&[ManaType::Blue], 0))
            .ability(spell_ability(
                "",
                Effect::Instruction(
                    EffectPrimitive::DrawCards(AmountExpr::Fixed(3)),
                    EffectRecipient::Target(ObjectOrPlayerFilter::Player(PlayerSet::Everyone), TargetCount::Exactly(1)),
                ),
            ).with_id(crate::types::ids::new_ability_id()))
            .build()
    }

    /// Helper: put a spell directly on the stack with a StackEntry.
    fn put_spell_on_stack(
        game: &mut GameState,
        card_data: std::sync::Arc<crate::objects::card_data::CardData>,
        controller: usize,
        targets: Vec<ObjectOrPlayerId>,
    ) -> crate::types::ids::ObjectId {
        // ALLOW(printed, pre-layer zone): printed abilities, on the card being put on the stack --
        // the same exemption engine/cast.rs runs under.
        let effect = crate::objects::card_data::spell_effect(&card_data.abilities).unwrap();
        let recipient = card_data
            .spell_instances()
            .last()
            .cloned()
            .expect("the helper's cards all announce one instance");

        let obj = GameObject::new(card_data, controller, Zone::Stack);
        let id = game.add_object(obj);
        game.stack.push(id);
        let chosen_targets = vec![TargetInstance::from_announcement(game, recipient, &targets).unwrap()];
        game.stack_entries.insert(id, StackEntry {
            object_id: id,
            controller,
            announced: crate::engine::announcement::Announcement::Targets(chosen_targets),
            x_value: None,
            effect: std::sync::Arc::new(effect),
            is_spell: true,
            cost_choices: crate::state::battlefield::CostChoices::NONE,
            mana_spent: ManaSpent::NONE,
                    cast_from: Some(Zone::Hand),
                    ability_ref: None,
    trigger: None,
});
        id
    }

    #[test]
    fn test_resolve_bolt_targeting_player() {
        let mut game = GameState::new(2, 20);
        let bolt_id = put_spell_on_stack(
            &mut game,
            make_bolt(),
            0,
            vec![ObjectOrPlayerId::Player(1)],
        );

        game.resolve_top_of_stack(&test_dp()).unwrap();

        // Player 1 should have lost 3 life
        assert_eq!(game.players[1].life_total, 17);
        // Bolt should be in graveyard
        assert_eq!(game.get_object(bolt_id).unwrap().zone, Zone::Graveyard);
        assert!(game.players[0].graveyard.contains(&bolt_id));
        // Stack should be empty
        assert!(game.stack.is_empty());
        assert!(game.stack_entries.is_empty());
    }

    #[test]
    fn test_resolve_recall_draws_cards() {
        let mut game = GameState::new(2, 20);
        // Give player 0 some cards in library
        for _ in 0..5 {
            let card = CardDataBuilder::new("Dummy").build();
            let obj = GameObject::new(card, 0, Zone::Library);
            let id = game.add_object(obj);
            game.players[0].library.push(id);
        }

        let recall_id = put_spell_on_stack(
            &mut game,
            make_recall(),
            0,
            vec![ObjectOrPlayerId::Player(0)],
        );

        game.resolve_top_of_stack(&test_dp()).unwrap();

        // Player 0 should have drawn 3 cards
        assert_eq!(game.players[0].hand.len(), 3);
        assert_eq!(game.players[0].library.len(), 2);
        // Recall in graveyard
        assert_eq!(game.get_object(recall_id).unwrap().zone, Zone::Graveyard);
    }

    #[test]
    fn test_resolve_empty_stack_error() {
        let mut game = GameState::new(2, 20);
        assert!(game.resolve_top_of_stack(&test_dp()).is_err());
    }

    #[test]
    fn test_lifo_order() {
        let mut game = GameState::new(2, 20);
        // Give player 1 cards in library for Recall
        for _ in 0..5 {
            let card = CardDataBuilder::new("Dummy").build();
            let obj = GameObject::new(card, 1, Zone::Library);
            let id = game.add_object(obj);
            game.players[1].library.push(id);
        }

        // First on stack: Recall targeting player 1
        let _recall_id = put_spell_on_stack(
            &mut game,
            make_recall(),
            0,
            vec![ObjectOrPlayerId::Player(1)],
        );

        // Second on stack (top): Bolt targeting player 1
        let _bolt_id = put_spell_on_stack(
            &mut game,
            make_bolt(),
            0,
            vec![ObjectOrPlayerId::Player(1)],
        );

        // Resolve top — should be Bolt (LIFO)
        game.resolve_top_of_stack(&test_dp()).unwrap();
        assert_eq!(game.players[1].life_total, 17); // Bolt did 3
        assert_eq!(game.players[1].hand.len(), 0); // Recall hasn't resolved

        // Resolve next — should be Recall
        game.resolve_top_of_stack(&test_dp()).unwrap();
        assert_eq!(game.players[1].hand.len(), 3); // Recall drew 3
    }

    fn make_grizzly_bears() -> std::sync::Arc<crate::objects::card_data::CardData> {
        CardDataBuilder::new("Grizzly Bears")
            .card_type(CardType::Creature)
            .color(crate::types::colors::Color::Green)
            .mana_cost(ManaCost::build(&[ManaType::Green], 1))
            .power_toughness(2, 2)
            .build()
    }

    /// Helper: put a permanent spell on the stack (no targets, no spell ability effect).
    fn put_permanent_on_stack(
        game: &mut GameState,
        card_data: std::sync::Arc<crate::objects::card_data::CardData>,
        controller: usize,
    ) -> crate::types::ids::ObjectId {
        let obj = GameObject::new(card_data, controller, Zone::Stack);
        let id = game.add_object(obj);
        game.stack.push(id);
        game.stack_entries.insert(id, StackEntry {
            object_id: id,
            controller,
            announced: crate::engine::announcement::Announcement::NONE,
            x_value: None,
            effect: std::sync::Arc::new(Effect::Sequence(vec![])),
            is_spell: true,
            cost_choices: crate::state::battlefield::CostChoices::NONE,
            mana_spent: ManaSpent::NONE,
                    cast_from: Some(Zone::Hand),
                    ability_ref: None,
    trigger: None,
});
        id
    }

    #[test]
    fn test_creature_spell_resolves_to_battlefield() {
        let mut game = GameState::new(2, 20);
        let bears_id = put_permanent_on_stack(&mut game, make_grizzly_bears(), 0);

        game.resolve_top_of_stack(&test_dp()).unwrap();

        // Creature should be on the battlefield, not on the stack or in graveyard
        assert_eq!(game.get_object(bears_id).unwrap().zone, Zone::Battlefield);
        assert!(game.battlefield.contains_key(&bears_id));
        assert!(game.stack.is_empty());
        assert!(!game.players[0].graveyard.contains(&bears_id));

        // PermanentState should have correct state
        let entry = game.battlefield.get(&bears_id).unwrap();
        assert_eq!(entry.controller, 0);
        assert!(!entry.tapped);

        // P/T comes from CardData
        let obj = game.get_object(bears_id).unwrap();
        assert_eq!(obj.card_data.power, Some(2));
        assert_eq!(obj.card_data.toughness, Some(2));
    }

    #[test]
    fn test_creature_has_summoning_sickness_on_entry() {
        let mut game = GameState::new(2, 20);
        let bears_id = put_permanent_on_stack(&mut game, make_grizzly_bears(), 0);

        game.resolve_top_of_stack(&test_dp()).unwrap();

        // Creature entered on turn 1, turn_number is 1, so it has summoning sickness
        assert!(crate::oracle::characteristics::has_summoning_sickness(&game, bears_id));
    }

    #[test]
    fn test_permanent_spell_not_on_stack_after_resolution() {
        let mut game = GameState::new(2, 20);
        let bears_id = put_permanent_on_stack(&mut game, make_grizzly_bears(), 0);

        // Verify it's on the stack before resolution
        assert!(game.stack.contains(&bears_id));

        game.resolve_top_of_stack(&test_dp()).unwrap();

        // Stack should be completely empty — no re-push artifact
        assert!(game.stack.is_empty());
        assert!(game.stack_entries.is_empty());
    }

    /// Helper: put a permanent spell on the stack with a specific x_value.
    fn put_permanent_on_stack_with_x(
        game: &mut GameState,
        card_data: std::sync::Arc<crate::objects::card_data::CardData>,
        controller: usize,
        x_value: Option<u64>,
    ) -> crate::types::ids::ObjectId {
        let obj = GameObject::new(card_data, controller, Zone::Stack);
        let id = game.add_object(obj);
        game.stack.push(id);
        game.stack_entries.insert(id, StackEntry {
            object_id: id,
            controller,
            announced: crate::engine::announcement::Announcement::NONE,
            x_value,
            effect: std::sync::Arc::new(Effect::Sequence(vec![])),
            is_spell: true,
            cost_choices: crate::state::battlefield::CostChoices::NONE,
            mana_spent: ManaSpent::NONE,
                    cast_from: Some(Zone::Hand),
                    ability_ref: None,
    trigger: None,
});
        id
    }

    #[test]
    fn test_x_value_carried_to_permanent() {
        let mut game = GameState::new(2, 20);
        let card = CardDataBuilder::new("Hangarback Walker")
            .card_type(CardType::Creature)
            .power_toughness(0, 0)
            .build();
        let id = put_permanent_on_stack_with_x(&mut game, card, 0, Some(3));

        game.resolve_top_of_stack(&test_dp()).unwrap();

        let bf_entry = game.battlefield.get(&id).unwrap();
        assert_eq!(bf_entry.x_value, Some(3));
    }

    #[test]
    fn test_x_value_none_for_non_x_spell() {
        let mut game = GameState::new(2, 20);
        let bears_id = put_permanent_on_stack(&mut game, make_grizzly_bears(), 0);

        game.resolve_top_of_stack(&test_dp()).unwrap();

        let bf_entry = game.battlefield.get(&bears_id).unwrap();
        assert_eq!(bf_entry.x_value, None);
    }

    /// Helper: put a permanent spell on the stack with chosen targets.
    fn put_permanent_on_stack_with_targets(
        game: &mut GameState,
        card_data: std::sync::Arc<crate::objects::card_data::CardData>,
        controller: usize,
        targets: Vec<ObjectOrPlayerId>,
    ) -> crate::types::ids::ObjectId {
        let recipient = card_data
            .spell_instances()
            .last()
            .cloned()
            .expect("the helper's cards all announce one instance");
        let obj = GameObject::new(card_data, controller, Zone::Stack);
        let id = game.add_object(obj);
        game.stack.push(id);
        let chosen_targets = vec![TargetInstance::from_announcement(game, recipient, &targets).unwrap()];
        game.stack_entries.insert(id, StackEntry {
            object_id: id,
            controller,
            announced: crate::engine::announcement::Announcement::Targets(chosen_targets),
            x_value: None,
            effect: std::sync::Arc::new(Effect::Sequence(vec![])),
            is_spell: true,
            cost_choices: crate::state::battlefield::CostChoices::NONE,
            mana_spent: ManaSpent::NONE,
                    cast_from: Some(Zone::Hand),
                    ability_ref: None,
    trigger: None,
});
        id
    }

    #[test]
    fn test_aura_attaches_to_target_on_resolve() {
        // Rule 303.4f: Aura spell resolves → attached_to set to target creature.
        let mut game = GameState::new(2, 20);

        // Put a creature on the battlefield
        let creature = GameObject::new(make_grizzly_bears(), 1, Zone::Battlefield);
        let creature_id = game.add_object(creature);
        place_on_battlefield(&mut game, creature_id, 1, &EnterMods::NONE);

        // Put Pacifism on the stack targeting the creature
        let aura_id = put_permanent_on_stack_with_targets(
            &mut game,
            make_aura(),
            0,
            vec![ObjectOrPlayerId::Object(creature_id)],
        );

        game.resolve_top_of_stack(&test_dp()).unwrap();

        // Aura should be on the battlefield
        assert_eq!(game.get_object(aura_id).unwrap().zone, Zone::Battlefield);
        assert!(game.battlefield.contains_key(&aura_id));

        // Aura should be attached to the creature
        let aura_entry = game.battlefield.get(&aura_id).unwrap();
        assert_eq!(aura_entry.attached_to, Some(creature_id));
    }

    #[test]
    fn test_aura_host_in_attached_by() {
        // Rule 303.4f: host's attached_by includes the Aura.
        let mut game = GameState::new(2, 20);

        let creature = GameObject::new(make_grizzly_bears(), 1, Zone::Battlefield);
        let creature_id = game.add_object(creature);
        place_on_battlefield(&mut game, creature_id, 1, &EnterMods::NONE);

        let aura_id = put_permanent_on_stack_with_targets(
            &mut game,
            make_aura(),
            0,
            vec![ObjectOrPlayerId::Object(creature_id)],
        );

        game.resolve_top_of_stack(&test_dp()).unwrap();

        // Host should have the Aura in its attached_by list
        let host_entry = game.battlefield.get(&creature_id).unwrap();
        assert!(host_entry.attached_by.contains(&aura_id));
    }

    /// CR 608.2n: a spell is on the stack until it finishes, so a question asked
    /// while it resolves reads what its entry said.
    #[test]
    fn a_resolving_spell_answers_as_its_entry_did() {
        let mut game = GameState::new(2, 20);
        let [one, other, _] = [(); 3].map(|()| put_in_hand(&mut game, forest(), 1));
        let rot = put_spell_on_stack(&mut game, mind_rot(), 0, vec![ObjectOrPlayerId::Player(1)]);
        game.stack_entries.get_mut(&rot).expect("just put there").x_value = Some(3);
        let answers = test_dp();
        answers.expect_picks(Question::Discard { source: None }, vec![DecisionOption::Object(one), DecisionOption::Object(other)]);
        let asked = std::cell::Cell::new(false);
        let seat = AtEachPrompt::new(answers, |game: &GameState, _: &Question, _: &Reask| {
            let facts = game.stack_object_facts(rot).expect("on the stack until it finishes");
            let targets: Vec<_> = facts.announced.targets().flat_map(TargetInstance::as_resolved_targets).collect();
            assert!(facts.is_spell);
            assert_eq!(facts.x_value, Some(3));
            assert_eq!(targets, [ObjectOrPlayerId::Player(1)]);
            asked.set(true);
        });

        game.resolve_top_of_stack(&seat).unwrap();

        assert!(asked.get(), "the discard asked while the spell resolved");
        assert_eq!(game.stack_object_facts(rot), None, "finished, it says nothing");
    }

    /// `GameState::resolving` licenses two things that are bugs anywhere else:
    /// a stack removal that finds nothing, and an entering permanent taking a
    /// controller other than its owner. Leaving it set past the resolution
    /// would extend that license to whatever the same object does next — a
    /// creature returned from the graveyard would enter under the dead spell's
    /// controller, and a genuinely missing stack object would go unreported.
    #[test]
    fn test_the_resolving_marker_does_not_outlive_the_resolution() {
        // (a) an ordinary resolution
        let mut game = GameState::new(2, 20);
        let bolt = put_spell_on_stack(&mut game, make_bolt(), 0, vec![ObjectOrPlayerId::Player(1)]);
        game.resolve_top_of_stack(&test_dp()).unwrap();
        assert_eq!(game.resolving, None, "cleared after the spell resolved");
        assert_eq!(game.get_object(bolt).unwrap().zone, Zone::Graveyard);

        // (b) a fizzle, which returns from the middle of the function
        let mut game = GameState::new(2, 20);
        let gone = GameObject::new(
            CardDataBuilder::new("Test Creature").card_type(CardType::Creature)
                .power_toughness(2, 2).build(),
            1,
            Zone::Battlefield,
        );
        let gone_id = game.add_object(gone);
        game.insert_battlefield_entity(
            gone_id,
            crate::state::battlefield::PermanentState::new(gone_id, 1, 1),
        );
        put_spell_on_stack(&mut game, make_bolt(), 0, vec![ObjectOrPlayerId::Object(gone_id)]);
        game.move_object(gone_id, Zone::Graveyard).unwrap();
        game.resolve_top_of_stack(&test_dp()).unwrap();
        assert_eq!(game.resolving, None, "cleared after the spell fizzled");

        // (c) an error out of the middle. An Aura whose stack entry names no
        // target reaches the battlefield and then fails, which is the shape a
        // bare `?` would leak through.
        let mut game = GameState::new(2, 20);
        let aura = GameObject::new(make_aura(), 0, Zone::Stack);
        let aura_id = game.add_object(aura);
        game.stack.push(aura_id);
        game.stack_entries.insert(aura_id, StackEntry {
            object_id: aura_id,
            controller: 0,
            announced: crate::engine::announcement::Announcement::NONE,
            x_value: None,
            effect: std::sync::Arc::new(Effect::Sequence(Vec::new())),
            is_spell: true,
            cost_choices: crate::state::battlefield::CostChoices::NONE,
            mana_spent: ManaSpent::NONE,
            cast_from: Some(Zone::Hand),
            ability_ref: None,
            trigger: None,
        });
        assert!(game.resolve_top_of_stack(&test_dp()).is_err());
        assert_eq!(game.resolving, None, "cleared even when resolution errors out");
    }

    #[test]
    fn test_fizzle_target_gone() {
        let mut game = GameState::new(2, 20);
        // Create a "creature" on the battlefield for player 1
        let creature_data = CardDataBuilder::new("Test Creature")
            .card_type(CardType::Creature)
            .power_toughness(2, 2)
            .build();
        let creature = GameObject::new(creature_data, 1, Zone::Battlefield);
        let creature_id = game.add_object(creature);
        game.insert_battlefield_entity(creature_id, crate::state::battlefield::PermanentState::new(creature_id, 1, 1));

        // Put Bolt on stack targeting the creature
        let bolt_id = put_spell_on_stack(
            &mut game,
            make_bolt(),
            0,
            vec![ObjectOrPlayerId::Object(creature_id)],
        );

        // Remove the creature from the battlefield before resolution (simulating it being destroyed)
        game.move_object(creature_id, Zone::Graveyard).unwrap();

        // Resolve — Bolt should fizzle
        game.resolve_top_of_stack(&test_dp()).unwrap();

        // Player 1's life should be unchanged (bolt didn't redirect to player)
        assert_eq!(game.players[1].life_total, 20);
        // Bolt should be in graveyard (fizzled spells go to graveyard)
        assert_eq!(game.get_object(bolt_id).unwrap().zone, Zone::Graveyard);
        assert!(game.stack.is_empty());
    }
}
