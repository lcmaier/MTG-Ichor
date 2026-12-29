//! Centralized zone transition logic.
//!
//! ALL object movement between zones goes through this module.
//! This is the single place where:
//! - Objects are removed from their old zone's collection
//! - Objects are added to their new zone's collection
//! - Zone-specific state is initialized or cleaned up
//!
//! This replaces v1's scattered `to_battlefield()`, `to_graveyard()`, etc. methods.

use crate::state::history_log::FIRST_TURN;
use crate::engine::actions::{ActionContext, ZoneChangeAct};
use crate::events::cause::SpecialAction;
use crate::events::event::GameEvent;
use crate::objects::object::GameObject;
use crate::state::game_state::{GameState, StepType};
use crate::types::history::TurnFact;
use crate::types::ids::{ObjectId, ObjectRef, PlayerId};
use crate::types::replacement::EventPattern;
use crate::types::zones::{DrawOrdinals, Zone};
use crate::decision::provider::DecisionProvider;

impl GameState {
    /// Move a game object from one zone to another.
    ///
    /// The fundamental zone transition; every higher-level operation (draw, play
    /// land, cast spell, destroy) ultimately calls this.
    ///
    /// **Do not call this directly from engine modules** — use
    /// [`GameState::change_zone`] or [`GameState::execute_action`] with
    /// [`GameAction::ZoneChange`], which route through the replacement-effects
    /// chokepoint (CR 614). `pub(crate)` so internal helpers (`draw_card`,
    /// `play_land`, the `GameAction::ZoneChange` arm itself, and unit tests)
    /// can still call it.
    ///
    /// **One documented class of exception, and it is permanent:**
    /// `// ALLOW(write, cast-rollback):` — `cast_spell`'s CR 601.2a move onto the stack and
    /// the rewind that undoes it. Neither is an event when it happens: the
    /// spell is not cast until 601.2i, and a cast that rewinds (CR 732.1) was
    /// never cast at all, so no object legally moved and nothing may observe
    /// it. Both directions move through here silently, and `cast_spell`
    /// announces the forward move at 601.2i, once it is an event. Neither may
    /// be routed through the chokepoint.
    ///
    /// **This function performs the move and announces nothing.** The
    /// `GameEvent::ZoneChange` is emitted by `GameState::announce_zone_change`,
    /// whose callers know the [`ZoneChangeAct`] and, for the two performer
    /// arms, capture the CR 603.10a LKI frame before the object stops being a
    /// permanent. That split is also what makes the `// ALLOW(write, cast-rollback):` tag
    /// true: a rewind really is unobservable, and so is the 601.2a move it undoes.
    pub(crate) fn move_object(&mut self, id: ObjectId, to: Zone) -> Result<(), String> {
        let from = {
            let obj = self.get_object(id)?;
            obj.zone
        };

        if from == to {
            return Ok(()); // no-op
        }

        let leaving = self.object_ref(id);
        // Clean up zone-specific state for the old zone (before removal,
        // so we can still read the departing entity's state)
        self.cleanup_zone_state(id, from);
        self.break_references_to(id, from, Some(to));

        self.remove_from_zone_collection(id, from)?;

        self.add_to_zone_collection(id, to)?;

        // No `init_zone_state`: entering is its own proposed event (CR 614.1c), so
        // `EnterBattlefield`'s performer, the only mover here, builds the entity on
        // its next statement, once the pipeline has decided what it enters as.

        // Update the object's zone field, and stamp *when* it moved.
        //
        // Here rather than in `perform_action` because this is the performer:
        // the epoch is a property of the move, and the CR 601.2 cast rollback
        // is a move too (it just is not an event). CR 704.6d reads the stamp;
        // CR 400.7 will read the same one.
        self.arrive_in_zone(id, to)?;

        // CR 400.7c — a prevention effect watching the permanent spell
        // watches the permanent it becomes.
        if from == Zone::Stack
            && to == Zone::Battlefield
            && let (Some(spell), Some(permanent)) = (leaving, self.object_ref(id))
        {
            self.replacement_effects.update_rows(
                |row| row.prevents_damage_from(spell),
                |row| {
                    if let EventPattern::DealDamage { source: Some(pattern), .. } = &mut row.def.pattern {
                        pattern.object = Some(permanent);
                    }
                },
            );
        }
        Ok(())
    }

    /// Take an object out of the game entirely (CR 800.4a's first sentence).
    ///
    /// The counterpart to [`Self::move_object`] for a destination that is not
    /// a zone: CR 400.11 lists the seven zones and outside the game is not one
    /// of them, so there is nothing to add the object to and no `to` to write.
    /// Everything else is the same performer — the departing zone's state is
    /// cleaned up while it can still be read, the zone's collection gives the
    /// object up, and the object store does.
    ///
    /// **Performs and announces nothing**, like `move_object`: the
    /// `GameEvent::LeftTheGame` is emitted by the `GameAction::PlayerLoses`
    /// arm, which is the only caller and knows whose departure this is.
    pub(crate) fn remove_from_game(&mut self, id: ObjectId) -> Result<(), String> {
        let from = self.get_object(id)?.zone;
        self.cleanup_zone_state(id, from);
        self.break_references_to(id, from, None);
        self.remove_from_zone_collection(id, from)?;
        // A spell or ability on the stack keeps its entry beside the object;
        // `remove_from_zone_collection` drops it for the stack arm, and a
        // card in any other zone never had one.
        self.remove_object(id);
        Ok(())
    }

