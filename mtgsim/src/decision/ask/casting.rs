use std::collections::HashMap;

use crate::decision::question::ChoiceMetadata;
use crate::state::game_state::GameState;
use crate::events::unasked::{Unasked, UnaskedAnswer};
use crate::types::costs::{AdditionalCost, AlternativeCost};
use crate::types::effects::{ModeIndex, ObjectValue};
use crate::types::ids::{AbilityId, ObjectId, ObjectOrPlayerId, PlayerId};
use crate::types::mana::{ManaCost, ManaType};
use crate::oracle::x_values::{LegalXValues, OfferedNumbers};
use crate::decision::question::{contributions_in_option_order, DecisionContext, Question, DecisionOption, CostPart, RejectionReason, TotalBound};
use crate::decision::provider::{DecisionProvider, PriorityAction};

use super::answer_checking::{answer_allocate, answer_pick_n, validate_ordering, validate_pick_n, validate_pick_number};

/// CR 601.2b, 603.3c — the modes of `source`, one of `groups`, the legal
/// choices `oracle::modes` listed (CR 700.2a), each mode shown by its `mode_texts`.
///
/// One legal group is announced without asking, and recorded. `groups` is
/// never empty: no legal choice is the caller's rewind or removal, not a
/// question.
pub fn ask_choose_modes(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    source: ObjectId,
    mode_texts: Vec<(ModeIndex, &'static str)>,
    mut groups: Vec<Vec<ModeIndex>>,
) -> Vec<ModeIndex> {
    let options: Vec<DecisionOption> = groups.iter().cloned().map(DecisionOption::Modes).collect();
    let ctx = DecisionContext::FirstAsk(Question::ChooseModes { source, mode_texts });
    let picked = answer_pick_n(dp, game, player, ctx, &options, (1, 1));
    groups.swap_remove(picked[0])
}

/// CR 601.2b — choose the value of X for `source` from `legal_x_values`, which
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
    legal_x_values: LegalXValues,
) -> u64 {
    let LegalXValues { offered, x_cant_be_zero, bound } = legal_x_values;
    let asked_as = |offered: Box<OfferedNumbers>| Question::ChooseXValue { source, legal_x_values: Box::new(LegalXValues { offered: *offered, x_cant_be_zero, bound }) };
    answer_pick_number(dp, game, player, offered, asked_as)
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
    let ctx = DecisionContext::FirstAsk(asked_as(Box::new(offered_numbers.clone())));
    pick_number_from_offered_numbers(dp, game, player, &ctx, offered_numbers)
}

