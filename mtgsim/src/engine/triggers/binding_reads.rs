//! What a trigger's def reads off its entry (`triggers-architecture.md` §5.2,
//! item 163). One player's entries of one def go on the stack unasked only
//! when they agree on every fact the def reads; a fact it does not read may
//! differ.
//!
//! Each function below answers for one node of the def: the facts it reads,
//! together with its children's. Every match is exhaustive, so a new leaf does
//! not compile until it says what it reads. A leaf that carries a definition
//! of its own — a replacement, a restriction, a copy — is read as reading
//! everything, which only ever asks.

use std::ops::BitOr;

use crate::types::costs::Cost;
use crate::types::history::{HistoryCount, ObjectFact};
use crate::types::effects::{
    ObjectSet, AmountExpr, AnsweredBy, Choosers, ObjectAntecedent, Condition, Duration, Effect, EffectRecipient, ObjectFilter, PlayerFact,
    PlayerAntecedent, PlayerRef, EffectPrimitive, ObjectOrPlayerFilter, TargetCount, ValueChoice, };
use crate::types::triggers::{
    BlockOccurrence, DamageRecipient, EventRole, Multiplicity, TargetedBy, TriggerDef, TriggerEvent, TriggerLimit, TriggerSubject,
};

/// A set of the facts of an entry a def reads, each one a column the elision
/// compares, and the event roles of its event it names. Built like
/// `Channels`: a bit per fact, then a bit per [`EventRole`] it names, then a
/// bit per event role it needs exactly one object of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriggerBindingReads(u32);

impl TriggerBindingReads {
    pub const NONE: TriggerBindingReads = TriggerBindingReads(0);
    /// "That creature", "them": an object of the triggering events.
    pub const TRIGGERING_OBJECTS: TriggerBindingReads = TriggerBindingReads(1 << 0);
    /// "That player".
    pub const PLAYER: TriggerBindingReads = TriggerBindingReads(1 << 1);
    /// "That many".
    pub const AMOUNT: TriggerBindingReads = TriggerBindingReads(1 << 2);
    /// "Its power", "its toughness": an object of the triggering event, and
    /// the record its frame comes from.
    pub const CHARACTERISTICS: TriggerBindingReads = TriggerBindingReads(1 << 3);
    /// "This object": the source the entry's origin names, and as it last
    /// existed once it has left.
    pub const SOURCE: TriggerBindingReads = TriggerBindingReads(1 << 4);
    /// "This ability": its CR 603.2h gate and its CR 603.7h count.
    pub const ABILITY: TriggerBindingReads = TriggerBindingReads(1 << 5);
    /// "That card", "that token": what a delayed trigger refers to (CR
    /// 603.7c).
    pub const REFERRED: TriggerBindingReads = TriggerBindingReads(1 << 6);
    /// X: a delayed trigger's, its creator's (CR 107.3n).
    pub const X: TriggerBindingReads = TriggerBindingReads(1 << 7);
    /// Every fact, and no event role: a def that reads everything is asked
    /// whatever its event roles are, and an event role named inside a
    /// delayed trigger's or a static ability's body is that body's own.
    const EVERYTHING: TriggerBindingReads = TriggerBindingReads(0x00FF);
    /// The bit for the first event role the def names: after the eight
    /// facts, one bit per `EventRole`.
    const FIRST_EVENT_ROLE: u32 = 8;
    /// The bit for the first event role the def needs exactly one object
    /// of: after the bits for the event roles it names, one bit per `EventRole`.
    /// Counted from `EventRole::ALL`, so a new event role moves it and
    /// the two runs of bits never overlap.
    const FIRST_NEEDS_ONE: u32 = Self::FIRST_EVENT_ROLE + EventRole::ALL.len() as u32;

    /// The def names `role` of its event.
    pub fn event_role(role: EventRole) -> TriggerBindingReads {
        TriggerBindingReads(1 << (Self::FIRST_EVENT_ROLE + role as u32))
    }

    /// The def needs exactly one object in `role`'s part, and names
    /// it: "its power", "if it had", "the player it's attacking". "Them"
    /// takes every object in the part, and needs none in particular.
    fn needs_one(role: EventRole) -> TriggerBindingReads {
        TriggerBindingReads::event_role(role) | TriggerBindingReads(1 << (Self::FIRST_NEEDS_ONE + role as u32))
    }

