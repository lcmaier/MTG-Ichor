use crate::state::game_state::GameState;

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
