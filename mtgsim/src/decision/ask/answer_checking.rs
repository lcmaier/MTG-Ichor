use crate::state::decision_log::{LoggedAnswer, LoggedDecision};
use crate::state::game_state::GameState;
use crate::engine::trace_records;
use crate::events::unasked::{Unasked, UnaskedAnswer};
use crate::types::ids::PlayerId;
use crate::decision::question::{DecisionContext, DecisionOption};
use crate::decision::provider::DecisionProvider;

/// The one allocation a forced split admits, or `None` when the player has
/// something to decide.
///
/// A split is forced in exactly three shapes: nothing left once every bucket
/// holds its minimum, nothing spare once every bucket holds its maximum, and
/// one bucket free to take whatever is left. Everything else admits two
/// allocations that differ by one unit moved between two free buckets.
///
/// **Both a guard and a counter.** [`allocate_unless_forced`] calls it to
/// answer without a prompt — a round trip for an answer the engine already
/// has costs the ratchet its numerator (`codebase-state.md` item 145) — and
/// [`validate_allocation`] calls it so the decision count cannot drift from
/// what is skipped.
///
/// **`None` is also every answer that is not well formed**, and that is load
/// bearing rather than defensive: an allocation this returns is used *without*
/// [`validate_allocation`] ever running, so anything it answers wrongly is
/// silent. A `None` falls through to the prompt and the validator, whose panic
/// a caller still gets when its minimums exceed the total, its one free bucket
/// cannot hold the remainder, or its bounds disagree. The generic split's
/// `can_pay` precondition is a `debug_assert`, so in a release fuzz run this is
/// the only thing standing between a caller bug and an unpayable split that
/// `ManaPool::pay` refuses and CR 601.2 rewinds — `codebase-state.md` 16c's
/// failure, which this guard must not reintroduce.
pub(crate) fn forced_allocation(
    total: u64,
    per_bucket_mins: &[u64],
    per_bucket_maxs: Option<&[u64]>,
) -> Option<Vec<u64>> {
    if let Some(maxs) = per_bucket_maxs
        && (maxs.len() != per_bucket_mins.len()
            || per_bucket_mins.iter().zip(maxs).any(|(lo, hi)| lo > hi))
    {
        return None;
    }
    // More owed to the minimums than there is to give: infeasible, and the sum
    // assertion names it.
    let slack = total.checked_sub(per_bucket_mins.iter().sum())?;
    if slack == 0 {
        return Some(per_bucket_mins.to_vec());
    }
    let headroom = |i: usize| {
        per_bucket_maxs.map_or(u64::MAX, |maxs| maxs[i].saturating_sub(per_bucket_mins[i]))
    };
    let free: Vec<usize> = (0..per_bucket_mins.len()).filter(|&i| headroom(i) > 0).collect();
    if free.len() == 1 {
        // Only when it actually fits; a bucket asked for more than its maximum
        // is the caller's bug and belongs in the validator's message.
        if headroom(free[0]) < slack {
            return None;
        }
        let mut alloc = per_bucket_mins.to_vec();
        alloc[free[0]] += slack;
        return Some(alloc);
    }
    // Saturating: the trample split's unbounded buckets are `u64::MAX`, and a
    // plain sum of two of them overflows before it can fail the comparison.
    if let Some(maxs) = per_bucket_maxs
        && free.iter().map(|&i| headroom(i)).fold(0u64, u64::saturating_add) == slack
    {
        return Some(maxs.to_vec());
    }
    None
}

/// A `pick_n` among `options` within `bounds`: the one legal answer
/// [`forced_pick`] finds, given without asking and recorded for the game's log,
/// or else the provider's, validated. `asking` names the question in a
/// refusal.
pub(super) fn pick_n_unless_forced(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    ctx: DecisionContext,
    options: &[DecisionOption],
    bounds: (usize, usize),
    asking: &str,
) -> Vec<usize> {
    if let Some(forced) = forced_pick(options.len(), bounds) {
        game.note_unasked(player, Unasked::OneLegalAnswer, || {
            (ctx.kind, UnaskedAnswer::Picks(forced.iter().map(|&i| options[i].clone()).collect()))
        });
        return forced;
    }
    let picked = dp.pick_n(game, player, &ctx, options, bounds);
    validate_pick_n(&picked, options, bounds, asking, game, player, &ctx);
    picked
}

