
use crate::decision::provider::DecisionProvider;
use crate::state::game_state::GameState;
use crate::types::effects::Effect;
use crate::types::ids::PlayerId;
use crate::engine::resolve::ResolutionContext;
use super::{fixture_object, put_in_hand};

/// Put every waiting trigger on the stack and resolve the stack, answering
/// every prompt with `dp`.
pub fn resolve_all(game: &mut GameState, dp: &dyn DecisionProvider) {
    game.perform_sba_and_triggers(dp).unwrap();
    while !game.stack.is_empty() {
        game.resolve_top_of_stack(dp).unwrap();
        game.perform_sba_and_triggers(dp).unwrap();
    }
}

/// Resolve an effect for `player`, the way a spell would. Puts one fixture
/// card into `player`'s hand as the source, which every `objects.len()`
/// assertion below counts.
pub fn resolve_for(game: &mut GameState, player: PlayerId, effect: &Effect, dp: &dyn DecisionProvider) {
    let source = put_in_hand(game, fixture_object(), player);
    let ctx = ResolutionContext::untargeted(source, player, crate::events::cause::GeneratedBy::Spell);
    game.resolve_effect(effect, &ctx, dp).expect("resolving");
}

/// Put every pending trigger on the stack.
pub fn place(game: &mut GameState, dp: &dyn DecisionProvider) {
    game.perform_sba_and_triggers(dp).expect("placing");
}

pub fn resolve_top(game: &mut GameState, dp: &dyn DecisionProvider) {
    game.resolve_top_of_stack(dp).expect("resolving");
}

/// One state-based check; reports whether it did anything (CR 704.3).
pub fn sba(game: &mut GameState, dp: &dyn DecisionProvider) -> bool {
    game.check_state_based_actions(dp).expect("checking state-based actions")
}