    /// Put a token that has just been created into a zone that is not the
    /// battlefield — the `GameAction::CreateTokenIn` performer, and the
    /// counterpart to [`Self::move_object`] for an object that is in no
    /// collection yet.
    ///
    /// A token is created in the battlefield *zone* with no entity and in no
    /// collection until its entry is decided (`create_tokens`); one whose
    /// entry a replacement substituted is added to `zone`'s collection from
    /// there, its zone written and the zone-change epoch stamped — CR 704.5d's
    /// sweep orders by that stamp, and a token that never moved would carry
    /// the pregame 0. Loud about the battlefield, which is an entry with a
    /// performer of its own; about a non-token, which is never created
    /// anywhere; and about a token that is already somewhere.
    ///
    /// **Performs and announces nothing**, like `move_object`: the
    /// `CreateTokenIn` arm emits `TokenCreated`.
    pub(crate) fn put_token_into(&mut self, id: ObjectId, zone: Zone) -> Result<(), String> {
        if zone == Zone::Battlefield {
            return Err(format!(
                "creating token {} on the battlefield is an entry, not an appearance",
                id
            ));
        }
        let obj = self.get_object(id)?;
        if !obj.is_token {
            return Err(format!("{} is not a token and cannot be created in {:?}", id, zone));
        }
        if obj.zone != Zone::Battlefield || self.battlefield.contains_key(&id) {
            return Err(format!(
                "token {} is already in {:?}; only a token whose entry is being decided can \
                 be created elsewhere",
                id, obj.zone
            ));
        }
        self.add_to_zone_collection(id, zone)?;
        self.arrive_in_zone(id, zone)
    }

    /// File a newly created card in the zone its object names — a library at
    /// `Game::new`, or a hand, graveyard, stack or exile a test builds — and
    /// register what functions there (CR 113.6).
    ///
    /// The counterpart to [`Self::move_object`] for an object that has never
    /// been anywhere: `add_object` stamps it (CR 613.7d's "enters a zone"
    /// includes being created in one), the zone's collection takes it, and
    /// the same registration `arrive_in_zone` runs on a move runs here. A
    /// card that starts the game in a library with an ability that functions
    /// there — Darksteel Colossus's — is otherwise invisible to the gather
    /// until it first moves, and a mill from the opening library is exactly
    /// the event it must be found for.
    ///
    /// Not the battlefield, which is an entry with a performer of its own
    /// (`perform_entry`), or before the first turn
    /// [`Self::create_on_battlefield`]; loud about it, like [`Self::put_token_into`].
    /// A spell put on the stack this way still needs its `StackEntry`, which
    /// is the caller's. The command zone at setup — a commander before the
    /// first turn (CR 903.6) — is this door's next production caller.
    pub(crate) fn create_in_zone(&mut self, obj: GameObject) -> Result<ObjectId, String> {
        let zone = obj.zone;
        if zone == Zone::Battlefield {
            return Err(format!(
                "creating {} on the battlefield is an entry, not an appearance",
                obj.card_data.name
            ));
        }
        let (is_token, zone_change_epoch) = (obj.is_token, obj.zone_change_epoch);
        let id = self.add_object(obj);
        self.add_to_zone_collection(id, zone)?;
        self.register_off_the_battlefield(id, zone)?;
        // CR 704.5d reads a token off the battlefield however it got there; a
        // commander created in a zone was not put into it (CR 704.6d).
        if is_token {
            self.arrivals_since_last_sba_check.push(ObjectRef { id, zone_change_epoch });
            self.tokens_off_the_battlefield.push(ObjectRef { id, zone_change_epoch });
        }
        Ok(id)
    }

    /// CR 113.6 — a static ability that *functions* in the zone `id` has just
    /// appeared in registers its rows now (`layers-architecture.md` §13d
    /// decision 3); Wonder arriving in a graveyard is the card. Off the
    /// battlefield, whose entry registers through its own performer: CR 108.4
    /// gives a card there no controller, so its owner is who "you" means.
    fn register_off_the_battlefield(&mut self, id: ObjectId, zone: Zone) -> Result<(), String> {
        if zone != Zone::Battlefield {
            let owner = self.get_object(id)?.owner;
            self.register_static_effects(id, owner, zone, self.turn_number);
        }
        Ok(())
    }

