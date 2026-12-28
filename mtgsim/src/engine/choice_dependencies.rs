//! Which earlier choices of the same resolution each part of an effect
//! uses (CR 608.2d): "the chosen number", "it", "of a type chosen this
//! way". Each function walks one kind of node of a card's effect and says
//! what choices it uses, by the kind of value chosen and the scope of
//! answers it takes (`state::kept_choices::AnswerScope`).
//!
//! Two callers ask. The resolution asks before a step acts: a step that
//! uses a choice which was never made is a part of the effect that "won't
//! happen" (CR 608.2b), and only this walk can say so before a verb, an
//! amount or a player word meets the missing choice midway. The registry's
//! test asks of every card: a kind of choice is used only after a step
//! that makes it.
//!
//! Every match is exhaustive, so a new place a choice can be used does not
//! compile until it says what it uses. **A definition a step creates is
//! not walked here**: a granted ability, a replacement, a "can't" and a
//! delayed trigger outlast the resolution and its choices with it, so a
//! use inside one is the registry's to refuse, which it finds in the
//! definition's printed form.

use std::ops::BitOr;

use crate::state::kept_choices::AnswerScope;
use crate::types::costs::Cost;
use crate::types::effects::{
    AmountExpr, AnsweredBy, ChoiceKind, Condition, EffectRecipient, ObjectFilter, ObjectSet, PickCount, PlayerFact, Players, PlayerRef,
    EffectPrimitive, ObjectOrPlayerFilter, TargetCount, TurnOrderStart, ValueChoice,
};
use crate::types::history::{HistoryCount, ObjectFact};

/// The earlier choices one part of an effect uses, each once, in the order
/// met. The resolution checks them before the part acts (a choice never
/// made means it does nothing, CR 608.2b), and the registry's test checks
/// every card's against the choose steps before them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoiceDependencies(Vec<ChoiceDependency>);

/// One earlier choice a part of an effect uses: the kind of value chosen,
/// whether it takes the latest choice's answers or every choice's, and
/// whether it needs exactly one answer. "The chosen player" always does,
/// since it names one player; "each player chosen this way" does only
/// where a verb that takes one player acts on it ("that player may").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ChoiceDependency {
    pub(crate) kind: ChoiceKind,
    pub(crate) scope: AnswerScope,
    pub(crate) needs_exactly_one_answer: bool,
}

impl ChoiceDependencies {
    const NONE: ChoiceDependencies = ChoiceDependencies(Vec::new());

    fn on_latest_choice(kind: ChoiceKind) -> ChoiceDependencies {
        ChoiceDependencies(vec![ChoiceDependency { kind, scope: AnswerScope::LatestChoice, needs_exactly_one_answer: true }])
    }

    fn on_all_choices(kind: ChoiceKind) -> ChoiceDependencies {
        ChoiceDependencies(vec![ChoiceDependency { kind, scope: AnswerScope::AllChoices, needs_exactly_one_answer: false }])
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = ChoiceDependency> + '_ {
        self.0.iter().copied()
    }

    /// Only the dependencies that need exactly one answer, which a step
    /// that asked several players cannot give.
    pub(crate) fn those_needing_exactly_one_answer(&self) -> impl Iterator<Item = ChoiceDependency> + '_ {
        self.0.iter().copied().filter(|dependency| dependency.needs_exactly_one_answer)
    }

    /// The same dependencies, each changed to need exactly one answer: what
    /// a verb that acts on one player makes of "each player chosen this way".
    fn made_to_need_exactly_one_answer(mut self) -> ChoiceDependencies {
        self.0.iter_mut().for_each(|dependency| dependency.needs_exactly_one_answer = true);
        self
    }
}

impl BitOr for ChoiceDependencies {
    type Output = ChoiceDependencies;
    fn bitor(mut self, rhs: ChoiceDependencies) -> ChoiceDependencies {
        for dependency in rhs.0 {
            match self.0.iter_mut().find(|already| already.kind == dependency.kind && already.scope == dependency.scope) {
                Some(already) => already.needs_exactly_one_answer |= dependency.needs_exactly_one_answer,
                None => self.0.push(dependency),
            }
        }
        self
    }
}