    /// Each event role of its event the def names, which every arm of its
    /// condition must have (`TriggerEvent::event_roles`).
    pub fn event_roles(self) -> impl Iterator<Item = EventRole> {
        EventRole::ALL.into_iter().filter(move |&p| self.contains(TriggerBindingReads::event_role(p)))
    }

    /// Each event role the def needs exactly one object of, which no arm of
    /// its condition may have several of (`TriggerEvent::may_have_several`).
    pub fn event_roles_needing_one(self) -> impl Iterator<Item = EventRole> {
        EventRole::ALL.into_iter().filter(move |&p| self.contains(TriggerBindingReads::needs_one(p)))
    }

    pub fn contains(self, fact: TriggerBindingReads) -> bool {
        self.0 & fact.0 == fact.0
    }
}

// The facts and both runs of event-role bits fit the word: a new fact or
// event role past it fails to compile, where an event role's shift would
// otherwise wrap onto a fact's bit in a release build.
const _: () = assert!(TriggerBindingReads::FIRST_NEEDS_ONE + EventRole::ALL.len() as u32 <= u32::BITS);

impl BitOr for TriggerBindingReads {
    type Output = TriggerBindingReads;
    fn bitor(self, rhs: TriggerBindingReads) -> TriggerBindingReads {
        TriggerBindingReads(self.0 | rhs.0)
    }
}

impl TriggerDef {
    /// Every fact of its entry this def reads: its effect's, its intervening
    /// "if"'s, and CR 603.2h's gate's.
    pub fn trigger_binding_reads(&self) -> TriggerBindingReads {
        let gate = match self.limit {
            Some(TriggerLimit::DoThisOnlyOnceEachTurn) => TriggerBindingReads::ABILITY,
            Some(TriggerLimit::TriggersOnlyOnceEachTurn | TriggerLimit::FirstTimeEachTurn) | None => TriggerBindingReads::NONE,
        };
        effect_reads(&self.effect) | self.intervening_if.as_ref().map_or(TriggerBindingReads::NONE, condition_reads) | gate
    }

    /// Each event role the def names that some arm of its condition does not
    /// have (`TriggerEvent::event_roles`), or needs exactly one object of
    /// where an arm may have several (`TriggerEvent::may_have_several`): an
    /// instruction that could only ever find nothing there, which is a card
    /// written wrong. Empty for every registered card (`cards::registry`'s
    /// test).
    pub fn event_roles_its_arms_lack(&self) -> Vec<EventRole> {
        let arms = self.condition.events();
        let reads = self.trigger_binding_reads();
        let mut lacking: Vec<EventRole> =
            reads.event_roles().filter(|p| arms.iter().any(|arm| !arm.event_roles().contains(p))).collect();
        for several in reads.event_roles_needing_one().filter(|&p| arms.iter().any(|arm| arm.may_have_several(p))) {
            if !lacking.contains(&several) {
                lacking.push(several);
            }
        }
        lacking
    }

