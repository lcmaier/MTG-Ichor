//! The kinds of counter a permanent or a player can have (CR 122.1).

counted_enum! {
/// Counter types that can be placed on permanents/players.
///
/// One enum for both subjects — CR 701.34a's proliferate gives "each one
/// additional counter of each kind that permanent or player already has" in
/// one sweep, and a kind is a kind wherever it sits. `Ord` because a player's
/// counters are a `BTreeMap` keyed on this: a map that iterates in enum order
/// is process-independent, which `CLAUDE.md`'s determinism rule asks of any
/// collection that reaches a count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CounterType {
    PlusOnePlusOne,
    MinusOneMinusOne,
    Loyalty,
    Charge,
    /// Simic Ascendancy's: no rule gives it a meaning, so only the cards
    /// that count it read it.
    Growth,
    // --- Counters a player has (CR 122.1's "or player") ---
    /// CR 122.1f — ten or more and the player loses (CR 704.5c). Read off
    /// `PlayerState::counter_count`; infect's poison half (CR 120.3b) is the
    /// producer that is not built yet.
    Poison,
    /// CR 107.14 — the energy symbol {E} is one of these. Live Fast's "get
    /// {E}{E}" is the producer; paying {E} is a cost that waits for its card.
    Energy,
    // Keyword counters (rule 122.1b)
    Flying,
    Deathtouch,
    Lifelink,
    Trample,
    FirstStrike,
    DoubleStrike,
    Hexproof,
    Indestructible,
    Menace,
    Reach,
    Vigilance,
    Haste,

    // --- Counters that create a replacement effect (rule 122.1c/d/h) ---
    //
    // No card says what these three do; the rule does, across 164 printed cards
    // (RB's census, 2026-08-26), and `replacement::gather` synthesizes their
    // effects from the counter, quoting the rule verbatim.
    /// CR 122.1c. Creates *two* effects: a replacement against destruction by
    /// an effect, and a prevention effect against damage.
    Shield,
    /// CR 122.1d. "If a permanent with a stun counter on it would become
    /// untapped, instead remove a stun counter from it."
    Stun,
    /// CR 122.1h. "If this permanent would be put into a graveyard from the
    /// battlefield, exile it instead."
    Finality,
    // Non-evergreen counter types added as relevant cards are implemented
}
}

