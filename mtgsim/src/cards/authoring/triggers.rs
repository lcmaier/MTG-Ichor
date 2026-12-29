//! CR 603's authoring words.
//!
//! **The cause-and-owner builder is deliberately absent.**
//! `.caused_by(Sacrificed)` and `.owned_by(Opponent)` are one method each on
//! [`CountableEvent`] and they wait for the first card that prints one beside
//! another cause, and none does yet.
//! Cornered Crook's "when you do" is a sacrifice and nothing else, which is
//! [`is_sacrificed`]'s one word. Until then a card that asks writes the arm out —
//! which is what the one fixture that asks (a discard, `cause:
//! Some(Discarded)`) already does, and reads correctly, because its fields
//! are `Some`.

use super::recipients::{creature, other_than_this, planeswalker, that_player};
use crate::types::costs::Cost;
use crate::objects::card_data::{AbilityDef, AbilityText, AbilityType};
use crate::state::game_state::StepType;
use crate::types::effects::{ObjectAntecedent, Condition, CounterKind, Effect, EffectRecipient, ObjectFilter, PlayerRef, EffectPrimitive, ReturnUnder, TokenDefinition};
use crate::types::history::CountIs;
use crate::types::replacement::EntryCounters;
use crate::types::triggers::{
    AttackOccurrence, BlockOccurrence, DamageRecipient, DefenderFilter, DelayedDuration, DelayedTriggerTemplate, DelayedTurn, EventRole, Multiplicity,
    ObjectOrPlayerSubject, ReflexiveForm, TargetedBy, TriggerCondition, TriggerDef, TriggerEvent, TriggerSubject,
};
use crate::types::zones::{Zone, ZoneChangeAct, ZoneChangePattern, ZoneSet};

/// `ability`, functioning only in `zones` (CR 113.6b).
///
/// Bridge from Below's "if this card is in your graveyard" is printed as its
/// intervening "if", which the dispatch and the resolution ask beside the
/// def's own (CR 603.4).
pub fn functioning_in(zones: ZoneSet, mut ability: AbilityDef) -> AbilityDef {
    ability.effect = Effect::FunctionsIn(zones, Box::new(ability.effect));
    ability
}

/// A triggered ability: no cost, the def as its effect.
pub fn triggered_ability(rules_text: impl Into<AbilityText>, def: TriggerDef) -> AbilityDef {
    AbilityDef::new(AbilityType::Triggered, rules_text, Effect::Triggered(std::sync::Arc::new(def)))
}

/// "Whenever [event], [effect]" with no "if" and no limit.
///
/// A card with an intervening "if" (CR 603.4) or a once-each-turn gate (603.2h)
/// writes the [`TriggerDef`] out, because those two fields are the whole of it.
pub fn whenever(event: impl Into<TriggerEvent>, effect: Effect) -> TriggerDef {
    TriggerDef {
        condition: TriggerCondition::Event(event.into()),
        intervening_if: None,
        limit: None,
        effect,
    }
}

/// "When [state], [effect]": a state trigger (CR 603.8) with no intervening
/// "if" (CR 603.4) and no limit. A card that prints either writes the
/// [`TriggerDef`] out, as for [`whenever`].
pub fn when_state(condition: Condition, effect: Effect) -> TriggerDef {
    TriggerDef { condition: TriggerCondition::State(condition), intervening_if: None, limit: None, effect }
}

/// "Another [filter]": the filter beside `NotThisObject`, which the
/// matcher reads as other than the ability's own source. In a targeting
/// filter it is "another target creature", other than the same object.
pub fn another(filter: ObjectFilter) -> ObjectFilter {
    filter.and(other_than_this())
}

/// So a card writes `dies(a_creature())` where the arm wants a subject.
/// Nothing in the engine converts one — this is the authoring surface's
/// sugar and lives with it, and rustdoc still lists the impl on
/// [`TriggerSubject`] for a reader who starts at the type.
impl From<ObjectFilter> for TriggerSubject {
    fn from(filter: ObjectFilter) -> Self {
        TriggerSubject::Filter(filter)
    }
}

