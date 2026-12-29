//! A why: the engine's answer to "why is this the way it is?", in the words
//! every client draws alike (`setup-architecture.md` §7c).
//!
//! The facts are the engine's: what the layers did to an object comes from
//! `engine::layers::explain`, the pass itself recorded, and why an option is
//! not offered comes from the checks the enumeration builds the options by.
//! What happened, and why two questions offer what they do, are read from a
//! replay's trace (`words::what_happened`). This module words them, a line at a
//! time, each line with the rule it rests on and the objects it names. A
//! client lays the lines out and links each name to that object's own why,
//! and draws no case per mechanic.

use std::collections::HashSet;

use crate::engine::combat::validation::{can_block, CombatError};
use crate::engine::costs::CannotPay;
use crate::engine::layers::types::{EffectOrigin, EffectiveCharacteristics, Layer};
use crate::engine::layers::{explain, AppliedBy, LayerStep, StepResult};
use crate::engine::replacement::{auxiliary_zone, not_auxiliary, NotAuxiliary};
use crate::state::game_state::NotAnOpponent;
use crate::events::cause::{EventCause, GeneratedBy};
use crate::events::event::{EventId, ResolutionStamp};
use crate::objects::card_data::{AbilityDef, AbilityType};
use crate::oracle::characteristics::{get_effective_abilities, is_creature, summoning_sickness_forbids};
use crate::oracle::legality::{can_attack, can_play_land};
use crate::oracle::mana_helpers::{can_activate, can_activate_its_abilities, can_cast, CannotActivate};
use crate::state::battlefield::AttackTarget;
use crate::state::game_state::GameState;
use crate::state::trace::{RecordKind, TraceRecord};
use crate::types::card_types::CardType;
use crate::types::colors::Color;
use crate::types::costs::Cost;
use crate::types::ids::{AbilityId, ObjectId, PlayerId, RowId};
use crate::types::keywords::FlagKeyword;
use crate::oracle::x_values::{LegalXValues, XStop};
use crate::types::mana::{ManaCost, ManaSymbol, ManaType};
use crate::decision::ask::most_each_mana_type_can_pay_to_generic;
use crate::types::replacement::{ReplacementClass, Rewrite};
use crate::types::zones::Zone;
use crate::decision::question::{Reask, Question, DecisionOption, ChosenPlayerRole, RejectionReason, PriorityAction};
use crate::words::display::{
    cannot_activate, cannot_cast, cannot_pay, cannot_play_land, color_name, combat_refusal, format_phase, keyword_name,
    mana_type_name, named, option_label, player_name, rejection_words, total_limit_words, type_line, Declaring,
};
use crate::words::what_happened::{cant_words, event_text, trigger_lines, what_happened, WHAT_HAPPENED};

/// What a why is about: an object, a player, or a performed event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WhyAbout {
    Object(ObjectId),
    Player(PlayerId),
    /// An event, by its place in the performed stream: the trace's `index`.
    Event(EventId),
}

/// The question open where a why is asked: whom it asks, what, and the
/// options it offers, as the seat was handed them.
#[derive(Clone, Copy, Debug)]
pub struct OpenQuestion<'a> {
    pub player: PlayerId,
    pub question: &'a Question,
    pub reask: &'a Reask,
    pub options: &'a [DecisionOption],
}

