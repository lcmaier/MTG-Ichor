use crate::state::game_state::GameState;
use crate::types::ids::{PlayerId, ObjectId};
use crate::types::effects::{ModeIndex, CounterType};
use crate::types::replacement::Uses;
use crate::oracle::characteristics::{get_effective_power, get_effective_toughness};
use crate::types::zones::Zone;

/// A state as `Debug` renders it, less the bookkeeping a faithful replay may
/// differ in, for a fork's replay check. The bookkeeping is no part of the
/// game: the diagnostics, which count the work; the layer memo, which a
/// resumed branch fills again; the event window, which names its branch; and
/// the trace, the dispatch audit and the decision log. Blanked on a clone, so
/// a field the state gains is compared with no edit here.
pub fn debug_without_bookkeeping(state: &GameState) -> String {
    let mut outcome = state.clone();
    outcome.diagnostics = crate::state::diagnostics::Diagnostics::default();
    outcome.layer_memo = crate::state::layer_memo::LayerMemo::default();
    outcome.events = crate::events::event::EventWindow::new();
    outcome.trace = None;
    outcome.dispatch_audit = None;
    outcome.decision_log = crate::state::decision_log::DecisionLogHandle::NONE;
    format!("{outcome:?}")
}

pub fn life(game: &GameState, player: PlayerId) -> i64 {
    game.players[player].life_total
}

/// How many cards are in `player`'s hand.
pub fn hand_size(game: &GameState, player: PlayerId) -> usize {
    game.players[player].hand.len()
}

/// The modes the stack object `id` announced, by printed place.
pub fn chosen_modes(game: &GameState, id: ObjectId) -> Vec<ModeIndex> {
    game.stack_entries[&id].announced.chosen_modes().collect()
}

/// Every row's CR 615.7 count, in registry order.
pub fn counts(game: &GameState) -> Vec<u64> {
    game.replacement_effects
        .iter()
        .filter_map(|r| match r.def.uses {
            Uses::NextDamage(n) => Some(n),
            _ => None,
        })
        .collect()
}

pub fn damage_on(game: &GameState, id: ObjectId) -> u32 {
    game.battlefield[&id].damage_marked
}

pub fn pending(game: &GameState) -> usize {
    game.pending_triggers.len()
}

pub fn plus_ones(game: &GameState, id: ObjectId) -> u32 {
    game.battlefield[&id].counter_count(CounterType::PlusOnePlusOne)
}

/// The triggers `source` has waiting to be put on the stack.
pub fn waiting_from(game: &GameState, source: ObjectId) -> usize {
    game.pending_triggers.iter().filter(|p| p.origin.source() == source).count()
}

pub fn pt(game: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (get_effective_power(game, id), get_effective_toughness(game, id))
}

pub fn zone(game: &GameState, id: ObjectId) -> Zone {
    game.get_object(id).unwrap().zone
}

pub fn controller(game: &GameState, id: ObjectId) -> Option<PlayerId> {
    crate::oracle::characteristics::get_effective_controller(game, id)
}

/// Every token on the battlefield, in timestamp order.
pub fn tokens(game: &GameState) -> Vec<ObjectId> {
    game.battlefield_ids()
        .into_iter()
        .filter(|id| game.objects.get(id).is_some_and(|o| o.is_token))
        .collect()
}
