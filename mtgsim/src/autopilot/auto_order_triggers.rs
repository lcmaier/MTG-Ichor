// AutoOrderTriggers — CR 603.3b's order taken for a person, in the order the
// prompt lists their triggers.
//
// `backlog.md` §2.22 row 8. The engine already declines to ask when every
// order leaves the same game (`trigger_order_cannot_change_outcome`); what
// reaches a seat is a real choice, and taking it for the person is a policy:
// the oldest source's trigger goes on the stack lowest, so the newest
// source's resolves first. The decorator sorts by the sources' timestamps
// itself; the prompt's own order is the engine's, id order within one event.
//
// A stopgap. It reads only when each source arrived, never what its trigger
// does, and a better order is a provider's to make, the person's or an
// agent's, out of what the prompt hands it.
//
// Human seats only, inside `FullControl`'s decorated stack, so full control is
// the toggle: off, the order is taken for the person; on, they are asked. An
// agent's seat never takes it, since ordering is a decision and the agent
// makes its own.

use crate::state::game_state::GameState;
use crate::types::ids::PlayerId;
use crate::decision::question::{DecisionContext, Question, DecisionOption};
use crate::decision::provider::{DecisionProvider, SeatPreferences};

/// Answers `D`'s seat's trigger order in the order it is offered, and passes
/// every other decision to `D`.
pub struct AutoOrderTriggers<D> {
    inner: D,
}

impl<D: DecisionProvider> AutoOrderTriggers<D> {
    pub fn new(inner: D) -> Self {
        AutoOrderTriggers { inner }
    }
}

impl<D: DecisionProvider> DecisionProvider for AutoOrderTriggers<D> {
    fn pick_n(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        options: &[DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        self.inner.pick_n(game, player, context, options, bounds)
    }

    fn pick_number(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        min: u64,
        max: u64,
    ) -> u64 {
        self.inner.pick_number(game, player, context, min, max)
    }

    fn allocate(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        total: u64,
        buckets: &[DecisionOption],
        per_bucket_mins: &[u64],
        per_bucket_maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        self.inner.allocate(game, player, context, total, buckets, per_bucket_mins, per_bucket_maxs)
    }

    fn choose_ordering(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        options_to_order: &[DecisionOption],
    ) -> Vec<usize> {
        if matches!(context.question(), Question::OrderTriggers { .. }) {
            return oldest_source_first(game, options_to_order);
        }
        self.inner.choose_ordering(game, player, context, options_to_order)
    }

    fn seat_preferences(&self, player: PlayerId) -> SeatPreferences {
        self.inner.seat_preferences(player)
    }
}

/// The triggers' positions, the oldest source's first: CR 613.7's timestamps
/// as they are now, so a source that has left counts as arriving where it
/// went. Stable, so one source's triggers keep the order offered.
fn oldest_source_first(game: &GameState, options_to_order: &[DecisionOption]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..options_to_order.len()).collect();
    order.sort_by_key(|&i| match &options_to_order[i] {
        DecisionOption::TriggerToOrder(trigger) => game.object_timestamp(trigger.source.id),
        _ => u64::MAX,
    });
    order
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::printings::grizzly_bears;
    use crate::engine::actions::ZoneChangeAct;
    use crate::test_support::{put_in_hand, setup_two_player_game, test_ctx};
    use crate::types::zones::Zone;
    use crate::decision::question::{TriggerToOrder, AbilityThatTriggered};
    use crate::types::ids::{new_object_id, ObjectId};
    use crate::types::triggers::TriggerTier;
    use crate::decision::provider::ScriptedDecisionProvider;
    use crate::autopilot::full_control::{FullControl, FullControlSwitch};

    fn three_triggers() -> Vec<DecisionOption> {
        (0..3).map(|_| DecisionOption::Object(new_object_id())).collect()
    }

    fn order_triggers() -> DecisionContext {
        DecisionContext::FirstAsk(Question::OrderTriggers { player: 0, trigger_tier: TriggerTier::First })
    }

    /// The person beneath is scripted with nothing, so a prompt that reached
    /// them would panic. Under full control it does reach them.
    #[test]
    fn the_trigger_order_is_taken_for_the_person_unless_full_control_is_on() {
        let game = setup_two_player_game();
        let triggers = three_triggers();
        let raw = ScriptedDecisionProvider::new();
        raw.expect_order(order_triggers().into_question(), triggers.iter().rev().cloned().collect());
        let switch = FullControlSwitch::default();
        let seat = FullControl::new(AutoOrderTriggers::new(ScriptedDecisionProvider::new()), raw, switch.clone());

        assert_eq!(seat.choose_ordering(&game, 0, &order_triggers(), &triggers), vec![0, 1, 2], "taken for them");
        switch.set(true);
        assert_eq!(seat.choose_ordering(&game, 0, &order_triggers(), &triggers), vec![2, 1, 0], "asked");
    }

    /// Two Bears made in one order and put onto the battlefield in the other:
    /// the prompt offers their triggers in id order, and the one that arrived
    /// first goes on the stack lowest, so the newer resolves first.
    #[test]
    fn the_oldest_sources_trigger_goes_on_the_stack_first() {
        let mut game = setup_two_player_game();
        let (made_first, made_second) = (put_in_hand(&mut game, grizzly_bears(), 0), put_in_hand(&mut game, grizzly_bears(), 0));
        for bears in [made_second, made_first] {
            game.change_zone(bears, Zone::Battlefield, ZoneChangeAct::Put, &test_ctx()).unwrap();
        }
        let trigger = |source: ObjectId| {
            let source = game.object_ref(source).expect("on the battlefield");
            DecisionOption::TriggerToOrder(TriggerToOrder { source, ability: AbilityThatTriggered::Delayed { objects_referred_to: Vec::new() }, triggered_by: Vec::new() })
        };
        let offered = [trigger(made_first), trigger(made_second)];
        let seat = AutoOrderTriggers::new(ScriptedDecisionProvider::new());

        assert_eq!(seat.choose_ordering(&game, 0, &order_triggers(), &offered), vec![1, 0], "the second made entered first");
    }

    /// The order of cards scried to the bottom is an ordering too, and the
    /// person makes it.
    #[test]
    fn every_other_prompt_reaches_the_person() {
        let game = setup_two_player_game();
        let person = ScriptedDecisionProvider::new();
        let scry_order = DecisionContext::FirstAsk(Question::OrderLibraryCards { source: None, to_bottom: true });
        let cards = [DecisionOption::Object(new_object_id()), DecisionOption::Object(new_object_id())];
        person.expect_order(scry_order.question().clone(), vec![cards[1].clone(), cards[0].clone()]);
        let seat = AutoOrderTriggers::new(person);

        assert_eq!(seat.choose_ordering(&game, 0, &scry_order, &cards), vec![1, 0]);
    }
}