impl CounterType {
    /// The kind as a person reads it: `+1/+1`, `loyalty`, `first strike`. One
    /// table for everything that prints or parses a kind — the dev GUI, the
    /// scenario parser and its writer — so a new kind fails to compile until
    /// it has a name.
    pub fn name(self) -> &'static str {
        match self {
            CounterType::PlusOnePlusOne => "+1/+1",
            CounterType::MinusOneMinusOne => "-1/-1",
            CounterType::Loyalty => "loyalty",
            CounterType::Charge => "charge",
            CounterType::Growth => "growth",
            CounterType::Poison => "poison",
            CounterType::Energy => "energy",
            CounterType::Flying => "flying",
            CounterType::Deathtouch => "deathtouch",
            CounterType::Lifelink => "lifelink",
            CounterType::Trample => "trample",
            CounterType::FirstStrike => "first strike",
            CounterType::DoubleStrike => "double strike",
            CounterType::Hexproof => "hexproof",
            CounterType::Indestructible => "indestructible",
            CounterType::Menace => "menace",
            CounterType::Reach => "reach",
            CounterType::Vigilance => "vigilance",
            CounterType::Haste => "haste",
            CounterType::Shield => "shield",
            CounterType::Stun => "stun",
            CounterType::Finality => "finality",
        }
    }

    /// Whether a counter of this kind generates a replacement effect: CR
    /// 122.1c's shield, 122.1d's stun and 122.1h's finality.
    ///
    /// **Three is the whole of CR 122.1, audited rather than assumed.** 122.1a
    /// is Layer 7c, 122.1e/f/g are SBA inputs, 122.1i is a trigger, and 122.1b's
    /// fifteen keyword counters grant a keyword. **None of those fifteen is CR
    /// 614-shaped**, and the two that come closest are the two the rules
    /// deliberately put elsewhere — indestructible is a "can't" (CR 702.12b, so
    /// `is_prohibited` rather than a `ReplacementDef`) and lifelink is a further
    /// result of the damage event (CR 120.3f), not a replacement of it. The rest
    /// are evasion, targeting, blocking, combat-damage-step, damage-assignment or
    /// turn-based rules; vigilance's "attacking doesn't cause it to tap"
    /// (702.20b) modifies the CR 508.1f turn-based action and proposes no event
    /// to replace. Exhaustive, so a new kind says which side it is on.
    pub fn makes_a_replacement(self) -> bool {
        match self {
            CounterType::Shield | CounterType::Stun | CounterType::Finality => true,
            CounterType::PlusOnePlusOne
            | CounterType::MinusOneMinusOne
            | CounterType::Loyalty
            | CounterType::Charge
            | CounterType::Growth
            | CounterType::Poison
            | CounterType::Energy
            | CounterType::Flying
            | CounterType::Deathtouch
            | CounterType::Lifelink
            | CounterType::Trample
            | CounterType::FirstStrike
            | CounterType::DoubleStrike
            | CounterType::Hexproof
            | CounterType::Indestructible
            | CounterType::Menace
            | CounterType::Reach
            | CounterType::Vigilance
            | CounterType::Haste => false,
        }
    }

    /// The kind [`Self::name`] spells as `name`.
    pub fn named(name: &str) -> Option<CounterType> {
        CounterType::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// The keyword this counter grants (CR 122.1b), or `None` if it is not a
    /// keyword counter.
    ///
    /// > A keyword counter on a permanent or on a card in a zone other than the
    /// > battlefield causes that object to gain that keyword.
    ///
    /// CR 122.1b names fifteen keywords plus their variants. Twelve of them are
    /// `CounterType` variants today; the missing three are decayed, exalted and
    /// shadow. Decayed and exalted are not `KeywordFlag`s at all -- they are
    /// quadrant-3 keywords with ability bodies (CR 702.147, 702.83), so they
    /// will arrive as `AbilityDef`s and want a different bridge than this one.
    /// Shadow is a plain flag and just has no card needing it yet.
    ///
    /// Applied in Layer 6 by `compute::apply_effects`, read straight off
    /// `PermanentState::counters` rather than registered as a continuous
    /// effect -- same treatment as the +1/+1 counters in Layer 7c, and for the
    /// same reason: the state is already owned, and reconciling registry rows
    /// against every counter mutation is the pattern that turns effect
    /// existence into a fixpoint.
    pub fn keyword_granted(self) -> Option<crate::types::keywords::KeywordFlag> {
        use crate::types::keywords::KeywordFlag as K;
        Some(match self {
            CounterType::Flying => K::Flying,
            CounterType::Deathtouch => K::Deathtouch,
            CounterType::Lifelink => K::Lifelink,
            CounterType::Trample => K::Trample,
            CounterType::FirstStrike => K::FirstStrike,
            CounterType::DoubleStrike => K::DoubleStrike,
            CounterType::Hexproof => K::Hexproof,
            CounterType::Indestructible => K::Indestructible,
            CounterType::Menace => K::Menace,
            CounterType::Reach => K::Reach,
            CounterType::Vigilance => K::Vigilance,
            CounterType::Haste => K::Haste,
            // CR 122.1b names fifteen keywords; none of these is one. The
            // three replacement counters are emphatically not keyword counters
            // — an indestructible counter grants a keyword and a shield counter
            // creates a replacement effect, and conflating them would give a
            // shielded permanent permanent protection instead of one use.
            CounterType::PlusOnePlusOne
            | CounterType::MinusOneMinusOne
            | CounterType::Loyalty
            | CounterType::Charge
            | CounterType::Growth
            | CounterType::Poison
            | CounterType::Energy
            | CounterType::Shield
            | CounterType::Stun
            | CounterType::Finality => return None,
        })
    }
}
