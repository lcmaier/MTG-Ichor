use std::cell::RefCell;
use std::collections::VecDeque;
use std::mem::discriminant;

use crate::state::game_state::GameState;
use crate::types::ids::{AbilityId, ObjectId, PlayerId};

use super::question::{Reask, Question, DecisionOption};

/// What the client playing a seat wants from the engine for that seat. The
/// client sets it and the engine only reads it, from the seat's provider
/// ([`DecisionProvider::client_preferences`]).
///
/// Client state, never `GameState`'s, and no replay needs it: a field changes
/// only whether a seat is asked a question with one legal answer, which the
/// engine logs either way (`state::decision_log`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClientPreferences {
    /// Whether the seat is asked at a priority point where passing is its
    /// only legal action, which the engine otherwise answers itself, as it
    /// does any question with one legal answer. A person in full control
    /// stops there, and so does a test that watches every grant.
    pub asked_when_only_pass_is_legal: bool,
}

/// Why a run ended before its game did.
///
/// A provider must return an answer and cannot say "stop", so it ends the run
/// with one of these from inside the prompt ([`RunStopReason::stop_run_with_silent_panic`]), and
/// [`crate::state::game::Game::until_stopped`] is the one place that catches
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunStopReason {
    /// A replay with no seat to hand over to answered its last line, having
    /// replayed `total_answers_replayed` of them.
    LogSpent { total_answers_replayed: usize },
    /// A replayed answer is not what the engine asks:
    /// `diverged_at_answer_number` is its place among the log's answers, the
    /// first being 1 (not a line of the file, which opens with a header),
    /// and `why` says what differs.
    ReplayDiverged { diverged_at_answer_number: usize, why: String },
    /// A scenario's setup line cannot be played: `scenario_line_number` is its line in
    /// the file, `scenario_line_text` the line as written, and `why` what to change.
    ScenarioLineRefused { scenario_line_number: usize, scenario_line_text: String, why: String },
    /// A newer replay superseded this one, which stopped at its next answer.
    SupersededByNewerReplay,
}

impl RunStopReason {
    /// Stop the game that `Game::until_stopped` is running, for this reason:
    /// a provider calls this while it is being asked a question it will not
    /// answer. It panics with the reason as the panic's value, and
    /// `until_stopped` catches the panic, finds a `RunStopReason` in it and
    /// hands that to its caller as `Halt::Stopped`.
    /// The panic is raised with `resume_unwind`, which skips the panic hook,
    /// so a stop prints nothing on its way out. Every stop goes through here
    /// so that the value raised is always the type `until_stopped` looks for.
    pub fn stop_run_with_silent_panic(self) -> ! {
        std::panic::resume_unwind(Box::new(self))
    }
}

impl std::fmt::Display for RunStopReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunStopReason::LogSpent { total_answers_replayed } => write!(f, "the log's {total_answers_replayed} answers are spent, and no seat plays on"),
            RunStopReason::ReplayDiverged { diverged_at_answer_number, why } => write!(f, "the log diverges at answer {diverged_at_answer_number}: {why}"),
            RunStopReason::ScenarioLineRefused { scenario_line_number, scenario_line_text, why } => write!(f, "line {scenario_line_number}, `{scenario_line_text}`: {why}"),
            RunStopReason::SupersededByNewerReplay => write!(f, "a newer replay superseded this one"),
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
/// All `DecisionProvider` methods route through `get_dp_for(player_id)`.
pub struct DecisionProviderDispatcher {
    decision_providers: Vec<Box<dyn DecisionProvider>>,
}

impl DecisionProviderDispatcher {
    /// Create a new dispatcher from a list of generic providers, one per player.
    pub fn new(decision_providers: Vec<Box<dyn DecisionProvider>>) -> Self {
        DecisionProviderDispatcher { decision_providers }
    }

    fn get_dp_for(&self, player_id: PlayerId) -> &dyn DecisionProvider {
        &*self.decision_providers[player_id]
    }
}

