use crate::state::game_state::GameState;
use crate::types::ids::{ObjectId, PlayerId};
use crate::engine::actions::ActionContext;
use crate::decision::question::{Question, Reask, DecisionOption};
use crate::decision::provider::{DecisionProvider, ScriptedDecisionProvider, ClientPreferences};

/// Calls `hook` with the board and the prompt at every prompt, then asks `D`:
/// the clone instruments' reading point, inside `ManaWindowStop` so it sees
/// what reaches the agent.
///
/// **Every prompt it sees is a decision** under a seat that does not stop at
/// every priority point (the random agent's): `decision::ask` answers a prompt
/// with one legal answer itself, and only such a seat is shown a `Pass`-only
/// priority prompt (`engine::priority`).
pub struct AtEachPrompt<D, F> {
    inner: D,
    hook: F,
}

impl<D, F: Fn(&GameState, &Question, &Reask)> AtEachPrompt<D, F> {
    pub fn new(inner: D, hook: F) -> Self {
        AtEachPrompt { inner, hook }
    }
}

impl<D: DecisionProvider, F: Fn(&GameState, &Question, &Reask)> DecisionProvider for AtEachPrompt<D, F> {
    fn pick_n(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        (self.hook)(game, question, reask);
        self.inner.pick_n(game, player, question, reask, options, bounds)
    }

    fn pick_number(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, min: u64, max: u64) -> u64 {
        (self.hook)(game, question, reask);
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
        (self.hook)(game, question, reask);
        self.inner.allocate(game, player, question, reask, total, buckets, per_bucket_mins, per_bucket_maxs)
    }

    fn choose_ordering(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options_to_order: &[DecisionOption]) -> Vec<usize> {
        (self.hook)(game, question, reask);
        self.inner.choose_ordering(game, player, question, reask, options_to_order)
    }

    fn client_preferences(&self, player: PlayerId) -> ClientPreferences {
        self.inner.client_preferences(player)
    }
}

/// A no-op decision provider for tests that never reach a choice point.
pub fn test_dp() -> ScriptedDecisionProvider {
    ScriptedDecisionProvider::new()
}

/// A no-op [`ActionContext`] for tests that never reach a replacement choice.
///
/// `ActionContext` borrows its `DecisionProvider`, so a helper that returns one
/// has to own the provider somewhere. This leaks a fresh
/// `ScriptedDecisionProvider` per call — a few dozen bytes each, in a test
/// binary, behind the `test-support` feature that release builds turn off.
///
/// **Fresh rather than shared, on purpose.** A single shared provider would let
/// one test's scripted expectations leak into the next test that borrowed it.
///
/// If your test needs to script a choice, do not use this: build
/// `ActionContext::new(&dp)` against a provider you own and can enqueue onto.
pub fn test_ctx() -> ActionContext<'static> {
    ActionContext::new(Box::leak(Box::new(ScriptedDecisionProvider::new())))
}

/// [`test_ctx`] with a spell's effect as the cause: `source` the spell, its
/// owner the controller.
///
/// What a test proposing a spell's own instruction names, so a pattern on "the
/// result of an effect" (CR 122.1c) or a source filter sees one.
pub fn effect_ctx(game: &GameState, source: ObjectId) -> ActionContext<'static> {
    let controller = game.objects.get(&source).map_or(0, |o| o.owner);
    let resolution = crate::engine::resolve::ResolutionContext::untargeted(
        source,
        controller,
        crate::events::cause::GeneratedBy::Spell,
    );
    ActionContext::resolving(Box::leak(Box::new(ScriptedDecisionProvider::new())), &resolution)
}

/// [`test_ctx`] with a state-based action as the cause.
pub fn state_based_ctx(action: crate::events::cause::StateBasedAction) -> ActionContext<'static> {
    ActionContext::state_based(Box::leak(Box::new(ScriptedDecisionProvider::new())), action)
}

