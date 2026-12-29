//! Replacement and prevention effects (CR 614, 615) — the type surface.
//!
//! A replacement effect is neither a `ContinuousEffect` nor an `EffectPrimitive`. It
//! does not apply in a layer, so it cannot be a registry row; it does not run
//! at resolution, so it is not an `Effect::Instruction`. It gets its own type, reached
//! through [`Effect::Replacement`](crate::types::effects::Effect::Replacement).
//!
//! The pipeline that consumes these lives in `engine::replacement`; this module
//! is data only, so that a `ReplacementDef` can be written in a card file
//! without the card file reaching into the engine.
//!
//! # Two growth contracts, and they are the point
//!
//! `replacement-architecture.md` §3.2 committed to **one** open-ended enum in
//! this phase, not two. Both contracts below are meant to be enforced in review
//! the way the layer system's "registry membership is not effect existence" is.
//!
//! - [`EventPattern`] grows on **exactly one axis**: one arm per
//!   `GameAction` variant. It is a mechanical projection of the event
//!   vocabulary, not an independent taxonomy. A card that needs a pattern this
//!   cannot express is telling you the missing thing is a `GameAction` variant
//!   or a field on one — a replacement effect can only watch for an event the
//!   engine actually proposes.
//! - [`Rewrite`] is a **closed algebra**. CR 614 and 615 enumerate what a
//!   replacement effect may do to an event and the list is short; a new arm
//!   is a claim that those rules permit an operation the list omits, and it
//!   should arrive with the rule number that says so — and with a customer,
//!   since an arm the pipeline cannot apply is worse than a missing one. The
//!   table on [`Rewrite`] lists each arm with the rule that permits it.
//!
//! Per-mechanic variety goes in [`ReplacementDef::then`], which is the existing
//! `Effect` tree — no new vocabulary at all.

use crate::types::effects::{
    AffectedSet, AmountExpr, CharacteristicChange, CounterKind, Effect, ObjectFilter, PlayerRef,
    PlayerSet, TokenDefinition,
};
use crate::state::game_state::{PhaseType, StepType};
use crate::types::ids::{ObjectId, ObjectRef, PlayerId};
use crate::types::costs::Cost;
use crate::types::mana::ManaType;
use crate::types::restriction::SourceFilter;
use crate::events::cause::{EventCause, StateBasedAction};
use crate::types::zones::{DrawFilter, Zone, ZoneChangeAct, ZoneChangePattern};
use crate::engine::actions::{GameActionKind, GameActionKindMask};

/// One replacement or prevention effect.
///
/// CR 614.1: replacement effects "watch for a particular event that would
/// happen" around "whatever they're affecting". [`Self::pattern`] is what it
/// watches for and [`Self::affected`] is what it is affecting.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplacementDef {
    /// Which proposed events this watches (CR 614.1, 615.1).
    pub pattern: EventPattern,

    /// Which objects and players it applies to.
    ///
    /// Not "which objects it shields": CR 614.1's shield is a metaphor for
    /// every replacement effect, but in *this* codebase "shield" is taken —
    /// CR 701.19a's regeneration shield and CR 122.1c's shield counter — and
    /// Kalitas protects nothing it applies to.
    ///
    /// The object half reuses the layer system's `ObjectSet`, and the reuse is
    /// load-bearing: `ThisObjectOnly` vs. `Filter` is exactly CR 614.12's "affects
    /// only that permanent (as opposed to a general subset of permanents that
    /// includes it)". If a future refactor collapses those variants, 614.12
    /// breaks silently (`replacement-architecture.md` §11 item 2). The player
    /// half is a [`PlayerSet`] rather than an `ObjectSet` variant, for the
    /// reason that type's own docs give.
    pub affected: AffectedSet,

    /// What must have *caused* the event for this effect to apply — the
    /// clause "a spell or ability an opponent controls causes you to …"
    /// prints, read against the resolution that proposed the event.
    ///
    /// Nephalia Academy's "if a spell or ability an opponent controls causes
    /// you to discard a card" is `Some(ControlledBy(Opponent))`; sixteen of the
    /// seventeen printed "causes you to discard" cards say the same words
    /// (Scryfall, 2026-09-14). `None` is "however caused", the default.
    ///
    /// **Here and not on [`EventPattern`]**, which is where §9's decision 8
    /// put it. Two reasons, and the second is the one that decides: an
    /// `EventPattern` arm constrains the event's own fields, and what caused
    /// it is `ActionContext::cause` rather than anything on the `GameAction`;
    /// and `Restriction::Event` reuses `EventPattern`
    /// verbatim while already carrying a `by` of its own, so a cause predicate
    /// on the pattern would give a "can't" two of them with one meaning.
    ///
    /// The same [`SourceFilter`] a "can't" uses, evaluated by the same
    /// `SourceFilter::matches`, so Tamiyo, Collector of Tales' "can't cause you
    /// to discard cards" and Nephalia Academy's "causes you to discard a card"
    /// are one predicate — which is `cant-effects-architecture.md` §3.1's claim
    /// said about the cause axis. **No CR rule defines the predicate**: CR 101.2
    /// is only why a "can't" *wins*, and the cause clause is a shape printed on
    /// cards, over a fact CR 608.2 and CR 109.5 already fix.
    ///
    /// **A causeless event matches no `Some`.** CR 514.1's cleanup discard is a
    /// turn-based action with no resolution, so Nephalia Academy leaves it
    /// alone — the printed answer, and why Library of Leng has to say "you have
    /// no maximum hand size" in a separate sentence.
    pub by: Option<SourceFilter>,

    /// How it rewrites a matching event.
    pub rewrite: Rewrite,

    /// The "and also" half: CR 615.5's "the rest of the effect takes place
    /// immediately afterward", CR 701.19a's tap-and-remove-from-combat,
    /// CR 122.1c's counter removal on the prevention half.
    ///
    /// **This is the existing `Effect` tree** — no new vocabulary, and it is
    /// where per-mechanic variety goes.
    ///
    /// **Timing contract (§4.1a):** queued when this replacement is applied,
    /// resolved immediately *after* the final modified event is performed —
    /// never mid-loop. During the CR 616.1f loop nothing has happened yet; a
    /// rider resolved mid-loop runs before the event it rides on, which inverts
    /// the LKI frame order the moment triggers land. Unconditional once queued
    /// (CR 615.12: prevention effects applied to unpreventable damage prevent
    /// nothing, "but any additional effects they have will take place"), and it
    /// re-enters the pipeline with a fresh applied-set — a rider's actions are
    /// new events the replacement *caused*, not modified forms of the original.
    ///
    /// It resolves against a `ResolutionContext` whose single target is the
    /// event's subject, so `EffectRecipient::Target`/`Choose` name the
    /// permanent the event was about and `EffectRecipient::Controller` names
    /// its controller.
    pub then: Option<Effect>,

    /// CR 616.1a–d — which step of the choice ladder this falls in.
    pub class: ReplacementClass,

    /// How many times it can fire.
    pub uses: Uses,

    /// Is this a CR 701.19 regeneration shield?
    ///
    /// **One rule reads it, and it is a rules-level classification rather than
    /// per-mechanic variety.** CR 701.19c: "effects that say that a permanent
    /// can't be regenerated ... cause regeneration shields to not be applied" —
    /// so the pipeline has to be able to recognize a regeneration shield in
    /// order to withhold it, and nothing about the shield's pattern, rewrite or
    /// rider distinguishes it from any other `Prevent`-with-a-rider.
    ///
    /// A second reader would be the smell. This is not the place to record what
    /// a replacement effect *is about*; that is `pattern`.
    pub is_regeneration: bool,

    /// CR 903.9b is an explicit exception to CR 614.5 and is **the only one in
    /// the rules**. Must not grow a second user without a CR cite.
    pub exempt_from_614_5: bool,

    /// "you **may** ... instead" — Retriever Phoenix, Library of Leng, and 14
    /// others (Scryfall 2026-08-24). The affected player is asked before the
    /// effect is applied.
    ///
    /// **Declining marks it applied but does not consume a use.** Both halves
    /// are load-bearing: marking it applied is CR 614.5's "one opportunity" —
    /// being offered and refusing *is* the opportunity, and without it the loop
    /// re-gathers the same candidate forever, which is a hang rather than a
    /// wrong answer. Not consuming a use is what leaves a regeneration shield
    /// intact for the *next* event.
    pub optional: bool,
}

/// A predicate over a proposed `GameAction`.
///
/// Data rather than a closure for the same reason `ObjectFilter` is:
/// closures cannot be compared, cloned cheaply, or inspected by a loop
/// detector.
///
/// # The growth contract
///
/// **Exactly one arm per `GameAction` variant, and it grows on no other axis.**
/// Within an arm, constraints on the event's fields reuse existing vocabulary —
/// `ObjectFilter`, `ZoneChangeAct`, `CardType` — rather than inventing
/// per-mechanic predicates. A change that adds an arm here without a
/// corresponding `GameAction` change is the smell this contract exists to
/// catch.
///
/// # One arm per variant, and the ones without one
///
/// Seven `GameAction` variants have none, each because nothing printed
/// replaces it: `Attach` and `Unattach`, `CreateTokenIn` ("if a token would
/// be created in exile"), `TokenCeasesToExist`, `ShuffleLibrary`,
/// `GameEndsInADraw` and `BecomeBlocked`. Each says so in its own doc.
/// Adding an arm is a normal diff — this enum is matched exhaustively and is
/// not `#[non_exhaustive]`, so every reader fails to compile rather than
/// defaulting. **`gather::pattern_watches` is the reader that does not**: it
/// falls through to `false`, so a `GameAction` variant with no arm there is
/// silently unwatchable, which is `Attach`'s intended state and the trap for
/// everything else. An arm scoped to a player is
/// [`ReplacementDef::affected`]'s (§11 item 21); the ones missing
/// wait for a card, the ordinary "an arm the pipeline cannot apply is worse
/// than a missing one".
#[derive(Debug, Clone, PartialEq)]
pub enum EventPattern {
    /// CR 614.2 / 615.1. The event's subject is the damage *target*.
    ///
    /// **Two fields, and both are about the event rather than about the
    /// effect.** `affected` says which targets the effect is around; these say
    /// which damage counts once it is. Both `None` — "damage would be dealt to
    /// whatever I am affecting" — is the common case.
    ///
    /// `source` is CR 609.7's source-side predicate; see [`SourcePattern`] for
    /// which half of 609.7 each of its own fields is.
    ///
    /// `combat` is CR 510.2's fact off the proposal's `is_combat`, and **both
    /// answers are printed.** Fog's "prevent all *combat* damage" is
    /// `Some(true)`; "prevent all *noncombat* damage" is `Some(false)`, which
    /// nine cards say (Scryfall 2026-09-09: Purity, Mark of Asylum, The
    /// Wanderer, Blessed Sanctuary, Magebane Armor, Stormwild Capridor, Tajic,
    /// Crystal Barricade, Drogskol Reinforcements). Purity is Reverse Damage's
    /// def exactly, with this field where the chosen source goes.
    ///
    /// So the `Option` is not a two-arm enum wearing a `bool`: there are
    /// **three** answers and `None` is the third — the effect does not ask
    /// about combat at all, which is what Guardian Seraph means by "1 of any
    /// damage, not just combat damage".
    ///
    /// **Neither field reads the amount, which is load-bearing**:
    /// `pipeline::ordering_cannot_change_outcome` suppresses CR 616.1's prompt
    /// for a bucket of commuting multipliers on this pattern, and its
    /// termination argument holds only while no field of this arm can make a
    /// member fall out of applicability as another member changes the number
    /// (`codebase-state.md` item 47's condition (d)).
    DealDamage {
        source: Option<SourcePattern>,
        combat: Option<bool>,
    },

    /// CR 400.6. `None` on a field means "any".
    ///
    /// **Watches an entry too, when `to` admits the battlefield.** Entering is
    /// the zone change onto it (CR 614.1c), proposed as
    /// `GameAction::EnterBattlefield` and nothing else, and `pattern_watches`
    /// compares `from` and `act` against the entry's. That is Worms of the
    /// Earth's and Grafdigger's Cage's shape, and it shares CR 616.1's step
    /// with [`Self::EnterBattlefield`] — one event.
    ZoneChange {
        /// Where from, where to, and what was done. Only the readers
        /// [`ZoneChangeAct`] names may branch on an act.
        change: ZoneChangePattern,
        /// A constraint on the moving object beyond what `affected` says.
        ///
        /// `affected` scopes *which* objects the effect applies to; this scopes
        /// the event. They coincide for most cards, and the field exists
        /// because CR 903.9b's "if a **commander** would be put into its
        /// owner's hand or library" is a property of the object being moved
        /// while the shield is around a player's cards generally.
        object: Option<ObjectFilter>,
    },

    /// CR 122.1d. The event's subject is the permanent being untapped.
    Untap,

    /// CR 121.2a / 614.11 — **the instruction**, "if an opponent would draw
    /// two or more cards". The event's subject is the drawing player.
    ///
    /// `at_least` is the only constraint printed on a draw instruction and it
    /// is printed once: Alms Collector. Two other cards say "two or more"
    /// about draws and both are triggers (Scryfall, 2026-09-11). `None` asks
    /// nothing about the count and has no printed customer either — it is the
    /// field's honest default rather than an arm, the same way
    /// [`Self::BeginStep`]'s `None` is.
    ///
    /// **This never watches a [`Self::DrawCard`], and that is the ruling
    /// rather than an implementation choice.** *"To determine whether a player
    /// is instructed to draw multiple once or instructed multiple times to
    /// draw one card, count how many times the word 'draw' is used."* One
    /// instruction of two cards is this event; two cantrips are two individual
    /// draws with no instruction over them for this to match.
    DrawCards {
        at_least: Option<u64>,
    },

    /// CR 121.1 / 614.11 — **one card being drawn**, which is what Thought
    /// Reflection, Teferi's Ageless Insight and Notion Thief watch. The event's
    /// subject is the drawing player.
    ///
    /// `place` is asked of the draw before it is performed, by its player's
    /// counts so far: `Some(NotFirstInDrawStep)` is the ten cards' "except the
    /// first one you draw in each of your draw steps", and `None`, Thought
    /// Reflection's, asks nothing. A doubler applied to the draw step's draw
    /// leaves a first card that is the step's first and a second that is not,
    /// which is how the exception survives being doubled.
    DrawCard {
        place: Option<DrawFilter>,
    },