/// Whose step, phase, draw or shuffle a card means — the word for the
/// `Option`s on a [`TriggerEvent`] where `None` is a *distributive* reading
/// rather than an unasked question.
///
/// "At the beginning of each upkeep" is `whose: None` at the type, and a card
/// that spells it `None` tells the next reader "nobody's upkeep". Everywhere
/// else `None` does mean the arm does not ask, and a card says that by not
/// calling a constructor that sets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whose {
    /// "Each upkeep" — every player's, whoever's turn it is.
    Each,
    /// "Your upkeep" — the ability's controller's.
    Yours,
    /// "Each opponent's upkeep".
    AnOpponents,
}

impl Whose {
    /// The type-level spelling the matcher reads (`dispatch::player_ref_is`).
    fn player_ref(self) -> Option<PlayerRef> {
        match self {
            Whose::Each => None,
            Whose::Yours => Some(PlayerRef::You),
            Whose::AnOpponents => Some(PlayerRef::Opponent),
        }
    }
}

/// A counter arm, one trigger per counter until told otherwise: "whenever a
/// +1/+1 counter is put on this creature" triggers once for each (Fathom
/// Mage's ninth ruling).
///
/// Built by [`counters_put_on`] and [`counters_removed_from`] only, so the
/// three readings of how many triggers an event makes are its methods' and no
/// other arm's.
pub struct CounterEvent {
    direction: CounterDirection,
    subject: ObjectOrPlayerSubject,
    counter_type: Option<CounterKind>,
    by: Option<PlayerRef>,
}

/// Which of the two counter records a [`CounterEvent`] reads.
enum CounterDirection {
    PutOn,
    RemovedFrom,
}

impl CounterEvent {
    /// "One or more [kind] counters are put on [a creature]": once for each
    /// object the counters are on (Enduring Scalelord's second ruling).
    pub fn once_per_object(self) -> TriggerEvent {
        self.counted(Multiplicity::OncePerSubject)
    }

    /// "One or more ... on one or more [creatures]": once for the event.
    pub fn once_per_event(self) -> TriggerEvent {
        self.counted(Multiplicity::OncePerEvent)
    }

    /// "Whenever [who] put[s]" or "remove[s]": the record's player (CR
    /// 122.6a for a put).
    pub fn by(self, who: PlayerRef) -> CounterEvent {
        CounterEvent { by: Some(who), ..self }
    }

    fn counted(self, multiplicity: Multiplicity) -> TriggerEvent {
        let CounterEvent { direction, subject, counter_type, by } = self;
        match direction {
            CounterDirection::PutOn => TriggerEvent::CountersPutOn { subject, counter_type, by, multiplicity },
            CounterDirection::RemovedFrom => TriggerEvent::CountersRemovedFrom { subject, counter_type, by, multiplicity },
        }
    }
}

impl From<CounterEvent> for TriggerEvent {
    fn from(event: CounterEvent) -> Self {
        event.counted(Multiplicity::PerOccurrence)
    }
}

/// "Whenever a [kind] counter is put on [subject]"; `None` is any kind.
/// Counters it enters with are put on it too (CR 122.6).
pub fn counters_put_on(subject: impl Into<TriggerSubject>, counter_type: impl Into<Option<CounterKind>>) -> CounterEvent {
    CounterEvent {
        direction: CounterDirection::PutOn,
        subject: ObjectOrPlayerSubject::Object(subject.into()),
        counter_type: counter_type.into(),
        by: None,
    }
}

/// "Whenever a [kind] counter is removed from [subject]"; `None` is any kind.
pub fn counters_removed_from(
    subject: impl Into<TriggerSubject>,
    counter_type: impl Into<Option<CounterKind>>,
) -> CounterEvent {
    CounterEvent {
        direction: CounterDirection::RemovedFrom,
        subject: ObjectOrPlayerSubject::Object(subject.into()),
        counter_type: counter_type.into(),
        by: None,
    }
}