fn all<T>(nodes: impl IntoIterator<Item = T>, reads: impl Fn(T) -> ChoiceDependencies) -> ChoiceDependencies {
    nodes.into_iter().fold(ChoiceDependencies::NONE, |so_far, node| so_far | reads(node))
}

/// The choices one instruction uses: in its verb's own words, and in what
/// it acts on. A draw and a life loss act on each player chosen this way;
/// every other player verb acts on one, and needs exactly one answer.
pub fn atom_reads(primitive: &EffectPrimitive, recipient: &EffectRecipient) -> ChoiceDependencies {
    let acted_on = match recipient {
        EffectRecipient::ChosenThisWay(ChoiceKind::Player) if !acts_on_each_player(primitive) => {
            recipient_reads(recipient).made_to_need_exactly_one_answer()
        }
        _ => recipient_reads(recipient),
    };
    primitive_reads(primitive) | acted_on
}

/// Whether the verb acts on every player it is handed ("each opponent
/// loses 1 life", "each player chosen this way draws a card"), where every
/// other player verb takes the one.
pub fn acts_on_each_player(primitive: &EffectPrimitive) -> bool {
    matches!(primitive, EffectPrimitive::DrawCards(_) | EffectPrimitive::LoseLife(_))
}

/// The choices a choose step's amounts use, which it needs before it can
/// ask: how many it chooses, and what they must add up to. What it chooses among and who chooses are
/// the step's own to find missing (a choice that chooses nothing), where an
/// amount never chosen leaves it no question to ask.
pub fn amounts_a_choice_reads(value: &ValueChoice) -> ChoiceDependencies {
    match value {
        ValueChoice::Objects { count, total, .. } => {
            count_reads(count) | total.as_ref().map_or(ChoiceDependencies::NONE, |total| amount_reads(total.is.amount()))
        }
        ValueChoice::Player { .. }
        | ValueChoice::Color
        | ValueChoice::CreatureType
        | ValueChoice::CardType(_)
        | ValueChoice::Number { .. }
        | ValueChoice::Word(_)
        | ValueChoice::PileSeparation { .. }
        | ValueChoice::Pile { .. } => ChoiceDependencies::NONE,
    }
}

pub(crate) fn recipient_reads(recipient: &EffectRecipient) -> ChoiceDependencies {
    match recipient {
        EffectRecipient::TheChosen(kind) => ChoiceDependencies::on_latest_choice(*kind),
        EffectRecipient::ChosenThisWay(kind) => ChoiceDependencies::on_all_choices(*kind),
        EffectRecipient::Target(among, count) | EffectRecipient::Choose(among, count) => selection_reads(among) | count_reads(count),
        EffectRecipient::AllOf(members) => all(members, recipient_reads),
        EffectRecipient::FilteredPermanents(among) | EffectRecipient::FilteredObjectsIn(among, _) => filter_reads(among),
        EffectRecipient::EachOf(group) => player_group_reads(group),
        EffectRecipient::ChosenBy(choice) => {
            recipient_reads(&choice.chooser)
                | all(&choice.picks, |pick| match &pick.count {
                    PickCount::Exactly(count) => filter_reads(&pick.filter) | amount_reads(count),
                    PickCount::All => filter_reads(&pick.filter),
                })
        }
        EffectRecipient::NoneNamed
        | EffectRecipient::Controller
        | EffectRecipient::ThisObject
        | EffectRecipient::Host
        | EffectRecipient::SameTargetInstanceAs(_)
        | EffectRecipient::TriggerEventObject(_)
        | EffectRecipient::TriggerEventPlayer
        | EffectRecipient::Referenced
        | EffectRecipient::AttackedBy(_)
        | EffectRecipient::DefendingPlayer(_) => ChoiceDependencies::NONE,
    }
}

/// The choices a group of players uses: with an answer filter ("each
/// opponent who chose silence"), every answer chosen this way of the
/// filter's kind.
fn player_group_reads(group: &Players) -> ChoiceDependencies {
    group.answer_filter.map_or(ChoiceDependencies::NONE, |filter| ChoiceDependencies::on_all_choices(filter.kind()))
}

