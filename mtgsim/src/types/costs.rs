use super::effects::{CounterType, ObjectFilter};
use super::mana::{ManaCost, ManaSymbol};

/// Costs that must be paid to activate an ability or cast a spell.
///
/// Only `Tap`, `Untap`, `Mana`, `PayLife`, `SacrificeSelf` and `Sacrifice` are
/// fully implemented.
/// Other variants exist for forward-compatibility; `can_pay_costs` and
/// `pay_single_cost` return `Err("not yet implemented")` for them.
#[derive(Debug, Clone, PartialEq)]
pub enum Cost {
    /// {T}: "tap this permanent" (CR 107.5). A cost that taps some other
    /// permanent is not this one.
    TapSelf,
    /// {Q}: "untap this permanent" (CR 107.6). Devoted Druid.
    UntapSelf,
    /// Pay a mana cost
    Mana(ManaCost),
    /// Pay N life
    PayLife(u64),
    /// Sacrifice the source permanent
    SacrificeSelf,
    /// Sacrifice N permanents matching a filter ("Sacrifice a creature")
    Sacrifice(ObjectFilter, u32),
    /// Discard N cards matching a filter ("Discard a card")
    Discard(ObjectFilter, u32),
    /// Exile N cards from your graveyard matching a filter
    ExileFromGraveyard(ObjectFilter, u32),
    /// Remove N counters of a type from the source
    RemoveCounters(CounterType, u32),
    /// Add N counters of a type to the source (e.g. blight counters)
    AddCounters(CounterType, u32),
    /// "Any amount of {R}": this one mana symbol, as many times as the payer
    /// chooses, none included (CR 107.1c). `ManaSymbol::Generic` is "any
    /// amount of mana", which any type pays. A variable cost: the amount is
    /// chosen before anything is paid, and what is paid is the mana that
    /// amount comes to, never this.
    AnyAmountOfMana(ManaSymbol),
}

/// What a payment did with something it used, as a card's text names the
/// cost by its verb: "the sacrificed creature". Each other verb lands with its
/// cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaymentAct {
    Sacrificed,
}

impl Cost {
    /// Whether paying it can take the ability's source out of the zone it is
    /// activated from, so the activation's record reads the source as it was
    /// (CR 602.2b pays before it announces): a sacrifice, a discard (cycling's
    /// own card) or an exile from a graveyard (scavenge's), each of which can
    /// be the source itself.
    pub fn can_move_its_source(&self) -> bool {
        match self {
            Cost::SacrificeSelf | Cost::Sacrifice(..) | Cost::Discard(..) | Cost::ExileFromGraveyard(..) => true,
            Cost::TapSelf
            | Cost::UntapSelf
            | Cost::Mana(_)
            | Cost::AnyAmountOfMana(_)
            | Cost::PayLife(_)
            | Cost::RemoveCounters(..)
            | Cost::AddCounters(..) => false,
        }
    }

    /// Whether it is the tap or the untap symbol, {T} or {Q}: the costs the
    /// summoning sickness rule is about (CR 302.6).
    pub fn is_tap_or_untap_symbol(&self) -> bool {
        match self {
            Cost::TapSelf | Cost::UntapSelf => true,
            Cost::Mana(_)
            | Cost::AnyAmountOfMana(_)
            | Cost::PayLife(_)
            | Cost::SacrificeSelf
            | Cost::Sacrifice(..)
            | Cost::Discard(..)
            | Cost::ExileFromGraveyard(..)
            | Cost::RemoveCounters(..)
            | Cost::AddCounters(..) => false,
        }
    }

    /// The mana a cost list asks for: every `Mana` cost's symbols in order,
    /// {0} for a list with none. What CR 601.2g's window offers mana toward
    /// and CR 601.2h's plan pays. A spell's total has one (CR 601.2f merges
    /// them, `cost_determination::total`), and so does every printed
    /// ability's list.
    pub fn mana_part(costs: &[Cost]) -> ManaCost {
        let symbols = costs.iter().filter_map(|cost| if let Cost::Mana(mana) = cost { Some(&mana.symbols) } else { None }).flatten();
        ManaCost { symbols: symbols.copied().collect() }
    }

    /// A cost list split into its mana component, every `Mana` cost's symbols
    /// in order, and its other costs in theirs. The mana is `None` where the
    /// list has no mana cost at all, as an alternative cost of "pay 2 life"
    /// has none, which is not a mana cost of {0}.
    pub fn split_out_mana_costs(costs: impl IntoIterator<Item = Cost>) -> (Option<Vec<ManaSymbol>>, Vec<Cost>) {
        let mut mana: Option<Vec<ManaSymbol>> = None;
        let mut others = Vec::new();
        for cost in costs {
            match cost {
                Cost::Mana(cost) => mana.get_or_insert_with(Vec::new).extend(cost.symbols),
                other => others.push(other),
            }
        }
        (mana, others)
    }
}

