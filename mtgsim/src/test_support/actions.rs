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
use crate::types::zones::Zone;
use crate::decision::question::{DecisionContext, DecisionOption};
use crate::decision::provider::DecisionProvider;
use crate::engine::actions::{GameAction, ZoneChangeAct};
use super::test_ctx;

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
/// end of turn, through a copy row that names `target` (CR 707.2). The donor
/// is chosen by identity, and any prompt but that choice fails the test.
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
    // stack object (`copy-effects-architecture.md` §5.3).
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
pub fn add_row(game: &mut GameState, id: ObjectId, layer: Layer, modification: EffectModification) {
    let timestamp = game.allocate_timestamp();
    game.continuous_effects.add(continuous_effect_on(id, layer, timestamp, modification));
}

/// Deal `amount` damage to `victim`, which proposes CR 120.3a's contained loss.
pub fn bolt_player(game: &mut GameState, source: ObjectId, victim: PlayerId, amount: u64) {
    game.execute_action(
        GameAction::DealDamage {
            source,
            target: ObjectOrPlayerId::Player(victim),
            amount,
            is_combat: false,
            unpreventable: false,
            source_lki: None,
        },
        &test_ctx(),
    )
    .unwrap();
}

/// `creature` dies: put into its owner's graveyard from the battlefield (CR
/// 700.4).
pub fn dies(game: &mut GameState, creature: ObjectId) {
    game.change_zone(creature, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx()).unwrap();
}
