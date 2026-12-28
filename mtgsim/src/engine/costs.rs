//! Shared cost payment logic — CR 601.2h and 602.2b.
//!
//! All spells and ability types (mana, activated, spell casting) that need to pay costs
//! funnel through this module. This avoids duplicating the cost payment
//! pattern across mana_abilities.rs, activated.rs, etc. *Determining* a
//! spell's total cost (CR 601.2f) is `engine::cost_determination`'s.
//!
//! **Deciding is separated from performing.** [`GameState::plan_payment`]
//! takes every choice CR 601.2h's payment needs — the generic mana split, and
//! which permanents pay a `Cost::Sacrifice` — against the board as it stands
//! before anything is paid; [`GameState::pay_costs`] then performs the plan
//! and asks nobody anything. **No payment prompt is asked after a payment has
//! been performed**, which is what lets a client stage a payment and let the
//! player take it back until they confirm: the engine never holds a
//! half-performed one. It is also the shape the replacement pipeline already
//! uses for CR 704.3 (`replacement-architecture.md` §4.1).

use std::collections::HashMap;

use crate::engine::actions::{ActionContext, GameAction, ZoneChangeAct};
use crate::state::battlefield::PaidWith;
use crate::types::costs::{Cost, PaymentAct};
use crate::state::game_state::GameState;
use crate::state::layer_memo::GatedWalkInput;
use crate::types::effects::ObjectFilter;
use crate::oracle::characteristics::ObjectInformation;
use crate::types::ids::{ObjectId, ObjectOrPlayer, PlayerId};
use crate::types::mana::{ManaSpent, ManaType};
use crate::decision::ask::{ask_choose_mana_types_to_pay_generic, ask_choose_sacrifice_for_cost};
use crate::decision::question::CostComponent;
use crate::types::zones::Zone;

/// The decisions CR 601.2h's payment needs, taken against one board.
///
/// **Not a CR object.** The rules have no "payment plan"; this is the engine's
/// record of choices that 601.2h leaves to the player — the generic mana split
/// and which permanents pay each `Cost::Sacrifice` — separated out so that
/// deciding and performing do not interleave (see the module doc).
#[derive(Debug, Clone)]
pub struct PaymentPlan {
    /// The costs in the order they will be paid: [`payment_order_rank`]'s,
    /// or the player's where the order can change the game
    /// (`engine::payment_order`).
    pub(super) ordered: Vec<Cost>,
    /// How the mana component's generic part is split across the pool.
    generic_allocation: HashMap<ManaType, u64>,
    /// Which permanents pay each `Cost::Sacrifice`, keyed by index into
    /// `ordered`.
    pub(super) sacrifices: HashMap<usize, Vec<ObjectId>>,
}

impl PaymentPlan {
    /// The part at `place`, as an option names it.
    pub(super) fn part(&self, place: usize) -> CostComponent {
        CostComponent { cost: self.ordered[place].clone(), paid_with: self.sacrifices.get(&place).cloned().unwrap_or_default() }
    }

    /// Pay the parts in `order`, each by its place in `ordered` now.
    pub(super) fn pay_in(&mut self, order: &[usize]) {
        let mut sacrifices = HashMap::with_capacity(self.sacrifices.len());
        for (place, &was) in order.iter().enumerate() {
            if let Some(chosen) = self.sacrifices.remove(&was) {
                sacrifices.insert(place, chosen);
            }
        }
        self.ordered = order.iter().map(|&was| self.ordered[was].clone()).collect();
        self.sacrifices = sacrifices;
    }


    /// The permanents this plan will sacrifice, in payment order.
    #[cfg(test)]
    fn planned_sacrifices(&self) -> Vec<ObjectId> {
        let mut keys: Vec<&usize> = self.sacrifices.keys().collect();
        keys.sort();
        keys.into_iter().flat_map(|k| self.sacrifices[k].iter().copied()).collect()
    }
}

/// What a payment leaves behind for the spell or ability it paid for.
#[derive(Debug, Clone)]
pub struct Payment {
    /// The mana spent (CR 601.2h), which only the pool knows once it has been
    /// paid and CR 400.7d's facts keep.
    pub mana_spent: ManaSpent,
    /// What it used, in the order it was paid (`CostChoices::paid_with`).
    pub paid_with: Vec<PaidWith>,
}

/// Why a cost can't be paid now: the resource it needs is missing (CR 118.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CannotPay {
    /// {T}, {Q} or "sacrifice this" on a source that has left the battlefield.
    SourceGone(ObjectId),
    /// {T} on a tapped permanent, CR 118.3's own example.
    AlreadyTapped,
    /// {Q} on an untapped permanent.
    NotTapped,
    /// More mana than the pool holds, asked at CR 601.2h once the window has
    /// closed. The enumeration counts the sources too, in a reason of its own.
    PoolShort,
    /// More life than the player has (CR 119.4).
    TooLittleLife { life: i64, amount: u64 },
    /// Fewer permanents the player could sacrifice than the cost takes
    /// (CR 701.21a).
    TooFewToSacrifice { matching: usize, needed: u32 },
    /// A discard, an exile from a graveyard, or a counter: the engine checks
    /// none of them, and pays none.
    Unchecked,
}