/// "At the beginning of [whose] [step]".
pub fn at_beginning_of(step: StepType, whose: Whose) -> TriggerEvent {
    TriggerEvent::StepBegins { step, whose: whose.player_ref() }
}

/// A trigger event whose arm carries CR 603.2c's multiplicity, and therefore
/// the only thing that can be told [`once_per_event`](Self::once_per_event).
///
/// The constructors below are its only source and every arm they build has
/// that field, so "whenever one or more permanents become tapped" — an arm
/// that has none — fails to compile, rather than panicking in a card file or
/// silently staying per-occurrence.
pub struct CountableEvent(TriggerEvent);

impl CountableEvent {
    /// CR 603.2c's "one or more": the window is the event, so the ability
    /// triggers once however many records match it.
    pub fn once_per_event(mut self) -> TriggerEvent {
        // Every arm a constructor below builds has the field.
        if let Some(multiplicity) = self.0.multiplicity_mut() {
            *multiplicity = Multiplicity::OncePerEvent;
        }
        self.0
    }
}

impl From<CountableEvent> for TriggerEvent {
    fn from(countable: CountableEvent) -> Self {
        countable.0
    }
}

/// "Whenever [subject] dies" — CR 700.4's term, "is put into a graveyard
/// from the battlefield", which in `tmnt.txt` carries no creature
/// restriction: this is the word for any permanent.
///
/// Titania, Protector of Argoth still prints the long phrase for lands, and
/// both spellings are this word.
pub fn dies(subject: impl Into<TriggerSubject>) -> CountableEvent {
    CountableEvent(TriggerEvent::ZoneChange {
        subject: subject.into(),
        change: ZoneChangePattern { from: Some(Zone::Battlefield), to: Some(Zone::Graveyard), act: None },
        by: None,
        owner: None,
        multiplicity: Multiplicity::PerOccurrence,
    })
}

/// "Whenever [subject] leaves the battlefield" — `to: None`, the CR 603.6c
/// ability. [`dies`] is its graveyard half and looks back off the same rule;
/// "from anywhere" is neither, and writes the arm out.
pub fn leaves_the_battlefield(subject: impl Into<TriggerSubject>) -> CountableEvent {
    CountableEvent(TriggerEvent::ZoneChange {
        subject: subject.into(),
        change: ZoneChangePattern { from: Some(Zone::Battlefield), to: None, act: None },
        by: None,
        owner: None,
        multiplicity: Multiplicity::PerOccurrence,
    })
}

/// "[Subject] is sacrificed" (CR 701.21a), wherever a replacement sends it:
/// the event CR 603.12's "when you do" names after "you may sacrifice …",
/// with the subject "you" controlled as it left.
pub fn is_sacrificed(subject: impl Into<TriggerSubject>) -> CountableEvent {
    CountableEvent(TriggerEvent::ZoneChange {
        subject: subject.into(),
        change: ZoneChangePattern { from: Some(Zone::Battlefield), to: None, act: Some(ZoneChangeAct::Sacrificed) },
        by: None,
        owner: None,
        multiplicity: Multiplicity::PerOccurrence,
    })
}

/// Persist (CR 702.79a): the permanent returns with a -1/-1 counter when it
/// dies without one.
///
/// "When this permanent is put into a graveyard from the battlefield, if it
/// had no -1/-1 counters on it, return it to the battlefield under its
/// owner's control with a -1/-1 counter on it."
pub fn persist() -> AbilityDef {
    triggered_ability("Persist", returns_with_a_counter_if_it_had_none(CounterKind::MinusOneMinusOne))
}

/// Undying (CR 702.93a): persist's mirror, on +1/+1 counters.
pub fn undying() -> AbilityDef {
    triggered_ability("Undying", returns_with_a_counter_if_it_had_none(CounterKind::PlusOnePlusOne))
}