/// One number of `offered`, asked as `ctx`: an interval is a `pick_number`;
/// a set with a gap, which only a rule cuts, a `pick_n` over its numbers.
fn pick_number_from_offered_numbers(dp: &dyn DecisionProvider, game: &GameState, player: PlayerId, ctx: &DecisionContext, offered: OfferedNumbers) -> u64 {
    match offered {
        OfferedNumbers::Interval { at_least, at_most } => {
            let value = dp.pick_number(game, player, ctx, at_least, at_most);
            validate_pick_number(value, at_least, at_most, game, player, ctx);
            value
        }
        OfferedNumbers::Set(values) => {
            let options: Vec<DecisionOption> = values.iter().map(|&x| DecisionOption::Number(x)).collect();
            let index = dp.pick_n(game, player, ctx, &options, (1, 1));
            validate_pick_n(&index, &options, (1, 1), game, player, ctx);
            values[index[0]]
        }
        // No most: the question's kind says so, and the range asked ends at
        // the largest number there is. How far up to go is the answerer's.
        OfferedNumbers::NoTop { at_least } => {
            let value = dp.pick_number(game, player, ctx, at_least, u64::MAX);
            validate_pick_number(value, at_least, u64::MAX, game, player, ctx);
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
    let ctx = DecisionContext::FirstAsk(Question::ChooseAlternativeCost { source });
    let index = dp.pick_n(game, player, &ctx, &options, (1, 1));
    validate_pick_n(&index, &options, (1, 1), game, player, &ctx);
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
    let ctx = DecisionContext::FirstAsk(Question::ChooseAdditionalCosts { source });
    let indices = dp.pick_n(game, player, &ctx, &options, (0, available.len()));
    validate_pick_n(
        &indices,
        &options,
        (0, available.len()),
        game, player, &ctx,
    );
    indices
}

/// CR 601.2c — the targets of one "target" in `source`'s text, chosen as it
/// is put on the stack.
///
/// `legal_selections` contains every legal target (objects AND players).
/// Returns the chosen `ObjectOrPlayerId`s.
pub fn ask_choose_targets(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    source: ObjectId,
    legal_selections: &[ObjectOrPlayerId],
    min_selections: usize,
    max_selections: usize,
) -> Vec<ObjectOrPlayerId> {
    ask_choose_set_of_objects_and_or_players(dp, game, player, Question::ChooseTargets { source }, legal_selections, min_selections, max_selections)
}

/// CR 115.10 — the objects or players `source` has `player` choose without
/// targeting them: a choose step's objects and an edict's pick as it
/// resolves (CR 608.2d), or the host of an Aura entering without being cast
/// (CR 303.4f).
///
/// `legal_selections` contains everything that may be chosen. Returns the
/// chosen `ObjectOrPlayerId`s.
pub fn ask_choose_without_targeting(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    source: ObjectId,
    legal_selections: &[ObjectOrPlayerId],
    min_selections: usize,
    max_selections: usize,
) -> Vec<ObjectOrPlayerId> {
    ask_choose_set_of_objects_and_or_players(dp, game, player, Question::ChooseWithoutTargeting { source }, legal_selections, min_selections, max_selections)
}

/// `question` over `legal_selections`: what choosing targets and choosing
/// without targeting share.
fn ask_choose_set_of_objects_and_or_players(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    question: Question,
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
    let ctx = DecisionContext::FirstAsk(question);
    // A fixed count that takes every legal selection is answered unasked, in
    // `legal_selections` order for `ask_discard`'s reason; one legal target
    // for "target creature" is the common shape of it.
    let indices = answer_pick_n(dp, game, player, ctx, &options, (min_selections, max_selections));
    indices.iter().map(|&i| legal_selections[i]).collect()
}

/// A choose step's objects under a total (CR 608.2d): `bounds` of `object_contributions_to_total`'
/// objects, whose numbers add up to a total `total_bound` allows.
///
/// Asked until the answer does: an answer outside it is refused and asked
/// again, with the total it came to. `None`
/// where the bound allows no pick at all ("total power 10 or greater" of
/// creatures that do not reach it), which is a choice that cannot be made; and
/// where it allows none but the empty pick, that is the answer, not asked.
pub fn ask_choose_objects_with_a_total(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    metadata: ChoiceMetadata,
    total_kind: ObjectValue,
    total_bound: TotalBound,
    object_contributions_to_total: &[(ObjectId, i64)],
    bounds: (usize, usize),
) -> Option<Vec<ObjectId>> {
    let options: Vec<DecisionOption> = object_contributions_to_total.iter().map(|(id, _)| DecisionOption::Object(*id)).collect();
    let contribution_of_each_option = contributions_in_option_order(object_contributions_to_total, &options);
    let some_pick_is_allowed = |bounds: (usize, usize)| total_bound.find_an_allowed_pick_if_any(&contribution_of_each_option, bounds).is_some();
    if !some_pick_is_allowed(bounds) {
        return None;
    }
    // Nothing to choose from, as for any pick, is no question.
    if object_contributions_to_total.is_empty() || bounds.1 == 0 {
        return Some(Vec::new());
    }
    let question = Question::ChooseObjectsWithATotal { metadata, total_kind, total_bound, object_contributions_to_total: object_contributions_to_total.to_vec() };
    if bounds.0 == 0 && !some_pick_is_allowed((1, bounds.1)) {
        game.note_unasked(player, Unasked::OneLegalAnswer, || (question, UnaskedAnswer::Picks(Vec::new())));
        return Some(Vec::new());
    }
    let mut rejection_reason = None;
    loop {
        let ctx = DecisionContext::asked(question.clone(), rejection_reason.take());
        let picked = dp.pick_n(game, player, &ctx, &options, bounds);
        validate_pick_n(&picked, &options, bounds, game, player, &ctx);
        if total_bound.allows_pick(&contribution_of_each_option, &picked) {
            return Some(picked.iter().map(|&at| object_contributions_to_total[at].0).collect());
        }
        let total = picked.iter().map(|&at| contribution_of_each_option[at]).fold(0, i64::saturating_add);
        rejection_reason = Some(RejectionReason::TotalOutsideTheBound { total_kind, total, total_bound });
    }
}

/// Divide `total` among `recipients`, each receiving at least one: the
/// targets as they are announced (CR 601.2d), or the objects chosen as an
/// effect applies (608.2d).
///
/// One of them, or as many of them as `total`, is one split
/// and not asked. Returns each one's share, in `recipients`' order.
pub fn ask_divide_among_recipients(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    source: ObjectId,
    recipients: &[ObjectOrPlayerId],
    total: u64,
) -> Vec<u64> {
    let ctx = DecisionContext::FirstAsk(Question::DivideAmongRecipients { source });
    answer_allocate(dp, game, player, ctx, total, &recipient_options(recipients), &vec![1; recipients.len()], None)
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
pub fn ask_mana_ability_window(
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
    let ctx = DecisionContext::FirstAsk(Question::ManaAbilityWindow {
        paying_for,
        remaining_cost: remaining_cost.clone(),
    });
    // (0, 1): 0 = decline / stop, 1 = activate one ability
    let indices = dp.pick_n(game, player, &ctx, &options, (0, 1));
    validate_pick_n(&indices, &options, (0, 1), game, player, &ctx);
    if indices.is_empty() {
        None
    } else {
        Some(legal[indices[0]])
    }
}

/// CR 601.2f — the order in which two or more cost reductions apply.
///
/// `paying_for` is the spell or ability whose cost is reduced; `cost_reducing_objects` are the
/// reductions' own sources in the battlefield's id order, so the permutation
/// returned means the same thing in every process. One reduction has no
/// order to choose and must not reach here.
pub fn ask_order_cost_reductions(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    paying_for: ObjectId,
    cost_reducing_objects: &[ObjectId],
) -> Vec<usize> {
    debug_assert!(cost_reducing_objects.len() >= 2, "CR 601.2f: one reduction has no order to choose");
    ask_order_of_objects(dp, game, player, Question::OrderCostReductions { paying_for }, cost_reducing_objects)
}

/// An order of `objects`, each by what it is: the three orders over objects.
pub(super) fn ask_order_of_objects(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    question: Question,
    objects: &[ObjectId],
) -> Vec<usize> {
    let options: Vec<DecisionOption> = objects.iter().map(|id| DecisionOption::Object(*id)).collect();
    let ctx = DecisionContext::FirstAsk(question);
    let order = dp.choose_ordering(game, player, &ctx, &options);
    validate_ordering(&order, &options, game, player, &ctx);
    order
}

/// CR 601.2h — the order `parts` of a payment are paid in, the first first.
/// `rejection_reason` says why the last answer was refused and the question
/// is asked again: an order that pays what another part needs first leaves
/// that part unpayable.
pub fn ask_order_cost_payments(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    paying_for: ObjectId,
    parts: &[CostPart],
    rejection_reason: Option<RejectionReason>,
) -> Vec<usize> {
    debug_assert!(parts.len() >= 2, "CR 601.2h: one part has no order to choose");
    let options: Vec<DecisionOption> = parts.iter().cloned().map(DecisionOption::CostPart).collect();
    let ctx = DecisionContext::asked(Question::OrderCostPayments { paying_for }, rejection_reason);
    let order = dp.choose_ordering(game, player, &ctx, &options);
    validate_ordering(&order, &options, game, player, &ctx);
    order
}

/// CR 613.7m — the order `objects`, `player`'s, receive their timestamps in,
/// the earliest first. Two or more only, and only where
/// `engine::simultaneous_timestamps` cannot show that every order agrees.
pub fn ask_order_simultaneous_timestamps(dp: &dyn DecisionProvider, game: &GameState, player: PlayerId, objects: &[ObjectId]) -> Vec<usize> {
    debug_assert!(objects.len() >= 2, "CR 613.7m: one object has no order to choose");
    ask_order_of_objects(dp, game, player, Question::OrderSimultaneousTimestamps, objects)
}

/// The most each mana type can pay toward `mana_cost`'s generic part: the
/// pool's mana of that type, less the pips that need it (CR 601.2h). A cap
/// for each bucket, not a payment: what the generic split's ask clamps to,
/// and what its why says.
pub(crate) fn most_each_mana_type_can_pay_to_generic(mana_cost: &ManaCost, available_mana_types: &[(ManaType, u64)]) -> Vec<u64> {
    let pips = mana_cost.demand_without_choices();
    available_mana_types.iter().map(|(mana_type, amount)| amount.saturating_sub(pips.pips_of(*mana_type))).collect()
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
pub fn ask_choose_mana_types_to_pay_generic(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    paying_for: ObjectId,
    mana_cost: &ManaCost,
    available_mana_types: &[(ManaType, u64)],
    generic_count: u64,
) -> HashMap<ManaType, u64> {
    if generic_count == 0 || available_mana_types.is_empty() {
        return HashMap::new();
    }
    let buckets: Vec<DecisionOption> = available_mana_types
        .iter()
        .map(|(mana_type, _)| DecisionOption::ManaType(*mana_type))
        .collect();
    let ctx = DecisionContext::FirstAsk(Question::ChooseManaTypesToPayGeneric {
        paying_for,
        mana_cost: mana_cost.clone(),
    });
    let mins = vec![0u64; buckets.len()];
    let maxs = most_each_mana_type_can_pay_to_generic(mana_cost, available_mana_types);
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
    let alloc = answer_allocate(
        dp, game, player, ctx, generic_count, &buckets, &mins, Some(&maxs),
    );

    // per_bucket_maxs already enforces that each allocation leaves every pip
    // its own mana — no post-hoc check needed.

    available_mana_types
        .iter()
        .zip(alloc.iter())
        .filter(|(_, a)| **a > 0)
        .map(|((mana_type, _), amount)| (*mana_type, *amount))
        .collect()
}

/// Choose which permanents pay a `Cost::Sacrifice` (CR 601.2h, 701.21a).
///
/// `candidates` is every permanent the payer controls that matches the cost's
/// filter, in id order; `how_many` is how many the cost takes.
///
/// With exactly `how_many` candidates the payment has one legal answer, taken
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
    let ctx = DecisionContext::FirstAsk(Question::ChooseSacrificeForCost { paying_for, how_many });
    let picks = answer_pick_n(dp, game, player, ctx, &options, (n, n));
    picks.into_iter().map(|i| candidates[i]).collect()
}
