use crate::state::game_state::GameState;
use crate::types::ids::{ObjectId, PlayerId};
use crate::decision::question::{DecisionContext, Question, DecisionOption};
use crate::decision::provider::DecisionProvider;

use super::answer_checking::pick_n_at_decision_boundary;

/// Choose which legendary permanent to keep (rule 704.5j legend rule).
pub fn ask_choose_legend_to_keep(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    legend_name: &str,
    legendaries: &[ObjectId],
) -> ObjectId {
    assert!(
        !legendaries.is_empty(),
        "ask_choose_legend_to_keep: no legendaries provided"
    );
    let options: Vec<DecisionOption> = legendaries
        .iter()
        .map(|id| DecisionOption::Object(*id))
        .collect();
    let ctx = DecisionContext::FirstAsk(Question::ChooseLegendToKeep {
        legend_name: legend_name.to_string(),
    });
    let index = pick_n_at_decision_boundary(dp, game, player, &ctx, &options, (1, 1));
    legendaries[index[0]]
}
