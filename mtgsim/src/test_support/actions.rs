// ---------------------------------------------------------------------------
// Continuous-effect rows
//
// These exist so that adding a field to `ContinuousEffect` breaks one function
// instead of thirty struct literals scattered across four test modules.
// ---------------------------------------------------------------------------

use crate::objects::object::GameObject;
use crate::state::game_state::GameState;
use crate::types::ids::{ObjectId, PlayerId, ObjectOrPlayerId};
use crate::engine::layers::types::{ObjectSet, ContinuousEffect, EffectId, EffectModification, EffectOrigin, Layer, Timestamp};
use crate::types::effects::Duration;
use crate::types::mana::ManaType;
use crate::types::zones::Zone;
use crate::decision::question::{DecisionContext, DecisionOption};
use crate::decision::provider::DecisionProvider;
use crate::engine::actions::{GameAction, ZoneChangeAct};
use super::{effect_ctx, put_in_graveyard, put_in_hand, resolve_for, test_ctx, test_dp};
use crate::state::replacement_effects::{RegisteredReplacementEffect, ReplacementEffectId};
use crate::types::replacement::ReplacementDef;
use crate::events::event::ResolutionStamp;
use crate::cards::printings::{act_of_treason, grizzly_bears};
use crate::engine::resolve::ResolutionContext;
use crate::engine::targeting::ChosenTargets;
use crate::events::cause::GeneratedBy;
use crate::types::effects::{AmountExpr, CounterType, Effect, EffectRecipient, Primitive, SelectionFilter, TargetCount};

/// One registry row applying to `id` alone, via [`ObjectSet::Fixed`].
///
/// The row is `EffectOrigin::Resolution` and `Duration::UntilEndOfTurn` — a pump-spell
/// shaped effect, not a static ability. Tests that need a static ability's origin (so the
/// CR 604.2 existence check has something to ask about) must build their own row.
pub fn continuous_effect_on(
    id: ObjectId,
    layer: Layer,
    timestamp: Timestamp,
    modification: EffectModification,
) -> ContinuousEffect {
    ContinuousEffect {
        id: EffectId::UNASSIGNED,
        source: id,
        origin: EffectOrigin::Resolution,
        layer,
        duration: Duration::UntilEndOfTurn,
        controller: 0,
        created_on_turn: 1,
        timestamp,
        affected_objects: ObjectSet::Fixed(vec![id]),
        modification,
    }
}

/// Cytoshape resolving under seat 0: `target` becomes a copy of `donor` until
/// end of turn, through a copy row that names `target` (CR 707.2).
///
/// The donor is chosen by identity, and any prompt but that choice fails the
/// test.
pub fn copy_onto(game: &mut GameState, target: ObjectId, donor: ObjectId) {
    struct PickById(ObjectId);
    impl DecisionProvider for PickById {
        fn pick_n(
            &self,
            _game: &GameState,
            _player: PlayerId,
            ctx: &DecisionContext,
            options: &[DecisionOption],
            _bounds: (usize, usize),
        ) -> Vec<usize> {
            assert!(
                matches!(ctx.kind, crate::decision::question::DecisionKind::ChooseCopySource { .. }),
                "unexpected prompt: {:?}",
                ctx.kind
            );
            let offered = options.iter().position(|o| matches!(o, DecisionOption::Object(id) if *id == self.0));
            vec![offered.unwrap_or_else(|| panic!("the donor was not offered"))]
        }
        fn pick_number(&self, _g: &GameState, _p: PlayerId, _c: &DecisionContext, min: u64, _max: u64) -> u64 {
            min
        }
        fn allocate(
            &self,
            _g: &GameState,
            _p: PlayerId,
            _c: &DecisionContext,
            total: u64,
            buckets: &[DecisionOption],
            _mins: &[u64],
            _maxs: Option<&[u64]>,
        ) -> Vec<u64> {
            let mut out = vec![0; buckets.len()];
            if let Some(first) = out.first_mut() {
                *first = total;
            }
            out
        }
        fn choose_ordering(&self, _g: &GameState, _p: PlayerId, _c: &DecisionContext, items: &[DecisionOption]) -> Vec<usize> {
            (0..items.len()).collect()
        }
    }
    let card = crate::cards::printings::cytoshape();
    // The spell itself off the battlefield: the resolution's source is the
    // stack object.
    let spell = game.add_object(GameObject::new(card.clone(), 0, Zone::Stack));
    let ctx = crate::engine::resolve::ResolutionContext {
        source: spell,
        ability_source: None,
        controller: 0,
        generated_by: crate::events::cause::GeneratedBy::Spell,
        targets: crate::engine::targeting::ChosenTargets::one(vec![crate::types::ids::ObjectOrPlayerId::Object(target)]),
        replaced_event: None,
        trigger: None,
    };
    game.resolve_effect(&card.abilities[0].effect, &ctx, &PickById(donor))
        .unwrap_or_else(|err| panic!("Cytoshape did not resolve: {err}"));
}

