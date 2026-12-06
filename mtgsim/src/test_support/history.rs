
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

/// How many cards were drawn this game, by every player.
pub fn total_drawn(game: &GameState) -> usize {
    game.recorded_events()
        .events()
        .filter(|e| matches!(e, GameEvent::CardDrawn { .. }))
        .count()
}

/// Every permanent the log announces entering the battlefield, in order.
///
/// Fixtures placed with `put_on_battlefield` announce themselves too, so a
/// test about one card asks about its id.
pub fn entered_this_game(game: &GameState) -> Vec<ObjectId> {
    game.recorded_events()
        .events()
        .filter_map(|e| match e {
            GameEvent::PermanentEnteredBattlefield { object, .. } => Some(object.id),
            _ => None,
        })
        .collect()
}

/// The controller `id` entered the battlefield under, once for each entry
/// the log announces.
pub fn controllers_at_entry(game: &GameState, id: ObjectId) -> Vec<PlayerId> {
    game.recorded_events()
        .events()
        .filter_map(|e| match e {
            GameEvent::PermanentEnteredBattlefield { object, controller } if object.id == id => Some(*controller),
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

/// Every life change this game, as `(player, amount, source)`, the amount
/// negative for a loss.
pub fn life_changes_with_sources(game: &GameState) -> Vec<(PlayerId, i64, Option<ObjectId>)> {
    game.recorded_events()
        .records()
        .iter()
        .filter_map(|r| match r.event {
            GameEvent::LifeChanged { player_id, old, new, source, .. } => Some((player_id, new - old, source.map(|source| source.id))),
            _ => None,
        })
        .collect()
}

/// Every zone change recorded since `mark`, as `(object, from, to, cause)`.
/// A mark is `game.recorded_events().records().len()`, taken before the
/// action a test watches.
pub fn zone_changes_since(game: &GameState, mark: usize) -> Vec<(ObjectId, Zone, Zone, ZoneChangeAct)> {
    game.recorded_events()
        .records_from(mark)
        .iter()
        .filter_map(|r| match &r.event {
            GameEvent::ZoneChange { departed, from, to, act, .. } => Some((departed.object().id, *from, *to, *act)),
            _ => None,
        })
        .collect()
}

/// `id`'s zone changes since `mark`, as `(from, to, cause, whether it left
/// last known information)`.
pub fn moves_since(game: &GameState, mark: usize, id: ObjectId) -> Vec<(Zone, Zone, ZoneChangeAct, bool)> {
    game.recorded_events()
        .records_from(mark)
        .iter()
        .filter_map(|r| match &r.event {
            GameEvent::ZoneChange { departed, from, to, act, .. } if departed.object().id == id => {
                Some((*from, *to, *act, departed.lki().is_some()))
            }
            _ => None,
        })
        .collect()
}

/// The permanents that entered the battlefield since `mark`.
pub fn entered_since(game: &GameState, mark: usize) -> Vec<ObjectId> {
    game.recorded_events()
        .records_from(mark)
        .iter()
        .filter_map(|r| match &r.event {
            GameEvent::PermanentEnteredBattlefield { object, .. } => Some(object.id),
            _ => None,
        })
        .collect()
}