    /// CR 119.3 / 119.10 — "if you would gain life". The event's subject is
    /// the gaining player.
    ///
    /// **No fields, and the census is why.** CR 119.10 restates every printed
    /// one as "if a source would cause [a player] to gain life", and the
    /// twenty-one printed "would gain life" replacements scope themselves by
    /// *which* player — [`ReplacementDef::affected`]'s question, which
    /// is why Rhox Faithmender (`You`) and Tainted Remedy (`Opponents`) differ
    /// in nothing else. Nothing prints a constraint on the source or on the
    /// amount, and an arm the pipeline cannot apply is worse than a missing
    /// one (§3.2a).
    ///
    /// **The claim is about what is *printed*, and the retrofit is cheap enough
    /// that it should stay that way.** A card could be printed — "if you would
    /// gain life from a source an opponent controls" is a sentence Magic could
    /// write — and a custom card could want it tomorrow. Giving this arm a field
    /// costs **four constructions** (three cards and one fixture), one
    /// `pattern_watches` arm and one [`Self::reads_the_amount`] arm: about
    /// fifteen lines, all of them compiler-forced. That is the number that makes
    /// "wait for the customer" the right default rather than a gamble — a field
    /// nothing reads is a field every card author has to decide about, and this
    /// one can be added the day it is read for less than it costs to carry.
    ///
    /// **Reading no amount is load-bearing**, and it is the same clause
    /// [`Self::DealDamage`] carries: `pipeline::ordering_cannot_change_outcome`
    /// suppresses CR 616.1's prompt for a bucket of commuting multipliers over
    /// this pattern, and the premise holds only while no field here can make a
    /// member fall out of applicability as another member changes the number.
    /// `pipeline::pattern_reads_the_amount` is the leaf table that says so.
    GainLife,

    /// CR 119.3 / 120.3a — "if you would lose life". The event's subject is
    /// the losing player.
    ///
    /// `cause` asks whether the loss is damage's (CR 120.3a), an effect's or a
    /// cost's, and it is the field Ali from Cairo exists for: its clamp is on *damage*,
    /// and its own ruling is that the effect "does not prevent damage, it
    /// prevents the damage from turning into loss of life" — so it watches the
    /// loss CR 120.3a contains inside the damage rather than the damage.
    /// `None` matches any loss, which is Bloodletter of Aclazotz's shape and
    /// the reason the card prints "(Damage causes loss of life.)".
    ///
    /// Reads no amount, for [`Self::GainLife`]'s reason.
    LoseLife {
        cause: Option<LifeLossCausePattern>,
    },

    /// CR 603.2e's counterpart. No printed customer; the arm exists
    /// because `GameAction::Tap` exists and the contract above says one arm
    /// per variant.
    Tap,

    /// CR 701.8b / 614.8. The **outer** event: performing it proposes an inner
    /// `ZoneChange { act: Destroyed }`.
    Destroy {
        /// CR 122.1c reads "would be destroyed **as the result of an effect**",
        /// which is CR 701.8b way 1 only, asked of the destruction's cause.
        /// `None` matches either way.
        source: Option<DestructionSourcePattern>,
    },

    /// CR 614.1c/d — "modify how a permanent enters the battlefield". The
    /// event's subject is the permanent that is entering.
    ///
    /// **`affected` does the object-side work, and it reads the CR 614.12
    /// frame.** Root Maze's "artifacts and lands" is an `ObjectSet::Filter`,
    /// matched against the permanent *as it would exist on the battlefield*
    /// (`layers::compute_as_entering`), never against the card where it came
    /// from. So this arm carries no object filter of its own; its one
    /// constraint is about the *event*.
    ///
    /// `cast` is CR 601's fact, read off CR 400.7d's facts the resolving spell
    /// carries: `Some(true)` matches a permanent spell that was cast entering
    /// as it resolves, `Some(false)` everything else — a land drop, an effect
    /// putting a card onto the battlefield, a token, a copy of a permanent
    /// spell (CR 707.10). Containment Priest and Hallowed Moonlight read "and
    /// it wasn't cast", which an act could not say. `None` matches either.
    ///
    /// One field today, and the axis it grows along is CR 400.7d: a permanent's
    /// abilities may reference facts about the spell it was — whether it was
    /// kicked (Gnarlid Pack's "enters with a +1/+1 counter" is a CR 614.1c
    /// effect reading one), what was spent on it, where it was cast from. A
    /// fact about *how the object arrived* lands here as a field; a fact about
    /// the card where it is stays on [`Self::ZoneChange`]'s `object`.
    ///
    /// **A prohibition on entering may watch this event** (CR 614.17d). The
    /// entry is the zone change, decided before anything moves, so refusing it
    /// leaves the card where it was. The printed family — Worms of the Earth,
    /// Grafdigger's Cage — is registered in [`Self::ZoneChange`]'s shape, which
    /// watches an entry too; both doors open onto one CR 616.1 step, and the
    /// frame (`engine::replacement::EntryFrame`) answers at either.
    EnterBattlefield {
        cast: Option<bool>,
    },

    /// CR 122.1's counters being put on a permanent or a player, and an entry
    /// that gives the permanent counters (CR 122.6).
    ///
    /// **Two doors, one event.** CR 122.6: "putting counters on that object
    /// ... refers to putting counters on that object while it's on the
    /// battlefield and also to an object that's given counters as it enters
    /// the battlefield". So this watches an `AddCounters` *and* an
    /// `EnterBattlefield` whose `mods.counters` carries a matching kind with
    /// one or more counters, exactly as [`Self::ZoneChange`] watches an entry
    /// as the move. Doubling Season's counter half, Hardened Scales,
    /// Vorinclex, Monstrous Raider, Winding Constrictor and Primal Vigor are
    /// the printed customers, and every one of them has a ruling that says
    /// "affects permanents that enter with counters".
    ///
    /// **"One or more" is the one count this arm reads** — CR 614.16's own
    /// phrase, asked of the proposal's `n` and of each kind in an entry's
    /// mods — and `reads_the_amount` says why that is not an amount: a
    /// multiplier of one or more, or a plus, keeps every kind on the side of
    /// that line it was on. `Halve` can carry a kind from one to zero and is
    /// admitted to no suppressed bucket.
    ///
    /// **Its own arm, bearing the action's name, not a direction flag on a
    /// shared one**: a rewrite cannot say which direction a pattern watches (a
    /// `Prevent` or a restriction carries no `Plus`), and a putter field is
    /// meaningless on a removal. The names are `GameAction`'s and `EffectPrimitive`'s,
    /// as every other arm's are (`DealDamage`, `CreateTokens`, `PlayerLoses`).
    AddCounters {
        counter: Option<CounterKind>,
        /// Who is putting the counters on — Vorinclex's "if *you* would put"
        /// and "if *an opponent* would put", asked of `AddCounters::by` and,
        /// for an entry, of each row's putter (CR 122.6a: the effect's named
        /// player, else the entry's controller). `None` asks nothing, which
        /// is every other printed watcher.
        ///
        /// A [`PlayerSet`] and not a `PlayerRef`: "an opponent" is any of
        /// them, which is `PlayerSet::Opponents`, and `PlayerSet::contains`
        /// resolves it against the effect's controller with no board.
        by: Option<PlayerSet>,
    },

    /// CR 122.1's counters being taken off a permanent or away from a player
    /// — `GameAction::RemoveCounters`. No printed replacement watches one
    /// (Scryfall, 2026-09-14: no "would remove ... counter"); the customer
    /// in print is a restriction, Fear of Sleep Paralysis's "stun counters
    /// can't be removed", which is RS's and reuses this arm through
    /// `Restriction::Event`. No `by`: nothing prints a *remover*, and the
    /// day a card does it is a field added here with that card — a compile
    /// error at every reader until it is answered, not a pattern that
    /// silently matches nothing.
    RemoveCounters {
        counter: Option<CounterKind>,
    },

    /// CR 614.1b / 614.10 — "skip your next turn". The event's subject is the
    /// player whose turn it would be.
    ///
    /// **No fields, and that is the census talking.** The twenty-two printed
    /// turn skips say "skip your next turn", "that player skips their next
    /// turn" or "players skip their turns" — every one of them scoped by
    /// *which player*, which is [`ReplacementDef::affected`]'s question
    /// and not this one's. Nothing prints a constraint on the turn itself, and
    /// an arm the pipeline cannot apply is worse than a missing one (§3.2a).
    /// The field a later card could want is CR 500.7's "is this an extra
    /// turn"; no printed card asks, and it lives on the *schedule* rather than
    /// on the event for that reason — see `GameAction::BeginTurn`.
    BeginTurn,

    /// CR 614.1b / 614.10 — "skips their next combat phase". The event's
    /// subject is the active player.
    ///
    /// `None` matches any phase. Nothing printed says "skips their next phase"
    /// unqualified, so the registered def names one; the field is here because
    /// six printed cards name the combat phase and two name a main phase, and
    /// a pattern that could not tell them apart would make Moment of Silence
    /// eat the beginning phase.
    BeginPhase {
        phase: Option<PhaseType>,
    },

    /// CR 614.1b / 614.10 — "skip your draw step", "players skip their upkeep
    /// steps". The event's subject is the active player.
    ///
    /// `None` matches any step, which is how "skip all of your steps" would be
    /// written if a card printed it; both registered defs name one.
    BeginStep {
        step: Option<StepType>,
    },

    /// CR 701.22 — "if you would scry a number of cards". The event's subject
    /// is the scrying player.
    ///
    /// **No fields**, and the census is why: `o:"would scry"` returns two
    /// cards (Scryfall, 2026-09-14) — Eligeth, Crossroads Augur and **Kenessos,
    /// Priest of Thassa**, "if you would scry a number of cards, scry that many
    /// cards plus one instead". Both say "a number of cards" and neither
    /// constrains the number.
    ///
    /// **Kenessos is why `Rewrite::Amount` has a scry leg.** Its static is
    /// `Amount(Plus(1))` over this pattern, buildable and tested as a fixture;
    /// the *card* waits, because its second ability looks at the top card of
    /// the library and acts on what it is, which is `backlog.md` §2.9's
    /// information model.
    Scry,

    /// CR 104.3 — "if you would lose the game". The event's subject is the
    /// player who would lose.
    ///
    /// **No `reason` field, and the census is why** (`replacement-architecture.md`
    /// §9, RE decision 5): every printed replacement — Exquisite Archangel,
    /// Stunning Reversal, Lich's Mirror — applies "any time you would lose the
    /// game", and every printed "can't lose" is the same. A field would be one
    /// nothing reads. `GameAction::PlayerLoses` carries the reason for the
    /// log, and CR 704.7 collapses two reasons into one member before this
    /// pattern ever sees the event.
    PlayerLoses,

    /// CR 104.2b — "would win the game". The event's subject is the player who
    /// would win.
    ///
    /// Zero printed replacements watch this (Scryfall, 2026-09-11) and nine
    /// printed "can't win"s do; the arm exists for `Restriction::Event`, which
    /// reuses this enum verbatim, and because the contract above is one arm
    /// per `GameAction` variant. CR 104.2a's win — the last player standing —
    /// never becomes this event: the rule "overrides all effects that would
    /// preclude that player from winning", which is exactly the sentence that
    /// puts it outside the pipeline.
    PlayerWins,

    /// CR 106.12b — "a replacement effect that applies if a permanent 'is
    /// tapped for mana' … modifies the mana production event". The event's
    /// subject is the player whose pool the mana enters, and which player
    /// the effect is around is [`ReplacementDef::affected`]'s
    /// question: Mana Reflection's "if *you* tap" is `You`.
    ///
    /// `tapped_for_mana` is CR 106.12's definition asked of the proposal.
    /// `Some(true)` is every one of the sixteen printed cards (Scryfall,
    /// 2026-09-15: three multipliers, seven constant-type
    /// retypes, five chosen or mapped types, and Chaos Moon's even half);
    /// `None` is False Dawn's "spells and abilities you control that would
    /// add colored mana" — the one printed watcher that does not say
    /// "tapped", unregistrable for its second sentence but printed, so the
    /// `Option` is not a two-arm enum wearing a `bool`; `Some(false)` has no
    /// card and is the field's honest third answer.
    ///
    /// `source` is which *permanent* — "a land" (Contamination, Infernal
    /// Darkness), "a land you control" (Deep Water), "a nonbasic land" (Pale
    /// Moon), "a basic land" (Virtue of Strength) — asked of the proposal's
    /// `source` exactly as [`Self::DealDamage`]'s `SourcePattern.filter` is
    /// asked of a damage source. A plain [`ObjectFilter`] today and not a
    /// `SourcePattern`: the one printed *chosen* permanent is Quarum Trench
    /// Gnomes' "target Plains", whose row also needs a fill arm and an
    /// indefinite duration, so the `object` half waits with that card
    /// (`codebase-state.md` item 133). On the pattern and not in
    /// `affected` because the subject is the player and the object set
    /// cannot see the permanent.
    ///
    /// **The axes this arm does not grow along yet are CR 106.12b's other
    /// two**, named in the rule's own sentence beside the permanent: "of a
    /// specific type" — False Dawn's "colored mana", the Gnomes' "instead of
    /// white mana" — as a `mana_type` field, and "amount" — Damping Sphere's
    /// "tapped for two or more mana" — as an `at_least` field that would
    /// *read the amount* exactly as [`Self::DrawCards`]'s does, so a doubler
    /// beside it is CR 616.1's real question (Damping Sphere's own first
    /// ruling walks it). Each waits for its first registrable card.
    ///
    /// **Reads no amount**, for [`Self::GainLife`]'s reason: neither field
    /// reads a count, a production of any size matches, and two multipliers
    /// commute — two Mana Reflections quadruple with no CR 616.1 prompt.
    ProduceMana {
        tapped_for_mana: Option<bool>,
        source: Option<ObjectFilter>,
    },