    /// The battlefield's construction door: `obj` becomes a permanent under
    /// `controller`, entering with its intrinsic counters (CR 306.5b) through
    /// the entry performer's state half (`make_permanent`), and nothing is
    /// announced.
    ///
    /// [`Self::create_in_zone`]'s counterpart, which refuses the battlefield
    /// because during play an arrival is an entry. Before the first turn it
    /// is not: nothing has resolved, so no replacement exists to see one (CR
    /// 614.4), and no trigger is waiting to read it. So this refuses once a
    /// turn has begun, as `Game::setup` deals the opening hands in turn 0.
    /// `arrived_on` is the turn CR 302.6's clock starts from, which a
    /// scenario states.
    pub fn create_on_battlefield(
        &mut self,
        obj: GameObject,
        controller: PlayerId,
        arrived_on: u32,
    ) -> Result<ObjectId, String> {
        if self.turn_number != 0 {
            return Err(format!(
                "creating {} on the battlefield in turn {} is an entry, not construction",
                obj.card_data.name, self.turn_number
            ));
        }
        if obj.zone != Zone::Battlefield {
            return Err(format!("{} is created in {:?}, not on the battlefield", obj.card_data.name, obj.zone));
        }
        let id = self.add_object(obj);
        let mods = crate::engine::layers::intrinsic::intrinsic_entry_mods(self, id, controller);
        self.make_permanent(id, controller, &mods, arrived_on);
        Ok(id)
    }

    /// An object has arrived in `zone`: write the zone, stamp it, register
    /// whatever functions there, and bump the memo.
    ///
    /// **The one door, and there are exactly two callers** — [`Self::move_object`]
    /// for a zone change and [`Self::put_token_into`] for a token created
    /// somewhere other than the battlefield (CR 111.7). The battlefield has a
    /// third door of its own, `GameState::perform_entry`, because an
    /// entering permanent is not *in* play until the CR 614.1c pipeline has
    /// decided what it enters as — which is after both of these return.
    fn arrive_in_zone(&mut self, id: ObjectId, zone: Zone) -> Result<(), String> {
        let epoch = self.next_zone_change_epoch;
        self.next_zone_change_epoch += 1;
        // CR 613.7d stamps the object entering any zone, not only the
        // battlefield (CR 613.7a reads Wonder's in a graveyard). `ALLOW(write, cast-rollback):`
        // moves are stamped too: the card really is back in its owner's hand.
        let timestamp = self.allocate_timestamp();
        let obj = self.get_object_mut(id)?;
        obj.zone = zone;
        obj.zone_change_epoch = epoch;
        let token_off_the_battlefield = obj.is_token && zone != Zone::Battlefield;
        let state_based_check_reads =
            token_off_the_battlefield || (obj.is_commander && matches!(zone, Zone::Graveyard | Zone::Exile));
        if state_based_check_reads {
            self.arrivals_since_last_sba_check.push(ObjectRef { id, zone_change_epoch: epoch });
        }
        if token_off_the_battlefield {
            self.tokens_off_the_battlefield.push(ObjectRef { id, zone_change_epoch: epoch });
        }
        self.set_object_timestamp(id, timestamp);
        self.register_off_the_battlefield(id, zone)?;

        // Every collection touched by the caller and the zone written here are
        // layer-walk inputs; one bump after the last of them. The
        // `// ALLOW(write, cast-rollback):` moves come through here too, so a rewound cast
        // leaves the memo without having been an event.
        self.bump_layer_epoch();
        Ok(())
    }

    /// Draw a card: move top of library to hand.
    ///
    /// Returns `Ok(Some(id))` if a card was drawn, `Ok(None)` if the library
    /// was empty (the player is flagged for SBA 704.5b loss but the game
    /// continues — SBAs will handle the actual loss when checked).
    /// **This is the performer, not the entry point.** Callers propose a draw
    /// with `execute_action(GameAction::DrawCard { .. })` so CR 614.11 draw
    /// replacements see it; this runs after the pipeline has decided
    /// the draw happens.
    ///
    /// The empty-library case is deliberately handled *here* rather than at the
    /// proposal: CR 121.6a says a draw-replacement applies even when there are
    /// no cards to draw, so the proposal must still reach the pipeline. What
    /// does not happen is the draw itself — no `CardDrawn`, just the CR 704.5b
    /// flag.
    pub fn draw_card(
        &mut self,
        player_id: PlayerId,
        ctx: &ActionContext,
    ) -> Result<Option<ObjectId>, String> {
        let Some(card_id) = self.get_player(player_id)?.top_of_library(1).next() else {
            // Rule 704.5b: flag that this player attempted to draw from empty library.
            // The actual game loss happens when SBAs are next checked.
            let player_mut = self.get_player_mut(player_id)?;
            player_mut.has_drawn_from_empty_library = true;
            return Ok(None);
        };

        self.change_zone(card_id, Zone::Hand, ZoneChangeAct::Drawn, ctx)?;
        // CR 121.5 — the zone change alone cannot distinguish this from a tutor.
        // Named, not read off a batch: CR 103.5's opening hands draw outside one.
        self.emit_event(GameEvent::CardDrawn { player_id, card: self.existence_for_record(card_id)? }, ctx.cause)?;
        Ok(Some(card_id))
    }