/// Ward (CR 702.21a), `text` its printed words ("Ward {2}") and `costs` what
/// they say is paid.
///
/// "Whenever this permanent becomes the target of a spell or ability an
/// opponent controls, counter that spell or ability unless that player pays
/// [cost]." Once for each spell or ability however many of
/// its instances chose it, as any "becomes the target" (CR 115.9a's count is
/// not ward's).
pub fn ward(text: &'static str, costs: Vec<Cost>) -> AbilityDef {
    let counter = Effect::Instruction(EffectPrimitive::CounterSpellOrAbility, EffectRecipient::TriggerEventObject(EventRole::SpellOrAbility));
    let targeted = becomes_the_target_of(TriggerSubject::ThisObject, TargetedBy::SpellOrAbility, Some(PlayerRef::Opponent));
    triggered_ability(text, whenever(targeted, counter.unless(that_player(), costs)))
}

/// The trigger both keywords expand to, `counter` the kind each names: "When
/// this permanent is put into a graveyard from the battlefield, if it had no
/// [counter] counters on it, return it to the battlefield under its owner's
/// control with a [counter] counter on it" (CR 702.79a, 702.93a).
/// "It had" is read as the permanent left (CR 603.10a), at the trigger and
/// again at resolution (CR 603.4), and "it" is the card it became in the
/// graveyard (CR 400.7e), which comes back as a new object with one counter
/// on it (CR 122.6).
fn returns_with_a_counter_if_it_had_none(counter: CounterKind) -> TriggerDef {
    let returns = EffectPrimitive::ReturnToBattlefield {
        under: ReturnUnder::Owner,
        counters: vec![EntryCounters { counter, n: 1, by: None }],
        tapped: false,
        attacking: None,
    };
    TriggerDef {
        condition: TriggerCondition::Event(dies(TriggerSubject::ThisObject).into()),
        intervening_if: Some(Condition::CounterCount { object: ObjectAntecedent::TriggerEventObject(EventRole::Object), kind: Some(counter), count: CountIs::AtMost(0) }),
        limit: None,
        effect: Effect::Instruction(returns, EffectRecipient::TriggerEventObject(EventRole::Object)),
    }
}

/// CR 603.12's "When you do, [effect]": a reflexive trigger on `event`, the
/// action the instruction before it took.
///
/// It is made as the resolution
/// reaches it and checked then, once, against that action's records, so it
/// triggers once for each time the action did `event` (603.12a) and never on
/// a later event: it does not wait. "When [something happens] this way" is
/// the same check.
pub fn when_you_do(event: impl Into<TriggerEvent>, effect: Effect, rules_text: &'static str) -> DelayedTriggerTemplate {
    reflexive(ReflexiveForm::Does, event.into(), effect, rules_text)
}

/// CR 603.12's "When you don't, [effect]": the same check as [`when_you_do`],
/// triggering once if the action did not do `event`.
pub fn when_you_dont(event: impl Into<TriggerEvent>, effect: Effect, rules_text: &'static str) -> DelayedTriggerTemplate {
    reflexive(ReflexiveForm::Doesnt, event.into(), effect, rules_text)
}

fn reflexive(form: ReflexiveForm, event: TriggerEvent, effect: Effect, rules_text: &'static str) -> DelayedTriggerTemplate {
    DelayedTriggerTemplate {
        def: std::sync::Arc::new(whenever(event, effect)),
        duration: DelayedDuration::Reflexive(form),
        turn: DelayedTurn::NoneNamed,
        rules_text: rules_text.into(),
    }
}

/// "Whenever [whose player] create[s] a token" (CR 111.2, 701.7a), one
/// trigger per token, or "one or more tokens".
///
/// After "create [a token]",
/// "when you do" names the instruction's `definition`, which a replacement
/// that made another token instead does not match.
pub fn creates_a_token(whose: Whose, definition: Option<TokenDefinition>) -> CountableEvent {
    CountableEvent(TriggerEvent::CreatesToken {
        owner: whose.player_ref(),
        definition: definition.map(Box::new),
        multiplicity: Multiplicity::PerOccurrence,
    })
}