    /// CR 614.16 — "if an effect would create one or more tokens". The
    /// event's subject is the player the tokens are created under, and which
    /// player the effect is around is [`ReplacementDef::affected`]'s
    /// question: Parallel Lives is `You`.
    ///
    /// `kind` is the printed constraint on *which* tokens — "creature tokens"
    /// (Divine Visitation, Ojer Taq, Jinnie Fay), "Treasure tokens" (Xorn),
    /// "a Clue, Food, or Treasure token" (Academy Manufactor) — matched
    /// against each [`TokenDefinition`] of the creation, because the tokens do not
    /// exist as objects when the pattern is asked. `None` is "one or more
    /// tokens" of any kind. A rewrite on this pattern touches only the defs
    /// the kind matches: Divine Visitation leaves a Clue alone.
    ///
    /// **Reads no amount**, for [`Self::GainLife`]'s reason: the one count
    /// `pattern_watches` asks is the rule's own "one or more", and no
    /// multiplier `pipeline::ordering_cannot_change_outcome` admits (n ≥ 1)
    /// can carry a creation across that line in either direction.
    CreateTokens {
        kind: Option<TokenKind>,
    },
}

/// Which tokens a creation pattern or rewrite is about — CR 614.16's "one
/// or more *creature* tokens", "*Treasure* tokens" — asked of a
/// [`TokenDefinition`] rather than of an object, since at the moment a creation is
/// proposed its tokens are descriptions and not yet objects.
///
/// Every listed type must be among the def's types; any one listed subtype
/// suffices, because the printed form that names several ("a Clue, Food, or
/// Treasure token") names alternatives. Empty lists ask nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct TokenKind {
    pub types: Vec<crate::types::card_types::CardType>,
    pub subtypes: Vec<crate::types::card_types::Subtype>,
}

impl TokenKind {
    /// "creature tokens", "artifact tokens".
    pub fn of_type(card_type: crate::types::card_types::CardType) -> Self {
        TokenKind { types: vec![card_type], subtypes: Vec::new() }
    }

    /// "Treasure tokens"; "a Clue, Food, or Treasure token" with three.
    pub fn any_of(subtypes: Vec<crate::types::card_types::Subtype>) -> Self {
        TokenKind { types: Vec::new(), subtypes }
    }

    pub fn matches(&self, def: &TokenDefinition) -> bool {
        self.types.iter().all(|t| def.types.contains(t))
            && (self.subtypes.is_empty() || self.subtypes.iter().any(|s| def.subtypes.contains(s)))
    }
}

/// CR 609.7's source-side predicate — "a **red** source of your choice", "a
/// source **an opponent controls**" — in one struct with two fields, because
/// the rule has two halves and a card may write either, both or neither.
///
/// - [`Self::object`] is **CR 609.7a's chosen source**: "the source is chosen
///   when the effect is created". A card authors `None` and the resolution
///   that creates the row overwrites it with what the player picked
///   (`EffectPrimitive::CreateReplacement` with `PatternFill::ChosenDamageSource`).
///   A static ability leaves it `None` forever — Guardian Seraph chooses
///   nothing.
/// - [`Self::filter`] is **CR 609.7b and 609.7c's property**, and it is
///   rechecked at every proposal rather than captured: 609.7b says "when the
///   source would deal damage, the shield rechecks the source's properties",
///   and the recheck is free here because `gather` asks
///   `pattern_watches` off the board at the moment of the proposal. A source
///   that has stopped matching yields no candidate, so nothing is applied and
///   `consume_use` never runs — which is 609.7b's second sentence
///   ("the shield isn't used up") falling out rather than being implemented.
///
/// The two compose: Circle of Protection: Red is both, and it is both
/// *because* the CR is — the chosen creature turning blue stops the shield
/// even though the id still matches.
///
/// # The filter is general, and the guard that decided it
///
/// §8c's axis 2 says card breadth lands on predicates, and its second guard is
/// "two customers before a leaf". Applied here: the leaves this field
/// actually reaches are `ByColor` (Circle of Protection: Red, Torbran),
/// `ByController` (Guardian Seraph, Torbran) and `And` — **all three already
/// in `ObjectFilter` with customers of their own**, so a general filter costs
/// no new leaf at all and narrower per-card leaves would have cost three. The
/// one leaf a consumer wanted and did not get is "the effect's own host as the
/// source" (Sokrates, Athenian Teacher's granted "if **this creature** would
/// deal combat damage to a player"); it has exactly one customer, that customer
/// is unregistered for an unrelated reason, so it is recorded here and not
/// written.
///
/// **`ObjectSet` is not reusable for this**, which is worth saying because
/// the shapes rhyme. That type answers "which objects is this effect around",
/// and its `ThisObjectOnly`/`Host`/`Fixed` arms are all about the effect's own
/// source; this one answers "which object dealt the damage", where the same
/// three words would mean something else.
#[derive(Debug, Clone, PartialEq)]
pub struct SourcePattern {
    /// CR 609.7a's chosen source, by identity (CR 400.7): the existence the
    /// player chose, which may deal damage after it has left as it last
    /// existed (CR 608.2h), and a new object with its id is not. `None`
    /// matches any source.
    pub object: Option<ObjectRef>,
    /// CR 609.7b/c's property, rechecked at the proposal. `None` asks nothing.
    ///
    /// Resolved against the **effect's controller** as CR 109.5's "you", the
    /// same player `set_affects` resolves the affected set against.
    pub filter: Option<ObjectFilter>,
}

impl SourcePattern {
    /// "A source of your choice", with no property — Reverse Damage, Dark
    /// Sphere. The `object` is filled in by the resolution.
    pub fn chosen() -> Self {
        SourcePattern { object: None, filter: None }
    }

    /// "A source of your choice with this property" — Circle of Protection:
    /// Red — or, on a static ability, the property alone.
    pub fn matching(filter: ObjectFilter) -> Self {
        SourcePattern { object: None, filter: Some(filter) }
    }
}

/// Which of CR 701.8b's two ways destroyed the permanent, asked of the
/// destruction's cause: "as a result of an effect that uses the word
/// 'destroy'", or "the state-based actions that check for lethal damage
/// (704.5g) or damage from a source with deathtouch (704.5h)".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestructionSourcePattern {
    /// CR 701.8b way 1 — an effect that uses the word "destroy".
    Effect,
    /// CR 701.8b ways 2 and 3 — the CR 704.5g/h state-based actions.
    StateBasedAction,
}

impl DestructionSourcePattern {
    pub fn matches(self, cause: &EventCause) -> bool {
        match self {
            DestructionSourcePattern::Effect => matches!(cause, EventCause::Effect { .. }),
            DestructionSourcePattern::StateBasedAction => {
                matches!(cause, EventCause::StateBasedAction(StateBasedAction::LethalDamage))
            }
        }
    }
}

impl EventPattern {
    /// The kinds of proposal this pattern can watch: the action arms
    /// `pattern_watches` pairs it with, and the discriminant test that
    /// function asks first. Exhaustive, so a new arm names its kinds.
    pub fn action_kinds(&self) -> GameActionKindMask {
        use GameActionKind as Kind;
        match self {
            EventPattern::DealDamage { .. } => GameActionKindMask::of(Kind::DealDamage),
            // Entering is the zone change onto the battlefield (CR 614.1c), so a
            // pattern whose destination admits it watches an entry too; no entry
            // comes from the battlefield, which is where "leaves the battlefield"
            // starts. A pattern ending in a graveyard is never asked at an entry.
            EventPattern::ZoneChange { change, .. } => {
                let moves = GameActionKindMask::of(Kind::ZoneChange);
                let enters = change.to.is_none_or(|to| to == Zone::Battlefield) && change.from != Some(Zone::Battlefield);
                if enters { moves.with(Kind::EnterBattlefield) } else { moves }
            }
            EventPattern::Untap => GameActionKindMask::of(Kind::Untap),
            EventPattern::Tap => GameActionKindMask::of(Kind::Tap),
            EventPattern::DrawCards { .. } => GameActionKindMask::of(Kind::DrawCards),
            EventPattern::DrawCard { .. } => GameActionKindMask::of(Kind::DrawCard),
            EventPattern::GainLife => GameActionKindMask::of(Kind::GainLife),
            EventPattern::LoseLife { .. } => GameActionKindMask::of(Kind::LoseLife),
            EventPattern::EnterBattlefield { .. } => GameActionKindMask::of(Kind::EnterBattlefield),
            EventPattern::Destroy { .. } => GameActionKindMask::of(Kind::Destroy),
            // CR 122.6's second door: counters a permanent enters with are put on it.
            EventPattern::AddCounters { .. } => GameActionKindMask::of(Kind::AddCounters).with(Kind::EnterBattlefield),
            EventPattern::RemoveCounters { .. } => GameActionKindMask::of(Kind::RemoveCounters),
            EventPattern::BeginTurn => GameActionKindMask::of(Kind::BeginTurn),
            EventPattern::BeginPhase { .. } => GameActionKindMask::of(Kind::BeginPhase),
            EventPattern::BeginStep { .. } => GameActionKindMask::of(Kind::BeginStep),
            EventPattern::Scry => GameActionKindMask::of(Kind::Scry),
            EventPattern::PlayerLoses => GameActionKindMask::of(Kind::PlayerLoses),
            EventPattern::PlayerWins => GameActionKindMask::of(Kind::PlayerWins),
            EventPattern::CreateTokens { .. } => GameActionKindMask::of(Kind::CreateTokens),
            EventPattern::ProduceMana { .. } => GameActionKindMask::of(Kind::ProduceMana),
        }
    }

    /// The source of damage CR 609.7a had a player choose, once a resolution
    /// has written it in: the one object a pattern names, by identity, so no
    /// move ends it (CR 400.7) and a permanent spell becoming the permanent
    /// re-points it (CR 400.7c). `PatternFill` is the closed list of what a
    /// resolution writes into a pattern, so the guard lives there: a new arm
    /// that writes an object adds its read beside this one.
    pub fn chosen_damage_source(&self) -> Option<ObjectRef> {
        match self {
            EventPattern::DealDamage { source: Some(source), .. } => source.object,
            _ => None,
        }
    }

    /// Does any field of this pattern constrain the event's **amount**?
    ///
    /// The premise `pipeline::ordering_cannot_change_outcome` needs for its
    /// multiplier shape: a bucket of commuting doublers reaches one outcome in
    /// any order *only if* no member can stop applying as another member
    /// changes the number. A pattern that reads no amount cannot.
    ///
    /// **It lives here rather than beside its caller** because it is a property
    /// of one arm, answerable from that arm's own definition — so the question
    /// is in front of whoever writes the next arm. The contrast is
    /// `pipeline::EntryWrites`, which stays at its caller because it
    /// classifies an `ObjectFilter` against what an entry's members write: a
    /// relation between two types, and so a fact about neither.
    /// (`replacement-architecture.md` §11 item 58 is why the rule was worth
    /// writing down.) Matched exhaustively, so a new arm has to answer rather
    /// than defaulting to "safe".
    pub fn reads_the_amount(&self) -> bool {
        match self {
            // CR 121.2a's "two or more cards" — Alms Collector, and the only
            // printed pattern in the engine that reads a count. A doubler
            // beside it is exactly the board the premise excludes: 1 → 2 puts
            // the event inside `at_least: Some(2)` where it was outside.
            EventPattern::DrawCards { .. } => true,

            // A source predicate and a combat flag (CR 609.7, 510.2).
            EventPattern::DealDamage { .. } => false,
            // No fields at all — CR 119.10 restates every printed life-gain
            // replacement as a question about the *source*, never the amount.
            EventPattern::GainLife => false,
            // A cause (CR 120.3a / 119.4).
            EventPattern::LoseLife { .. } => false,
            // Zones, a cause and a filter on the moving object.
            EventPattern::ZoneChange { .. } => false,
            // No fields, so nothing reads an amount — and not vacuously: Kenessos is an
            // `Amount(Plus(1))` over this pattern, yet a scry of any size still matches,
            // so no application carries a member out of another's reach. Eligeth reads
            // the amount in its *rewrite* (`ReplacedAmount`), CR 615.5's question.
            EventPattern::Scry => false,
            // One individual draw. CR 121.2 makes it one card, so there is no
            // amount for a field to read.
            EventPattern::DrawCard { .. } => false,
            // CR 601's fact about how the permanent arrived.
            EventPattern::EnterBattlefield { .. } => false,
            // CR 701.8b's two ways.
            EventPattern::Destroy { .. } => false,
            // A kind and a putter, never a count: CR 614.16's "one or more" is asked of
            // `n` and of each kind in an entry's mods, and a multiplier of one or more
            // or a plus keeps every kind on its side of that line; `Halve` can cross it.
            EventPattern::AddCounters { .. } => false,
            // A counter kind. CR 609.3 makes a removal "only as much as possible",
            // and no field here reads how much.
            EventPattern::RemoveCounters { .. } => false,
            // A turn, a phase, a step. CR 614.10's units are not amounts.
            EventPattern::Untap
            | EventPattern::Tap
            | EventPattern::BeginTurn
            | EventPattern::BeginPhase { .. }
            | EventPattern::BeginStep { .. } => false,
            // The game's end has no number at all, and neither arm has a field.
            EventPattern::PlayerLoses | EventPattern::PlayerWins => false,
            // A tapped-for-mana flag and a filter on the producing permanent
            // (CR 106.12b); no count. A production of any size matches.
            EventPattern::ProduceMana { .. } => false,
            // "One or more" is the only count, and a multiplier of one or more
            // keeps a creation on whichever side of it the creation was. The
            // kind is asked of each def and a multiplier repeats defs, so it
            // moves no def across that line either.
            EventPattern::CreateTokens { .. } => false,
        }
    }
}

/// What [`EventPattern::LoseLife`] can ask about a loss: whether it is damage's
/// (CR 120.3a, the loss's `damage_source`), or else an effect's or a cost's
/// (its cause).
///
/// **About damage from anything**: Ali from Cairo's "damage that would reduce
/// your life total" names no source. The field a card could want beside it is
/// CR 609.7's source predicate, which [`SourcePattern`] already is and which
/// nothing prints about a life loss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifeLossCausePattern {
    /// CR 120.3a — the loss contained in damage.
    Damage,
    /// A spell's or an ability's effect, not as damage: "loses N life".
    Effect,
    /// CR 119.4's life payment.
    Cost,
}

impl LifeLossCausePattern {
    pub fn matches(self, damage_source: Option<ObjectId>, cause: &EventCause) -> bool {
        match self {
            LifeLossCausePattern::Damage => damage_source.is_some(),
            LifeLossCausePattern::Effect => damage_source.is_none() && matches!(cause, EventCause::Effect { .. }),
            LifeLossCausePattern::Cost => damage_source.is_none() && matches!(cause, EventCause::Cost { .. }),
        }
    }
}