    /// The readings of its event the def asks of an arm that cannot give
    /// them: once per subject on an arm that cannot be read that way; a
    /// referred object (CR 603.7c) in a field its arm remembers none for; CR
    /// 122.7's threshold on a trigger that is not a counter put read once per
    /// subject, whose records alone keep the counts it compares; a block arm
    /// whose fields no CR 509.3 reading combines; and a side of a block named
    /// by event role where the arm fixes that side to the ability's own
    /// source, which on a second arm of "blocks or becomes blocked by" is
    /// the source itself and not "that creature". Empty for every registered
    /// card (`cards::registry`'s test).
    pub fn readings_its_arms_cannot_give(&self) -> Vec<&'static str> {
        let arms = self.condition.events();
        let mut wrong = Vec::new();
        if arms.iter().any(|arm| arm.multiplicity() == Multiplicity::OncePerSubject && !arm.supports_once_per_subject()) {
            wrong.push("once per subject, on an arm that cannot be read that way");
        }
        // The creating resolution remembers what an arm's subject refers to
        // (CR 603.7c) and nothing else; named anywhere else, the referred
        // set is empty and the trigger never triggers.
        if arms.iter().any(|arm| arm.names_referred_object() && !arm.watches_referred()) {
            wrong.push("a referred object, named where its arm remembers none (CR 603.7c)");
        }
        // CR 120.10's excess is the event's, which a permanent's records sum
        // to, and a player is dealt none.
        for arm in arms {
            let TriggerEvent::DamageDealt { excess: true, recipient, multiplicity, .. } = arm else { continue };
            if *multiplicity == Multiplicity::PerOccurrence {
                wrong.push("excess damage, read per record rather than once per permanent");
            }
            if matches!(recipient, DamageRecipient::Player(_)) {
                wrong.push("excess damage, dealt to a player");
            }
        }
        let puts_once_per_subject =
            |arm: &TriggerEvent| matches!(arm, TriggerEvent::CountersPutOn { multiplicity: Multiplicity::OncePerSubject, .. });
        if self.intervening_if.as_ref().is_some_and(reads_a_counter_threshold) && !arms.iter().all(puts_once_per_subject) {
            wrong.push("CR 122.7's threshold, on a trigger that is not a counter put read once per subject");
        }
        // "For the first time each turn" asks a record's place in its turn,
        // which a cast, a draw, a gain and a loss have, or the turn's
        // targeting rows, which keep no spell's characteristics.
        if self.limit == Some(TriggerLimit::FirstTimeEachTurn) && !arms.iter().all(can_tell_a_first_time_each_turn) {
            wrong.push("for the first time each turn, on an arm whose record has no place in its turn");
        }
        let named = self.trigger_binding_reads();
        for arm in arms {
            let TriggerEvent::Blocks { blocker, attacker, occurrence, count, alone, .. } = arm else { continue };
            match occurrence {
                BlockOccurrence::Unblocked if *blocker != TriggerSubject::Any || count.is_some() || *alone => {
                    wrong.push("an unblocked creature's trigger that asks about a blocker")
                }
                BlockOccurrence::Block if count.is_some() => wrong.push("CR 509.3e's count, on a trigger once per block"),
                _ => {}
            }
            // An arm whose blocker (or attacker) is this creature names that side
            // "this creature". Named by event role instead, it is the other
            // creature on the other arm of "blocks or becomes blocked by", so
            // Cockatrice's "destroy that creature" written as the attacker
            // would destroy Cockatrice itself.
            let names_by_role = |role| named.contains(TriggerBindingReads::event_role(role));
            let own_side_by_role = (*blocker == TriggerSubject::ThisObject && names_by_role(EventRole::Blocker))
                || (*attacker == TriggerSubject::ThisObject && names_by_role(EventRole::Attacker));
            if own_side_by_role {
                wrong.push("its own side of a block, named by event role rather than as this object");
            }
            let other = named.contains(TriggerBindingReads::event_role(EventRole::OtherCombatant));
            if other && arm.role_as_recorded(EventRole::OtherCombatant) == EventRole::OtherCombatant {
                wrong.push("the other creature in a block, on a block arm with no side of its own");
            }
        }
        wrong
    }
}

/// Whether the engine can answer "for the first time each turn" on this arm,
/// which the registry refuses where it cannot. A cast, a draw, a life gain
/// or a life loss carries its place in the turn on its record. A targeting
/// is answered by the turn's targeting rows, which keep the target, who
/// targeted it and whether a spell or an ability did, but no spell's
/// characteristics: "the first time each turn it becomes the target of an
/// Aura spell" has no row to ask, so it is refused until rows keep them.
fn can_tell_a_first_time_each_turn(arm: &TriggerEvent) -> bool {
    match arm {
        TriggerEvent::BecomesTarget { by, .. } => !matches!(by, TargetedBy::Spell(Some(_))),
        _ => arm.placed_fact().is_some(),
    }
}

/// Whether `condition` asks CR 122.7's threshold of the triggering event.
fn reads_a_counter_threshold(condition: &Condition) -> bool {
    match condition {
        Condition::CounterCountReached { .. } => true,
        Condition::AllOf(conditions) => conditions.iter().any(reads_a_counter_threshold),
        Condition::Not(condition) => reads_a_counter_threshold(condition),
        _ => false,
    }
}

fn effect_reads(e: &Effect) -> TriggerBindingReads {
    match e {
        Effect::Instruction(verb, recipient_of) => primitive_reads(verb) | recipient_reads(recipient_of),
        Effect::Sequence(effects) => effects.iter().fold(TriggerBindingReads::NONE, |reads, e| reads | effect_reads(e)),
        Effect::Conditional(test, inner) => condition_reads(test) | effect_reads(inner),
        Effect::Optional { chooser, effect: inner } => player_ref_reads(chooser) | effect_reads(inner),
        Effect::Remember(inner) => effect_reads(inner),
        Effect::ForEach(over, inner) => object_set_reads(over) | effect_reads(inner),
        Effect::Repeat(times, inner) => amount_reads(times) | effect_reads(inner),
        // CR 603.3c's modes are chosen at placement, so a modal def is never
        // elided, and each mode's event roles are the def's. The other four
        // are static abilities' bodies.
        Effect::Modal(node) => node.modes.iter().fold(TriggerBindingReads::EVERYTHING, |reads, mode| reads | effect_reads(&mode.effect)),
        Effect::Replacement(_)
        | Effect::Restriction(_)
        | Effect::CostModification(_)
        | Effect::TriggerMultiplier(_)
        | Effect::Triggered(_)
        | Effect::FunctionsIn(..) => TriggerBindingReads::EVERYTHING,
    }
}

