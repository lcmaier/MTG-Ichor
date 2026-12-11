use std::cell::RefCell;
use std::collections::VecDeque;
use std::mem::discriminant;

use crate::state::game_state::GameState;
use crate::types::ids::{AbilityId, ObjectId, PlayerId};

use super::question::{DecisionContext, DecisionKind, DecisionOption, index_of_option};

/// What the engine asks a seat's provider about the seat, rather than about a
/// decision ([`DecisionProvider::seat_mode`]).
///
/// Client state, never `GameState`'s, and no replay needs it: a field changes
/// only whether a seat is asked a question with one legal answer, which the
/// engine logs either way (`state::decision_log`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SeatMode {
    /// Whether the seat is asked at a priority point where passing is its
    /// only legal action, which the engine otherwise answers itself, as it
    /// does any question with one legal answer. A person in full control
    /// stops there, and so does a test that watches every grant.
    pub asked_when_only_pass_is_legal: bool,
}

/// Why a run ended before its game did.
///
/// A provider must return an answer and cannot say "stop", so it ends the run
/// with one of these from inside the prompt ([`RunStop::end_run`]), and
/// [`crate::state::game::Game::until_stopped`] is the one place that catches
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunStop {
    /// A replay with no seat to hand over to answered its last line, having
    /// replayed `answers_replayed` of them.
    LogSpent { answers_replayed: usize },
    /// A replayed answer is not what the engine asks: `log_line` is its
    /// number in the log, the first answer being 1, and `why` says what
    /// differs.
    ReplayDiverged { log_line: usize, why: String },
    /// A scenario's setup line cannot be played: `line_number` is its line in
    /// the file, `line_text` the line as written, and `why` what to change.
    SetupRefused { line_number: usize, line_text: String, why: String },
    /// A newer replay superseded this one, which stopped at its next answer.
    SupersededByNewerReplay,
}

impl RunStop {
    /// End the run here. `resume_unwind` skips the panic hook, so a stop
    /// prints nothing on its way out.
    pub fn end_run(self) -> ! {
        std::panic::resume_unwind(Box::new(self))
    }
}

impl std::fmt::Display for RunStop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunStop::LogSpent { answers_replayed } => write!(f, "the log's {answers_replayed} answers are spent, and no seat plays on"),
            RunStop::ReplayDiverged { log_line, why } => write!(f, "the log diverges at answer {log_line}: {why}"),
            RunStop::SetupRefused { line_number, line_text, why } => write!(f, "line {line_number}, `{line_text}`: {why}"),
            RunStop::SupersededByNewerReplay => write!(f, "a newer replay superseded this one"),
        }
    }
}

/// What a player chooses to do when they have priority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PriorityAction {
    /// Pass priority without taking an action
    Pass,
    /// Cast a spell from a zone it can be cast from
    CastSpell(ObjectId),
    /// Activate an activated ability on a permanent
    ActivateAbility(ObjectId, AbilityId),
    /// Play a land from a zone it could be played from
    PlayLand(ObjectId),
}

// ===========================================================================
// DecisionProvider implementation for Dispatch
// ===========================================================================

/// A decision provider that dispatches to different providers per player.
///
/// Enables any combination of human/bot/network players in a single game.
/// Each player is assigned a `Box<dyn DecisionProvider>` at construction time.
/// All `DecisionProvider` methods route through `dp_for(player_id)`.
pub struct DispatchDecisionProvider {
    providers: Vec<Box<dyn DecisionProvider>>,
}

impl DispatchDecisionProvider {
    /// Create a new dispatcher from a list of generic providers, one per player.
    pub fn new(providers: Vec<Box<dyn DecisionProvider>>) -> Self {
        DispatchDecisionProvider { providers }
    }

    fn dp_for(&self, player_id: PlayerId) -> &dyn DecisionProvider {
        &*self.providers[player_id]
    }
}