/// What a replacement effect does to a matching event.
///
/// # The completeness claim, and where it was checked
///
/// CR 614 and 615 enumerate what a replacement effect may do to an event, and
/// the list is short. The claim was tested rather than asserted: every card
/// whose oracle text matches `o:/would.*instead/ -is:funny` was pulled from
/// Scryfall (2026-08-24) and each matching clause classified — **561 cards,
/// 574 clauses, and zero of them needed a sixth arm**
/// (`plans/references/replacement-census.py`). The pressure went entirely onto
/// the `GameAction` vocabulary, which is bounded by the engine's own mutations
/// plus CR 701 rather than by the card pool.
///
/// The full algebra, each arm with the rule that permits it:
///
/// | Arm | CR |
/// |---|---|
/// | `Prevent` | 614.6, 615.6 |
/// | `Instead` | 614.1a |
/// | `EnterWith(..)` | 614.1c/d |
/// | `EnterAfterMoving(..)` | 614.13 |
/// | `EnterUnderControlOf(..)` | 616.1b, 614.1c |
/// | `EnterAsCopy(..)` | 616.1c, 707.5, 614.1c |
/// | `Amount(..)` | 614.5 doublers, 615.7 partial prevention |
/// | `Retarget(..)` | 614.9 redirection |
///
/// Every arm has a customer, so the enum is the algebra as claimed rather
/// than the algebra minus one.
#[derive(Debug, Clone, PartialEq)]
pub enum Rewrite {
    /// CR 614.6 / 615.6 — the event does not happen.
    ///
    /// Distinguishable from an `Instead` that produces nothing on purpose:
    /// CR 615.13 lets triggers fire on damage *being prevented*, and CR 615.12
    /// needs the engine to know a prevention was attempted.
    Prevent,

    /// CR 614.1a's general "instead" — replace the event with a different
    /// proposed action. The escape hatch, and the only unbounded arm; that is
    /// the CR's own shape, since 614.1a says replacement effects "use the word
    /// *instead* to indicate what events will be replaced with other events".
    ///
    /// It costs nothing, because the substitute is a `GameAction`, a
    /// vocabulary that already has to exist.
    Instead(GameActionTemplate),

    /// CR 614.1c/d — modify *how* a permanent enters the battlefield, without
    /// changing the fact that it enters.
    ///
    /// **Not an `Instead`, and the difference is accumulation.** CR 616.1f
    /// re-runs the loop against the modified event, so a permanent facing two
    /// applicable effects — "enters tapped" and "enters with two charge
    /// counters" — has to end up with *both*, not with whichever applied last.
    /// An `Instead` overwrites the event; this one merges into it, and
    /// [`EnterMods::merge`] is where the rule that each mod composes lives.
    ///
    /// The merge happens while the permanent **does not yet exist**: there is
    /// no `PermanentState` to tap and no counter map to write, which is the
    /// whole reason the modifications ride on the proposal instead of being
    /// applied as they are chosen.
    ///
    /// Carries an [`EnterModsTemplate`] rather than an [`EnterMods`]: the
    /// effect's *text* may name an amount ("equal to this creature's power")
    /// that the event's mods cannot, because the performer needs a number.
    EnterWith(EnterModsTemplate),

    /// CR 614.13 — an entry modification that **causes other objects to change
    /// zones** as it is applied.
    ///
    /// > 614.13. An effect that modifies how a permanent enters the battlefield
    /// > may cause other objects to change zones.
    ///
    /// The rule that permits the arm, which is what the closed algebra asks of
    /// a new one.
    ///
    /// **The printed population, counted 2026-09-03.** Devour is **23 cards**
    /// (`keyword:devour`), of which four are CR 702.82c's *devour [quality]* —
    /// artifacts, lands, Foods — which cost nothing here because the payload's
    /// `filter` is what says "creatures". "As ~ enters, exile … from your
    /// graveyard" is **5** more: Sutured Ghoul, Living Lore, Dermotaxi,
    /// Mimeoplasm Revered One, Frankenstein's Monster. They differ only in the
    /// payload's fields.
    ///
    /// **One of the 23 the payload does not reach**, and it wants no new arm:
    /// Frankenstein's Monster exiles exactly X with a "if you can't" failure
    /// branch. Thromok the Insatiable's "devour X, where X is the number of
    /// creatures devoured this way" is `PerChosen::Count`. **Sweep is not one of these** —
    /// "return any number of Mountains you control to their owner's hand" is an
    /// instruction of a resolving spell, not a modification of an entry, so it
    /// is an `EffectPrimitive` and never reaches CR 614.13.
    ///
    /// **Not an `EnterWith` with a rider.** A `then` runs *after* the performed
    /// event (§4.1a, CR 615.5), and these moves happen while the effect is
    /// being applied — the counters the entry arrives with are computed from
    /// them, so a rider is too late by construction. It is also the only
    /// rewrite that is not a pure function of the event: applying it prompts.
    ///
    /// CR 614.13a and 614.13b scope that prompt to a *batch*
    /// (`GameState::entry_selection`), not to one event, which is why the two
    /// exclusion sets are not fields here.
    EnterAfterMoving(AuxiliaryMove),

    /// CR 616.1b — modify *under whose control* a permanent enters.
    ///
    /// The rule names this class by what the effect does — "would modify
    /// under whose control an object would enter the battlefield" — and
    /// orders it ahead of every other entry replacement, because the
    /// controller is what the rest of them read: Kismet's "your opponents",
    /// Master Biomancer's "you control", the CR 616.1 chooser itself. Applying
    /// it first is what lets those questions be answered once.
    ///
    /// The `PlayerRef` is resolved when the effect is *applied*, relative to
    /// the effect's controller: `You` is Gather Specimens' "under your
    /// control", `Opponent` is Xantcha's "an opponent of your choice". With one
    /// opponent nothing is chosen; with more, that player is asked
    /// — and CR 614.12a's "that choice is made before the permanent enters the
    /// battlefield" holds by construction, since the CR 616.1 loop runs ahead
    /// of the performer.
    ///
    /// Rewrites the proposal's `controller` field and nothing else. Not an
    /// `Instead`, because the entry still happens; not an `EnterWith`, because
    /// the controller is a field of the *event* rather than of what the
    /// permanent arrives with, so `EnterMods::merge` has nothing to merge.
    EnterUnderControlOf(PlayerRef),

    /// CR 614.1c / 616.1c — the permanent enters as a copy of another object.
    ///
    /// > 707.5. An object that enters the battlefield "as a copy" … becomes a
    /// > copy as it enters the battlefield. It doesn't enter the battlefield,
    /// > and then become a copy of that permanent.
    ///
    /// **Its own arm because CR 616.1c names its class by what it does**, as
    /// 616.1b names [`Self::EnterUnderControlOf`]'s: an `Instead` would be
    /// 616.1e's. Not an [`Self::EnterWith`] either, whose statuses and counts
    /// two effects merge in either order: the later of two copies replaces the
    /// earlier (Essence of the Wild's rulings), and applying one prompts.
    ///
    /// Applying it chooses the donor (CR 707.6) and captures its copiable
    /// values once (CR 707.2) into [`EnterMods::copy`], so the next
    /// iteration's CR 614.12 frame is the copy.
    EnterAsCopy(EntryCopyTemplate),

    /// CR 614.5's doublers and CR 615.10's partial prevention — change the
    /// event's *amount* and nothing else.
    ///
    /// **Not an `Instead` carrying `DealDamage { amount: f(N) }`, and the
    /// reason is composition.** Furnace of Rath's printed ruling — prevent 4
    /// then double the remaining 1, or double to 10 then prevent 4 — is
    /// CR 616.1's ordering choice made observable only because each application
    /// reads the amount the previous one left. An `Amount` arm does that by
    /// construction; an `Instead` template does it only if it happens to read
    /// the right field, and the tree would then have two ways to spell one
    /// piece of arithmetic (`replacement-architecture.md` §9, RD decision 1).
    ///
    /// [`Rewrite::Prevent`] stays separate from the prevention arms here:
    /// "prevent that damage" (CR 615.6, the whole event never happens) and
    /// "prevent 3 of that damage" (a smaller event survives for the next
    /// iteration to see) are different claims. A prevention arm that empties
    /// the event leaves a 0-damage proposal, which `never_happens` drops on the
    /// next iteration (CR 614.7a), so the two routes agree on the board and
    /// differ only in what they assert.
    Amount(AmountRewrite),

    /// CR 614.9's redirection effects — change *where* the damage goes, and
    /// nothing else.
    ///
    /// > 614.9. Some effects replace damage dealt to one battle, creature,
    /// > planeswalker, or player with the same damage dealt to another …
    ///
    /// "The same damage" is the whole of why this rewrites the proposal's
    /// `target` field and leaves `source`, `amount`, `is_combat` and
    /// `unpreventable` alone: Pariah's ruling is that redirected combat damage
    /// is still combat damage, and Kor Chant's that it is still dealt by the
    /// original source.
    ///
    /// **Not an `Instead` carrying a fresh `DealDamage`, and CR 614.9's own
    /// second sentence is the reason.** A destination that has left the
    /// battlefield, stopped being a creature, planeswalker or battle, or a
    /// player who has left the game makes "the effect [do] nothing" — the
    /// event survives untouched and the effect is not spent (decision 7,
    /// `ATOM-614.9-001`). That is a question about an object the proposal does
    /// not mention, asked at the moment the rewrite applies, which a template
    /// evaluated against the event cannot ask. It is deliberately **not**
    /// routed through `gather`'s `applies_to` either: a redirect whose
    /// destination is gone must still be gathered, offered to CR 616.1 and
    /// chosen — it applies and does nothing, rather than vanishing from the
    /// list (`replacement-architecture.md` §9, RD-4's "As landed", decision 3).
    ///
    /// Whole-event only. Harm's Way redirects *part* of one event, which is
    /// one `DealDamage` becoming two and a phase-1 member insertion rather
    /// than a rewrite (`replacement-architecture.md` §11 item 23).
    Retarget(RetargetSpec),
}

impl Rewrite {
    /// Does applying this rewrite ask the "you may" itself?
    ///
    /// A chosen copy's choice includes choosing nothing, so the pipeline's
    /// separate yes-or-no would ask the same question twice: devour's
    /// precedent, where declining is a count of zero.
    pub fn asks_its_own_may(&self) -> bool {
        matches!(self, Rewrite::EnterAsCopy(EntryCopyTemplate { donor: CopyDonor::Chosen(_), .. }))
    }
}

/// Where a [`Rewrite::Retarget`] sends the damage.
///
/// **The three arms name three different objects, and two of them contain the
/// word "source", so neither is spelled `ToSource`.** CR 609.7's "source" is
/// the source of the *damage*; a `ReplacementInstance`'s `source` is the
/// object whose ability the effect is. Palisade Giant's "this creature" is the
/// second and Reflect Damage's "that source's controller" is the first, and a
/// pair of adjacent arms called `ToSource` and `ToSourceController` would have
/// read as one question with a `.controller` on the end.
///
/// Each arm ships with a printed customer, which is [`AmountRewrite`]'s rule
/// one level down. A fourth — a destination fixed at resolution, for Harm's
/// Way's "any target" and Divine Deflection's — is **not** here: a card cannot
/// author a target it has not chosen yet, so it would have to be filled from
/// `RegisteredReplacementEffect.targets`, and threading those onto the
/// instance is `codebase-state.md` item 90's work with its own card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetargetSpec {
    /// "…is dealt to **this creature** instead" — the object whose ability
    /// this effect is. Palisade Giant.
    ToEffectSource,
    /// "…is dealt to **enchanted creature** instead" — CR 303.4m's host, read
    /// off `attached_to` at application rather than captured, exactly as
    /// [`ObjectSet::Host`] reads it. Pariah.
    ToHost,
    /// "…is dealt to **that source's controller** instead" — the controller of
    /// the *damage's* source, not of this effect. Reflect Damage.
    ToDamageSourceController,
}

/// CR 107.1a — which way a halving rounds.
///
/// > If a spell or ability could generate a fractional number, the spell or
/// > ability will tell you whether to round up or down.
///
/// So it is **authored, never inferred**, and this type has no `Default`:
/// Ghosts of the Innocent rounds down, Gisela rounds up and Dark Sphere rounds
/// down, each saying so in its own text. The same doctrine as `Duration` on
/// `EffectPrimitive::Restrict` — a wrong default here is a rules bug wearing a style
/// choice's clothes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    Up,
    Down,
}

impl Rounding {
    /// Half of `n`, rounded this way.
    pub fn half(self, n: u64) -> u64 {
        match self {
            Rounding::Down => n / 2,
            Rounding::Up => n / 2 + n % 2,
        }
    }
}