/// A `DecisionProvider` that records the `Question` of every prompt and
/// answers each one with a nominated index.
///
/// **The complement of `ScriptedDecisionProvider`, not a replacement for it.**
/// A scripted provider with an empty queue panics on the first prompt, which is
/// the sharpest possible assertion that a path asks *nothing* — but it can
/// only say "none", never "exactly one, and it was this kind". Recording the
/// *kind* rather than a count is the part worth sharing: a test that asserts
/// "one prompt" passes just as well when the prompt was the wrong one.
///
/// **It never declines, and in a mana window that matters.** CR 605.3a's
/// window runs until the player declines, so a board with a spare untapped
/// source will be offered again after the cost is covered and this provider
/// will take it — including the activation's *own* source, whose `Cost::TapSelf`
/// the payment is about to owe. Wrap it in
/// [`crate::autopilot::mana_window_stop::ManaWindowStop`] for any test that
/// activates an ability or casts a spell with mana sources to spare, as every
/// shipped client does; `prompts()` still counts what reached the recorder.
pub struct RecordingDecisionProvider {
    pick: usize,
    all: bool,
    /// The options a test named: what a prompt of two or more options picks.
    named: Vec<crate::decision::question::DecisionOption>,
    /// Each bucket a test named with its amount: what an allocation of two or
    /// more buckets gives.
    amounts: Vec<(crate::decision::question::DecisionOption, u64)>,
    /// The items a test named, first first: what an order of two or more
    /// gives.
    order: Vec<crate::decision::question::DecisionOption>,
    seen: std::cell::RefCell<Vec<String>>,
    client_preferences_to_report: ClientPreferences,
}

impl RecordingDecisionProvider {
    /// Answer every `pick_n` with `index`, clamped to the options offered.
    pub fn picking(index: usize) -> Self {
        RecordingDecisionProvider {
            pick: index,
            all: false,
            named: Vec::new(),
            amounts: Vec::new(),
            order: Vec::new(),
            seen: std::cell::RefCell::new(Vec::new()),
            client_preferences_to_report: ClientPreferences::default(),
        }
    }

    /// Answer a `pick_n` of two or more options with the ones `named` names
    /// that it offers, first named first, wherever the engine lists them, and
    /// refuse one that offers too few; a lone option is taken, as
    /// [`Self::picking`] takes it. For a test whose outcome turns on which
    /// option it took, so that a change to the list's order cannot change
    /// what it chose.
    pub fn choosing(named: impl IntoIterator<Item = crate::decision::question::DecisionOption>) -> Self {
        RecordingDecisionProvider { named: named.into_iter().collect(), ..Self::picking(0) }
    }

    /// Answer an allocation of two or more buckets with each named bucket's
    /// amount, and every other bucket none.
    pub fn allocating(amounts: impl IntoIterator<Item = (crate::decision::question::DecisionOption, u64)>) -> Self {
        RecordingDecisionProvider { amounts: amounts.into_iter().collect(), ..Self::picking(0) }
    }

    /// Answer an order of two or more items with `order`, first first,
    /// wherever the engine lists them; every item offered must be named.
    pub fn ordering(mut self, order: impl IntoIterator<Item = crate::decision::question::DecisionOption>) -> Self {
        self.order = order.into_iter().collect();
        self
    }

    /// Answer every `pick_n` by taking **everything offered**, up to the bound.
    ///
    /// **The one that catches an over-permissive candidate list**, which
    /// [`Self::picking`] structurally cannot: a rule that should have removed an
    /// option leaves it somewhere in the list, and a provider that always takes
    /// index 0 only notices when the wrongly-offered option happens to be first
    /// (`phase_rc5_integration_test`'s CR 614.13a tests are the case).
    pub fn picking_all() -> Self {
        RecordingDecisionProvider { all: true, ..Self::picking(0) }
    }

    /// Be asked at every priority point, `Pass` alone included, so the
    /// recording shows who received priority and not only who had a choice.
    pub fn stopping_at_every_priority_point(mut self) -> Self {
        self.client_preferences_to_report.asked_when_only_pass_is_legal = true;
        self
    }

    /// The kinds seen so far, each as `Question::as_str` spells it, in
    /// prompt order.
    pub fn kinds(&self) -> Vec<String> {
        self.seen.borrow().clone()
    }

    /// How many prompts have been asked.
    pub fn prompts(&self) -> usize {
        self.seen.borrow().len()
    }
}