/// "Whenever [whose player] scr[y/ies]" (CR 701.22).
pub fn scries(whose: Whose) -> TriggerEvent {
    TriggerEvent::Scries { player: whose.player_ref() }
}

/// "Whenever [whose player] draw[s] a card" (CR 121.1): one trigger per card
/// drawn.
pub fn draws_a_card(whose: Whose) -> CountableEvent {
    CountableEvent(TriggerEvent::DrawsCard { player: whose.player_ref(), multiplicity: Multiplicity::PerOccurrence, place: None })
}

/// "Whenever damage that would be dealt to [recipient] is prevented" (CR
/// 615.13): one trigger for each prevention effect applied to that
/// recipient's damage.
pub fn damage_to_is_prevented(recipient: DamageRecipient) -> CountableEvent {
    CountableEvent(TriggerEvent::DamageIsPrevented { recipient, multiplicity: Multiplicity::PerOccurrence })
}

/// "Whenever a spell [whose player]'s cast is countered" (CR 701.6a): "a spell
/// you've cast" is `Whose::Yours`, read off who cast it (CR 603.10e).
pub fn spell_is_countered(cast_by: Whose) -> TriggerEvent {
    TriggerEvent::IsCountered { spell: None, caster: cast_by.player_ref() }
}

/// "When you lose control of [subject]" (CR 603.10d), which leaving the
/// battlefield is too (Khârn the Betrayer's first ruling).
pub fn you_lose_control_of(subject: impl Into<TriggerSubject>) -> TriggerEvent {
    TriggerEvent::ControlChanges { subject: subject.into(), from: Some(PlayerRef::You), to: None }
}

/// "Whenever an opponent gains control of [subject] from you" (CR 603.10d).
pub fn an_opponent_gains_control_of(subject: impl Into<TriggerSubject>) -> TriggerEvent {
    TriggerEvent::ControlChanges { subject: subject.into(), from: Some(PlayerRef::You), to: Some(PlayerRef::Opponent) }
}

/// "Whenever [whose player] loses the game" (CR 603.9): "a player" is
/// `Whose::Each`, "an opponent" `Whose::AnOpponents`.
pub fn loses_the_game(whose: Whose) -> TriggerEvent {
    TriggerEvent::PlayerLoses { player: whose.player_ref() }
}

/// "Whenever [whose player] shuffle[s] their library" (CR 701.24).
pub fn shuffles_their_library(whose: Whose) -> TriggerEvent {
    TriggerEvent::ShufflesLibrary { player: whose.player_ref() }
}

/// "Whenever [attachment] becomes attached to [host]" (CR 701.3a, 603.2e).
pub fn becomes_attached(attachment: impl Into<TriggerSubject>, host: impl Into<TriggerSubject>) -> TriggerEvent {
    TriggerEvent::BecomesAttached { attachment: attachment.into(), host: host.into() }
}

/// "Whenever [attachment] becomes unattached from [former host]" (CR
/// 701.3d, 603.10c).
pub fn becomes_unattached(attachment: impl Into<TriggerSubject>, former_host: impl Into<TriggerSubject>) -> TriggerEvent {
    TriggerEvent::BecomesUnattached { attachment: attachment.into(), former_host: former_host.into() }
}

/// "Whenever [subject] enters" (CR 603.6a). Which zone it came from and
/// whether it was cast are unasked.
pub fn enters(subject: impl Into<TriggerSubject>) -> CountableEvent {
    CountableEvent(TriggerEvent::EntersBattlefield {
        subject: subject.into(),
        controller: None,
        from: None,
        was_cast: None,
        multiplicity: Multiplicity::PerOccurrence,
    })
}

/// "Whenever [subject] attacks" (CR 508.3a): one trigger for each creature
/// declared as an attacker, so "whenever a creature you control attacks" is
/// also CR 508.3c's "whenever you attack with a creature".
pub fn attacks(subject: impl Into<TriggerSubject>) -> CountableEvent {
    CountableEvent(attack_event(subject.into(), None, AttackOccurrence::Attacker))
}