/// What a [`Rewrite::Amount`] does to the amount it found.
///
/// **Every arm shipped with a printed customer**, the closed algebra's rule
/// one level down: [`Self::Multiplier`] (Furnace of Rath, CR 701.10g),
/// [`Self::Halve`] (Ghosts of the Innocent), [`Self::PreventHalf`] (Gisela,
/// Blade of Goldnight), [`Self::PreventRemaining`] (Mending Hands, Samite
/// Healer), [`Self::PreventUpTo`] (Guardian Seraph, Daunting Defender) and
/// [`Self::Plus`] (Torbran, Thane of Red Fell).
///
/// **Halving and prevention-halving are two arms, not one with a flag**, and
/// CR 615.12 is why. Ghosts of the Innocent "isn't a damage prevention effect"
/// and still halves Excruciator's unpreventable 7 to 3; Gisela prevents none of
/// it. Only the prevention arms report a prevented amount, and only they answer
/// to CR 615.12's consult.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmountRewrite {
    /// "deals double that damage ... instead" — CR 701.10g. Not `Times`, which
    /// reads as a count of occurrences rather than as a factor.
    Multiplier(u64),
    /// "deals half that damage, rounded down, ... instead" — the doubler's
    /// printed inverse. Replaces the amount; prevents nothing.
    Halve(Rounding),
    /// "it deals that much damage **plus 2** instead" — CR 614.1a's additive
    /// modification; Torbran, Thane of Red Fell is the printed customer.
    ///
    /// **Not the same operation as [`Self::Multiplier`] with a different
    /// number, and CR 616.1's prompt is where the difference shows.**
    /// Multiplication commutes, so a bucket of doublers reaches one outcome in
    /// any order and `pipeline::ordering_cannot_change_outcome` may suppress
    /// the choice; addition beside a multiplier does not (3 → 6 → 8 or
    /// 3 → 5 → 10), which is exactly Torbran's own ruling that "the player
    /// being dealt damage ... chooses an order in which to apply those
    /// effects".
    ///
    /// Prevents nothing (CR 615.1a), and saturates rather than wrapping for
    /// [`Self::Multiplier`]'s reason.
    Plus(u64),
    /// "prevent half that damage, rounded up" — CR 615.10's partial prevention
    /// with CR 107.1a's rounding. The prevented half is what the rule removes;
    /// the rest of the event survives for the next iteration to see.
    PreventHalf(Rounding),
    /// "prevent N of that damage" — CR 615.10's static partial prevention, and
    /// the shape a CR 615.7 count is cut down to at application (see
    /// [`Self::PreventRemaining`]). Prevents `min(N, amount)`.
    PreventUpTo(u64),
    /// "prevent the next N damage" — CR 615.7. The cap is **not here**: it is
    /// the instance's [`Uses::NextDamage`] count, which lives in one place and
    /// is spent as it is used, and this arm names it rather than repeating it.
    ///
    /// The pipeline fills the cap in per application through
    /// [`Self::capped`] — `min(remaining, amount)` against one source, or the
    /// affected player's allocation when several sources deal damage at once
    /// (615.7's own choice). Uncapped, the arithmetic here prevents the whole
    /// amount: "the remaining" with no count is everything, and the pipeline
    /// refuses the pairing that would ever ask it.
    PreventRemaining,

    /// "Damage that would reduce your life total to less than N reduces it to N
    /// instead" — CR 614.1a's modification of the *loss*, clamped so the
    /// affected player's total does not end below the floor.
    ///
    /// **The floor is a life total, which is why it is `i64`.**
    /// `PlayerState::life_total` is signed, because CR 119.6 loses the game at
    /// 0 *or less* and the number below zero is a real board state between one
    /// SBA check and the next. A `u64` here would be a claim about the *scale*
    /// rather than about the cards. All three printed floors are 1 — Ali from
    /// Cairo, Worship, Angel's Grace.
    ///
    /// **It only ever reduces a loss, never reverses one.** From a total
    /// already at or below the floor the clamp takes the whole amount and the
    /// loss becomes 0; "reduces it to N" is a bound on how far the loss may
    /// carry the total, not an instruction to raise it. The arm's type says the
    /// same thing — a `LoseLife`'s amount is a `u64` and there is no negative
    /// loss to produce.
    ///
    /// **Not a prevention effect** ([`Self::prevents_damage`] is `false`), and
    /// the card's own ruling is the reason: *"this effect does not prevent
    /// damage, it prevents the damage from turning into loss of life"*. So
    /// CR 615.12's "damage can't be prevented" has nothing to say to it and
    /// Skullcrack does not turn it off.
    ///
    /// **The one arm whose arithmetic needs the board**, which is why
    /// [`Self::apply`] cannot answer for it: the clamp reads the affected
    /// player's life total *now*. `pipeline::apply_rewrite`'s `LoseLife` leg is
    /// its only evaluator, and that arm's other two legs refuse the pairing.
    LifeFloor(i64),
}

impl AmountRewrite {
    /// How much of `amount` this **prevents** — 0 for the arms that are not
    /// prevention effects (CR 615.1a).
    ///
    /// Separate from [`Self::apply`] because CR 615.5's rider may refer to "the
    /// amount of damage that was prevented", CR 615.7's count is reduced by
    /// exactly that amount, and CR 615.13 triggers on "some or all" of it.
    pub fn prevented(self, amount: u64) -> u64 {
        match self {
            AmountRewrite::Multiplier(_) | AmountRewrite::Halve(_) | AmountRewrite::Plus(_) => 0,
            AmountRewrite::PreventHalf(rounding) => rounding.half(amount),
            AmountRewrite::PreventUpTo(n) => amount.min(n),
            AmountRewrite::PreventRemaining => amount,
            // Ali from Cairo's ruling, in the one place the engine could get it
            // wrong: the clamp is not prevention, so nothing it does feeds
            // CR 615.5's rider, CR 615.7's count or CR 615.13's trigger.
            AmountRewrite::LifeFloor(_) => 0,
        }
    }

    /// The amount the event carries after this arm applies.
    pub fn apply(self, amount: u64) -> u64 {
        match self {
            AmountRewrite::Multiplier(n) => amount.saturating_mul(n),
            AmountRewrite::Halve(rounding) => rounding.half(amount),
            AmountRewrite::Plus(n) => amount.saturating_add(n),
            AmountRewrite::PreventHalf(_)
            | AmountRewrite::PreventUpTo(_)
            | AmountRewrite::PreventRemaining => amount - self.prevented(amount),
            // Unreachable, and loud: the clamp needs the affected player's life total,
            // which this signature cannot read. `pipeline::apply_rewrite`'s `LoseLife`
            // leg is the only evaluator; an arrival here is a leg that forgot to refuse.
            AmountRewrite::LifeFloor(_) => {
                debug_assert!(
                    false,
                    "`AmountRewrite::LifeFloor` is clamped against the affected player's life total, which `apply` cannot read. Its only evaluator is `pipeline::apply_rewrite`'s `LoseLife` leg."
                );
                amount
            }
        }
    }

    /// This arm with CR 615.7's cap filled in: [`Self::PreventRemaining`]
    /// becomes `PreventUpTo(cap)`, and every other arm is itself.
    ///
    /// `cap` is what this application may prevent — the instance's remaining
    /// count against one source, or this source's share of the affected
    /// player's allocation when several deal damage at once.
    pub fn capped(self, cap: u64) -> AmountRewrite {
        match self {
            AmountRewrite::PreventRemaining => AmountRewrite::PreventUpTo(cap),
            other => other,
        }
    }

    /// Does this operation prevent damage — CR 615.1a's "uses the word
    /// 'prevent'", asked of one arm?
    ///
    /// **Not `is_prevention`, which is [`ReplacementDef`]'s.** That one asks
    /// whether an *effect* is a prevention effect, which is the CR's noun and
    /// needs the pattern as well as the rewrite: a `Prevent` on a destruction
    /// is regeneration, not prevention. This one is the arm-shaped half it
    /// delegates to. [`Self::prevented`] answers *how much*.
    pub fn prevents_damage(self) -> bool {
        match self {
            AmountRewrite::Multiplier(_) | AmountRewrite::Halve(_) | AmountRewrite::Plus(_) => false,
            AmountRewrite::PreventHalf(_)
            | AmountRewrite::PreventUpTo(_)
            | AmountRewrite::PreventRemaining => true,
            AmountRewrite::LifeFloor(_) => false,
        }
    }
}

/// CR 614.13's "other objects that will also change zones" — what one
/// [`Rewrite::EnterAfterMoving`] chooses, where it sends them, and what the
/// entering permanent gets for each.
///
/// **Where per-mechanic variety lives, so [`Rewrite`] does not grow again.**
/// Devour N is `(Battlefield, creatures you control) → Graveyard, Sacrificed`
/// with `per_chosen: Some((PlusOnePlusOne, PerChosen::Fixed(N)))`; Sutured Ghoul is
/// `(Graveyard, creature cards) → Exile, Exiled` with `per_chosen: None`. The
/// ~20 "as ~ enters, choose" cards with a board consequence are the same five
/// fields.
///
/// **`from` is a zone and not an `ObjectOrPlayerFilter`**, because
/// `oracle::legality::enumerate_legal_selections` enumerates the battlefield,
/// the stack and players and has no graveyard leaf. Adding one is the job
/// `codebase-state.md` item 46 sizes, and it is not this arm's.
#[derive(Debug, Clone, PartialEq)]
pub struct AuxiliaryMove {
    /// Which zone the choosable objects are in. Only the choosing player's own
    /// objects are candidates — CR 701.21a's "its controller moves it" for a
    /// sacrifice, and every printed graveyard variant says "your graveyard".
    pub from: Zone,

    /// What a candidate must be. Read off the layer walk on the battlefield and
    /// off the card anywhere else, which is the same split
    /// `EventPattern::ZoneChange`'s `object` filter already makes.
    pub filter: ObjectFilter,

    /// Where the chosen objects go, and what was done. The `act` is what
    /// separates devour's sacrifice from an exile, and 278 cards care (CR 701.21).
    pub to: Zone,
    pub act: ZoneChangeAct,

    /// The upper bound on how many may be chosen. `None` is "any number", which
    /// is what both printed shapes say; a bounded form would be `Some(n)`.
    ///
    /// The lower bound is always zero. "Any number" includes none, so the
    /// choice to decline lives in the count rather than in
    /// [`ReplacementDef::optional`] — marking devour optional would ask the
    /// player twice and let a decline consume CR 614.5's one opportunity for a
    /// reason the card does not have.
    pub up_to: Option<u32>,

    /// CR 122.6a — what the entering permanent is given per object chosen.
    /// Devour 3 is `Some((PlusOnePlusOne, PerChosen::Fixed(3)))`; Sutured
    /// Ghoul is `None`, because its power and toughness come from a *linked*
    /// ability (CR 614.14, 607) and not from the entry.
    pub per_chosen: Option<(CounterKind, PerChosen)>,
}

/// How many counters any CR 614.13 move ([`AuxiliaryMove`]) gives the
/// entering permanent per object moved: devour N's N, Shimatsu the
/// Bloodcloaked's one per permanent sacrificed, Thromok the Insatiable's
/// count itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerChosen {
    /// Devour N's N (CR 702.82a).
    Fixed(u32),
    /// The number moved: Thromok the Insatiable's "devour X, where X is the
    /// number of creatures devoured this way", so X creatures give X²
    /// counters (its ruling).
    Count,
}

impl PerChosen {
    /// The counters for each of `moved` objects.
    pub fn each(self, moved: u32) -> u32 {
        match self {
            PerChosen::Fixed(n) => n,
            PerChosen::Count => moved,
        }
    }
}

/// What an entry replacement *adds*, before its amounts are evaluated
/// (CR 614.1c/d).
///
/// **The half of [`EnterMods`] that cannot be a number yet.** Master
/// Biomancer's "additional +1/+1 counters equal to this creature's power" is
/// known only when the effect is applied, and it is read off the *source* —
/// so the definition carries an [`AmountExpr`] and
/// `replacement::evaluate_enter_amount` turns it into an [`EnterMods`] inside
/// the CR 616.1 loop.
#[derive(Debug, Clone, PartialEq)]
pub struct EnterModsTemplate {
    /// CR 110.5b — the status the permanent enters with, when this effect
    /// sets one. A status, so no amount.
    pub status: Option<TapStatus>,

    /// CR 122.6a — the counters, how many of each, and who puts them on.
    pub counters: Vec<EntryCountersTemplate>,

    /// CR 614.1c — what the permanent enters as: Master Biomancer's "as a
    /// Mutant in addition to its other types".
    pub edits: Vec<CharacteristicChange>,

    /// CR 614.12 — "you may pay [cost]. If you don't, [the rest of this]": a
    /// shockland's 2 life. Its controller is offered the payment as the
    /// effect applies, only when it can pay it beside every cost the
    /// event's entries chose already (CR 614.12b), and paid, nothing else
    /// here applies. `None` is an effect with no cost.
    pub unless_paid: Option<Cost>,
}

/// One kind of counter an entry replacement gives, before its amount is a
/// number — the authored half of [`EntryCounters`].
#[derive(Debug, Clone, PartialEq)]
pub struct EntryCountersTemplate {
    pub counter: CounterKind,
    pub amount: AmountExpr,
    /// CR 122.6a's first sentence — the effect "may specify which player puts
    /// those counters on it". `None` is the rule's default, the object's
    /// controller, and is what every printed "enters with" writes; a
    /// `Some` is resolved against the effect when it is applied
    /// (`pipeline::player_putting_counters`): `You` is the effect's controller, `Owner`
    /// the entering object's owner, `Player` itself, and `Opponent` the one
    /// the effect's controller chooses among the opponents still in the game
    /// as it applies, tribute's "choose an opponent" (CR 702.104a).
    pub by: Option<PlayerRef>,
    /// "That player **may** put": the putter puts them or declines, asked as
    /// the effect applies (tribute, CR 702.104a). `false` for every "enters
    /// with", which no player chooses. **Not `ReplacementDef::optional`**,
    /// which asks the effect's chooser whether the whole effect applies, its
    /// decline CR 614.5's one opportunity taken: unleash's "you may have this
    /// creature enter with a +1/+1 counter" is that one. This asks the player
    /// putting the counters, inside an effect that applies either way.
    pub optional: bool,
}

impl EnterModsTemplate {
    /// CR 110.5b — "this permanent enters tapped".
    pub fn tapped() -> Self {
        EnterModsTemplate { status: Some(TapStatus::Tapped), counters: Vec::new(), edits: Vec::new(), unless_paid: None }
    }

    /// CR 614.12 — "as this enters, you may pay `cost`. If you don't, it
    /// enters tapped": a shockland's 2 life.
    pub fn tapped_unless_paid(cost: Cost) -> Self {
        EnterModsTemplate { unless_paid: Some(cost), ..Self::tapped() }
    }

    /// CR 110.5b — "[permanents] enter untapped": Archelos, Spelunking. Over
    /// a seed that is already untapped it changes nothing, and it still
    /// applies (Spelunking's first ruling).
    pub fn untapped() -> Self {
        EnterModsTemplate { status: Some(TapStatus::Untapped), counters: Vec::new(), edits: Vec::new(), unless_paid: None }
    }

    /// CR 122.6a — "this permanent enters with `n` `counter` counters on it".
    pub fn with_counters(counter: CounterKind, n: u32) -> Self {
        Self::with_counter_amount(counter, AmountExpr::Fixed(n as u64))
    }

    /// CR 122.6a with an amount the board decides — Master Biomancer.
    pub fn with_counter_amount(counter: CounterKind, amount: AmountExpr) -> Self {
        EnterModsTemplate {
            status: None,
            counters: vec![EntryCountersTemplate { counter, amount, by: None, optional: false }],
            edits: Vec::new(),
            unless_paid: None,
        }
    }