fn selection_reads(among: &ObjectOrPlayerFilter) -> ChoiceDependencies {
    match among {
        ObjectOrPlayerFilter::Permanent(filter) => filter_reads(filter),
        ObjectOrPlayerFilter::Another(inner) => selection_reads(inner),
        ObjectOrPlayerFilter::Creature
        | ObjectOrPlayerFilter::Player(_)
        | ObjectOrPlayerFilter::Any
        | ObjectOrPlayerFilter::Spell
        | ObjectOrPlayerFilter::DamageSource => ChoiceDependencies::NONE,
    }
}

fn count_reads(count: &TargetCount) -> ChoiceDependencies {
    match count {
        TargetCount::UpToAmount(amount) | TargetCount::ExactAmount(amount) => amount_reads(amount),
        TargetCount::Divided(divided) => count_reads(&divided.among) | amount_reads(&divided.total),
        TargetCount::Exactly(_) | TargetCount::UpTo(_) | TargetCount::Between(..) | TargetCount::AnyNumber => ChoiceDependencies::NONE,
    }
}

fn filter_reads(filter: &ObjectFilter) -> ChoiceDependencies {
    match filter {
        ObjectFilter::TheChosen(kind) => ChoiceDependencies::on_latest_choice(*kind),
        ObjectFilter::ChosenThisWay(kind) => ChoiceDependencies::on_all_choices(*kind),
        ObjectFilter::AnsweredObject(filter) => ChoiceDependencies::on_all_choices(filter.kind()),
        ObjectFilter::WithValue { is, .. } => amount_reads(is.amount()),
        ObjectFilter::ThisTurn(fact) | ObjectFilter::ThisCombat(fact) => object_fact_reads(fact),
        ObjectFilter::ByController(whose) | ObjectFilter::ByOwner(whose) => player_ref_reads(whose),
        ObjectFilter::And(a, b) | ObjectFilter::Or(a, b) => filter_reads(a) | filter_reads(b),
        ObjectFilter::Not(inner) => filter_reads(inner),
        ObjectFilter::All
        | ObjectFilter::ByType(_)
        | ObjectFilter::BySubtype(_)
        | ObjectFilter::BySupertype(_)
        | ObjectFilter::ByColor(_)
        | ObjectFilter::WithCounters { .. }
        | ObjectFilter::Token
        | ObjectFilter::NotThisObject
        | ObjectFilter::OneOf(_) => ChoiceDependencies::NONE,
    }
}

pub(crate) fn object_set_reads(set: &ObjectSet) -> ChoiceDependencies {
    match set {
        ObjectSet::Filter { filter, .. } => filter_reads(filter),
        ObjectSet::ThisObjectOnly | ObjectSet::Host | ObjectSet::Fixed(_) => ChoiceDependencies::NONE,
    }
}

pub(crate) fn amount_reads(amount: &AmountExpr) -> ChoiceDependencies {
    match amount {
        AmountExpr::TheChosen(kind) => ChoiceDependencies::on_latest_choice(*kind),
        // "The highest number": one number, picked out of every answer.
        AmountExpr::HighestNumberChosen => ChoiceDependencies::on_all_choices(ChoiceKind::Number),
        AmountExpr::CountOfAnswers(filter) => ChoiceDependencies::on_all_choices(filter.kind()),
        AmountExpr::CountOf(over) | AmountExpr::CardTypesAmong(over) => object_set_reads(over),
        AmountExpr::Plus(inner, _) | AmountExpr::Multiply(inner, _) => amount_reads(inner),
        AmountExpr::History(_, history) => history_count_reads(history),
        AmountExpr::X
        | AmountExpr::Fixed(_)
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
        | AmountExpr::ThisObjectsPower
        | AmountExpr::ThisObjectsCounters(_)
        | AmountExpr::TriggerEventAmount
        | AmountExpr::TriggerEventPower(_)
        | AmountExpr::TriggerEventToughness(_) => ChoiceDependencies::NONE,
    }
}