    /// Where `player`'s next draw would fall, which a draw replacement asks of
    /// the draw it watches before it is performed: the history has counted
    /// every card drawn before it, each as its draw ended (CR 121.2).
    pub(crate) fn next_draw_ordinals(&self, player: PlayerId) -> DrawOrdinals {
        let (Some(history), now) = (self.history.players.get(player), self.turn_number) else {
            return DrawOrdinals::BEFORE_ANY_TURN;
        };
        if now < FIRST_TURN {
            return DrawOrdinals::BEFORE_ANY_TURN;
        }
        // Off the tally a counted draw's own place reads (`place_in_turn`).
        let drawn = self.history.count_in_turn(player, TurnFact::CardsDrawn, now);
        DrawOrdinals {
            in_turn: Some(drawn.saturating_add(1)),
            in_draw_step: self.in_own_draw_step(player).then(|| history.this_draw_step() + 1),
        }
    }

    /// Whether `player`'s own draw step is in progress (CR 504): a draw step is
    /// its active player's.
    pub(crate) fn in_own_draw_step(&self, player: PlayerId) -> bool {
        self.phase.step == Some(StepType::Draw) && self.active_player == player
    }

    /// Play a land from its owner's hand to the battlefield (special action,
    /// not a spell). Playing one from another zone, as Conduit of Worlds
    /// allows, is a permission, which `cant-effects-architecture.md` §4.3
    /// asks with the same query as a prohibition (`cant-cast-play-or-activate`).
    pub fn play_land(
        &mut self,
        player_id: PlayerId,
        card_id: ObjectId,
        dp: &dyn DecisionProvider,
    ) -> Result<(), String> {
        // The check the enumeration asks, so the two agree.
        crate::oracle::legality::can_play_land(self, player_id, card_id).map_err(|reason| reason.to_string())?;

        // Through the chokepoint: CR 305.1 makes playing a land a special action
        // that still puts a permanent onto the battlefield, so every ETB
        // replacement has to see it.
        let ctx = ActionContext::special_action(dp, player_id, SpecialAction::PlayLand);
        self.change_zone(card_id, Zone::Battlefield, ZoneChangeAct::PlayedAsLand, &ctx)?;

        let player = self.get_player_mut(player_id)?;
        player.lands_played_this_turn += 1;

        Ok(())
    }

    // --- Internal helpers ---

    /// CR 108.2b: a library, hand, graveyard, exile and command zone list cards,
    /// and what they count, draw and choose from is cards. A token there is found
    /// by `tokens_off_the_battlefield`.
    fn is_kept_off_the_card_lists(&self, id: ObjectId, zone: Zone) -> bool {
        !matches!(zone, Zone::Battlefield | Zone::Stack) && self.objects.get(&id).is_some_and(|object| object.is_token)
    }

    /// Remove an object ID from the zone's collection
    pub(crate) fn remove_from_zone_collection(&mut self, id: ObjectId, zone: Zone) -> Result<(), String> {
        if self.is_kept_off_the_card_lists(id, zone) {
            return Ok(());
        }
        match zone {
            Zone::Library => {
                let owner = self.get_object(id)?.owner;
                let player = self.get_player_mut(owner)?;
                if let Some(pos) = player.library.iter().position(|&x| x == id) {
                    player.library.remove(pos);
                    Ok(())
                } else {
                    Err(format!("Object {} not found in player {}'s library", id, owner))
                }
            }
            Zone::Hand => {
                let owner = self.get_object(id)?.owner;
                let player = self.get_player_mut(owner)?;
                if let Some(pos) = player.hand.iter().position(|&x| x == id) {
                    player.hand.remove(pos);
                    Ok(())
                } else {
                    Err(format!("Object {} not found in player {}'s hand", id, owner))
                }
            }
            Zone::Battlefield => {
                self.battlefield.remove(&id);
                Ok(())
            }
            Zone::Graveyard => {
                let owner = self.get_object(id)?.owner;
                let player = self.get_player_mut(owner)?;
                if let Some(pos) = player.graveyard.iter().position(|&x| x == id) {
                    player.graveyard.remove(pos);
                    Ok(())
                } else {
                    Err(format!("Object {} not found in player {}'s graveyard", id, owner))
                }
            }
            Zone::Stack => {
                let on_the_stack = self.stack.iter().position(|&x| x == id);
                if let Some(pos) = on_the_stack {
                    self.stack.remove(pos);
                    self.stack_entries.remove(&id);
                    Ok(())
                } else {
                    Err(format!("Object {} not found on stack", id))
                }
            }
            Zone::Exile => {
                if let Some(pos) = self.exile.iter().position(|&x| x == id) {
                    self.exile.remove(pos);
                    Ok(())
                } else {
                    Err(format!("Object {} not found in exile", id))
                }
            }
            Zone::Command => {
                if let Some(pos) = self.command.iter().position(|&x| x == id) {
                    self.command.remove(pos);
                    Ok(())
                } else {
                    Err(format!("Object {} not found in command zone", id))
                }
            }
        }
    }

