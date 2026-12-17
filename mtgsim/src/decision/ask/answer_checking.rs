use crate::state::decision_log::{LoggedAnswer, LoggedDecision};
use crate::state::game_state::GameState;
use crate::engine::trace_records;
use crate::events::unasked::{Unasked, UnaskedAnswer};
use crate::oracle::x_values::OfferedNumbers;
use crate::types::ids::PlayerId;
use crate::decision::question::{Question, Reask, DecisionOption};
use crate::decision::provider::DecisionProvider;

/// Who answers a question, found before anyone is asked it: the engine,
/// where the rules leave one legal answer, or the seat's decision provider.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum WhoAnswers<T> {
    /// The engine gives the answer itself: exactly one is legal.
    Engine {
        /// That answer.
        only_legal_answer: T,
    },
    /// Two or more answers are legal, so the decision provider answers, at the
    /// decision boundary. [`who_answers_allocation`] also says this of a
    /// request that is not well formed.
    DecisionProvider,
}

/// Whether a split has one legal allocation, and which: `DecisionProvider`
/// when the player has something to decide.
///
/// A split has one legal allocation in exactly three shapes: nothing left once every bucket
/// holds its minimum, nothing spare once every bucket holds its maximum, and
/// one bucket free to take whatever is left. Everything else admits two
/// allocations that differ by one unit moved between two free buckets.
///
/// **Both a guard and a counter.** [`answer_allocate`] calls it to
/// answer without a prompt — a round trip for an answer the engine already
/// has costs the ratchet its numerator — and
/// [`allocate_at_decision_boundary`] calls it so the decision count cannot
/// drift from what is skipped.
///
/// **`DecisionProvider` is also every request that is not well formed**, and that is load
/// bearing rather than defensive: an allocation this returns is used *without*
/// [`try_validate_allocation`] ever running, so anything it answers wrongly is
/// silent. A `DecisionProvider` falls through to the decision boundary, whose panic
/// a caller still gets when its minimums exceed the total, its one free bucket
/// cannot hold the remainder, or its bounds disagree. The generic split's
/// `can_pay` precondition is a `debug_assert`, so in a release fuzz run this is
/// the only thing standing between a caller bug and an unpayable split that
/// `ManaPool::pay` refuses and CR 601.2 rewinds, a failure this guard must
/// not reintroduce.
pub(crate) fn who_answers_allocation(
    total: u64,
    per_bucket_mins: &[u64],
    per_bucket_maxs: Option<&[u64]>,
) -> WhoAnswers<Vec<u64>> {
    if let Some(maxs) = per_bucket_maxs
        && (maxs.len() != per_bucket_mins.len()
            || per_bucket_mins.iter().zip(maxs).any(|(lo, hi)| lo > hi))
    {
        return WhoAnswers::DecisionProvider;
    }
    // More owed to the minimums than there is to give: infeasible, and the sum
    // assertion names it.
    let Some(slack) = total.checked_sub(per_bucket_mins.iter().sum()) else {
        return WhoAnswers::DecisionProvider;
    };
    if slack == 0 {
        return WhoAnswers::Engine { only_legal_answer: per_bucket_mins.to_vec() };
    }
    let headroom = |i: usize| {
        per_bucket_maxs.map_or(u64::MAX, |maxs| maxs[i].saturating_sub(per_bucket_mins[i]))
    };
    let free: Vec<usize> = (0..per_bucket_mins.len()).filter(|&i| headroom(i) > 0).collect();
    if free.len() == 1 {
        // Only when it actually fits; a bucket asked for more than its maximum
        // is the caller's bug and belongs in the validator's message.
        if headroom(free[0]) < slack {
            return WhoAnswers::DecisionProvider;
        }
        let mut alloc = per_bucket_mins.to_vec();
        alloc[free[0]] += slack;
        return WhoAnswers::Engine { only_legal_answer: alloc };
    }
    // Saturating: the trample split's unbounded buckets are `u64::MAX`, and a
    // plain sum of two of them overflows before it can fail the comparison.
    if let Some(maxs) = per_bucket_maxs
        && free.iter().map(|&i| headroom(i)).fold(0u64, u64::saturating_add) == slack
    {
        return WhoAnswers::Engine { only_legal_answer: maxs.to_vec() };
    }
    WhoAnswers::DecisionProvider
}