pub fn player_ref_reads(player: &PlayerRef) -> ChoiceDependencies {
    match player {
        PlayerRef::NamedBy(recipient) => recipient_reads(recipient).made_to_need_exactly_one_answer(),
        PlayerRef::You
        | PlayerRef::Opponent
        | PlayerRef::Owner
        | PlayerRef::Player(_)
        | PlayerRef::DefendingPlayer(_)
        | PlayerRef::AnyDefendingPlayer
        | PlayerRef::AnyPlayer
        | PlayerRef::Named(_) => ChoiceDependencies::NONE,
    }
}

pub fn condition_reads(condition: &Condition) -> ChoiceDependencies {
    match condition {
        Condition::Player { fact, .. } | Condition::DefendingPlayer { fact, .. } => player_fact_reads(fact),
        Condition::HostMatches(among) => filter_reads(among),
        Condition::PlayerIsAmong(player, group) => player_ref_reads(player) | player_group_reads(group),
        Condition::EachPlayerChose(group, filter) => player_group_reads(group) | ChoiceDependencies::on_all_choices(filter.kind()),
        Condition::GetsMoreVotes(_) => ChoiceDependencies::on_all_choices(ChoiceKind::Word),
        Condition::AllOf(conditions) => all(conditions, condition_reads),
        Condition::Not(condition) => condition_reads(condition),
        Condition::ThisTurn(history, _)
        | Condition::LastTurn(history, _)
        | Condition::SinceYourLastTurn(history, _)
        | Condition::ThisGame(history, _) => history_count_reads(history),
        Condition::SpellWasKicked
        | Condition::ThisObjectUntapped
        | Condition::ThisObjectTapped
        | Condition::CounterCount { .. }
        | Condition::CounterCountReached { .. }
        | Condition::ResolvedThisTurn(_)
        | Condition::ModeChosen(_)
        | Condition::CostAnswer(_) => ChoiceDependencies::NONE,
    }
}

fn player_fact_reads(fact: &PlayerFact) -> ChoiceDependencies {
    match fact {
        PlayerFact::ControlsPermanent(among) | PlayerFact::CardInGraveyard(among) => filter_reads(among),
        PlayerFact::LifeAtLeast(amount) | PlayerFact::LifeAtMost(amount) => amount_reads(amount),
        PlayerFact::LibraryEmpty | PlayerFact::HandEmpty => ChoiceDependencies::NONE,
    }
}

fn object_fact_reads(fact: &ObjectFact) -> ChoiceDependencies {
    match fact {
        ObjectFact::DealtDamageTo { player, .. } => player.as_ref().map_or(ChoiceDependencies::NONE, player_ref_reads),
        ObjectFact::Attacked
        | ObjectFact::Blocked
        | ObjectFact::WasBlocked
        | ObjectFact::Entered
        | ObjectFact::WasDealtDamage
        | ObjectFact::WasDealtExcessDamage
        | ObjectFact::Died
        | ObjectFact::PutHere { .. }
        | ObjectFact::WasCast
        | ObjectFact::CameUnderControl => ChoiceDependencies::NONE,
    }
}

fn history_count_reads(history: &HistoryCount) -> ChoiceDependencies {
    history.of.as_deref().map_or(ChoiceDependencies::NONE, filter_reads)
}

fn cost_reads(cost: &Cost) -> ChoiceDependencies {
    match cost {
        Cost::Sacrifice(among, _) | Cost::Discard(among, _) | Cost::ExileFromGraveyard(among, _) => filter_reads(among),
        Cost::Mana(_)
        | Cost::AnyAmountOfMana(_)
        | Cost::PayLife(_)
        | Cost::TapSelf
        | Cost::UntapSelf
        | Cost::SacrificeSelf
        | Cost::RemoveCounters(..)
        | Cost::AddCounters(..) => ChoiceDependencies::NONE,
    }
}