impl DecisionProvider for DispatchDecisionProvider {
    fn pick_n(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        options: &[DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        self.dp_for(player).pick_n(game, player, context, options, bounds)
    }

    fn pick_number(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        min: u64,
        max: u64,
    ) -> u64 {
        self.dp_for(player).pick_number(game, player, context, min, max)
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
        self.dp_for(player).allocate(game, player, context, total, buckets, per_bucket_mins, per_bucket_maxs)
    }

    fn choose_ordering(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        items: &[DecisionOption],
    ) -> Vec<usize> {
        self.dp_for(player).choose_ordering(game, player, context, items)
    }

    fn seat_mode(&self, player: PlayerId) -> SeatMode {
        self.dp_for(player).seat_mode(player)
    }
}

// ===========================================================================
// DECISION PROVIDER TRAIT
// ===========================================================================

/// The trait a seat answers every question through, in four shapes:
/// `pick_n`, `pick_number`, `allocate` and `choose_ordering`.
///
/// Every Magic decision decomposes into one of them:
/// - `pick_n`: select N items from a list (attackers, targets, discard, etc.)
/// - `pick_number`: choose a number in a range (X value, loop count, etc.)
/// - `allocate`: distribute a total across buckets (damage, mana, etc.)
/// - `choose_ordering`: reorder a list (scry, stack ordering, etc.)
///
/// `DecisionContext` carries the semantic kind so impls can specialize.
pub trait DecisionProvider {
    /// Pick N items from a list of options. Bounds: (min, max) selections.
    fn pick_n(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        options: &[DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize>;

    /// Pick a number in an inclusive range.
    fn pick_number(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        min: u64,
        max: u64,
    ) -> u64;

    /// Distribute a total across buckets. Sum of returned vec must equal total.
    /// `per_bucket_mins` has one entry per bucket: `bucket[i]` must receive `>= per_bucket_mins[i]`.
    /// `per_bucket_maxs`, if `Some`, has one entry per bucket: `bucket[i]` must receive `<= per_bucket_maxs[i]`.
    /// For uniform minimums, pass `&vec![min; buckets.len()]`.
    /// Pass `None` for maxs when no upper bound is needed.
    fn allocate(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        total: u64,
        buckets: &[DecisionOption],
        per_bucket_mins: &[u64],
        per_bucket_maxs: Option<&[u64]>,
    ) -> Vec<u64>;

    /// Order a list of items. Returns indices in desired order.
    fn choose_ordering(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        items: &[DecisionOption],
    ) -> Vec<usize>;

    /// Which questions this seat is asked that the engine would otherwise
    /// answer itself ([`SeatMode`]). The default, every field off, is an
    /// agent's: asked none of them. A provider that is not an agent says so,
    /// and anything standing between the engine and that provider — a
    /// decorator, [`DispatchDecisionProvider`] — forwards the question.
    fn seat_mode(&self, _player: PlayerId) -> SeatMode {
        SeatMode::default()
    }
}

/// The provider for an action a rule performs that asks nobody anything: the
/// draw at the dispatcher's nesting bound (CR 104.4b), proposed from a
/// dispatch that may have no provider of its own. Nothing reaches it, since no
/// replacement reads a draw and the game it ends triggers nothing. Every
/// answer it would give is one its validator refuses, so a prompt that did
/// reach it stops the game instead of being answered.
pub(crate) struct AsksNobody;

impl DecisionProvider for AsksNobody {
    fn pick_n(&self, _: &GameState, _: PlayerId, _: &DecisionContext, options: &[DecisionOption], _: (usize, usize)) -> Vec<usize> {
        vec![options.len()]
    }

    fn pick_number(&self, _: &GameState, _: PlayerId, _: &DecisionContext, _: u64, max: u64) -> u64 {
        max.saturating_add(1)
    }

    fn allocate(&self, _: &GameState, _: PlayerId, _: &DecisionContext, total: u64, buckets: &[DecisionOption], _: &[u64], _: Option<&[u64]>) -> Vec<u64> {
        vec![total.saturating_add(1); buckets.len().max(1)]
    }

    fn choose_ordering(&self, _: &GameState, _: PlayerId, _: &DecisionContext, items: &[DecisionOption]) -> Vec<usize> {
        vec![items.len()]
    }
}

/// Every question answered with the first legal answer. An audit's clone
/// answers with this: the game's own seat draws from a stream a fork must not
/// move, and both forks being compared must answer alike.
pub(crate) struct FirstLegalAnswer;

impl DecisionProvider for FirstLegalAnswer {
    fn pick_n(&self, _: &GameState, _: PlayerId, _: &DecisionContext, _: &[DecisionOption], (at_least, _): (usize, usize)) -> Vec<usize> {
        (0..at_least).collect()
    }

    fn pick_number(&self, _: &GameState, _: PlayerId, _: &DecisionContext, min: u64, _: u64) -> u64 {
        min
    }

    fn allocate(&self, _: &GameState, _: PlayerId, _: &DecisionContext, total: u64, buckets: &[DecisionOption], mins: &[u64], maxs: Option<&[u64]>) -> Vec<u64> {
        let mut shares: Vec<u64> = (0..buckets.len()).map(|at| mins.get(at).copied().unwrap_or(0)).collect();
        let mut left = total.saturating_sub(shares.iter().sum());
        for (at, share) in shares.iter_mut().enumerate() {
            let room = maxs.and_then(|maxs| maxs.get(at)).map_or(left, |max| max.saturating_sub(*share));
            let more = room.min(left);
            *share += more;
            left -= more;
        }
        shares
    }

    fn choose_ordering(&self, _: &GameState, _: PlayerId, _: &DecisionContext, items: &[DecisionOption]) -> Vec<usize> {
        (0..items.len()).collect()
    }
}

// ---------------------------------------------------------------------------
// Scripted DecisionProvider for tests
// ---------------------------------------------------------------------------

/// A single scripted expectation: what kind of decision we expect, and what to return.
#[derive(Debug)]
pub struct ScriptedExpectation {
    /// The `DecisionKind` we expect the engine to ask for (discriminant match, fields ignored).
    /// No `Any` fallback — every scripted decision must declare what it expects.
    pub expected_kind: DecisionKind,
    /// The answer the script gives when that question comes.
    pub response: ScriptedResponse,
}

/// The response shape for a scripted expectation. Every answer names what it
/// chooses, as a typed option, found wherever the engine lists it.
#[derive(Debug)]
pub enum ScriptedResponse {
    /// The options to pick.
    Choose(Vec<DecisionOption>),
    /// The number to answer with. Where the question is a pick among
    /// numbers, it takes the option of that value.
    Number(u64),
    /// Each bucket with its amount: the decision log's allocation.
    Allocation(Vec<(DecisionOption, u64)>),
    /// The items, first first.
    Order(Vec<DecisionOption>),
    /// Says yes to a take-or-leave question, which offers exactly one option
    /// and one no script can name beforehand.
    TakeTheOnlyOption,
}

/// The positions in `options` of the options `chosen` names, each found by
/// [`index_of_option`] past those already found; every one must be offered.
fn indices_of_options(options: &[DecisionOption], game: &GameState, chosen: &[DecisionOption]) -> Vec<usize> {
    let mut found = Vec::new();
    for option in chosen {
        match index_of_option(options, game, option, &found) {
            Some(at) => found.push(at),
            None => panic!(
                "ScriptedDecisionProvider: {} is not offered: {:?}",
                option.as_logged(game),
                options.iter().map(|o| o.as_logged(game)).collect::<Vec<_>>()
            ),
        }
    }
    found
}

/// A test-oriented generic decision provider with a single queue of
/// `ScriptedExpectation`s. Each expectation pairs a mandatory `DecisionKind`
/// (discriminant-matched) with a `ScriptedResponse`.
///
/// Every test must state what decision it expects — this is the entire point
/// of the self-documenting design.
pub struct ScriptedDecisionProvider {
    queue: RefCell<VecDeque<ScriptedExpectation>>,
    /// The `per_bucket_mins` of every [`DecisionProvider::allocate`] this
    /// provider has answered, in prompt order — see [`Self::allocation_mins`].
    allocation_mins: RefCell<Vec<Vec<u64>>>,
    /// Every prompt's player and kind, in prompt order — see [`Self::asked`]
    /// and [`Self::asked_of`].
    asked: RefCell<Vec<(PlayerId, DecisionKind)>>,
    mode: SeatMode,
}

impl ScriptedDecisionProvider {
    pub fn new() -> Self {
        ScriptedDecisionProvider {
            queue: RefCell::new(VecDeque::new()),
            allocation_mins: RefCell::new(Vec::new()),
            asked: RefCell::new(Vec::new()),
            mode: SeatMode::default(),
        }
    }

    /// Report `mode` as the seat's, for a test that scripts what a seat which
    /// is not an agent's is asked.
    pub fn with_seat_mode(mut self, mode: SeatMode) -> Self {
        self.mode = mode;
        self
    }

    /// The per-bucket **minimums** each `allocate` was offered, in prompt
    /// order.
    ///
    /// **A constraint is not an outcome, and some rules are only about the
    /// constraint.** CR 702.19b's trample requirement — "assign lethal damage
    /// to all those blocking creatures" — is a floor the engine computes and
    /// hands to the player; what the player then does with the rest is a
    /// different claim. A test that only reads the board cannot tell a correct
    /// floor from a permissive one that the scripted answer happened to
    /// respect, so a Furnace of Rath doubling the result would look identical
    /// whether lethal was judged before or after the doubling.
    ///
    /// Added to this provider rather than to a bespoke one: a fourth
    /// `DecisionProvider` in a test file has to implement
    /// all four methods, and the three it does not care about end up answering
    /// prompts the test never expected — which is the exact failure this
    /// provider's "every decision must be declared" design exists to prevent.
    pub fn allocation_mins(&self) -> Vec<Vec<u64>> {
        self.allocation_mins.borrow().clone()
    }

    /// The kind of every prompt answered, in prompt order, with what each
    /// carried: a `ChooseXValue`'s values, a window's remaining cost. The
    /// queue matches a kind by its variant alone, so what a question offered
    /// is read here, as [`Self::allocation_mins`] reads a split's floors.
    pub fn asked(&self) -> Vec<DecisionKind> {
        self.asked.borrow().iter().map(|(_, kind)| kind.clone()).collect()
    }

    /// [`Self::asked`] with the player each prompt asked, so a test can say
    /// who answered as well as what.
    pub fn asked_of(&self) -> Vec<(PlayerId, DecisionKind)> {
        self.asked.borrow().clone()
    }

    /// Enqueue a `pick_n` expectation naming the options to pick, so an engine
    /// change that lists them in another order breaks nothing. An empty list
    /// picks none.
    pub fn expect_choice(&self, kind: DecisionKind, chosen: Vec<DecisionOption>) {
        self.queue.borrow_mut().push_back(ScriptedExpectation { expected_kind: kind, response: ScriptedResponse::Choose(chosen) });
    }

    /// Enqueue a take-or-leave answer that takes the one option offered: a
    /// "you may" whose option is an object the call that asks creates, a
    /// trigger's stack object or a token entering, which no script can name
    /// beforehand. Refused when more than one option is offered. Leaving it
    /// is `expect_choice` of nothing.
    pub fn expect_take(&self, kind: DecisionKind) {
        self.queue.borrow_mut().push_back(ScriptedExpectation {
            expected_kind: kind,
            response: ScriptedResponse::TakeTheOnlyOption,
        });
    }

    /// Enqueue a `pick_number` expectation.
    pub fn expect_number(&self, kind: DecisionKind, n: u64) {
        self.queue.borrow_mut().push_back(ScriptedExpectation {
            expected_kind: kind,
            response: ScriptedResponse::Number(n),
        });
    }

    /// Enqueue an allocate expectation that names every bucket the engine
    /// offers, in any order, with what it gets.
    pub fn expect_allocation(&self, kind: DecisionKind, amounts: Vec<(DecisionOption, u64)>) {
        self.queue.borrow_mut().push_back(ScriptedExpectation {
            expected_kind: kind,
            response: ScriptedResponse::Allocation(amounts),
        });
    }

    /// Enqueue a `choose_ordering` expectation that names the items, first
    /// first.
    pub fn expect_order(&self, kind: DecisionKind, order: Vec<DecisionOption>) {
        self.queue.borrow_mut().push_back(ScriptedExpectation { expected_kind: kind, response: ScriptedResponse::Order(order) });
    }

    /// Pop the front expectation and validate. Panics if queue is empty or
    /// kind doesn't match — every DP call must have a corresponding expectation.
    fn pop_and_validate(&self, player: PlayerId, actual_kind: &DecisionKind, method_name: &str) -> ScriptedResponse {
        self.asked.borrow_mut().push((player, actual_kind.clone()));
        let mut queue = self.queue.borrow_mut();
        let expectation = match queue.pop_front() {
            Some(e) => e,
            None => panic!(
                "ScriptedDecisionProvider: unexpected {} call (kind: {:?}), no scripted response in queue",
                method_name, actual_kind
            ),
        };

        assert_eq!(
            discriminant(&expectation.expected_kind),
            discriminant(actual_kind),
            "ScriptedDecisionProvider: kind mismatch — expected {:?}, got {:?}",
            expectation.expected_kind,
            actual_kind,
        );

        expectation.response
    }

    /// Returns true if the queue is empty (all expectations consumed).
    pub fn is_empty(&self) -> bool {
        self.queue.borrow().is_empty()
    }

    /// Returns the number of remaining expectations.
    pub fn remaining(&self) -> usize {
        self.queue.borrow().len()
    }

    /// Expect a pass in each main phase of a turn where the active player
    /// holds a land and plays nothing. Those are the two priority points that
    /// offer more than `Pass`; every other one offers `Pass` alone, which the
    /// engine takes without asking (`engine::priority`).
    pub fn expect_a_pass_in_each_main_phase(&self) {
        for _ in 0..2 {
            self.expect_choice(DecisionKind::ChoosePriorityAction, vec![DecisionOption::Action(PriorityAction::Pass)]);
        }
    }
}

impl Drop for ScriptedDecisionProvider {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let remaining = self.queue.borrow().len();
            assert_eq!(
                remaining, 0,
                "ScriptedDecisionProvider dropped with {} unconsumed expectation(s) — \
                 test bug: scripted expectations were enqueued but never consumed by DP calls",
                remaining,
            );
        }
    }
}

impl DecisionProvider for ScriptedDecisionProvider {
    fn pick_n(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        options: &[DecisionOption],
        _bounds: (usize, usize),
    ) -> Vec<usize> {
        match self.pop_and_validate(player, &context.kind, "pick_n") {
            ScriptedResponse::Choose(chosen) => indices_of_options(options, game, &chosen),
            ScriptedResponse::TakeTheOnlyOption => {
                assert_eq!(options.len(), 1, "ScriptedDecisionProvider: `expect_take` takes the one option offered, and the engine offers {options:?}");
                vec![0]
            }
            // A number answers a pick over numbers by value: CR 601.2b's X as
            // a set with a gap (`DecisionKind::ChooseXValue`).
            ScriptedResponse::Number(n) => match options.iter().position(|option| matches!(option, DecisionOption::Number(offered) if *offered == n)) {
                Some(index) => vec![index],
                None => panic!("ScriptedDecisionProvider: number {n} is not offered: {options:?}"),
            },
            other => panic!(
                "ScriptedDecisionProvider: pick_n called but scripted response is {:?}, expected a pick",
                other
            ),
        }
    }