/// An alternative cost that can replace a spell's mana cost (rule 118.9).
///
/// A player can only choose one alternative cost per spell cast.
/// The `Vec<Cost>` payload describes the costs to pay instead of the
/// normal mana cost: chosen at CR 601.2b (`ask_choose_alternative_cost`) and
/// paid as the total cost's base (`cost_determination::total`).
#[derive(Debug, Clone, PartialEq)]
pub enum AlternativeCost {
    Flashback(Vec<Cost>),
    Overload(Vec<Cost>),
    Dash(Vec<Cost>),
    Escape(Vec<Cost>),
    Evoke(Vec<Cost>),
    Bestow(Vec<Cost>),
    Custom(String, Vec<Cost>),
}

impl AlternativeCost {
    /// Extract the cost payload from any variant.
    pub fn costs(&self) -> &[Cost] {
        match self {
            AlternativeCost::Flashback(c)
            | AlternativeCost::Overload(c)
            | AlternativeCost::Dash(c)
            | AlternativeCost::Escape(c)
            | AlternativeCost::Evoke(c)
            | AlternativeCost::Bestow(c)
            | AlternativeCost::Custom(_, c) => c,
        }
    }
}

/// An additional cost paid on top of a spell's mana cost (rule 118.8).
///
/// A spell may have several, and **they are not all optional** — CR 118.8b
/// ("Some additional costs are optional") is a claim about *some*, and
/// 118.8c names the other kind outright: "a mandatory additional cost".
/// Every named variant here is a keyword mechanic whose keyword makes it
/// optional; [`AdditionalCost::Mandatory`] is the unnamed printed cost that
/// is not, and [`AdditionalCost::is_optional`] is the question 601.2b asks.
#[derive(Debug, Clone, PartialEq)]
pub enum AdditionalCost {
    Kicker(Vec<Cost>),
    Buyback(Vec<Cost>),
    Entwine(Vec<Cost>),
    Casualty(u32),
    Bargain,
    Strive(Vec<Cost>),
    Custom(String, Vec<Cost>),
    /// CR 118.8c's "mandatory additional cost" — Altar's Reap's "As an
    /// additional cost to cast this spell, sacrifice a creature."
    ///
    /// It carries no name because the card prints none: the keyword variants
    /// above are named for the mechanic that makes them *optional*, and an
    /// unnamed additional cost has only the costs themselves to identify it.
    /// Not announced at 601.2b — there is no intention to declare — and so
    /// not offered by `ask_choose_additional_costs`; it is simply in the total.
    Mandatory(Vec<Cost>),
}

impl AdditionalCost {
    /// Extract the cost payload from any variant.
    ///
    /// Variants without an explicit `Vec<Cost>` (e.g. `Casualty`, `Bargain`)
    /// return an empty slice **temporarily**. Both decompose into sacrifice
    /// primitives once `ObjectFilter` supports the required predicates:
    /// - `Casualty(n)` → `Sacrifice(power_n_or_greater, 1)`
    /// - `Bargain` → `Sacrifice(artifact_or_enchantment_or_token, 1)`
    ///
    /// After cost primitive consolidation, every variant will return a
    /// non-empty slice and the empty-slice fallback can be removed.
    pub fn costs(&self) -> &[Cost] {
        match self {
            AdditionalCost::Kicker(c)
            | AdditionalCost::Buyback(c)
            | AdditionalCost::Entwine(c)
            | AdditionalCost::Strive(c)
            | AdditionalCost::Custom(_, c)
            | AdditionalCost::Mandatory(c) => c,
            AdditionalCost::Casualty(_) | AdditionalCost::Bargain => &[],
        }
    }

    /// Whether CR 601.2b offers this cost to the player, or the total simply
    /// includes it (CR 118.8b/118.8c).
    ///
    /// Matched exhaustively because **a keyword is not evidence of
    /// optionality** — spree (CR 702.172a) is a mandatory keyworded additional
    /// cost, and it is unmodellable here for a different reason
    /// (`codebase-state.md` item 81). Every variant answers for itself.
    pub fn is_optional(&self) -> bool {
        match self {
            AdditionalCost::Kicker(_)
            | AdditionalCost::Buyback(_)
            | AdditionalCost::Entwine(_)
            | AdditionalCost::Casualty(_)
            | AdditionalCost::Bargain
            | AdditionalCost::Strive(_)
            | AdditionalCost::Custom(_, _) => true,
            AdditionalCost::Mandatory(_) => false,
        }
    }
}