/// An `allocate` of `total` across `buckets`: the one split
/// [`forced_allocation`] finds, given without asking and recorded, or else the
/// provider's, validated. A total of zero divides nothing and is not recorded.
pub(super) fn allocate_unless_forced(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    ctx: DecisionContext,
    total: u64,
    buckets: &[DecisionOption],
    per_bucket_mins: &[u64],
    per_bucket_maxs: Option<&[u64]>,
    asking: &str,
) -> Vec<u64> {
    if let Some(alloc) = forced_allocation(total, per_bucket_mins, per_bucket_maxs) {
        if total > 0 {
            game.note_unasked(player, Unasked::OneLegalAnswer, || {
                (ctx.kind, UnaskedAnswer::Allocation(buckets.iter().cloned().zip(alloc.iter().copied()).collect()))
            });
        }
        return alloc;
    }
    let alloc = dp.allocate(game, player, &ctx, total, buckets, per_bucket_mins, per_bucket_maxs);
    validate_allocation(&alloc, buckets, total, per_bucket_mins, per_bucket_maxs, asking, game, player, &ctx);
    alloc
}

/// Validate pick_n response: indices in range, no duplicates, count in bounds
/// — and record the prompt, because this is the decision boundary.
///
/// **The trace sink's fifth emit point** (`codebase-state.md` "Before
/// Triggered abilities" item 5, A4h): the four validators run exactly once
/// per prompt with the list and the bounds in scope, which is item 138's
/// argument for the decision count and the same one for the record. The
/// record is written before the checks so a bad answer is on the record
/// beside the panic that names it. Its payload is item 141's rule
/// rehearsed: the `DecisionKind` variant and its subject, the options by id,
/// the bounds and the answer — never an engine AST.
pub(super) fn validate_pick_n(
    indices: &[usize],
    options: &[DecisionOption],
    bounds: (usize, usize),
    context_desc: &str,
    game: &GameState,
    player: PlayerId,
    ctx: &DecisionContext,
) {
    game.trace(|| {
        let mut r = trace_records::decision("pick_n", player, ctx, options);
        r.field_u64s("bounds", &[bounds.0 as u64, bounds.1 as u64]);
        r.field_usizes("answer", indices);
        r
    });
    if let Err(why) = pick_fits(indices, options.len(), bounds) {
        panic!("ask_{context_desc}: DP returned {why}");
    }
    let forced = forced_pick(options.len(), bounds).is_some();
    if !forced {
        game.diagnostics.record_decision();
    }
    game.log_decision(LoggedDecision { player, kind: &ctx.kind, options, answer: LoggedAnswer::Picks(indices), forced });
}