    /// Does every amount here read a constant?
    ///
    /// The premise `pipeline::ordering_cannot_change_outcome` needs:
    /// an amount that reads the CR 614.12 frame changes with what already
    /// applied, so two such applications do not commute and CR 616.1's
    /// ordering prompt is real. `codebase-state.md` item 47 carries the
    /// expiry conditions this is one of.
    pub fn is_fixed(&self) -> bool {
        // Destructured in full, so that a new field here is a compile error
        // at the one function whose premise assumes every field is a status
        // or a constant amount (`codebase-state.md` item 47's condition (a)).
        // A putter is neither and reads nothing an application changes, nor
        // does its choice to decline; an edit is a constant, and so is a cost.
        let EnterModsTemplate { status: _, counters, edits: _, unless_paid: _ } = self;
        counters.iter().all(|c| {
            let EntryCountersTemplate { counter: _, amount, by: _, optional: _ } = c;
            matches!(amount, AmountExpr::Fixed(_))
        })
    }
}

/// What an entry copy will be, before its donor is chosen and its values
/// captured — the authored half of [`EnterMods::copy`], as
/// [`EnterModsTemplate`] is of [`EnterMods`].
#[derive(Debug, Clone, PartialEq)]
pub struct EntryCopyTemplate {
    pub donor: CopyDonor,
    /// CR 707.9 — the exceptions, in printed order: Spark Double's "except
    /// it enters with an additional +1/+1 counter on it if it's a creature,
    /// ... and it isn't legendary". Empty for Clone.
    pub except: Vec<crate::types::effects::CopyException>,
}

/// CR 707.5 — the copy an entry carries: the values, with CR 707.9a–d's
/// modifications made, and what its 707.9e exceptions wrote on the entry.
#[derive(Debug, Clone, PartialEq)]
pub struct EntryCopy {
    pub values: std::sync::Arc<crate::engine::layers::copy::CopiableValues>,
    /// CR 707.9e — "if another copy effect is applied to that object after
    /// applying the copy effect with that exception, the exception's effect
    /// doesn't happen". What to take back when one is.
    pub added: CopyAdditions,
}

/// What a copy's CR 707.9e exceptions wrote on the entry, beside the
/// modifications its other exceptions made to the values.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CopyAdditions {
    /// The counter rows merged into [`EnterMods::counters`], after CR 614.17d
    /// struck what a "can't have counters" refuses: this copy's share of each
    /// row, which the `Amount` rewrite's entry leg scales as it scales the row.
    pub counters: Vec<EntryCounters>,
    /// The status an exception replaced, while the entry still carries the
    /// exception's: `Some(None)` replaced CR 110.5b's default. A status is
    /// set, not accumulated, so taking one back puts this back, and
    /// [`EnterMods::merge`] clears it once a later effect sets a status.
    pub replaced_status: Option<Option<TapStatus>>,
}

/// Whose copiable values an entry copy captures. One arm per binding the
/// printed cards use.
#[derive(Debug, Clone, PartialEq)]
pub enum CopyDonor {
    /// A permanent chosen as the effect applies, among those the selection
    /// admits: Clone's "any creature on the battlefield". A choice and not a
    /// target, so hexproof does not apply, and the entering object's
    /// controller makes it (CR 707.6). The def's `optional` is the text's
    /// "you may", asked inside the choice: declining is choosing none.
    Chosen(crate::types::effects::ObjectOrPlayerFilter),
    /// The effect's own source: Essence of the Wild's "this creature".
    ThisObject,
    /// The permanent the effect's source is attached to: Infinite
    /// Reflection's "enchanted creature".
    Host,
}

/// How a permanent enters the battlefield, when something modified it
/// (CR 614.1c/d).
///
/// The payload of `GameAction::EnterBattlefield`, and what
/// [`EnterModsTemplate`] evaluates to: what one effect *adds* and what the
/// permanent will *end up with* are the same shape once the amounts are
/// numbers, which is what makes [`Self::merge`] the whole of CR 616.1f's
/// accumulation.
///
/// **Two halves, split by what is modified rather than by the wording**
/// (CR 614.1c; `replacement-architecture.md` §3.5). *Enters with* is
/// state, which changes later like any state (CR 110.5c): `status` and
/// `counters`. *Enters as* is characteristics the entry will fix: `copy` and
/// `edits`, which the board pass applies at the permanent's timestamp at each
/// one's layer, with no registry row. `PermanentState::entering` is the one
/// function that puts either half on a permanent.
///
/// **A new member is a field here, not an arm anywhere** — the growth
/// contract: [`Rewrite`] and [`EventPattern`] do not grow, and no reader
/// outside the performer learns a new shape. Face down is the next one (`face-down-and-morph`).
/// CR 110.5 names it a status, so it joins the first half, and the layer 1b
/// characteristics it gives are read off the permanent as its counters are at
/// layer 7c.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EnterMods {
    /// CR 110.5b — the status the last applied effect set, or `None` for the
    /// rule's default, untapped.
    pub status: Option<TapStatus>,

    /// CR 122.6a — the counters the permanent is given as it enters, and who
    /// puts each kind on.
    ///
    /// Coalesced by kind *and putter* at [`Self::merge`], so the performer
    /// puts each row on once and CR 613.7c allocates one timestamp per row.
    /// Two effects giving the same kind on behalf of different players are
    /// two rows, because Vorinclex reads each row's putter and doubles one
    /// while halving the other (`codebase-state.md` item 43). Insertion
    /// order, which is a `Vec` rather than a `HashMap` for the reason every
    /// ordered collection in this engine is one: a `HashMap` walk is not
    /// reproducible across processes, and this list reaches `add_counters`.
    pub counters: Vec<EntryCounters>,

    /// CR 707.5 — the copiable values the permanent enters as, captured when
    /// [`Rewrite::EnterAsCopy`] chose its donor (CR 707.2).
    ///
    /// Written by that arm alone, and a second copy in one entry replaces the
    /// first rather than merging with it: "the one whose copy effect you apply
    /// last" (Essence of the Wild's rulings), taking back what the first's CR
    /// 707.9e exceptions added. The CR 614.12 frame reads it off the would-be
    /// entity, so every later effect sees the copy, and the performer moves
    /// its values onto `PermanentState::entered_as`. The values are shared
    /// rather than owned because the pipeline clones the event every
    /// iteration and a fork clones the entity.
    pub copy: Option<EntryCopy>,

    /// CR 614.1c — the characteristic edits the permanent enters as, in the
    /// order the effects applied, which is the order the board applies them
    /// in. Not copiable (CR 707.2's last sentence). Shared for `copy`'s reason.
    pub edits: Option<std::sync::Arc<[CharacteristicChange]>>,

    /// CR 303.4f — what the permanent enters attached to: an Aura spell's
    /// target, or what its controller chose as an Aura enters by any other
    /// means. The effect putting it onto the battlefield says, never a
    /// replacement, so the CR 614.12 frame does not predict it. The entry's
    /// performer attaches it after the arrival, in the same event, unless it
    /// entered as no Aura, Equipment or Fortification (CR 303.4h) or the
    /// object has gone.
    pub attached_to: Option<ObjectId>,

    /// CR 508.4 — what the permanent may attack as it enters, when the
    /// effect putting it there says it enters attacking. The effect says,
    /// never a replacement, so no merge of a replacement's mods writes it.
    /// The batch asks the controller when two or more candidates remain, and
    /// the entry's performer writes the attack when CR 506.3 allows it.
    /// Boxed: every proposal and batch member carries an entry's mods, and
    /// the few that enter attacking pay for the room.
    pub attacking: Option<Box<EntersAttackingCandidates>>,
}

/// What a permanent put onto the battlefield attacking may attack (CR 508.4),
/// as its effect read it: everything that can be attacked, or what the
/// effect specified. One candidate is settled; with two or more its
/// controller chooses as it enters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntersAttackingCandidates {
    pub candidates: Vec<crate::state::battlefield::AttackTarget>,
}

/// CR 110.5's tapped/untapped category, as an entry replacement sets it.
///
/// No third variant for the default: CR 110.5b's untapped is the proposal's
/// starting status, which is `None` where this is held, not something an
/// effect says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TapStatus {
    Tapped,
    Untapped,
}

/// One kind of counter a permanent is given as it enters, with its count and
/// who puts it on (CR 122.6a).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryCounters {
    pub counter: CounterKind,
    pub n: u32,
    /// The player putting them on, when the effect specified one. `None` is
    /// CR 122.6a's default — "the object's controller puts those counters on
    /// it" — resolved against the entry's `controller` wherever it is read
    /// (the pattern's door, the CR 101.2 check), which CR 616.1b settles
    /// ahead of anything that asks. Never resolved *into* the row: an
    /// `EnterUnderControlOf` applied later would leave a stale answer behind.
    pub by: Option<PlayerId>,
}

impl EntryCounters {
    /// The same kind of counter, put on by the same player: one row.
    pub fn same_kind_and_putter(&self, other: &EntryCounters) -> bool {
        self.counter == other.counter && self.by == other.by
    }

    /// Who puts this row on a permanent entering under `controller`.
    pub fn putter(&self, controller: PlayerId) -> PlayerId {
        self.by.unwrap_or(controller)
    }
}

impl EnterMods {
    /// Nothing modifies how this permanent enters — CR 110.5b's default.
    pub const NONE: EnterMods =
        EnterMods { status: None, counters: Vec::new(), copy: None, edits: None, attached_to: None, attacking: None };

    /// CR 110.5b — "this permanent enters tapped".
    pub fn tapped() -> Self {
        EnterMods { status: Some(TapStatus::Tapped), ..EnterMods::NONE }
    }

    /// Does the permanent enter tapped? CR 110.5b's default, when no effect
    /// set a status, is untapped.
    pub fn enters_tapped(&self) -> bool {
        self.status == Some(TapStatus::Tapped)
    }

    /// CR 122.6a — "this permanent enters with `n` `counter` counters on it",
    /// put on by its controller.
    pub fn with_counters(counter: CounterKind, n: u32) -> Self {
        EnterMods { counters: vec![EntryCounters { counter, n, by: None }], ..EnterMods::NONE }
    }

    /// Is this the CR 110.5b default — nothing to apply?
    pub fn is_none(&self) -> bool {
        self.status.is_none()
            && self.counters.is_empty()
            && self.copy.is_none()
            && self.edits.is_none()
            && self.attached_to.is_none()
            && self.attacking.is_none()
    }

    /// Fold `other`'s modifications into this one — CR 616.1f's accumulation.
    ///
    /// **A status is set, counters are added, and edits accumulate.** CR 110.5b
    /// gives a permanent one tapped/untapped value, and the last effect applied
    /// sets it (Spelunking's first ruling); CR 122.6a is about counters being
    /// *put on* it, so two effects that each give it a counter give it two.
    /// Neither is a choice this engine is making. The key is `(kind, putter)`:
    /// the same kind from two players is two rows.
    pub fn merge(&mut self, other: &EnterMods) {
        debug_assert!(
            other.copy.is_none(),
            "a copy replaces, never merges: only Rewrite::EnterAsCopy writes EnterMods::copy"
        );
        if other.status.is_some() {
            self.status = other.status;
            // This status was set after the copy's, so a later copy taking the
            // copy's exceptions back has no status of theirs to restore.
            if let Some(copy) = &mut self.copy {
                copy.added.replaced_status = None;
            }
        }
        if other.attached_to.is_some() {
            // ALLOW(write, not replaceable): the proposal's seed; the entry's performer attaches.
            self.attached_to = other.attached_to;
        }
        if other.attacking.is_some() {
            // ALLOW(write, not replaceable): the proposal's seed; the entry's performer writes it.
            self.attacking.clone_from(&other.attacking);
        }
        if let Some(more) = &other.edits {
            self.edits = Some(match self.edits.take() {
                Some(have) => have.iter().chain(more.iter()).cloned().collect(),
                None => std::sync::Arc::clone(more),
            });
        }
        for row in &other.counters {
            match self.counters.iter_mut().find(|c| c.same_kind_and_putter(row)) {
                // Plain addition, matching `PermanentState::add_counters` where this number
                // ends up: a saturating add here would be the engine's only different
                // overflow story, and `u32::MAX` is not a rules answer.
                Some(existing) => existing.n += row.n,
                None => self.counters.push(*row),
            }
        }
    }

    /// CR 707.9e — "if another copy effect is applied to that object after
    /// applying the copy effect with that exception, the exception's effect
    /// doesn't happen": take back what a copy's additional effects wrote.
    ///
    /// Exact whatever applied between the two copies: a copy applies at CR
    /// 616.1c's step, ahead of any 616.1e effect beside it, and a multiplier
    /// that comes between them, because the second copy became applicable
    /// through its write (CR 616.2), scaled the share with the row.
    pub fn take_back(&mut self, added: &CopyAdditions) {
        for row in &added.counters {
            if let Some(have) = self.counters.iter_mut().find(|c| c.same_kind_and_putter(row)) {
                have.n = have.n.saturating_sub(row.n);
            }
        }
        self.counters.retain(|row| row.n > 0);
        if let Some(was) = added.replaced_status {
            self.status = was;
        }
    }
}