/// The engine's own words, for an error a caller returns as text.
impl std::fmt::Display for CannotPay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CannotPay::SourceGone(id) => write!(f, "Permanent {id} not on battlefield"),
            CannotPay::AlreadyTapped => f.write_str("Permanent is already tapped"),
            CannotPay::NotTapped => f.write_str("Permanent is not tapped"),
            CannotPay::PoolShort => f.write_str("Not enough mana"),
            CannotPay::TooLittleLife { life, amount } => write!(f, "Cannot pay {amount} life, only {life} available"),
            CannotPay::TooFewToSacrifice { matching, needed } => {
                write!(f, "Cannot sacrifice {needed} permanent(s): only {matching} match")
            }
            CannotPay::Unchecked => f.write_str("Cost validation not yet implemented"),
        }
    }
}

/// CR 601.2h's payment order, as ranks. See [`payment_order_rank`].
const RANK_MANA: u8 = 0;
const RANK_MUTATES: u8 = 1;
const RANK_MOVES_AN_OBJECT: u8 = 2;


/// Where a cost sits in the order the engine pays a total cost, wherever no
/// order the player could choose changes the game.
///
/// **CR 601.2h gives the order to the player** — "they pay all costs that
/// don't involve random elements or moving objects from the library to a
/// public zone, in any order" — and `engine::payment_order` asks them where it
/// matters, keeping what follows true of the order they choose. (That
/// sentence's own two groups are not modeled: no `Cost` arm is random and
/// none moves a card out of a library, so the second group is empty for every
/// cost that exists, and an arm nothing can reach is worse than a missing
/// one.)
///
/// This is **the order in which no payment can fail after one that cannot be
/// taken back**, which is what makes CR 732.1's "any payments already made
/// are canceled" unreachable rather than unimplemented:
///
/// - rank 0, `Mana` — the one payment resting on a choice the player made, the
///   generic split, which `most_each_mana_type_can_pay_to_generic` holds to what leaves every pip
///   its mana. It is paid while nothing else has been, so that holding is not
///   all that stands before CR 732.1. `cost_determination::total`
///   already merges every mana entry into one component ahead of this
///   (`cost-architecture.md` §3.3); this extends the same argument to an
///   ability's cost list, which is its *printed* one and never merged.
/// - rank 1 — mutates, moves nothing: reads the source's tapped state or the
///   player's life, neither of which a rank-0 payment changes. Summoning
///   sickness is no cost's to read: it forbids beginning to activate (CR
///   602.5a), before anything is paid.
/// - rank 2 — moves an object. Its own payment cannot fail, because
///   `plan_payment` enumerated the candidates and `try_validate_pick_n` bounds
///   the answer; and nothing after it can fail, because nothing after it
///   exists that a removal could invalidate.
///
/// **This is 601.2h and 602.2b only.** A cost paid as an effect resolves is
/// CR 608.2c's, "in the order written", and is planned by
/// [`GameState::plan_payment_as_written`], which neither ranks nor asks.
/// 601.2h's *own* two groups are not modeled
/// because the second is empty for every `Cost` arm; `codebase-state.md`
/// item 80 owns the day it stops being.
///
/// Matched exhaustively so a new arm has to decide where it sits.
fn payment_order_rank(cost: &Cost) -> u8 {
    match cost {
        Cost::Mana(_) | Cost::AnyAmountOfMana(_) => RANK_MANA,
        Cost::TapSelf
        | Cost::UntapSelf
        | Cost::PayLife(_)
        | Cost::RemoveCounters(_, _)
        | Cost::AddCounters(_, _) => RANK_MUTATES,
        Cost::Sacrifice(_, _)
        | Cost::SacrificeSelf
        | Cost::Discard(_, _)
        | Cost::ExileFromGraveyard(_, _) => RANK_MOVES_AN_OBJECT,
    }
}

/// `costs` in [`payment_order_rank`] order. Stable, so costs of one rank keep
/// the order the card printed them in.
fn ordered_for_payment(costs: &[Cost]) -> Vec<&Cost> {
    let mut ordered: Vec<&Cost> = costs.iter().collect();
    ordered.sort_by_key(|c| payment_order_rank(c));
    ordered
}

impl GameState {
    /// Read-only check: can all costs be paid right now?
    ///
    /// The one resource check (CR 118.3): the enumeration asks it to keep an
    /// unpayable option out of the window, and casting and activating ask it
    /// again at CR 601.2h, after the mana window.
    pub fn can_pay_costs(
        &self,
        costs: &[Cost],
        player_id: PlayerId,
        source_id: ObjectId,
    ) -> Result<(), CannotPay> {
        // One cost has one order, and a mana ability's {T} alone is the
        // common list: asked without building the ordered one.
        if let [cost] = costs {
            return self.check_cost_resource(cost, player_id, source_id);
        }
        for cost in ordered_for_payment(costs) {
            self.check_cost_resource(cost, player_id, source_id)?;
        }
        Ok(())
    }

    /// CR 118.3 for a cost paid as an effect resolves: whether `player_id`
    /// has the resources `costs` take, mana counted as their pool and what
    /// their mana abilities could add (CR 605.3a), with what the other costs
    /// take kept out of it. A payment is offered only when this holds.
    /// `source_id` is the object whose text asks.
    pub(crate) fn can_pay_as_it_resolves(&self, costs: &[Cost], player_id: PlayerId, source_id: ObjectId) -> bool {
        let others: Vec<Cost> = costs.iter().filter(|cost| !matches!(cost, Cost::Mana(_))).cloned().collect();
        if self.can_pay_costs(&others, player_id, source_id).is_err() {
            return false;
        }
        let source = self.battlefield.contains_key(&source_id).then_some(source_id);
        let non_mana = crate::oracle::mana_supply::NonManaCosts { source, costs: &others };
        crate::oracle::mana_helpers::mana_payable(self, player_id, &Cost::mana_part(costs), &non_mana, &std::cell::OnceCell::new())
    }

