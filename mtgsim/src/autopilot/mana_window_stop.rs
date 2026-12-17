// ManaWindowStop — the CR 605.3a stop, as a DecisionProvider decorator.
//
// CR 605.3a lets a player activate mana abilities "whenever they are casting a
// spell or activating an ability that requires a mana payment", with no "until
// it is paid", so the engine offers the window until the player declines
// (`cost-architecture.md` §3.11); declining once the cost is covered is a
// *payer's* policy, and this decorator's job.
//
// **Why it is a decorator a client chooses.** A human turning off auto-pay
// wants the window to keep offering — floating mana mid-cast is the feature
// CR 605.3a describes. An agent with no stop needs one:
// `RandomDecisionProvider`'s `AnyWillDo` arm never declines while a mana source is
// offered, so without this its only terminator is `WINDOW_ACTIVATION_CAP`.
//
// **Stack invariant: at most one decorator answers any one prompt.** Not one
// per `Question`: §2.18's tap solver will answer `ManaAbilityWindow` too, and
// coexists because the two *predicates* are disjoint — the stop answers only
// once the component is covered, the solver only while it is not. What the
// invariant buys is that composition commutes, so a client may list its
// middleware in any order; two decorators answering one prompt would make the
// outermost win and turn the stack into a sequence. The abstraction that
// eventually replaces this forwarding boilerplate should `debug_assert!` it,
// and must not be called `Layer` — that word is CR 613's here.

use crate::state::game_state::GameState;
use crate::types::ids::PlayerId;
use crate::decision::question::{Reask, Question, DecisionOption};
use crate::decision::provider::{DecisionProvider, ClientPreferences};

/// Declines CR 601.2g's mana-ability window once the locked mana component is
/// covered, and passes every other decision to `D`.
///
/// It does not *pick* an ability — the wrapped provider still chooses which
/// mana source to tap, which is what keeps a human's taps the human's. It answers
/// exactly one question: "keep going?"
pub struct ManaWindowStop<D> {
    inner: D,
}

impl<D: DecisionProvider> ManaWindowStop<D> {
    pub fn new(inner: D) -> Self {
        ManaWindowStop { inner }
    }

    /// The wrapped provider, for a caller that needs to inspect it.
    pub fn inner(&self) -> &D {
        &self.inner
    }

    /// The wrapped provider, given back.
    pub fn into_inner(self) -> D {
        self.inner
    }
}

impl<D: DecisionProvider> DecisionProvider for ManaWindowStop<D> {
    fn pick_n(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
        options: &[DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        // No symbols left in `mana_cost_beyond_pool` (the mana component less the pool)
        // is "this payment needs no more mana", and an empty pick declines. Not
        // `can_pay_costs` over the whole list: a mana ability pays only CR
        // 601.2h's mana, so an unpayable non-mana cost is none of its business.
        if let Question::ManaAbilityWindow { mana_cost_beyond_pool, .. } = question
            && mana_cost_beyond_pool.symbols.is_empty() {
            return Vec::new();
        }
        self.inner.pick_n(game, player, question, reask, options, bounds)
    }

    fn pick_number(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
        min: u64,
        max: u64,
    ) -> u64 {
        self.inner.pick_number(game, player, question, reask, min, max)
    }

    fn allocate(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
        total: u64,
        buckets: &[DecisionOption],
        per_bucket_mins: &[u64],
        per_bucket_maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        self.inner.allocate(game, player, question, reask, total, buckets, per_bucket_mins, per_bucket_maxs)
    }

    fn choose_ordering(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
        options_to_order: &[DecisionOption],
    ) -> Vec<usize> {
        self.inner.choose_ordering(game, player, question, reask, options_to_order)
    }

    fn client_preferences(&self, player: PlayerId) -> ClientPreferences {
        self.inner.client_preferences(player)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::setup_two_player_game;
    use crate::types::ids::new_object_id;
    use crate::types::mana::{ManaCost, ManaType};
    use crate::decision::provider::ScriptedDecisionProvider;
    use crate::decision::question::PriorityAction;

    fn window(remaining: ManaCost) -> Question {
        Question::ManaAbilityWindow {
            paying_for: new_object_id(),
            mana_cost_beyond_pool: remaining,
        }
    }

    fn one_option() -> Vec<DecisionOption> {
        vec![DecisionOption::PriorityAction(PriorityAction::ActivateAbility(
            new_object_id(),
            crate::types::ids::new_ability_id(),
        ))]
    }

    /// Nothing left owed: the decorator declines and the wrapped provider is
    /// never asked. A `ScriptedDecisionProvider` with an empty queue panics on
    /// any call, so "never asked" is what not panicking means here.
    #[test]
    fn declines_a_covered_window_without_consulting_the_inner_provider() {
        let game = setup_two_player_game();
        let dp = ManaWindowStop::new(ScriptedDecisionProvider::new());
        let question = window(ManaCost::zero());
        assert!(dp.pick_n(&game, 0, &question, &Reask::No, &one_option(), (0, 1)).is_empty());
    }

    /// A pip still owed: the decorator has no opinion and the wrapped
    /// provider's answer comes back untouched.
    #[test]
    fn passes_an_uncovered_window_through() {
        let game = setup_two_player_game();
        let offered = one_option();
        let inner = ScriptedDecisionProvider::new();
        inner.expect_picks(
            Question::ManaAbilityWindow {
                paying_for: new_object_id(),
                mana_cost_beyond_pool: ManaCost::zero(),
            },
            offered.clone(),
        );
        let dp = ManaWindowStop::new(inner);
        let question = window(ManaCost::build(&[ManaType::Green], 0));
        assert_eq!(dp.pick_n(&game, 0, &question, &Reask::No, &offered, (0, 1)), vec![0]);
    }

    /// Generic still owed reads the same as a pip: `{1}` is one symbol.
    #[test]
    fn generic_still_owed_is_not_covered() {
        let game = setup_two_player_game();
        let offered = one_option();
        let inner = ScriptedDecisionProvider::new();
        inner.expect_picks(
            Question::ManaAbilityWindow {
                paying_for: new_object_id(),
                mana_cost_beyond_pool: ManaCost::zero(),
            },
            offered.clone(),
        );
        let dp = ManaWindowStop::new(inner);
        let question = window(ManaCost::build(&[], 1));
        assert_eq!(dp.pick_n(&game, 0, &question, &Reask::No, &offered, (0, 1)), vec![0]);
    }

    /// Every other kind passes through untouched — the decorator owns one
    /// `Question` and no more.
    #[test]
    fn a_prompt_that_is_not_the_window_is_the_inner_providers() {
        let game = setup_two_player_game();
        let offered = one_option();
        let inner = ScriptedDecisionProvider::new();
        inner.expect_picks(Question::ChoosePriorityAction, offered.clone());
        let dp = ManaWindowStop::new(inner);
        let question = Question::ChoosePriorityAction;
        assert_eq!(dp.pick_n(&game, 0, &question, &Reask::No, &offered, (0, 1)), vec![0]);
    }
}