/// A `pick_n` among `options` within `bounds`: the one legal answer
/// [`who_answers_pick_n`] finds, given without asking and recorded for the game's log,
/// or else the provider's, from [`pick_n_at_decision_boundary`].
pub(super) fn answer_pick_n(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    question: Question,
    options: &[DecisionOption],
    bounds: (usize, usize),
) -> Vec<usize> {
    match who_answers_pick_n(options.len(), bounds) {
        WhoAnswers::Engine { only_legal_answer: picks } => {
            game.note_unasked(player, Unasked::OneLegalAnswer, || {
                (question, UnaskedAnswer::Picks(picks.iter().map(|&i| options[i].clone()).collect()))
            });
            picks
        }
        WhoAnswers::DecisionProvider => pick_n_at_decision_boundary(dp, game, player, &question, &Reask::No, options, bounds),
    }
}

/// An `allocate` of `total` across `buckets`: the one split
/// [`who_answers_allocation`] finds, given without asking and recorded, or else the
/// provider's, from [`allocate_at_decision_boundary`]. A total of zero
/// divides nothing and is not recorded.
pub(super) fn answer_allocate(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    question: Question,
    total: u64,
    buckets: &[DecisionOption],
    per_bucket_mins: &[u64],
    per_bucket_maxs: Option<&[u64]>,
) -> Vec<u64> {
    match who_answers_allocation(total, per_bucket_mins, per_bucket_maxs) {
        WhoAnswers::Engine { only_legal_answer: alloc } => {
            if total > 0 {
                game.note_unasked(player, Unasked::OneLegalAnswer, || {
                    (question, UnaskedAnswer::Allocation(buckets.iter().cloned().zip(alloc.iter().copied()).collect()))
                });
            }
            alloc
        }
        WhoAnswers::DecisionProvider => allocate_at_decision_boundary(dp, game, player, &question, &Reask::No, total, buckets, per_bucket_mins, per_bucket_maxs),
    }
}

/// One of `offered_numbers`, asked of `player` as the question `asked_as` makes of
/// them. One value is answered unasked, and recorded.
pub(super) fn answer_pick_number(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    offered_numbers: OfferedNumbers,
    asked_as: impl FnOnce(Box<OfferedNumbers>) -> Question,
) -> u64 {
    if offered_numbers.has_one_value() {
        let only = offered_numbers.at_least();
        game.note_unasked(player, Unasked::OneLegalAnswer, || (asked_as(Box::new(offered_numbers)), UnaskedAnswer::Number(only)));
        return only;
    }
    let question = asked_as(Box::new(offered_numbers.clone()));
    pick_number_from_offered_numbers(dp, game, player, &question, offered_numbers)
}

/// One number of `offered`, asked as `question`: an interval is a `pick_number`;
/// a set with a gap, which only a rule cuts, a `pick_n` over its numbers.
fn pick_number_from_offered_numbers(dp: &dyn DecisionProvider, game: &GameState, player: PlayerId, question: &Question, offered: OfferedNumbers) -> u64 {
    match offered {
        OfferedNumbers::Interval { at_least, at_most } => {
            pick_number_at_decision_boundary(dp, game, player, question, &Reask::No, at_least, at_most)
        }
        OfferedNumbers::Set(values) => {
            let options: Vec<DecisionOption> = values.iter().map(|&x| DecisionOption::Number(x)).collect();
            let index = pick_n_at_decision_boundary(dp, game, player, question, &Reask::No, &options, (1, 1));
            values[index[0]]
        }
        // No most: the question's kind says so, and the range asked ends at
        // the largest number there is. How far up to go is the answerer's.
        OfferedNumbers::NoTop { at_least } => {
            pick_number_at_decision_boundary(dp, game, player, question, &Reask::No, at_least, u64::MAX)
        }
    }
}

