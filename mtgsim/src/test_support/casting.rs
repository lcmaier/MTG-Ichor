use std::sync::Arc;
use crate::objects::card_data::CardData;
use crate::state::game_state::GameState;
use crate::types::ids::{ObjectId, PlayerId};
use crate::types::mana::ManaType;
use crate::decision::provider::{ScriptedDecisionProvider, DecisionProvider};
use super::{put_in_hand, test_dp, controller};
use crate::decision::question::{DecisionKind, DecisionOption};
use crate::types::effects::EffectRecipient;
use crate::autopilot::mana_window_stop::ManaWindowStop;
use crate::cards::printings::ray_of_command;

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
    let id = put_in_hand(game, card, 0);
    for (mana, amount) in pool {
        game.players[0].mana_pool.add(*mana, *amount);
    }
    let seat = crate::autopilot::mana_window_stop::ManaWindowStop::new(ScriptedDecisionProvider::new());
    game.cast_spell(0, id, &seat).expect("castable from exactly its cost");
    id
}

/// Activate `source`'s first ability for `player` and resolve it.
pub fn activate_and_resolve(game: &mut GameState, player: PlayerId, source: ObjectId) {
    game.activate_ability(player, source, 0, &test_dp()).unwrap();
    game.resolve_top_of_stack(&test_dp()).unwrap();
}

/// Empty `player`'s pool, fill it with exactly `pool`, and cast `card` from
/// hand under `ManaWindowStop`, as a shipped client does.
pub fn cast_from_pool(
    game: &mut GameState,
    player: PlayerId,
    card: Arc<CardData>,
    pool: &[(ManaType, u64)],
    dp: &dyn DecisionProvider,
) -> Result<ObjectId, String> {
    let id = put_in_hand(game, card, player);
    for t in [ManaType::White, ManaType::Blue, ManaType::Black, ManaType::Red, ManaType::Green, ManaType::Colorless] {
        let have = game.players[player].mana_pool.amount(t);
        if have > 0 {
            game.players[player].mana_pool.remove(t, have).unwrap();
        }
    }
    for &(t, n) in pool {
        game.players[player].mana_pool.add(t, n);
    }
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
    let id = put_in_hand(game, card, player);
    for &(t, n) in pool {
        game.players[player].mana_pool.add(t, n);
    }
    game.cast_spell(player, id, &ManaWindowStop::new(aim)).expect("castable from exactly its cost");
    id
}

/// Ray of Command cast by player 0 at `creature`, the one creature an
/// opponent controls, so no prompt asks for it; resolved.
pub fn ray_at(game: &mut GameState, creature: ObjectId) {
    cast_at(game, 0, ray_of_command(), &[(ManaType::Blue, 4)], &[]);
    game.resolve_top_of_stack(&test_dp()).unwrap();
    game.perform_sba_and_triggers(&test_dp()).unwrap();
    assert_eq!(controller(game, creature), Some(0));
}