/// One answer, about one object.
#[derive(Clone, Debug, PartialEq)]
pub struct Why {
    /// What it is about, as the board names it: `Serra Angel (#24)`.
    pub title: String,
    pub sections: Vec<WhySection>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WhySection {
    pub heading: String,
    pub lines: Vec<WhyLine>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WhyLine {
    pub text: String,
    /// The CR rule the line rests on, as the CR numbers it: `613.1f`.
    pub rule: Option<&'static str>,
    /// The objects the line names, each with the label the board gives it.
    pub names: Vec<(ObjectId, String)>,
    /// 0 for a line that stands alone, 1 for one that says more about the
    /// line above it.
    pub depth: u8,
}

impl WhyLine {
    pub(crate) fn new(text: impl Into<String>) -> WhyLine {
        WhyLine { text: text.into(), rule: None, names: Vec::new(), depth: 0 }
    }

    pub(crate) fn under(text: impl Into<String>) -> WhyLine {
        WhyLine { depth: 1, ..WhyLine::new(text) }
    }

    pub(crate) fn rule(self, rule: &'static str) -> WhyLine {
        WhyLine { rule: Some(rule), ..self }
    }

    pub(crate) fn naming(self, game: &GameState, ids: &[ObjectId]) -> WhyLine {
        WhyLine { names: ids.iter().map(|&id| (id, named(game, id))).collect(), ..self }
    }
}

/// Why `about` is the way it is now: whether the open question offers it,
/// and, for an object, what the layers did to it, from what it prints to what
/// it has. What an event did is read from a trace, [`why_from_trace`]'s.
pub fn why(game: &GameState, about: WhyAbout, at: Option<&OpenQuestion>) -> Why {
    answer(game, about, at, None)
}

/// [`why`] with the trace of a game replayed to the open question, or to its
/// end: what an event did, and what the trace says at the two questions whose
/// options it explains, the choice of a replacement effect (CR 616.1) and the
/// order of triggered abilities (CR 603.3b).
pub fn why_from_trace(game: &GameState, about: WhyAbout, at: Option<&OpenQuestion>, trace: &[TraceRecord]) -> Why {
    answer(game, about, at, Some(trace))
}

/// Whether a why at a question of this kind reads the trace, so that a client
/// asks it of a replay rather than of the seat.
pub fn read_from_the_trace(question: &Question) -> bool {
    matches!(question, Question::ChooseReplacementEffectToApply { .. } | Question::OrderTriggers)
}

fn answer(game: &GameState, about: WhyAbout, at: Option<&OpenQuestion>, trace: Option<&[TraceRecord]>) -> Why {
    match about {
        WhyAbout::Object(id) => {
            let mut answer = what_the_layers_did(game, id);
            if let Some(open) = at
                && game.objects.contains_key(&id)
            {
                answer.sections.insert(0, at_this_question(game, about, open, trace));
            }
            answer
        }
        WhyAbout::Player(player) => {
            let section = match at {
                Some(open) => at_this_question(game, about, open, trace),
                None => WhySection { heading: AT_THIS_QUESTION.to_string(), lines: vec![WhyLine::new("No question is open.")] },
            };
            Why { title: player_name(player), sections: vec![section] }
        }
        WhyAbout::Event(event) => {
            let Some(trace) = trace else {
                let lines = vec![WhyLine::new("What an event did is read from the trace of a replay.")];
                return Why { title: format!("Event {}", event.0), sections: vec![WhySection { heading: WHAT_HAPPENED.to_string(), lines }] };
            };
            let mut answer = what_happened(game, event, trace);
            let replayed = match at {
                Some(open) => format!(
                    "Read from a replay to {}'s question, {}: {}",
                    player_name(open.player),
                    format_phase(game),
                    question_words(game, open)
                ),
                None => "Read from a replay of the whole game.".to_string(),
            };
            if let Some(first) = answer.sections.first_mut() {
                first.lines.insert(0, WhyLine::new(replayed));
            }
            answer
        }
    }
}

const AT_THIS_QUESTION: &str = "At this question";

/// The question, as `words::display` asks it.
fn question_words(game: &GameState, open: &OpenQuestion) -> String {
    crate::words::display::question(game, open.question, open.player)
}

/// Whether the question offers `about`, and as what; if it offers it nothing,
/// why, on each tier: never offered, by the checks the options were built by,
/// or offered and then reversed (CR 732.1).
fn at_this_question(game: &GameState, about: WhyAbout, open: &OpenQuestion, trace: Option<&[TraceRecord]>) -> WhySection {
    let asked = player_name(open.player);
    let mut lines = vec![WhyLine::new(format!("{asked}: {}", question_words(game, open)))];
    let offered: Vec<&DecisionOption> = open.options.iter().filter(|option| names(option, about)).collect();
    if !offered.is_empty() {
        lines.push(WhyLine::new(format!("Offered to {asked}:")));
        lines.extend(offered.iter().map(|option| WhyLine::under(option_label(game, option)).naming(game, &option_objects(option))));
    }
    let refused = refusals(game, about, open, trace);
    if !refused.is_empty() {
        lines.push(WhyLine::new(format!("Never offered to {asked}:")));
        lines.extend(refused);
    } else if offered.is_empty() {
        let (range, rule) = ranges_over(game, open.question, open.player);
        lines.push(WhyLine { rule, ..WhyLine::new(format!("Not among the options: the question ranges over {range}.")) });
    }
    if let Reask::Because(rejection_reason) = open.reask
        && rejection_names(rejection_reason, about)
    {
        lines.push(WhyLine::new(format!("Offered to {asked}, then reversed:")));
        let (words, rule) = rejection_words(game, rejection_reason);
        lines.push(WhyLine { rule, ..WhyLine::under(words) });
    }
    WhySection { heading: AT_THIS_QUESTION.to_string(), lines }
}

/// Does `option` name `about`?
fn names(option: &DecisionOption, about: WhyAbout) -> bool {
    match about {
        WhyAbout::Object(id) => option_objects(option).contains(&id),
        WhyAbout::Player(player) => matches!(
            option,
            DecisionOption::Player(named) | DecisionOption::SingleAttackDeclaration { attacked_player_or_permanent: AttackTarget::Player(named), .. } if *named == player
        ),
        // No option is an event: a question chooses among what is now.
        WhyAbout::Event(_) => false,
    }
}

/// The objects an option names: an action's object, or both sides of an
/// attack or a block. One arm per kind of option and no wildcard.
fn option_objects(option: &DecisionOption) -> Vec<ObjectId> {
    match option {
        DecisionOption::Object(id)
        | DecisionOption::PriorityAction(
            PriorityAction::CastSpell(id) | PriorityAction::PlayLand(id) | PriorityAction::ActivateAbility(id, _),
        ) => vec![*id],
        DecisionOption::SingleAttackDeclaration { attacker, attacked_player_or_permanent: AttackTarget::Player(_) } => vec![*attacker],
        DecisionOption::SingleAttackDeclaration { attacker, attacked_player_or_permanent: AttackTarget::Planeswalker(id) | AttackTarget::Battle(id) } => {
            vec![*attacker, *id]
        }
        DecisionOption::SingleBlockDeclaration { blocker, blocked_attacker } => vec![*blocker, *blocked_attacker],
        DecisionOption::TriggerToOrder(trigger) => std::iter::once(trigger.trigger_source.id).chain(trigger.objects_in_trigger_event.iter().copied()).collect(),
        DecisionOption::Replacement(_) => option.effect_source().into_iter().collect(),
        DecisionOption::CostComponent(part) => part.paid_with.clone(),
        DecisionOption::Pile(pile) => pile.clone(),
        // No object on the board: the existence has left.
        DecisionOption::ObjectLKI(_)
        | DecisionOption::PriorityAction(PriorityAction::Pass)
        | DecisionOption::ModeSet(_)
        | DecisionOption::Player(_)
        | DecisionOption::PrintedManaCost
        | DecisionOption::AlternativeCost(_)
        | DecisionOption::AdditionalCost(_)
        | DecisionOption::Number(_)
        | DecisionOption::Color(_)
        | DecisionOption::CreatureType(_)
        | DecisionOption::CardType(_)
        | DecisionOption::Word(_)
        | DecisionOption::CounterKind(_)
        | DecisionOption::ManaTypeToPayGeneric(_) => Vec::new(),
    }
}

/// Does the answer the question rejected name `about`?
fn rejection_names(rejection_reason: &RejectionReason, about: WhyAbout) -> bool {
    match rejection_reason {
        RejectionReason::CouldNotComplete(action) => names(&DecisionOption::PriorityAction(action.clone()), about),
        RejectionReason::IllegalBlocks { blocks, .. } => {
            blocks.iter().any(|&(blocker, blocked_attacker)| names(&DecisionOption::SingleBlockDeclaration { blocker, blocked_attacker }, about))
        }
        RejectionReason::PaymentOrderLeavesACostUnpaid(_) | RejectionReason::TotalOutsideItsBound { .. } => false,
    }
}

/// Why each thing `about` could be at this question is not offered, from the
/// check or the filter the options were built by. Every kind answers here,
/// with no wildcard, and a kind with no line for `about` leaves it to
/// [`ranges_over`]: what the question ranges over, which is then not `about`.
///
/// The priority question, the two declarations and CR 601.2g's window ask
/// their checks; three kinds ask their filters, the opponents an entering
/// permanent may go to, an entry's auxiliary move and a copy effect's donor;
/// two say why their amounts stop where they do, about what is paid for, X
/// and the generic split; and two read the trace, when a replay has one: the
/// effects a CR 616.1 choice has applied already, and the triggered
/// abilities asked about the events an ordering's abilities triggered on.
/// The other filtered kinds' reasons are their owners': a target's `cant-be-targeted`'s, a
/// sacrifice's `remaining-costs`'s (`setup-architecture.md` §8).
/// Why `player` is not among the opponents `chooser` may name, `to` saying
/// what the player would have been for.
fn not_an_opponent_refusal(game: &GameState, chooser: PlayerId, player: PlayerId, to: &str) -> Vec<WhyLine> {
    let reason = game.not_an_opponent(chooser, player).map(|reason| match reason {
        NotAnOpponent::Yourself => (format!("{} is choosing, and an opponent is another player", player_name(player)), Some("102.2")),
        NotAnOpponent::LeftTheGame => (format!("{} has left the game", player_name(player)), Some("800.4a")),
    });
    reason.map(|reason| refusal(to, reason)).into_iter().collect()
}

fn refusals(game: &GameState, about: WhyAbout, open: &OpenQuestion, trace: Option<&[TraceRecord]>) -> Vec<WhyLine> {
    let offered = open.options.iter().any(|option| names(option, about));
    match (open.question, about) {
        (Question::ChoosePriorityAction, WhyAbout::Object(id)) => priority_refusals(game, open, id),
        (Question::DeclareAttackers, WhyAbout::Object(id)) => {
            let attacking = open.options.iter().any(|o| matches!(o, DecisionOption::SingleAttackDeclaration { attacker, .. } if *attacker == id));
            match can_attack(game, open.player, id) {
                Err(error) if !attacking => vec![refusal("To attack", combat_refusal(game, &error, Declaring::Attackers))],
                _ => Vec::new(),
            }
        }
        (Question::DeclareAttackers, WhyAbout::Player(player)) if !open.options.iter().any(|o| names(o, about)) => {
            if player == open.player {
                vec![refusal("To be attacked", ("a creature attacks one of its controller's opponents".to_string(), Some("506.2")))]
            } else if !game.in_game(player) {
                vec![refusal("To be attacked", (format!("{} has left the game", player_name(player)), Some("800.4a")))]
            } else {
                Vec::new()
            }
        }
        (Question::DeclareBlockers, WhyAbout::Object(id)) => block_refusals(game, open, id),
        (Question::ManaAbilityWindow { .. }, WhyAbout::Object(id)) => window_refusals(game, open, id),
        (Question::ChooseXValue { source, legal_x_values, .. }, WhyAbout::Object(id)) if id == *source => {
            x_refusals(game, open.player, id, legal_x_values)
        }
        (Question::ChooseManaTypesToPayGeneric { paying_for, total_mana_cost }, WhyAbout::Object(id))
            if id == *paying_for =>
        {
            generic_split_refusals(game, open.player, total_mana_cost)
        }
        (Question::ChoosePlayerAsObjectEnters { chosen_player_role, .. }, WhyAbout::Player(player)) => {
            let to = match chosen_player_role {
                ChosenPlayerRole::ControlsEnteringObject => "To control it",
                ChosenPlayerRole::MayPutCountersOnEnteringObject => "To put its counters on",
            };
            not_an_opponent_refusal(game, open.player, player, to)
        }
        // Offered every player the choice admits: one not offered is the
        // chooser where only an opponent may be named, or has left the game.
        (Question::ChoosePlayer { .. }, WhyAbout::Player(player)) if !offered => {
            not_an_opponent_refusal(game, open.player, player, "To be chosen")
        }
        (Question::ChooseOtherObjectsToMoveAsObjectEnters { entering_object, replacement_effect_source, to_zone }, WhyAbout::Object(id)) if !offered => {
            auxiliary_refusal(game, open.player, (*entering_object, *replacement_effect_source, *to_zone), id).into_iter().collect()
        }
        (Question::ChooseObjectToCopy { copy_effect_source }, WhyAbout::Object(id)) if !offered => vec![copy_refusal(game, *copy_effect_source, id)],
        (Question::ChooseReplacementEffectToApply { .. }, WhyAbout::Object(id)) if !offered => {
            trace.map(|trace| applied_already(game, trace, id)).unwrap_or_default()
        }
        (Question::OrderTriggers, WhyAbout::Object(id)) if !offered => {
            trace.map(|trace| asked_about_these_events(game, trace, id)).unwrap_or_default()
        }
        (
            Question::ChoosePriorityAction
            | Question::DeclareAttackers
            | Question::DeclareBlockers
            | Question::AssignCombatDamage { .. }
            | Question::AssignTrampleDamage { .. }
            | Question::ChooseModes { .. }
            | Question::ChooseXValue { .. }
            | Question::ChooseAlternativeCost { .. }
            | Question::ChooseAdditionalCosts { .. }
            | Question::ChooseTargets { .. }
            | Question::ChooseWithoutTargeting { .. }
            | Question::ChooseObjectsWithATotal { .. }
            | Question::DivideAmongRecipients { .. }
            | Question::ChooseManaTypesToPayGeneric { .. }
            | Question::OrderCostReductions { .. }
            | Question::OrderCostPayments { .. }
            | Question::OrderSimultaneousTimestamps
            | Question::ManaAbilityWindow { .. }
            | Question::ChooseSacrificeForCost { .. }
            | Question::ChooseReplacementEffectToApply { .. }
            | Question::OrderTriggers
            | Question::ApplyOptionalReplacement { .. }
            | Question::ApplyOptionalEffect { .. }
            | Question::PayCostsAsEffectResolves { .. }
            | Question::ChooseAmountOfManaToPay { .. }
            | Question::AllocatePreventionAmountAmongIncomingDamageSources { .. }
            | Question::ChooseDamageSourceToPreventOrReplace { .. }
            | Question::ChooseWhichSimultaneousEventTriggersDelayedAbility { .. }
            | Question::ChoosePlayerAsObjectEnters { .. }
            | Question::ChoosePlayer { .. }
            | Question::ChooseColor { .. }
            | Question::ChooseCreatureType { .. }
            | Question::ChooseCardType { .. }
            | Question::ChooseNumber { .. }
            | Question::ChooseWord { .. }
            | Question::Vote { .. }
            | Question::SeparateIntoPiles { .. }
            | Question::ChoosePile { .. }
            | Question::ChooseWhatEnteringCreatureAttacks { .. }
            | Question::PayCostAsObjectEnters { .. }
            | Question::HaveObjectEnterWith { .. }
            | Question::ChooseOtherObjectsToMoveAsObjectEnters { .. }
            | Question::ChooseObjectToCopy { .. }
            | Question::PutCommanderInCommandZone { .. }
            | Question::Discard { .. }
            | Question::Scry { .. }
            | Question::OrderLibraryCards { .. }
            | Question::ChooseLegendToKeep { .. },
            _,
        ) => Vec::new(),
    }
}

/// At CR 601.2b's announcement of X, about the spell: why the values offered
/// start and stop where they do, as `oracle::x_values` worked them out. A
/// gap a rule cuts gets its reason from that rule, with its surface.
fn x_refusals(game: &GameState, player: PlayerId, spell: ObjectId, values: &LegalXValues) -> Vec<WhyLine> {
    let mut lines = Vec::new();
    if values.x_cant_be_zero {
        lines.push(refusal("X = 0", (format!("{} says X can't be 0", named(game, spell)), None)).naming(game, &[spell]));
    }
    let bound = match &values.bound {
        None => {
            lines.push(refusal("Any X but 0", ("the cost being paid has no X".to_string(), Some("601.2b"))));
            return lines;
        }
        Some(XStop::Modes(most)) => {
            let words = format!("{} chooses X modes, each once, and can choose {most}", named(game, spell));
            lines.push(refusal(format!("X above {most}"), (words, Some("700.2d"))).naming(game, &[spell]));
            return lines;
        }
        Some(XStop::Mana(bound)) => bound,
    };
    let pips = if bound.pips.symbols.is_empty() { String::new() } else { format!("alongside {}, ", bound.pips) };
    let generic_besides_x = bound.generic_besides_x;
    let besides = match generic_besides_x.cmp(&0) {
        std::cmp::Ordering::Greater => format!(", to the {{{generic_besides_x}}} the cost asks besides"),
        std::cmp::Ordering::Less => format!(", less the {{{}}} its reductions take off", -generic_besides_x),
        std::cmp::Ordering::Equal => String::new(),
    };
    let words = format!(
        "{pips}{} can pay at most {} generic mana, and each X adds {{{}}}{besides}",
        player_name(player),
        bound.max_generic_payable,
        bound.x_symbol_count,
    );
    lines.push(refusal(format!("X above {}", values.offered.at_most()), (words, Some("601.2h"))));
    lines
}

/// At CR 601.2h's generic split, about what is paid for: the mana the split
/// cannot spend on the generic part, because a pip of the cost needs it,
/// from the buckets and the caps the ask itself reads.
fn generic_split_refusals(game: &GameState, player: PlayerId, mana_cost: &ManaCost) -> Vec<WhyLine> {
    let buckets = game.generic_split_buckets(player);
    let caps = most_each_mana_type_can_pay_to_generic(mana_cost, &buckets);
    let pips = mana_cost.demand_without_choices();
    buckets
        .iter()
        .zip(caps)
        .filter(|((_, amount), cap)| cap < amount)
        .map(|((mana_type, amount), cap)| {
            let name = mana_type_name(*mana_type);
            let action = if cap == 0 {
                format!("Any {name} toward the generic part")
            } else {
                format!("More than {cap} {name} toward the generic part")
            };
            let pip = match mana_type {
                ManaType::Colorless => ManaSymbol::Colorless,
                colored => ManaSymbol::Colored(*colored),
            };
            let needed = ManaCost::from_symbols(vec![pip; pips.pips_of(*mana_type) as usize]);
            refusal(action, (format!("{amount} {name} in the pool, less the cost's {needed}"), Some("601.2h")))
        })
        .collect()
}

/// What a question ranges over, said to a why about something it does not
/// offer, and the rule; one arm per kind and no wildcard, so a new kind says
/// at birth what it asks about.
fn ranges_over(game: &GameState, question: &Question, asked: PlayerId) -> (String, Option<&'static str>) {
    let n = |id: &ObjectId| named(game, *id);
    let who = player_name(asked);
    match question {
        Question::ChoosePriorityAction => (
            format!("the lands {who} can play, the spells {who} can cast, the abilities {who} can activate, and passing"),
            Some("117.1"),
        ),
        Question::DeclareAttackers => (format!("the creatures {who} controls that can attack, and what each can attack"), Some("508.1a")),
        Question::DeclareBlockers => (format!("the creatures {who} controls that can block, and what each can block"), Some("509.1a")),
        Question::AssignCombatDamage { attacker_id } => {
            (format!("how {}'s combat damage is divided among the creatures blocking it", n(attacker_id)), Some("510.1c"))
        }
        Question::AssignTrampleDamage { attacker_id, .. } => (
            format!("how {}'s combat damage is divided among the creatures blocking it and what it attacks", n(attacker_id)),
            Some("702.19b"),
        ),
        Question::ChooseModes { source, .. } => (
            format!("the groups of {}'s modes its count allows, leaving out a mode whose targets have no legal choice", n(source)),
            Some("700.2a"),
        ),
        Question::ChooseXValue { source, .. } => (format!("the value of X for {}", n(source)), Some("601.2b")),
        Question::ChooseAlternativeCost { for_stack_object } => {
            (format!("whether {} is cast for its mana cost or for an alternative cost", n(for_stack_object)), Some("118.9"))
        }
        Question::ChooseAdditionalCosts { source } => {
            (format!("which of {}'s optional additional costs are paid", n(source)), Some("118.8"))
        }
        Question::ChooseTargets { for_stack_object } => (format!("the objects and players {} may target", n(for_stack_object)), Some("601.2c")),
        // An effect's choice as it resolves, or an Aura's as it enters without being cast.
        Question::ChooseWithoutTargeting { source } => {
            (format!("the objects and players that can be chosen for {} without targeting them", n(source)), Some("115.10"))
        }
        Question::ChooseManaTypesToPayGeneric { paying_for, .. } => {
            (format!("the mana in the pool that pays the generic part of {}'s cost", n(paying_for)), Some("601.2h"))
        }
        Question::OrderCostReductions { paying_for } => {
            (format!("the order the cost reductions apply to {} in", n(paying_for)), Some("601.2f"))
        }
        Question::OrderCostPayments { paying_for } => {
            (format!("the order {who} pays the costs of {} in", n(paying_for)), Some("601.2h"))
        }
        Question::OrderSimultaneousTimestamps => {
            (format!("the objects {who} controls that arrived together and whose timestamps can change the game"), Some("613.7m"))
        }
        Question::ManaAbilityWindow { paying_for, .. } => {
            (format!("the mana abilities {who} can activate to pay for {}", n(paying_for)), Some("601.2g"))
        }
        Question::ChooseSacrificeForCost { paying_for, .. } => {
            (format!("the permanents {who} controls that can be sacrificed to pay for {}", n(paying_for)), Some("701.21a"))
        }
        Question::ChooseReplacementEffectToApply { .. } => (
            "the replacement and prevention effects that apply to the event, from the first step of CR 616.1's order that has any"
                .to_string(),
            Some("616.1"),
        ),
        Question::OrderTriggers => {
            (format!("{who}'s triggered abilities that triggered together, in the order they go on the stack"), Some("603.3b"))
        }
        Question::ApplyOptionalReplacement { replacement_effect_source, .. } => (format!("whether {}'s effect applies", n(replacement_effect_source)), Some("614.1a")),
        Question::ApplyOptionalEffect { source } => (format!("whether {} does what it says {who} may", n(source)), Some("603.5")),
        Question::PayCostsAsEffectResolves { source, costs } => (
            format!("whether {who} pays {}'s cost as it resolves: {}", n(source), crate::words::display::payment_words(costs)),
            Some("118.12"),
        ),
        Question::ChooseAmountOfManaToPay { source, variable_cost: Cost::Mana(cost), .. } => {
            (format!("the X in {cost} as {} resolves, each X one {who} can pay", n(source)), Some("107.3f"))
        }
        Question::ChooseAmountOfManaToPay { source, variable_cost: Cost::AnyAmountOfMana(unit), .. } => {
            (format!("how many {unit} {who} pays as {} resolves, each amount one {who} can pay", n(source)), Some("107.3f"))
        }
        Question::ChooseAmountOfManaToPay { source, .. } => {
            (format!("how much {who} pays as {} resolves, each amount one {who} can pay", n(source)), Some("107.3f"))
        }
        Question::DivideAmongRecipients { source } => (format!("the targets {} divides among, each receiving at least one", n(source)), Some("601.2d")),
        Question::AllocatePreventionAmountAmongIncomingDamageSources { prevention_effect_source, prevention_amount_left } => {
            (format!("the damage {}'s effect prevents, {prevention_amount_left} at most", n(prevention_effect_source)), Some("615.7"))
        }
        Question::ChooseDamageSourceToPreventOrReplace { source } => {
            (format!("every permanent and every spell on the stack, as the source {} names", n(source)), Some("609.7a"))
        }
        Question::ChooseWhichSimultaneousEventTriggersDelayedAbility { ability_source } => {
            (format!("the events that happened at once, any of which triggers {}'s delayed ability", n(ability_source)), Some("603.7b"))
        }
        Question::ChoosePlayerAsObjectEnters { entering_object, chosen_player_role: ChosenPlayerRole::ControlsEnteringObject, .. } => {
            (format!("the opponents still in the game, one of whom controls {} as it enters", n(entering_object)), Some("614.12a"))
        }
        Question::ChoosePlayerAsObjectEnters { entering_object, chosen_player_role: ChosenPlayerRole::MayPutCountersOnEnteringObject, .. } => {
            (format!("the opponents still in the game, one of whom may put counters on {} as it enters", n(entering_object)), Some("702.104a"))
        }
        Question::ChoosePlayer { source, .. } => {
            (format!("the players still in the game {}'s instruction may name, one of whom it names", n(source)), Some("608.2d"))
        }
        Question::ChooseColor { source, .. } => {
            (format!("the five colors, less any chosen before where it says \"another\", one of which {}'s instruction names", n(source)), Some("105.4"))
        }
        Question::ChooseCreatureType { source, .. } => {
            (format!("the creature types, less any chosen before where it says \"another\", one of which {}'s instruction names", n(source)), Some("205.3m"))
        }
        Question::ChooseCardType { source, .. } => {
            (format!("the card types {}'s instruction may name, one of which it names", n(source)), Some("205.2a"))
        }
        Question::ChooseNumber { source, .. } => {
            (format!("the numbers {}'s instruction may be given", n(source)), Some("608.2d"))
        }
        Question::ChooseWord { source, .. } => (format!("the words {}'s card prints, one of which it names", n(source)), Some("608.2d")),
        Question::Vote { source, .. } => {
            (format!("what {}'s card says each player votes for, one vote each, in turn order", n(source)), Some("701.38a"))
        }
        Question::SeparateIntoPiles { source, .. } => (
            format!("the objects {}'s instruction separates not yet in a pile, any of which go in this one, the rest in the last", n(source)),
            Some("700.3a"),
        ),
        Question::ChoosePile { source, .. } => {
            (format!("the piles {}'s instruction made and not yet chosen, each offered by its objects, one of which is chosen", n(source)), Some("700.3"))
        }
        Question::ChooseObjectsWithATotal { source, total_kind, total_bound, .. } => (
            format!("the objects {}'s instruction may choose, with {} between them", n(source), total_limit_words(*total_kind, *total_bound)),
            Some("608.2d"),
        ),
        Question::ChooseWhatEnteringCreatureAttacks { entering_object } => {
            (format!("what can be attacked that its effect allows, which {} attacks as it enters", n(entering_object)), Some("508.4"))
        }
        Question::PayCostAsObjectEnters { entering_object, cost, .. } => (
            format!("whether to {} as {} enters", crate::words::display::cost_words(cost), n(entering_object)),
            Some("614.12a"),
        ),
        Question::HaveObjectEnterWith { entering_object, enters_with, .. } => (
            format!("whether to {} as {} enters", crate::words::display::enters_with_words(enters_with), n(entering_object)),
            Some("614.12a"),
        ),
        Question::ChooseOtherObjectsToMoveAsObjectEnters { entering_object, replacement_effect_source, .. } => {
            (format!("the objects {}'s effect may move as {} enters", n(replacement_effect_source), n(entering_object)), Some("614.13a"))
        }
        Question::ChooseObjectToCopy { copy_effect_source } => (format!("the permanents {}'s effect may copy", n(copy_effect_source)), None),
        Question::PutCommanderInCommandZone { commander } => {
            (format!("whether {} goes to the command zone", n(commander)), Some("903.9a"))
        }
        Question::Discard { .. } => (format!("the cards in {who}'s hand"), Some("701.9b")),
        Question::Scry { .. } => (format!("the cards {who} is looking at, any of which go to the bottom"), Some("701.22a")),
        Question::OrderLibraryCards { to_bottom, .. } => {
            let pile = if *to_bottom { "bottom" } else { "top" };
            (format!("the order of the cards going on the {pile}"), Some("701.22a"))
        }
        Question::ChooseLegendToKeep { legend_name } => {
            (format!("the permanents named {legend_name} {who} controls, one of which stays"), Some("704.5j"))
        }
    }
}

/// At CR 614.13a's choice: why `id` may not be moved as `entering` enters, by
/// the check the candidates were built by, read off `source`'s effect.
fn auxiliary_refusal(game: &GameState, you: PlayerId, (entering, source, to): (ObjectId, ObjectId, Zone), id: ObjectId) -> Option<WhyLine> {
    let moved = get_effective_abilities(game, source).iter().flat_map(|ability| ability.effect.replacements()).find_map(|(_, def)| {
        match &def.rewrite {
            Rewrite::EnterAfterMoving(aux) if aux.to == to => Some(aux.clone()),
            _ => None,
        }
    })?;
    let reason = if id == entering {
        Some(NotAuxiliary::Entering)
    } else if !auxiliary_zone(game, &moved, you).is_ok_and(|zone| zone.contains(&id)) {
        let zone = match moved.from {
            Zone::Battlefield => "on the battlefield".to_string(),
            from => format!("in {}'s {from:?}", player_name(you)),
        };
        return Some(refusal("To be moved", (format!("it is not {zone}, where the effect chooses from"), None)));
    } else {
        // The move is the static ability's own effect (CR 614.13), as the
        // pipeline names it.
        let cause = EventCause::Effect {
            resolution: ResolutionStamp { source, controller: you },
            generated_by: GeneratedBy::StaticAbility,
        };
        not_auxiliary(game, &moved, you, cause, id)
    };
    let words = match reason? {
        NotAuxiliary::Entering => ("it is entering the battlefield in this event".to_string(), Some("614.13a")),
        NotAuxiliary::AlreadyChosen => ("an entry earlier in this event chose it already".to_string(), Some("614.13b")),
        NotAuxiliary::NotMatched => (format!("it is not what {}'s effect chooses", named(game, source)), None),
        NotAuxiliary::Prohibited(cant) => {
            let (by, words) = cant.by.as_recorded();
            (format!("a “can't” forbids it: {}", cant_words(game, cant.source, by, words)), Some("101.2"))
        }
    };
    Some(refusal("To be moved", words))
}

/// At a copy effect's choice of donor: a permanent its filter does not admit,
/// in the effect's own words, or what is not a permanent at all.
fn copy_refusal(game: &GameState, source: ObjectId, id: ObjectId) -> WhyLine {
    if !game.battlefield.contains_key(&id) {
        return refusal("To be copied", ("it is not a permanent on the battlefield".to_string(), None));
    }
    let entering = get_effective_abilities(game, source)
        .iter()
        .find(|ability| ability.effect.replacements().any(|(_, def)| def.class == ReplacementClass::CopyAsEnters))
        .map(|ability| ability.rules_text.words);
    // ALLOW(printed, as printed): a resolving spell's words, for a line no rule reads.
    let resolving = || {
        let card = &game.objects.get(&source)?.card_data;
        card.abilities.iter().find(|ability| ability.ability_type == AbilityType::Spell).map(|ability| ability.rules_text.words)
    };
    let words = match entering.or_else(resolving) {
        Some(words) if !words.is_empty() => format!("it is not what {}'s effect may copy: “{words}”", named(game, source)),
        _ => format!("it is not what {}'s effect may copy", named(game, source)),
    };
    refusal("To be copied", (words, None))
}

/// At a CR 616.1 choice, from the trace: what this batch's earlier iterations
/// did with `id`'s effects, each of which gets one chance at an event.
fn applied_already(game: &GameState, trace: &[TraceRecord], id: ObjectId) -> Vec<WhyLine> {
    let Some(batch) = game.events.current_batch() else { return Vec::new() };
    let iterations = trace.iter().filter(|r| r.kind == RecordKind::ReplacementPipeline && r.u64("batch") == Some(batch.0));
    iterations
        .filter_map(|record| {
            let mine = record.items("candidates").iter().find(|c| c.get("source").and_then(|s| s.as_u64()) == Some(id.raw()))?;
            let chosen = mine.get("id").and_then(|i| i.as_str()) == record.str("choice");
            let iteration = record.u64("iteration").unwrap_or_default();
            let what = match (chosen, record.str("optional")) {
                (true, Some("declined")) => format!("its effect was declined at iteration {iteration}"),
                (true, _) => format!("its effect applied at iteration {iteration}"),
                (false, _) => return None,
            };
            Some(refusal("To apply again", (format!("{what}, and an effect gets one chance at an event"), Some("614.5"))))
        })
        .collect()
}

/// At CR 603.3b's ordering, from the trace: what `id`'s triggered abilities
/// answered when asked about the events the queued abilities triggered on,
/// and what its state triggers answered when the board was last asked.
fn asked_about_these_events(game: &GameState, trace: &[TraceRecord], id: ObjectId) -> Vec<WhyLine> {
    let bound: Vec<u64> =
        game.pending_triggers.iter().flat_map(|t| t.binding.records().map(|r| r.seq.0 as u64)).collect();
    let about_events = trace
        .iter()
        .filter(|r| r.kind == RecordKind::Trigger && r.u64("source") == Some(id.raw()))
        .filter(|r| r.u64("record").is_some_and(|record| bound.contains(&record)))
        .map(|r| (format!("Asked about: {}", r.u64("record").and_then(|i| event_text(trace, i)).unwrap_or("an event")), r));
    let of_the_board = newest_state_answers(trace, id).into_iter().map(|r| {
        let asked = match r.u64("after") {
            Some(after) => format!("Asked of the board after: {}", event_text(trace, after).unwrap_or("an event")),
            None => "Asked of the board before any event".to_string(),
        };
        (asked, r)
    });
    about_events
        .chain(of_the_board)
        .flat_map(|(asked, r)| {
            let nested = trigger_lines(game, trace, r).into_iter().map(|line| WhyLine { depth: line.depth + 1, ..line });
            std::iter::once(WhyLine::under(asked)).chain(nested)
        })
        .collect()
}

/// The last answer each of `id`'s state triggers gave the state check, in
/// the trace's order: the board is asked after every event (CR 603.8), so
/// only the newest says why it is or is not waiting now.
fn newest_state_answers(trace: &[TraceRecord], id: ObjectId) -> Vec<&TraceRecord> {
    let mut answered: Vec<Option<&str>> = Vec::new();
    let mut newest: Vec<&TraceRecord> = Vec::new();
    for r in trace.iter().rev() {
        let mine = r.kind == RecordKind::Trigger && r.bool("state") == Some(true) && r.u64("source") == Some(id.raw());
        if mine && !answered.contains(&r.str("ability")) {
            answered.push(r.str("ability"));
            newest.push(r);
        }
    }
    newest.reverse();
    newest
}

/// At a priority question: a card is played if it is a land and cast if it
/// is not (CR 305.1, 305.9), and a permanent's abilities are activated.
fn priority_refusals(game: &GameState, open: &OpenQuestion, id: ObjectId) -> Vec<WhyLine> {
    let player = open.player;
    let offered = |ability: AbilityId| {
        open.options.iter().any(|option| {
            matches!(option, DecisionOption::PriorityAction(PriorityAction::ActivateAbility(source, offered))
                if *source == id && *offered == ability)
        })
    };
    let Some(obj) = game.objects.get(&id) else {
        return Vec::new();
    };
    match obj.zone {
        Zone::Battlefield => {
            let abilities = get_effective_abilities(game, id);
            let activated: Vec<&AbilityDef> = abilities
                .iter()
                .filter(|ability| matches!(ability.ability_type, AbilityType::Activated(_) | AbilityType::Mana(_)))
                .collect();
            let Some(first) = activated.first() else {
                return vec![WhyLine::under("It has no ability to activate.")];
            };
            if let Err(reason) = can_activate_its_abilities(game, player, id) {
                return vec![refusal("To activate its abilities", cannot_activate(game, player, id, first, &reason))];
            }
            activated
                .iter()
                .filter(|ability| !offered(ability.id))
                .filter_map(|ability| {
                    let reason = can_activate(game, player, id, ability).err()?;
                    let action = format!("To activate “{}”", ability.rules_text.words);
                    Some(refusal(action, cannot_activate(game, player, id, ability, &reason)))
                })
                .collect()
        }
        Zone::Stack => Vec::new(),
        Zone::Hand | Zone::Library | Zone::Graveyard | Zone::Exile | Zone::Command => {
            // ALLOW(printed, pre-layer zone): a card is played or cast by what it is in its
            // zone, before it is a permanent or a spell.
            if obj.card_data.types.contains(&CardType::Land) {
                can_play_land(game, player, id)
                    .err()
                    .map(|reason| refusal("To play it", cannot_play_land(&reason, player)))
                    .into_iter()
                    .collect()
            } else {
                can_cast(game, player, id)
                    .err()
                    .map(|reason| refusal("To cast it", cannot_cast(game, player, id, &reason)))
                    .into_iter()
                    .collect()
            }
        }
    }
}

/// In CR 601.2g's window: each of the permanent's mana abilities the window
/// does not offer, with the cost that cannot be paid (`mana-architecture.md`
/// §3.13).
fn window_refusals(game: &GameState, open: &OpenQuestion, id: ObjectId) -> Vec<WhyLine> {
    let player = open.player;
    if !game.battlefield.contains_key(&id) {
        return Vec::new();
    }
    let abilities = get_effective_abilities(game, id);
    let mana: Vec<&AbilityDef> = abilities.iter().filter(|ability| matches!(ability.ability_type, AbilityType::Mana(_))).collect();
    let Some(first) = mana.first() else {
        return vec![WhyLine::under("It has no mana ability.")];
    };
    if let Err(reason) = can_activate_its_abilities(game, player, id) {
        return vec![refusal("To activate its mana abilities", cannot_activate(game, player, id, first, &reason))];
    }
    mana.iter()
        .filter(|ability| !window_offers(open, id, ability.id))
        .filter_map(|ability| {
            let action = format!("To activate “{}”", ability.rules_text.words);
            if summoning_sickness_forbids(game, id, ability.costs()) {
                return Some(refusal(action, cannot_activate(game, player, id, ability, &CannotActivate::SummoningSick)));
            }
            let reason = game.can_pay_costs(ability.costs(), player, id).err()?;
            Some(refusal(action, cannot_pay(player, &reason)))
        })
        .collect()
}

/// Does the window offer `source`'s `ability`? Two grants of one ability are
/// one option, so it is offered when any instance of its definition is.
fn window_offers(open: &OpenQuestion, source: ObjectId, ability: AbilityId) -> bool {
    open.options.iter().any(|option| {
        matches!(option, DecisionOption::PriorityAction(PriorityAction::ActivateAbility(offered_source, offered))
            if *offered_source == source && offered.definition() == ability.definition())
    })
}

/// A mana ability CR 601.2g's window does not offer yet: each of its other
/// costs can be paid, and the pool does not hold its mana.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotOfferedYet {
    pub source: ObjectId,
    /// The option it would be, as the window's options are labeled.
    pub label: String,
    /// Why not yet, as the why words it, and the rule.
    pub reason: String,
    pub rule: Option<&'static str>,
}

/// At CR 601.2g's window, each mana ability the asked player may activate
/// that the window does not offer only because the pool does not hold its
/// mana yet, so mana from the sources it does offer can bring it in (Doubling
/// Cube's {3}). In the battlefield's order, one per ability however many
/// grants it has; none at any other question. A source spent another way,
/// tapped or summoning sick, is no source yet, and its right-click says why.
pub fn not_offered_yet(game: &GameState, open: &OpenQuestion) -> Vec<NotOfferedYet> {
    if !matches!(open.question, Question::ManaAbilityWindow { .. }) {
        return Vec::new();
    }
    let player = open.player;
    let mut not_yet = Vec::new();
    for source in game.battlefield.keys() {
        if can_activate_its_abilities(game, player, source).is_err() {
            continue;
        }
        let abilities = get_effective_abilities(game, source);
        let mut seen: Vec<AbilityId> = Vec::new();
        for ability in abilities.iter().filter(|ability| matches!(ability.ability_type, AbilityType::Mana(_))) {
            if seen.contains(&ability.id.definition()) || window_offers(open, source, ability.id) {
                continue;
            }
            seen.push(ability.id.definition());
            // The mana is checked first, so a short pool hides a tapped source:
            // the rest is asked on its own.
            let short = game.can_pay_costs(ability.costs(), player, source) == Err(CannotPay::PoolShort);
            let rest: Vec<Cost> = ability.costs().iter().filter(|cost| !matches!(cost, Cost::Mana(_))).cloned().collect();
            if short && !summoning_sickness_forbids(game, source, ability.costs()) && game.can_pay_costs(&rest, player, source).is_ok() {
                let option = DecisionOption::PriorityAction(PriorityAction::ActivateAbility(source, ability.id));
                let (reason, rule) = cannot_pay(player, &CannotPay::PoolShort);
                not_yet.push(NotOfferedYet { source, label: option_label(game, &option), reason, rule });
            }
        }
    }
    not_yet
}

/// At a declare-blockers question: for an attacker, which of the defending
/// player's creatures can't block it; for anything else, which attackers it
/// can't block. A reason about the blocker alone is the same for every
/// attacker, so it is said once.
fn block_refusals(game: &GameState, open: &OpenQuestion, id: ObjectId) -> Vec<WhyLine> {
    let defender = open.player;
    let offered = |blocker: ObjectId, attacker: ObjectId| {
        open.options.iter().any(|option| {
            matches!(option, DecisionOption::SingleBlockDeclaration { blocker: b, blocked_attacker: a } if *b == blocker && *a == attacker)
        })
    };
    let attackers: Vec<ObjectId> = game
        .battlefield.keys()
        .filter(|a| game.battlefield.get(a).is_some_and(|entry| entry.attacking.is_some()))
        .collect();
    if attackers.contains(&id) {
        return crate::oracle::board::permanents_controlled_by(game, defender)
            .into_iter()
            .filter(|&blocker| is_creature(game, blocker) && !offered(blocker, id))
            .filter_map(|blocker| {
                let error = can_block(game, defender, blocker, id).err()?;
                let line = refusal(format!("To be blocked by {}", named(game, blocker)), combat_refusal(game, &error, Declaring::Blockers));
                Some(line.naming(game, &[blocker]))
            })
            .collect();
    }
    let errors: Vec<(ObjectId, CombatError)> = attackers
        .into_iter()
        .filter(|&attacker| !offered(id, attacker))
        .filter_map(|attacker| can_block(game, defender, id, attacker).err().map(|error| (attacker, error)))
        .collect();
    if let Some((_, error)) = errors.first()
        && about_the_blocker_alone(error, id)
    {
        return vec![refusal("To block", combat_refusal(game, error, Declaring::Blockers))];
    }
    errors
        .iter()
        .map(|(attacker, error)| {
            refusal(format!("To block {}", named(game, *attacker)), combat_refusal(game, error, Declaring::Blockers))
                .naming(game, &[*attacker])
        })
        .collect()
}

/// Is `error` about `blocker` alone, so that it refuses every block the
/// creature could make?
fn about_the_blocker_alone(error: &CombatError, blocker: ObjectId) -> bool {
    match error {
        CombatError::NotOnBattlefield(id)
        | CombatError::NotACreature(id)
        | CombatError::IsABattle(id)
        | CombatError::NotControlledByPlayer(id, _)
        | CombatError::CreatureIsTapped(id) => *id == blocker,
        CombatError::CreatureHasSummoningSickness(_)
        | CombatError::InvalidAttackTarget(_)

        | CombatError::AttackerNotAttackingThisPlayer(..)
        | CombatError::TooManyBlocks(..)
        | CombatError::HasDefender(_)
        | CombatError::CantBlockFlyer(..)
        | CombatError::ConstraintViolation(_) => false,
    }
}

/// A line under "Never offered": what was not offered, and why.
fn refusal(action: impl Into<String>, (words, rule): (String, Option<&'static str>)) -> WhyLine {
    WhyLine { rule, ..WhyLine::under(format!("{}: {words}.", action.into())) }
}

/// What the layers did to `about`, from what it prints to what it has.
fn what_the_layers_did(game: &GameState, about: ObjectId) -> Why {
    let title = named(game, about);
    let Some(explanation) = explain(game, about) else {
        let gone = WhySection { heading: "Gone".to_string(), lines: vec![WhyLine::new("No object has this id now.")] };
        return Why { title, sections: vec![gone] };
    };
    let shows_controller = game.battlefield.contains_key(&about);
    let mut applied = vec![WhyLine::new(format!("Printed: {}", summary(&explanation.seed, shows_controller)))];
    applied.extend(abilities_lines(&explanation.seed));
    let mut missed = Vec::new();
    for step in &explanation.steps {
        let (label, rule) = layer_words(step.layer);
        let mut head = WhyLine::new(format!("{label} · {}", applied_by_words(game, step))).rule(rule);
        if let AppliedBy::Effect { source, .. } = step.by
            && source != about
        {
            head = head.naming(game, &[source]);
        }
        let quoted = step_words(game, step).map(|words| WhyLine::under(format!("“{words}”")));
        let waited = (!step.waited_for.is_empty()).then(|| {
            WhyLine::under("It applied after these, out of timestamp order, since it depends on them")
                .rule("613.8")
                .naming(game, &step.waited_for)
        });
        match &step.result {
            StepResult::Applied { before, after } => {
                applied.push(head);
                applied.extend(quoted);
                let changed = changes(before, after);
                if changed.is_empty() {
                    applied.push(WhyLine::under("No change: it already was so."));
                }
                applied.extend(changed.into_iter().map(WhyLine::under));
                applied.extend(waited);
            }
            StepResult::NotMatched | StepResult::Gone | StepResult::LockedOut => {
                missed.push(head);
                missed.extend(quoted);
                missed.extend(waited);
                missed.push(match step.result {
                    StepResult::Gone => {
                        WhyLine::under("Its source no longer has the ability, so the effect does not exist.").rule("604.2")
                    }
                    StepResult::LockedOut => WhyLine::under(
                        "The effect began in an earlier layer, and the objects it began with do not include this one.",
                    )
                    .rule("613.6"),
                    _ => WhyLine::under("What it applies to does not include this object."),
                });
                if !step.affected.is_empty() {
                    missed.push(WhyLine::under("It applied to").naming(game, &step.affected));
                }
            }
        }
    }
    applied.push(WhyLine::new(format!("Now: {}", summary(&explanation.result, shows_controller))));
    applied.extend(abilities_lines(&explanation.result));
    if explanation.steps.is_empty() {
        applied.insert(1, WhyLine::new("No continuous effect reaches it."));
    }
    let mut sections = vec![WhySection { heading: "What the layers did".to_string(), lines: applied }];
    if !missed.is_empty() {
        sections.push(WhySection { heading: "Reached its zone, and did not apply to it".to_string(), lines: missed });
    }
    Why { title, sections }
}

/// A layer as a person reads it, and the rule that defines it.
fn layer_words(layer: Layer) -> (&'static str, &'static str) {
    match layer {
        Layer::Layer1Copy => ("Layer 1a, copy", "613.2a"),
        Layer::Layer2Control => ("Layer 2, control", "613.1b"),
        Layer::Layer3Text => ("Layer 3, text", "613.1c"),
        Layer::Layer4Type => ("Layer 4, type", "613.1d"),
        Layer::Layer5Color => ("Layer 5, color", "613.1e"),
        Layer::Layer6Ability => ("Layer 6, abilities", "613.1f"),
        Layer::Layer7aCdaPT => ("Layer 7a, power and toughness defined", "613.4a"),
        Layer::Layer7bSetPT => ("Layer 7b, power and toughness set", "613.4b"),
        Layer::Layer7cModifyPT => ("Layer 7c, power and toughness modified", "613.4c"),
        Layer::Layer7dSwitchPT => ("Layer 7d, power and toughness switched", "613.4d"),
    }
}

/// What applied, in words, with its timestamp.
fn applied_by_words(game: &GameState, step: &LayerStep) -> String {
    let by = match step.by {
        AppliedBy::Effect { source, origin: EffectOrigin::StaticAbility { .. }, .. } => {
            format!("{}'s static ability", named(game, source))
        }
        AppliedBy::Effect { source, origin: EffectOrigin::Resolution, .. } => {
            format!("{}, as it resolved", named(game, source))
        }
        AppliedBy::Cda { .. } => "its characteristic-defining ability (CR 604.3)".to_string(),
        AppliedBy::KeywordCounter { keyword } => format!("a {} counter (CR 122.1b)", keyword_name(keyword)),
        AppliedBy::PtCounters { kind, count: 1 } => format!("a {} counter (CR 122.1a)", kind.name()),
        AppliedBy::PtCounters { kind, count } => format!("{count} {} counters (CR 122.1a)", kind.name()),
        AppliedBy::EnteredAsCopy => "the copy it entered as (CR 614.1c, 707.5)".to_string(),
        AppliedBy::EnteredWith => "what it entered as (CR 614.1c)".to_string(),
        AppliedBy::IntrinsicLoyalty => "a planeswalker's intrinsic ability (CR 306.5b)".to_string(),
    };
    match step.timestamp {
        Some(timestamp) => format!("{by} · timestamp {timestamp}"),
        None => by,
    }
}

/// The words of what applied, where it has some: an ability's own text, or
/// the spell that resolved.
fn step_words(game: &GameState, step: &LayerStep) -> Option<&'static str> {
    let words = match step.by {
        AppliedBy::Effect { source, origin: EffectOrigin::StaticAbility { ability, .. }, .. } => {
            static_ability_words(game, source, ability)
        }
        AppliedBy::Effect { source, origin: EffectOrigin::Resolution, .. } => {
            // ALLOW(printed, as printed): the resolved spell's words, for a line no rule reads.
            let card = &game.objects.get(&source)?.card_data;
            card.abilities.iter().find(|ability| ability.ability_type == AbilityType::Spell).map(|ability| ability.rules_text.words)
        }
        AppliedBy::Cda { ability } => match &step.result {
            StepResult::Applied { before, .. } => before.abilities.iter().find(|a| a.id == ability).map(|a| a.rules_text.words),
            StepResult::NotMatched | StepResult::Gone | StepResult::LockedOut => None,
        },
        AppliedBy::KeywordCounter { .. }
        | AppliedBy::PtCounters { .. }
        | AppliedBy::EnteredAsCopy
        | AppliedBy::EnteredWith
        | AppliedBy::IntrinsicLoyalty => None,
    };
    words.filter(|words| !words.is_empty())
}

/// A static ability's words: as its source has it now, which finds one it
/// was granted or copied, or else as printed, since an ability a later layer
/// took away still made the effect it had begun (CR 613.6), as Humility's own
/// does by layer 7b.
fn static_ability_words(game: &GameState, source: ObjectId, ability: AbilityId) -> Option<&'static str> {
    let now = crate::oracle::characteristics::effective_ability(game, source, ability).map(|a| a.rules_text.words);
    // ALLOW(printed, as printed): the ability's printed words, for a line no rule reads.
    now.or_else(|| {
        let card = &game.objects.get(&source)?.card_data;
        crate::objects::card_data::printed_place(&card.abilities, ability).map(|place| card.abilities[place].rules_text.words)
    })
}