fn primitive_reads(primitive: &EffectPrimitive) -> ChoiceDependencies {
    match primitive {
        // What it chooses among, and who chooses. Excluding previous choices
        // is no read: what it excludes is whatever was chosen before, which
        // may be nothing.
        EffectPrimitive::Choose { value, choosers, .. } => {
            let among = amounts_a_choice_reads(value)
                | match value {
                    ValueChoice::Objects { among, .. } | ValueChoice::PileSeparation { among, .. } => selection_reads(among),
                    // A pile is chosen among the piles the latest
                    // separation made, so it uses that choice: with no
                    // separation made, it chooses nothing (CR 608.2b).
                    // One separation for each player it asked in turn
                    // order, so no one answer.
                    ValueChoice::Pile { .. } => ChoiceDependencies(vec![ChoiceDependency {
                        kind: ChoiceKind::PileSeparation,
                        scope: AnswerScope::LatestChoice,
                        needs_exactly_one_answer: false,
                    }]),
                    ValueChoice::Player { .. }
                    | ValueChoice::Color
                    | ValueChoice::CreatureType
                    | ValueChoice::CardType(_)
                    | ValueChoice::Number { .. }
                    | ValueChoice::Word(_) => ChoiceDependencies::NONE,
                };
            let chooser = match &choosers.answered_by {
                AnsweredBy::Player(chooser) => recipient_reads(chooser),
                AnsweredBy::EachPlayerForThemselves | AnsweredBy::AtRandom => ChoiceDependencies::NONE,
            };
            let asked_in_turn_order = choosers.in_turn_order.as_ref().map_or(ChoiceDependencies::NONE, |in_turn_order| {
                let start = match &in_turn_order.starting_with {
                    TurnOrderStart::ActivePlayer => ChoiceDependencies::NONE,
                    TurnOrderStart::Named(named) => recipient_reads(named),
                };
                player_group_reads(&in_turn_order.players) | start
            });
            among | chooser | asked_in_turn_order
        }
        // "Those numbers": every answer chosen this way.
        EffectPrimitive::RevealChoices(kind) => ChoiceDependencies::on_all_choices(*kind),
        EffectPrimitive::Pay { others, .. } => all(others, cost_reads),
        // "Add that much {R}": each color's amount.
        EffectPrimitive::ProduceMana(output) => all(&output.mana, |(_, amount)| amount_reads(amount)),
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
        | EffectPrimitive::CreateTokens(_, amount)
        | EffectPrimitive::DealDamage { amount, .. } => amount_reads(amount),
        EffectPrimitive::AddCounters { amount, put_by, .. } | EffectPrimitive::GetCounters { amount, put_by, .. } => amount_reads(amount) | player_ref_reads(put_by),
        EffectPrimitive::SetPowerToughness(power, toughness, _) | EffectPrimitive::ModifyPowerToughness(power, toughness, _) => {
            amount_reads(power) | amount_reads(toughness)
        }
        EffectPrimitive::GainControl { new_controller, .. } => player_ref_reads(new_controller),
        // "Until that enchantment leaves": the object it names beside the
        // one it exiles. The event it waits for is a definition of its own.
        EffectPrimitive::ExileUntil { refers_to, .. } => refers_to.as_ref().map_or(ChoiceDependencies::NONE, recipient_reads),
        // A definition it creates outlasts the resolution (the module's
        // note); the rest name nothing chosen in their own words.
        EffectPrimitive::GrantAbility(..)
        | EffectPrimitive::CreateReplacement(..)
        | EffectPrimitive::Restrict(..)
        | EffectPrimitive::Copy { .. }
        | EffectPrimitive::CreateDelayedTrigger(_)
        | EffectPrimitive::Destroy { .. }
        | EffectPrimitive::Exile
        | EffectPrimitive::Sacrifice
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
        | EffectPrimitive::CounterSpellOrAbility
        | EffectPrimitive::Attach
        | EffectPrimitive::Fight
        | EffectPrimitive::SwitchPowerToughness(_)
        | EffectPrimitive::GrantFlagKeyword(..)
        | EffectPrimitive::LoseFlagKeyword(..)
        | EffectPrimitive::LoseAbility(..)
        | EffectPrimitive::LoseAllAbilities(_)
        | EffectPrimitive::ChangeColor(..)
        | EffectPrimitive::ChangeType(..) => ChoiceDependencies::NONE,
    }
}