/// A `pick_n` at the decision boundary, where the engine hands a question to
/// the provider and takes its answer back: the provider is asked, and its
/// answer is traced, refused with a panic if it is malformed
/// ([`try_validate_pick_n`]), counted and logged, in that order. Every
/// `pick_n` the engine puts to a provider goes through here.
///
/// **One of the trace sink's emit points**: the four functions at the
/// boundary run exactly once per prompt with the list and the bounds in
/// scope, which is why the decision count is kept here and why the record is
/// written here. The record is written before the check so a bad answer is on
/// the record beside the panic that names it. Its payload names things by id:
/// the `Question` variant and its referenced object, the options by id, the
/// bounds and the answer — never an engine AST.
pub(super) fn pick_n_at_decision_boundary(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    question: &Question,
    reask: &Reask,
    options: &[DecisionOption],
    bounds: (usize, usize),
) -> Vec<usize> {
    let picks = dp.pick_n(game, player, question, reask, options, bounds);
    game.trace(|| {
        let mut r = trace_records::decision("pick_n", player, question, reask, options);
        r.field_u64s("bounds", &[bounds.0 as u64, bounds.1 as u64]);
        r.field_usizes("answer", &picks);
        r
    });
    if let Err(why) = try_validate_pick_n(&picks, options.len(), bounds) {
        panic!("{}: DP returned {why}", question.as_str());
    }
    let only_legal = matches!(who_answers_pick_n(options.len(), bounds), WhoAnswers::Engine { .. });
    record_decision_and_log_answer(game, player, question, options, LoggedAnswer::Picks(&picks), only_legal);
    picks
}

/// The decision boundary's books, kept by each of the four functions at it: a
/// prompt with two or more legal answers counted as a decision, and every
/// answer logged with whether it was `only_legal`.
fn record_decision_and_log_answer(game: &GameState, player: PlayerId, question: &Question, options: &[DecisionOption], answer: LoggedAnswer, only_legal: bool) {
    if !only_legal {
        game.diagnostics.record_decision();
    }
    game.log_decision(LoggedDecision { player, question, options, answer, only_legal });
}

/// Whether `indices` answers a `pick_n` of `options_len` options within
/// `bounds`: a count in bounds, each index in range, no index twice. A mode
/// chosen twice (CR 700.2d) is no exception: both copies are inside one
/// option, a group of modes. What [`pick_n_at_decision_boundary`] panics on
/// and a replay checks before it answers (`state::decision_log::Replay`), so
/// neither keeps a copy.
pub(crate) fn try_validate_pick_n(indices: &[usize], options_len: usize, bounds: (usize, usize)) -> Result<(), String> {
    if indices.len() < bounds.0 || indices.len() > bounds.1 {
        return Err(format!("{} selections, expected {}-{}", indices.len(), bounds.0, bounds.1));
    }
    for (i, &idx) in indices.iter().enumerate() {
        if idx >= options_len {
            return Err(format!("index {idx} but only {options_len} options available"));
        }
        if indices[..i].contains(&idx) {
            return Err(format!("duplicate index {idx}"));
        }
    }
    Ok(())
}

/// Whether a `pick_n` has one legal answer, and which: one only when the
/// count is fixed and admits one combination, pick none or pick every option,
/// so a lone candidate offered as a yes or no is a decision and a list
/// that must be picked whole is not, whichever way the caller spelled it.
pub(crate) fn who_answers_pick_n(options_len: usize, bounds: (usize, usize)) -> WhoAnswers<Vec<usize>> {
    match bounds {
        (0, 0) => WhoAnswers::Engine { only_legal_answer: Vec::new() },
        (min, max) if min == max && min == options_len => WhoAnswers::Engine { only_legal_answer: (0..options_len).collect() },
        _ => WhoAnswers::DecisionProvider,
    }
}