/// A row on `id` alone, registered as a resolution would: an animation, a
/// pump, a color change, none of them copiable.
pub fn add_continuous_effect(game: &mut GameState, id: ObjectId, layer: Layer, modification: EffectModification) {
    let timestamp = game.allocate_timestamp();
    game.continuous_effects.add(continuous_effect_on(id, layer, timestamp, modification));
}

/// `creature` is sacrificed: moved from the battlefield straight to its
/// owner's graveyard (CR 701.21a), with no effect resolving.
pub fn sacrifice_directly(game: &mut GameState, creature: ObjectId) {
    game.change_zone(creature, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx()).unwrap();
}

/// `source` deals `amount` combat damage to `target`, proposed straight to the
/// pipeline with no combat damage step around it.
pub fn deal_combat_damage_directly(game: &mut GameState, source: ObjectId, target: ObjectOrPlayerId, amount: u64) {
    game.execute_action(
        GameAction::DealDamage { source, target, amount, is_combat: true, unpreventable: false, source_lki: None },
        &test_ctx(),
    )
    .expect("the damage is dealt");
}

/// `source` deals `amount` noncombat damage to `target`, proposed straight to
/// the pipeline with no spell or ability resolving.
pub fn deal_noncombat_damage_directly(game: &mut GameState, source: ObjectId, target: ObjectOrPlayerId, amount: u64) {
    game.execute_action(
        GameAction::DealDamage { source, target, amount, is_combat: false, unpreventable: false, source_lki: None },
        &test_ctx(),
    )
    .expect("the damage is dealt");
}

/// `n` `counter` counters put on `object` by its owner.
pub fn add_counters(game: &mut GameState, object: ObjectId, counter: CounterType, n: u32) {
    let by = game.objects[&object].owner;
    game.execute_action(GameAction::AddCounters { subject: ObjectOrPlayerId::Object(object), counter, n, by }, &test_ctx())
        .expect("the counters are put on it");
}

/// The damage marked on `id` set to `damage`, written onto the permanent: no
/// event, so nothing replaces it or triggers on it.
pub fn set_damage_marked(game: &mut GameState, id: ObjectId, damage: u32) {
    game.battlefield.get_mut(&id).expect("on the battlefield").damage_marked = damage;
}

/// `player`'s mana pool emptied, then filled with exactly `pool`, written
/// onto the pool: no mana is added by an ability, so nothing triggers on it.
pub fn set_mana_pool(game: &mut GameState, player: PlayerId, pool: &[(ManaType, u64)]) {
    for t in [ManaType::White, ManaType::Blue, ManaType::Black, ManaType::Red, ManaType::Green, ManaType::Colorless] {
        let have = game.players[player].mana_pool.amount(t);
        if have > 0 {
            game.players[player].mana_pool.remove(t, have).unwrap();
        }
    }
    for &(t, n) in pool {
        game.players[player].mana_pool.add(t, n);
    }
}