    /// Add an object ID to the zone's collection.
    ///
    /// Per rule 400.3, objects moving to library, hand, or graveyard always go
    /// to their *owner's* zone, regardless of who controlled them. This is why
    /// we use `obj.owner` here, not the controller from `PermanentState`.
    fn add_to_zone_collection(&mut self, id: ObjectId, zone: Zone) -> Result<(), String> {
        if self.is_kept_off_the_card_lists(id, zone) {
            return Ok(());
        }
        let owner = self.get_object(id)?.owner;

        match zone {
            Zone::Library => {
                let player = self.get_player_mut(owner)?;
                player.library.push(id);
                Ok(())
            }
            Zone::Hand => {
                let player = self.get_player_mut(owner)?;
                player.hand.push(id);
                Ok(())
            }
            Zone::Battlefield => {
                // No collection to push onto: `GameState::battlefield` is keyed
                // by `ObjectId`, and its entry is created by the
                // `GameAction::EnterBattlefield` performer rather than here.
                Ok(())
            }
            Zone::Graveyard => {
                let player = self.get_player_mut(owner)?;
                player.graveyard.push(id);
                Ok(())
            }
            Zone::Stack => {
                self.stack.push(id);
                Ok(())
            }
            Zone::Exile => {
                self.exile.push(id);
                Ok(())
            }
            Zone::Command => {
                self.command.push(id);
                Ok(())
            }
        }
    }

    /// CR 400.7 — "an object that moves from one zone to another becomes a new
    /// object with no memory of, or relation to, its previous existence", so
    /// every effect that referred to `id` as it was stops referring to it.
    /// `to` is `None` for an object leaving the game (CR 800.4a).
    ///
    /// The registries' half of the rule; a target's is its epoch, compared at
    /// CR 608.2b, and an attachment's is `cleanup_zone_state`.
    /// The source's half — the rows its own static abilities generate — is
    /// `remove_rows_ending_with`, there too.
    ///
    /// Of CR 400.7's twelve exceptions, two keep a row any card can make
    /// today, both for a permanent spell becoming the permanent (400.7a,
    /// 400.7c): every continuous effect, since each changes characteristics
    /// or control, and a prevention effect watching damage from it, which
    /// names its source by identity and is re-pointed in `move_object`.
    /// Nothing else carries over, a restriction included. A card put onto the
    /// battlefield from anywhere else, as Reanimate puts one, was no spell
    /// and keeps nothing; the rest of its own effect finds it by id (400.7j).
    /// 400.7b and 400.7g–i keep a row across a static grant, a cast or a play
    /// that no card can make yet (`permission-architecture.md` §5); the whole
    /// list, and who owns each, is `copy-effects-architecture.md` §5.3.
    fn break_references_to(&mut self, id: ObjectId, from: Zone, to: Option<Zone>) {
        let spell_becomes_permanent = from == Zone::Stack && to == Some(Zone::Battlefield);
        if !spell_becomes_permanent {
            self.continuous_effects.remove_references_to(id);
        }
        self.replacement_effects.remove_references_to(id, |_| false);
        self.restrictions.remove_references_to(id, |_| false);
    }

    /// CR 611.2b, checked: no row a resolution made "for as long as" an
    /// object remains names one that has left the battlefield, and none "for
    /// as long as you control" it names one another player was announced to
    /// control. The departure sweep and the control sweep are what keep it.
    #[cfg(debug_assertions)]
    pub(crate) fn assert_no_row_outlives_its_object(&self) {
        use crate::engine::layers::types::EffectOrigin;
        use crate::types::effects::Duration;
        let outlives = |source: ObjectId, duration: Duration, controller: PlayerId| {
            duration.ends_with_its_source()
                && match self.battlefield.get(&source) {
                    None => true,
                    Some(entry) => {
                        duration.ends_with_control_of_its_source() && entry.announced_control.controller() != controller
                    }
                }
        };
        let continuous = self
            .continuous_effects
            .iter()
            .filter(|row| matches!(row.origin, EffectOrigin::Resolution))
            .map(|row| (row.source, row.duration, row.controller));
        let replacement = self.replacement_effects.iter().map(|row| (row.source, row.duration, row.controller));
        let restriction = self.restrictions.iter().map(|row| (row.source, row.duration, row.controller));
        for (source, duration, controller) in continuous.chain(replacement).chain(restriction) {
            assert!(
                !outlives(source, duration, controller),
                "a row lasting {duration:?} for player {controller} outlived {source}, the object it lasts as long as (CR 611.2b)"
            );
        }
    }