fn count_reads(count: &TargetCount) -> TriggerBindingReads {
    match count {
        TargetCount::UpToAmount(amount) | TargetCount::ExactAmount(amount) => amount_reads(amount),
        TargetCount::Exactly(_) | TargetCount::UpTo(_) | TargetCount::Between(..) | TargetCount::AnyNumber => TriggerBindingReads::NONE,
        TargetCount::Divided(divided) => count_reads(&divided.among) | amount_reads(&divided.total),
    }
}

fn recipient_reads(r: &EffectRecipient) -> TriggerBindingReads {
    match r {
        // An instance is never elided, and "you" is one player across the
        // entries the elision compares.
        EffectRecipient::NoneNamed
        | EffectRecipient::Controller
        | EffectRecipient::SameTargetInstanceAs(_)
        | EffectRecipient::EachOf(_)
        | EffectRecipient::TheChosen(_)
        | EffectRecipient::ChosenThisWay(_) => TriggerBindingReads::NONE,
        // How many targets, where the text defines it: "where X is the number
        // of cards looked at while scrying this way".
        EffectRecipient::Target(_, count) => count_reads(count),
        EffectRecipient::ThisObject | EffectRecipient::Host => TriggerBindingReads::SOURCE,
        EffectRecipient::TriggerEventObject(p) => TriggerBindingReads::TRIGGERING_OBJECTS | TriggerBindingReads::event_role(*p),
        EffectRecipient::TriggerEventPlayer => TriggerBindingReads::PLAYER,
        EffectRecipient::AttackedBy(creature) | EffectRecipient::DefendingPlayer(creature) => creature_reads(*creature),
        EffectRecipient::Referenced => TriggerBindingReads::REFERRED,
        EffectRecipient::AllOf(members) => members.iter().fold(TriggerBindingReads::NONE, |reads, member| reads | recipient_reads(member)),
        EffectRecipient::FilteredPermanents(among) | EffectRecipient::FilteredObjectsIn(among, _) => filter_reads(among),
        // An edict's choice: the choosers and the count as a choose step's
        // are read, and the permanents it is among.
        EffectRecipient::Choose { choice, choosers } => {
            let among = match choice.as_ref() {
                ValueChoice::Objects { among: ObjectOrPlayerFilter::Permanent(among), .. } => filter_reads(among),
                _ => TriggerBindingReads::NONE,
            };
            choice_and_choosers_reads(choice, choosers) | among
        }
    }
}

/// Who makes a choice, a choose step's or an instruction's own, and how many
/// objects where the text defines it.
fn choice_and_choosers_reads(value: &ValueChoice, choosers: &Choosers) -> TriggerBindingReads {
    // The players asked in turn order are a group, one set of players
    // across the entries the elision compares, as `EachOf` is; the player
    // it starts with is read as a chooser is.
    let answering = match &choosers.answered_by {
        AnsweredBy::Player(chooser) => recipient_reads(chooser),
        AnsweredBy::EachPlayerForThemselves | AnsweredBy::AtRandom => TriggerBindingReads::NONE,
    };
    let start = choosers
        .in_turn_order
        .as_ref()
        .map_or(TriggerBindingReads::NONE, |in_turn_order| player_ref_reads(&in_turn_order.starting_with));
    let chooser = answering | start;
    match value {
        ValueChoice::Objects { count, total, .. } => {
            let total = total.as_ref().map_or(TriggerBindingReads::NONE, |total| amount_reads(total.is.amount()));
            chooser | count_reads(count) | total
        }
        _ => chooser,
    }
}

/// A creature the def names by `ObjectAntecedent` and reads a fact of as it
/// is now: its attack.
fn creature_reads(creature: ObjectAntecedent) -> TriggerBindingReads {
    match creature {
        ObjectAntecedent::ThisObject => TriggerBindingReads::SOURCE,
        ObjectAntecedent::TriggerEventObject(p) => TriggerBindingReads::TRIGGERING_OBJECTS | TriggerBindingReads::needs_one(p),
        ObjectAntecedent::PaidWith(_) => TriggerBindingReads::NONE,
    }
}

