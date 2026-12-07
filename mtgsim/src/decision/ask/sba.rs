use crate::state::game_state::GameState;
use crate::types::ids::{ObjectId, PlayerId};
use crate::decision::question::{DecisionContext, DecisionKind, DecisionOption};
use crate::decision::provider::DecisionProvider;

use super::answer_checking::validate_pick_n;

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
    let ctx = DecisionContext::new(DecisionKind::LegendRule {
        legend_name: legend_name.to_string(),
    });
    let index = dp.pick_n(game, player, &ctx, &options, (1, 1));
    validate_pick_n(&index, &options, (1, 1), "choose_legend_to_keep", game, player, &ctx);
    legendaries[index[0]]
}
