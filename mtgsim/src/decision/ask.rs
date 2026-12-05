//! Typed `ask_*` free functions — the engine-side bridge to the 4-primitive
//! `DecisionProvider` trait.
//!
//! Each function:
//! 1. Constructs a `DecisionContext` with the appropriate `DecisionKind`
//! 2. Packs options into `Vec<DecisionOption>`
//! 3. Calls the appropriate DP primitive (`pick_n`, `pick_number`, `allocate`, `choose_ordering`)
//! 4. Validates the response (bounds, count, sum, permutation)
//! 5. Unpacks indices back into typed results
//!
//! Engine call sites and tests use these exclusively — never raw DP methods.
//!
//! **A prompt with one legal answer is not asked.** No CR rule says so: the
//! claim is the engine's, that such a question gets that answer from any
//! provider, so asking changes nothing (`plans/elisions.md` §2). Every one is
//! decided here, by the predicate the decision count uses: a pick through
//! [`pick_n_unless_forced`], a split through [`allocate_unless_forced`], and X
//! through `XOffer::has_one_value`. Each is recorded for the game's log
//! (`events::unasked`). Out of process each would be a round trip for an
//! answer the engine already has, spending CPU against the ratchet's numerator
//! without producing a decision to count (`codebase-state.md` item 145).
//!
//! The four `validate_*` helpers also carry `codebase-state.md` item 138's
//! **decision** count — a prompt with two or more legal answers, the unit
//! `engineering-practices.md#the-budget`'s ratchet reads CPU in. They are where
//! it belongs rather than in the 25 bodies: each runs exactly once per prompt,
//! with the candidate list and the bounds both in scope, so "two or more
//! answers" is decided once per primitive rather than once per caller.

use std::collections::HashMap;

use crate::decision::question::ChoiceMetadata;
use crate::state::battlefield::AttackTarget;
use crate::state::decision_log::{LoggedAnswer, LoggedDecision};
use crate::state::diagnostics::Diagnostics;
use crate::state::game_state::GameState;
use crate::engine::trace_records;
use crate::events::unasked::{Unasked, UnaskedAnswer};
use crate::types::card_types::{CardType, CreatureType};
use crate::types::colors::Color;
use crate::types::costs::{AdditionalCost, AlternativeCost, Cost};
use crate::types::effects::{EffectRecipient, ModeIndex, ObjectValue};
use crate::types::ids::{AbilityId, IdSet, ObjectId, ObjectOrPlayerId, ObjectRef, PlayerId};
use crate::types::mana::{ManaCost, ManaType};
use crate::oracle::x_values::{LegalXValues, XOffer};

use super::question::{
    numbers_in_option_order, AmountOf, DecisionContext, DecisionKind, DecisionOption, CostPart, EntryOffer, EntryRole, Rejection, TotalLimit,
};
use super::provider::{DecisionProvider, PriorityAction};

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
fn pick_n_unless_forced(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    ctx: DecisionContext,
    options: &[DecisionOption],
    bounds: (usize, usize),
    asking: &str,
) -> Vec<usize> {
    if let Some(only) = forced_pick(options.len(), bounds) {
        game.note_unasked(player, Unasked::OneLegalAnswer, || {
            (ctx.kind, UnaskedAnswer::Picks(only.iter().map(|&i| options[i].clone()).collect()))
        });
        return only;
    }
    let picked = dp.pick_n(game, player, &ctx, options, bounds);
    validate_pick_n(&picked, options, bounds, asking, game, player, &ctx);
    picked
}