impl DecisionProvider for RecordingDecisionProvider {
    fn pick_n(
        &self,
        game: &GameState,
        _player: PlayerId,
        question: &crate::decision::question::Question,
        _: &crate::decision::question::Reask,
        options: &[crate::decision::question::DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        self.seen.borrow_mut().push(question.as_str().to_string());
        if self.all {
            return (0..options.len().min(bounds.1)).collect();
        }
        if !self.named.is_empty() && options.len() > 1 {
            let mut picks: Vec<usize> = Vec::new();
            for wanted in &self.named {
                if picks.len() == bounds.1 {
                    break;
                }
                if let Some(at) = crate::decision::provider::index_of_option(options, game, wanted, &picks) {
                    picks.push(at);
                }
            }
            assert!(
                picks.len() >= bounds.0,
                "RecordingDecisionProvider::choosing: {} offers {:?} and names too few of them",
                question.as_str(),
                options.iter().map(|o| o.as_logged(game)).collect::<Vec<_>>(),
            );
            return picks;
        }
        vec![self.pick.min(options.len().saturating_sub(1))]
    }

    fn pick_number(
        &self,
        _game: &GameState,
        _player: PlayerId,
        _: &crate::decision::question::Question,
        _: &crate::decision::question::Reask,
        min: u64,
        _max: u64,
    ) -> u64 {
        self.seen.borrow_mut().push("pick_number".to_string());
        min
    }

    fn allocate(
        &self,
        game: &GameState,
        _player: PlayerId,
        _: &crate::decision::question::Question,
        _: &crate::decision::question::Reask,
        total: u64,
        buckets: &[crate::decision::question::DecisionOption],
        _per_bucket_mins: &[u64],
        per_bucket_maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        self.seen.borrow_mut().push("allocate".to_string());
        if !self.amounts.is_empty() && buckets.len() > 1 {
            let mut given = vec![0; buckets.len()];
            let mut taken: Vec<usize> = Vec::new();
            for (wanted, amount) in &self.amounts {
                if let Some(at) = crate::decision::provider::index_of_option(buckets, game, wanted, &taken) {
                    given[at] = *amount;
                    taken.push(at);
                }
            }
            return given;
        }
        // Greedy in bucket order, respecting each maximum. Dumping the whole
        // total into bucket 0 was legal only while every test's pool had one
        // type in it; a two-color pool has a bucket whose maximum is zero
        // (`ask_choose_mana_types_to_pay_generic` clamps each to what the pips
        // leave over), and the asker asserts against it.
        let mut out = vec![0; buckets.len()];
        let mut left = total;
        for (i, slot) in out.iter_mut().enumerate() {
            let cap = per_bucket_maxs.map_or(left, |m| m[i].min(left));
            *slot = cap;
            left -= cap;
        }
        out
    }

    fn choose_ordering(
        &self,
        game: &GameState,
        _player: PlayerId,
        question: &crate::decision::question::Question,
        _: &crate::decision::question::Reask,
        options_to_order: &[crate::decision::question::DecisionOption],
    ) -> Vec<usize> {
        // The kind, as `pick_n` records it: an ordering prompt is a decision
        // site too, and "one prompt, of the right kind" is the assertion.
        self.seen.borrow_mut().push(question.as_str().to_string());
        if !self.order.is_empty() && options_to_order.len() > 1 {
            let mut placed: Vec<usize> = Vec::new();
            for wanted in &self.order {
                if let Some(at) = crate::decision::provider::index_of_option(options_to_order, game, wanted, &placed) {
                    placed.push(at);
                }
            }
            assert_eq!(
                placed.len(),
                options_to_order.len(),
                "RecordingDecisionProvider::ordering: {} offers {:?} and the order names {:?}",
                question.as_str(),
                options_to_order.iter().map(|o| o.as_logged(game)).collect::<Vec<_>>(),
                self.order.iter().map(|o| o.as_logged(game)).collect::<Vec<_>>(),
            );
            return placed;
        }
        (0..options_to_order.len()).collect()
    }

    fn client_preferences(&self, _player: PlayerId) -> ClientPreferences {
        self.client_preferences_to_report
    }
}

/// A provider that passes at every priority prompt and records what the
/// stack and the pending-trigger queue held at the **first** one.
///
/// That is CR 117.5's "before any player gets priority" made observable, so
/// it stops at every
/// priority point rather than at the first with a choice. Every other prompt
/// takes its minimum, in order.
pub struct StackWatcher {
    first: std::cell::RefCell<Option<(usize, usize)>>,
}

impl StackWatcher {
    pub fn new() -> Self {
        StackWatcher { first: std::cell::RefCell::new(None) }
    }