/// The substitute event an [`Rewrite::Instead`] produces.
///
/// A **template**, not a constant: several cards build the replacement out of
/// the event they are replacing (Chatterfang's "those tokens *plus that many*
/// Squirrels", Rain of Gore's "loses *that much* life instead"), so its fields
/// may reference the incoming event's. Every arm here is written that way —
/// each one names what it takes from the event and what it overrides.
///
/// **Grows per card, and that is the design.** It is the unbounded arm's
/// payload; the bound is that a template can only produce a `GameAction` the
/// engine already proposes.
/// How [`GameActionTemplate::CreateTokens`] treats the defs its kind matched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenSubstitution {
    /// "… are created instead": the matched defs go, the template's come.
    Replace,
    /// "those tokens plus …": the matched defs stay, the template's join them.
    Append,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GameActionTemplate {
    /// Send the event's object somewhere else instead, keeping its `from` and
    /// its `act`.
    ///
    /// Three customers: CR 122.1h's finality counter ("If this permanent
    /// would be put into a graveyard from the battlefield, exile it instead"),
    /// CR 903.9b's commander redirection, and Kalitas, Traitor of Ghet's exile.
    ///
    /// **Only a destination, because the act is the event's (CR 614.6).**
    /// Destroy, discard, mill, sacrifice and counter are each a move to the
    /// graveyard, and a redirected one is still that act: CR 701.9c and the
    /// Rest in Peace and Nephalia Academy rulings for discard, CR 701.17c for
    /// mill, CR 608.2c's example for counter. An entry turned into a zone
    /// change keeps the entry's act by the same rule, since a return (`Put`) or a
    /// land play is read together with `to`. `codebase-state.md` item 176.
    ZoneChangeTo { to: Zone },

    /// Remove counters from the *affected* object instead.
    ///
    /// Two customers, both spelled out verbatim by the CR: 122.1c's
    /// "If this permanent would be destroyed as the result of an effect,
    /// instead remove a shield counter from it" and 122.1d's "If a permanent
    /// with a stun counter on it would become untapped, instead remove a stun
    /// counter from it".
    RemoveCountersFromAffected { counter: CounterKind, n: u32 },

    /// Draw instead (CR 121.2a) — the substitute for an individual draw, and
    /// it is the **instruction**, not another individual draw.
    ///
    /// Two customers, and they differ only in `player`. Thought Reflection's
    /// "draw two cards instead" is `{ n: 2, player: None }` — the draw stays
    /// with the player who would have drawn. Notion Thief's "instead that
    /// player skips that draw and you draw a card" is
    /// `{ n: 1, player: Some(PlayerRef::You) }`: **the same event with a new
    /// subject**, which is CR 614.5's "modified events that may replace that
    /// event" and the only encoding its own ruling admits. As a `Prevent` with
    /// a rider the Thief's draw would be a fresh proposal with a fresh applied
    /// set, and two Thieves would trade one draw forever instead of each
    /// applying once (`replacement-architecture.md` §3.2d, corrected
    /// 2026-09-11).
    ///
    /// `None` on `player` is the affected player rather than an absent value:
    /// the field exists because one of the two customers moves the draw, and
    /// the other one saying so explicitly would be a `PlayerRef` the pipeline
    /// resolves to the same answer it already has.
    /// `n` is a [`TemplateAmount`] and not a `u64` because of the third
    /// customer: Eligeth, Crossroads Augur's "draw **that many** cards
    /// instead" is CR 615.5's "that much" read off the scry it replaced.
    /// Thought Reflection and Notion Thief name constants.
    DrawCards { n: TemplateAmount, player: Option<PlayerRef> },

    /// Gain life instead — CR 614.1a, from an event of any kind.
    ///
    /// One customer, Words of Worship ("the next time you would draw a card
    /// this turn, you gain 5 life instead"), and it is a *kind-changing*
    /// substitution: the pattern is a draw and the substitute is a life gain.
    /// The affected player gains; nothing printed moves a substituted gain to
    /// somebody else, so there is no `player` field here and the day one is
    /// printed it arrives as [`Self::DrawCards`]'s already is.
    GainLife { amount: TemplateAmount },

    /// Lose life instead — CR 614.1a.
    ///
    /// One customer, Tainted Remedy ("if an opponent would gain life, that
    /// player loses that much life instead"), and it is the arm
    /// [`TemplateAmount::ReplacedAmount`] exists for: "that much" is the
    /// replaced event's own number.
    ///
    /// Its `damage_source` is `None` and is not a field: no printed
    /// substitution claims to be damage, and Ali from Cairo reading
    /// `Some(Damage)` is what makes that load-bearing rather than cosmetic. It
    /// keeps the replaced event's cause (CR 614.6); which replacement made it
    /// a loss is the record's applied set (`replacement-architecture.md` §2b.4).
    LoseLife { amount: TemplateAmount },

    /// CR 614.16's kind-changing substitution — the creation, with the defs
    /// the pattern's [`TokenKind`] matched **replaced** by `count` of `def`
    /// (Divine Visitation: "that many 4/4 white Angel creature tokens … are
    /// created instead") or **kept and joined** by them (Chatterfang: "those
    /// tokens plus that many 1/1 black Squirrel creature tokens"; Xorn:
    /// "those tokens plus an additional Treasure token", `Fixed(1)`).
    ///
    /// `count: ReplacedAmount` is CR 614.16's "that many" — the number of
    /// defs the kind matched, not the creation's whole length, so Divine
    /// Visitation beside a Clue replaces the creatures and leaves the Clue.
    /// The defs the kind did not match are untouched in both modes.
    ///
    /// **Why not `AmountRewrite::Plus` for Xorn**: "plus one" of *what* is a
    /// def, and the printed answer is a named token — a template's business,
    /// not arithmetic's.
    CreateTokens {
        def: TokenDefinition,
        count: TemplateAmount,
        mode: TokenSubstitution,
    },

    /// Win the game instead — CR 614.1a, from a draw.
    ///
    /// One customer, Laboratory Maniac ("if you would draw a card while your
    /// library has no cards in it, you win the game instead"), and its
    /// planeswalker twin Jace, Wielder of Mysteries prints the same sentence.
    /// The affected player wins; no printed substitution hands a win to
    /// somebody else, so there is no `player` field, for [`Self::GainLife`]'s
    /// reason.
    ///
    /// **The first template whose idempotence is a derivation rather than a
    /// reading** — `pipeline::template_is_idempotent` says why it holds.
    PlayerWins,

    /// CR 106.12b's "of a specific type" — a mana production retyped:
    /// "it produces {U} instead of any other type" (Deep Water, Infernal
    /// Darkness), "{B} instead of any other type and amount" (Contamination).
    ///
    /// `ReplacedAmount` keeps every unit and changes its type — Deep Water's
    /// ruling, "the amount of mana produced is unchanged, but it will all be
    /// {U}"; Infernal Darkness's, "{W}{W} … adds {B}{B} instead" — with each
    /// restricted atom keeping its restrictions, since CR 106.6 makes a
    /// restriction independent of the type. `Fixed(n)` is Contamination's
    /// "and amount": `n` units of the type carrying what the old units all
    /// carried; `pipeline::substitute` says what it does with a production
    /// whose units disagree, and why.
    ///
    /// Six printed cards retype mana this way (Scryfall, 2026-09-15); Deep
    /// Water is the one registrable whole today. Hall of Gemstone wants a
    /// color chosen at upkeep, Naked Singularity a per-basic-type map, and
    /// Harvest Mage a choice in the leg — each a facility, none this arm's.
    ProduceMana {
        mana_type: ManaType,
        amount: TemplateAmount,
    },
}

/// How a life template gets its number.
///
/// Two arms, one printed customer each, and the pair is the whole of what
/// CR 614.1a's life substitutions say: Words of Worship names a constant and
/// Tainted Remedy names the event's own amount.
///
/// **Not [`AmountExpr`].** That type is a resolving effect's arithmetic over
/// the board — "X", "equal to this creature's power" — evaluated against a
/// `ResolutionContext` a replacement effect does not have. This one is
/// evaluated against the *event*, which is the only thing a rewrite may read,
/// and its two arms are the two things an event can supply. The day a card
/// prints "gain life equal to the number of creatures you control instead",
/// the arm it wants is an `AmountExpr` leg here rather than a third constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateAmount {
    /// A number printed on the card — Words of Worship's 5.
    Fixed(u64),
    /// CR 615.5's "that much", read off the replaced event through
    /// `pipeline::event_amount` — Tainted Remedy's.
    ///
    /// An event with no amount is a card-authoring error rather than a rules
    /// corner, and the pipeline reports it the way every other half-disagreeing
    /// `ReplacementDef` is reported.
    ReplacedAmount,
}

/// CR 616.1a–e — the steps of the rule's choice ladder, in its own order.
///
/// `must_choose_among` returns the first non-empty step's candidates and only
/// those; [`Self::Other`] is 616.1e's fallthrough, "any of the applicable
/// replacement and/or prevention effects may be chosen".
///
/// All five arms exist because the *ordering* is the ladder. `SelfReplacement`
/// has no producer yet (`replacement-architecture.md` §11 item 3,
/// fixture-first) and `BackFaceUp` waits on `double-faced-cards`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReplacementClass {
    /// CR 616.1a / 614.15.
    SelfReplacement,
    /// CR 616.1b — modifies under whose control an object enters.
    ControlChanging,
    /// CR 616.1c — causes an object to become a copy *as* it enters, which CR
    /// 707.5 distinguishes from entering and then becoming one.
    CopyAsEnters,
    /// CR 616.1d — causes a card to enter with its back face up.
    BackFaceUp,
    /// CR 616.1e — free choice.
    Other,
}

impl ReplacementClass {
    /// The CR 616.1 step a rewrite belongs to, read off the rewrite.
    ///
    /// Derived rather than authored. CR 616.1b and 616.1c name their classes
    /// by what the effect *does*, so a field a card could set is a field a
    /// card could forget, and a control-changing effect filed under `Other`
    /// would be chosen in the wrong order silently. `SelfReplacement` is the
    /// one class no rewrite implies — CR 614.15 is about where the effect
    /// *came from* — and it lands with the field that carries those effects
    /// (`replacement-architecture.md` §11 item 3). `BackFaceUp` waits on
    /// transform.
    pub fn from_rewrite(rewrite: &Rewrite) -> Self {
        match rewrite {
            Rewrite::EnterUnderControlOf(_) => ReplacementClass::ControlChanging,
            Rewrite::EnterAsCopy(_) => ReplacementClass::CopyAsEnters,
            // CR 616.1's ladder has no step for redirection — 616.1b is
            // about *entering* under someone's control, and damage does not
            // enter anything — so a redirect is a free choice like a doubler.
            Rewrite::Prevent
            | Rewrite::Instead(_)
            | Rewrite::EnterWith(_)
            | Rewrite::EnterAfterMoving(_)
            | Rewrite::Retarget(_)
            | Rewrite::Amount(_) => ReplacementClass::Other,
        }
    }
}

/// How many times a replacement effect can fire.
///
/// **There is no `CounterBacked`.** CR 122.1c/d make the counter removal the
/// substituted event or the CR 615.5 rider, never bookkeeping, so a use that
/// removed one would write `PermanentState.counters` from inside
/// `consume_use` — off the chokepoint. Existence is asked at gather time, which
/// is where CR 614.4 wants it asked.
///
/// **A use is spent by what an application did, not by being chosen**
/// (`replacement-architecture.md` §9, RD decision 7). CR 609.7b: "if for any
/// reason the shield prevents no damage or replaces no damage, the shield
/// isn't used up" — so `Once` is spent only when the rewrite took effect, and
/// [`Self::NextDamage`] by exactly the amount prevented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Uses {
    /// CR 614.1a static abilities, 615.10, 701.19b — every time, forever.
    Static,
    /// CR 701.19a's regeneration shield, CR 615.8's "next time [source] would
    /// deal damage" — one application, then the effect is gone.
    Once,
    /// CR 615.7 — "prevent the next N damage": the amount still to be
    /// prevented, decremented in place as damage is prevented and removed at
    /// zero.
    ///
    /// Named for the rule's own phrase because it **counts damage and never
    /// uses** — 615.7's last sentence is "such effects count only the amount of
    /// damage; the number of events or sources dealing it doesn't matter", and
    /// a first name, `DamagePoints`, could be read as either. The word "shield"
    /// is deliberately not in the name: [`ReplacementDef::affected`]'s docs
    /// reserve it for CR 122.1c's counter and CR 701.19a's regeneration, and
    /// §9's glossary says why this is a third thing.
    ///
    /// Pairs with [`AmountRewrite::PreventRemaining`] and nothing else, in both
    /// directions — the pipeline refuses either without the other, since a
    /// count of damage on an effect that prevents no damage has nothing to
    /// count down. Lives only on a registry row: a static ability and a
    /// counter are re-derived on every gather, so "spent" would have nowhere
    /// to be recorded (the same argument `consume_use` makes for `Once`).
    NextDamage(u64),
}

impl ReplacementDef {
    /// The common shape: a mandatory, unremarkable, always-on replacement.
    ///
    /// Named constructors rather than a `Default`, because `class` and
    /// `exempt_from_614_5` are the two fields where a wrong default is a rules
    /// bug rather than a style choice.
    ///
    /// `affected` is its objects (an `ObjectSet`), its players (a
    /// `PlayerSet`), or both (an [`AffectedSet`]).
    pub fn new(pattern: EventPattern, affected: impl Into<AffectedSet>, rewrite: Rewrite) -> Self {
        let class = ReplacementClass::from_rewrite(&rewrite);
        ReplacementDef {
            pattern,
            affected: affected.into(),
            by: None,
            rewrite,
            then: None,
            class,
            uses: Uses::Static,
            is_regeneration: false,
            exempt_from_614_5: false,
            optional: false,
        }
    }

    /// The kinds of proposal this def can answer from an object already in a
    /// zone: its pattern's kinds, less its own object's entry when it affects
    /// only that object. That entry is read off the object as it enters (CR
    /// 614.12, the gather's source 1a), and an object already somewhere is
    /// never the one entering (CR 400.7). So "this land enters tapped" answers
    /// nothing from where it sits, and its object is filed under no kind;
    /// Mowu's "if one or more +1/+1 counters would be put on ~" keeps
    /// `AddCounters`.
    pub fn action_kinds_in_place(&self) -> GameActionKindMask {
        let kinds = self.pattern.action_kinds();
        match self.affected.objects {
            crate::types::effects::ObjectSet::ThisObjectOnly => kinds.without(GameActionKind::EnterBattlefield),
            _ => kinds,
        }
    }

    /// Builder: apply only to an event a matching source caused
    /// ([`Self::by`]).
    ///
    /// A builder rather than a fourth argument to [`Self::new`]: most effects
    /// ask nothing about the cause, so `None` is the default and a card that
    /// asks says so.
    pub fn caused_by(mut self, by: SourceFilter) -> Self {
        self.by = Some(by);
        self
    }

    /// Builder: attach the CR 615.5 rider.
    pub fn with_then(mut self, then: Effect) -> Self {
        self.then = Some(then);
        self
    }

    /// Builder: one application, then the effect is gone (CR 701.19a).
    pub fn once(mut self) -> Self {
        self.uses = Uses::Once;
        self
    }