impl DecisionProvider for DecisionProviderDispatcher {
    fn pick_n(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
        options: &[DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        self.get_dp_for(player).pick_n(game, player, question, reask, options, bounds)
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
        self.get_dp_for(player).pick_number(game, player, question, reask, min, max)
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
        self.get_dp_for(player).allocate(game, player, question, reask, total, buckets, per_bucket_mins, per_bucket_maxs)
    }

    fn choose_ordering(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
        options_to_order: &[DecisionOption],
    ) -> Vec<usize> {
        self.get_dp_for(player).choose_ordering(game, player, question, reask, options_to_order)
    }

    fn client_preferences(&self, player: PlayerId) -> ClientPreferences {
        self.get_dp_for(player).client_preferences(player)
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
/// Each takes the question, so impls can specialize, and whether it is
/// being asked again ([`Reask`]).
pub trait DecisionProvider {
    /// Pick N items from a list of options. Bounds: (min, max) selections.
    fn pick_n(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
        options: &[DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize>;

    /// Pick a number in an inclusive range.
    fn pick_number(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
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
        question: &Question,
        reask: &Reask,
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
        question: &Question,
        reask: &Reask,
        options_to_order: &[DecisionOption],
    ) -> Vec<usize>;

    /// What the client playing `player`'s seat wants: which questions the
    /// seat is asked that the engine would otherwise answer itself
    /// ([`ClientPreferences`]). The default, every field off, is an
    /// agent's: asked none of them. A provider that is not an agent says so,
    /// and anything standing between the engine and that provider — a
    /// decorator, [`DecisionProviderDispatcher`] — forwards the question.
    fn client_preferences(&self, _player: PlayerId) -> ClientPreferences {
        ClientPreferences::default()
    }
}

/// What stands in the provider's place where an action has no decision
/// provider to ask: the draw at the dispatcher's nesting bound (CR 104.4b),
/// proposed from a dispatch that may have no provider of its own, by a rule
/// that asks nobody anything. Nothing reaches it, since no
/// replacement reads a draw and the game it ends triggers nothing. A question
/// that did reach it panics, so the game stops instead of being answered. It
/// holds nothing, since it answers nothing: the type alone is the provider.
pub(crate) struct AsksNoDP;


impl DecisionProvider for AsksNoDP {
    fn pick_n(&self, _: &GameState, player: PlayerId, question: &Question, _: &Reask, _: &[DecisionOption], _: (usize, usize)) -> Vec<usize> {
        panic!("{}: asked of player {player} by an action that has no provider to ask", question.as_str())
    }

    fn pick_number(&self, _: &GameState, player: PlayerId, question: &Question, _: &Reask, _: u64, _: u64) -> u64 {
        panic!("{}: asked of player {player} by an action that has no provider to ask", question.as_str())
    }

    fn allocate(&self, _: &GameState, player: PlayerId, question: &Question, _: &Reask, _: u64, _: &[DecisionOption], _: &[u64], _: Option<&[u64]>) -> Vec<u64> {
        panic!("{}: asked of player {player} by an action that has no provider to ask", question.as_str())
    }

    fn choose_ordering(&self, _: &GameState, player: PlayerId, question: &Question, _: &Reask, _: &[DecisionOption]) -> Vec<usize> {
        panic!("{}: asked of player {player} by an action that has no provider to ask", question.as_str())
    }
}

/// A provider that gives the first legal answer to whatever it is asked, and
/// keeps nothing between questions.
///
/// One thing uses it: the audit that pays a cost in every order, each on a
/// copy of the game, and compares the boards (CR 601.2h). What the player
/// chose is already in the payment's plan, but performing a payment can still
/// raise a question, as when two replacement effects apply to a sacrifice
/// (CR 616.1), and each copy needs it answered. The game's own provider
/// cannot answer for a copy: a person would be asked about a payment that is
/// not happening, and the random agent would draw from the stream the real
/// game goes on with. An answer that depended on what was asked before it
/// would differ between two orders of one payment, which is the one
/// difference the audit looks for, so this answer depends on the question
/// alone.
pub(crate) struct FirstLegalAnswerDP;

impl DecisionProvider for FirstLegalAnswerDP {
    fn pick_n(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, _: &[DecisionOption], (at_least, _): (usize, usize)) -> Vec<usize> {
        (0..at_least).collect()
    }

    fn pick_number(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, min: u64, _: u64) -> u64 {
        min
    }

    fn allocate(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, total: u64, buckets: &[DecisionOption], mins: &[u64], maxs: Option<&[u64]>) -> Vec<u64> {
        let mut shares: Vec<u64> = (0..buckets.len()).map(|bucket_index| mins.get(bucket_index).copied().unwrap_or(0)).collect();
        let mut left = total.saturating_sub(shares.iter().sum());
        for (bucket_index, share) in shares.iter_mut().enumerate() {
            let room = maxs.and_then(|maxs| maxs.get(bucket_index)).map_or(left, |max| max.saturating_sub(*share));
            let more = room.min(left);
            *share += more;
            left -= more;
        }
        shares
    }

    fn choose_ordering(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, options_to_order: &[DecisionOption]) -> Vec<usize> {
        (0..options_to_order.len()).collect()
    }
}

// ---------------------------------------------------------------------------
// Scripted DecisionProvider for tests
// ---------------------------------------------------------------------------

/// One entry of the scripted provider's answer queue: the question a test
/// expects the engine to ask next, and the answer to give it.
#[derive(Debug)]
pub struct QueuedAnswer {
    /// The question the test expects. Only its variant is compared with the
    /// question asked, and its fields are ignored. No entry matches any
    /// question: every queued answer says which question it is for.
    pub expected_question: Question,
    /// The answer given when that question comes.
    pub answer: ScriptedAnswer,
}

/// The answer a [`QueuedAnswer`] holds. Every answer names what it
/// chooses, as a typed option, found wherever the engine lists it.
#[derive(Debug)]
pub enum ScriptedAnswer {
    /// The options to pick.
    Picks(Vec<DecisionOption>),
    /// The number to answer with. Where the question is a pick among
    /// numbers, it takes the option of that value.
    Number(u64),
    /// Each bucket with its amount: the decision log's allocation.
    Allocation(Vec<(DecisionOption, u64)>),
    /// The items, first first.
    Order(Vec<DecisionOption>),
    /// Says yes to a yes-or-no question (`ask_yes_or_no`), which offers
    /// exactly one option and one no script can name beforehand.
    Yes,
    /// Says no to a yes-or-no question: none of its one option.
    No,
}

/// Where in `options` the option a script names sits, past the positions
/// `taken`, wherever the engine lists it; `None` when it is not offered.
///
/// Two equal options offered are one choice twice, taken in turn. A name that
/// fits two different options is refused fatally, since it would mean whichever the
/// engine lists first: a source with two effects offered needs the effect
/// named.
pub fn index_of_option(options: &[DecisionOption], game: &GameState, named: &DecisionOption, taken: &[usize]) -> Option<usize> {
    let fits = named_by_script(options, named);
    if fits.iter().any(|&i| options[i] != options[fits[0]]) {
        panic!(
            "{} names {} different options offered, so name the one meant: {:?}",
            named.as_logged(game),
            fits.len(),
            options.iter().map(|o| o.as_logged(game)).collect::<Vec<_>>(),
        );
    }
    fits.into_iter().find(|i| !taken.contains(i))
}

/// The places in `options`, in the list's order, of what a script's or a
/// setup line's `named` names: the options equal to it, or, for an object
/// no option equals, each trigger and replacement of that object offered.
fn named_by_script(options: &[DecisionOption], named: &DecisionOption) -> Vec<usize> {
    let equal: Vec<usize> = (0..options.len()).filter(|&i| options[i] == *named).collect();
    match named {
        DecisionOption::Object(id) if equal.is_empty() => {
            (0..options.len()).filter(|&i| options[i].effect_source() == Some(*id)).collect()
        }
        _ => equal,
    }
}

/// The positions in `options` of the options `chosen` names, each found by
/// [`index_of_option`] past those already found; every one must be offered.
fn indices_of_chosen_options(options: &[DecisionOption], game: &GameState, chosen: &[DecisionOption]) -> Vec<usize> {
    let mut found = Vec::new();
    for option in chosen {
        match index_of_option(options, game, option, &found) {
            Some(option_index) => found.push(option_index),
            None => panic!(
                "ScriptedDecisionProvider: {} is not offered: {:?}",
                option.as_logged(game),
                options.iter().map(|o| o.as_logged(game)).collect::<Vec<_>>()
            ),
        }
    }
    found
}

/// A decision provider that answers from a queue a test filled beforehand,
/// and fails the test when the engine asks anything the test did not expect.
///
/// A test queues one answer for each question it expects, in the order it
/// expects them (`expect_picks` and its siblings, one for each shape of
/// answer). Each time the engine asks, the provider takes the front of the
/// queue, fails the test unless the question asked is the variant that
/// answer was queued for, and hands the answer back as positions in the
/// engine's own list of options, found by what each option is. It keeps
/// every question it is asked for the test to read back, and when it is
/// dropped it fails the test if answers are left in the queue.
pub struct ScriptedDecisionProvider {
    answer_queue: RefCell<VecDeque<QueuedAnswer>>,
    /// The `per_bucket_mins` of every [`DecisionProvider::allocate`] this
    /// provider has answered, in prompt order — see [`Self::get_allocation_mins`].
    allocation_mins: RefCell<Vec<Vec<u64>>>,
    /// Every prompt's player and question, in prompt order — see
    /// [`Self::questions_asked`] and [`Self::questions_asked_with_player`].
    questions_asked_so_far: RefCell<Vec<(PlayerId, Question)>>,
    client_preferences_to_report: ClientPreferences,
}

impl ScriptedDecisionProvider {
    pub fn new() -> Self {
        ScriptedDecisionProvider {
            answer_queue: RefCell::new(VecDeque::new()),
            allocation_mins: RefCell::new(Vec::new()),
            questions_asked_so_far: RefCell::new(Vec::new()),
            client_preferences_to_report: ClientPreferences::default(),
        }
    }

    /// Report `client_preferences` for every seat, for a test that scripts
    /// what a seat is asked when its client is not an agent.
    pub fn with_client_preferences(mut self, client_preferences: ClientPreferences) -> Self {
        self.client_preferences_to_report = client_preferences;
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
    pub fn get_allocation_mins(&self) -> Vec<Vec<u64>> {
        self.allocation_mins.borrow().clone()
    }

    /// The kind of every prompt answered, in prompt order, with what each
    /// carried: a `ChooseXValue`'s values, a window's remaining cost. The
    /// queue matches a kind by its variant alone, so what a question offered
    /// is read here, as [`Self::get_allocation_mins`] reads a split's floors.
    pub fn questions_asked(&self) -> Vec<Question> {
        self.questions_asked_so_far.borrow().iter().map(|(_, question)| question.clone()).collect()
    }

    /// [`Self::questions_asked`] with the player each prompt asked, so a test can say
    /// who answered as well as what.
    pub fn questions_asked_with_player(&self) -> Vec<(PlayerId, Question)> {
        self.questions_asked_so_far.borrow().clone()
    }

    /// Enqueue a `pick_n` expectation naming the options to pick, so an engine
    /// change that lists them in another order breaks nothing. An empty list
    /// picks none.
    pub fn expect_picks(&self, question: Question, chosen: Vec<DecisionOption>) {
        self.answer_queue.borrow_mut().push_back(QueuedAnswer { expected_question: question, answer: ScriptedAnswer::Picks(chosen) });
    }

    /// Enqueue a yes to a yes-or-no question, which takes the one option
    /// offered: a "you may" whose option is an object the call that asks creates, a
    /// trigger's stack object or a token entering, which no script can name
    /// beforehand. Refused when more than one option is offered. A no is
    /// [`Self::expect_no`].
    pub fn expect_yes(&self, question: Question) {
        self.answer_queue.borrow_mut().push_back(QueuedAnswer {
            expected_question: question,
            answer: ScriptedAnswer::Yes,
        });
    }

    /// Enqueue a no to a yes-or-no question. Refused when more than one
    /// option is offered, as a yes is: picking none of several is
    /// `expect_picks` of nothing.
    pub fn expect_no(&self, question: Question) {
        self.answer_queue.borrow_mut().push_back(QueuedAnswer {
            expected_question: question,
            answer: ScriptedAnswer::No,
        });
    }

    /// Enqueue a `pick_number` expectation.
    pub fn expect_number(&self, question: Question, n: u64) {
        self.answer_queue.borrow_mut().push_back(QueuedAnswer {
            expected_question: question,
            answer: ScriptedAnswer::Number(n),
        });
    }

    /// Enqueue an allocate expectation that names every bucket the engine
    /// offers, in any order, with what it gets.
    pub fn expect_allocation(&self, question: Question, amounts: Vec<(DecisionOption, u64)>) {
        self.answer_queue.borrow_mut().push_back(QueuedAnswer {
            expected_question: question,
            answer: ScriptedAnswer::Allocation(amounts),
        });
    }

    /// Enqueue a `choose_ordering` expectation that names the items, first
    /// first.
    pub fn expect_order(&self, question: Question, order: Vec<DecisionOption>) {
        self.answer_queue.borrow_mut().push_back(QueuedAnswer { expected_question: question, answer: ScriptedAnswer::Order(order) });
    }

    /// Take the answer at the front of the queue. Panics if the queue is
    /// empty, or if the question asked is not the variant that answer was
    /// queued for: every question the engine asks needs its own queued answer.
    fn take_next_queued_answer(&self, player: PlayerId, question_asked: &Question, method_name: &str) -> ScriptedAnswer {
        self.questions_asked_so_far.borrow_mut().push((player, question_asked.clone()));
        let mut answer_queue = self.answer_queue.borrow_mut();
        let queued_answer = match answer_queue.pop_front() {
            Some(queued_answer) => queued_answer,
            None => panic!(
                "ScriptedDecisionProvider: unexpected {} call (kind: {:?}), no scripted response in queue",
                method_name, question_asked
            ),
        };

        assert_eq!(
            discriminant(&queued_answer.expected_question),
            discriminant(question_asked),
            "ScriptedDecisionProvider: kind mismatch — expected {:?}, got {:?}",
            queued_answer.expected_question,
            question_asked,
        );

        queued_answer.answer
    }

    /// Whether every queued answer has been asked for.
    pub fn answer_queue_is_empty(&self) -> bool {
        self.answer_queue.borrow().is_empty()
    }


    /// Expect a pass in each main phase of a turn where the active player
    /// holds a land and plays nothing. Those are the two priority points that
    /// offer more than `Pass`; every other one offers `Pass` alone, which the
    /// engine takes without asking (`engine::priority`).
    pub fn expect_a_pass_in_each_main_phase(&self) {
        for _ in 0..2 {
            self.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::Pass)]);
        }
    }
}

impl Drop for ScriptedDecisionProvider {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let remaining = self.answer_queue.borrow().len();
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
        question: &Question,
        _: &Reask,
        options: &[DecisionOption],
        _bounds: (usize, usize),
    ) -> Vec<usize> {
        match self.take_next_queued_answer(player, question, "pick_n") {
            ScriptedAnswer::Picks(chosen) => indices_of_chosen_options(options, game, &chosen),
            ScriptedAnswer::Yes => {
                assert_eq!(options.len(), 1, "ScriptedDecisionProvider: `expect_yes` answers a question that offers one option, and the engine offers {options:?}");
                vec![0]
            }
            ScriptedAnswer::No => {
                assert_eq!(options.len(), 1, "ScriptedDecisionProvider: `expect_no` answers a question that offers one option, and the engine offers {options:?}");
                Vec::new()
            }
            // A number answers a pick over numbers by value: CR 601.2b's X as
            // a set with a gap (`Question::ChooseXValue`).
            ScriptedAnswer::Number(n) => match options.iter().position(|option| matches!(option, DecisionOption::Number(offered) if *offered == n)) {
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
        question: &Question,
        _: &Reask,
        _min: u64,
        _max: u64,
    ) -> u64 {
        match self.take_next_queued_answer(player, question, "pick_number") {
            ScriptedAnswer::Number(n) => n,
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
        question: &Question,
        _: &Reask,
        _total: u64,
        buckets: &[DecisionOption],
        per_bucket_mins: &[u64],
        _per_bucket_maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        self.allocation_mins.borrow_mut().push(per_bucket_mins.to_vec());
        match self.take_next_queued_answer(player, question, "allocate") {
            ScriptedAnswer::Allocation(amounts) => {
                let named: Vec<DecisionOption> = amounts.iter().map(|(bucket, _)| bucket.clone()).collect();
                let bucket_indices = indices_of_chosen_options(buckets, game, &named);
                assert_eq!(
                    bucket_indices.len(),
                    buckets.len(),
                    "ScriptedDecisionProvider: the allocation names {} buckets, and the engine offers {:?}",
                    bucket_indices.len(),
                    buckets.iter().map(|bucket| bucket.as_logged(game)).collect::<Vec<_>>()
                );
                let mut allocation = vec![0; buckets.len()];
                for (&bucket_index, &(_, amount)) in bucket_indices.iter().zip(&amounts) {
                    allocation[bucket_index] = amount;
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
        question: &Question,
        _: &Reask,
        options_to_order: &[DecisionOption],
    ) -> Vec<usize> {
        match self.take_next_queued_answer(player, question, "choose_ordering") {
            ScriptedAnswer::Order(order) => indices_of_chosen_options(options_to_order, game, &order),
            other => panic!(
                "ScriptedDecisionProvider: choose_ordering called but scripted response is {:?}, expected an order",
                other
            ),
        }
    }

    fn client_preferences(&self, _player: PlayerId) -> ClientPreferences {
        self.client_preferences_to_report
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::registry::CardRegistry;
    use crate::engine::priority::PriorityResult;
    use crate::decision::question::{TriggerKind, TriggerToOrder, index_and_text_of_effective_ability};
    use crate::test_support::{put_in_hand, put_on_battlefield, setup_two_player_game};

    fn card(name: &str) -> std::sync::Arc<crate::objects::card_data::CardData> {
        CardRegistry::default_registry().create(name).unwrap()
    }

    /// A test's script can name the option it picks instead of its position.
    #[test]
    fn a_script_picks_an_option_by_what_it_is() {
        let mut game = setup_two_player_game();
        let forest = put_in_hand(&mut game, card("Forest"), 0);
        let seats = ScriptedDecisionProvider::new();
        seats.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::PlayLand(forest))]);
        assert_eq!(game.run_priority_round(&seats), Ok(PriorityResult::ActionTaken));
        assert!(game.battlefield.contains_key(&forest), "the Forest was played");
    }

    /// An allocation names each bucket with its amount, and an order names
    /// its items, so either is found wherever the engine lists them.
    #[test]
    fn a_script_allocates_and_orders_by_what_each_option_is() {
        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, card("Grizzly Bears"), 1);
        let wall = put_on_battlefield(&mut game, card("Wall of Stone"), 1);
        let listed = [DecisionOption::Object(wall), DecisionOption::Object(bears)];
        let seats = ScriptedDecisionProvider::new();
        let damage = Question::AssignCombatDamage { attacker_id: bears };
        seats.expect_allocation(damage.clone(), vec![(DecisionOption::Object(bears), 2), (DecisionOption::Object(wall), 1)]);
        let order = Question::OrderLibraryCards { source: None, to_bottom: false };
        seats.expect_order(order.clone(), vec![DecisionOption::Object(bears), DecisionOption::Object(wall)]);

        assert_eq!(seats.allocate(&game, 0, &damage, &Reask::No, 3, &listed, &[0, 0], None), vec![1, 2]);
        assert_eq!(seats.choose_ordering(&game, 0, &order, &Reask::No, &listed), vec![1, 0]);
    }

    /// An allocation that leaves a bucket out is refused fatally, as a replay
    /// diverges on one: the script would otherwise give it nothing without
    /// saying so.
    #[test]
    #[should_panic(expected = "the allocation names 1 buckets")]
    fn an_allocation_names_every_bucket() {
        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, card("Grizzly Bears"), 1);
        let wall = put_on_battlefield(&mut game, card("Wall of Stone"), 1);
        let seats = ScriptedDecisionProvider::new();
        let damage = Question::AssignCombatDamage { attacker_id: bears };
        seats.expect_allocation(damage.clone(), vec![(DecisionOption::Object(bears), 3)]);
        let listed = [DecisionOption::Object(wall), DecisionOption::Object(bears)];
        seats.allocate(&game, 0, &damage, &Reask::No, 3, &listed, &[0, 0], None);
    }

    /// Two equal options are one choice twice, as two alike costs are: a
    /// script naming the option twice takes both, in a pick and in an order.
    #[test]
    fn a_script_takes_two_equal_options_in_turn() {
        let game = setup_two_player_game();
        let twins = [DecisionOption::Number(2), DecisionOption::Number(2)];
        let seats = ScriptedDecisionProvider::new();
        let which = Question::ChooseReplacementEffectToApply { affected_object: None };
        seats.expect_picks(which.clone(), vec![DecisionOption::Number(2), DecisionOption::Number(2)]);
        let order = Question::OrderLibraryCards { source: None, to_bottom: false };
        seats.expect_order(order.clone(), vec![DecisionOption::Number(2), DecisionOption::Number(2)]);

        assert_eq!(seats.pick_n(&game, 0, &which.clone(), &Reask::No, &twins, (2, 2)), vec![0, 1]);
        assert_eq!(seats.choose_ordering(&game, 0, &order.clone(), &Reask::No, &twins), vec![0, 1]);

        // A test's recording provider finds what it names the same way.
        let twice = || [DecisionOption::Number(2), DecisionOption::Number(2)];
        let recording = crate::test_support::RecordingDecisionProvider::choosing(twice()).ordering(twice());
        assert_eq!(recording.pick_n(&game, 0, &which, &Reask::No, &twins, (2, 2)), vec![0, 1]);
        assert_eq!(recording.choose_ordering(&game, 0, &order, &Reask::No, &twins), vec![0, 1]);
    }

    /// A source names its one effect offered; naming a source that has two
    /// would mean whichever the engine lists first, so it is refused fatally.
    #[test]
    #[should_panic(expected = "different options offered")]
    fn a_source_with_two_effects_offered_needs_the_effect_named() {
        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, card("Grizzly Bears"), 0);
        let wall = put_on_battlefield(&mut game, card("Wall of Stone"), 0);
        let source = game.object_ref(bears).unwrap();
        let no_ability_of_the_bears = AbilityId::UNASSIGNED;
        let ability_on_object = index_and_text_of_effective_ability(&game, bears, no_ability_of_the_bears);
        let trigger_kind = TriggerKind::PrintedOrGranted { ability_definition: no_ability_of_the_bears, granted_by: None, ability_on_object };
        let triggered = |by| DecisionOption::TriggerToOrder(TriggerToOrder { trigger_source: source, trigger_kind: trigger_kind.clone(), objects_in_trigger_event: vec![by] });
        let seats = ScriptedDecisionProvider::new();
        let order = Question::OrderTriggers;
        seats.expect_order(order.clone(), vec![DecisionOption::Object(bears), DecisionOption::Object(bears)]);
        seats.choose_ordering(&game, 0, &order, &Reask::No, &[triggered(bears), triggered(wall)]);
    }

    /// A yes answers a yes-or-no question, which offers one option, and
    /// nothing that offers two.
    #[test]
    #[should_panic(expected = "answers a question that offers one option")]
    fn a_yes_is_refused_where_two_options_are_offered() {
        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, card("Grizzly Bears"), 0);
        let wall = put_on_battlefield(&mut game, card("Wall of Stone"), 0);
        let seats = ScriptedDecisionProvider::new();
        let may = Question::ApplyOptionalEffect { source: bears };
        seats.expect_yes(may.clone());
        let two = [DecisionOption::Object(bears), DecisionOption::Object(wall)];
        seats.pick_n(&game, 0, &may, &Reask::No, &two, (0, 1));
    }

    /// A no answers a yes-or-no question too, and nothing that offers two:
    /// picking none of several is `expect_picks` of nothing.
    #[test]
    #[should_panic(expected = "`expect_no` answers a question that offers one option")]
    fn a_no_is_refused_where_two_options_are_offered() {
        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, card("Grizzly Bears"), 0);
        let wall = put_on_battlefield(&mut game, card("Wall of Stone"), 0);
        let seats = ScriptedDecisionProvider::new();
        let may = Question::ApplyOptionalEffect { source: bears };
        seats.expect_no(may.clone());
        let two = [DecisionOption::Object(bears), DecisionOption::Object(wall)];
        seats.pick_n(&game, 0, &may, &Reask::No, &two, (0, 1));
    }
}
