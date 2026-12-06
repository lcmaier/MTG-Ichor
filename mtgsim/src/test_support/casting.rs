use std::sync::Arc;
use crate::objects::card_data::CardData;
use crate::state::game_state::GameState;
use crate::types::ids::ObjectId;
use crate::types::mana::ManaType;
use crate::decision::provider::ScriptedDecisionProvider;
use super::put_in_hand;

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