    /// Builder: "prevent the next `n` damage" (CR 615.7). Pairs with
    /// [`AmountRewrite::PreventRemaining`], which is where the pipeline reads
    /// the count from.
    pub fn next_damage(mut self, n: u64) -> Self {
        self.uses = Uses::NextDamage(n);
        self
    }

    /// CR 615.1a — is this a prevention effect?
    ///
    /// > 615.1a Effects that use the word "prevent" are prevention effects.
    ///
    /// **Derived, never authored**, on the CDA and CR 614.15 argument
    /// (`replacement-architecture.md` §11 items 12 and 25): the rule makes it a
    /// fact about the effect's *text*, which the def carries as its rewrite and
    /// its pattern, so a card cannot forget to set it. A `Prevent` on a
    /// destruction is regeneration, not prevention — 615.1 is about damage,
    /// and CR 701.19c treats the two differently, which is why
    /// [`Self::is_regeneration`] keeps its own authored bit.
    ///
    /// Two readers: the pairing check — a [`Uses::NextDamage`] count on an
    /// effect that prevents no damage is an authoring error — and the
    /// CR 615.12 consult, where an unpreventable event lets a prevention
    /// effect apply and prevent nothing.
    pub fn is_prevention(&self) -> bool {
        matches!(self.pattern, EventPattern::DealDamage { .. })
            && match &self.rewrite {
                Rewrite::Prevent => true,
                Rewrite::Amount(arm) => arm.prevents_damage(),
                // CR 614.9's redirection is not prevention: the damage is
                // still dealt, to something else. So CR 615.12 has nothing to
                // say to it — unpreventable damage is redirected normally.
                Rewrite::Retarget(_)
                | Rewrite::Instead(_)
                | Rewrite::EnterWith(_)
                | Rewrite::EnterAfterMoving(_)
                | Rewrite::EnterUnderControlOf(_)
                | Rewrite::EnterAsCopy(_) => false,
            }
    }

    /// Builder: mark this as a CR 701.19 regeneration shield, which CR 701.19c
    /// can withhold.
    pub fn regeneration(mut self) -> Self {
        self.is_regeneration = true;
        self
    }

    /// Builder: "you **may** ... instead" (CR 614.1a).
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }
}

/// CR 701.19a's rider, verbatim.
///
/// > ... instead remove all damage marked on it and its controller taps it. If
/// > it's an attacking or blocking creature, remove it from combat.
///
/// In that order, because the order is observable in the event log once
/// triggers land.
///
/// **Shared by both halves of CR 701.19 on purpose.** 701.19a (a resolving
/// spell or ability) and 701.19b (a static ability) differ in exactly one
/// thing — `Uses::Once` versus `Uses::Static` — and the rule states the same
/// replacement text for both. A card with static regeneration that wrote its
/// own rider would be a second copy of that text, free to drift; a card that
/// wrote *no* rider would be a bare prevention wearing regeneration's name,
/// which is the mistake this function exists to make impossible.
///
/// `EffectRecipient::Target` names the shielded permanent: a rider resolves
/// against a `ResolutionContext` whose single resolved target is the event's
/// subject.
///
/// **One instance of "target", three atoms** (CR 115.3). The rule's three
/// clauses are all about the same permanent — "remove all damage marked on
/// **it** and its controller taps **it**" — so the first atom declares the
/// instance and the other two refer back. Three declarations would be three
/// instances against a context that holds one, and the tap and the combat
/// removal would silently find nothing.
pub fn regeneration_rider() -> Effect {
    use crate::types::effects::{EffectRecipient, ObjectFilter, EffectPrimitive, ObjectOrPlayerFilter,
                                TargetCount};
    Effect::Sequence(vec![
        Effect::Instruction(
            EffectPrimitive::RemoveAllDamage,
            EffectRecipient::Target(
                ObjectOrPlayerFilter::Permanent(ObjectFilter::All),
                TargetCount::Exactly(1),
            ),
        ),
        Effect::Instruction(EffectPrimitive::Tap, EffectRecipient::SameTargetInstanceAs(0)),
        Effect::Instruction(EffectPrimitive::RemoveFromCombat, EffectRecipient::SameTargetInstanceAs(0)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::effects::{ObjectSet, PlayerSet};

    // CR 107.1a puts the direction on the card, so the two directions are two
    // answers to one question and the odd amounts are the whole test.
    #[test]
    fn rounding_is_the_cards_and_only_odd_amounts_can_tell() {
        for n in [0, 2, 4, 100] {
            assert_eq!(Rounding::Down.half(n), n / 2);
            assert_eq!(Rounding::Up.half(n), n / 2);
        }
        assert_eq!(Rounding::Down.half(1), 0);
        assert_eq!(Rounding::Up.half(1), 1);
        assert_eq!(Rounding::Down.half(5), 2);
        assert_eq!(Rounding::Up.half(5), 3);
    }

    // Ghosts of the Innocent's ruling, verbatim: "with three on the
    // battlefield, 14 damage becomes 7, then 3, then finally 1".
    #[test]
    fn three_halvings_take_fourteen_to_one() {
        let ghosts = AmountRewrite::Halve(Rounding::Down);
        assert_eq!(ghosts.apply(14), 7);
        assert_eq!(ghosts.apply(7), 3);
        assert_eq!(ghosts.apply(3), 1);
    }

    // "Half of 1 rounded down is 0. A source that would deal 1 damage won't
    // deal damage at all" — the 0 is what `never_happens` drops (CR 614.7a).
    #[test]
    fn halving_one_leaves_a_zero_for_cr_614_7a() {
        assert_eq!(AmountRewrite::Halve(Rounding::Down).apply(1), 0);
    }

    // CR 614.5's own example, as arithmetic: two doublers, not one applied
    // twice. The applied set is the pipeline's job; this is the factor.
    #[test]
    fn a_doubler_is_a_factor_and_composes() {
        let furnace = AmountRewrite::Multiplier(2);
        assert_eq!(furnace.apply(furnace.apply(2)), 8);
    }

    // Gisela prevents half rounded *up*, so the event keeps the smaller half —
    // and the prevented amount is what a rider and a shield read.
    #[test]
    fn prevent_half_reports_what_it_prevented_and_keeps_the_rest() {
        let gisela = AmountRewrite::PreventHalf(Rounding::Up);
        assert_eq!(gisela.prevented(5), 3);
        assert_eq!(gisela.apply(5), 2);
        // Dark Sphere's direction, from the other side: 5 becomes 3.
        let sphere = AmountRewrite::PreventHalf(Rounding::Down);
        assert_eq!(sphere.prevented(5), 2);
        assert_eq!(sphere.apply(5), 3);
    }

    // CR 615.1a defines a prevention effect by the word "prevent", so the
    // non-prevention arms must report 0 rather than "not applicable".
    #[test]
    fn only_the_prevention_arms_prevent_anything() {
        assert_eq!(AmountRewrite::Multiplier(2).prevented(7), 0);
        assert_eq!(AmountRewrite::Halve(Rounding::Down).prevented(7), 0);
    }

    // CR 615.10 — "prevent 1 of that damage" takes 1 from any amount that has
    // one to give, and all of a smaller one.
    #[test]
    fn prevent_up_to_takes_the_smaller_of_the_two() {
        let seraph = AmountRewrite::PreventUpTo(1);
        assert_eq!(seraph.prevented(4), 1);
        assert_eq!(seraph.apply(4), 3);
        assert_eq!(AmountRewrite::PreventUpTo(3).prevented(2), 2);
        assert_eq!(AmountRewrite::PreventUpTo(3).apply(2), 0);
    }

    // CR 615.7 — the cap is the instance's count, filled in per application.
    // Uncapped, "the remaining" is everything; capped at 3 it is `PreventUpTo(3)`,
    // and the arms that carry their own number are untouched by `capped`.
    #[test]
    fn prevent_remaining_reads_its_cap_from_the_instance() {
        assert_eq!(AmountRewrite::PreventRemaining.prevented(5), 5);
        assert_eq!(AmountRewrite::PreventRemaining.capped(3), AmountRewrite::PreventUpTo(3));
        assert_eq!(AmountRewrite::PreventRemaining.capped(3).prevented(5), 3);
        assert_eq!(AmountRewrite::PreventRemaining.capped(3).apply(5), 2);
        assert_eq!(AmountRewrite::PreventRemaining.capped(9).apply(5), 0);
        assert_eq!(AmountRewrite::Multiplier(2).capped(3), AmountRewrite::Multiplier(2));
        assert_eq!(AmountRewrite::PreventUpTo(1).capped(3), AmountRewrite::PreventUpTo(1));
    }

    // > 615.1a Effects that use the word "prevent" are prevention effects.
    //
    // **The negative half is the load-bearing one**, and it is why this is a
    // test rather than a restatement: asserting that a def written to prevent
    // damage is a prevention effect is close to tautological, since the def is
    // hand-written three lines up. *Regeneration* is the one that is not —
    // a `Prevent` that is **not** a prevention effect, because CR 615.1 is
    // about damage and regeneration's pattern is a destruction. Get that wrong
    // and CR 701.19c's "can't be regenerated" and CR 615.12's "damage can't be
    // prevented" begin answering for each other, since both consult a
    // `ReplacementKindFilter`. A doubler is the other negative: same pattern,
    // no "prevent" in its text.
    //
    // COVERS-PARTIAL: BOUNDARY-DEF-615.1a-001 — the in-set member whole, and
    // two non-members nearer the line than the atom's own. That one, a
    // triggered ability ("whenever damage is dealt … you gain that much
    // life"), is on a board in `phase_tr5d_integration_test`, which covers
    // the atom whole.
    #[test]
    fn regeneration_is_a_prevent_that_is_not_a_prevention_effect() {
        let next_three = ReplacementDef::new(
            EventPattern::DealDamage { source: None, combat: None },
            ObjectSet::NO_OBJECTS,
            Rewrite::Amount(AmountRewrite::PreventRemaining),
        )
        .next_damage(3);
        assert!(next_three.is_prevention());
        assert_eq!(next_three.uses, Uses::NextDamage(3));

        let that_damage = ReplacementDef::new(
            EventPattern::DealDamage { source: None, combat: None },
            ObjectSet::ThisObjectOnly,
            Rewrite::Prevent,
        );
        assert!(that_damage.is_prevention());
        assert!(ReplacementDef::new(
            EventPattern::DealDamage { source: None, combat: None },
            ObjectSet::ThisObjectOnly,
            Rewrite::Amount(AmountRewrite::PreventHalf(Rounding::Up)),
        )
        .is_prevention());

        let doubler = ReplacementDef::new(
            EventPattern::DealDamage { source: None, combat: None },
            ObjectSet::ThisObjectOnly,
            Rewrite::Amount(AmountRewrite::Multiplier(2)),
        );
        assert!(!doubler.is_prevention());

        let regeneration = ReplacementDef::new(
            EventPattern::Destroy { source: None },
            ObjectSet::ThisObjectOnly,
            Rewrite::Prevent,
        )
        .once()
        .regeneration();
        assert!(!regeneration.is_prevention(), "CR 615.1 is about damage");
    }

    // CR 102.1 — "opponent" is every other player, and CR 109.5 resolves "you"
    // against the effect's current controller. Gisela's two halves are these
    // two sets, and a three-player board is where they stop agreeing with a
    // two-player shortcut.
    #[test]
    fn player_sets_resolve_against_the_effects_controller() {
        let you = PlayerSet::You;
        let opponents = PlayerSet::Opponents;
        assert!(you.contains(1, 1));
        assert!(!you.contains(1, 0));
        assert!(!opponents.contains(1, 1));
        assert!(opponents.contains(1, 0));
        assert!(opponents.contains(1, 2));
        assert!(PlayerSet::Everyone.contains(1, 1));
        assert!(PlayerSet::Everyone.contains(1, 2));
        // What an effect that names no player says.
        assert!(!PlayerSet::Nobody.contains(0, 0));
        // A resolution's captured set ignores the controller entirely.
        assert!(PlayerSet::Fixed(vec![2]).contains(0, 2));
        assert!(!PlayerSet::Fixed(vec![2]).contains(0, 0));
    }

    // CR 614.1a's additive arm beside the two that already read an amount.
    // Torbran's "plus 2" prevents nothing (CR 615.1a has no "prevent" in its
    // text), replaces the amount, and saturates at the ceiling rather than
    // wrapping to zero the way `Multiplier` does.
    #[test]
    fn plus_adds_prevents_nothing_and_saturates() {
        let plus = AmountRewrite::Plus(2);
        assert_eq!(plus.apply(3), 5);
        assert_eq!(plus.apply(0), 2, "614.7a drops a 0 event before this is asked");
        assert_eq!(plus.prevented(3), 0);
        assert!(!plus.prevents_damage());
        assert_eq!(AmountRewrite::Plus(u64::MAX).apply(5), u64::MAX);

        let torbran = ReplacementDef::new(
            EventPattern::DealDamage {
                source: Some(SourcePattern::matching(ObjectFilter::ByColor(
                    crate::types::colors::Color::Red,
                ))),
                combat: None,
            },
            ObjectSet::NO_OBJECTS,
            Rewrite::Amount(AmountRewrite::Plus(2)),
        );
        assert!(!torbran.is_prevention(), "adding damage is not preventing it");
    }

    // A `SourcePattern` with neither half is what a card writes when the
    // resolution is going to fill the object in (CR 609.7a). Both halves are
    // `None` and the pattern is still `Some`, which is what tells
    // `PatternFill::ChosenDamageSource` there is a field to write into.
    #[test]
    fn a_chosen_source_pattern_starts_empty() {
        assert_eq!(
            SourcePattern::chosen(),
            SourcePattern { object: None, filter: None }
        );
        assert_eq!(
            SourcePattern::matching(ObjectFilter::All),
            SourcePattern { object: None, filter: Some(ObjectFilter::All) }
        );
    }

    // A `ReplacementDef` built by `new` from an object set names no player,
    // so it answers as if the player half did not exist.
    #[test]
    fn new_defs_name_no_player() {
        let def = ReplacementDef::new(
            EventPattern::DealDamage { source: None, combat: None },
            ObjectSet::ThisObjectOnly,
            Rewrite::Prevent,
        );
        assert_eq!(def.affected.players, PlayerSet::Nobody);
    }
}