fn amount_reads(a: &AmountExpr) -> TriggerBindingReads {
    match a {
        AmountExpr::X => TriggerBindingReads::X,
        AmountExpr::Fixed(_)
        | AmountExpr::AffectedManaValue
        | AmountExpr::TargetPower
        | AmountExpr::TargetToughness
        | AmountExpr::DamageDealtThisWay
        | AmountExpr::ExcessDamageDealtThisWay
        | AmountExpr::DiscardedThisWay
        | AmountExpr::ReplacedAmount
        | AmountExpr::UnspentMana(_)
        | AmountExpr::DamagePrevented
        | AmountExpr::StartingLifeTotal
        | AmountExpr::ValueOf(..)
        | AmountExpr::TheChosen(_)
        | AmountExpr::HighestNumberChosen
        | AmountExpr::CountOfAnswers(_) => TriggerBindingReads::NONE,
        AmountExpr::CountOf(over) | AmountExpr::CardTypesAmong(over) => object_set_reads(over),
        AmountExpr::Plus(inner, _) | AmountExpr::Multiply(inner, _) => amount_reads(inner),
        AmountExpr::History(_, history) => history_count_reads(history),
        AmountExpr::ThisObjectsPower | AmountExpr::ThisObjectsCounters(_) => TriggerBindingReads::SOURCE,
        AmountExpr::TriggerEventAmount => TriggerBindingReads::AMOUNT,
        AmountExpr::TriggerEventPower(p) | AmountExpr::TriggerEventToughness(p) => {
            TriggerBindingReads::CHARACTERISTICS | TriggerBindingReads::needs_one(*p)
        }
    }
}

/// A set's filter reads what its leaves read; "this object" and its host are
/// the source.
fn object_set_reads(set: &ObjectSet) -> TriggerBindingReads {
    match set {
        ObjectSet::Filter { filter, .. } => filter_reads(filter),
        ObjectSet::ThisObjectOnly | ObjectSet::Host => TriggerBindingReads::SOURCE,
        ObjectSet::Fixed(_) => TriggerBindingReads::NONE,
    }
}

fn player_ref_reads(p: &PlayerRef) -> TriggerBindingReads {
    match p {
        // A choice's own player is found as the choose step runs, never off
        // the trigger's entry.
        PlayerRef::You
        | PlayerRef::Opponent
        | PlayerRef::Player(_)
        | PlayerRef::ActivePlayer
        | PlayerRef::AnyDefendingPlayer
        | PlayerRef::AnyPlayer
        | PlayerRef::Named(PlayerAntecedent::ChoosingFor) => TriggerBindingReads::NONE,
        PlayerRef::Owner => TriggerBindingReads::SOURCE,
        PlayerRef::DefendingPlayer(creature) => creature_reads(*creature),
        PlayerRef::NamedBy(recipient) | PlayerRef::ControllerOf(recipient) => recipient_reads(recipient),
    }
}

/// A cost paid as the effect resolves: its source for "this" and for "another"
/// in a sacrifice's filter, and what that filter reads.
fn cost_reads(cost: &Cost) -> TriggerBindingReads {
    match cost {
        Cost::Mana(_) | Cost::AnyAmountOfMana(_) | Cost::PayLife(_) => TriggerBindingReads::NONE,
        Cost::TapSelf | Cost::UntapSelf | Cost::SacrificeSelf | Cost::RemoveCounters(..) | Cost::AddCounters(..) => {
            TriggerBindingReads::SOURCE
        }
        Cost::Sacrifice(among, _) | Cost::Discard(among, _) | Cost::ExileFromGraveyard(among, _) => {
            TriggerBindingReads::SOURCE | filter_reads(among)
        }
    }
}

fn filter_reads(f: &ObjectFilter) -> TriggerBindingReads {
    match f {
        ObjectFilter::All
        | ObjectFilter::ByType(_)
        | ObjectFilter::BySubtype(_)
        | ObjectFilter::BySupertype(_)
        | ObjectFilter::ByColor(_)
        | ObjectFilter::WithCounters { .. }
        | ObjectFilter::Token
        | ObjectFilter::TheChosen(_)
        | ObjectFilter::ChosenThisWay(_)
        | ObjectFilter::AnsweredObject(_)
        | ObjectFilter::OneOf(_) => TriggerBindingReads::NONE,
        ObjectFilter::WithValue { is, .. } => amount_reads(is.amount()),
        ObjectFilter::ThisTurn(fact) | ObjectFilter::ThisCombat(fact) => object_fact_reads(fact),
        ObjectFilter::ByController(whose) | ObjectFilter::ByOwner(whose) => player_ref_reads(whose),
        ObjectFilter::NotThisObject => TriggerBindingReads::SOURCE,
        ObjectFilter::And(a, b) | ObjectFilter::Or(a, b) => filter_reads(a) | filter_reads(b),
        ObjectFilter::Not(inner) => filter_reads(inner),
    }
}

