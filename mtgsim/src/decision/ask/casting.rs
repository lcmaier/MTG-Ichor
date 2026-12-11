use std::collections::HashMap;

use crate::decision::question::ChoiceMetadata;
use crate::state::game_state::GameState;
use crate::events::unasked::{Unasked, UnaskedAnswer};
use crate::types::costs::{AdditionalCost, AlternativeCost};
use crate::types::effects::{EffectRecipient, ModeIndex, ObjectValue};
use crate::types::ids::{AbilityId, ObjectId, ObjectOrPlayerId, PlayerId};
use crate::types::mana::{ManaCost, ManaType};
use crate::oracle::x_values::{LegalXValues, XOffer};
use crate::decision::question::{numbers_in_option_order, DecisionContext, DecisionKind, DecisionOption, CostPart, Rejection, TotalLimit};
use crate::decision::provider::{DecisionProvider, PriorityAction};

use super::answer_checking::{allocate_unless_forced, pick_n_unless_forced, validate_ordering, validate_pick_n, validate_pick_number};

/// CR 601.2b, 603.3c — the modes of `source`, one of `groups`, the legal
/// choices `oracle::modes` listed (CR 700.2a), each mode shown by its `words`.
///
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

/// CR 601.2b — choose the value of X for `source` from `values`, which
/// `oracle::x_values::legal_x_values` read, so every X offered is one the
/// payment at 601.2h can make.
///
/// One value is announced without asking, and recorded. An interval is a
/// `pick_number`; a set with a gap, which only a rule cuts, a `pick_n` over its
/// numbers.
pub fn ask_choose_x_value(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    source: ObjectId,
    values: LegalXValues,
) -> u64 {
    let LegalXValues { offered, x_cant_be_zero, bound } = values;
    let asked_as = |offered: Box<XOffer>| DecisionKind::ChooseXValue { source, values: Box::new(LegalXValues { offered: *offered, x_cant_be_zero, bound }) };
    number_unless_forced(dp, game, player, offered, asked_as, "choose_x_value")
}

/// One of `values`, asked of `player` as the question `asked_as` makes of
/// them. One value is answered unasked, and recorded.
pub(super) fn number_unless_forced(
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
    pick_number_from_x_offer(dp, game, player, &ctx, values, asking)
}

/// One number of `offered`, asked as `ctx`: an interval is a `pick_number`;
/// a set with a gap, which only a rule cuts, a `pick_n` over its numbers.
fn pick_number_from_x_offer(dp: &dyn DecisionProvider, game: &GameState, player: PlayerId, ctx: &DecisionContext, offered: XOffer, asking: &str) -> u64 {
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
    source: ObjectId,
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
    let ctx = DecisionContext::new(DecisionKind::ChooseAlternativeCost { source });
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
    source: ObjectId,
    available: &[AdditionalCost],
) -> Vec<usize> {
    if available.is_empty() {
        return Vec::new();
    }
    let options: Vec<DecisionOption> = available
        .iter()
        .map(|cost| DecisionOption::AdditionalCost(cost.clone()))
        .collect();
    let ctx = DecisionContext::new(DecisionKind::ChooseAdditionalCosts { source });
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
    source: ObjectId,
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
        source,
    });
    // A fixed count that takes every legal recipient is answered unasked, in
    // `legal_selections` order for `ask_discard`'s reason; one legal target
    // for "target creature" is the common shape of it.
    let indices = pick_n_unless_forced(dp, game, player, ctx, &options, (min_selections, max_selections), "select_recipients");
    indices.iter().map(|&i| legal_selections[i]).collect()
}

/// A choose step's objects under a total (CR 608.2d): `bounds` of `numbers`'
/// objects, whose numbers add up to a total `limit` allows.
///
/// Asked until the answer does, the refusal naming the total it came to. `None`
/// where the limit allows no pick at all ("total power 10 or greater" of
/// creatures that do not reach it), which is a choice that cannot be made; and
/// where it allows none but the empty pick, that is the answer, not asked.
pub fn ask_select_objects_within_a_total(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    metadata: ChoiceMetadata,
    total_kind: ObjectValue,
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
    let kind = DecisionKind::SelectObjectsWithinATotal { metadata, total_kind, limit, numbers: numbers.to_vec() };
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
        rejected = Some(Rejection::TotalOutsideTheLimit { total_kind, total, limit });
    }
}