    /// Resource check: does the player have the resources to pay this cost?
    fn check_cost_resource(
        &self,
        cost: &Cost,
        player_id: PlayerId,
        source_id: ObjectId,
    ) -> Result<(), CannotPay> {
        match cost {
            Cost::TapSelf => {
                let entry = self.battlefield.get(&source_id).ok_or(CannotPay::SourceGone(source_id))?;
                // The summoning sickness rule is no resource: it forbids
                // beginning to activate (CR 602.5a), which
                // `summoning_sickness_forbids` asks where activating begins.
                if entry.tapped {
                    return Err(CannotPay::AlreadyTapped);
                }
                Ok(())
            }
            Cost::UntapSelf => {
                let entry = self.battlefield.get(&source_id).ok_or(CannotPay::SourceGone(source_id))?;
                if !entry.tapped {
                    return Err(CannotPay::NotTapped);
                }
                Ok(())
            }
            Cost::Mana(mana_cost) => {
                if !self.players.get(player_id).is_some_and(|player| player.mana_pool.can_pay(mana_cost)) {
                    return Err(CannotPay::PoolShort);
                }
                Ok(())
            }
            // Any amount includes none (CR 107.1c).
            Cost::AnyAmountOfMana(_) => Ok(()),
            Cost::PayLife(amount) => {
                let life = self.players.get(player_id).map_or(0, |player| player.life_total);
                if life < *amount as i64 {
                    return Err(CannotPay::TooLittleLife { life, amount: *amount });
                }
                Ok(())
            }
            Cost::SacrificeSelf => {
                if !self.battlefield.contains_key(&source_id) {
                    return Err(CannotPay::SourceGone(source_id));
                }
                Ok(())
            }
            Cost::Sacrifice(filter, n) => {
                let matching = self.sacrifice_candidates(filter, player_id, Some(source_id)).len();
                if matching < *n as usize {
                    return Err(CannotPay::TooFewToSacrifice { matching, needed: *n });
                }
                Ok(())
            }
            Cost::Discard(_, _)
            | Cost::ExileFromGraveyard(_, _)
            | Cost::RemoveCounters(_, _)
            | Cost::AddCounters(_, _) => Err(CannotPay::Unchecked),
        }
    }

    /// Every permanent the player may sacrifice to pay a cost with `filter`
    /// (CR 701.21a), in a process-independent order.
    ///
    /// **"You control" is the rule's, not the filter's.** CR 701.21a — "a
    /// player can't sacrifice ... something that's a permanent they don't
    /// control" — holds whatever the card prints, so Altar's Reap's filter is
    /// `ByType(Creature)` and this supplies the rest. The source of the spell
    /// or ability is not excluded: Krark-Clan Ironworks paying its own
    /// "Sacrifice an artifact" is the filter matching normally, and
    /// "Sacrifice another creature" is the filter asked for the source's text.
    ///
    /// `source` is the object whose text it is, `None` for none; the mana
    /// inventory asks it of a mana ability's cost and of a payment's.
    pub(crate) fn sacrifice_candidates(
        &self,
        filter: &ObjectFilter,
        player_id: PlayerId,
        source: Option<ObjectId>,
    ) -> Vec<ObjectId> {
        crate::oracle::board::permanents_controlled_by(self, player_id)
            .into_iter()
            .filter(|&id| match source {
                Some(source) => self.object_matches_filter_of_source(ObjectInformation::Current(id), filter, player_id, source),
                None => self.object_matches_filter_for_instance(id, filter, player_id, crate::engine::targeting::FilterIdentity::NONE),
            })
            .collect()
    }

    /// The buckets CR 601.2h's generic split is asked over: each type of mana
    /// in `player_id`'s pool, with how much, in type order. The split's why
    /// reads the same ones.
    pub(crate) fn generic_split_buckets(&self, player_id: PlayerId) -> Vec<(ManaType, u64)> {
        let mut available: Vec<(ManaType, u64)> = self.players[player_id]
            .mana_pool
            .available()
            .iter()
            .filter(|(_, amt)| **amt > 0)
            .map(|(mt, amt)| (*mt, *amt))
            .collect();
        available.sort_by_key(|(mt, _)| *mt as u8);
        available
    }

    /// Take every choice CR 601.2h's payment needs, against one board.
    ///
    /// Reads only — nothing is paid here. `can_pay_costs` must already have
    /// passed; this asks *how* to pay, not *whether*, and the one error it
    /// returns is a cost it cannot plan at all.
    ///
    /// Every prompt a payment asks is asked here, which is the property
    /// [`Self::pay_costs`] leans on: once the first permanent moves, no
    /// decision is outstanding. See the module doc. Its order is asked last,
    /// since which permanent pays a sacrifice decides whether the order can
    /// change the game (`engine::payment_order`).
    pub fn plan_payment(
        &self,
        costs: &[Cost],
        player_id: PlayerId,
        source_id: ObjectId,
        ctx: &ActionContext,
    ) -> Result<PaymentPlan, String> {
        let ordered: Vec<Cost> = ordered_for_payment(costs).into_iter().cloned().collect();
        let mut plan = self.plan_in_order(ordered, player_id, source_id, source_id, ctx)?;
        self.settle_payment_order(&mut plan, player_id, source_id, ctx)?;
        Ok(plan)
    }