/// Whether `indices` answers a `pick_n` of `options_len` options within
/// `bounds`: a count in bounds, each in range, none twice. What the validator
/// asserts and a replay checks before it answers (`state::decision_log::Replay`), so neither
/// keeps a copy.
pub(crate) fn pick_fits(indices: &[usize], options_len: usize, bounds: (usize, usize)) -> Result<(), String> {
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

/// The one legal answer a `pick_n` has, or `None` when it has two or more:
/// one only when the count is fixed and admits one combination, take none or
/// take every option, so a lone candidate offered as "take it or not" is a
/// decision and a forced list is not, whichever way the caller spelled it.
pub(crate) fn forced_pick(options_len: usize, bounds: (usize, usize)) -> Option<Vec<usize>> {
    match bounds {
        (0, 0) => Some(Vec::new()),
        (min, max) if min == max && min == options_len => Some((0..options_len).collect()),
        _ => None,
    }
}

/// Validate pick_number response: value in range.
///
/// When `GameNumber` replaces `u64` for symbolic values (`backlog.md` §2.28,
/// the loop-shortcut capture), this becomes `GameNumber::gte`/`lte` rather
/// than an integer comparison.
pub(super) fn validate_pick_number(
    value: u64,
    min: u64,
    max: u64,
    context_desc: &str,
    game: &GameState,
    player: PlayerId,
    ctx: &DecisionContext,
) {
    game.trace(|| {
        let mut r = trace_records::decision("pick_number", player, ctx, &[]);
        r.field_u64("min", min);
        r.field_u64("max", max);
        r.field_u64("answer", value);
        r
    });
    if let Err(why) = number_fits(value, min, max) {
        panic!("ask_{context_desc}: DP returned {why}");
    }
    let forced = forced_number(min, max).is_some();
    if !forced {
        game.diagnostics.record_decision();
    }
    game.log_decision(LoggedDecision { player, kind: &ctx.kind, options: &[], answer: LoggedAnswer::Number(value), forced });
}

/// Whether `value` answers a `pick_number` over `[min, max]`; shared as
/// [`pick_fits`] is.
pub(crate) fn number_fits(value: u64, min: u64, max: u64) -> Result<(), String> {
    if value < min || value > max {
        return Err(format!("{value} but range is [{min}, {max}]"));
    }
    Ok(())
}

/// The one number a `pick_number` admits, or `None`: one number to name is
/// no decision.
pub(crate) fn forced_number(min: u64, max: u64) -> Option<u64> {
    (max <= min).then_some(min)
}

/// Validate allocate response: length matches buckets, sum equals total,
/// each bucket >= its per-bucket minimum and <= its per-bucket maximum.
pub(super) fn validate_allocation(
    alloc: &[u64],
    buckets: &[DecisionOption],
    total: u64,
    per_bucket_mins: &[u64],
    per_bucket_maxs: Option<&[u64]>,
    context_desc: &str,
    game: &GameState,
    player: PlayerId,
    ctx: &DecisionContext,
) {
    game.trace(|| {
        let mut r = trace_records::decision("allocate", player, ctx, buckets);
        r.field_u64("total", total);
        r.field_u64s("mins", per_bucket_mins);
        match per_bucket_maxs {
            Some(maxs) => r.field_u64s("maxs", maxs),
            None => r.key("maxs").null(),
        };
        r.field_u64s("answer", alloc);
        r
    });
    assert_eq!(
        per_bucket_mins.len(),
        buckets.len(),
        "ask_{}: per_bucket_mins length {} != buckets length {}",
        context_desc,
        per_bucket_mins.len(),
        buckets.len(),
    );
    if let Some(maxs) = per_bucket_maxs {
        assert_eq!(
            maxs.len(),
            buckets.len(),
            "ask_{}: per_bucket_maxs length {} != buckets length {}",
            context_desc,
            maxs.len(),
            buckets.len(),
        );
    }
    if let Err(why) = allocation_fits(alloc, total, per_bucket_mins, per_bucket_maxs) {
        panic!("ask_{context_desc}: DP {why}");
    }
    // Off the same predicate the callers skip on, so a prompt that reached
    // here had two or more legal allocations.
    let forced = forced_allocation(total, per_bucket_mins, per_bucket_maxs).is_some();
    if !forced {
        game.diagnostics.record_decision();
    }
    game.log_decision(LoggedDecision { player, kind: &ctx.kind, options: buckets, answer: LoggedAnswer::Allocation(alloc), forced });
}

/// Whether `alloc` answers an `allocate` of `total` across buckets with these
/// bounds, one entry a bucket; shared as [`pick_fits`] is. The bounds' own
/// lengths are the caller's, and [`validate_allocation`] asserts them first.
pub(crate) fn allocation_fits(alloc: &[u64], total: u64, per_bucket_mins: &[u64], per_bucket_maxs: Option<&[u64]>) -> Result<(), String> {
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

/// Validate choose_ordering response: valid permutation of 0..items_len.
///
/// Checks length, index range, and uniqueness. By the pigeonhole principle,
/// N unique values each in [0, N) IS a permutation of 0..N, so no explicit
/// "sequential" check is needed.
pub(super) fn validate_ordering(
    order: &[usize],
    items: &[DecisionOption],
    context_desc: &str,
    game: &GameState,
    player: PlayerId,
    ctx: &DecisionContext,
) {
    game.trace(|| {
        let mut r = trace_records::decision("choose_ordering", player, ctx, items);
        r.field_usizes("answer", order);
        r
    });
    if let Err(why) = order_fits(order, items.len()) {
        panic!("ask_{context_desc}: DP returned {why}");
    }
    let forced = forced_order(items.len()).is_some();
    if !forced {
        game.diagnostics.record_decision();
    }
    game.log_decision(LoggedDecision { player, kind: &ctx.kind, options: items, answer: LoggedAnswer::Order(order), forced });
}

/// Whether `order` is a permutation of `0..items_len`; shared as
/// [`pick_fits`] is. N distinct indices each below N are a permutation, so
/// nothing checks the sequence itself.
pub(crate) fn order_fits(order: &[usize], items_len: usize) -> Result<(), String> {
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

/// The one order a `choose_ordering` admits, or `None`: one item has one
/// order.
pub(crate) fn forced_order(items_len: usize) -> Option<Vec<usize>> {
    (items_len < 2).then(|| (0..items_len).collect())
}