    /// Clean up zone-specific state when leaving a zone.
    ///
    /// Called BEFORE remove_from_zone_collection so we can still read
    /// the departing entity's state. The PermanentState itself is
    /// removed afterwards by remove_from_zone_collection.
    ///
    /// Two branches, and they retire different things — see the `else`.
    fn cleanup_zone_state(&mut self, id: ObjectId, zone: Zone) {
        if zone == Zone::Battlefield {
            // CR 611.3b and 611.2b — the rows that end with their source. A
            // resolution's "until end of turn" row names this permanent too
            // when its ability made it, and lasts as long as it said (611.2a).
            self.continuous_effects.remove_rows_ending_with(id);
            // The same rows in the other two registries: a resolution's "can't"
            // or replacement "for as long as" this remains. Any other duration
            // is the one the resolution stated (CR 611.2a), so a regeneration
            // shield outlives its source. The permanent also stops being a
            // gather and a restriction-sweep candidate (idempotent).
            self.replacement_effects.remove_rows_ending_with(id);
            self.restrictions.remove_rows_ending_with(id);
            self.replacement_ability_sources.remove(&id);
            // Its counters cease to exist as it leaves (CR 122.2).
            self.replacement_counter_holders.remove(&id);
            self.restriction_ability_sources.remove(&id);
            // And the cost-effect sweep's, for the same reason again.
            self.cost_modification_ability_sources.remove(&id);
            // And the count's (CR 603.2d). A multiplier that left in the
            // window is read off its departure's frame, never this set.
            self.trigger_multiplier_sources.remove(&id);
            // And the trigger dispatcher's. Its look-back conditions read the
            // CR 603.10a frame the record carries, never this set.
            self.trigger_sources.remove(&id);

            // CR 506.4 — "a permanent is removed from combat if it leaves the
            // battlefield", and both ends of each pairing go with it: an attacker
            // no longer lists a blocker that died, and a blocker no longer
            // blocks an attacker that did. The zone change announces it, its
            // frame keeping the attack.
            self.remove_from_combat(&[id]);

            // Collect attachment info before mutating
            let (attached_to, attached_by) = {
                if let Some(entry) = self.battlefield.get(&id) {
                    (entry.attached_to, entry.attached_by.clone())
                } else {
                    return;
                }
            };

            // Both ends of every link this permanent is in, through the one
            // writer that bumps the layer epoch. Its own attachments are left
            // on the battlefield unattached, for SBA 704.5m to find.
            if attached_to.is_some() {
                self.detach(id);
            }
            for attachment_id in attached_by {
                self.detach(attachment_id);
            }
        } else {
            // `move_object`'s registration leg undone, **narrower than the
            // battlefield branch on purpose**: only this object's static abilities'
            // rows, never a resolution's (`remove_by_source` would delete Giant
            // Growth's pump as the instant moves to the graveyard). Hygiene, not
            // correctness (CR 604.2's existence check would apply a stale row to
            // nothing): no dead rows pile up, and the summary's reach stays true.
            self.continuous_effects.remove_static_by_source(id);
            // The gather's zone-leg candidate set is per zone (CR 113.6): the object
            // stops being one here, and `arrive_in_zone` decides again where it lands.
            self.off_battlefield_replacement_ability_sources.remove(&id);
            self.off_battlefield_trigger_sources.remove(&id);
            self.newcomer_trigger_sources.remove(&id);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::place_on_battlefield;
    use crate::types::replacement::EnterMods;
    use crate::test_support::test_ctx;
    use crate::objects::object::GameObject;
    use crate::state::game_state::GameState;
    use crate::types::zones::Zone;
    use crate::test_support::{stock_libraries, test_dp};
    use crate::cards::printings::forest as make_forest;

    /// Put one card in player 0's library and return its id.
    fn game_with_one_card_library() -> (GameState, crate::types::ids::ObjectId) {
        let mut game = GameState::new(2, 20);
        game.record_events();
        let forest = GameObject::in_library(make_forest(), 0);
        let forest_id = game.add_object(forest);
        game.players[0].library.push(forest_id);
        (game, forest_id)
    }

    fn card_drawn_events(game: &GameState) -> Vec<crate::types::ids::ObjectId> {
        game.recorded_events().events().filter_map(|e| match e {
            crate::events::event::GameEvent::CardDrawn { card, .. } => Some(card.id),
            _ => None,
        }).collect()
    }

    /// A game before its first turn, as the scenario loader builds one, with
    /// `cards` put onto the battlefield through the construction door.
    fn constructed(cards: Vec<std::sync::Arc<crate::objects::card_data::CardData>>) -> (GameState, Vec<crate::types::ids::ObjectId>) {
        let mut game = GameState::new(2, 20);
        game.record_events();
        game.turn_number = 0;
        let ids = cards
            .into_iter()
            .map(|card| game.create_on_battlefield(GameObject::new(card, 0, Zone::Battlefield), 0, 0).unwrap())
            .collect();
        (game, ids)
    }

    #[test]
    fn the_construction_door_files_rows_and_counters_and_announces_nothing() {
        use crate::cards::{printings::glorious_anthem, printings::grizzly_bears, fixtures::loyalty_probe};
        use crate::types::effects::CounterKind;
        let (game, ids) = constructed(vec![glorious_anthem(), grizzly_bears(), loyalty_probe()]);
        assert_eq!(game.continuous_effects.len(), 1, "Glorious Anthem's row is filed");
        let bears = crate::oracle::characteristics::get_effective_power(&game, ids[1]);
        assert_eq!(bears, Some(3), "and applies to the Bears");
        assert_eq!(game.battlefield[&ids[2]].counter_count(CounterKind::Loyalty), 3, "CR 306.5b");
        assert_eq!(game.events.next_seq().0, 0, "no event was emitted");
        assert_eq!(game.recorded_events().events().count(), 0);
    }

    #[test]
    fn the_construction_door_is_shut_once_a_turn_has_begun() {
        let mut game = GameState::new(2, 20);
        let refused = game.create_on_battlefield(GameObject::new(make_forest(), 0, Zone::Battlefield), 0, 1);
        assert!(refused.unwrap_err().contains("is an entry"));
    }

    #[test]
    fn test_draw_emits_card_drawn_alongside_the_zone_change() {
        let (mut game, forest_id) = game_with_one_card_library();
        game.draw_card(0, &test_ctx()).unwrap();

        // Both, not either: CR 121.1 is a library→hand move, and CR 121.5 makes
        // "was it a draw" a separate, trigger-visible fact about that move.
        assert_eq!(card_drawn_events(&game), vec![forest_id]);
        let zone_changes = game.recorded_events().events().filter(|e| matches!(
            e, crate::events::event::GameEvent::ZoneChange { from: Zone::Library, to: Zone::Hand, .. }
        )).count();
        assert_eq!(zone_changes, 1);
    }

    // COVERS-PARTIAL: ATOM-121.5-001
    // The "no draw event emitted" half, at the performer. The whole atom, with its
    // trigger half and its empty library, is `phase_tr2b_integration_test.rs`'s.
    #[test]
    fn test_library_to_hand_without_drawing_is_not_a_draw() {
        let (mut game, forest_id) = game_with_one_card_library();

        // The same movement a draw makes, proposed as a plain zone change —
        // this is what Nadu, Winged Wisdom lowers to ("reveal the top card of
        // your library … otherwise, put it into your hand"), and what 857 cards
        // that move library→hand without the word "draw" lower to. CR 121.5:
        // the player has not drawn it.
        game.change_zone(
            forest_id,
            Zone::Hand,
            crate::engine::actions::ZoneChangeAct::Put,
            &test_ctx(),
        ).unwrap();

        assert_eq!(game.players[0].hand, vec![forest_id]);
        assert!(
            card_drawn_events(&game).is_empty(),
            "a library→hand move without the word \"draw\" is not a draw (CR 121.5)",
        );
    }

    #[test]
    fn test_draw_from_empty_library_emits_no_card_drawn() {
        let mut game = GameState::new(2, 20);
        game.record_events();
        assert!(game.players[0].library.is_empty());

        let drawn = game.draw_card(0, &test_ctx()).unwrap();

        // Nothing was drawn, so nothing is announced. CR 704.5b picks the
        // attempt up as a state-based action instead. (A *replacement* on the
        // draw would still have applied — CR 121.6a — which is why the empty
        // check lives in the performer and not at the proposal.)
        assert_eq!(drawn, None);
        assert!(card_drawn_events(&game).is_empty());
        assert!(game.players[0].has_drawn_from_empty_library);
    }

    #[test]
    fn test_draw_card() {
        let mut game = GameState::new(2, 20);

        // Put a forest in player 0's library
        let forest = GameObject::in_library(make_forest(), 0);
        let forest_id = game.add_object(forest);
        game.players[0].library.push(forest_id);

        // Draw it
        let drawn = game.draw_card(0, &test_ctx()).unwrap();
        assert_eq!(drawn, Some(forest_id));
        assert!(game.players[0].library.is_empty());
        assert_eq!(game.players[0].hand.len(), 1);
        assert_eq!(game.players[0].hand[0], forest_id);

        // Verify the object's zone was updated
        let obj = game.get_object(forest_id).unwrap();
        assert_eq!(obj.zone, Zone::Hand);
    }

    #[test]
    fn test_draw_from_empty_library() {
        let mut game = GameState::new(2, 20);
        let result = game.draw_card(0, &test_ctx()).unwrap();
        assert_eq!(result, None);
        assert!(game.players[0].has_drawn_from_empty_library);
    }

    #[test]
    fn test_play_land() {
        let mut game = GameState::new(2, 20);
        stock_libraries(&mut game, 5);

        // Advance to Precombat main phase (Untap -> Upkeep -> Draw -> Precombat)
        for _ in 0..3 {
            game.advance_turn(&test_dp()).unwrap();
        }
        assert_eq!(game.phase.phase_type, crate::state::game_state::PhaseType::Precombat);

        // Create a forest in hand
        let forest = GameObject::new(make_forest(), 0, Zone::Hand);
        let forest_id = game.add_object(forest);
        game.players[0].hand.push(forest_id);

        // Play it
        game.play_land(0, forest_id, &test_dp()).unwrap();

        assert!(game.players[0].hand.len() == 1); // drew 1 card during draw step
        assert!(game.battlefield.contains_key(&forest_id));
        assert_eq!(game.players[0].lands_played_this_turn, 1);

        let obj = game.get_object(forest_id).unwrap();
        assert_eq!(obj.zone, Zone::Battlefield);

        // Should not be able to play a second land
        let forest2 = GameObject::new(make_forest(), 0, Zone::Hand);
        let forest2_id = game.add_object(forest2);
        game.players[0].hand.push(forest2_id);

        let result = game.play_land(0, forest2_id, &test_dp());
        assert!(result.is_err());
    }

    #[test]
    fn test_play_land_wrong_phase() {
        let mut game = GameState::new(2, 20);
        stock_libraries(&mut game, 5);

        // Stay in Beginning phase (Untap step)
        let forest = GameObject::new(make_forest(), 0, Zone::Hand);
        let forest_id = game.add_object(forest);
        game.players[0].hand.push(forest_id);

        let result = game.play_land(0, forest_id, &test_dp());
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("main phase"));
    }

    #[test]
    fn test_play_land_wrong_player() {
        let mut game = GameState::new(2, 20);
        stock_libraries(&mut game, 5);

        // Advance to Precombat main (player 0 is active)
        for _ in 0..3 {
            game.advance_turn(&test_dp()).unwrap();
        }

        // Player 1 tries to play a land during player 0's turn
        let forest = GameObject::new(make_forest(), 1, Zone::Hand);
        let forest_id = game.add_object(forest);
        game.players[1].hand.push(forest_id);

        let result = game.play_land(1, forest_id, &test_dp());
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("active player"));
    }