/// A frame on one line: its name and mana cost, colors, type line, power and
/// toughness or loyalty, and, for a permanent, who controls it.
fn summary(frame: &EffectiveCharacteristics, shows_controller: bool) -> String {
    let mut parts = vec![match &frame.mana_cost {
        Some(cost) => format!("{} {cost}", frame.name),
        None => frame.name.clone(),
    }];
    parts.push(colors_words(&frame.colors));
    parts.push(type_line(&frame.supertypes, &frame.types, &frame.subtypes));
    if let (Some(power), Some(toughness)) = (frame.power, frame.toughness) {
        parts.push(format!("{power}/{toughness}"));
    }
    if let Some(loyalty) = frame.loyalty {
        parts.push(format!("loyalty {loyalty}"));
    }
    if shows_controller {
        parts.push(format!("{} controls it", player_name(frame.controller)));
    }
    parts.join(" · ")
}

/// A frame's keywords and abilities, one line under its summary: its keywords
/// in `FlagKeyword`'s order, then each ability's words, an ability built as
/// several parts once.
fn abilities_lines(frame: &EffectiveCharacteristics) -> Vec<WhyLine> {
    let keywords = keywords_words(&frame.flag_keywords);
    let abilities = ability_words(&frame.abilities);
    if keywords.is_empty() && abilities.is_empty() {
        return vec![WhyLine::under("No abilities.")];
    }
    let mut lines = Vec::new();
    if !keywords.is_empty() {
        lines.push(WhyLine::under(keywords.join(", ")));
    }
    lines.extend(abilities.into_iter().map(|words| WhyLine::under(format!("“{words}”"))));
    lines
}

