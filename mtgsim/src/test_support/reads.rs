use crate::state::game_state::{GameState, PhaseType, StepType};
use crate::decision::question::{DecisionContext, DecisionKind};
use crate::types::ids::{PlayerId, ObjectId};
use crate::types::effects::{ModeIndex, CounterType};
use crate::types::replacement::Uses;
use crate::oracle::characteristics::{get_effective_power, get_effective_toughness};
use crate::types::zones::Zone;
use crate::events::event::GameEvent;
use crate::words::why::Why;

/// A state as `Debug` renders it, less the bookkeeping a faithful replay may
/// differ in, for a fork's replay check.
///
/// The bookkeeping is no part of the game: the diagnostics, which count the
/// work; the layer memo, which a resumed branch fills again; the event window,
/// which names its branch; and the trace, the dispatch audit and the decision
/// log. Blanked on a clone, so a field the state gains is compared with no edit
/// here.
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

pub fn life_total(game: &GameState, player: PlayerId) -> i64 {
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
pub fn damage_left_to_prevent(game: &GameState) -> Vec<u64> {
    game.replacement_effects
        .iter()
        .filter_map(|r| match r.def.uses {
            Uses::NextDamage(n) => Some(n),
            _ => None,
        })
        .collect()
}

pub fn damage_marked_on(game: &GameState, id: ObjectId) -> u32 {
    game.battlefield[&id].damage_marked
}

pub fn pending_trigger_count(game: &GameState) -> usize {
    game.pending_triggers.len()
}

/// The +1/+1 counters on `id`, and 0 once it has left the battlefield.
pub fn plus_one_counters(game: &GameState, id: ObjectId) -> u32 {
    counters(game, id, CounterType::PlusOnePlusOne)
}

/// The +1/+1 counters on each of `ids`, in order.
pub fn plus_one_counters_on_each(game: &GameState, ids: &[ObjectId]) -> Vec<u32> {
    ids.iter().map(|&id| plus_one_counters(game, id)).collect()
}

/// The counters of `kind` on `id`, and 0 once it has left the battlefield.
pub fn counters(game: &GameState, id: ObjectId, kind: CounterType) -> u32 {
    game.battlefield.get(&id).map_or(0, |entry| entry.counter_count(kind))
}

/// Whether the permanent `id` is tapped.
pub fn tapped(game: &GameState, id: ObjectId) -> bool {
    game.battlefield.get(&id).expect("on the battlefield").tapped
}

/// How many triggers `source` has waiting to be put on the stack.
pub fn pending_trigger_count_from(game: &GameState, source: ObjectId) -> usize {
    pending_triggers_from(game, source).count()
}

/// The controller of each trigger `source` has waiting, in the order they wait.
pub fn pending_trigger_controllers_from(game: &GameState, source: ObjectId) -> Vec<PlayerId> {
    pending_triggers_from(game, source).map(|p| p.controller).collect()
}

/// The triggers `source` has waiting, in the order they wait.
pub(super) fn pending_triggers_from(game: &GameState, source: ObjectId) -> impl Iterator<Item = &crate::types::triggers::PendingTrigger> {
    game.pending_triggers.iter().filter(move |p| p.origin.source() == source)
}

/// How many abilities `source` has triggered this game, off the recorded events.
pub fn triggered(game: &GameState, source: ObjectId) -> usize {
    game.recorded_events()
        .events()
        .filter(|event| matches!(event, GameEvent::AbilityTriggered { origin, .. } if origin.source() == source))
        .count()
}

pub fn power_toughness(game: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (get_effective_power(game, id), get_effective_toughness(game, id))
}

pub fn zone(game: &GameState, id: ObjectId) -> Zone {
    game.get_object(id).expect("no object has that id").zone
}

pub fn controller(game: &GameState, id: ObjectId) -> Option<PlayerId> {
    crate::oracle::characteristics::get_effective_controller(game, id)
}

/// The engine's reasoning in one section of a why explanation: every line
/// under the heading `heading`, as the line's text and the CR rule it cites
/// (`None`: it cites none).
///
/// A why explanation is the engine's written account of why something was or
/// wasn't offered, or why an event happened, which the dev GUI's why panel
/// shows. Panics when no section has that heading.
pub fn engine_reasoning_in_section(explanation: &Why, heading: &str) -> Vec<(String, Option<&'static str>)> {
    let section = explanation.sections.iter().find(|s| s.heading == heading);
    let section = section.unwrap_or_else(|| panic!("no section {heading:?} in {explanation:#?}"));
    section.lines.iter().map(|line| (line.text.clone(), line.rule)).collect()
}

/// Every token on the battlefield, in id order.
pub fn tokens(game: &GameState) -> Vec<ObjectId> {
    game.battlefield_ids()
        .into_iter()
        .filter(|id| game.objects.get(id).is_some_and(|o| o.is_token))
        .collect()
}

/// The names of the tokens on the battlefield, sorted.
pub fn token_names(game: &GameState) -> Vec<String> {
    let mut names: Vec<String> = tokens(game).into_iter().map(|id| game.objects[&id].card_data.name.clone()).collect();
    names.sort();
    names
}

/// Whether `Game::resume_turn_at_priority` can take the game over from the
/// prompt `context`.
///
/// Read off `GameState` alone, because that is the whole claim: a harness
/// that holds a clone and nothing else has to be able to tell.
/// `priority_player == active_player` is `consecutive_passes == 0` — a
/// player is asked at most once per round, in turn order from the active
/// player — and it holds for that player's re-asks too.
pub fn can_resume_turn_from(game: &GameState, context: &DecisionContext) -> bool {
    matches!(context.kind, DecisionKind::ChoosePriorityAction)
        && game.priority_player == game.active_player
        // CR 800.4j: with the active player gone the round starts elsewhere, so
        // `priority_player == active_player` stops meaning "no passes yet".
        && game.in_game(game.active_player)
        // CR 514.3a's re-loop is nested in `Game::run_turn`'s cleanup branch,
        // not in the step drainer.
        && !matches!(
            (game.phase.phase_type, game.phase.step),
            (PhaseType::Ending, Some(StepType::Cleanup))
        )
}