/// A `pick_number` at the decision boundary, as
/// [`pick_n_at_decision_boundary`] is a `pick_n`: asked, traced, refused with
/// a panic if out of range ([`try_validate_pick_number`]), counted and logged.
pub(super) fn pick_number_at_decision_boundary(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    question: &Question,
    reask: &Reask,
    min: u64,
    max: u64,
) -> u64 {
    let value = dp.pick_number(game, player, question, reask, min, max);
    game.trace(|| {
        let mut r = trace_records::decision("pick_number", player, question, reask, &[]);
        r.field_u64("min", min);
        r.field_u64("max", max);
        r.field_u64("answer", value);
        r
    });
    if let Err(why) = try_validate_pick_number(value, min, max) {
        panic!("{}: DP returned {why}", question.as_str());
    }
    let only_legal = matches!(who_answers_pick_number(min, max), WhoAnswers::Engine { .. });
    record_decision_and_log_answer(game, player, question, &[], LoggedAnswer::Number(value), only_legal);
    value
}

/// Whether `value` answers a `pick_number` over `[min, max]`; shared as
/// [`try_validate_pick_n`] is.
///
/// When `GameNumber` replaces `u64` for symbolic values (the loop-shortcut
/// capture), this becomes `GameNumber::gte`/`lte` rather than an integer
/// comparison.
pub(crate) fn try_validate_pick_number(value: u64, min: u64, max: u64) -> Result<(), String> {
    if value < min || value > max {
        return Err(format!("{value} but range is [{min}, {max}]"));
    }
    Ok(())
}

/// Whether a `pick_number` admits one number, and which: one number to name
/// is no decision.
pub(crate) fn who_answers_pick_number(min: u64, max: u64) -> WhoAnswers<u64> {
    if max <= min { WhoAnswers::Engine { only_legal_answer: min } } else { WhoAnswers::DecisionProvider }
}

/// An `allocate` at the decision boundary, as
/// [`pick_n_at_decision_boundary`] is a `pick_n`: asked, traced, refused with
/// a panic if it does not add up within its bounds
/// ([`try_validate_allocation`]), counted and logged. The caller's own
/// bounds are asserted here too, one entry a bucket.
pub(super) fn allocate_at_decision_boundary(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    question: &Question,
    reask: &Reask,
    total: u64,
    buckets: &[DecisionOption],
    per_bucket_mins: &[u64],
    per_bucket_maxs: Option<&[u64]>,
) -> Vec<u64> {
    let alloc = dp.allocate(game, player, question, reask, total, buckets, per_bucket_mins, per_bucket_maxs);
    game.trace(|| {
        let mut r = trace_records::decision("allocate", player, question, reask, buckets);
        r.field_u64("total", total);
        r.field_u64s("mins", per_bucket_mins);
        match per_bucket_maxs {
            Some(maxs) => r.field_u64s("maxs", maxs),
            None => r.key("maxs").null(),
        };
        r.field_u64s("answer", &alloc);
        r
    });
    assert_eq!(
        per_bucket_mins.len(),
        buckets.len(),
        "{}: per_bucket_mins length {} != buckets length {}",
        question.as_str(),
        per_bucket_mins.len(),
        buckets.len(),
    );
    if let Some(maxs) = per_bucket_maxs {
        assert_eq!(
            maxs.len(),
            buckets.len(),
            "{}: per_bucket_maxs length {} != buckets length {}",
            question.as_str(),
            maxs.len(),
            buckets.len(),
        );
    }
    if let Err(why) = try_validate_allocation(&alloc, total, per_bucket_mins, per_bucket_maxs) {
        panic!("{}: DP {why}", question.as_str());
    }
    // Off the same predicate the callers skip on, so a prompt that reached
    // here had two or more legal allocations.
    let only_legal = matches!(who_answers_allocation(total, per_bucket_mins, per_bucket_maxs), WhoAnswers::Engine { .. });
    record_decision_and_log_answer(game, player, question, buckets, LoggedAnswer::Allocation(&alloc), only_legal);
    alloc
}