    #[test]
    fn test_zone_transition_battlefield_to_graveyard() {
        let mut game = GameState::new(2, 20);

        // Create a forest on the battlefield
        let forest = GameObject::new(make_forest(), 0, Zone::Battlefield);
        let forest_id = game.add_object(forest);
        place_on_battlefield(&mut game, forest_id, 0, &EnterMods::NONE);

        // Move to graveyard
        game.move_object(forest_id, Zone::Graveyard).unwrap();

        assert!(!game.battlefield.contains_key(&forest_id));
        assert_eq!(game.players[0].graveyard.len(), 1);
        assert_eq!(game.get_object(forest_id).unwrap().zone, Zone::Graveyard);
    }

    #[test]
    fn test_zone_exit_detaches() {
        let mut game = GameState::new(2, 20);

        // Create a host creature on the battlefield
        let host = GameObject::new(make_forest(), 0, Zone::Battlefield);
        let host_id = game.add_object(host);
        place_on_battlefield(&mut game, host_id, 0, &EnterMods::NONE);

        // Create an "attachment" (e.g. Equipment) on the battlefield
        let equip = GameObject::new(make_forest(), 0, Zone::Battlefield);
        let equip_id = game.add_object(equip);
        place_on_battlefield(&mut game, equip_id, 0, &EnterMods::NONE);

        // Wire up attachment relationship
        game.attach(equip_id, host_id);

        // Verify setup
        assert_eq!(game.battlefield.get(&equip_id).unwrap().attached_to, Some(host_id));
        assert_eq!(game.battlefield.get(&host_id).unwrap().attached_by, vec![equip_id]);

        // Host leaves the battlefield — attachment's attached_to should be cleared
        game.move_object(host_id, Zone::Graveyard).unwrap();

        assert!(!game.battlefield.contains_key(&host_id));
        // Equipment stays on battlefield but is no longer attached
        let equip_entry = game.battlefield.get(&equip_id).unwrap();
        assert_eq!(equip_entry.attached_to, None);
    }

    #[test]
    fn test_zone_exit_attachment_leaves() {
        let mut game = GameState::new(2, 20);

        // Create a host creature on the battlefield
        let host = GameObject::new(make_forest(), 0, Zone::Battlefield);
        let host_id = game.add_object(host);
        place_on_battlefield(&mut game, host_id, 0, &EnterMods::NONE);

        // Create an attachment on the battlefield
        let aura = GameObject::new(make_forest(), 0, Zone::Battlefield);
        let aura_id = game.add_object(aura);
        place_on_battlefield(&mut game, aura_id, 0, &EnterMods::NONE);

        // Wire up attachment relationship
        game.attach(aura_id, host_id);

        // Attachment leaves the battlefield — host's attached_by should be updated
        game.move_object(aura_id, Zone::Graveyard).unwrap();

        assert!(!game.battlefield.contains_key(&aura_id));
        // Host stays, but no longer has anything attached
        let host_entry = game.battlefield.get(&host_id).unwrap();
        assert!(host_entry.attached_by.is_empty());
    }
}
