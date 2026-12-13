use crate::state::game_state::GameState;
use crate::types::ids::{ObjectId, PlayerId};
use crate::decision::question::{DecisionContext, Question, DecisionOption};
use crate::decision::provider::DecisionProvider;

use super::answer_checking::{choose_ordering_at_decision_boundary, pick_n_at_decision_boundary};

/// CR 603.3b — the order a player puts their simultaneously triggered
/// abilities of one tier onto the stack.
///
/// `triggers` are the entries, each by what it is, in trigger order, so the
/// permutation returned means the same thing in every process; the first
/// index goes on the stack lowest. Two or more only, and the elision that
/// keeps a same-outcome pair from reaching here is the placement's.
pub fn ask_order_triggers(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    triggers: Vec<crate::decision::question::TriggerToOrder>,
) -> Vec<usize> {
    debug_assert!(triggers.len() >= 2, "CR 603.3b: one trigger has no order to choose");
    let options: Vec<DecisionOption> = triggers.into_iter().map(DecisionOption::TriggerToOrder).collect();
    let ctx = DecisionContext::FirstAsk(Question::OrderTriggers);
    choose_ordering_at_decision_boundary(dp, game, player, &ctx, &options)
}

/// CR 603.7b — which of the events that happened at once causes a delayed
/// triggered ability with no stated duration to trigger.
///
/// `options` names each event, by its object or by its record's number;
/// `ability_source` is the delayed triggered ability's source. Returns the chosen event's place among
/// `options`.
///
/// **Only called with two or more events that give different games**: the
/// caller drops an event that agrees with another on everything the
/// ability reads, and does not ask over one.
pub fn ask_choose_which_simultaneous_event_triggers_delayed_ability(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    ability_source: ObjectId,
    options: &[DecisionOption],
) -> usize {
    assert!(
        options.len() >= 2,
        "ask_choose_which_simultaneous_event_triggers_delayed_ability: a choice needs two or more events; called with {}",
        options.len(),
    );
    let ctx = DecisionContext::FirstAsk(Question::ChooseWhichSimultaneousEventTriggersDelayedAbility { ability_source });
    let index = pick_n_at_decision_boundary(dp, game, chooser, &ctx, options, (1, 1));
    index[0]
}