    /// [`Self::plan_payment`] for a cost paid as an effect resolves (CR
    /// 118.12): its mana, then its other parts in the order written (CR
    /// 608.2c), as `EffectPrimitive::Pay` holds them, so none is ranked and no
    /// order is asked. `source_id` is the object whose text
    /// asks, its costs' "this" (CR 113.7a); `paying_for` the resolving
    /// spell or ability, which the prompts name.
    pub fn plan_payment_as_written(
        &self,
        costs: &[Cost],
        player_id: PlayerId,
        source_id: ObjectId,
        paying_for: ObjectId,
        ctx: &ActionContext,
    ) -> Result<PaymentPlan, String> {
        self.plan_in_order(costs.to_vec(), player_id, source_id, paying_for, ctx)
    }

    /// The generic split and each sacrifice's permanents, for `ordered` paid
    /// in that order, the prompts naming `paying_for`.
    fn plan_in_order(
        &self,
        ordered: Vec<Cost>,
        player_id: PlayerId,
        source_id: ObjectId,
        paying_for: ObjectId,
        ctx: &ActionContext,
    ) -> Result<PaymentPlan, String> {
        // The mana component's generic part, split across the pool.
        let mana_cost = Cost::mana_part(&ordered);
        let generic_allocation = if mana_cost.generic_count() == 0 {
            HashMap::new()
        } else {
            let available = self.generic_split_buckets(player_id);
            ask_choose_mana_types_to_pay_generic(
                ctx.dp, self, player_id, paying_for, &mana_cost, &available,
                mana_cost.generic_count(),
            )
        };

        let mut sacrifices: HashMap<usize, Vec<ObjectId>> = HashMap::new();
        for (idx, cost) in ordered.iter().enumerate() {
            if let Cost::Sacrifice(filter, count) = cost {
                let candidates = self.sacrifice_candidates(filter, player_id, Some(source_id));
                let n = *count as usize;
                if candidates.len() < n {
                    return Err(format!(
                        "Cannot sacrifice {} permanent(s): only {} match",
                        n, candidates.len()
                    ));
                }
                let chosen = ask_choose_sacrifice_for_cost(ctx.dp, self, player_id, paying_for, *count, &candidates);
                sacrifices.insert(idx, chosen);
            }
        }

        Ok(PaymentPlan { ordered, generic_allocation, sacrifices })
    }

    /// Pay a planned total cost (CR 601.2h).
    ///
    /// Performs `plan.ordered` in order and asks nothing. If a cost can't be
    /// paid this returns an error and **costs already paid are not rolled
    /// back**: CR 732.1 would cancel them, and the engine does not build that
    /// cancellation because [`payment_order_rank`] makes it unreachable — see
    /// the debug assertion below, which is where that claim is enforced.
    ///
    /// A cost that moved an object left that object's last known information
    /// in the LKI store, framed by the cost's own batch (CR 113.7a), and the
    /// [`Payment`] names the object as it left.
    pub fn pay_costs(
        &mut self,
        plan: &PaymentPlan,
        player_id: PlayerId,
        source_id: ObjectId,
        ctx: &ActionContext,
    ) -> Result<Payment, String> {
        let mut moved_an_object = false;
        let mut payment = Payment { mana_spent: ManaSpent::NONE, paid_with: Vec::new() };
        for (idx, cost) in plan.ordered.iter().enumerate() {
            let result = self.pay_single_cost(
                cost, player_id, source_id, plan, idx, &mut payment, ctx,
            );
            if let Err(e) = result {
                // CR 732.1: "the entire action is reversed and any payments
                // already made are canceled." The engine builds no such
                // cancellation, and this is the assertion that says it never
                // needs one: nothing that can fail is paid after something
                // that cannot be taken back. A new `Cost` arm that trips this
                // has to pick a different `payment_order_rank`, or the rule
                // it needs is a rollback facility rather than an arm.
                debug_assert!(
                    !moved_an_object,
                    "CR 732.1: {:?} failed after an irreversible payment ({})",
                    cost, e,
                );
                return Err(e);
            }
            if payment_order_rank(cost) == RANK_MOVES_AN_OBJECT {
                moved_an_object = true;
            }
        }
        Ok(payment)
    }