/// What changed from `before` to `after`, a phrase each. Every field is named
/// with no `..`, so a field the frame gains does not compile until it says
/// how it changes.
fn changes(before: &EffectiveCharacteristics, after: &EffectiveCharacteristics) -> Vec<String> {
    let EffectiveCharacteristics {
        name,
        mana_cost,
        colors,
        types,
        subtypes,
        supertypes,
        flag_keywords,
        abilities,
        power,
        toughness,
        loyalty,
        controller,
        control_since_turn,
    } = after;
    let mut out = Vec::new();
    if *name != before.name {
        out.push(format!("Name from {} to {name}", before.name));
    }
    if *mana_cost != before.mana_cost {
        out.push(format!("Mana cost from {} to {}", cost_words(&before.mana_cost), cost_words(mana_cost)));
    }
    if *colors != before.colors {
        out.push(format!("Colors from {} to {}", colors_words(&before.colors), colors_words(colors)));
    }
    if (types, subtypes, supertypes) != (&before.types, &before.subtypes, &before.supertypes) {
        let was = type_line(&before.supertypes, &before.types, &before.subtypes);
        out.push(format!("Type line from {was} to {}", type_line(supertypes, types, subtypes)));
    }
    let gained: HashSet<FlagKeyword> = flag_keywords.difference(&before.flag_keywords).copied().collect();
    let lost: HashSet<FlagKeyword> = before.flag_keywords.difference(flag_keywords).copied().collect();
    if !gained.is_empty() {
        out.push(format!("Gains {}", keywords_words(&gained).join(", ")));
    }
    if !lost.is_empty() {
        out.push(format!("Loses {}", keywords_words(&lost).join(", ")));
    }
    let ids = |list: &[AbilityDef]| list.iter().map(|a| a.id).collect::<HashSet<AbilityId>>();
    let (had, has) = (ids(&before.abilities), ids(abilities));
    let gained: Vec<AbilityDef> = abilities.iter().filter(|a| !had.contains(&a.id)).cloned().collect();
    let lost: Vec<AbilityDef> = before.abilities.iter().filter(|a| !has.contains(&a.id)).cloned().collect();
    for words in ability_words(&gained) {
        out.push(format!("Gains “{words}”"));
    }
    for words in ability_words(&lost) {
        out.push(format!("Loses “{words}”"));
    }
    if (*power, *toughness) != (before.power, before.toughness) {
        let was = pt_words(before.power, before.toughness);
        out.push(format!("Power and toughness from {was} to {}", pt_words(*power, *toughness)));
    }
    if *loyalty != before.loyalty {
        out.push(format!("Loyalty from {} to {}", number_words(before.loyalty), number_words(*loyalty)));
    }
    if *controller != before.controller || *control_since_turn != before.control_since_turn {
        out.push(format!(
            "Controller from {} to {}, since turn {control_since_turn} (CR 302.6)",
            player_name(before.controller),
            player_name(*controller)
        ));
    }
    out
}