/// Whether `alloc` answers an `allocate` of `total` across buckets with these
/// bounds, one entry a bucket; shared as [`try_validate_pick_n`] is. The bounds' own
/// lengths are the caller's, and [`allocate_at_decision_boundary`] asserts them first.
pub(crate) fn try_validate_allocation(alloc: &[u64], total: u64, per_bucket_mins: &[u64], per_bucket_maxs: Option<&[u64]>) -> Result<(), String> {
    if alloc.len() != per_bucket_mins.len() {
        return Err(format!("returned {} allocations but {} buckets provided", alloc.len(), per_bucket_mins.len()));
    }
    let sum: u64 = alloc.iter().sum();
    if sum != total {
        return Err(format!("allocation sum is {sum} but total should be {total}"));
    }
    for (i, &val) in alloc.iter().enumerate() {
        if val < per_bucket_mins[i] {
            return Err(format!("allocated {val} to bucket {i} but minimum is {}", per_bucket_mins[i]));
        }
        if let Some(max) = per_bucket_maxs.map(|maxs| maxs[i])
            && val > max
        {
            return Err(format!("allocated {val} to bucket {i} but maximum is {max}"));
        }
    }
    Ok(())
}

/// A `choose_ordering` at the decision boundary, as
/// [`pick_n_at_decision_boundary`] is a `pick_n`: asked, traced, refused with
/// a panic if it is not a permutation ([`try_validate_ordering`]), counted
/// and logged.
pub(super) fn choose_ordering_at_decision_boundary(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    question: &Question,
    reask: &Reask,
    options_to_order: &[DecisionOption],
) -> Vec<usize> {
    let order = dp.choose_ordering(game, player, question, reask, options_to_order);
    game.trace(|| {
        let mut r = trace_records::decision("choose_ordering", player, question, reask, options_to_order);
        r.field_usizes("answer", &order);
        r
    });
    if let Err(why) = try_validate_ordering(&order, options_to_order.len()) {
        panic!("{}: DP returned {why}", question.as_str());
    }
    let only_legal = matches!(who_answers_ordering(options_to_order.len()), WhoAnswers::Engine { .. });
    record_decision_and_log_answer(game, player, question, options_to_order, LoggedAnswer::Order(&order), only_legal);
    order
}

/// Whether `order` is a permutation of `0..items_len`; shared as
/// [`try_validate_pick_n`] is. N distinct indices each below N are a permutation, so
/// nothing checks the sequence itself.
pub(crate) fn try_validate_ordering(order: &[usize], items_len: usize) -> Result<(), String> {
    if order.len() != items_len {
        return Err(format!("{} indices but {items_len} items to order", order.len()));
    }
    let mut seen = vec![false; items_len];
    for &idx in order {
        if idx >= items_len {
            return Err(format!("index {idx} but only {items_len} items"));
        }
        if seen[idx] {
            return Err(format!("duplicate index {idx} in ordering"));
        }
        seen[idx] = true;
    }
    Ok(())
}

/// Whether a `choose_ordering` admits one order, and which: one option has
/// one order. No asker sends an order of fewer than two options, so in a game
/// this answers `DecisionProvider`.
pub(crate) fn who_answers_ordering(items_len: usize) -> WhoAnswers<Vec<usize>> {
    if items_len < 2 { WhoAnswers::Engine { only_legal_answer: (0..items_len).collect() } } else { WhoAnswers::DecisionProvider }
}
