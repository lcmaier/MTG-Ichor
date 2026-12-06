
use crate::events::event::GameEvent;
use crate::state::game_state::GameState;
use crate::types::ids::{PlayerId, ObjectId};
use crate::types::zones::Zone;
use crate::engine::actions::ZoneChangeAct;

/// How many cards each player has drawn, read off the event log rather than off
/// hand sizes: a hand can be filled by a tutor, and CR 121.5 is exactly the
/// difference this file keeps asserting.
pub fn drawn_by(game: &GameState, player: PlayerId) -> usize {
    game.recorded_events()
        .events()
        .filter(|e| matches!(e, GameEvent::CardDrawn { player_id, .. } if *player_id == player))
        .count()
}

/// Every `PermanentEnteredBattlefield` in the log, as `(object, controller)`.
///
/// Fixtures placed with `put_on_battlefield` announce themselves too, so a
/// test about one card filters by id — `entries_of`.
pub fn entries(game: &GameState) -> Vec<(ObjectId, usize)> {
    game.recorded_events()
        .events()
        .filter_map(|e| match e {
            GameEvent::PermanentEnteredBattlefield { object, controller } => {
                Some((object.id, *controller))
            }
            _ => None,
        })
        .collect()
}

/// Every zone change in the log, as `(object, from, to, cause)`.
pub fn zone_changes(game: &GameState) -> Vec<(ObjectId, Zone, Zone, ZoneChangeAct)> {
    game.recorded_events()
        .events()
        .filter_map(|e| match e {
            GameEvent::ZoneChange { departed, from, to, act, .. } => {
                Some((departed.object().id, *from, *to, *act))
            }
            _ => None,
        })
        .collect()
}

/// Every `LifeChanged` this game has recorded for `player`, as `(old, new)`.
pub fn life_changes(game: &GameState, player: PlayerId) -> Vec<(i64, i64)> {
    game.recorded_events()
        .events()
        .filter_map(|e| match e {
            GameEvent::LifeChanged { player_id, old, new, .. } if *player_id == player => {
                Some((*old, *new))
            }
            _ => None,
        })
        .collect()
}