fn condition_reads(c: &Condition) -> TriggerBindingReads {
    match c {
        Condition::Player { fact, .. } => player_fact_reads(fact),
        Condition::DefendingPlayer { attacker, fact } => creature_reads(*attacker) | player_fact_reads(fact),
        Condition::SpellWasKicked
        | Condition::ThisObjectUntapped
        | Condition::ThisObjectTapped
        | Condition::CounterCount { object: ObjectAntecedent::ThisObject, .. } => TriggerBindingReads::SOURCE,
        Condition::HostMatches(among) => TriggerBindingReads::SOURCE | filter_reads(among),
        // "It had": the object, as the record it left with framed it.
        Condition::CounterCount { object: ObjectAntecedent::TriggerEventObject(p), .. } => {
            TriggerBindingReads::CHARACTERISTICS | TriggerBindingReads::needs_one(*p)
        }
        Condition::CounterCount { object: ObjectAntecedent::PaidWith(_), .. } => TriggerBindingReads::NONE,
        Condition::AllOf(conditions) => conditions.iter().fold(TriggerBindingReads::NONE, |reads, condition| reads | condition_reads(condition)),
        Condition::Not(condition) => condition_reads(condition),
        Condition::ResolvedThisTurn(_) => TriggerBindingReads::ABILITY,
        // The counts its records left, as "that many" reads their counters.
        Condition::CounterCountReached { .. } => TriggerBindingReads::AMOUNT,
        Condition::History(_, history, _) => history_count_reads(history),
        // A mode makes the def modal, which reads everything; the walk's
        // answer is one player's, the same for each entry.
        Condition::ModeChosen(_) | Condition::CostAnswer(_) => TriggerBindingReads::NONE,
        // A resolution's choices, the same for each entry.
        Condition::PlayerIsAmong(..) | Condition::EachPlayerChose(..) | Condition::GetsMoreVotes(_) => TriggerBindingReads::NONE,
    }
}

fn object_fact_reads(f: &ObjectFact) -> TriggerBindingReads {
    match f {
        ObjectFact::Attacked
        | ObjectFact::Blocked
        | ObjectFact::WasBlocked
        | ObjectFact::Entered
        | ObjectFact::WasDealtDamage
        | ObjectFact::WasDealtExcessDamage
        | ObjectFact::Died
        | ObjectFact::PutHere { .. }
        | ObjectFact::WasCast
        | ObjectFact::CameUnderControl => {
            TriggerBindingReads::NONE
        }
        ObjectFact::DealtDamageTo { player, .. } => player.as_ref().map_or(TriggerBindingReads::NONE, player_ref_reads),
    }
}

/// What a history count's filter reads; its rows are one player's, the same
/// for each entry.
fn history_count_reads(history: &HistoryCount) -> TriggerBindingReads {
    history.of.as_deref().map_or(TriggerBindingReads::NONE, filter_reads)
}

fn player_fact_reads(f: &PlayerFact) -> TriggerBindingReads {
    match f {
        PlayerFact::ControlsPermanent(among) | PlayerFact::CardInGraveyard(among) => filter_reads(among),
        PlayerFact::LifeAtLeast(amount) | PlayerFact::LifeAtMost(amount) => amount_reads(amount),
        PlayerFact::LibraryEmpty | PlayerFact::HandEmpty => TriggerBindingReads::NONE,
    }
}