/// Each ability's words, a paragraph several abilities share once, as
/// `words::display` prints a permanent's: CR 603.11's linked abilities share a
/// paragraph and, when granted, the grant.
fn ability_words(abilities: &[AbilityDef]) -> Vec<&'static str> {
    let mut shown: Vec<(&'static str, Option<u16>, Option<RowId>)> = Vec::new();
    for ability in abilities {
        let part = (ability.rules_text.words, ability.rules_text.paragraph(), ability.id.granting_row());
        if part.1.is_some() && shown.contains(&part) {
            continue;
        }
        shown.push(part);
    }
    shown.into_iter().map(|(words, _, _)| if words.is_empty() { "an ability with no text" } else { words }).collect()
}

fn keywords_words(flags: &HashSet<FlagKeyword>) -> Vec<&'static str> {
    let mut flags: Vec<FlagKeyword> = flags.iter().copied().collect();
    flags.sort();
    flags.into_iter().map(keyword_name).collect()
}

/// Colors in WUBRG order, or colorless.
fn colors_words(colors: &HashSet<Color>) -> String {
    let order = [Color::White, Color::Blue, Color::Black, Color::Red, Color::Green];
    let named: Vec<&str> = order.into_iter().filter(|c| colors.contains(c)).map(color_name).collect();
    if named.is_empty() { "colorless".to_string() } else { named.join(" and ") }
}

fn cost_words(cost: &Option<ManaCost>) -> String {
    cost.as_ref().map_or_else(|| "none".to_string(), ToString::to_string)
}

fn pt_words(power: Option<i32>, toughness: Option<i32>) -> String {
    match (power, toughness) {
        (None, None) => "none".to_string(),
        _ => format!("{}/{}", number_words(power), number_words(toughness)),
    }
}

fn number_words(n: Option<i32>) -> String {
    n.map_or_else(|| "none".to_string(), |n| n.to_string())
}