    /// `(stack length, pending triggers)` at the first priority prompt.
    pub fn at_first_prompt(&self) -> (usize, usize) {
        self.first.borrow().expect("a priority prompt was asked")
    }
}

impl Default for StackWatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl DecisionProvider for StackWatcher {
    fn pick_n(
        &self,
        game: &GameState,
        _player: PlayerId,
        question: &crate::decision::question::Question,
        _: &crate::decision::question::Reask,
        options: &[crate::decision::question::DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        if matches!(question, crate::decision::question::Question::ChoosePriorityAction)
            && self.first.borrow().is_none()
        {
            *self.first.borrow_mut() = Some((game.stack.len(), game.pending_triggers.len()));
        }
        (0..bounds.0.max(1).min(options.len())).collect()
    }

    fn pick_number(
        &self,
        _: &GameState,
        _: PlayerId,
        _: &crate::decision::question::Question,
        _: &crate::decision::question::Reask,
        min: u64,
        _: u64,
    ) -> u64 {
        min
    }

    fn allocate(
        &self,
        _: &GameState,
        _: PlayerId,
        _: &crate::decision::question::Question,
        _: &crate::decision::question::Reask,
        total: u64,
        buckets: &[crate::decision::question::DecisionOption],
        mins: &[u64],
        _: Option<&[u64]>,
    ) -> Vec<u64> {
        let mut out = mins.to_vec();
        let spent: u64 = out.iter().sum();
        if !buckets.is_empty() {
            out[0] += total.saturating_sub(spent);
        }
        out
    }

    fn choose_ordering(
        &self,
        _: &GameState,
        _: PlayerId,
        _: &crate::decision::question::Question,
        _: &crate::decision::question::Reask,
        options_to_order: &[crate::decision::question::DecisionOption],
    ) -> Vec<usize> {
        (0..options_to_order.len()).collect()
    }

    fn client_preferences(&self, _player: PlayerId) -> ClientPreferences {
        ClientPreferences { asked_when_only_pass_is_legal: true }
    }
}

/// Hands every prompt to `inner` and records, prompt by prompt, its kind's
/// variant and whether the engine was asking again (`Reask`).
///
/// A test reads it to see that a re-ask names the answer it would not take.
/// All four primitives record, since a re-ask may come through any of them.
pub struct RejectionRecorder<D> {
    inner: D,
    seen: std::cell::RefCell<Vec<(String, Reask)>>,
}

impl<D: DecisionProvider> RejectionRecorder<D> {
    pub fn new(inner: D) -> Self {
        RejectionRecorder { inner, seen: std::cell::RefCell::new(Vec::new()) }
    }

    /// The `Reask` each question of kind `kind` came with, in the order they
    /// were asked. `kind` is the question's name as `Question::as_str` spells it.
    pub fn reasks_at(&self, kind: &str) -> Vec<Reask> {
        self.seen.borrow().iter().filter(|(seen, _)| seen == kind).map(|(_, reask)| reask.clone()).collect()
    }

    fn record(&self, question: &Question, reask: &Reask) {
        self.seen.borrow_mut().push((question.as_str().to_string(), reask.clone()));
    }
}

impl<D: DecisionProvider> DecisionProvider for RejectionRecorder<D> {
    fn pick_n(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &crate::decision::question::Question,
        reask: &crate::decision::question::Reask,
        options: &[crate::decision::question::DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        self.record(question, reask);
        self.inner.pick_n(game, player, question, reask, options, bounds)
    }

    fn pick_number(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &crate::decision::question::Question,
        reask: &crate::decision::question::Reask,
        min: u64,
        max: u64,
    ) -> u64 {
        self.record(question, reask);
        self.inner.pick_number(game, player, question, reask, min, max)
    }

    fn allocate(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &crate::decision::question::Question,
        reask: &crate::decision::question::Reask,
        total: u64,
        buckets: &[crate::decision::question::DecisionOption],
        mins: &[u64],
        maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        self.record(question, reask);
        self.inner.allocate(game, player, question, reask, total, buckets, mins, maxs)
    }

    fn choose_ordering(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &crate::decision::question::Question,
        reask: &crate::decision::question::Reask,
        options_to_order: &[crate::decision::question::DecisionOption],
    ) -> Vec<usize> {
        self.record(question, reask);
        self.inner.choose_ordering(game, player, question, reask, options_to_order)
    }

    fn client_preferences(&self, player: PlayerId) -> ClientPreferences {
        self.inner.client_preferences(player)
    }
}