    /// Pay a single cost from the plan. Internal helper.
    ///
    /// `idx` is this cost's position in `plan.ordered`, which is how a
    /// `Cost::Sacrifice` finds the permanents `plan_payment` chose for it.
    fn pay_single_cost(
        &mut self,
        cost: &Cost,
        player_id: PlayerId,
        source_id: ObjectId,
        plan: &PaymentPlan,
        idx: usize,
        payment: &mut Payment,
        ctx: &ActionContext,
    ) -> Result<(), String> {
        match cost {
            Cost::TapSelf => {
                self.check_cost_resource(cost, player_id, source_id).map_err(|refusal| refusal.to_string())?;
                // Through the chokepoint: CR 603.2e "becomes tapped" watchers
                // and CR 122.1d stun counters both act on this.
                self.execute_action(GameAction::Tap { object: source_id }, ctx)
            }
            Cost::UntapSelf => {
                self.check_cost_resource(cost, player_id, source_id).map_err(|refusal| refusal.to_string())?;
                // {Q} — same chokepoint as Cost::TapSelf. CR 122.1d makes Untap
                // replaceable, which is why this cannot stay a direct write.
                self.execute_action(GameAction::Untap { object: source_id }, ctx)
            }
            Cost::Mana(mana_cost) => {
                let player = self.get_player_mut(player_id)?;
                let paid = if mana_cost.generic_count() == 0 {
                    player.mana_pool.pay_specific_only(mana_cost)
                } else {
                    player.mana_pool.pay(mana_cost, &plan.generic_allocation)
                }?;
                payment.mana_spent.absorb(paid);
                self.bump_layer_epoch_if_read(GatedWalkInput::ManaPools);
                Ok(())
            }
            Cost::PayLife(amount) => {
                // CR 119.4 gates the payment on the player's *current* life
                // total, before any replacement gets to touch the loss.
                let player = self.get_player(player_id)?;
                if player.life_total < *amount as i64 {
                    return Err(format!(
                        "Cannot pay {} life, only {} available",
                        amount, player.life_total
                    ));
                }
                // "the player loses that much life" — CR 119.4's second
                // sentence, which is why this is a proposal and not a
                // subtraction. Bloodletter of Aclazotz doubles paid life
                // precisely because it is a loss.
                self.execute_action(
                    GameAction::LoseLife {
                        player: player_id,
                        amount: *amount,
                        damage_source: None,
                    },
                    ctx,
                )
            }
            Cost::SacrificeSelf => {
                self.note_sacrificed(source_id, payment)?;
                self.change_zone(source_id, crate::types::zones::Zone::Graveyard, ZoneChangeAct::Sacrificed, ctx)
            }
            Cost::Sacrifice(_, n) => {
                let chosen = plan.sacrifices.get(&idx).ok_or_else(|| {
                    format!("No sacrifice planned for cost {} ({:?})", idx, cost)
                })?;
                if chosen.len() != *n as usize {
                    return Err(format!(
                        "Planned {} sacrifice(s) for a cost of {}",
                        chosen.len(), n
                    ));
                }
                for &object in chosen {
                    self.note_sacrificed(object, payment)?;
                }
                // One batch, not a loop: the permanents paying one cost leave
                // the battlefield together, so a "whenever one or more
                // creatures die" trigger sees one event. `execute_actions` is
                // the only thing that can say that (`CLAUDE.md`).
                let batch: Vec<GameAction> = chosen
                    .iter()
                    .map(|&object| GameAction::ZoneChange {
                        object,
                        from: Zone::Battlefield,
                        to: Zone::Graveyard,
                        act: ZoneChangeAct::Sacrificed,
                    })
                    .collect();
                self.execute_actions(batch, ctx).map(|_| ())
            }
            Cost::AnyAmountOfMana(unit) => {
                Err(format!("any amount of {unit} reached payment with no amount chosen: what is paid is the mana the chosen amount comes to"))
            }
            Cost::Discard(_, _)
            | Cost::ExileFromGraveyard(_, _)
            | Cost::RemoveCounters(_, _)
            | Cost::AddCounters(_, _) => {
                Err(format!("Cost {:?} payment not yet implemented", cost))
            }
        }
    }