/// Act of Treason resolving for `thief` at `victim`, with the triggers it
/// leaves still pending. The sorcery's card waits in `thief`'s graveyard,
/// where it is as it finishes resolving.
pub fn steal(game: &mut GameState, thief: PlayerId, victim: ObjectId) {
    let card = act_of_treason();
    let source = put_in_graveyard(game, card.clone(), thief);
    let ctx = ResolutionContext {
        source,
        ability_source: None,
        controller: thief,
        generated_by: GeneratedBy::Spell,
        targets: ChosenTargets::one(vec![ObjectOrPlayerId::Object(victim)]),
        replaced_event: None,
        trigger: None,
    };
    game.resolve_effect(&card.abilities[0].effect, &ctx, &test_dp()).expect("Act of Treason resolves");
}

/// [`steal`], then the state-based actions and the triggers it leaves put on
/// the stack, as before the next priority (CR 117.5).
pub fn steal_then_place_triggers(game: &mut GameState, thief: PlayerId, victim: ObjectId) {
    steal(game, thief, victim);
    game.perform_sba_and_triggers(&test_dp()).expect("the state-based actions and triggers after it");
}

/// Giant Growth's +`n`/+`n` until end of turn on `creature`, resolved for
/// player 0 with a Grizzly Bears in hand standing in as the spell.
pub fn pump(game: &mut GameState, creature: ObjectId, n: u64) {
    let giant_growth = Effect::Atom(
        Primitive::ModifyPowerToughness(AmountExpr::Fixed(n), AmountExpr::Fixed(n), Duration::UntilEndOfTurn),
        EffectRecipient::Target(SelectionFilter::Creature, TargetCount::Exactly(1)),
    );
    let source = put_in_hand(game, grizzly_bears(), 0);
    let ctx = ResolutionContext {
        source,
        ability_source: None,
        controller: 0,
        generated_by: GeneratedBy::Spell,
        targets: ChosenTargets::one(vec![ObjectOrPlayerId::Object(creature)]),
        replaced_event: None,
        trigger: None,
    };
    game.resolve_effect(&giant_growth, &ctx, &test_dp()).expect("the pump");
}

/// A replacement effect `def` registered the way a resolving spell's lasts
/// until end of turn: `source` the spell, `controller` its controller.
pub fn add_replacement_effect(game: &mut GameState, source: ObjectId, controller: PlayerId, def: ReplacementDef) {
    let turn = game.turn_number;
    game.replacement_effects.add(RegisteredReplacementEffect {
        id: ReplacementEffectId::UNASSIGNED,
        source,
        resolution: ResolutionStamp { source, controller },
        made_by_text: None,
        controller,
        generated_by: GeneratedBy::Spell,
        duration: Duration::UntilEndOfTurn,
        created_on_turn: turn,
        targets: Vec::new(),
        def,
    });
}

/// `object` destroyed, proposed straight to the pipeline as a spell's
/// instruction; the spell is an id no object has.
pub fn destroy_directly(game: &mut GameState, object: ObjectId) {
    let by = crate::types::ids::new_object_id();
    game.execute_action(GameAction::Destroy { object, cant_be_regenerated: false }, &effect_ctx(game, by))
        .expect("it is destroyed");
}

/// Every one of `objects` destroyed in one event, proposed straight to the
/// pipeline as `source`'s instruction; with no source, the spell is an id no
/// object has.
pub fn destroy_all_directly(game: &mut GameState, objects: &[ObjectId], source: Option<ObjectId>) {
    let by = source.unwrap_or_else(crate::types::ids::new_object_id);
    let batch = objects.iter().map(|&object| GameAction::Destroy { object, cant_be_regenerated: false }).collect();
    game.execute_actions(batch, &effect_ctx(game, by)).expect("they are destroyed");
}

/// "Destroy target creature" resolving for player 0 at `creature`.
pub fn destroy_by_resolving(game: &mut GameState, creature: ObjectId) {
    let destroy = Effect::Atom(
        Primitive::Destroy { cant_be_regenerated: false },
        EffectRecipient::Target(SelectionFilter::Creature, TargetCount::Exactly(1)),
    );
    resolve_for(game, 0, &destroy, vec![ObjectOrPlayerId::Object(creature)], &test_dp());
}