fn primitive_reads(p: &EffectPrimitive) -> TriggerBindingReads {
    match p {
        // The return watches the source, and CR 610.3a/b asks whether it has
        // already left: two sources' exiles differ in whose leaving returns.
        EffectPrimitive::ExileUntil { .. } => TriggerBindingReads::SOURCE,
        EffectPrimitive::RevealChoices(_)
        | EffectPrimitive::Destroy { .. }
        | EffectPrimitive::Exile
        | EffectPrimitive::ReturnToHand
        | EffectPrimitive::ReturnToBattlefield { .. }
        | EffectPrimitive::PutOnTopOfLibrary
        | EffectPrimitive::PutOnBottomOfLibrary
        | EffectPrimitive::ShuffleIntoLibrary
        | EffectPrimitive::ShuffleLibrary
        | EffectPrimitive::LoseGame
        | EffectPrimitive::WinGame
        | EffectPrimitive::TakeExtraTurn
        | EffectPrimitive::AddPhases { .. }
        | EffectPrimitive::Regenerate
        | EffectPrimitive::RemoveFromCombat
        | EffectPrimitive::BecomeBlocked
        | EffectPrimitive::RemoveAllDamage
        | EffectPrimitive::Tap
        | EffectPrimitive::Untap
        | EffectPrimitive::CounterSpell
        | EffectPrimitive::CounterAbility
        | EffectPrimitive::CounterSpellOrAbility => TriggerBindingReads::NONE,
        EffectPrimitive::Pay { others, .. } => others.iter().fold(TriggerBindingReads::NONE, |reads, cost| reads | cost_reads(cost)),
        EffectPrimitive::Choose { value, choosers, .. } => choice_and_choosers_reads(value, choosers),
        // Who sacrifices: "that player" of the triggering event.
        EffectPrimitive::Sacrifice { sacrificed_by } => recipient_reads(sacrificed_by),
        EffectPrimitive::Mill(amount)
        | EffectPrimitive::PutTopCardsIntoHand(amount)
        | EffectPrimitive::Discard(amount, _)
        | EffectPrimitive::GainLife(amount)
        | EffectPrimitive::LoseLife(amount)
        | EffectPrimitive::SetLifeTotal(amount)
        | EffectPrimitive::DrawCards(amount)
        | EffectPrimitive::Scry(amount)
        | EffectPrimitive::Surveil(amount)
        | EffectPrimitive::RemoveCounters(_, amount)
        | EffectPrimitive::CreateTokens(_, amount) => amount_reads(amount),
        EffectPrimitive::AddCounters { amount, put_by, .. } | EffectPrimitive::GetCounters { amount, put_by, .. } => {
            amount_reads(amount) | player_ref_reads(put_by)
        }
        // The source deals the damage and makes the mana, and lifelink,
        // deathtouch, protection and a mana restriction read it.
        EffectPrimitive::DealDamage { amount, .. } => TriggerBindingReads::SOURCE | amount_reads(amount),
        EffectPrimitive::ProduceMana(_) | EffectPrimitive::Attach | EffectPrimitive::Fight => TriggerBindingReads::SOURCE,
        EffectPrimitive::SetPowerToughness(p, t, lasts) | EffectPrimitive::ModifyPowerToughness(p, t, lasts) => {
            amount_reads(p) | amount_reads(t) | duration_reads(lasts)
        }
        EffectPrimitive::SwitchPowerToughness(lasts)
        | EffectPrimitive::GrantFlagKeyword(_, lasts)
        | EffectPrimitive::LoseFlagKeyword(_, lasts)
        | EffectPrimitive::GrantAbility(_, lasts)
        | EffectPrimitive::LoseAbility(_, lasts)
        | EffectPrimitive::LoseAllAbilities(lasts)
        | EffectPrimitive::ChangeColor(_, lasts)
        | EffectPrimitive::ChangeType(_, lasts) => duration_reads(lasts),
        EffectPrimitive::GainControl { new_controller, duration } => player_ref_reads(new_controller) | duration_reads(duration),
        EffectPrimitive::CreateReplacement(..)
        | EffectPrimitive::Restrict(..)
        | EffectPrimitive::Copy { .. }
        | EffectPrimitive::CreateDelayedTrigger(_) => TriggerBindingReads::EVERYTHING,
    }
}

fn duration_reads(d: &Duration) -> TriggerBindingReads {
    match d {
        Duration::UntilEndOfTurn | Duration::UntilYourNextTurn | Duration::Indefinite => TriggerBindingReads::NONE,
        Duration::WhileThisObjectOnBattlefield
        | Duration::WhileEnchanted
        | Duration::WhileEquipped
        | Duration::WhileYouControlThisObject => TriggerBindingReads::SOURCE,
    }
}

#[cfg(test)]
mod tests {
    use super::TriggerBindingReads;
    use crate::cards::authoring::{enters, leaves_the_battlefield, whenever};
    use crate::types::card_types::CardType;
    use crate::types::effects::{Effect, EffectRecipient, ObjectFilter, EffectPrimitive, ReturnUnder};
    use crate::types::triggers::{EventRole, TriggerDef, TriggerSubject};

