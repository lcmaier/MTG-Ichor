use crate::state::game_state::GameState;
use crate::types::ids::PlayerId;
use crate::decision::question::{DecisionContext, Question, DecisionOption, RejectionReason};
use crate::decision::provider::{DecisionProvider, PriorityAction};

use super::answer_checking::validate_pick_n;

/// Choose what to do when the player has priority.
///
/// The engine enumerates all legal actions and passes them as options, with
/// the action it just reversed when this is the same window asking again.
/// Returns the chosen `PriorityAction`.
pub fn ask_choose_priority_action(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    legal_actions: &[PriorityAction],
    rejection_reason: Option<RejectionReason>,
) -> PriorityAction {
    let options: Vec<DecisionOption> = legal_actions
        .iter()
        .map(|a| DecisionOption::Action(a.clone()))
        .collect();
    let ctx = DecisionContext::asked(Question::ChoosePriorityAction, rejection_reason);
    let index = dp.pick_n(game, player, &ctx, &options, (1, 1));
    validate_pick_n(&index, &options, (1, 1), game, player, &ctx);
    // The check above counted a decision; this counts the ones asked at
    // priority with a real choice. `Pass` is always offered
    // (`engine::priority`), so a longer list is a seat with something else to
    // do; `[Pass]` alone reaches here only for a seat that stops at every
    // priority point, and is no decision.
    if legal_actions.len() > 1 {
        game.diagnostics.record_priority_decision();
    }
    legal_actions[index[0]].clone()
}