/// Divide `total` among `targets`, each receiving at least one: the targets
/// as they are announced (CR 601.2d), or the objects chosen as an effect
/// applies (608.2d).
///
/// One of them, or as many of them as `total`, is one split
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
/// inside the 601.2g mana-ability window (602.2b for an activation).
///
/// Bounds are `(0, 1)`: picking zero options means "stop activating" (the
/// engine exits the loop; `pay_costs` will run with the current pool and
/// fail if insufficient — caller must then roll back). Picking one option
/// means "activate this ability"; the engine applies it and re-enters the
/// loop to re-check whether the pool now covers the cost.
///
/// Options are presented as `DecisionOption::Action(PriorityAction::ActivateAbility(...))`
/// so DPs that already pattern-match on `PriorityAction` reuse the same
/// inspection path. The `DecisionContext` carries what is being paid for
/// (`paying_for`) and the `remaining_cost` after pool — middleware DPs
/// (a future `AutoTapDP`) use that to plan tap sequences.
pub fn ask_activate_mana_ability(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    paying_for: ObjectId,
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
        paying_for,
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
/// `paying_for` is the spell or ability whose cost is reduced; `reduction_sources` are the
/// reductions' own sources in the battlefield's id order, so the permutation
/// returned means the same thing in every process. One reduction has no
/// order to choose and must not reach here.
pub fn ask_order_cost_reductions(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    paying_for: ObjectId,
    reduction_sources: &[ObjectId],
) -> Vec<usize> {
    debug_assert!(reduction_sources.len() >= 2, "CR 601.2f: one reduction has no order to choose");
    ask_order_of_objects(dp, game, player, DecisionKind::OrderCostReductions { paying_for }, reduction_sources, "order_cost_reductions")
}

/// An order of `objects`, each by what it is: the three orders over objects.
pub(super) fn ask_order_of_objects(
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
    paying_for: ObjectId,
    parts: &[CostPart],
    rejected: Option<Rejection>,
) -> Vec<usize> {
    debug_assert!(parts.len() >= 2, "CR 601.2h: one part has no order to choose");
    let options: Vec<DecisionOption> = parts.iter().cloned().map(DecisionOption::CostPart).collect();
    let ctx = DecisionContext { kind: DecisionKind::OrderCostPayments { paying_for }, rejected };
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

/// Each bucket's most toward `mana_cost`'s generic part: the pool's mana of
/// that type, less the pips that need it (CR 601.2h). What the generic
/// split's ask clamps to, and what its why says.
pub(crate) fn most_each_type_pays_toward_generic(mana_cost: &ManaCost, available_types: &[(ManaType, u64)]) -> Vec<u64> {
    let pips = mana_cost.demand_without_choices();
    available_types.iter().map(|(mt, amt)| amt.saturating_sub(pips.pips_of(*mt))).collect()
}

/// Choose how to allocate mana from the pool to pay generic mana.
/// Returns a map of `ManaType` → amount.
///
/// Each bucket's maximum is `available − pips of that type`, not the pool's
/// amount: the generic part is paid out of the same pool the specific pips are
/// (CR 601.2h), so a bucket capped at the pool's amount lets a DP name a split
/// that `ManaPool::pay` then refuses, and CR 601.2 rewinds the whole cast for
/// it. Every other `ask_*` offers only legal choices, and a DP should not have
/// to know payment law to answer "which mana".
///
/// Only `Colored`, `Colorless` and `Generic` symbols reach here — `can_pay`
/// refuses a cost containing any other — so no mode question arises. When
/// hybrid payment lands, a twobrid or hybrid whose chosen mode is a colored
/// half is one more pip of that type and folds into the same tally.
pub fn ask_choose_mana_to_pay_generic(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    paying_for: ObjectId,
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
        paying_for,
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

/// Choose which permanents pay a `Cost::Sacrifice` (CR 601.2h, 701.21a).
///
/// `candidates` is every permanent the payer controls that matches the cost's
/// filter, in id order; `how_many` is how many the cost takes.
///
/// With exactly `how_many` candidates the payment is forced, and answered
/// unasked: "never prompt with fewer than two candidates", counted against
/// the choice rather than against the list.
pub fn ask_choose_sacrifice_for_cost(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    paying_for: ObjectId,
    how_many: u32,
    candidates: &[ObjectId],
) -> Vec<ObjectId> {
    let n = how_many as usize;
    assert!(
        candidates.len() >= n,
        "ask_choose_sacrifice_for_cost: {} candidates cannot pay {} sacrifices",
        candidates.len(),
        n,
    );
    let options: Vec<DecisionOption> =
        candidates.iter().map(|id| DecisionOption::Object(*id)).collect();
    let ctx = DecisionContext::new(DecisionKind::ChooseSacrificeForCost { paying_for, how_many });
    let picks = pick_n_unless_forced(dp, game, player, ctx, &options, (n, n), "choose_sacrifice_for_cost");
    picks.into_iter().map(|i| candidates[i]).collect()
}