    /// `object`, about to be sacrificed, as the existence the payment used:
    /// taken before it moves, since the move ends that existence (CR 400.7).
    fn note_sacrificed(&self, object: ObjectId, payment: &mut Payment) -> Result<(), String> {
        let used = ObjectOrPlayer::Object(self.existence_for_record(object)?);
        payment.paid_with.push(PaidWith { used, act: PaymentAct::Sacrificed });
        Ok(())
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::test_ctx;
    use crate::objects::card_data::CardDataBuilder;
    use crate::types::costs::Cost;
    use crate::objects::object::GameObject;
    use crate::oracle::characteristics::summoning_sickness_forbids;
    use crate::state::battlefield::PermanentState;
    use crate::state::game_state::GameState;
    use crate::types::card_types::*;
    use crate::types::mana::{ManaCost, ManaSpent, ManaType};
    use crate::types::zones::Zone;

    /// Plan and pay in one step, for a board where the plan asks nothing.
    ///
    /// Production code never gets to collapse these two — a plan is taken
    /// against one board and performed against it — but a test whose costs
    /// hold no choice has nothing to script between them.
    fn plan_and_pay(
        game: &mut GameState,
        costs: &[Cost],
        player: crate::types::ids::PlayerId,
        source: crate::types::ids::ObjectId,
        ctx: &crate::engine::actions::ActionContext,
    ) -> Result<ManaSpent, String> {
        let plan = game.plan_payment(costs, player, source, ctx)?;
        game.pay_costs(&plan, player, source, ctx).map(|payment| payment.mana_spent)
    }

    fn setup_with_forest() -> (GameState, crate::types::ids::ObjectId) {
        let mut game = GameState::new(2, 20);
        game.record_events();
        let forest = CardDataBuilder::new("Forest")
            .card_type(CardType::Land)
            .supertype(Supertype::Basic)
            .subtype(Subtype::Land(LandType::Forest))
            .mana_ability_single(ManaType::Green)
            .build();
        let obj = GameObject::new(forest, 0, Zone::Battlefield);
        let id = game.add_object(obj);
        let entry = PermanentState::new(id, 0, 0);
        game.insert_battlefield_entity(id, entry);
        (game, id)
    }

    #[test]
    fn test_pay_tap_cost() {
        let (mut game, forest_id) = setup_with_forest();
        plan_and_pay(&mut game, &[Cost::TapSelf], 0, forest_id, &test_ctx()).unwrap();
        assert!(game.battlefield.get(&forest_id).unwrap().tapped);
    }

    #[test]
    fn test_pay_tap_cost_already_tapped() {
        let (mut game, forest_id) = setup_with_forest();
        plan_and_pay(&mut game, &[Cost::TapSelf], 0, forest_id, &test_ctx()).unwrap();
        assert!(plan_and_pay(&mut game, &[Cost::TapSelf], 0, forest_id, &test_ctx()).is_err());
    }

    #[test]
    fn test_pay_mana_cost_specific() {
        let (mut game, _) = setup_with_forest();
        game.players[0].mana_pool.add(ManaType::Green, 2);
        let cost = ManaCost::build(&[ManaType::Green], 0);
        plan_and_pay(&mut game, &[Cost::Mana(cost)], 0, crate::types::ids::new_object_id(), &test_ctx()).unwrap();
        assert_eq!(game.players[0].mana_pool.amount(ManaType::Green), 1);
    }

    #[test]
    fn test_pay_mana_cost_with_generic() {
        let (mut game, _) = setup_with_forest();
        game.players[0].mana_pool.add(ManaType::Green, 2);
        game.players[0].mana_pool.add(ManaType::Red, 1);
        // Cost: {1}{G} — the player chooses to spend Red for the generic, and
        // the choice is the plan's, not the payment's.
        let cost = ManaCost::build(&[ManaType::Green], 1);
        let dp = crate::decision::provider::ScriptedDecisionProvider::new();
        let source = crate::types::ids::new_object_id();
        let mana = crate::decision::question::DecisionOption::ManaTypeToPayGeneric;
        dp.expect_allocation(
            crate::decision::question::Question::ChooseManaTypesToPayGeneric { paying_for: source, total_mana_cost: cost.clone() },
            vec![(mana(ManaType::Red), 1), (mana(ManaType::Green), 0)],
        );
        let ctx = crate::engine::actions::ActionContext::new(&dp);
        let costs = [Cost::Mana(cost)];
        let plan = game.plan_payment(&costs, 0, source, &ctx).unwrap();
        game.pay_costs(&plan, 0, source, &ctx).unwrap();
        assert_eq!(game.players[0].mana_pool.amount(ManaType::Green), 1);
        assert_eq!(game.players[0].mana_pool.amount(ManaType::Red), 0);
    }

    #[test]
    fn test_pay_life_cost() {
        let (mut game, forest_id) = setup_with_forest();
        plan_and_pay(&mut game, &[Cost::PayLife(3)], 0, forest_id, &test_ctx()).unwrap();
        assert_eq!(game.players[0].life_total, 17);
    }

    #[test]
    fn test_paying_life_is_a_life_loss() {
        let (mut game, forest_id) = setup_with_forest();
        let before = game.recorded_events().len();

        plan_and_pay(&mut game, &[Cost::PayLife(3)], 0, forest_id, &test_ctx()).unwrap();

        // CR 119.4: "the player loses that much life", so paying life is a
        // proposed loss. Bloodletter of Aclazotz doubles paid life precisely
        // because it *is* a loss, and it can only do that if this is proposed.
        let changes: Vec<(i64, i64)> = game.recorded_events().records_from(before).iter()
            .filter_map(|r| match &r.event {
                crate::events::event::GameEvent::LifeChanged { player_id: 0, old, new, .. }
                    => Some((*old, *new)),
                _ => None,
            })
            .collect();
        assert_eq!(changes, vec![(20, 17)]);
    }

    #[test]
    fn test_pay_life_cost_insufficient() {
        let (mut game, forest_id) = setup_with_forest();
        assert!(plan_and_pay(&mut game, &[Cost::PayLife(21)], 0, forest_id, &test_ctx()).is_err());
    }

    // --- Cost::UntapSelf ({Q}) and summoning sickness ---

    fn setup_creature_on_turn(turn: u32, keywords: Vec<crate::types::keywords::FlagKeyword>) -> (GameState, crate::types::ids::ObjectId) {
        let mut game = GameState::new(2, 20);
        game.begin_turn(turn, 0);
        let mut builder = CardDataBuilder::new("Test Creature")
            .card_type(CardType::Creature)
            .power_toughness(2, 2);
        for kw in keywords {
            builder = builder.flag_keyword(kw);
        }
        let data = builder.build();
        let obj = GameObject::new(data, 0, Zone::Battlefield);
        let id = game.add_object(obj);
        let mut entry = PermanentState::new(id, 0, turn);
        // Start tapped so {Q} (untap) is payable resource-wise
        entry.tapped = true;
        game.insert_battlefield_entity(id, entry);
        (game, id)
    }

    #[test]
    fn test_untap_cost_blocked_by_summoning_sickness() {
        // Creature enters on turn 1, game is on turn 1 → summoning sick, so an
        // ability with {Q} cannot begin to be activated (CR 602.5a). The {Q}
        // itself is no resource it lacks.
        let (game, creature_id) = setup_creature_on_turn(1, vec![]);
        assert!(summoning_sickness_forbids(&game, creature_id, &[Cost::UntapSelf]));
        assert_eq!(game.can_pay_costs(&[Cost::UntapSelf], 0, creature_id), Ok(()));
    }

    #[test]
    fn test_untap_cost_allowed_with_haste() {
        // Creature with haste enters on turn 1, game is on turn 1 → haste bypasses sickness
        let (mut game, creature_id) = setup_creature_on_turn(1, vec![crate::types::keywords::FlagKeyword::Haste]);
        plan_and_pay(&mut game, &[Cost::UntapSelf], 0, creature_id, &test_ctx()).unwrap();
        assert!(!game.battlefield.get(&creature_id).unwrap().tapped);
    }

    #[test]
    fn test_untap_cost_allowed_on_noncreature() {
        // Artifact (non-creature) with {Q} cost — no summoning sickness restriction
        let mut game = GameState::new(2, 20);
        game.begin_turn(1, 0);
        let data = CardDataBuilder::new("Test Artifact")
            .card_type(CardType::Artifact)
            .build();
        let obj = GameObject::new(data, 0, Zone::Battlefield);
        let id = game.add_object(obj);
        let mut entry = PermanentState::new(id, 0, 1);
        entry.tapped = true;
        game.insert_battlefield_entity(id, entry);

        plan_and_pay(&mut game, &[Cost::UntapSelf], 0, id, &test_ctx()).unwrap();
        assert!(!game.battlefield.get(&id).unwrap().tapped);
    }

    #[test]
    fn test_untap_cost_blocked_on_the_turn_its_clock_starts() {
        // CR 302.6's clock started on turn 3, its controller's turn, staged as
        // the arrival it seeds from: sick, so {Q} cannot be activated. A Layer 2
        // change starting the clock is phase_lg's
        // `test_gaining_control_gives_the_creature_summoning_sickness`.
        let (mut game, creature_id) = setup_creature_on_turn(1, vec![]);
        game.begin_turn(3, 0);
        game.battlefield.get_mut(&creature_id).unwrap().entered_battlefield_turn = 3;
        game.battlefield.get_mut(&creature_id).unwrap().control_began_turn = 3;
        game.battlefield.get_mut(&creature_id).unwrap().tapped = true;

        assert!(summoning_sickness_forbids(&game, creature_id, &[Cost::UntapSelf]));
    }

    #[test]
    fn test_untap_cost_allowed_with_haste_on_the_turn_its_clock_starts() {
        // The same clock, and haste bypasses it for {Q} (CR 702.10c)
        let (mut game, creature_id) = setup_creature_on_turn(1, vec![crate::types::keywords::FlagKeyword::Haste]);
        game.begin_turn(3, 0);
        game.battlefield.get_mut(&creature_id).unwrap().entered_battlefield_turn = 3;
        game.battlefield.get_mut(&creature_id).unwrap().control_began_turn = 3;
        game.battlefield.get_mut(&creature_id).unwrap().tapped = true;

        plan_and_pay(&mut game, &[Cost::UntapSelf], 0, creature_id, &test_ctx()).unwrap();
        assert!(!game.battlefield.get(&creature_id).unwrap().tapped);
    }

    // --- CR 601.2h payment order, and the CR 732.1 claim it buys ---

    /// A creature `player` controls, on the battlefield.
    fn add_creature(game: &mut GameState, player: crate::types::ids::PlayerId, name: &str)
        -> crate::types::ids::ObjectId
    {
        let data = CardDataBuilder::new(name)
            .card_type(CardType::Creature)
            .power_toughness(1, 1)
            .build();
        let obj = GameObject::new(data, player, Zone::Battlefield);
        let id = game.add_object(obj);
        game.insert_battlefield_entity(id, PermanentState::new(id, player, 0));
        id
    }

    fn creature_filter() -> crate::types::effects::ObjectFilter {
        crate::types::effects::ObjectFilter::ByType(CardType::Creature)
    }

    #[test]
    fn test_mana_is_paid_first_and_object_moves_last() {
        // CR 601.2h leaves the order to the player and the engine picks one.
        // It picks this one: the only cost that can fail on a player's choice
        // is the mana split, and it is paid while nothing has moved.
        let costs = [
            Cost::Sacrifice(creature_filter(), 1),
            Cost::TapSelf,
            Cost::Mana(ManaCost::build(&[ManaType::Red], 0)),
        ];
        let ordered: Vec<&Cost> = ordered_for_payment(&costs);
        assert!(matches!(ordered[0], Cost::Mana(_)));
        assert!(matches!(ordered[1], Cost::TapSelf));
        assert!(matches!(ordered[2], Cost::Sacrifice(_, _)));
    }

    #[test]
    fn test_payment_order_is_stable_within_a_rank() {
        // Two costs of one rank keep the order the card printed them in —
        // the engine reorders only what the theorem needs it to.
        let costs = [Cost::TapSelf, Cost::PayLife(1), Cost::UntapSelf];
        let ordered = ordered_for_payment(&costs);
        assert!(matches!(ordered[0], Cost::TapSelf));
        assert!(matches!(ordered[1], Cost::PayLife(_)));
        assert!(matches!(ordered[2], Cost::UntapSelf));
    }

    #[test]
    fn test_every_object_moving_cost_ranks_last() {
        // The gate the 732.1 argument rests on: a cost that takes an object
        // out of its zone is never followed by one that could fail. Listed
        // rather than derived, so adding an arm to `Cost` fails here first.
        for cost in [
            Cost::SacrificeSelf,
            Cost::Sacrifice(creature_filter(), 1),
            Cost::Discard(crate::types::effects::ObjectFilter::All, 1),
            Cost::ExileFromGraveyard(crate::types::effects::ObjectFilter::All, 1),
        ] {
            assert_eq!(
                payment_order_rank(&cost), RANK_MOVES_AN_OBJECT,
                "{:?} moves an object and must be paid last", cost,
            );
        }
    }

    #[test]
    fn test_sacrifice_candidates_are_only_permanents_you_control() {
        // CR 701.21a: "a player can't sacrifice ... a permanent they don't
        // control" — a rule, not something the card's filter has to say.
        let mut game = GameState::new(2, 20);
        let mine = add_creature(&mut game, 0, "Mine");
        let theirs = add_creature(&mut game, 1, "Theirs");

        let candidates = game.sacrifice_candidates(&creature_filter(), 0, Some(ObjectId::UNASSIGNED));
        assert_eq!(candidates, vec![mine]);
        assert!(!candidates.contains(&theirs));
    }

    #[test]
    fn test_sacrifice_with_exactly_enough_candidates_asks_nothing() {
        // `CLAUDE.md`: never prompt with fewer than two candidates. One
        // creature for "sacrifice a creature" is a forced payment, and a
        // ScriptedDecisionProvider with an empty queue panics if asked.
        let mut game = GameState::new(2, 20);
        let victim = add_creature(&mut game, 0, "Only Creature");
        let costs = [Cost::Sacrifice(creature_filter(), 1)];

        plan_and_pay(&mut game, &costs, 0, victim, &test_ctx()).unwrap();

        assert!(!game.battlefield.contains_key(&victim));
        assert!(game.players[0].graveyard.contains(&victim));
    }

    #[test]
    fn test_sacrifice_with_a_choice_asks_and_honors_the_pick() {
        let mut game = GameState::new(2, 20);
        let first = add_creature(&mut game, 0, "First");
        let second = add_creature(&mut game, 0, "Second");

        let dp = crate::decision::provider::ScriptedDecisionProvider::new();
        dp.expect_picks(
            crate::decision::question::Question::ChooseSacrificeForCost {
                paying_for: first,
                how_many: 1,
            },
            vec![crate::decision::question::DecisionOption::Object(second)],
        );
        let ctx = crate::engine::actions::ActionContext::new(&dp);
        let costs = [Cost::Sacrifice(creature_filter(), 1)];

        let plan = game.plan_payment(&costs, 0, first, &ctx).unwrap();
        assert_eq!(plan.planned_sacrifices(), vec![second]);
        game.pay_costs(&plan, 0, first, &ctx).unwrap();

        assert!(game.battlefield.contains_key(&first));
        assert!(!game.battlefield.contains_key(&second));
    }

    #[test]
    fn test_the_source_pays_its_own_sacrifice_cost() {
        // Krark-Clan Ironworks' shape at the unit level: the filter matches
        // the permanent whose cost it is, and nothing excludes it.
        let mut game = GameState::new(2, 20);
        let source = add_creature(&mut game, 0, "Self-Eater");
        let costs = [Cost::Sacrifice(creature_filter(), 1)];

        let plan = game.plan_payment(&costs, 0, source, &test_ctx()).unwrap();
        assert_eq!(plan.planned_sacrifices(), vec![source]);
        game.pay_costs(&plan, 0, source, &test_ctx()).unwrap();
        assert!(!game.battlefield.contains_key(&source));
    }

    #[test]
    fn test_two_permanents_for_one_cost_leave_together() {
        // One cost, one event: the permanents paying `Sacrifice(f, 2)` go
        // through a single `execute_actions` batch, so a "whenever one or
        // more creatures die" trigger will see one event and not two.
        let mut game = GameState::new(2, 20);
        game.record_events();
        let a = add_creature(&mut game, 0, "A");
        let b = add_creature(&mut game, 0, "B");
        let costs = [Cost::Sacrifice(creature_filter(), 2)];
        let before = game.recorded_events().len();

        plan_and_pay(&mut game, &costs, 0, a, &test_ctx()).unwrap();

        assert!(!game.battlefield.contains_key(&a));
        assert!(!game.battlefield.contains_key(&b));
        let batches: std::collections::HashSet<_> = game.recorded_events().records_from(before)
            .iter()
            .filter(|r| matches!(
                r.event,
                crate::events::event::GameEvent::ZoneChange { .. },
            ))
            .map(|r| r.batch())
            .collect();
        assert_eq!(batches.len(), 1, "two sacrifices for one cost are one event");
    }

    #[test]
    fn test_sacrifice_is_unpayable_without_enough_candidates() {
        let mut game = GameState::new(2, 20);
        let lone = add_creature(&mut game, 0, "Lone");
        let costs = [Cost::Sacrifice(creature_filter(), 2)];

        assert!(game.can_pay_costs(&costs, 0, lone).is_err());
        assert!(game.plan_payment(&costs, 0, lone, &test_ctx()).is_err());
    }
}