/// "Whenever [subject] attacks [defender]" (CR 508.3a's second sentence):
/// "whenever a creature attacks you or a planeswalker you control".
pub fn attacks_defender(subject: impl Into<TriggerSubject>, defender: DefenderFilter) -> CountableEvent {
    CountableEvent(attack_event(subject.into(), Some(defender), AttackOccurrence::Attacker))
}

/// "Whenever [subject] attacks alone" (CR 506.5): the only creature declared
/// as an attacker.
pub fn attacks_alone(subject: impl Into<TriggerSubject>) -> TriggerEvent {
    TriggerEvent::Attacks {
        attacker: subject.into(),
        defender: None,
        occurrence: AttackOccurrence::Attacker,
        alone: true,
        multiplicity: Multiplicity::PerOccurrence,
    }
}

/// "Whenever [defender] is attacked" (CR 508.3b): one trigger for each
/// player, planeswalker or battle that one or more creatures are declared
/// attacking, whose "them" are those creatures.
pub fn is_attacked(defender: DefenderFilter) -> TriggerEvent {
    attack_event(TriggerSubject::Any, Some(defender), AttackOccurrence::Defender)
}

/// "Whenever [whose player] attacks" (CR 508.3d): one trigger for a
/// declaration with one or more creatures that player controls in it, whose
/// "them" are those creatures.
pub fn player_attacks(whose: Whose) -> TriggerEvent {
    CountableEvent(attack_event(creature_controlled_by(whose), None, AttackOccurrence::Attacker)).once_per_event()
}

/// "Whenever [whose player] attacks [attacked player]" (CR 508.3e): one
/// trigger for each such player one or more creatures the first player
/// controls are declared attacking.
///
/// A planeswalker or battle attacked is not
/// the player.
pub fn player_attacks_player(whose: Whose, attacked: Whose) -> TriggerEvent {
    let defender = DefenderFilter::Player(attacked.player_ref());
    attack_event(creature_controlled_by(whose), Some(defender), AttackOccurrence::Defender)
}

/// "[A player] or a planeswalker [that player] controls", as what is
/// attacked: "whenever a creature attacks you or a planeswalker you control".
pub fn player_or_their_planeswalker(who: PlayerRef) -> DefenderFilter {
    let their_planeswalker = planeswalker().and(ObjectFilter::ByController(who.clone()));
    DefenderFilter::Or(Box::new(DefenderFilter::Player(Some(who))), Box::new(DefenderFilter::Permanent(their_planeswalker)))
}

/// "Whenever [subject] blocks" (CR 509.3a): once for each such creature
/// declared as a blocker, however many it blocks.
pub fn blocks(subject: impl Into<TriggerSubject>) -> CountableEvent {
    CountableEvent(block_event(subject.into(), TriggerSubject::Any, BlockOccurrence::Blocker))
}

/// "Whenever [subject] blocks [a creature]" (CR 509.3b): once for each
/// attacking creature it blocks.
pub fn blocks_a_creature(subject: impl Into<TriggerSubject>, blocked: impl Into<TriggerSubject>) -> CountableEvent {
    CountableEvent(block_event(subject.into(), blocked.into(), BlockOccurrence::Block))
}

/// "Whenever [subject] becomes blocked" (CR 509.3c): once for each such
/// creature blocked, however many block it.
pub fn becomes_blocked(subject: impl Into<TriggerSubject>) -> CountableEvent {
    CountableEvent(block_event(TriggerSubject::Any, subject.into(), BlockOccurrence::Blocked))
}

/// "Whenever [subject] becomes blocked by [a creature]" (CR 509.3d): once
/// for each creature blocking it.
pub fn becomes_blocked_by(subject: impl Into<TriggerSubject>, blocker: impl Into<TriggerSubject>) -> CountableEvent {
    CountableEvent(block_event(blocker.into(), subject.into(), BlockOccurrence::Block))
}