    /// "Whenever a creature enters, exile it until this leaves the
    /// battlefield": the exile reads the entering creature, and its return
    /// watches the source. Two entries of it from two sources must not be
    /// placed unasked, since the order decides whose leaving returns the
    /// creature (item 232).
    fn exile_that_creature_until_this_leaves() -> TriggerDef {
        whenever(
            enters(TriggerSubject::Filter(ObjectFilter::ByType(CardType::Creature))),
            Effect::Instruction(
                EffectPrimitive::ExileUntil {
                    until: Box::new(leaves_the_battlefield(TriggerSubject::ThisObject).into()),
                    refers_to: None,
                    under: ReturnUnder::Owner,
                },
                EffectRecipient::TriggerEventObject(EventRole::Object),
            ),
        )
    }

    /// CR 603.7c: the resolution creating a delayed trigger remembers the
    /// objects an arm's subject names as referred, and no other field's. An
    /// arm that names one elsewhere, "when that Aura becomes attached to a
    /// creature" written on the Aura's side, would match an empty set and
    /// never trigger, so its template is refused as it is authored.
    #[test]
    fn a_referred_object_named_where_its_arm_remembers_none_is_refused() {
        use crate::types::triggers::TriggerEvent;
        let attaches = TriggerEvent::BecomesAttached { attachment: TriggerSubject::Referenced, host: TriggerSubject::Any };
        let def = whenever(attaches, Effect::Sequence(Vec::new()));
        assert_eq!(def.readings_its_arms_cannot_give(), vec!["a referred object, named where its arm remembers none (CR 603.7c)"]);

        let on_the_host = TriggerEvent::BecomesAttached { attachment: TriggerSubject::Any, host: TriggerSubject::Referenced };
        assert!(whenever(on_the_host, Effect::Sequence(Vec::new())).readings_its_arms_cannot_give().is_empty(), "the subject is remembered");
    }

    /// "Each of up to X target creatures, where X is the number of cards
    /// looked at": two occurrences that differ in X differ in what their
    /// targets may be, so the count reads the binding's amount.
    #[test]
    fn a_count_of_targets_reads_what_its_amount_reads() {
        use crate::types::effects::{AmountExpr, CounterKind, PlayerRef, ObjectOrPlayerFilter, TargetCount};
        let up_to_x = EffectRecipient::Target(ObjectOrPlayerFilter::Creature, TargetCount::UpToAmount(AmountExpr::TriggerEventAmount));
        let counter = EffectPrimitive::AddCounters { kind: CounterKind::PlusOnePlusOne, amount: AmountExpr::Fixed(1), put_by: PlayerRef::You };
        let def = whenever(enters(TriggerSubject::ThisObject), Effect::Instruction(counter, up_to_x));
        assert!(def.trigger_binding_reads().contains(TriggerBindingReads::AMOUNT));
    }

    #[test]
    fn an_exile_until_reads_its_source() {
        let reads = exile_that_creature_until_this_leaves().trigger_binding_reads();
        assert!(reads.contains(TriggerBindingReads::TRIGGERING_OBJECTS), "the exiled creature");
        assert!(reads.contains(TriggerBindingReads::SOURCE), "the source whose leaving returns it");
    }

    /// "Whenever a creature dies, destroy the creature it dealt damage to": a
    /// dies record has no damage recipient, and the def says so.
    #[test]
    fn an_event_role_the_arm_lacks_is_named() {
        let def = whenever(
            crate::cards::authoring::dies(TriggerSubject::Any),
            Effect::Instruction(EffectPrimitive::Destroy { cant_be_regenerated: false }, EffectRecipient::TriggerEventObject(EventRole::DamageRecipient)),
        );
        assert_eq!(def.event_roles_its_arms_lack(), vec![EventRole::DamageRecipient]);
        assert!(exile_that_creature_until_this_leaves().event_roles_its_arms_lack().is_empty());
    }

    /// The control: a plain exile of the same creature reads only it.
    #[test]
    fn a_plain_exile_reads_only_its_object() {
        let def = whenever(
            enters(TriggerSubject::Filter(ObjectFilter::ByType(CardType::Creature))),
            Effect::Instruction(EffectPrimitive::Exile, EffectRecipient::TriggerEventObject(EventRole::Object)),
        );
        assert_eq!(def.trigger_binding_reads(), TriggerBindingReads::TRIGGERING_OBJECTS | TriggerBindingReads::event_role(EventRole::Object));
    }
}