    fn pick_number(
        &self,
        _game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        _min: u64,
        _max: u64,
    ) -> u64 {
        match self.pop_and_validate(player, &context.kind, "pick_number") {
            ScriptedResponse::Number(n) => n,
            other => panic!(
                "ScriptedDecisionProvider: pick_number called but scripted response is {:?}, expected Number",
                other
            ),
        }
    }

    fn allocate(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        _total: u64,
        buckets: &[DecisionOption],
        per_bucket_mins: &[u64],
        _per_bucket_maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        self.allocation_mins.borrow_mut().push(per_bucket_mins.to_vec());
        match self.pop_and_validate(player, &context.kind, "allocate") {
            ScriptedResponse::Allocation(amounts) => {
                let named: Vec<DecisionOption> = amounts.iter().map(|(bucket, _)| bucket.clone()).collect();
                let at = indices_of_options(buckets, game, &named);
                assert_eq!(
                    at.len(),
                    buckets.len(),
                    "ScriptedDecisionProvider: the allocation names {} buckets, and the engine offers {:?}",
                    at.len(),
                    buckets.iter().map(|bucket| bucket.as_logged(game)).collect::<Vec<_>>()
                );
                let mut allocation = vec![0; buckets.len()];
                for (&bucket, &(_, amount)) in at.iter().zip(&amounts) {
                    allocation[bucket] = amount;
                }
                allocation
            }
            other => panic!(
                "ScriptedDecisionProvider: allocate called but scripted response is {:?}, expected an allocation",
                other
            ),
        }
    }

    fn choose_ordering(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        items: &[DecisionOption],
    ) -> Vec<usize> {
        match self.pop_and_validate(player, &context.kind, "choose_ordering") {
            ScriptedResponse::Order(order) => indices_of_options(items, game, &order),
            other => panic!(
                "ScriptedDecisionProvider: choose_ordering called but scripted response is {:?}, expected an order",
                other
            ),
        }
    }

    fn seat_mode(&self, _player: PlayerId) -> SeatMode {
        self.mode
    }
}