/// "Whenever [subject] attacks and isn't blocked" (CR 509.3g): once for each
/// attacking creature no creature was declared blocking, one that entered
/// attacking included.
pub fn attacks_and_isnt_blocked(subject: impl Into<TriggerSubject>) -> CountableEvent {
    CountableEvent(block_event(TriggerSubject::Any, subject.into(), BlockOccurrence::Unblocked))
}

/// "Whenever [subject] becomes the target of [by] [controlled by]" (CR
/// 115.1): once for each spell or ability. "An opponent controls" is
/// `Some(Opponent)`, any controller `None`.
pub fn becomes_the_target_of(
    subject: impl Into<TriggerSubject>,
    by: TargetedBy,
    controlled_by: Option<PlayerRef>,
) -> CountableEvent {
    CountableEvent(TriggerEvent::BecomesTarget {
        target: ObjectOrPlayerSubject::Object(subject.into()),
        by,
        controller: controlled_by,
        multiplicity: Multiplicity::PerOccurrence,
    })
}

/// "Whenever [whose player] activates an ability of [source]" (CR 602.2),
/// mana abilities included unless `mana_ability` says (CR 605.1a).
pub fn activates_an_ability_of(whose: Whose, source: impl Into<TriggerSubject>, mana_ability: Option<bool>) -> TriggerEvent {
    TriggerEvent::ActivatesAbility { player: whose.player_ref(), source: source.into(), mana_ability }
}

/// "Whenever [whose player] become[s] the target of [by] [controlled by]".
pub fn player_becomes_the_target_of(whose: Whose, by: TargetedBy, controlled_by: Option<PlayerRef>) -> CountableEvent {
    CountableEvent(TriggerEvent::BecomesTarget {
        target: ObjectOrPlayerSubject::Player(whose.player_ref()),
        by,
        controller: controlled_by,
        multiplicity: Multiplicity::PerOccurrence,
    })
}

fn block_event(blocker: TriggerSubject, attacker: TriggerSubject, occurrence: BlockOccurrence) -> TriggerEvent {
    TriggerEvent::Blocks { blocker, attacker, occurrence, count: None, alone: false, multiplicity: Multiplicity::PerOccurrence }
}

fn attack_event(attacker: TriggerSubject, defender: Option<DefenderFilter>, occurrence: AttackOccurrence) -> TriggerEvent {
    TriggerEvent::Attacks { attacker, defender, occurrence, alone: false, multiplicity: Multiplicity::PerOccurrence }
}

/// "A creature [whose player] controls"; any creature for `Whose::Each`.
fn creature_controlled_by(whose: Whose) -> TriggerSubject {
    match whose.player_ref() {
        None => TriggerSubject::Any,
        Some(player) => TriggerSubject::Filter(creature().and(ObjectFilter::ByController(player))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "One or more" sets the field the reading reads, on every arm a
    /// constructor builds, and an arm left alone reads per occurrence.
    #[test]
    fn once_per_event_is_what_the_arm_reads() {
        let this = || TriggerSubject::ThisObject;
        let countable = || {
            vec![
                dies(this()),
                leaves_the_battlefield(this()),
                is_sacrificed(this()),
                creates_a_token(Whose::Yours, None),
                draws_a_card(Whose::Yours),
                damage_to_is_prevented(DamageRecipient::Any),
                enters(this()),
                attacks(this()),
                attacks_defender(this(), DefenderFilter::Player(None)),
                blocks(this()),
                blocks_a_creature(this(), TriggerSubject::Any),
                becomes_blocked(this()),
                becomes_blocked_by(this(), TriggerSubject::Any),
                attacks_and_isnt_blocked(this()),
                becomes_the_target_of(this(), TargetedBy::SpellOrAbility, None),
                player_becomes_the_target_of(Whose::Yours, TargetedBy::SpellOrAbility, None),
            ]
        };
        for event in countable() {
            assert_eq!(TriggerEvent::from(event).multiplicity(), Multiplicity::PerOccurrence);
        }
        for event in countable() {
            let arm = event.once_per_event();
            assert_eq!(arm.multiplicity(), Multiplicity::OncePerEvent, "{arm:?}");
        }
    }
}
