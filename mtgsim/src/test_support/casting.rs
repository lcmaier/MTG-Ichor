use std::sync::Arc;
use crate::objects::card_data::{AbilityType, CardData};
use crate::state::game_state::GameState;
use crate::types::ids::{ObjectId, PlayerId};
use crate::types::mana::{ManaCost, ManaType};
use crate::decision::provider::{PriorityAction, ScriptedDecisionProvider, DecisionProvider};
use super::{put_in_hand, set_mana_pool, test_dp, controller};
use crate::decision::question::{DecisionKind, DecisionOption};
use crate::types::effects::EffectRecipient;
use crate::autopilot::mana_window_stop::ManaWindowStop;
use crate::cards::printings::{lightning_bolt, ray_of_command};
use crate::engine::priority::PriorityResult;
use crate::oracle::legality::candidate_priority_actions;

/// `card`, a [`blue_instant`], in player 0's hand and cast for {U} on
/// whichever turn it is; `casting_answers` answers what casting it asks.
pub fn cast_blue_instant(game: &mut GameState, card: Arc<CardData>, casting_answers: ScriptedDecisionProvider) -> ObjectId {
    let id = put_in_hand(game, card, 0);
    game.players[0].mana_pool.add(ManaType::Blue, 1);
    game.cast_spell(0, id, &crate::autopilot::mana_window_stop::ManaWindowStop::new(casting_answers)).expect("castable for {U}");
    id
}

/// `card` in player 0's hand, cast on whichever turn it is from a pool of
/// exactly `pool`, with nothing asked while casting it.
pub fn cast_paying(game: &mut GameState, card: Arc<CardData>, pool: &[(ManaType, u64)]) -> ObjectId {
    cast_paying_answering(game, card, pool, ScriptedDecisionProvider::new()).0
}

/// [`cast_paying`], with `answers` answering what casting it asks; hands
/// `answers` back so the test can see what was left unasked.
pub fn cast_paying_answering(
    game: &mut GameState,
    card: Arc<CardData>,
    pool: &[(ManaType, u64)],
    answers: ScriptedDecisionProvider,
) -> (ObjectId, ScriptedDecisionProvider) {
    let id = put_in_hand(game, card, 0);
    for (mana, amount) in pool {
        game.players[0].mana_pool.add(*mana, *amount);
    }
    let seat = ManaWindowStop::new(answers);
    game.cast_spell(0, id, &seat).expect("castable from exactly its cost");
    (id, seat.into_inner())
}

/// [`cast_paying`], then the spell resolves: the top of the stack, with
/// nothing put on the stack after it.
pub fn cast_paying_and_resolve(game: &mut GameState, card: Arc<CardData>, pool: &[(ManaType, u64)]) -> ObjectId {
    let id = cast_paying(game, card, pool);
    game.resolve_top_of_stack(&test_dp()).expect("it resolves");
    id
}

/// Activate `source`'s ability at `index` for `player` and resolve it.
pub fn activate_and_resolve(game: &mut GameState, player: PlayerId, source: ObjectId, index: usize) {
    game.activate_ability(player, source, index, &test_dp()).unwrap();
    game.resolve_top_of_stack(&test_dp()).unwrap();
}

/// Empty `player`'s pool, fill it with exactly `pool`, and cast `card` from
/// hand, `dp` answering what casting asks. A client's seat is a
/// [`ManaWindowStop`] around its provider.
pub fn cast_from_pool(
    game: &mut GameState,
    player: PlayerId,
    card: Arc<CardData>,
    pool: &[(ManaType, u64)],
    dp: &dyn DecisionProvider,
) -> Result<ObjectId, String> {
    let id = put_in_hand(game, card, player);
    set_mana_pool(game, player, pool);
    game.cast_spell(player, id, dp).map(|_| id)
}

/// `card` cast by `player` from exactly `pool`, each instance of "target"
/// answered with the next of `targets`.
pub fn cast_at(game: &mut GameState, player: PlayerId, card: Arc<CardData>, pool: &[(ManaType, u64)], targets: &[DecisionOption]) -> ObjectId {
    let aim = ScriptedDecisionProvider::new();
    for target in targets {
        aim.expect_choice(
            DecisionKind::SelectRecipients { recipient: EffectRecipient::Implicit, source: ObjectId::UNASSIGNED },
            vec![target.clone()],
        );
    }
    cast_from_pool(game, player, card, pool, &ManaWindowStop::new(aim)).expect("castable from exactly its cost")
}

/// `player` activates `source`'s first activated ability, its one instance of
/// "target" answered with `target`, under a [`ManaWindowStop`] as a shipped
/// client does.
pub fn activate_targeting(game: &mut GameState, player: PlayerId, source: ObjectId, target: ObjectId) -> Result<(), String> {
    let abilities = crate::oracle::characteristics::get_effective_abilities(game, source);
    let index = abilities.iter().position(|a| matches!(a.ability_type, AbilityType::Activated(_))).expect("an activated ability");
    let aim = ScriptedDecisionProvider::new();
    aim.expect_choice(
        DecisionKind::SelectRecipients { recipient: EffectRecipient::Implicit, source: ObjectId::UNASSIGNED },
        vec![DecisionOption::Object(target)],
    );
    game.activate_ability(player, source, index, &ManaWindowStop::new(aim))
}

/// Lightning Bolt cast by `player` at `target`, from exactly {R}.
pub fn bolt_at(game: &mut GameState, player: PlayerId, target: ObjectId) -> ObjectId {
    cast_at(game, player, lightning_bolt(), &[(ManaType::Red, 1)], &[DecisionOption::Object(target)])
}

/// Player 0 casts Ray of Command at `creature` and it resolves, then
/// state-based actions and triggers as [`place_triggers`](super::place_triggers) does them.
///
/// `creature` is the one creature an opponent controls, so nothing asks for
/// the target.
pub fn steal_with_ray_of_command(game: &mut GameState, creature: ObjectId) {
    cast_at(game, 0, ray_of_command(), &[(ManaType::Blue, 4)], &[]);
    game.resolve_top_of_stack(&test_dp()).unwrap();
    game.perform_sba_and_triggers(&test_dp()).unwrap();
    assert_eq!(controller(game, creature), Some(0));
}

/// `spell_id`, a spell in the active player's hand, cast through a priority
/// round and resolved through the next, `dp` scripted for both.
///
/// Its one target is forced, so nothing asks for it; `generic_split` answers
/// how its generic cost is paid, where that is asked.
pub fn cast_and_resolve_targeted_spell(
    game: &mut GameState,
    dp: &ScriptedDecisionProvider,
    spell_id: ObjectId,
    generic_split: Option<Vec<(DecisionOption, u64)>>,
) {
    dp.expect_choice(DecisionKind::ChoosePriorityAction, vec![DecisionOption::Action(PriorityAction::CastSpell(spell_id))]);
    if let Some(split) = generic_split {
        dp.expect_allocation(
            DecisionKind::ChooseManaToPayGeneric { paying_for: ObjectId::UNASSIGNED, mana_cost: ManaCost::zero() },
            split,
        );
    }
    let result = game.run_priority_round(dp).unwrap();
    assert_eq!(result, PriorityResult::ActionTaken);
    // Both pass → resolve. The caster is asked while another spell in hand is
    // castable; the opponent has `Pass` alone, which the engine takes.
    if candidate_priority_actions(game, game.active_player).len() > 1 {
        dp.expect_choice(DecisionKind::ChoosePriorityAction, vec![DecisionOption::Action(PriorityAction::Pass)]);
    }
    game.run_priority_round(dp).unwrap();
}