/// An `allocate` of `total` across `buckets`: the one split
/// [`forced_allocation`] finds, given without asking and recorded, or else the
/// provider's, validated. A total of zero divides nothing and is not recorded.
fn allocate_unless_forced(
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

// ===========================================================================
// Validation helpers
// ===========================================================================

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
fn validate_pick_n(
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
    let decision = check_pick_n(indices, options.len(), bounds, context_desc, &game.diagnostics);
    game.log_decision(LoggedDecision { player, kind: &ctx.kind, options, answer: LoggedAnswer::Picks(indices), forced: !decision });
}

/// [`validate_pick_n`]'s checks, without the record; whether the prompt had
/// a second legal answer.
fn check_pick_n(
    indices: &[usize],
    options_len: usize,
    bounds: (usize, usize),
    context_desc: &str,
    diagnostics: &Diagnostics,
) -> bool {
    if let Err(why) = pick_fits(indices, options_len, bounds) {
        panic!("ask_{context_desc}: DP returned {why}");
    }
    // Item 138's decision count.
    let decision = forced_pick(options_len, bounds).is_none();
    if decision {
        diagnostics.record_decision();
    }
    decision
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
fn validate_pick_number(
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
    let decision = check_pick_number(value, min, max, context_desc, &game.diagnostics);
    game.log_decision(LoggedDecision { player, kind: &ctx.kind, options: &[], answer: LoggedAnswer::Number(value), forced: !decision });
}

/// [`validate_pick_number`]'s checks, without the record; whether the prompt
/// had a second legal answer.
fn check_pick_number(
    value: u64,
    min: u64,
    max: u64,
    context_desc: &str,
    diagnostics: &Diagnostics,
) -> bool {
    if let Err(why) = number_fits(value, min, max) {
        panic!("ask_{context_desc}: DP returned {why}");
    }
    // Item 138's decision count.
    let decision = forced_number(min, max).is_none();
    if decision {
        diagnostics.record_decision();
    }
    decision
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
fn validate_allocation(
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
    let decision = check_allocation(
        alloc,
        buckets.len(),
        total,
        per_bucket_mins,
        per_bucket_maxs,
        context_desc,
        &game.diagnostics,
    );
    game.log_decision(LoggedDecision { player, kind: &ctx.kind, options: buckets, answer: LoggedAnswer::Allocation(alloc), forced: !decision });
}

/// [`validate_allocation`]'s checks, without the record; whether the prompt
/// had a second legal answer.
fn check_allocation(
    alloc: &[u64],
    buckets_len: usize,
    total: u64,
    per_bucket_mins: &[u64],
    per_bucket_maxs: Option<&[u64]>,
    context_desc: &str,
    diagnostics: &Diagnostics,
) -> bool {
    assert_eq!(
        per_bucket_mins.len(),
        buckets_len,
        "ask_{}: per_bucket_mins length {} != buckets length {}",
        context_desc,
        per_bucket_mins.len(),
        buckets_len,
    );

    if let Some(maxs) = per_bucket_maxs {
        assert_eq!(
            maxs.len(),
            buckets_len,
            "ask_{}: per_bucket_maxs length {} != buckets length {}",
            context_desc,
            maxs.len(),
            buckets_len,
        );
    }

    if let Err(why) = allocation_fits(alloc, total, per_bucket_mins, per_bucket_maxs) {
        panic!("ask_{context_desc}: DP {why}");
    }

    // Item 138's decision count, off the same predicate the callers skip on —
    // a prompt that reached here at all had two or more legal allocations.
    let decision = forced_allocation(total, per_bucket_mins, per_bucket_maxs).is_none();
    if decision {
        diagnostics.record_decision();
    }
    decision
}

/// Whether `alloc` answers an `allocate` of `total` across buckets with these
/// bounds, one entry a bucket; shared as [`pick_fits`] is. The bounds' own
/// lengths are the caller's, and [`check_allocation`] asserts them first.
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
fn validate_ordering(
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
    let decision = check_ordering(order, items.len(), context_desc, &game.diagnostics);
    game.log_decision(LoggedDecision { player, kind: &ctx.kind, options: items, answer: LoggedAnswer::Order(order), forced: !decision });
}

/// [`validate_ordering`]'s checks, without the record; whether the prompt had
/// a second legal answer.
fn check_ordering(
    order: &[usize],
    items_len: usize,
    context_desc: &str,
    diagnostics: &Diagnostics,
) -> bool {
    if let Err(why) = order_fits(order, items_len) {
        panic!("ask_{context_desc}: DP returned {why}");
    }
    // Item 138's decision count.
    let decision = forced_order(items_len).is_none();
    if decision {
        diagnostics.record_decision();
    }
    decision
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

// ===========================================================================
// Priority & Turn Structure
// ===========================================================================

/// Choose what to do when the player has priority.
///
/// The engine enumerates all legal actions and passes them as options, with
/// the action it just reversed when this is the same window asking again.
/// Returns the chosen `PriorityAction`.
pub fn ask_choose_priority_action(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    legal_actions: &[PriorityAction],
    rejected: Option<Rejection>,
) -> PriorityAction {
    let options: Vec<DecisionOption> = legal_actions
        .iter()
        .map(|a| DecisionOption::Action(a.clone()))
        .collect();
    let ctx = DecisionContext { kind: DecisionKind::ChoosePriorityAction, rejected };
    let index = dp.pick_n(game, player, &ctx, &options, (1, 1));
    validate_pick_n(&index, &options, (1, 1), "choose_priority_action", game, player, &ctx);
    // Item 138's split of the count above. `Pass` is always offered
    // (`engine::priority`), so a longer list is a seat with something else to
    // do; `[Pass]` alone reaches here only for a seat that stops at every
    // priority point, and is no decision.
    if legal_actions.len() > 1 {
        game.diagnostics.record_priority_decision();
    }
    legal_actions[index[0]].clone()
}

// ===========================================================================
// Combat
// ===========================================================================

/// Choose which creatures to declare as attackers.
/// Returns a list of (attacker_id, attack_target) pairs.
pub fn ask_choose_attackers(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    legal: &[(ObjectId, AttackTarget)],
) -> Vec<(ObjectId, AttackTarget)> {
    if legal.is_empty() {
        return Vec::new();
    }
    let options: Vec<DecisionOption> = legal
        .iter()
        .map(|&(id, t)| DecisionOption::AttackerTarget(id, t))
        .collect();
    let creatures = legal.iter().map(|&(creature, _)| creature).collect::<IdSet<ObjectId>>().len();
    let ctx = DecisionContext::new(DecisionKind::DeclareAttackers);
    let indices = dp.pick_n(game, player, &ctx, &options, (0, creatures));
    validate_pick_n(&indices, &options, (0, creatures), "choose_attackers", game, player, &ctx);
    if let Err(why) = attacks_fit(&indices, &options) {
        panic!("ask_choose_attackers: DP returned {why}");
    }
    indices.iter().map(|&i| legal[i]).collect()
}

/// Whether `indices` name each creature among `options` once. A creature
/// attacks one thing (CR 802.3), so a declaration takes one pair per creature:
/// this is the question's shape, as a repeated index is, and no rule to break.
pub(crate) fn attacks_fit(indices: &[usize], options: &[DecisionOption]) -> Result<(), String> {
    for (place, &index) in indices.iter().enumerate() {
        let Some(creature) = options[index].attacker() else { continue };
        if indices[..place].iter().any(|&earlier| options[earlier].attacker() == Some(creature)) {
            return Err(format!("{creature} declared attacking twice"));
        }
    }
    Ok(())
}

/// Choose which creatures to declare as blockers.
/// Returns a list of (blocker_id, attacker_id) pairs.
pub fn ask_choose_blockers(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    legal: &[(ObjectId, ObjectId)],
    rejected: Option<Rejection>,
) -> Vec<(ObjectId, ObjectId)> {
    if legal.is_empty() {
        return Vec::new();
    }
    let options: Vec<DecisionOption> = legal
        .iter()
        .map(|(blocker, attacker)| DecisionOption::BlockerAttacker(*blocker, *attacker))
        .collect();
    let ctx = DecisionContext { kind: DecisionKind::DeclareBlockers, rejected };
    let indices = dp.pick_n(game, player, &ctx, &options, (0, legal.len()));
    validate_pick_n(&indices, &options, (0, legal.len()), "choose_blockers", game, player, &ctx);
    indices.iter().map(|&i| legal[i]).collect()
}

/// Choose how to divide an attacker's combat damage among multiple blockers.
///
/// Uses `allocate` with all-zero per-bucket minimums (2025 rules: no
/// ordering/lethal-first constraint — player freely divides).
pub fn ask_choose_attacker_damage_assignment(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    attacker_id: ObjectId,
    blockers: &[ObjectId],
    power: u64,
) -> Vec<(ObjectId, u64)> {
    let buckets: Vec<DecisionOption> = blockers
        .iter()
        .map(|id| DecisionOption::Object(*id))
        .collect();
    let ctx = DecisionContext::new(DecisionKind::AssignCombatDamage { attacker_id });
    let mins = vec![0u64; buckets.len()];
    let alloc = allocate_unless_forced(dp, game, player, ctx, power, &buckets, &mins, None, "choose_attacker_damage_assignment");
    blockers
        .iter()
        .zip(alloc.iter())
        .filter(|(_, dmg)| **dmg > 0)
        .map(|(id, dmg)| (*id, *dmg))
        .collect()
}

/// Choose how to divide a trampling attacker's damage among blockers and
/// the defending player/planeswalker.
///
/// `per_blocker_mins[i]` is the minimum damage that must be assigned to
/// blocker i (1 if deathtouch, else toughness − damage_marked). The
/// defending target bucket has minimum 0. The engine pre-computes these.
///
/// Returns `(blocker_assignments, overflow_to_defender)`.
pub fn ask_choose_trample_damage_assignment(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    attacker_id: ObjectId,
    blockers: &[ObjectId],
    defending_target: ObjectOrPlayerId,
    power: u64,
    per_blocker_mins: &[u64],
    per_bucket_maxs: Option<&[u64]>,
) -> (Vec<(ObjectId, u64)>, u64) {
    // Buckets: one per blocker + one for the defending target (min 0)
    let mut buckets: Vec<DecisionOption> = blockers
        .iter()
        .map(|id| DecisionOption::Object(*id))
        .collect();
    match &defending_target {
        ObjectOrPlayerId::Player(pid) => buckets.push(DecisionOption::Player(*pid)),
        ObjectOrPlayerId::Object(oid) => buckets.push(DecisionOption::Object(*oid)),
    }

    // Build per-bucket minimums: blocker mins + 0 for the defending target
    let mut mins: Vec<u64> = per_blocker_mins.to_vec();
    mins.push(0); // defending target has no minimum

    let ctx = DecisionContext::new(DecisionKind::AssignTrampleDamage {
        attacker_id,
        defending_target,
    });
    let alloc = allocate_unless_forced(
        dp, game, player, ctx, power, &buckets, &mins, per_bucket_maxs, "choose_trample_damage_assignment",
    );

    let blocker_assignments: Vec<(ObjectId, u64)> = blockers
        .iter()
        .zip(alloc.iter())
        .filter(|(_, dmg)| **dmg > 0)
        .map(|(id, dmg)| (*id, *dmg))
        .collect();
    let overflow = alloc[blockers.len()];

    (blocker_assignments, overflow)
}

// ===========================================================================
// Casting Pipeline (601.2)
// ===========================================================================

/// CR 601.2b, 603.3c — the modes of `source`, one of `groups`, the legal
/// choices `oracle::modes` listed (CR 700.2a), each mode shown by its `words`.
/// One legal group is announced without asking, and recorded. `groups` is
/// never empty: no legal choice is the caller's rewind or removal, not a
/// question.
pub fn ask_choose_modes(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    source: ObjectId,
    words: Vec<(ModeIndex, &'static str)>,
    mut groups: Vec<Vec<ModeIndex>>,
) -> Vec<ModeIndex> {
    let options: Vec<DecisionOption> = groups.iter().cloned().map(DecisionOption::Modes).collect();
    let ctx = DecisionContext::new(DecisionKind::ChooseModes { source, words });
    let picked = pick_n_unless_forced(dp, game, player, ctx, &options, (1, 1), "choose_modes");
    groups.swap_remove(picked[0])
}

/// CR 601.2b — choose the value of X for `spell_id` from `values`, which
/// `oracle::x_values::legal_x_values` read, so every X offered is one the
/// payment at 601.2h can make. One value is announced without asking, and
/// recorded. An interval is a `pick_number`; a set with a gap, which only a
/// rule cuts, a `pick_n` over its numbers.
pub fn ask_choose_x_value(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    spell_id: ObjectId,
    values: LegalXValues,
) -> u64 {
    if values.offered.has_one_value() {
        let x = values.offered.at_least();
        game.note_unasked(player, Unasked::OneLegalAnswer, || {
            (DecisionKind::ChooseXValue { spell_id, values: Box::new(values) }, UnaskedAnswer::Number(x))
        });
        return x;
    }
    let offered = values.offered.clone();
    let ctx = DecisionContext::new(DecisionKind::ChooseXValue { spell_id, values: Box::new(values) });
    pick_from_offer(dp, game, player, &ctx, offered, "choose_x_value")
}

/// One number of `offered`, asked as `ctx`: an interval is a `pick_number`;
/// a set with a gap, which only a rule cuts, a `pick_n` over its numbers.
fn pick_from_offer(dp: &dyn DecisionProvider, game: &GameState, player: PlayerId, ctx: &DecisionContext, offered: XOffer, asking: &str) -> u64 {
    match offered {
        XOffer::Interval { at_least, at_most } => {
            let value = dp.pick_number(game, player, ctx, at_least, at_most);
            validate_pick_number(value, at_least, at_most, asking, game, player, ctx);
            value
        }
        XOffer::Set(values) => {
            let options: Vec<DecisionOption> = values.iter().map(|&x| DecisionOption::Number(x)).collect();
            let index = dp.pick_n(game, player, ctx, &options, (1, 1));
            validate_pick_n(&index, &options, (1, 1), asking, game, player, ctx);
            values[index[0]]
        }
        // No most: the question's kind says so, and the range asked ends at
        // the largest number there is. How far up to go is the answerer's.
        XOffer::NoTop { at_least } => {
            let value = dp.pick_number(game, player, ctx, at_least, u64::MAX);
            validate_pick_number(value, at_least, u64::MAX, asking, game, player, ctx);
            value
        }
    }
}

/// Choose an alternative cost (rule 118.9): the one chosen, or `None` for
/// the mana cost. Nothing is asked when the card has none.
pub fn ask_choose_alternative_cost<'a>(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    spell_id: ObjectId,
    available: &'a [AlternativeCost],
) -> Option<&'a AlternativeCost> {
    if available.is_empty() {
        return None;
    }
    // Options: index 0 = "pay normal cost", indices 1..=N = alt costs
    let mut options: Vec<DecisionOption> = vec![DecisionOption::NormalCost];
    for cost in available.iter() {
        options.push(DecisionOption::AlternativeCost(cost.clone()));
    }
    let ctx = DecisionContext::new(DecisionKind::ChooseAlternativeCost { spell_id });
    let index = dp.pick_n(game, player, &ctx, &options, (1, 1));
    validate_pick_n(&index, &options, (1, 1), "choose_alternative_cost", game, player, &ctx);
    // Option 0 is the mana cost, and option i the alternative cost i − 1.
    index[0].checked_sub(1).map(|chosen| &available[chosen])
}

/// Choose which additional costs to pay (rule 118.8).
/// Returns indices into `available`.
pub fn ask_choose_additional_costs(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    spell_id: ObjectId,
    available: &[AdditionalCost],
) -> Vec<usize> {
    if available.is_empty() {
        return Vec::new();
    }
    let options: Vec<DecisionOption> = available
        .iter()
        .map(|cost| DecisionOption::AdditionalCost(cost.clone()))
        .collect();
    let ctx = DecisionContext::new(DecisionKind::ChooseAdditionalCosts { spell_id });
    let indices = dp.pick_n(game, player, &ctx, &options, (0, available.len()));
    validate_pick_n(
        &indices,
        &options,
        (0, available.len()),
        "choose_additional_costs",
        game, player, &ctx,
    );
    indices
}

/// Select recipients for an effect (covers both MTG "target" and non-targeting "choose").
///
/// `legal_selections` contains every legal recipient (objects AND players).
/// Returns the chosen `ObjectOrPlayerId`s.
pub fn ask_select_recipients(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    recipient: &EffectRecipient,
    spell_id: ObjectId,
    legal_selections: &[ObjectOrPlayerId],
    min_selections: usize,
    max_selections: usize,
) -> Vec<ObjectOrPlayerId> {
    // Nothing to choose from, too little to meet the count, or a count of zero
    // is no question: `validate_targets` refuses what comes back (CR 601.2c).
    if legal_selections.is_empty() || legal_selections.len() < min_selections || (min_selections == 0 && max_selections == 0) {
        return Vec::new();
    }
    let options = recipient_options(legal_selections);
    let ctx = DecisionContext::new(DecisionKind::SelectRecipients {
        recipient: recipient.clone(),
        spell_id,
    });
    // A fixed count that takes every legal recipient is answered unasked, in
    // `legal_selections` order for `ask_discard`'s reason; one legal target
    // for "target creature" is the common shape of it.
    let indices = pick_n_unless_forced(dp, game, player, ctx, &options, (min_selections, max_selections), "select_recipients");
    indices.iter().map(|&i| legal_selections[i]).collect()
}

/// A choose step's objects under a total (CR 608.2d): `bounds` of `numbers`'
/// objects, whose numbers add up to a total `limit` allows. Asked until the
/// answer does, the refusal naming the total it came to. `None` where the
/// limit allows no pick at all ("total power 10 or greater" of creatures
/// that do not reach it), which is a choice that cannot be made; and where
/// it allows none but the empty pick, that is the answer, not asked.
pub fn ask_select_objects_within_a_total(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    metadata: ChoiceMetadata,
    of: ObjectValue,
    limit: TotalLimit,
    numbers: &[(ObjectId, i64)],
    bounds: (usize, usize),
) -> Option<Vec<ObjectId>> {
    let options: Vec<DecisionOption> = numbers.iter().map(|(id, _)| DecisionOption::Object(*id)).collect();
    let number_of_each = numbers_in_option_order(numbers, &options);
    let some_pick_is_allowed = |bounds: (usize, usize)| limit.an_allowed_pick(&number_of_each, bounds).is_some();
    if !some_pick_is_allowed(bounds) {
        return None;
    }
    // Nothing to choose from, as for any pick, is no question.
    if numbers.is_empty() || bounds.1 == 0 {
        return Some(Vec::new());
    }
    let kind = DecisionKind::SelectObjectsWithinATotal { metadata, of, limit, numbers: numbers.to_vec() };
    if bounds.0 == 0 && !some_pick_is_allowed((1, bounds.1)) {
        game.note_unasked(player, Unasked::OneLegalAnswer, || (kind, UnaskedAnswer::Picks(Vec::new())));
        return Some(Vec::new());
    }
    let mut rejected = None;
    loop {
        let ctx = DecisionContext { kind: kind.clone(), rejected: rejected.take() };
        let picked = dp.pick_n(game, player, &ctx, &options, bounds);
        validate_pick_n(&picked, &options, bounds, "select_objects_within_a_total", game, player, &ctx);
        if limit.allows_pick(&number_of_each, &picked) {
            return Some(picked.iter().map(|&at| numbers[at].0).collect());
        }
        let total = picked.iter().map(|&at| number_of_each[at]).fold(0, i64::saturating_add);
        rejected = Some(Rejection::TotalOutsideTheLimit { of, total, limit });
    }
}

/// Divide `total` among `targets`, each receiving at least one: the targets
/// as they are announced (CR 601.2d), or the objects chosen as an effect
/// applies (608.2d). One of them, or as many of them as `total`, is one split
/// and not asked. Returns each one's share, in `targets`' order.
pub fn ask_divide_among(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    source: ObjectId,
    targets: &[ObjectOrPlayerId],
    total: u64,
) -> Vec<u64> {
    let ctx = DecisionContext::new(DecisionKind::DivideAmong { source });
    allocate_unless_forced(dp, game, player, ctx, total, &recipient_options(targets), &vec![1; targets.len()], None, "divide_among")
}

/// Each object or player as an option names it.
fn recipient_options(recipients: &[ObjectOrPlayerId]) -> Vec<DecisionOption> {
    recipients
        .iter()
        .map(|recipient| match recipient {
            ObjectOrPlayerId::Object(id) => DecisionOption::Object(*id),
            ObjectOrPlayerId::Player(id) => DecisionOption::Player(*id),
        })
        .collect()
}

/// Prompt the casting/activating player for a mana ability to activate
/// inside the 601.2g / 602.1b mana-ability window.
///
/// Bounds are `(0, 1)`: picking zero options means "stop activating" (the
/// engine exits the loop; `pay_costs` will run with the current pool and
/// fail if insufficient — caller must then roll back). Picking one option
/// means "activate this ability"; the engine applies it and re-enters the
/// loop to re-check whether the pool now covers the cost.
///
/// Options are presented as `DecisionOption::Action(PriorityAction::ActivateAbility(...))`
/// so DPs that already pattern-match on `PriorityAction` reuse the same
/// inspection path. The `DecisionContext` carries the `spell_or_ability_id`
/// being paid for and the `remaining_cost` after pool — middleware DPs
/// (future AutoTapDP) use that to plan tap sequences.
pub fn ask_activate_mana_ability(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    spell_or_ability_id: ObjectId,
    remaining_cost: &ManaCost,
    legal: &[(ObjectId, AbilityId)],
) -> Option<(ObjectId, AbilityId)> {
    if legal.is_empty() {
        return None;
    }
    let options: Vec<DecisionOption> = legal
        .iter()
        .map(|(perm_id, ab_id)| {
            DecisionOption::Action(PriorityAction::ActivateAbility(*perm_id, *ab_id))
        })
        .collect();
    let ctx = DecisionContext::new(DecisionKind::ManaAbilityWindow {
        spell_or_ability_id,
        remaining_cost: remaining_cost.clone(),
    });
    // (0, 1): 0 = decline / stop, 1 = activate one ability
    let indices = dp.pick_n(game, player, &ctx, &options, (0, 1));
    validate_pick_n(&indices, &options, (0, 1), "activate_mana_ability", game, player, &ctx);
    if indices.is_empty() {
        None
    } else {
        Some(legal[indices[0]])
    }
}

/// CR 601.2f — the order in which two or more cost reductions apply.
///
/// `sources` are the reductions' sources in the battlefield's id order, so
/// the permutation returned means the same thing in every process. One
/// reduction has no order to choose and must not reach here.
pub fn ask_order_cost_reductions(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    spell_id: ObjectId,
    sources: &[ObjectId],
) -> Vec<usize> {
    debug_assert!(sources.len() >= 2, "CR 601.2f: one reduction has no order to choose");
    ask_order_of_objects(dp, game, player, DecisionKind::OrderCostReductions { spell_id }, sources, "order_cost_reductions")
}

/// An order of `objects`, each by what it is: the three orders over objects.
fn ask_order_of_objects(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    kind: DecisionKind,
    objects: &[ObjectId],
    context_desc: &str,
) -> Vec<usize> {
    let options: Vec<DecisionOption> = objects.iter().map(|id| DecisionOption::Object(*id)).collect();
    let ctx = DecisionContext::new(kind);
    let order = dp.choose_ordering(game, player, &ctx, &options);
    validate_ordering(&order, &options, context_desc, game, player, &ctx);
    order
}

/// CR 601.2h — the order `parts` of a payment are paid in, the first first.
/// `rejected` says why the last answer was refused: an order that pays what
/// another part needs first leaves that part unpayable.
pub fn ask_order_cost_payments(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    spell_or_ability_id: ObjectId,
    parts: &[CostPart],
    rejected: Option<Rejection>,
) -> Vec<usize> {
    debug_assert!(parts.len() >= 2, "CR 601.2h: one part has no order to choose");
    let options: Vec<DecisionOption> = parts.iter().cloned().map(DecisionOption::CostPart).collect();
    let ctx = DecisionContext { kind: DecisionKind::OrderCostPayments { spell_or_ability_id }, rejected };
    let order = dp.choose_ordering(game, player, &ctx, &options);
    validate_ordering(&order, &options, "order_cost_payments", game, player, &ctx);
    order
}

/// CR 613.7m — the order `objects`, `player`'s, receive their timestamps in,
/// the earliest first. Two or more only, and only where
/// `engine::simultaneous_timestamps` cannot show that every order agrees.
pub fn ask_order_simultaneous_timestamps(dp: &dyn DecisionProvider, game: &GameState, player: PlayerId, objects: &[ObjectId]) -> Vec<usize> {
    debug_assert!(objects.len() >= 2, "CR 613.7m: one object has no order to choose");
    ask_order_of_objects(dp, game, player, DecisionKind::OrderSimultaneousTimestamps { player }, objects, "order_simultaneous_timestamps")
}

/// CR 603.3b — the order a player puts their simultaneously triggered
/// abilities of one tier onto the stack.
///
/// `triggers` are the entries, each by what it is, in trigger order, so the
/// permutation returned means the same thing in every process; the first
/// index goes on the stack lowest. Two or more only, and the elision that
/// keeps a same-outcome pair from reaching here is the placement's.
pub fn ask_order_triggers(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    tier: crate::types::triggers::TriggerTier,
    triggers: Vec<crate::decision::question::TriggerOption>,
) -> Vec<usize> {
    debug_assert!(triggers.len() >= 2, "CR 603.3b: one trigger has no order to choose");
    let options: Vec<DecisionOption> = triggers.into_iter().map(DecisionOption::Trigger).collect();
    let ctx = DecisionContext::new(DecisionKind::OrderTriggers { player, tier });
    let order = dp.choose_ordering(game, player, &ctx, &options);
    validate_ordering(&order, &options, "order_triggers", game, player, &ctx);
    order
}

/// Each bucket's most toward `mana_cost`'s generic part: the pool's mana of
/// that type, less the pips that need it (CR 601.2h). What the generic
/// split's ask clamps to, and what its why says.
pub(crate) fn most_each_type_pays_toward_generic(mana_cost: &ManaCost, available_types: &[(ManaType, u64)]) -> Vec<u64> {
    let pips = mana_cost.demand_without_choices();
    available_types.iter().map(|(mt, amt)| amt.saturating_sub(pips.pips_of(*mt))).collect()
}

/// Choose how to allocate mana from the pool to pay generic mana.
/// Returns a map of ManaType → amount.
///
/// Each bucket's maximum is `available − pips of that type`, not the pool's
/// amount: the generic part is paid out of the same pool the specific pips are
/// (CR 601.2h), so a bucket capped at the pool's amount lets a DP name a split
/// that `ManaPool::pay` then refuses, and CR 601.2 rewinds the whole cast for
/// it. Every other `ask_*` offers only legal choices, and a DP should not have
/// to know payment law to answer "which mana" — `codebase-state.md` 16c,
/// `backlog.md` §2.18.
///
/// Only `Colored`, `Colorless` and `Generic` symbols reach here — `can_pay`
/// refuses a cost containing any other — so no mode question arises. When
/// hybrid payment lands, a twobrid or hybrid whose chosen mode is a colored
/// half is one more pip of that type and folds into the same tally.
pub fn ask_choose_mana_to_pay_generic(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    spell_or_ability_id: ObjectId,
    mana_cost: &ManaCost,
    available_types: &[(ManaType, u64)],
    generic_count: u64,
) -> HashMap<ManaType, u64> {
    if generic_count == 0 || available_types.is_empty() {
        return HashMap::new();
    }
    let buckets: Vec<DecisionOption> = available_types
        .iter()
        .map(|(mt, _)| DecisionOption::ManaType(*mt))
        .collect();
    let ctx = DecisionContext::new(DecisionKind::ChooseManaToPayGeneric {
        spell_or_ability_id,
        mana_cost: mana_cost.clone(),
    });
    let mins = vec![0u64; buckets.len()];
    let maxs = most_each_type_pays_toward_generic(mana_cost, available_types);
    // `can_pay` has passed by the time this is asked, and it checked both
    // halves of the same inequality: every type covers its own pips, and what
    // is left over covers the generic count. So the clamped maxima always sum
    // to at least `generic_count` and a feasible answer exists — asserted
    // rather than trusted, because a caller that skipped the check would
    // otherwise reach `validate_allocation` with no legal answer to give.
    debug_assert!(
        maxs.iter().sum::<u64>() >= generic_count,
        "generic split of {}: clamped maxima {:?} cannot reach {} — caller skipped can_pay",
        mana_cost,
        maxs,
        generic_count,
    );
    let alloc = allocate_unless_forced(
        dp, game, player, ctx, generic_count, &buckets, &mins, Some(&maxs), "choose_mana_to_pay_generic",
    );

    // per_bucket_maxs already enforces that each allocation leaves every pip
    // its own mana — no post-hoc check needed.

    available_types
        .iter()
        .zip(alloc.iter())
        .filter(|(_, a)| **a > 0)
        .map(|((mt, _), a)| (*mt, *a))
        .collect()
}

// ===========================================================================
// State-Based & Cleanup
// ===========================================================================

/// Take `object` or leave it, asked as `kind`: a resolving effect's "you
/// may" (CR 603.5), an optional replacement (CR 614.1a) or a commander's move
/// to the command zone (CR 704.6d / 903.9a). One option picked or none, which
/// is two answers and so a decision; `asking` names the question in a refusal.
pub fn ask_take_or_leave(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    object: ObjectId,
    kind: DecisionKind,
    asking: &str,
) -> bool {
    let options = vec![DecisionOption::Object(object)];
    let ctx = DecisionContext::new(kind);
    let picked = dp.pick_n(game, chooser, &ctx, &options, (0, 1));
    validate_pick_n(&picked, &options, (0, 1), asking, game, chooser, &ctx);
    !picked.is_empty()
}

/// CR 701.9b — which cards the affected player discards.
///
/// > 701.9b By default, effects that cause a player to discard a card allow the
/// > affected player to choose which card to discard.
///
/// **One helper for both producers**, CR 514.1's turn-based action and a
/// resolving effect's "discards two cards": `source` is the whole difference
/// and it is only on the prompt. The other two shapes 701.9b names do not come
/// through here — "at random" reads `GameState::rng` at the performer, and
/// "another player chooses" has no card yet.
///
/// Returns the chosen cards **in hand order**, whatever order the provider
/// picked them in, so the graveyard they land in is ordered the way the hand
/// was. Nothing in CR 701.9 gives the discarding player that order, and the two
/// choosers agreeing is worth more than an order no rule names.
///
/// Nothing is asked of an empty hand or a count of zero, and a count that
/// takes the whole hand is its one legal answer, given unasked: what a Mind
/// Rot against a one-card hand is, and it is common.
pub fn ask_discard(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    hand: &[ObjectId],
    count: usize,
    source: Option<ObjectId>,
) -> Vec<ObjectId> {
    // CR 101.3 — an effect does as much as it can, which for a hand shorter
    // than the count is the whole hand.
    let count = count.min(hand.len());
    if count == 0 {
        return Vec::new();
    }
    let options: Vec<DecisionOption> = hand.iter().map(|id| DecisionOption::Object(*id)).collect();
    let ctx = DecisionContext::new(DecisionKind::Discard { source });
    let mut picked = pick_n_unless_forced(dp, game, player, ctx, &options, (count, count), "discard");
    picked.sort();
    picked.into_iter().map(|i| hand[i]).collect()
}

/// CR 701.22a — where the cards a scry looked at go.
///
/// > 701.22a To "scry N" means to look at the top N cards of your library, then
/// > put any number of them on the bottom of your library in any order and the
/// > rest on top of your library in any order.
///
/// `looked_at` is the cards, **top-most first**, and there are `looked_at.len()`
/// of them rather than N: a library shorter than the instruction has fewer, and
/// CR 701.22d ("even if some or all of those actions were impossible") is what
/// makes that a scry anyway rather than a failure.
///
/// Returns `(top, bottom)`, each ordered top-most first within its own group,
/// which is what the caller writes back into the library.
///
/// **Up to three prompts, and the ones with one answer are not asked.**
/// "Any number of them" is the first, bounds `(0, k)`; "in any order" is the
/// other two, asked only of a group holding two or more cards. So Opt — scry 1
/// — asks exactly once and never orders, which is every scry a registered card
/// makes today.
pub fn ask_scry(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    looked_at: &[ObjectId],
    n: u64,
    source: Option<ObjectId>,
) -> (Vec<ObjectId>, Vec<ObjectId>) {
    // A scry against an **empty library** (a scry 0 never gets here, CR
    // 701.22b): it still happens (CR 701.22d) and is announced, with nothing to
    // ask, so it is silent like the ordering prompts below.
    if looked_at.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let options: Vec<DecisionOption> =
        looked_at.iter().map(|id| DecisionOption::Object(*id)).collect();
    let bounds = (0, looked_at.len());
    let ctx = DecisionContext::new(DecisionKind::Scry { source, n });
    let to_bottom = dp.pick_n(game, player, &ctx, &options, bounds);
    validate_pick_n(&to_bottom, &options, bounds, "scry", game, player, &ctx);

    let mut bottom: Vec<ObjectId> = Vec::with_capacity(to_bottom.len());
    let mut top: Vec<ObjectId> = Vec::with_capacity(looked_at.len() - to_bottom.len());
    for (i, id) in looked_at.iter().enumerate() {
        if to_bottom.contains(&i) {
            bottom.push(*id);
        } else {
            top.push(*id);
        }
    }
    (order_scry_group(dp, game, player, top, source, false),
     order_scry_group(dp, game, player, bottom, source, true))
}

/// CR 701.22a's "in any order", for one of [`ask_scry`]'s two groups.
fn order_scry_group(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    group: Vec<ObjectId>,
    source: Option<ObjectId>,
    bottom: bool,
) -> Vec<ObjectId> {
    if group.len() < 2 {
        return group;
    }
    let order = ask_order_of_objects(dp, game, player, DecisionKind::OrderLibraryCards { source, bottom }, &group, "scry_order");
    order.into_iter().map(|i| group[i]).collect()
}

// ===========================================================================
// Replacement effects (CR 616.1)
// ===========================================================================

/// Choose which of several applicable replacement or prevention effects to
/// apply (CR 616.1).
///
/// **The caller must not call this with fewer than two candidates.** CR 616.1
/// only makes a choice when "two or more ... are attempting to modify the way
/// an event affects an object or player", and the engine-side consequence is
/// larger than the rule: every existing `ScriptedDecisionProvider` test now
/// reaches the pipeline, and the one-candidate short circuit is what keeps that
/// at zero new prompts.
///
/// The options are the candidates, each named by where it comes from, so two
/// effects of one permanent are two options a log and a client tell apart.
pub fn ask_choose_replacement(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    affected_object: Option<ObjectId>,
    effects: Vec<crate::decision::question::ReplacementOption>,
) -> usize {
    game.diagnostics.record_replacement_prompt();
    assert!(
        effects.len() >= 2,
        "ask_choose_replacement: CR 616.1 makes a choice only among two or more \
         applicable effects; called with {}",
        effects.len(),
    );
    let options: Vec<DecisionOption> = effects.into_iter().map(DecisionOption::Replacement).collect();
    let ctx = DecisionContext::new(DecisionKind::ChooseReplacementEffect { affected_object });
    let index = dp.pick_n(game, chooser, &ctx, &options, (1, 1));
    validate_pick_n(&index, &options, (1, 1), "choose_replacement", game, chooser, &ctx);
    index[0]
}

/// CR 615.7 — which of several simultaneous sources' damage a "prevent the
/// next N damage" effect prevents.
///
/// `buckets` are `(damage source, amount)` in batch order; the answer is one
/// share per bucket, each at most that source's amount, summing to the smaller
/// of `remaining` and the damage on offer. **Two or more buckets, or nothing to
/// ask** — the caller handles one source by preventing `min(remaining,
/// amount)` unasked, and the assertion is the same one `ask_choose_replacement`
/// makes about CR 616.1.
pub fn ask_allocate_prevention_among_sources(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    remaining: u64,
    buckets: &[(ObjectId, u64)],
) -> Vec<u64> {
    assert!(
        buckets.len() >= 2,
        "ask_allocate_prevention_among_sources: CR 615.7 chooses only among two or more sources; called with {}",
        buckets.len(),
    );
    let options: Vec<DecisionOption> =
        buckets.iter().map(|(id, _)| DecisionOption::Object(*id)).collect();
    let maxs: Vec<u64> = buckets.iter().map(|(_, amount)| *amount).collect();
    let mins = vec![0; buckets.len()];
    let total = remaining.min(maxs.iter().sum());
    let ctx = DecisionContext::new(DecisionKind::AllocatePreventionAmongSources { source, remaining });
    allocate_unless_forced(dp, game, chooser, ctx, total, &options, &mins, Some(&maxs), "allocate_prevention_among_sources")
}

/// Choose which of several opponents an entry replacement names as `object`
/// enters, for `role`: Xantcha's "an opponent of your choice" to control it
/// (CR 616.1b's `Rewrite::EnterUnderControlOf(PlayerRef::Opponent)`), or
/// tribute's opponent, who may put its counters on (CR 702.104a).
///
/// With one opponent the choice is forced, and answered unasked. CR 614.12a
/// puts the choice before the permanent enters, which holds here because the
/// CR 616.1 loop that asks runs ahead of the performer.
pub fn ask_choose_player_as_object_enters(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    object: ObjectId,
    source: ObjectId,
    role: EntryRole,
    candidates: &[PlayerId],
) -> PlayerId {
    assert!(!candidates.is_empty(), "ask_choose_player_as_object_enters: no opponent to choose for {object}");
    let options: Vec<DecisionOption> = candidates.iter().map(|p| DecisionOption::Player(*p)).collect();
    let ctx = DecisionContext::new(DecisionKind::ChoosePlayerAsObjectEnters { object, source, role });
    let index = pick_n_unless_forced(dp, game, chooser, ctx, &options, (1, 1), "choose_player_as_object_enters");
    candidates[index[0]]
}

/// CR 614.12a — whether `chooser` takes what an entry replacement offers as
/// `object` enters, yes or no: a shockland's 2 life. Asked only of an offer
/// the player can take; the caller has checked a cost is payable.
pub fn ask_accept_as_object_enters(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    object: ObjectId,
    source: ObjectId,
    offer: EntryOffer,
) -> bool {
    let kind = DecisionKind::AcceptAsObjectEnters { object, source, offer };
    ask_take_or_leave(dp, game, chooser, object, kind, "accept_as_object_enters")
}

/// CR 118.12 — whether `payer` pays `offer` as `source` resolves: "unless its
/// controller pays {3}", ward's, "you may pay {1}". Asked only of a payer who
/// can pay (CR 118.3); the caller has checked.
pub fn ask_pay_as_it_resolves(
    dp: &dyn DecisionProvider,
    game: &GameState,
    payer: PlayerId,
    source: ObjectId,
    offer: Vec<Cost>,
    any_amount_of: Option<ManaCost>,
) -> bool {
    let kind = DecisionKind::PayAsItResolves { source, offer, any_amount_of };
    ask_take_or_leave(dp, game, payer, source, kind, "pay_as_it_resolves")
}

/// CR 107.3f — how much `payer` pays as `source` resolves, `of` the X in its
/// cost or the copies of an "any amount", from `values`, each an amount they
/// can pay. One value is answered unasked, and recorded; otherwise asked as
/// an X is.
pub fn ask_choose_amount_to_pay(
    dp: &dyn DecisionProvider,
    game: &GameState,
    payer: PlayerId,
    source: ObjectId,
    of: AmountOf,
    values: XOffer,
) -> u64 {
    number_unless_forced(dp, game, payer, values, |values| DecisionKind::ChooseAmountToPay { source, of, values }, "choose_amount_to_pay")
}

/// One of `values`, asked of `player` as the question `asked_as` makes of
/// them. One value is answered unasked, and recorded.
fn number_unless_forced(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    values: XOffer,
    asked_as: impl FnOnce(Box<XOffer>) -> DecisionKind,
    asking: &str,
) -> u64 {
    if values.has_one_value() {
        let only = values.at_least();
        game.note_unasked(player, Unasked::OneLegalAnswer, || (asked_as(Box::new(values)), UnaskedAnswer::Number(only)));
        return only;
    }
    let ctx = DecisionContext::new(asked_as(Box::new(values.clone())));
    pick_from_offer(dp, game, player, &ctx, values, asking)
}

/// Asks `chooser` to pick one of `candidates` with the question `kind`, or,
/// with a single candidate, takes it without asking. Each candidate is
/// offered as the option `offered_as` makes of it.
fn pick_one_unless_forced<T: Copy>(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    kind: DecisionKind,
    candidates: &[T],
    offered_as: fn(T) -> DecisionOption,
    asking: &str,
) -> T {
    let options: Vec<DecisionOption> = candidates.iter().map(|candidate| offered_as(*candidate)).collect();
    let index = pick_n_unless_forced(dp, game, chooser, DecisionContext::new(kind), &options, (1, 1), asking);
    candidates[index[0]]
}

/// CR 608.2d — choose which of `candidates`, players still in the game, is
/// the one an instruction of `metadata.source` names: "choose a
/// player", or the "an opponent" an instruction names.
pub fn ask_choose_player(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    metadata: ChoiceMetadata,
    candidates: &[PlayerId],
) -> PlayerId {
    pick_one_unless_forced(dp, game, chooser, DecisionKind::ChoosePlayer { metadata }, candidates, DecisionOption::Player, "choose_player")
}

/// CR 608.2d, 105.4 — choose one of `candidates` as an instruction of
/// `metadata.source` applies: the five colors, less any the step excludes
/// as previously chosen.
pub fn ask_choose_color(dp: &dyn DecisionProvider, game: &GameState, chooser: PlayerId, metadata: ChoiceMetadata, candidates: &[Color]) -> Color {
    pick_one_unless_forced(dp, game, chooser, DecisionKind::ChooseColor { metadata }, candidates, DecisionOption::Color, "choose_color")
}

/// CR 608.2d, 205.3m — choose one of `candidates` as an instruction of
/// `metadata.source` applies: the rule's list, less any the step excludes
/// as previously chosen.
pub fn ask_choose_creature_type(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    metadata: ChoiceMetadata,
    candidates: &[CreatureType],
) -> CreatureType {
    let kind = DecisionKind::ChooseCreatureType { metadata };
    pick_one_unless_forced(dp, game, chooser, kind, candidates, DecisionOption::CreatureType, "choose_creature_type")
}

/// CR 608.2d, 205.2a — choose one of `candidates`, the card types the
/// instruction may name, as an instruction of `metadata.source` applies.
pub fn ask_choose_card_type(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    metadata: ChoiceMetadata,
    candidates: &[CardType],
) -> CardType {
    pick_one_unless_forced(dp, game, chooser, DecisionKind::ChooseCardType { metadata }, candidates, DecisionOption::CardType, "choose_card_type")
}

/// CR 608.2d — choose one of `candidates`, words with no rules meaning the
/// card prints ("silence or snitch"), as an instruction of
/// `metadata.source` applies.
pub fn ask_choose_word(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    metadata: ChoiceMetadata,
    candidates: &[&'static str],
) -> &'static str {
    pick_one_unless_forced(dp, game, chooser, DecisionKind::ChooseWord { metadata }, candidates, DecisionOption::Word, "choose_word")
}

/// CR 701.38a — `voter`'s one vote, for one of `candidates` (the words the
/// card prints, or the objects it describes), as an instruction of
/// `metadata.source` applies. Each candidate is offered as the option
/// `offered_as` makes of it.
pub fn ask_to_vote<T: Copy>(
    dp: &dyn DecisionProvider,
    game: &GameState,
    voter: PlayerId,
    metadata: ChoiceMetadata,
    candidates: &[T],
    offered_as: fn(T) -> DecisionOption,
) -> T {
    pick_one_unless_forced(dp, game, voter, DecisionKind::Vote { metadata, vote_count: 1 }, candidates, offered_as, "vote")
}

/// CR 700.3 — `separator` separates `objects` into `pile_count` piles as an
/// instruction of `metadata.source` applies: asked the objects for each pile
/// but the last, among those not yet in one, the last holding the rest, so
/// each object is in exactly one pile (700.3a) and any pile may be empty
/// (700.3d). Piles are told apart by their objects alone, never by their
/// place, so with fewer than two objects left every answer makes one
/// separation: those objects go into the pile asked for, unasked. Returns
/// the piles in the order made, each in `objects`' order.
pub fn ask_separate_into_piles(
    dp: &dyn DecisionProvider,
    game: &GameState,
    separator: PlayerId,
    metadata: ChoiceMetadata,
    objects: &[ObjectRef],
    pile_count: u32,
) -> Vec<Vec<ObjectRef>> {
    let mut not_yet_in_a_pile = objects.to_vec();
    let mut piles: Vec<Vec<ObjectRef>> = Vec::new();
    // Every pile but the last is asked for; the last holds the rest.
    for _ in 1..pile_count {
        let earlier_piles = piles.iter().map(|pile| pile.iter().map(|object| object.id).collect()).collect();
        let kind = DecisionKind::SeparateIntoPiles { metadata, pile_count, earlier_piles };
        let options: Vec<DecisionOption> = not_yet_in_a_pile.iter().map(|object| DecisionOption::Object(object.id)).collect();
        let pile: Vec<ObjectRef> = if not_yet_in_a_pile.len() < 2 {
            game.note_unasked(separator, Unasked::OneLegalAnswer, || (kind, UnaskedAnswer::Picks(options)));
            not_yet_in_a_pile.clone()
        } else {
            let most = not_yet_in_a_pile.len();
            let picked = pick_n_unless_forced(dp, game, separator, DecisionContext::new(kind), &options, (0, most), "separate_into_piles");
            not_yet_in_a_pile.iter().enumerate().filter(|(at, _)| picked.contains(at)).map(|(_, object)| *object).collect()
        };
        not_yet_in_a_pile.retain(|object| !pile.contains(object));
        piles.push(pile);
    }
    piles.push(not_yet_in_a_pile);
    piles
}

/// CR 700.3 — `chooser` chooses `how_many` of `piles` as an instruction of
/// `metadata.source` applies, one pile a question, each pile an option
/// listing its objects. Returns the chosen piles' indices in `piles`,
/// ascending; every pile when there are no more than `how_many`.
///
/// A player tells piles apart by what is in them, so among the piles not
/// yet chosen, one holding the same objects as an earlier one is not
/// offered again: two empty piles are one option, the first's. Only empty
/// piles can match, since each object is in one pile (CR 700.3a). Asking a
/// pile at a time is what keeps both empty piles choosable when two of
/// three are chosen.
pub fn ask_choose_piles(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    metadata: ChoiceMetadata,
    piles: &[Vec<ObjectRef>],
    how_many: u32,
) -> Vec<usize> {
    let ids = |at: usize| -> Vec<ObjectId> { piles[at].iter().map(|object| object.id).collect() };
    let mut chosen: Vec<usize> = Vec::new();
    while chosen.len() < (how_many as usize).min(piles.len()) {
        let not_yet_chosen: Vec<usize> = (0..piles.len()).filter(|at| !chosen.contains(at)).collect();
        let offered_pile_indices: Vec<usize> = not_yet_chosen
            .iter()
            .copied()
            .filter(|&at| !not_yet_chosen.iter().any(|&earlier| earlier < at && piles[earlier] == piles[at]))
            .collect();
        let options: Vec<DecisionOption> = offered_pile_indices.iter().map(|&at| DecisionOption::Pile(ids(at))).collect();
        let earlier_chosen = chosen.iter().map(|&at| ids(at)).collect();
        let kind = DecisionKind::ChoosePile { metadata, how_many, earlier_chosen };
        let picked = pick_n_unless_forced(dp, game, chooser, DecisionContext::new(kind), &options, (1, 1), "choose_pile");
        chosen.push(offered_pile_indices[picked[0]]);
    }
    chosen.sort();
    chosen
}

/// CR 608.2d — choose a number among `values` as an instruction of
/// `metadata.source` applies, asked as an X is.
pub fn ask_choose_number(dp: &dyn DecisionProvider, game: &GameState, chooser: PlayerId, metadata: ChoiceMetadata, values: XOffer) -> u64 {
    number_unless_forced(dp, game, chooser, values, |values| DecisionKind::ChooseNumber { metadata, values }, "choose_number")
}

/// CR 508.4 — choose what a permanent put onto the battlefield attacking
/// attacks, as it enters, among `candidates`.
///
/// With one candidate the choice is forced, and answered unasked, as
/// [`ask_choose_player_as_object_enters`]'s is.
pub fn ask_choose_entering_defender(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    object: ObjectId,
    candidates: &[AttackTarget],
) -> AttackTarget {
    assert!(!candidates.is_empty(), "ask_choose_entering_defender: nothing for {object} to attack");
    let options: Vec<DecisionOption> = candidates
        .iter()
        .map(|&target| match target {
            AttackTarget::Player(player) => DecisionOption::Player(player),
            AttackTarget::Planeswalker(id) | AttackTarget::Battle(id) => DecisionOption::Object(id),
        })
        .collect();
    let ctx = DecisionContext::new(DecisionKind::ChooseEnteringDefender { object });
    let index = pick_n_unless_forced(dp, game, chooser, ctx, &options, (1, 1), "choose_entering_defender");
    candidates[index[0]]
}

/// CR 614.13a — choose the objects an entry replacement also moves.
///
/// > 614.13a While applying an effect that modifies how a permanent enters the
/// > battlefield, you may have to choose a number of objects that will also
/// > change zones.
///
/// **Called with one candidate as well as with many, and that is not the
/// CR 616.1 rule.** `ask_choose_replacement`'s two-candidate floor is about
/// choosing *between effects*, where one candidate leaves nothing to decide.
/// Here a single candidate is still a real choice — take it or not — because
/// the count's floor is zero. It is skipped only when the candidate list is
/// empty, where there is genuinely nothing to ask.
///
/// `max` is the caller's clamp: the smaller of the effect's own bound and the
/// number of candidates, so CR 101.3's "only the possible portion" is applied
/// before the prompt rather than after it.
pub fn ask_choose_auxiliary_zone_change(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    entering: ObjectId,
    source: ObjectId,
    to: crate::types::zones::Zone,
    candidates: &[ObjectId],
    max: usize,
) -> Vec<ObjectId> {
    assert!(
        !candidates.is_empty(),
        "ask_choose_auxiliary_zone_change: nothing to choose from for {}",
        entering,
    );
    let options: Vec<DecisionOption> =
        candidates.iter().map(|id| DecisionOption::Object(*id)).collect();
    let ctx = DecisionContext::new(DecisionKind::ChooseAuxiliaryZoneChange { entering, source, to });
    let indices = dp.pick_n(game, chooser, &ctx, &options, (0, max));
    validate_pick_n(&indices, &options, (0, max), "choose_auxiliary_zone_change", game, chooser, &ctx);
    // Sorted, so the batch is built in candidate order however the provider
    // returned its picks — the order the moves are performed in is observable
    // (a graveyard is ordered), and it must not depend on a DP's whim.
    let mut picked: Vec<usize> = indices;
    picked.sort_unstable();
    picked.into_iter().map(|i| candidates[i]).collect()
}

/// The permanent a copy effect captures its values from, a choice it must
/// make: one of `candidates`, and with one the choice is forced and answered
/// unasked, which is why registering Cytoshape added no prompt to any
/// existing scripted test.
pub fn ask_choose_copy_source(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    candidates: &[ObjectId],
) -> ObjectId {
    assert!(!candidates.is_empty(), "ask_choose_copy_source: nothing to choose from for {source}");
    let picked = pick_copy_source(dp, game, chooser, source, candidates, (1, 1));
    candidates[picked[0]]
}

/// A copy effect's "you **may**": one of `candidates`, or none. Asked with a
/// single candidate too, which is two outcomes (CR 707.6's choice includes
/// choosing nothing: Clone's fourth ruling).
pub fn ask_may_choose_copy_source(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    candidates: &[ObjectId],
) -> Option<ObjectId> {
    assert!(!candidates.is_empty(), "ask_may_choose_copy_source: nothing to choose from for {source}");
    let picked = pick_copy_source(dp, game, chooser, source, candidates, (0, 1));
    picked.first().map(|&i| candidates[i])
}

fn pick_copy_source(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    candidates: &[ObjectId],
    bounds: (usize, usize),
) -> Vec<usize> {
    let options: Vec<DecisionOption> =
        candidates.iter().map(|id| DecisionOption::Object(*id)).collect();
    let ctx = DecisionContext::new(DecisionKind::ChooseCopySource { source });
    pick_n_unless_forced(dp, game, chooser, ctx, &options, bounds, "choose_copy_source")
}

/// CR 609.7a — choose the source of damage a prevention or replacement effect
/// names, as the effect is created.
///
/// `source` is the object whose effect is asking; `candidates` is
/// `oracle::legality::damage_sources`, each existence once: an object as it
/// is, or as it last existed once it has left the zone it was in, which two
/// candidates sharing an id are told apart by.
///
/// With one candidate the choice is forced, and answered unasked.
pub fn ask_choose_damage_source(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    candidates: &[ObjectRef],
) -> ObjectRef {
    assert!(!candidates.is_empty(), "ask_choose_damage_source: no source of damage to choose for {source}");
    let options: Vec<DecisionOption> = candidates
        .iter()
        .map(|&object| match game.find(object).is_some() {
            true => DecisionOption::Object(object.id),
            false => DecisionOption::LastKnown(object),
        })
        .collect();
    let ctx = DecisionContext::new(DecisionKind::ChooseDamageSource { source });
    let index = pick_n_unless_forced(dp, game, chooser, ctx, &options, (1, 1), "choose_damage_source");
    candidates[index[0]]
}

/// CR 603.7b — which of the events that happened at once causes a delayed
/// triggered ability with no stated duration to trigger. `options` names each
/// event, by its object or by its record's number; `source` is the delayed
/// trigger's. Returns the chosen event's place among `options`.
///
/// **Only called with two or more events that give different games**: the
/// caller drops an event that agrees with another on everything the
/// ability reads, and does not ask over one.
pub fn ask_choose_which_event_triggers_delayed_ability(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    options: &[DecisionOption],
) -> usize {
    assert!(
        options.len() >= 2,
        "ask_choose_which_event_triggers_delayed_ability: a choice needs two or more events; called with {}",
        options.len(),
    );
    let ctx = DecisionContext::new(DecisionKind::ChooseWhichEventTriggersDelayedAbility { source });
    let index = dp.pick_n(game, chooser, &ctx, options, (1, 1));
    validate_pick_n(&index, options, (1, 1), "choose_which_event_triggers_delayed_ability", game, chooser, &ctx);
    index[0]
}

/// Choose which permanents pay a `Cost::Sacrifice` (CR 601.2h, 701.21a).
///
/// `candidates` is every permanent the payer controls that matches the cost's
/// filter, in id order; `count` is how many the cost takes.
///
/// With exactly `count` candidates the payment is forced, and answered
/// unasked: "never prompt with fewer than two candidates", counted against
/// the choice rather than against the list.
pub fn ask_choose_sacrifice_for_cost(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    spell_or_ability_id: ObjectId,
    count: u32,
    candidates: &[ObjectId],
) -> Vec<ObjectId> {
    let n = count as usize;
    assert!(
        candidates.len() >= n,
        "ask_choose_sacrifice_for_cost: {} candidates cannot pay {} sacrifices",
        candidates.len(),
        n,
    );
    let options: Vec<DecisionOption> =
        candidates.iter().map(|id| DecisionOption::Object(*id)).collect();
    let ctx = DecisionContext::new(DecisionKind::ChooseSacrificeForCost { spell_or_ability_id, count });
    let picks = pick_n_unless_forced(dp, game, player, ctx, &options, (n, n), "choose_sacrifice_for_cost");
    picks.into_iter().map(|i| candidates[i]).collect()
}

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

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::game_state::GameState;
    use crate::decision::provider::ScriptedDecisionProvider;

    fn test_game_state() -> GameState {
        GameState::new(2, 20)
    }

    // --- pick_n basic ---

    #[test]
    fn test_pick_n_returns_correct_index() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let land = crate::types::ids::new_object_id();
        dp.expect_choice(DecisionKind::ChoosePriorityAction, vec![DecisionOption::Action(PriorityAction::PlayLand(land))]);

        let actions = vec![PriorityAction::Pass, PriorityAction::PlayLand(land)];
        let result = ask_choose_priority_action(&dp, &game, 0, &actions, None);
        assert!(matches!(result, PriorityAction::PlayLand(_)));
    }

    // --- pick_number basic ---

    #[test]
    fn test_pick_number_returns_value() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let spell_id = crate::types::ids::new_object_id();
        dp.expect_number(
            DecisionKind::ChooseXValue { spell_id, values: Box::new(LegalXValues::zero_through(5)) },
            5,
        );
        let result = ask_choose_x_value(&dp, &game, 0, spell_id, LegalXValues::zero_through(5));
        assert_eq!(result, 5);
    }

    // --- a division among targets ---

    /// Arc Lightning at three creatures: 3, 0, 0 leaves two with no share and
    /// is refused, and 1 each is the one split there is, so the player is
    /// never asked (CR 601.2d's "at least one").
    // COVERS: ATOM-601.2d-002
    #[test]
    fn three_among_three_targets_refuses_a_target_with_no_share() {
        let each_at_least_one = [1, 1, 1];
        let refused = allocation_fits(&[3, 0, 0], 3, &each_at_least_one, None).expect_err("two targets have no share");
        assert_eq!(refused, "allocated 0 to bucket 1 but minimum is 1");
        assert_eq!(forced_allocation(3, &each_at_least_one, None), Some(vec![1, 1, 1]));
    }

    // --- allocate basic ---

    #[test]
    fn test_allocate_returns_distribution() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let id_a = crate::types::ids::new_object_id();
        let id_b = crate::types::ids::new_object_id();
        dp.expect_allocation(
            DecisionKind::AssignCombatDamage { attacker_id: id_a },
            vec![(DecisionOption::Object(id_a), 2), (DecisionOption::Object(id_b), 1)],
        );
        let result = ask_choose_attacker_damage_assignment(&dp, &game, 0, id_a, &[id_a, id_b], 3);
        assert_eq!(result, vec![(id_a, 2), (id_b, 1)]);
    }

    // --- allocate with per-bucket minimums (trample) ---

    #[test]
    fn test_trample_allocation_respects_per_bucket_mins() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let attacker = crate::types::ids::new_object_id();
        let blocker_a = crate::types::ids::new_object_id();
        let blocker_b = crate::types::ids::new_object_id();
        // 5 power, blocker A needs 2 lethal, blocker B needs 1 lethal
        // DP assigns: 2 to A, 1 to B, 2 overflow to player
        dp.expect_allocation(
            DecisionKind::AssignTrampleDamage {
                attacker_id: attacker,
                defending_target: ObjectOrPlayerId::Player(1),
            },
            vec![(DecisionOption::Object(blocker_a), 2), (DecisionOption::Object(blocker_b), 1), (DecisionOption::Player(1), 2)],
        );
        let (blockers, overflow) = ask_choose_trample_damage_assignment(
            &dp, &game, 0, attacker,
            &[blocker_a, blocker_b],
            ObjectOrPlayerId::Player(1),
            5,
            &[2, 1], // per-blocker lethal minimums
            None,
        );
        assert_eq!(blockers, vec![(blocker_a, 2), (blocker_b, 1)]);
        assert_eq!(overflow, 2);
    }

    #[test]
    #[should_panic(expected = "DP allocated 1 to bucket 0 but minimum is 2")]
    fn test_trample_rejects_below_per_bucket_min() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let attacker = crate::types::ids::new_object_id();
        let blocker = crate::types::ids::new_object_id();
        // DP violates: assigns only 1 to blocker that needs 2 lethal
        dp.expect_allocation(
            DecisionKind::AssignTrampleDamage {
                attacker_id: attacker,
                defending_target: ObjectOrPlayerId::Player(1),
            },
            vec![(DecisionOption::Object(blocker), 1), (DecisionOption::Player(1), 4)],
        );
        let _ = ask_choose_trample_damage_assignment(
            &dp, &game, 0, attacker,
            &[blocker],
            ObjectOrPlayerId::Player(1),
            5,
            &[2], // blocker needs at least 2
            None,
        );
    }

    // --- the generic split's clamped maxima ---
    //
    // The clamp is pinned from both sides, because subtracting the pips *twice*
    // would be as wrong as not subtracting them at all. Below: a color whose
    // pips claim all of it is offered zero, and a color with surplus beyond its
    // pips is still offered the surplus. `validate_allocation` names the number
    // in its panic, so the first half needs no instrumentation — the DP tries
    // a split past the clamp, and the message says what the max was.

    /// `{1}{G}{U}` against one Green, one Blue and one Red: the Green is spoken
    /// for by the `{G}` pip, so putting the generic mana there is not on the
    /// menu. The old prompt offered the pool's amounts — [1, 1, 1] — which is
    /// exactly how a DP named a split `ManaPool::pay` refused and CR 601.2
    /// rewound the cast for (`codebase-state.md` 16c).
    ///
    /// With both pips clamped to zero the Red is the only bucket left, so the
    /// engine answers without asking and the scripted provider is never
    /// touched.
    #[test]
    fn test_generic_split_refuses_a_color_its_own_pips_need() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let cost = ManaCost::build(&[ManaType::Green, ManaType::Blue], 1);
        // Buckets are `ManaType`-ordered: Blue, Red, Green. Bucket 2 is the Green.
        let available = [(ManaType::Blue, 1), (ManaType::Red, 1), (ManaType::Green, 1)];

        let alloc = ask_choose_mana_to_pay_generic(&dp, &game, 0, ObjectId::UNASSIGNED, &cost, &available, 1);

        assert_eq!(alloc, HashMap::from([(ManaType::Red, 1)]));
    }

    /// The same cost from `{G}{G}{U}`: the second Green is surplus, so it is
    /// still offered and still pays. This is the other side of the clamp — it
    /// subtracts the pips once, not to zero.
    #[test]
    fn test_generic_split_offers_a_color_s_surplus_beyond_its_pips() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let cost = ManaCost::build(&[ManaType::Green, ManaType::Blue], 1);
        let available = [(ManaType::Blue, 1), (ManaType::Green, 2)];
        // The surplus Green is the only bucket with room, so this is the forced
        // answer rather than a scripted one.

        let alloc = ask_choose_mana_to_pay_generic(&dp, &game, 0, ObjectId::UNASSIGNED, &cost, &available, 1);

        assert_eq!(alloc, HashMap::from([(ManaType::Green, 1)]));
    }

    /// A `{C}` pip is clamped the same way a colored one is — `ManaPool::pay`
    /// makes no distinction, and `ManaCost::build` writes it as
    /// `ManaSymbol::Colorless` rather than `Colored(ManaType::Colorless)`.
    ///
    /// The clamp leaves one bucket able to take the generic mana, so the answer
    /// is forced and no provider sees it: a `ScriptedDecisionProvider` with
    /// nothing scripted would panic on any call, which is what says the prompt
    /// is gone as well as that the clamp held.
    #[test]
    fn test_generic_split_clamps_a_colorless_pip() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let cost = ManaCost::build(&[ManaType::Colorless], 1);
        // Red, then Colorless. Bucket 1 is the Colorless, and the {C} pip has it.
        let available = [(ManaType::Red, 1), (ManaType::Colorless, 1)];

        let alloc = ask_choose_mana_to_pay_generic(&dp, &game, 0, ObjectId::UNASSIGNED, &cost, &available, 1);

        assert_eq!(alloc, HashMap::from([(ManaType::Red, 1)]));
    }

    /// The random agent does not clamp for itself, so this is the statement
    /// that the engine's maxima are what keeps every split payable.
    ///
    /// **The board gives it a real choice**, which is what makes this a test of
    /// the agent rather than of `forced_allocation`: `{1}{G}{U}` against two
    /// Blue, one Red and two Green leaves every bucket a surplus of one, so the
    /// provider is asked. Over 50 seeds no answer ever spends mana a pip is
    /// owed — one unit, and never more than the surplus of the type it
    /// lands on.
    #[test]
    fn test_random_dp_generic_split_spends_only_the_surplus() {
        use crate::autopilot::random::RandomDecisionProvider;

        let game = test_game_state();
        let cost = ManaCost::build(&[ManaType::Green, ManaType::Blue], 1);
        let available = [(ManaType::Blue, 2), (ManaType::Red, 1), (ManaType::Green, 2)];
        let surplus = HashMap::from([
            (ManaType::Blue, 1u64),
            (ManaType::Red, 1),
            (ManaType::Green, 1),
        ]);
        for seed in 0..50u64 {
            let dp = RandomDecisionProvider::seeded(seed);
            let alloc = ask_choose_mana_to_pay_generic(&dp, &game, 0, ObjectId::UNASSIGNED, &cost, &available, 1);
            assert_eq!(alloc.values().sum::<u64>(), 1, "seed {seed}");
            for (mana_type, amount) in &alloc {
                assert!(amount <= &surplus[mana_type], "seed {seed}: {mana_type:?} over surplus");
            }
        }
    }

    // --- ask_choose_attackers roundtrip ---

    #[test]
    fn test_ask_choose_attackers_roundtrip() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let id_a = crate::types::ids::new_object_id();
        let id_b = crate::types::ids::new_object_id();

        dp.expect_choice(
            DecisionKind::DeclareAttackers,
            vec![
                DecisionOption::AttackerTarget(id_a, AttackTarget::Player(1)),
                DecisionOption::AttackerTarget(id_b, AttackTarget::Player(1)),
            ],
        );
        let legal = vec![
            (id_a, AttackTarget::Player(1)),
            (id_b, AttackTarget::Player(1)),
        ];
        let result = ask_choose_attackers(&dp, &game, 0, &legal);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].0, id_a);
        assert_eq!(result[1].0, id_b);
    }

    // --- ask_choose_x_value roundtrip ---

    #[test]
    fn test_ask_choose_x_value_roundtrip() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let spell_id = crate::types::ids::new_object_id();
        dp.expect_number(
            DecisionKind::ChooseXValue { spell_id, values: Box::new(LegalXValues::zero_through(3)) },
            3,
        );
        let result = ask_choose_x_value(&dp, &game, 0, spell_id, LegalXValues::zero_through(3));
        assert_eq!(result, 3);
    }

    // --- Validation tests ---

    #[test]
    #[should_panic(expected = "DP returned index 5 but only 2 options available")]
    fn test_validation_rejects_out_of_bounds() {
        check_pick_n(&[5], 2, (1, 1), "test", &Diagnostics::default());
    }

    #[test]
    #[should_panic(expected = "DP returned 2 selections, expected 1-1")]
    fn test_validation_rejects_wrong_count() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let land = crate::types::ids::new_object_id();
        dp.expect_choice(
            DecisionKind::ChoosePriorityAction,
            vec![DecisionOption::Action(PriorityAction::Pass), DecisionOption::Action(PriorityAction::PlayLand(land))],
        );
        let actions = vec![PriorityAction::Pass, PriorityAction::PlayLand(land)];
        let _ = ask_choose_priority_action(&dp, &game, 0, &actions, None);
    }

    #[test]
    #[should_panic(expected = "allocation sum is 4 but total should be 3")]
    fn test_validation_rejects_bad_allocation_sum() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let id_a = crate::types::ids::new_object_id();
        let id_b = crate::types::ids::new_object_id();
        dp.expect_allocation(
            DecisionKind::AssignCombatDamage { attacker_id: id_a },
            vec![(DecisionOption::Object(id_a), 2), (DecisionOption::Object(id_b), 2)],
        );
        let _ = ask_choose_attacker_damage_assignment(&dp, &game, 0, id_a, &[id_a, id_b], 3);
    }

    // --- ScriptedDP kind mismatch ---

    #[test]
    #[should_panic(expected = "kind mismatch")]
    fn test_scripted_wrong_kind_panics() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        dp.expect_choice(DecisionKind::DeclareAttackers, vec![]);
        // Engine asks for ChoosePriorityAction but we expected DeclareAttackers
        let actions = vec![PriorityAction::Pass];
        let _ = ask_choose_priority_action(&dp, &game, 0, &actions, None);
    }

    // --- ScriptedDP unconsumed expectations ---

    #[test]
    #[should_panic(expected = "unconsumed expectation")]
    fn test_scripted_unconsumed_panics() {
        let dp = ScriptedDecisionProvider::new();
        dp.expect_choice(DecisionKind::ChoosePriorityAction, vec![DecisionOption::Action(PriorityAction::Pass)]);
        dp.expect_choice(DecisionKind::DeclareAttackers, vec![]);
        // Only consume one
        let game = test_game_state();
        let actions = vec![PriorityAction::Pass];
        let _ = ask_choose_priority_action(&dp, &game, 0, &actions, None);
        // dp drops here with 1 remaining expectation → panic
    }

    // --- ScriptedDP empty queue ---

    #[test]
    #[should_panic(expected = "no scripted response in queue")]
    fn test_scripted_empty_queue_panics() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let actions = vec![PriorityAction::Pass];
        let _ = ask_choose_priority_action(&dp, &game, 0, &actions, None);
    }

    // --- DispatchDecisionProvider routing ---

    #[test]
    fn test_dispatch_routes_by_player() {
        use crate::decision::provider::DispatchDecisionProvider;

        let dp0 = ScriptedDecisionProvider::new();
        let dp1 = ScriptedDecisionProvider::new();

        // Player 0 passes, and player 1 plays the land
        let land = crate::types::ids::new_object_id();
        dp0.expect_choice(DecisionKind::ChoosePriorityAction, vec![DecisionOption::Action(PriorityAction::Pass)]);
        dp1.expect_choice(DecisionKind::ChoosePriorityAction, vec![DecisionOption::Action(PriorityAction::PlayLand(land))]);

        let dispatch = DispatchDecisionProvider::new(vec![
            Box::new(dp0),
            Box::new(dp1),
        ]);

        let game = test_game_state();
        let actions = vec![PriorityAction::Pass, PriorityAction::PlayLand(land)];

        let result0 = ask_choose_priority_action(&dispatch, &game, 0, &actions, None);
        assert!(matches!(result0, PriorityAction::Pass));
        let result1 = ask_choose_priority_action(&dispatch, &game, 1, &actions, None);
        assert!(matches!(result1, PriorityAction::PlayLand(_)));
    }

    // --- RandomDecisionProvider generic trait ---

    #[test]
    fn test_random_pick_n_respects_bounds() {
        use crate::autopilot::random::RandomDecisionProvider;

        let dp = RandomDecisionProvider::new();
        let game = test_game_state();

        let ctx = DecisionContext::new(DecisionKind::DeclareAttackers);
        let options = vec![
            DecisionOption::Object(crate::types::ids::new_object_id()),
            DecisionOption::Object(crate::types::ids::new_object_id()),
            DecisionOption::Object(crate::types::ids::new_object_id()),
        ];

        // Run multiple times to exercise random selection
        for _ in 0..20 {
            let result = dp.pick_n(&game, 0, &ctx, &options, (1, 2));
            assert!(
                !result.is_empty() && result.len() <= 2,
                "pick_n returned {} selections, expected 1-2",
                result.len()
            );
            for &idx in &result {
                assert!(idx < options.len(), "index {} out of range", idx);
            }
            // Check no duplicates
            let mut unique = result.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(unique.len(), result.len(), "duplicates in pick_n result");
        }
    }

    #[test]
    fn test_random_pick_n_exact_bounds() {
        use crate::autopilot::random::RandomDecisionProvider;

        let dp = RandomDecisionProvider::new();
        let game = test_game_state();

        let ctx = DecisionContext::new(DecisionKind::ChoosePriorityAction);
        let options = vec![
            DecisionOption::Action(PriorityAction::Pass),
            DecisionOption::Action(PriorityAction::Pass),
        ];

        // When bounds are (1,1), always returns exactly 1
        for _ in 0..10 {
            let result = dp.pick_n(&game, 0, &ctx, &options, (1, 1));
            assert_eq!(result.len(), 1);
        }
    }

    /// Tamiyo, Compleated Sage's −X over cards of mana value 0, 1, 4, 6 and
    /// 7 (`mana-architecture.md` §3.7): a set with gaps, which only a rule
    /// cuts. No built rule does, so the set is handed to the ask here.
    fn tamiyo() -> LegalXValues {
        LegalXValues { offered: XOffer::Set(vec![0, 1, 4, 6, 7]), ..LegalXValues::zero_through(7) }
    }

    /// The random agent answers a set with gaps only from it, and in time
    /// with each of its values.
    #[test]
    fn the_random_agent_answers_a_set_of_x_only_from_the_set() {
        use crate::autopilot::random::RandomDecisionProvider;
        let game = test_game_state();
        let spell_id = crate::types::ids::new_object_id();
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..64 {
            let dp = RandomDecisionProvider::seeded(seed);
            let x = ask_choose_x_value(&dp, &game, 0, spell_id, tamiyo());
            assert!([0, 1, 4, 6, 7].contains(&x), "seed {seed} answered {x}");
            seen.insert(x);
        }
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), vec![0, 1, 4, 6, 7]);
    }

    /// A scripted number answers the set by value, as it answers an interval.
    #[test]
    fn a_scripted_number_answers_a_set_of_x_by_value() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let spell_id = crate::types::ids::new_object_id();
        dp.expect_number(DecisionKind::ChooseXValue { spell_id, values: Box::new(tamiyo()) }, 4);
        assert_eq!(ask_choose_x_value(&dp, &game, 0, spell_id, tamiyo()), 4);
    }

    /// One legal value is announced without asking: a provider with nothing
    /// scripted would panic if it were asked.
    #[test]
    fn one_legal_x_is_announced_without_asking() {
        let dp = ScriptedDecisionProvider::new();
        let game = test_game_state();
        let spell_id = crate::types::ids::new_object_id();
        assert_eq!(ask_choose_x_value(&dp, &game, 0, spell_id, LegalXValues::zero_through(0)), 0);
        let only_four = LegalXValues { offered: XOffer::Set(vec![4]), ..LegalXValues::zero_through(4) };
        assert_eq!(ask_choose_x_value(&dp, &game, 0, spell_id, only_four), 4);
    }

    /// A decision log's line for the set names the number, as the log writes
    /// every option, so a replay finds it by value.
    #[test]
    fn a_replayed_line_answers_a_set_of_x_by_value() {
        use crate::scenario::position_word;
        use crate::state::decision_log::{AnswerLine, Chosen};
        let game = test_game_state();
        let spell_id = crate::types::ids::new_object_id();
        let line = AnswerLine {
            number: 1,
            turn: game.turn_number,
            step: position_word(game.phase),
            player: 0,
            kind: "ChooseXValue".to_string(),
            forced: false,
            chosen: Chosen::Picks(vec![DecisionOption::Number(6).as_logged(&game)]),
        };
        let replay = crate::state::decision_log::Replay::new(vec![line]);
        assert_eq!(ask_choose_x_value(&replay, &game, 0, spell_id, tamiyo()), 6);
        assert_eq!(replay.remaining(), 0);
    }

    #[test]
    fn test_random_allocate_sums_correctly() {
        use crate::autopilot::random::RandomDecisionProvider;

        let dp = RandomDecisionProvider::new();
        let game = test_game_state();

        let ctx = DecisionContext::new(DecisionKind::AssignCombatDamage {
            attacker_id: crate::types::ids::new_object_id(),
        });
        let buckets = vec![
            DecisionOption::Object(crate::types::ids::new_object_id()),
            DecisionOption::Object(crate::types::ids::new_object_id()),
        ];
        let mins = vec![0, 0];

        for _ in 0..20 {
            let alloc = dp.allocate(&game, 0, &ctx, 5, &buckets, &mins, None);
            assert_eq!(alloc.len(), 2);
            assert_eq!(alloc.iter().sum::<u64>(), 5, "allocate sum must equal total");
        }
    }

    #[test]
    fn test_random_allocate_respects_minimums() {
        use crate::autopilot::random::RandomDecisionProvider;

        let dp = RandomDecisionProvider::new();
        let game = test_game_state();

        let ctx = DecisionContext::new(DecisionKind::AssignTrampleDamage {
            attacker_id: crate::types::ids::new_object_id(),
            defending_target: crate::types::ids::ObjectOrPlayerId::Player(1),
        });
        let buckets = vec![
            DecisionOption::Object(crate::types::ids::new_object_id()),
            DecisionOption::Player(1),
        ];
        let mins = vec![3, 0]; // First bucket needs at least 3

        for _ in 0..20 {
            let alloc = dp.allocate(&game, 0, &ctx, 5, &buckets, &mins, None);
            assert_eq!(alloc.len(), 2);
            assert_eq!(alloc.iter().sum::<u64>(), 5);
            assert!(alloc[0] >= 3, "bucket 0 must have at least 3, got {}", alloc[0]);
        }
    }

    // ===========================================================================
    // SPECIAL-5: Class A — validator negative tests (direct calls to validate_*)
    // ===========================================================================

    #[test]
    #[should_panic(expected = "DP returned 2 allocations but 3 buckets provided")]
    fn test_validation_rejects_wrong_bucket_count() {
        let alloc = vec![1u64, 2];
        let mins = vec![0u64; 3];
        check_allocation(&alloc, 3, 3, &mins, None, "test", &Diagnostics::default());
    }

    #[test]
    #[should_panic(expected = "per_bucket_mins length 2 != buckets length 3")]
    fn test_validation_rejects_mismatched_mins_length() {
        let alloc = vec![1u64, 1, 1];
        let mins = vec![0u64; 2]; // wrong length
        check_allocation(&alloc, 3, 3, &mins, None, "test", &Diagnostics::default());
    }

    #[test]
    #[should_panic(expected = "per_bucket_maxs length 2 != buckets length 3")]
    fn test_validation_rejects_mismatched_maxs_length() {
        let alloc = vec![1u64, 1, 1];
        let mins = vec![0u64; 3];
        let maxs = vec![3u64; 2]; // wrong length
        check_allocation(&alloc, 3, 3, &mins, Some(&maxs), "test", &Diagnostics::default());
    }

    #[test]
    #[should_panic(expected = "DP allocated 5 to bucket 1 but maximum is 3")]
    fn test_validation_rejects_above_per_bucket_max() {
        let alloc = vec![0u64, 5];
        let mins = vec![0u64, 0];
        let maxs = vec![10u64, 3];
        check_allocation(&alloc, 2, 5, &mins, Some(&maxs), "test", &Diagnostics::default());
    }

    /// The three shapes `forced_allocation` answers, and the four it refuses.
    ///
    /// The refusals are the half that matters: an answer it gives is used
    /// without `validate_allocation` running at all, so an infeasible input it
    /// answered would be a silent wrong split — `codebase-state.md` 16c's
    /// failure, reached from the other side.
    #[test]
    fn test_forced_allocation_answers_only_a_feasible_unique_split() {
        // Nothing left over the minimums.
        assert_eq!(forced_allocation(3, &[1, 2], None), Some(vec![1, 2]));
        // One bucket free to take the remainder.
        assert_eq!(forced_allocation(3, &[0, 0], Some(&[0, 5])), Some(vec![0, 3]));
        // Nothing spare under the maxima.
        assert_eq!(forced_allocation(5, &[0, 0], Some(&[2, 3])), Some(vec![2, 3]));

        // A real choice: two free buckets with room to spare.
        assert_eq!(forced_allocation(1, &[0, 0], Some(&[1, 1])), None);
        assert_eq!(forced_allocation(2, &[0, 0], None), None);
        // The minimums already exceed the total.
        assert_eq!(forced_allocation(1, &[1, 1], None), None);
        // The one free bucket cannot hold the remainder.
        assert_eq!(forced_allocation(5, &[0, 0], Some(&[0, 2])), None);
        // Bounds that disagree, and bounds that do not line up with the buckets.
        assert_eq!(forced_allocation(1, &[2, 0], Some(&[1, 4])), None);
        assert_eq!(forced_allocation(1, &[0, 0], Some(&[1])), None);
    }

    #[test]
    #[should_panic(expected = "DP returned duplicate index 1")]
    fn test_validation_rejects_duplicate_pick_n_index() {
        check_pick_n(&[1, 1], 3, (2, 2), "test", &Diagnostics::default());
    }

    #[test]
    #[should_panic(expected = "DP returned 0 selections, expected 1-2")]
    fn test_validation_rejects_count_below_min() {
        check_pick_n(&[], 5, (1, 2), "test", &Diagnostics::default());
    }

    #[test]
    #[should_panic(expected = "DP returned 5 but range is [0, 3]")]
    fn test_validation_pick_number_above_max() {
        check_pick_number(5, 0, 3, "test", &Diagnostics::default());
    }

    #[test]
    #[should_panic(expected = "DP returned 1 but range is [3, 10]")]
    fn test_validation_pick_number_below_min() {
        check_pick_number(1, 3, 10, "test", &Diagnostics::default());
    }

    #[test]
    #[should_panic(expected = "DP returned 2 indices but 3 items to order")]
    fn test_validation_ordering_wrong_length() {
        check_ordering(&[0, 1], 3, "test", &Diagnostics::default());
    }

    #[test]
    #[should_panic(expected = "DP returned duplicate index 1 in ordering")]
    fn test_validation_ordering_duplicate() {
        check_ordering(&[0, 1, 1], 3, "test", &Diagnostics::default());
    }

    #[test]
    #[should_panic(expected = "DP returned index 3 but only 3 items")]
    fn test_validation_ordering_index_oob() {
        check_ordering(&[0, 1, 3], 3, "test", &Diagnostics::default());
    }

    // ===========================================================================
    // SPECIAL-5: Class D — RandomDecisionProvider contract property tests
    // ===========================================================================
    //
    // These run 200 iterations each, exercising the 4-primitive contract with
    // randomized valid inputs. A seeded RNG drives input generation so failures
    // are reproducible; the DP itself uses thread RNG for responses.

    #[test]
    fn test_random_dp_pick_n_contract_property() {
        use crate::autopilot::random::RandomDecisionProvider;
        use rand::SeedableRng;
        use rand::rngs::StdRng;
        use rand::Rng;

        let dp = RandomDecisionProvider::new();
        let game = test_game_state();
        let mut seeded = StdRng::seed_from_u64(0xD1CE_C04E);

        for _ in 0..200 {
            let n: usize = seeded.random_range(1..=8);
            let lo: usize = seeded.random_range(0..=n);
            let hi: usize = seeded.random_range(lo..=n);
            let options: Vec<DecisionOption> = (0..n)
                .map(|_| DecisionOption::Object(crate::types::ids::new_object_id()))
                .collect();
            let ctx = DecisionContext::new(DecisionKind::ChoosePriorityAction);
            let result = dp.pick_n(&game, 0, &ctx, &options, (lo, hi));

            // Contract: length within bounds, indices in range, no duplicates
            assert!(result.len() >= lo && result.len() <= hi,
                "pick_n len {} not in [{}, {}]", result.len(), lo, hi);
            let mut seen = vec![false; n];
            for &i in &result {
                assert!(i < n, "index {} >= options_len {}", i, n);
                assert!(!seen[i], "duplicate index {}", i);
                seen[i] = true;
            }
        }
    }

    #[test]
    fn test_random_dp_pick_number_contract_property() {
        use crate::autopilot::random::RandomDecisionProvider;
        use rand::SeedableRng;
        use rand::rngs::StdRng;
        use rand::Rng;

        let dp = RandomDecisionProvider::new();
        let game = test_game_state();
        let mut seeded = StdRng::seed_from_u64(0xCAFE_F00D);

        // Use a non-X DecisionKind so pick_number uses the general branch (not
        // the X-value self-limiting branch which clamps to game state).
        let ctx = DecisionContext::new(DecisionKind::ChoosePriorityAction);

        for _ in 0..200 {
            let min: u64 = seeded.random_range(0..=50);
            let max: u64 = seeded.random_range(min..=min + 100);
            let result = dp.pick_number(&game, 0, &ctx, min, max);
            assert!(result >= min && result <= max,
                "pick_number {} not in [{}, {}]", result, min, max);
        }
    }

    #[test]
    fn test_random_dp_allocate_contract_property() {
        use crate::autopilot::random::RandomDecisionProvider;
        use rand::SeedableRng;
        use rand::rngs::StdRng;
        use rand::Rng;

        let dp = RandomDecisionProvider::new();
        let game = test_game_state();
        let mut seeded = StdRng::seed_from_u64(0xBEEF_F00D);

        for _ in 0..200 {
            let n: usize = seeded.random_range(1..=6);
            // Per-bucket mins and maxs, with maxs >= mins, and a feasible total.
            let mut mins = Vec::with_capacity(n);
            let mut maxs = Vec::with_capacity(n);
            let mut min_sum: u64 = 0;
            let mut max_sum: u64 = 0;
            for _ in 0..n {
                let lo: u64 = seeded.random_range(0..=3);
                let hi: u64 = seeded.random_range(lo..=lo + 5);
                mins.push(lo);
                maxs.push(hi);
                min_sum += lo;
                max_sum += hi;
            }
            let total: u64 = if min_sum == max_sum { min_sum }
                else { seeded.random_range(min_sum..=max_sum) };

            let buckets: Vec<DecisionOption> = (0..n)
                .map(|_| DecisionOption::Object(crate::types::ids::new_object_id()))
                .collect();
            let ctx = DecisionContext::new(DecisionKind::AssignCombatDamage {
                attacker_id: crate::types::ids::new_object_id(),
            });
            let alloc = dp.allocate(&game, 0, &ctx, total, &buckets, &mins, Some(&maxs));

            assert_eq!(alloc.len(), n, "alloc len mismatch");
            let sum: u64 = alloc.iter().sum();
            assert_eq!(sum, total, "alloc sum {} != total {}", sum, total);
            for (i, &v) in alloc.iter().enumerate() {
                assert!(v >= mins[i], "bucket {} value {} < min {}", i, v, mins[i]);
                assert!(v <= maxs[i], "bucket {} value {} > max {}", i, v, maxs[i]);
            }
        }
    }

    #[test]
    fn test_random_dp_ordering_contract_property() {
        use crate::autopilot::random::RandomDecisionProvider;
        use rand::SeedableRng;
        use rand::rngs::StdRng;
        use rand::Rng;

        let dp = RandomDecisionProvider::new();
        let game = test_game_state();
        let mut seeded = StdRng::seed_from_u64(0xFACE_B00C);

        let ctx = DecisionContext::new(DecisionKind::ChoosePriorityAction);

        for _ in 0..200 {
            let n: usize = seeded.random_range(0..=10);
            let items: Vec<DecisionOption> = (0..n)
                .map(|_| DecisionOption::Object(crate::types::ids::new_object_id()))
                .collect();
            let order = dp.choose_ordering(&game, 0, &ctx, &items);
            assert_eq!(order.len(), n, "ordering length mismatch");
            let mut seen = vec![false; n];
            for &i in &order {
                assert!(i < n, "ordering index {} >= n {}", i, n);
                assert!(!seen[i], "duplicate index {} in ordering", i);
                seen[i] = true;
            }
        }
    }

    #[test]
    fn test_random_choose_ordering_is_permutation() {
        use crate::autopilot::random::RandomDecisionProvider;

        let dp = RandomDecisionProvider::new();
        let game = test_game_state();

        let ctx = DecisionContext::new(DecisionKind::ChoosePriorityAction); // placeholder kind
        let items = vec![
            DecisionOption::Object(crate::types::ids::new_object_id()),
            DecisionOption::Object(crate::types::ids::new_object_id()),
            DecisionOption::Object(crate::types::ids::new_object_id()),
        ];

        for _ in 0..20 {
            let order = dp.choose_ordering(&game, 0, &ctx, &items);
            assert_eq!(order.len(), items.len());
            let mut sorted = order.clone();
            sorted.sort();
            assert_eq!(sorted, vec![0, 1, 2], "ordering must be a permutation");
        }
    }

}
