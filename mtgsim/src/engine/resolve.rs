use std::borrow::Cow;

use crate::engine::object_filter::{EarlierTargets, TextReferents};
use crate::engine::targeting::FilterIdentity;
use crate::engine::actions::{
    ActionContext, GameAction, ZoneChangeAct,
};
use crate::engine::layers::types::{
    ObjectSet, ContinuousEffect, EffectId, EffectModification, EffectOrigin, Layer, PtValue, Timestamp,
};
use crate::events::cause::{EventCause, GeneratedBy};
use crate::events::event::{EventId, GameEvent, ResolutionStamp};
use crate::engine::announcement::{Announcement, SurvivingMode};
use crate::engine::targeting::{instance_of, ChosenTargets, DeclaredInstances};
use crate::oracle::characteristics::ObjectInformation;
use crate::objects::card_data::AbilityDef;
use crate::types::zones::{ZoneSet, Zone};
use crate::state::battlefield::AttackTarget;
use crate::state::game_state::{GameState, PhaseType, PlannedPhase};
use crate::oracle::x_values::OfferedNumbers;
use crate::state::kept_choices::AnswerScope;
use crate::state::tally::Tally;
use crate::types::card_types::{CardType, CreatureType, Subtype};
use crate::types::colors::Color;
use crate::types::effects::{
    AmountExpr, AnswerFilter, AnsweredBy, ObjectAntecedent, Choice, ChoiceAnswer, ChoiceKind, ChoiceScope, Choosers, ChosenValue,
    Condition,
    CopyException, CopyRoles, CostAnswer,
    DiscardChooser, Duration, Effect, EffectRecipient, ModeIndex, NamedPlayers, ObjectFilter, ObjectValue, PatternFill, PickCount,
    ChoiceTotalBound, PlayerAntecedent, Players, PlayerRef, PlayerSet, EffectPrimitive, ObjectOrPlayerFilter, TargetCount, TurnOrderStart, ValueChoice, ValueIs,
};
use crate::oracle::characteristics::{controls, defending_player_for, get_effective_controller};
use crate::state::replacement_effects::{RegisteredReplacementEffect, ReplacementEffectId};
use crate::state::restrictions::{RegisteredRestriction, RestrictionId};
use crate::types::restriction::RestrictionDef;
use crate::types::costs::Cost;
use crate::types::ids::{ExtraTurnId, ObjectId, ObjectOrPlayer, ObjectOrPlayerId, ObjectRef, PlayerId};
use crate::types::mana::ManaCost;
use crate::types::effects::{AffectedSet, EntersAttacking, ExtraPhasesAfter};
use crate::types::replacement::{EntersAttackingCandidates, EventPattern, ReplacementDef, Rewrite, Uses};
use crate::engine::returns::ReturningObject;
use crate::engine::triggers::binding_reads::TriggerBindingReads;
use crate::types::triggers::{
    CreatingResolution, DelayedProvenance, DelayedTurn, Lki, Referred, RememberedObject, TriggerEvent,
    TriggerTurn,
};
use crate::decision::question::{Question, DecisionOption, TotalBound};
use crate::decision::provider::DecisionProvider;

/// Context passed through effect resolution.
///
/// Tracks the source of the spell/ability, its controller, and resolved
/// targets so that each `EffectPrimitive` knows what it's acting on.
#[derive(Debug, Clone)]
pub struct ResolutionContext {
    /// The resolving stack object — the spell, or for an ability the
    /// ephemeral object CR 608.2n deletes at the end of resolution. What a
    /// prompt or a record names as the thing resolving; what an effect names
    /// as its source is [`Self::effect_source`].
    pub source: ObjectId,
    /// CR 113.7a — for an activated or triggered ability, the permanent whose
    /// ability is resolving, and which existence of it (CR 400.7); `None` for
    /// a spell (whose source is `source`) and for a CR 615.5 rider. "This
    /// permanent" in an ability's text reads this: `EffectPrimitive::Attach` attaches
    /// it and `EffectRecipient::ThisObject` finds it.
    pub ability_source: Option<ObjectRef>,
    /// The player who controls the spell/ability
    pub controller: PlayerId,
    /// What generated the effect this resolution is (CR 113.3, 122.1): what
    /// "triggered abilities you control can't cause" and "a white instant or
    /// sorcery spell causes" read off its cause.
    pub generated_by: GeneratedBy,
    /// What each instance of "target" holds **after** CR 608.2b's re-check —
    /// the survivors, not the announcement. An instance every one of whose
    /// targets went illegal is empty here, and the atom that reads it does
    /// nothing, which is 608.2b's "it won't affect that target".
    pub targets: ChosenTargets,
    /// The event a CR 615.5 rider's replacement or prevention effect applied
    /// to, for a rider and for nothing else.
    ///
    /// `None` on every other resolution, which is what makes
    /// `AmountExpr::ReplacedAmount` and `DamagePrevented` refuse rather than
    /// read a wrong number: a resolving spell has no replaced event, so the
    /// question has no answer rather than a default one.
    pub replaced_event: Option<ReplacedEvent>,
    /// A triggered ability's bound facts, for the resolution of one and for
    /// nothing else (`triggers-architecture.md` §6.3): `TriggerEventObject`,
    /// `TriggerEventPlayer` and `TriggerEventAmount` read it, and refuse outside
    /// a trigger rather than reading a default.
    pub trigger: Option<crate::types::triggers::TriggerBinding>,
}

/// What a CR 615.5 rider may refer to of the event its replacement or
/// prevention effect applied to, captured as the rider is queued.
///
/// The amount is taken from the event as the loop sees it, so a rider queued
/// after a doubler reads the doubled number, and is captured rather than
/// recomputed after the event, which Angel of Suffering's ruling that
/// unpreventable damage still mills needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplacedEvent {
    /// Damage: what the event carried, "that much", and what this application
    /// prevented, "the damage prevented this way" (`AmountExpr::DamagePrevented`).
    ///
    /// The two differ under a partial shield, and under CR 615.12's
    /// unpreventable damage, where `prevented` is 0: Angel of Suffering mills
    /// `amount`, and Reverse Damage gains `prevented`.
    Damage { amount: u64, prevented: u64 },
    /// Any other event that carries a number (`pipeline::event_amount`): life
    /// gained or lost, cards drawn, tokens created, a scry, mana produced.
    Amount(u64),
    /// An event with no number: a zone change, a player losing the game.
    NoAmount,
}

impl ResolutionContext {
    /// A resolution that names nothing — no targets, no replaced event, no
    /// trigger, and no permanent distinct from `source`. What a mana ability's
    /// resolution uses.
    pub fn untargeted(source: ObjectId, controller: PlayerId, generated_by: GeneratedBy) -> Self {
        ResolutionContext {
            source,
            ability_source: None,
            controller,
            generated_by,
            targets: ChosenTargets::NONE,
            replaced_event: None,
            trigger: None,
        }
    }

    /// A mana ability's resolution, activated or triggered (CR 605.3b, 605.4a):
    /// with no stack object, the permanent is both `source` and CR 113.7a's
    /// ability source, and it has no targets (CR 605.1a).
    pub(crate) fn for_mana_ability(
        game: &GameState,
        source: ObjectId,
        controller: PlayerId,
        generated_by: GeneratedBy,
    ) -> Self {
        let mut resolution = ResolutionContext::untargeted(source, controller, generated_by);
        resolution.ability_source = game.object_ref(source);
        resolution
    }

    /// The object this resolution's effects are attributed to: the spell, or
    /// the object that has the ability (CR 113.7), which deals the damage and
    /// gains the life (CR 120.2b, 608.2h) after its stack object is gone. A
    /// rider's is the object whose replacement it is.
    pub fn effect_source(&self) -> ObjectId {
        self.ability_source.map_or(self.source, |r| r.id)
    }

    /// Which resolution this is, as its effect's records name it.
    pub fn stamp(&self) -> ResolutionStamp {
        ResolutionStamp { source: self.source, controller: self.controller }
    }

    /// What every event this resolution proposes is caused by: its effect.
    pub fn cause(&self) -> EventCause {
        EventCause::Effect { resolution: self.stamp(), generated_by: self.generated_by }
    }
}

/// How one answer of a choose step is given: a player asked, or a draw from
/// the game's rng with nobody asked. The step's [`AnsweredBy`], read for
/// one answer as the step runs, its player found.
#[derive(Debug, Clone, Copy)]
enum AnsweringHow {
    /// `is_secret_choice` and `choosing_for_player` are what the question says of itself.
    Asked { chooser: PlayerId, is_secret_choice: bool, choosing_for_player: PlayerId },
    /// `choosing_for_player` is the player reached in turn order, whose own the
    /// answer is ("each player chooses one of their piles at random"), or
    /// nobody for one draw.
    AtRandom { choosing_for_player: Option<PlayerId> },
}

/// One resolution's walk over its effect tree: its place among the instances
/// of "target" the effect declares (the glossary's *cursor*, sense 2), and
/// CR 118.12's answer for the clause after an action. Each resolution makes a
/// fresh one, so a rider never reads its parent's answer
/// (`triggers-architecture.md` §6.2).
#[derive(Debug)]
struct ResolutionWalk {
    instance_cursor: usize,
    /// The modes CR 601.2b chose, which `Condition::ModeChosen` reads; `None`
    /// for an effect with no modes, or resolved with nothing announced.
    chosen_modes: Option<Vec<ModeIndex>>,
    last_cost_answer: Option<CostAnswer>,
    /// The extra turn this resolution's last `TakeExtraTurn` scheduled: what
    /// "that turn" names (Final Fortune; CR 500.7).
    extra_turn: Option<ExtraTurnId>,
    /// While `Effect::Remember`'s instruction runs, the objects and players
    /// its atom was handed.
    remembering: Option<Vec<ObjectOrPlayerId>>,
    /// CR 603.7c — what `Effect::Remember`'s instruction acted on, which a
    /// delayed trigger created after it refers to.
    remembered: Option<Referred>,
    /// The records of the last instruction that took an action, from its
    /// first to the one after its last: CR 603.12's "that action", which a
    /// reflexive trigger made after it asks about.
    last_action: Option<(EventId, EventId)>,
}

impl ResolutionWalk {
    /// Before the effect's first atom: no instance used, no action taken,
    /// and no modes chosen, as for an effect with none.
    fn start() -> Self {
        ResolutionWalk {
            instance_cursor: 0,
            chosen_modes: None,
            last_cost_answer: None,
            extra_turn: None,
            remembering: None,
            remembered: None,
            last_action: None,
        }
    }

    /// [`ResolutionWalk::start`] for an effect whose modes CR 601.2b chose.
    fn start_with_chosen_modes(chosen_modes: Vec<ModeIndex>) -> Self {
        ResolutionWalk { chosen_modes: Some(chosen_modes), ..ResolutionWalk::start() }
    }

    /// What an atom acts on, for an `Effect::Remember` around it.
    fn note_acted_on(&mut self, targets: &[ObjectOrPlayerId]) {
        if let Some(acted_on) = self.remembering.as_mut() {
            acted_on.extend_from_slice(targets);
        }
    }
}

/// What one atom's verb acts on, as [`GameState::recipients_for`] finds it.
enum Recipients<'a> {
    /// Nothing, and the instruction does nothing, not even a player verb's
    /// default player: an attack that has ended, no defending player.
    Nothing,
    /// The objects and players the verb acts on in one instruction (CR
    /// 608.2f), read with `clause`: for a back-reference, the clause that
    /// declared its instance.
    Each { clause: &'a EffectRecipient, found: Cow<'a, [ObjectOrPlayerId]> },
    /// Each object or player with its share of a division: announced with
    /// the targets (CR 601.2d), or chosen as the effect applies (608.2d).
    Divided { clause: &'a EffectRecipient, shares: Vec<(ObjectOrPlayerId, u64)> },
}

impl GameState {
    /// Resolve an effect tree in the given context.
    ///
    /// This is the main entry point for spell/ability resolution.
    /// It recursively walks the `Effect` combinator tree and dispatches
    /// each `EffectPrimitive` to the appropriate game-state mutation.
    ///
    /// A combinator with no arm (`Conditional`, `Optional`, `Modal`, `ForEach`,
    /// `Repeat`) returns `Err` naming it rather than silently doing nothing.
    pub fn resolve_effect(
        &mut self,
        effect: &Effect,
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
    ) -> Result<(), String> {
        // Nothing was announced for a bare effect — CR 615.5's rider, or a
        // test that staged `ctx` by hand — so a `SameTargetInstanceAs` atom reads its
        // clause off the tree (`DeclaredInstances::Effect`). The stack's path
        // is [`Self::resolve_effect_with_announced_targets`].
        let mut walk = ResolutionWalk::start();
        self.resolve_effect_at(effect, ctx, dp, DeclaredInstances::Effect(effect), &mut walk)
    }

    /// [`Self::resolve_effect`] for a spell or ability leaving the stack.
    ///
    /// `announced` is the entry's CR 601.2b–c record, so an atom finds its own
    /// targets by the index the announcement filled and nothing is derived
    /// from the tree — see `DeclaredInstances`. `ctx.targets` holds the
    /// effect's own survivors, and `modes` each chosen mode with its own: none
    /// for an effect with no modes.
    ///
    /// Returns CR 118.12's last answer, which CR 603.2h's writer reads: an
    /// action declined is not an action taken.
    pub fn resolve_effect_with_announced_targets(
        &mut self,
        effect: &Effect,
        announced: &Announcement,
        modes: &[SurvivingMode<'_>],
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
    ) -> Result<Option<CostAnswer>, String> {
        // Only the node at the root was announced for (`Effect::modal`); any
        // other finds no modes, and is refused rather than taken as none.
        let (mut walk, declared) = match announced {
            Announcement::Modes(_) if effect.modal().is_some() => (
                ResolutionWalk::start_with_chosen_modes(modes.iter().map(|mode| mode.chosen.mode).collect()),
                DeclaredInstances::Modes(modes),
            ),
            Announcement::Targets(own) if effect.modal().is_none() => (ResolutionWalk::start(), DeclaredInstances::Announced(own)),
            _ => {
                return Err(format!(
                    "{:?}'s announcement is not of its effect's shape: modes for a modal effect, targets for any other",
                    ctx.source
                ));
            }
        };
        self.resolve_effect_at(effect, ctx, dp, declared, &mut walk)?;
        Ok(walk.last_cost_answer)
    }

    /// [`Self::resolve_effect`]'s body, carrying the walk, which keeps the
    /// records of each instruction that takes an action: an atom, or a "you
    /// may" around one, declined or not. Making a delayed trigger takes none.
    fn resolve_effect_at(
        &mut self,
        effect: &Effect,
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
        declared: DeclaredInstances<'_>,
        walk: &mut ResolutionWalk,
    ) -> Result<(), String> {
        let takes_an_action = match effect {
            Effect::Instruction(EffectPrimitive::CreateDelayedTrigger(_), _) => false,
            Effect::Instruction(..) | Effect::Optional { .. } => true,
            Effect::Sequence(_)
            | Effect::Replacement(_)
            | Effect::Restriction(_)
            | Effect::CostModification(_)
            | Effect::TriggerMultiplier(_)
            | Effect::Conditional(..)
            | Effect::FunctionsIn(..)
            | Effect::Triggered(_)
            | Effect::Remember(_)
            | Effect::Modal { .. }
            | Effect::ForEach(..)
            | Effect::Repeat(..) => false,
        };
        let from = self.events.next_seq();
        let result = self.resolve_effect_step(effect, ctx, dp, declared, walk);
        if takes_an_action {
            walk.last_action = Some((from, self.events.next_seq()));
        }
        result
    }

    /// Whether `effect`'s own words read a choice no choose step of this
    /// resolution has made: an instruction's verb and what it acts on, an
    /// "if"'s condition, a "may"'s player and the one instruction it
    /// offers, a loop's count or set. A choose step reads the amounts it
    /// needs before it can ask; a missing chooser or name among what it
    /// chooses from it finds itself, and what it then leaves is the absence
    /// the steps after it read.
    fn reads_a_choice_never_made(&self, effect: &Effect, ctx: &ResolutionContext) -> bool {
        use crate::engine::choice_dependencies::{amount_reads, amounts_a_choice_reads, atom_reads, condition_reads, object_set_reads, player_ref_reads};
        let never_made = |dependencies: crate::engine::choice_dependencies::ChoiceDependencies| {
            dependencies.iter().any(|dependency| self.answers_for(dependency.kind, dependency.scope, ctx).is_none())
        };
        match effect {
            Effect::Instruction(EffectPrimitive::Choose { value, .. }, _) => never_made(amounts_a_choice_reads(value)),
            Effect::Instruction(primitive, recipient) => never_made(atom_reads(primitive, recipient)),
            Effect::Conditional(condition, _) => never_made(condition_reads(condition)),
            // "You may draw that many cards": a "may" on one instruction
            // that won't happen is no choice to offer.
            Effect::Optional { chooser, effect: offered } => {
                never_made(player_ref_reads(chooser)) || (matches!(offered.as_ref(), Effect::Instruction(..)) && self.reads_a_choice_never_made(offered, ctx))
            }
            Effect::ForEach(over, _) => never_made(object_set_reads(over)),
            Effect::Repeat(times, _) => never_made(amount_reads(times)),
            Effect::Sequence(_)
            | Effect::Replacement(_)
            | Effect::Restriction(_)
            | Effect::CostModification(_)
            | Effect::TriggerMultiplier(_)
            | Effect::FunctionsIn(..)
            | Effect::Triggered(_)
            | Effect::Remember(_)
            | Effect::Modal(_) => false,
        }
    }

    /// One instruction of [`Self::resolve_effect_at`]'s walk. An atom's verb
    /// acts on what [`Self::recipients_for`] finds.
    fn resolve_effect_step(
        &mut self,
        effect: &Effect,
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
        declared: DeclaredInstances<'_>,
        walk: &mut ResolutionWalk,
    ) -> Result<(), String> {
        // CR 608.2b — "any part of the effect that requires that information
        // won't happen": a step whose own words read a choice that was never
        // made does nothing, asked here so an amount or a player word never
        // meets the missing name midway. Its targets were announced all the
        // same (CR 601.2c), so the instances after it are read past them.
        if self.reads_a_choice_never_made(effect, ctx) {
            match effect {
                // An "if" that cannot be read is an "if" that is false: it
                // leaves the answer before it for the "if you didn't" after
                // it, and its instances as a false one does.
                Effect::Conditional(condition, inner) => {
                    if !condition.names_a_casting_choice() {
                        walk.instance_cursor += inner.target_instances().len();
                    }
                }
                Effect::Optional { .. } => {
                    walk.instance_cursor += effect.target_instances().len();
                    walk.last_cost_answer = Some(CostAnswer::Doesnt);
                }
                // CR 118.12: an action that could not be started.
                Effect::Instruction(..) => {
                    walk.instance_cursor += effect.target_instances().len();
                    walk.last_cost_answer = Some(CostAnswer::Cant);
                }
                Effect::ForEach(..) | Effect::Repeat(..) => walk.instance_cursor += effect.target_instances().len(),
                Effect::Sequence(_)
                | Effect::Replacement(_)
                | Effect::Restriction(_)
                | Effect::CostModification(_)
                | Effect::TriggerMultiplier(_)
                | Effect::FunctionsIn(..)
                | Effect::Triggered(_)
                | Effect::Remember(_)
                | Effect::Modal(_) => {}
            }
            return Ok(());
        }
        // Every atom takes its action, which is CR 118.12's "started to pay"
        // for the clause after it. One whose words need the one answer says
        // so before it acts, where a walk left several: the registry's test
        // refuses such a card, and this is that refusal for one it never saw.
        if let Effect::Instruction(primitive, recipient) = effect {
            for dependency in crate::engine::choice_dependencies::atom_reads(primitive, recipient).those_needing_exactly_one_answer() {
                self.the_single_answer(dependency.kind, dependency.scope, ctx)?;
            }
            walk.last_cost_answer = Some(CostAnswer::Does);
        }
        match effect {
            Effect::Instruction(primitive, recipient) => match self.recipients_for(primitive, recipient, declared, walk, ctx, dp)? {
                Recipients::Nothing => Ok(()),
                Recipients::Each { clause, found } => self.resolve_primitive(primitive, clause, &found, ctx, dp, walk),
                Recipients::Divided { clause, shares } => self.resolve_divided(primitive, clause, &shares, ctx, dp, walk),
            },

            Effect::Sequence(effects) => {
                for sub in effects {
                    self.resolve_effect_at(sub, ctx, dp, declared, walk)?;
                }
                Ok(())
            }

            // CR 614.1a. A static replacement ability is `gather`'s, so this is one a
            // resolution creates, which needs the duration CR 614.3 gives it: loud,
            // since `CreateReplacement` and `Regenerate` are the arms that carry one.
            Effect::Replacement(_) => Err(
                "a replacement effect created by a resolution needs a CR 614.3 \
                 duration, which `Effect::Replacement` does not carry. Use \
                 `EffectPrimitive::CreateReplacement`, which takes a `Duration` \
                 argument. A static ability's replacement effect does not \
                 resolve at all — put it on an `AbilityType::Static` ability and \
                 `engine::replacement::gather` will find it. For CR 701.19a's \
                 regeneration shield, use `EffectPrimitive::Regenerate`."
                    .to_string(),
            ),

            // CR 101.2's twin of the arm above, loud for the same reason: a static
            // "can't" is `is_prohibited`'s, and a resolution's needs the scope CR
            // 608.2c leaves to a reader (`cant-effects-architecture.md` §9 finding 1).
            Effect::Restriction(_) => Err(
                "a \"can't\" effect created by a resolution needs a duration, \
                 which `Effect::Restriction` does not carry. CR 608.2c makes the \
                 scope unrecoverable from the restriction's own text, so it has \
                 to be authored: use `EffectPrimitive::Restrict`, which takes a \
                 `Duration` argument. A static ability's restriction does not \
                 resolve at all — put it on an `AbilityType::Static` ability and \
                 `engine::restriction::is_prohibited` will find it."
                    .to_string(),
            ),

            // CR 601.2f's twin: a static cost effect is read off the effective list
            // when a cost is determined and never resolves; one a *resolution*
            // creates needs a CR 611.2a duration this carries none of
            // (`cost-architecture.md` §3.10).
            Effect::CostModification(_) => Err(
                "a cost modification created by a resolution needs a CR 611.2a \
                 duration, which `Effect::CostModification` does not carry. A \
                 static ability's cost effect does not resolve at all — put it on \
                 an `AbilityType::Static` ability and \
                 `engine::cost_determination::cost_modifications_for` will find it at CR 601.2f."
                    .to_string(),
            ),

            // CR 603.2d's: a multiplier is read off the effective list as the
            // dispatch queues, and never resolves.
            Effect::TriggerMultiplier(_) => Err(
                "a trigger multiplier is a static ability's, read off its source's \
                 effective ability list as the dispatch queues what a window \
                 triggered; it does not resolve. Put it on an `AbilityType::Static` \
                 ability."
                    .to_string(),
            ),

            // CR 113.6b's statement wraps an ability's whole effect and never
            // resolves; a trigger's binding carries it for the re-check before.
            Effect::FunctionsIn(..) => Err(
                "`Effect::FunctionsIn` states where an ability functions, at its effect's root; it does not resolve, and a triggered ability's binding carries it for the resolution's check before its effect."
                    .to_string(),
            ),

            // An "if" inside a resolving effect, read as the atom is reached (CR
            // 608.2c's order); CR 603.4's intervening "if" is the def's field,
            // `resolve_taken`'s. "If you do … if you don't …" reads one answer.
            Effect::Conditional(condition, inner) => {
                if self.resolution_condition_holds(condition, ctx, walk)? {
                    let answer = walk.last_cost_answer;
                    self.resolve_effect_at(inner, ctx, dp, declared, walk)?;
                    walk.last_cost_answer = answer;
                } else if !condition.names_a_casting_choice() {
                    // Its targets were announced all the same (CR 601.2c), so
                    // the instances after it are read past them.
                    walk.instance_cursor += inner.target_instances().len();
                }
                Ok(())
            }

            // What reaches the stack is a trigger's inner effect with its binding,
            // and a spell cannot carry a triggered ability (CR 603.1), so reaching
            // here is a wiring error.
            Effect::Triggered(_) => Err(format!(
                "a triggered ability reached resolution as an effect of {:?}; `Effect::Triggered` belongs on an `AbilityType::Triggered` ability and is read by `engine::triggers`",
                ctx.source
            )),

            // CR 603.5 — "you may" is chosen as the effect resolves. The answer
            // is the choice: declined is `Doesnt`, and taken is the action's
            // own, with a `Cant` becoming `Doesnt`, since CR 118.3 lets no
            // player pay a cost they can't.
            Effect::Optional { chooser, effect: inner } => {
                // CR 118.12's payment, and "any player may" asked of each in
                // turn until one pays (CR 101.4).
                if let Effect::Instruction(EffectPrimitive::Pay { mana, others }, _) = inner.as_ref() {
                    let payers = match chooser {
                        PlayerRef::AnyPlayer => self.players_in_game_apnap(),
                        one => vec![self.player_the_instruction_names(one, &[], ctx, dp)?],
                    };
                    let mut answer = CostAnswer::Doesnt;
                    for payer in payers {
                        if self.offer_payment(payer, mana.as_ref(), others, ctx, dp)? {
                            answer = CostAnswer::Does;
                            break;
                        }
                    }
                    walk.last_cost_answer = Some(answer);
                    return Ok(());
                }
                let chooser = self.player_the_instruction_names(chooser, &[], ctx, dp)?;
                let question = Question::ApplyOptionalEffect { source: ctx.source };
                if !crate::decision::ask::ask_yes_or_no(question, dp, self, chooser, ctx.source) {
                    // Its targets were announced all the same, so the instances
                    // after it are read past them.
                    walk.instance_cursor += inner.target_instances().len();
                    walk.last_cost_answer = Some(CostAnswer::Doesnt);
                    return Ok(());
                }
                walk.last_cost_answer = None;
                self.resolve_effect_at(inner, ctx, dp, declared, walk)?;
                walk.last_cost_answer = Some(match walk.last_cost_answer {
                    Some(CostAnswer::Cant | CostAnswer::Doesnt) => CostAnswer::Doesnt,
                    Some(CostAnswer::Does) | None => CostAnswer::Does,
                });
                Ok(())
            }

            // CR 603.7c — what this instruction acts on is "that card" for a
            // delayed trigger created after it, read back off the records it
            // performed once it has.
            Effect::Remember(inner) => {
                let Effect::Instruction(primitive, _) = inner.as_ref() else {
                    return Err(format!(
                        "`Effect::Remember` on {:?} marks {:?}, which is not one instruction",
                        ctx.source, inner
                    ));
                };
                if walk.remembered.is_some() {
                    return Err(format!("{:?} remembers a second instruction; a resolution remembers one", ctx.source));
                }
                let mark = self.events.next_seq();
                walk.remembering = Some(Vec::new());
                let result = self.resolve_effect_at(inner, ctx, dp, declared, walk);
                let acted_on = walk.remembering.take().unwrap_or_default();
                result?;
                walk.remembered = Some(self.remembered_since(primitive, &acted_on, ctx, mark));
                Ok(())
            }

            // CR 700.2: the chosen modes in printed order and no others, as
            // though the spell were printed with only those (700.2c, 700.2d).
            // A mode is its own instance scope: it resolves against its own
            // announcement and survivors, its cursor from its first instance.
            Effect::Modal(node) => {
                let DeclaredInstances::Modes(modes) = declared else {
                    return Err(format!(
                        "{:?} reached a modal effect with no modes announced for it; a modal spell or ability resolves from the stack with its CR 601.2b record, and its node at its root",
                        ctx.source
                    ));
                };
                for surviving in modes {
                    let chosen = surviving.chosen;
                    let mode = node
                        .mode(chosen.mode)
                        .ok_or_else(|| format!("{:?} chose mode {}, which its effect does not print", ctx.source, chosen.mode))?;
                    let in_mode = ResolutionContext { targets: surviving.survivors.clone(), ..ctx.clone() };
                    let cursor = std::mem::replace(&mut walk.instance_cursor, 0);
                    self.resolve_effect_at(&mode.effect, &in_mode, dp, DeclaredInstances::Announced(&chosen.targets), walk)?;
                    walk.instance_cursor = cursor;
                }
                Ok(())
            }

            Effect::ForEach(_, _) => {
                Err("ForEach effects not yet implemented".to_string())
            }

            Effect::Repeat(_, _) => {
                Err("Repeat effects not yet implemented".to_string())
            }
        }
    }

    /// What an atom's verb acts on: the one route from an atom's recipient
    /// to the objects and players its verb reaches, so a verb reads its slice
    /// and never its recipient to find them.
    ///
    /// **Where an atom's own instance is indexed.** Each atom is handed its
    /// instance as a flat slice, so no primitive can reach a neighboring
    /// instance's targets, and an atom whose instance fizzled is handed an
    /// empty one rather than the spell's first (CR 608.2b). A player an
    /// instruction names beside its recipient ("that player" as a payer, an
    /// edict's chooser, "until that enchantment leaves") reads its own
    /// instance where it is named.
    fn recipients_for<'a>(
        &mut self,
        primitive: &EffectPrimitive,
        recipient: &'a EffectRecipient,
        declared: DeclaredInstances<'a>,
        walk: &mut ResolutionWalk,
        ctx: &'a ResolutionContext,
        dp: &dyn DecisionProvider,
    ) -> Result<Recipients<'a>, String> {
        let each = |found: Vec<ObjectOrPlayerId>| Ok(Recipients::Each { clause: recipient, found: Cow::Owned(found) });
        match recipient {
            // "That creature", "that player": not an instance of "target" but
            // a fact bound at dispatch — empty when CR 603.6 finds nothing.
            EffectRecipient::TriggerEventObject(_) | EffectRecipient::TriggerEventPlayer | EffectRecipient::Referenced => {
                each(self.bound_targets(recipient, ctx)?)
            }
            // "The player or planeswalker it's attacking", "defending player":
            // read as the instruction applies. Once its creature attacks
            // nothing, there is nothing to act on, and the instruction does
            // nothing rather than reaching a primitive's default player.
            EffectRecipient::AttackedBy(creature) => {
                let attacked = self.attacked_by(*creature, ctx);
                if attacked.is_empty() {
                    return Ok(Recipients::Nothing);
                }
                each(attacked)
            }
            EffectRecipient::DefendingPlayer(creature) => match self.defending_player_of(*creature, ctx) {
                Some(defending) => each(vec![ObjectOrPlayerId::Player(defending)]),
                None => Ok(Recipients::Nothing),
            },
            // "Each player", "you and that player": every player the group names,
            // in APNAP order (CR 101.4). Only a verb that says what several
            // players at once means takes it: a draw is one instruction per
            // player (CR 121.2c); damage to them, or a loss of life, is one
            // event, a member each.
            EffectRecipient::EachOf(group) => {
                if !matches!(primitive, EffectPrimitive::DrawCards(_) | EffectPrimitive::DealDamage { .. } | EffectPrimitive::LoseLife(_)) {
                    return Err(format!(
                        "{:?} on {:?} is not built for {:?}; a draw, damage and a life loss are",
                        recipient, ctx.source, primitive
                    ));
                }
                each(self.players_in(group, ctx)?.into_iter().map(ObjectOrPlayerId::Player).collect())
            }
            // "That creature and this creature": each member found as it would
            // be alone, and every object they find acted on in one instruction
            // (CR 608.2f).
            EffectRecipient::AllOf(members) => {
                let mut found: Vec<ObjectOrPlayerId> = Vec::new();
                for member in members {
                    for target in self.resolve_group_member(member, ctx)? {
                        if !found.contains(&target) {
                            found.push(target);
                        }
                    }
                }
                each(found)
            }
            // "This creature": no instance of "target" either (CR 113.7a), and
            // empty when the source is no longer the object the ability is of.
            EffectRecipient::ThisObject => each(self.this_object(ctx).map(ObjectOrPlayerId::Object).into_iter().collect()),
            // "Each [permanent]": every permanent the filter matches as the
            // instruction applies (CR 611.2c's set), acted on in one
            // instruction (CR 608.2f).
            EffectRecipient::FilteredPermanents(filter) => {
                each(self.permanents_matching(filter, ctx)?.into_iter().map(ObjectOrPlayerId::Object).collect())
            }
            // CR 608.2d — objects a player chooses as the effect applies,
            // checked against the verb's own event (CR 101.2), so a "can't"
            // removes a candidate rather than refusing a choice.
            EffectRecipient::ChosenBy(choice) => each(self.choose_as_it_applies(primitive, choice, declared, walk, ctx, dp)?),
            EffectRecipient::Choose(..) => {
                Err(format!("{recipient:?} on {:?} is a question's label: a card chooses objects with a choose step", ctx.source))
            }
            // "It", "that player": what a choose step of this resolution kept.
            EffectRecipient::TheChosen(kind) => self.kept_as_recipients(recipient, *kind, AnswerScope::LatestChoice, ctx),
            EffectRecipient::ChosenThisWay(kind) => self.kept_as_recipients(recipient, *kind, AnswerScope::AllChoices, ctx),
            _ => match instance_of(recipient, declared, &mut walk.instance_cursor) {
                // The atom that declared the division acts by the shares;
                // a later one naming its instance ("each of those
                // creatures") reads the targets alone, as `clause` does.
                Some((ix, clause)) if recipient.is_divided() => Ok(Recipients::Divided {
                    clause,
                    shares: shares_of_surviving_targets(declared.division(ix), ctx.targets.instance(ix), ctx)?,
                }),
                Some((ix, clause)) => Ok(Recipients::Each { clause, found: Cow::Borrowed(ctx.targets.instance(ix)) }),
                // `Instance(ix)` naming a clause that does not exist: a
                // card-authoring error, loud rather than silently
                // targetless. `cards::registry`'s own test refuses one at
                // registration, so this is the belt to that's braces.
                None if matches!(recipient, EffectRecipient::SameTargetInstanceAs(_)) => Err(format!(
                    "{:?} on {:?} names an instance of \"target\" the effect never declared (CR 115.3)",
                    recipient, ctx.source
                )),
                // NoneNamed, Controller, the other filtered sweeps, Host —
                // none names an object.
                None => each(Vec::new()),
            },
        }
    }

    /// The engine's half of a choose step for objects (the card's half is
    /// `authoring::choose_objects`), CR 608.2d:
    /// `chooser` picks from what the filter matches now, or with no chooser
    /// the picks are drawn at random; for a division the chooser then splits
    /// the amount among the picks, at least one each. "Distribute three
    /// counters among any number of creatures" places all three, so a
    /// division takes at least one object while there is one, and no more
    /// than the amount; fewer than the most is the player's (CR 608.2d). The
    /// picks, and each one's share when an amount was divided.
    ///
    /// The candidates are the filter's, as a target's are: the choice is made
    /// before the verb, and a "can't" on the verb is checked as it acts, so
    /// "choose a creature; put a counter on it" may choose one that can't
    /// have counters put on it. An edict's pick differs because the pick is
    /// the sacrifice, and CR 701.21a lets no player sacrifice what can't be
    /// sacrificed. `filter` holds no name a choose step kept: its caller
    /// wrote each in. `asked_as` names the choice in an error.
    fn pick_objects(
        &mut self,
        asked_as: &EffectRecipient,
        filter: &ObjectOrPlayerFilter,
        count: &TargetCount,
        total: Option<&ChoiceTotalBound>,
        chooser: Option<PlayerId>,
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
    ) -> Result<Option<(Vec<ObjectOrPlayerId>, Vec<u64>)>, String> {
        // "Choose a player" is a choose step's own kind (`ChoosePlayer`), and
        // "another" reads the targets an announcement chose before it, which
        // a choice has none of.
        if matches!(filter, ObjectOrPlayerFilter::Player(_) | ObjectOrPlayerFilter::Any | ObjectOrPlayerFilter::Another(_)) {
            return Err(format!("{asked_as:?} on {:?} is not built: a choice here names objects", ctx.source));
        }
        let candidates = crate::oracle::legality::enumerate_legal_selections_excluding(
            self,
            filter,
            Some(ctx.source),
            ctx.controller,
            self.filter_identity_for(ctx),
        );
        let amount = |amount: &AmountExpr| self.evaluate_amount(amount, ctx, None);
        let TargetCount::Divided(divided) = count else {
            let bounds = count.bounds(&amount)?;
            let most = bounds.most.min(candidates.len());
            let chosen = match (chooser, total) {
                (Some(player), None) => {
                    crate::decision::ask::ask_choose_without_targeting(dp, self, player, ctx.source, &candidates, bounds.fewest.min(most), most)
                }
                (Some(player), Some(total)) => {
                    let total_bound = self.total_limit_as_read(total, ctx)?;
                    let object_contributions_to_total = self.each_candidates_number(&candidates, total.value);
                    let bounds = (bounds.fewest.min(most), most);
                    // Open: a secret choice of objects errs before it asks.
                    let (is_secret_choice, choosing_for_player) = (false, player);
                    // CR 608.2d: with no pick inside the limit the choice
                    // cannot be made, which is a choice never made.
                    let Some(picked) = crate::decision::ask::ask_choose_objects_with_a_total(
                        dp,
                        self,
                        player,
                        ctx.source,
                        is_secret_choice,
                        choosing_for_player,
                        total.value,
                        total_bound,
                        &object_contributions_to_total,
                        bounds,
                    ) else {
                        return Ok(None);
                    };
                    picked.into_iter().map(ObjectOrPlayerId::Object).collect()
                }
                (None, Some(_)) => return Err(format!("{asked_as:?} on {:?} draws objects at random under a total, which no card prints", ctx.source)),
                // "Choose a creature at random": as many as the text says.
                (None, None) if bounds.fewest == bounds.most => {
                    self.random_indices(candidates.len(), most).into_iter().map(|index| candidates[index]).collect()
                }
                (None, None) => {
                    return Err(format!("{asked_as:?} on {:?} draws a number of objects at random that its text leaves open", ctx.source));
                }
            };
            return Ok(Some((chosen, Vec::new())));
        };
        if total.is_some() {
            return Err(format!("{asked_as:?} on {:?} divides among objects chosen under a total, which no card prints", ctx.source));
        }
        let Some(player) = chooser else {
            return Err(format!("{asked_as:?} on {:?} divides at random, which no card prints", ctx.source));
        };
        let total = amount(&divided.total)?;
        let among = divided.among.bounds(&amount)?;
        let most = among.most.min(total as usize).min(candidates.len());
        let chosen = crate::decision::ask::ask_choose_without_targeting(dp, self, player, ctx.source, &candidates, among.fewest.max(1).min(most), most);
        let shares = if chosen.is_empty() {
            Vec::new()
        } else {
            crate::decision::ask::ask_divide_among_recipients(dp, self, player, ctx.source, &chosen, total)
        };
        Ok(Some((chosen, shares)))
    }

    /// What `total` says a pick must add up to, with its amount read as the
    /// step runs (CR 608.2h). "Less than 5" is 4 or less, a total being a
    /// whole number.
    fn total_limit_as_read(&self, total: &ChoiceTotalBound, ctx: &ResolutionContext) -> Result<TotalBound, String> {
        let amount = i64::try_from(self.evaluate_amount(total.is.amount(), ctx, None)?).unwrap_or(i64::MAX);
        match &total.is {
            ValueIs::AtMost(_) => Ok(TotalBound::AtMost(amount)),
            ValueIs::LessThan(_) => Ok(TotalBound::AtMost(amount - 1)),
            ValueIs::AtLeast(_) => Ok(TotalBound::AtLeast(amount)),
            // Whether any pick adds up to one number exactly is a search,
            // where the other three are decided by the pick furthest inside.
            ValueIs::Exactly(_) => Err(format!("a pick whose total is exactly a number, on {:?}, is not built: no card prints one", ctx.source)),
        }
    }

    /// `of` each of `candidates`, as the layers give it now (CR 608.2h). An
    /// object with no such number adds nothing (CR 107.2), and a negative
    /// one is kept as it is (CR 107.1b).
    fn each_candidates_number(&self, candidates: &[ObjectOrPlayerId], of: ObjectValue) -> Vec<(ObjectId, i64)> {
        let number = |id: ObjectId| match of {
            ObjectValue::Power => crate::oracle::characteristics::get_effective_power(self, id),
            ObjectValue::Toughness => crate::oracle::characteristics::get_effective_toughness(self, id),
        };
        candidates
            .iter()
            .filter_map(|candidate| match candidate {
                ObjectOrPlayerId::Object(id) => Some((*id, i64::from(number(*id).unwrap_or(0)))),
                ObjectOrPlayerId::Player(_) => None,
            })
            .collect()
    }

    /// [`EffectPrimitive::Choose`]: make the choice `choosers` describes, and keep
    /// it for the steps after this one (`state::kept_choices`).
    ///
    /// **One answer** is asked of the player `choosers` names, or drawn at
    /// random. With no one to ask, nothing left to choose, or a choice it
    /// reads never made, the choice is never made, and the step keeps that:
    /// a step that reads it does not happen (CR 608.2b). Objects with none
    /// to choose among are an answer all the same, one that chose nothing.
    ///
    /// **Players in turn order** are asked one after another: each player of
    /// the group still in the game, from the player it starts with (CR 101.4,
    /// 608.2e, 701.38a):
    /// each player for themselves, or the one player `choosers` names once for
    /// each ("for each player, choose friend or foe"), or an answer drawn at
    /// random for each ("each player chooses one of their piles at random"),
    /// each answer kept for the player reached. The choice is opened with no answers before the
    /// first question and each answer is added as it is given, so a later
    /// question reads the answers before it (CR 101.4b). A step that asks
    /// nobody has still made its choice: what it chose is nothing at all, so
    /// "the rest" is everything.
    ///
    /// **A step that excludes previous choices** is offered nothing an
    /// earlier step of its kind chose since the last one that did not, nor
    /// what an earlier player it asked chose; its record goes beside theirs.
    ///
    /// **A secret step** asks each question with its `is_secret_choice` set.
    fn choose_and_keep(
        &mut self,
        value: &ValueChoice,
        choosers: &Choosers,
        excludes_previous_choices: bool,
        is_secret_choice: bool,
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
        walk: &mut ResolutionWalk,
    ) -> Result<(), String> {
        let kind = value.kind();
        if excludes_previous_choices && kind == ChoiceKind::Number {
            return Err(format!(
                "{:?} chooses a number other than those chosen, which is not built: a number is asked as a range",
                ctx.source
            ));
        }
        // A choice of objects is asked as `ChooseWithoutTargeting`, whose
        // question has no `is_secret_choice` to say it is secret, and no
        // `choosing_for_player` to say whom the answer is for.
        if is_secret_choice && kind == ChoiceKind::Objects {
            return Err(format!("{:?} chooses objects secretly, which is not built: their question cannot say it is secret", ctx.source));
        }

        // The one player `choosers` names, found once: the step's one chooser, or
        // the one who answers for each player asked in turn order. With nobody
        // to name, the choice is never made.
        let named_chooser = match &choosers.answered_by {
            AnsweredBy::AtRandom | AnsweredBy::EachPlayerForThemselves => None,
            AnsweredBy::Player(named) => match self.chooser_named_by(named, walk, ctx)? {
                Some(player) => Some(player),
                None => return self.keep_choice(kind, None, excludes_previous_choices, ctx),
            },
        };
        let Some(in_turn_order) = &choosers.in_turn_order else {
            if choosers.answered_by == AnsweredBy::EachPlayerForThemselves {
                return Err(format!("{:?} has each player choose for themselves, and names no players to ask", ctx.source));
            }
            let answering = match named_chooser {
                Some(chooser) => AnsweringHow::Asked { chooser, is_secret_choice, choosing_for_player: chooser },
                None => AnsweringHow::AtRandom { choosing_for_player: None },
            };
            let chosen = self.choose_value(value, excludes_previous_choices, answering, ctx, dp)?;
            let answers = chosen.map(|chosen| vec![ChoiceAnswer { choosing_for_player: named_chooser, value: chosen }]);
            return self.keep_choice(kind, answers, excludes_previous_choices, ctx);
        };
        if in_turn_order.is_a_vote && choosers.answered_by == AnsweredBy::AtRandom {
            return Err(format!("{:?} draws votes at random, and a vote is each voter's own (CR 701.38a)", ctx.source));
        }
        if named_chooser.is_some() && kind == ChoiceKind::Objects {
            return Err(format!(
                "{:?} chooses objects for each player, which is not built: their question cannot say whom each answer is for",
                ctx.source
            ));
        }
        let start = self.first_player_asked(&in_turn_order.starting_with, ctx)?;
        let players = self.players_in_turn_order_from(&in_turn_order.players, start, ctx)?;
        self.keep_choice(kind, Some(Vec::new()), excludes_previous_choices, ctx)?;
        for player in players {
            let answering = match choosers.answered_by {
                AnsweredBy::AtRandom => AnsweringHow::AtRandom { choosing_for_player: Some(player) },
                _ => AnsweringHow::Asked { chooser: named_chooser.unwrap_or(player), is_secret_choice, choosing_for_player: player },
            };
            // The group is read again as each player is reached (CR 104.3a:
            // one who has left makes no choice, and nobody chooses for
            // them). Nothing lets a player leave between two questions of
            // one step yet, so no board reaches this.
            if !self.in_game(player) || named_chooser.is_some_and(|chooser| !self.in_game(chooser)) {
                continue;
            }
            let chosen = match answering {
                AnsweringHow::Asked { chooser, is_secret_choice, choosing_for_player } if in_turn_order.is_a_vote => {
                    self.cast_vote(value, excludes_previous_choices, chooser, is_secret_choice, choosing_for_player, ctx, dp)?
                }
                _ => self.choose_value(value, excludes_previous_choices, answering, ctx, dp)?,
            };
            if let Some(chosen) = chosen {
                let source = ctx.source;
                self.resolving_to_keep_on(ctx)?
                    .choices
                    .add_answer_to_latest_choice(kind, ChoiceAnswer { choosing_for_player: Some(player), value: chosen })
                    .map_err(|error| format!("{source:?}: {error}"))?;
            }
        }
        Ok(())
    }

    /// The player asked first in turn order: the active player, or the one
    /// player the card names ("starting with you"), read as the step runs. A
    /// player who has left the game keeps their seat, so asking from them
    /// starts with the next player after them.
    fn first_player_asked(&self, starting_with: &TurnOrderStart, ctx: &ResolutionContext) -> Result<PlayerId, String> {
        match starting_with {
            TurnOrderStart::ActivePlayer => Ok(self.active_player),
            TurnOrderStart::Named(named) => match self.players_named_by(named, ctx)?.as_deref() {
                Some([one]) => Ok(*one),
                _ => Err(format!("{named:?} names no one player for {:?} to ask first", ctx.source)),
            },
        }
    }

    /// The players of `group`, from `start` in turn order (CR 701.38a), as
    /// [`Self::players_in`] reads them.
    fn players_in_turn_order_from(&self, group: &Players, start: PlayerId, ctx: &ResolutionContext) -> Result<Vec<PlayerId>, String> {
        let mut players = self.players_in(group, ctx)?;
        players.sort_by_key(|&player| self.turn_order_index_from(start, player));
        Ok(players)
    }

    /// Every value chosen as `kind` since the last step of `kind` that did
    /// not exclude previous choices, the answers of the players this step
    /// asked before among them: what a step that excludes them is not
    /// offered.
    fn previously_chosen_values(&self, kind: ChoiceKind, ctx: &ResolutionContext) -> Vec<ChosenValue> {
        let answers = self.resolving_for(ctx).and_then(|resolving| resolving.choices.answers(kind, AnswerScope::AllChoices)).unwrap_or_default();
        answers.into_iter().map(|answer| answer.value.clone()).collect()
    }

    /// One answer to `value`, asked or drawn at random as `answering` says.
    /// `None` when there is nothing left to choose, no pick inside a total's
    /// limit, or a choice it reads was never made.
    fn choose_value(
        &mut self,
        value: &ValueChoice,
        excludes_previous_choices: bool,
        answering: AnsweringHow,
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
    ) -> Result<Option<ChosenValue>, String> {
        let source = ctx.source;
        let (asked, choosing_for_player) = match answering {
            AnsweringHow::Asked { chooser, is_secret_choice, choosing_for_player } => (Some((chooser, is_secret_choice, choosing_for_player)), Some(choosing_for_player)),
            AnsweringHow::AtRandom { choosing_for_player } => (None, choosing_for_player),
        };
        // "At random" is printed for a player, for objects and for a pile. No
        // card draws any other value at random, so each other errs.
        let asked_of = move |what: &str| asked.ok_or_else(|| format!("{source:?} chooses {what} at random, which no card prints"));
        if excludes_previous_choices && matches!(value, ValueChoice::PileSeparation { .. } | ValueChoice::Pile { .. }) {
            return Err(format!("{source:?} separates or chooses a pile other than those chosen, which no card prints"));
        }
        let excluded = if excludes_previous_choices { self.previously_chosen_values(value.kind(), ctx) } else { Vec::new() };
        let offered = |candidate: ChosenValue| !excluded.contains(&candidate);
        Ok(match value {
            ValueChoice::Color => {
                let candidates: Vec<Color> = Color::ALL.into_iter().filter(|color| offered(ChosenValue::Color(*color))).collect();
                let (chooser, is_secret_choice, choosing_for_player) = asked_of("a color")?;
                (!candidates.is_empty())
                    .then(|| ChosenValue::Color(crate::decision::ask::ask_choose_color(dp, self, chooser, source, is_secret_choice, choosing_for_player, &candidates)))
            }
            ValueChoice::CreatureType => {
                let candidates: Vec<CreatureType> =
                    CreatureType::ALL.into_iter().filter(|creature_type| offered(ChosenValue::CreatureType(*creature_type))).collect();
                let (chooser, is_secret_choice, choosing_for_player) = asked_of("a creature type")?;
                (!candidates.is_empty()).then(|| {
                    ChosenValue::CreatureType(crate::decision::ask::ask_choose_creature_type(dp, self, chooser, source, is_secret_choice, choosing_for_player, &candidates))
                })
            }
            ValueChoice::CardType(printed) => {
                let printed: &[CardType] = printed.as_deref().unwrap_or(&CardType::ALL);
                let candidates: Vec<CardType> = printed.iter().copied().filter(|card_type| offered(ChosenValue::CardType(*card_type))).collect();
                let (chooser, is_secret_choice, choosing_for_player) = asked_of("a card type")?;
                (!candidates.is_empty())
                    .then(|| ChosenValue::CardType(crate::decision::ask::ask_choose_card_type(dp, self, chooser, source, is_secret_choice, choosing_for_player, &candidates)))
            }
            ValueChoice::Number { least, most } => {
                let offered_numbers = match most {
                    Some(most) if least > most => {
                        return Err(format!("{source:?} chooses a number between {least} and {most}, which is none"))
                    }
                    Some(most) => OfferedNumbers::Interval { at_least: *least, at_most: *most },
                    None => OfferedNumbers::NoTop { at_least: *least },
                };
                let (chooser, is_secret_choice, choosing_for_player) = asked_of("a number")?;
                Some(ChosenValue::Number(crate::decision::ask::ask_choose_number(dp, self, chooser, source, is_secret_choice, choosing_for_player, offered_numbers)))
            }
            // "Silence or snitch": one of the card's words. No card draws a
            // word at random.
            ValueChoice::Word(words) => {
                let candidates: Vec<&'static str> = words.iter().copied().filter(|word| offered(ChosenValue::Word(word))).collect();
                let (chooser, is_secret_choice, choosing_for_player) = asked_of("a word")?;
                (!candidates.is_empty())
                    .then(|| ChosenValue::Word(crate::decision::ask::ask_choose_word(dp, self, chooser, source, is_secret_choice, choosing_for_player, &candidates)))
            }
            ValueChoice::Player { among } => {
                let candidates: Vec<PlayerId> = self
                    .players_in_game()
                    .filter(|player| among.contains(ctx.controller, *player) && offered(ChosenValue::Player(*player)))
                    .collect();
                match asked {
                    _ if candidates.is_empty() => None,
                    Some((chooser, is_secret_choice, choosing_for_player)) => {
                        Some(crate::decision::ask::ask_choose_player(dp, self, chooser, source, is_secret_choice, choosing_for_player, &candidates))
                    }
                    None => self.random_one_of(&candidates),
                }
                .map(ChosenValue::Player)
            }
            ValueChoice::Objects { among, count, total } => {
                let chooser = asked.map(|(chooser, _, _)| chooser);
                let Some(filter) = self.selection_as_read_now_choosing_for(among, ctx, choosing_for_player)? else { return Ok(None) };
                let filter = other_than_chosen_before(filter, &excluded, source)?;
                let asked_as = EffectRecipient::Choose(filter.clone().into_owned(), count.clone());
                let Some((chosen, shares)) = self.pick_objects(&asked_as, &filter, count, total.as_ref(), chooser, ctx, dp)? else {
                    return Ok(None);
                };
                let chosen = chosen.into_iter().filter_map(|picked| match picked {
                    ObjectOrPlayerId::Object(id) => self.object_ref(id),
                    ObjectOrPlayerId::Player(_) => None,
                });
                Some(match shares.is_empty() {
                    true => ChosenValue::Objects(chosen.collect()),
                    false => ChosenValue::Divided(chosen.zip(shares).collect()),
                })
            }
            ValueChoice::PileSeparation { among, how_many_piles } => {
                if *how_many_piles < 2 {
                    return Err(format!("{source:?} separates into {how_many_piles} piles, and a separation makes two or more (CR 700.3)"));
                }
                let Some(filter) = self.selection_as_read_now_choosing_for(among, ctx, choosing_for_player)? else { return Ok(None) };
                let to_separate = self.objects_to_choose_among(&filter, ctx);
                let (separator, is_secret_choice, choosing_for_player) = asked_of("piles")?;
                let piles = crate::decision::ask::ask_separate_into_piles(dp, self, separator, source, is_secret_choice, choosing_for_player, &to_separate, *how_many_piles);
                Some(ChosenValue::PileSeparation(piles))
            }
            ValueChoice::Pile { how_many } => {
                if *how_many == 0 {
                    return Err(format!("{source:?} chooses no piles"));
                }
                let Some(piles) = self.piles_to_choose_among(choosing_for_player, ctx)? else { return Ok(None) };
                let chosen = match asked {
                    Some((chooser, is_secret_choice, choosing_for_player)) => {
                        crate::decision::ask::ask_choose_pile(dp, self, chooser, source, is_secret_choice, choosing_for_player, &piles, *how_many)
                    }
                    // Each pile as likely as each other, an empty one too
                    // (Whims of the Fates' rulings).
                    None => self.random_indices(piles.len(), *how_many as usize),
                };
                let mut objects: Vec<ObjectRef> = chosen.iter().flat_map(|&at| piles[at].iter().copied()).collect();
                objects.sort_by_key(|object| object.id);
                Some(ChosenValue::Objects(objects))
            }
        })
    }

    /// The objects a vote or a separation is among: those `filter` describes
    /// as the step runs, in id order, each as the object it is now (CR
    /// 400.7). None is a target (CR 115.10a), so hexproof keeps none out.
    /// Only the resolving spell or ability itself is left out, never the
    /// permanent whose ability it is.
    fn objects_to_choose_among(&self, filter: &ObjectOrPlayerFilter, ctx: &ResolutionContext) -> Vec<ObjectRef> {
        let identity = self.filter_identity_for(ctx);
        crate::oracle::legality::enumerate_legal_selections_excluding(self, filter, Some(ctx.source), ctx.controller, identity)
            .into_iter()
            .filter_map(|candidate| match candidate {
                ObjectOrPlayerId::Object(id) => self.object_ref(id),
                ObjectOrPlayerId::Player(_) => None,
            })
            .collect()
    }

    /// The piles a pile step chooses among: the piles separated for the
    /// player this pile is chosen for (Make an Example's opponent), or, when
    /// none were, the piles of the only separation made (Do or Die, where
    /// you separate and the target player chooses). Both are read from the
    /// latest separation step. `None` where it separated nothing. Several
    /// separations and none for that player is an error: which the text
    /// means cannot be told, and no card prints it.
    fn piles_to_choose_among(&self, choosing_for_player: Option<PlayerId>, ctx: &ResolutionContext) -> Result<Option<Vec<Vec<ObjectRef>>>, String> {
        let Some(answers) = self.answers_for(ChoiceKind::PileSeparation, AnswerScope::LatestChoice, ctx) else { return Ok(None) };
        let theirs = answers.iter().find(|answer| choosing_for_player.is_some() && answer.choosing_for_player == choosing_for_player);
        let separation = match (theirs, answers.first()) {
            (Some(theirs), _) => theirs,
            (None, None) => return Ok(None),
            (None, Some(only)) if answers.len() == 1 => only,
            (None, Some(_)) => {
                return Err(format!(
                    "{:?} chooses a pile among {} separations, none of them made for {choosing_for_player:?}",
                    ctx.source,
                    answers.len()
                ))
            }
        };
        match &separation.value {
            ChosenValue::PileSeparation(piles) => Ok(Some(piles.clone())),
            other => Err(format!("{:?} chooses a pile, and its separation kept {other:?}", ctx.source)),
        }
    }

    /// One vote (CR 701.38a), cast by `voter`, its question saying
    /// `is_secret_choice` and `choosing_for_player`: for one of
    /// the card's words, or for one object `among` describes, as
    /// [`Self::choose_value`] reads it. A vote is never a target, so
    /// hexproof does not keep an object from one. `excludes_previous_choices`
    /// offers only what no earlier choice of its kind, and no earlier voter,
    /// chose. `None` with nothing to vote for. Any other vote errs as it
    /// resolves, as an unbuilt shape does.
    fn cast_vote(
        &mut self,
        value: &ValueChoice,
        excludes_previous_choices: bool,
        voter: PlayerId,
        is_secret_choice: bool,
        choosing_for_player: PlayerId,
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
    ) -> Result<Option<ChosenValue>, String> {
        let excluded = if excludes_previous_choices { self.previously_chosen_values(value.kind(), ctx) } else { Vec::new() };
        match value {
            ValueChoice::Word(words) => {
                let candidates: Vec<&'static str> = words.iter().copied().filter(|word| !excluded.contains(&ChosenValue::Word(word))).collect();
                if candidates.is_empty() {
                    return Ok(None);
                }
                let voted_for = crate::decision::ask::ask_vote(dp, self, voter, ctx.source, is_secret_choice, choosing_for_player, &candidates, DecisionOption::Word);
                Ok(Some(ChosenValue::Word(voted_for)))
            }
            ValueChoice::Objects { among, count: TargetCount::Exactly(1), total: None } => {
                let Some(filter) = self.selection_as_read_now_choosing_for(among, ctx, Some(choosing_for_player))? else { return Ok(None) };
                let filter = other_than_chosen_before(filter, &excluded, ctx.source)?;
                let candidates = self.objects_to_choose_among(&filter, ctx);
                if candidates.is_empty() {
                    return Ok(None);
                }
                let voted_for =
                    crate::decision::ask::ask_vote(dp, self, voter, ctx.source, is_secret_choice, choosing_for_player, &candidates, |object| DecisionOption::Object(object.id));
                Ok(Some(ChosenValue::Objects(vec![voted_for])))
            }
            other => Err(format!("{:?} votes for {:?}, which is not built: a vote is for a word or one object", ctx.source, other.kind())),
        }
    }

    /// The one player a choose step's `By` names: "you", a target player
    /// (its instance, taken in turn as the walk reaches it), "that player"
    /// an earlier instance or step named, or a player the resolution's
    /// context names. `None` for a chooser who cannot be found: a target
    /// that went illegal, a player gone from the game, a choice never made.
    fn chooser_named_by(&self, named: &EffectRecipient, walk: &mut ResolutionWalk, ctx: &ResolutionContext) -> Result<Option<PlayerId>, String> {
        let players_among = |instance: &[ObjectOrPlayerId]| -> Vec<PlayerId> {
            instance
                .iter()
                .filter_map(|target| match target {
                    ObjectOrPlayerId::Player(player) => Some(*player),
                    ObjectOrPlayerId::Object(_) => None,
                })
                .collect()
        };
        let players: Vec<PlayerId> = match named {
            EffectRecipient::Target(..) => {
                let ix = walk.instance_cursor;
                walk.instance_cursor += 1;
                players_among(ctx.targets.instance(ix))
            }
            EffectRecipient::SameTargetInstanceAs(ix) => players_among(ctx.targets.instance(*ix)),
            other => self
                .players_named_by(other, ctx)?
                .ok_or_else(|| format!("{other:?} names no player to make {:?}'s choice", ctx.source))?,
        };
        match players.as_slice() {
            [] => Ok(None),
            [one] => Ok(self.in_game(*one).then_some(*one)),
            several => Err(format!("{named:?} names {} players to make one choice on {:?}", several.len(), ctx.source)),
        }
    }

    /// The answers to the choices of `kind` that `ctx`'s resolution has
    /// made, within `scope` (`state::kept_choices`). `None` for a choice
    /// never made; an empty list for a step that asked each player and
    /// reached nobody.
    pub(crate) fn answers_for(&self, kind: ChoiceKind, scope: AnswerScope, ctx: &ResolutionContext) -> Option<Vec<&ChoiceAnswer>> {
        self.resolving_for(ctx)?.choices.answers(kind, scope)
    }

    /// The one answer to the choices of `kind` within `scope`, for a step
    /// that uses exactly one: "the chosen number", "that player" as a
    /// payer. `Ok(None)` when the choice was never made, and an error with
    /// any other count, since such a step cannot pick among them.
    pub(crate) fn the_single_answer(&self, kind: ChoiceKind, scope: AnswerScope, ctx: &ResolutionContext) -> Result<Option<&ChosenValue>, String> {
        let Some(answers) = self.answers_for(kind, scope, ctx) else { return Ok(None) };
        match answers[..] {
            [answer] => Ok(Some(&answer.value)),
            _ => Err(format!(
                "{:?} reads the one {kind:?} chosen ({scope:?}), and {} were: say which, or read every one",
                ctx.source,
                answers.len()
            )),
        }
    }

    /// The stack object `ctx` resolves, to keep a choice on: as the X
    /// chosen as an effect resolves is. A rider and a mana ability resolve
    /// none, and have nowhere to keep one.
    fn resolving_to_keep_on(&mut self, ctx: &ResolutionContext) -> Result<&mut crate::state::game_state::ResolvingObject, String> {
        self.resolving
            .as_mut()
            .filter(|resolving| resolving.id == ctx.source)
            .ok_or_else(|| format!("{:?} chooses as it resolves, and no stack object of its is resolving", ctx.source))
    }

    /// Keeps a choose step's answers on the resolving object for the rest
    /// of its resolution, `None` for a choice never made: beside the earlier
    /// choices of `kind` for a step that excludes previous choices, and in
    /// place of them for any other.
    fn keep_choice(
        &mut self,
        kind: ChoiceKind,
        answers: Option<Vec<ChoiceAnswer>>,
        excludes_previous_choices: bool,
        ctx: &ResolutionContext,
    ) -> Result<(), String> {
        let choices = &mut self.resolving_to_keep_on(ctx)?.choices;
        match excludes_previous_choices {
            true => choices.add_choice_beside_earlier_choices(kind, answers),
            false => choices.add_choice_replacing_earlier_choices(kind, answers),
        }
        Ok(())
    }

    /// [`EffectRecipient::TheChosen`] and [`EffectRecipient::ChosenThisWay`]:
    /// what the answers `read` takes chose, each object or player once (Call
    /// to the Void's ruling: a creature chosen more than once is destroyed
    /// only once). An object while it is still the existence chosen (CR
    /// 400.7) and with its share of a divided choice, a player while they
    /// are in the game. Nothing chosen is nothing to act on.
    fn kept_as_recipients<'a>(
        &self,
        recipient: &'a EffectRecipient,
        kind: ChoiceKind,
        scope: AnswerScope,
        ctx: &ResolutionContext,
    ) -> Result<Recipients<'a>, String> {
        let still_here = |existence: &ObjectRef| self.find(*existence).map(|_| ObjectOrPlayerId::Object(existence.id));
        let Some(answers) = self.answers_for(kind, scope, ctx) else { return Ok(Recipients::Nothing) };
        let mut found: Vec<ObjectOrPlayerId> = Vec::new();
        let mut shares: Vec<(ObjectOrPlayerId, u64)> = Vec::new();
        let (mut any_objects, mut any_division) = (false, false);
        for answer in answers {
            match &answer.value {
                ChosenValue::Player(player) => {
                    let chosen = ObjectOrPlayerId::Player(*player);
                    if self.in_game(*player) && !found.contains(&chosen) {
                        found.push(chosen);
                    }
                }
                ChosenValue::Objects(chosen) => {
                    any_objects = true;
                    for object in chosen.iter().filter_map(still_here) {
                        if !found.contains(&object) {
                            found.push(object);
                        }
                    }
                }
                ChosenValue::Divided(divided) => {
                    any_division = true;
                    shares.extend(divided.iter().filter_map(|(existence, share)| Some((still_here(existence)?, *share))));
                }
                other => {
                    return Err(format!("{recipient:?} on {:?} acts on what was kept, and that is {other:?}: no object and no player", ctx.source))
                }
            }
        }
        Ok(match (any_division, any_objects || !found.is_empty()) {
            (true, _) => Recipients::Divided { clause: recipient, shares },
            (false, true) => Recipients::Each { clause: recipient, found: Cow::Owned(found) },
            (false, false) => Recipients::Nothing,
        })
    }

    /// The object filter [`ObjectFilter::TheChosen`] or
    /// [`ObjectFilter::ChosenThisWay`] stands for, given `answers`: an object
    /// of any chosen color or type, or any one of the chosen objects. One
    /// answer is "the chosen type"; several are "a type chosen this way". No
    /// answers describe no object.
    fn object_filter_matching_any_answer<'v>(
        &self,
        filter: &ObjectFilter,
        answers: impl IntoIterator<Item = &'v ChosenValue>,
        ctx: &ResolutionContext,
    ) -> Result<ObjectFilter, String> {
        let mut objects: Vec<ObjectRef> = Vec::new();
        let mut described: Option<ObjectFilter> = None;
        for answer in answers {
            let one = match answer {
                ChosenValue::Color(color) => ObjectFilter::ByColor(*color),
                ChosenValue::CreatureType(creature_type) => ObjectFilter::BySubtype(Subtype::Creature(*creature_type)),
                ChosenValue::CardType(card_type) => ObjectFilter::ByType(*card_type),
                ChosenValue::Objects(chosen) => {
                    objects.extend(chosen.iter().copied());
                    continue;
                }
                ChosenValue::Divided(shares) => {
                    objects.extend(shares.iter().map(|(existence, _)| *existence));
                    continue;
                }
                // An object in any of its piles: what "the other pile" is
                // read against, less the pile chosen.
                ChosenValue::PileSeparation(piles) => {
                    objects.extend(piles.iter().flatten().copied());
                    continue;
                }
                other @ (ChosenValue::Number(_) | ChosenValue::Player(_) | ChosenValue::Word(_)) => {
                    return Err(format!("{filter:?} on {:?} describes objects, and the choice kept {other:?}", ctx.source))
                }
            };
            described = Some(match described {
                None => one,
                Some(so_far) => ObjectFilter::Or(Box::new(so_far), Box::new(one)),
            });
        }
        Ok(described.unwrap_or(ObjectFilter::OneOf(objects)))
    }

    /// `filter` as this resolution reads it now: each name a choose step
    /// kept written in as the value kept, and each amount read (CR 608.2h's
    /// "determined only once, when the effect is applied"). The filter table
    /// is then asked a plain filter. Borrowed when the filter holds no such
    /// word, which is nearly always. `None` when it names a choice that was
    /// never made: what it describes cannot be known, so its reader finds no
    /// object, under a "not" as well (CR 608.2b's "won't happen").
    fn filter_as_read_now<'f>(&self, filter: &'f ObjectFilter, ctx: &ResolutionContext) -> Result<Option<Cow<'f, ObjectFilter>>, String> {
        self.filter_as_read_now_choosing_for(filter, ctx, None)
    }

    /// [`Self::filter_as_read_now`] for what a choose step chooses among,
    /// where "they" is `choosing_for_player`, the player the answer is for (CR
    /// 608.2d): the player asked in turn order, or the one chooser. Outside a choose step
    /// there is no such player, and a filter that names one is refused.
    fn filter_as_read_now_choosing_for<'f>(
        &self,
        filter: &'f ObjectFilter,
        ctx: &ResolutionContext,
        choosing_for_player: Option<PlayerId>,
    ) -> Result<Option<Cow<'f, ObjectFilter>>, String> {
        if !filter.holds_a_resolutions_word() {
            return Ok(Some(Cow::Borrowed(filter)));
        }
        let read = |inner: &ObjectFilter| -> Result<Option<Box<ObjectFilter>>, String> {
            Ok(self.filter_as_read_now_choosing_for(inner, ctx, choosing_for_player)?.map(|read| Box::new(read.into_owned())))
        };
        let the_player_answered_for = || {
            choosing_for_player.map(PlayerRef::Player).ok_or_else(|| {
                format!("{filter:?} on {:?} names the player a choice is for, where no choice is being made", ctx.source)
            })
        };
        Ok(Some(Cow::Owned(match filter {
            // "The chosen type" is the one answer: several players' answers
            // are no one type.
            ObjectFilter::TheChosen(kind) => match self.the_single_answer(*kind, AnswerScope::LatestChoice, ctx)? {
                Some(value) => self.object_filter_matching_any_answer(filter, [value], ctx)?,
                None => return Ok(None),
            },
            ObjectFilter::ChosenThisWay(kind) => match self.answers_for(*kind, AnswerScope::AllChoices, ctx) {
                Some(answers) => self.object_filter_matching_any_answer(filter, answers.into_iter().map(|answer| &answer.value), ctx)?,
                None => return Ok(None),
            },
            ObjectFilter::AnsweredObject(answer_filter) if answer_filter.kind() != ChoiceKind::Objects => {
                return Err(format!("{filter:?} on {:?} names objects, and keeps answers of {:?}", ctx.source, answer_filter.kind()));
            }
            ObjectFilter::AnsweredObject(answer_filter) => match self.filtered_answers(*answer_filter, ctx)? {
                Some(answers) => self.object_filter_matching_any_answer(filter, answers.into_iter().map(|answer| &answer.value), ctx)?,
                None => return Ok(None),
            },
            ObjectFilter::ByController(PlayerRef::Named(PlayerAntecedent::ChoosingFor)) => ObjectFilter::ByController(the_player_answered_for()?),
            ObjectFilter::ByOwner(PlayerRef::Named(PlayerAntecedent::ChoosingFor)) => ObjectFilter::ByOwner(the_player_answered_for()?),
            // "Creatures target player controls": that player, as it applies.
            ObjectFilter::ByController(PlayerRef::NamedBy(named)) => ObjectFilter::ByController(PlayerRef::Player(self.player_named_by(named, ctx)?)),
            ObjectFilter::ByOwner(PlayerRef::NamedBy(named)) => ObjectFilter::ByOwner(PlayerRef::Player(self.player_named_by(named, ctx)?)),
            // "Creatures its controller controls": that object's controller.
            ObjectFilter::ByController(PlayerRef::ControllerOf(it)) => {
                ObjectFilter::ByController(PlayerRef::Player(self.controller_of_the_object_named_by(it, ctx)?))
            }
            ObjectFilter::ByOwner(PlayerRef::ControllerOf(it)) => {
                ObjectFilter::ByOwner(PlayerRef::Player(self.controller_of_the_object_named_by(it, ctx)?))
            }
            ObjectFilter::WithValue { value, is } => {
                if let AmountExpr::TheChosen(kind) = is.amount()
                    && self.answers_for(*kind, AnswerScope::LatestChoice, ctx).is_none()
                {
                    return Ok(None);
                }
                let amount = self.evaluate_amount(is.amount(), ctx, None)?;
                ObjectFilter::WithValue { value: *value, is: Box::new(is.with_amount(AmountExpr::Fixed(amount))) }
            }
            ObjectFilter::And(a, b) => match (read(a)?, read(b)?) {
                (Some(a), Some(b)) => ObjectFilter::And(a, b),
                _ => return Ok(None),
            },
            ObjectFilter::Or(a, b) => match (read(a)?, read(b)?) {
                (Some(a), Some(b)) => ObjectFilter::Or(a, b),
                _ => return Ok(None),
            },
            ObjectFilter::Not(inner) => match read(inner)? {
                Some(inner) => ObjectFilter::Not(inner),
                None => return Ok(None),
            },
            plain => plain.clone(),
        })))
    }

    /// [`Self::filter_as_read_now_choosing_for`] for what a choice selects among: its
    /// permanents' filter, read now for the player the answer is for.
    fn selection_as_read_now_choosing_for<'f>(
        &self,
        filter: &'f ObjectOrPlayerFilter,
        ctx: &ResolutionContext,
        choosing_for_player: Option<PlayerId>,
    ) -> Result<Option<Cow<'f, ObjectOrPlayerFilter>>, String> {
        let ObjectOrPlayerFilter::Permanent(among) = filter else { return Ok(Some(Cow::Borrowed(filter))) };
        Ok(self.filter_as_read_now_choosing_for(among, ctx, choosing_for_player)?.map(|read| match read {
            Cow::Borrowed(_) => Cow::Borrowed(filter),
            Cow::Owned(read) => Cow::Owned(ObjectOrPlayerFilter::Permanent(read)),
        }))
    }

    /// A divided atom, acting in one instruction on each recipient by its
    /// share (`shares`): a division announced with the targets (CR 601.2d),
    /// or made as the effect applies (608.2d). A target CR 608.2b found
    /// illegal is not among them, and the rest keep the shares announced:
    /// Arc Lightning's ruling, "the original division of damage still applies".
    /// A verb no text divides is refused rather than given the whole amount.
    fn resolve_divided(
        &mut self,
        primitive: &EffectPrimitive,
        clause: &EffectRecipient,
        shares: &[(ObjectOrPlayerId, u64)],
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
        walk: &mut ResolutionWalk,
    ) -> Result<(), String> {
        if shares.is_empty() {
            return Ok(());
        }
        let targets: Vec<ObjectOrPlayerId> = shares.iter().map(|&(target, _)| target).collect();
        match primitive {
            EffectPrimitive::DealDamage { unpreventable, .. } => {
                walk.note_acted_on(&targets);
                self.deal_resolution_damage(shares.iter().copied(), *unpreventable, ctx, dp)
            }
            // One batch, as `AddCounters` undivided is (CR 608.2f).
            EffectPrimitive::AddCounters { kind, put_by, .. } => {
                walk.note_acted_on(&targets);
                let put_by = PlayerRef::Player(self.player_the_instruction_names(put_by, &targets, ctx, dp)?);
                let mut batch = Vec::new();
                for &(target, share) in shares {
                    let ObjectOrPlayerId::Object(id) = target else {
                        return Err(format!("{:?} divides counters onto a player, and `AddCounters` puts them on permanents", ctx.source));
                    };
                    let put = EffectPrimitive::AddCounters { kind: *kind, amount: AmountExpr::Fixed(share), put_by: put_by.clone() };
                    batch.extend(self.event_for(&put, id, &targets, ctx)?);
                }
                self.execute_actions(batch, &ActionContext::resolving(dp, ctx))?;
                Ok(())
            }
            // Each target a shield of its own share (CR 615.7 states a shield
            // on one permanent or player, and no count shared across them).
            EffectPrimitive::CreateReplacement(def, duration, pattern_fill) if matches!(def.uses, Uses::NextDamage(_)) => {
                for &(target, share) in shares {
                    let shield = EffectPrimitive::CreateReplacement(Box::new((**def).clone().next_damage(share)), *duration, *pattern_fill);
                    self.resolve_primitive(&shield, clause, &[target], ctx, dp, walk)?;
                }
                Ok(())
            }
            // A verb that reads no share acts alike on each object a choose
            // step divided among: "those creatures gain trample".
            other if matches!(clause, EffectRecipient::TheChosen(_) | EffectRecipient::ChosenThisWay(_)) => {
                self.resolve_primitive(other, clause, &targets, ctx, dp, walk)
            }
            other => Err(format!("{other:?} on {:?} has no share to read: no verb but damage, counters and a damage shield divides (CR 601.2d)", ctx.source)),
        }
    }

    /// The damage a resolution deals, one batch however many things it hits:
    /// CR 615.7's "two or more applicable sources" and CR 603.2c's "one or
    /// more" read the batch.
    fn deal_resolution_damage(
        &mut self,
        hits: impl Iterator<Item = (ObjectOrPlayerId, u64)>,
        unpreventable: bool,
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
    ) -> Result<(), String> {
        let source_lki = self.source_lki(ctx);
        let batch = hits
            // CR 615.12's per-event flag, set by the effect that proposes the damage
            // and carried onto every member: Pinpoint Avalanche's "can't be
            // prevented" is about this resolution's damage and nothing else.
            .map(|(target, amount)| GameAction::DealDamage {
                source: ctx.effect_source(),
                source_lki: source_lki.clone(),
                target,
                amount,
                is_combat: false,
                unpreventable,
            })
            .collect();
        self.execute_actions(batch, &ActionContext::resolving(dp, ctx))?;
        Ok(())
    }

    /// Resolve a single primitive action against what its atom acts on.
    ///
    /// `targets` is what [`Self::recipients_for`] found for this atom: its own
    /// instance of "target" (CR 115.3), already filtered by CR 608.2b and not
    /// the spell's whole list, or the objects and players a sweep, a choice or
    /// a bound fact names. `recipient` is the clause it was found with, which
    /// for an `EffectRecipient::SameTargetInstanceAs` atom is the *declaring* atom's
    /// clause, so the two atoms of Ensoul Artifact behave identically.
    fn resolve_primitive(
        &mut self,
        primitive: &EffectPrimitive,
        recipient: &EffectRecipient,
        targets: &[ObjectOrPlayerId],
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
        walk: &mut ResolutionWalk,
    ) -> Result<(), String> {
        // Every mutation a primitive proposes belongs to *this* resolution
        // (CR 614.15 / the resolution stamp on each emitted event).
        let actx = ActionContext::resolving(dp, ctx);
        walk.note_acted_on(targets);
        match primitive {
            // === One-shot primitives ===

            EffectPrimitive::DealDamage { amount, unpreventable } => {
                let amount = self.evaluate_amount(amount, ctx, None)?;
                let targets: Vec<ObjectOrPlayerId> = match recipient {
                    // CR 120.1 — damage is dealt to permanents and players, so
                    // a zone-reaching recipient has nothing to be dealt to.
                    EffectRecipient::FilteredObjectsIn(..) => {
                        return Err(format!(
                            "an `EffectPrimitive::DealDamage` on {:?} has a zone-reaching recipient (CR 120.1)",
                            ctx.source
                        ));
                    }
                    // "Deals 2 damage to you": Char, a painland.
                    EffectRecipient::Controller => vec![ObjectOrPlayerId::Player(ctx.controller)],
                    EffectRecipient::NoneNamed => {
                        return Err(format!(
                            "an `EffectPrimitive::DealDamage` on {:?} names no recipient; damage is dealt to \
                             a permanent or a player (CR 120.1), and \"you\" is `Controller`",
                            ctx.source
                        ));
                    }
                    // Refused at the atom until its card: once the Aura has
                    // left, "enchanted creature" is what it last enchanted
                    // (CR 608.2h), which the live attachment no longer says.
                    EffectRecipient::Host => {
                        return Err(format!("a `Host` recipient on an `EffectPrimitive::DealDamage` on {:?} is not built", ctx.source));
                    }
                    EffectRecipient::SameTargetInstanceAs(_) => return Err(back_reference(recipient, ctx)),
                    // Each of these was found before the primitive, into
                    // `targets`.
                    EffectRecipient::ThisObject
                    | EffectRecipient::Target(..)
                    | EffectRecipient::Choose(..)
                    | EffectRecipient::TheChosen(_)
                    | EffectRecipient::ChosenThisWay(_)
                    | EffectRecipient::TriggerEventObject(_)
                    | EffectRecipient::TriggerEventPlayer
                    | EffectRecipient::Referenced
                    | EffectRecipient::AttackedBy(_)
                    | EffectRecipient::DefendingPlayer(_)
                    | EffectRecipient::EachOf(_)
                    | EffectRecipient::AllOf(_)
                    | EffectRecipient::FilteredPermanents(_)
                    | EffectRecipient::ChosenBy(_) => targets.to_vec(),
                };
                if targets.is_empty() {
                    return Ok(());
                }
                self.deal_resolution_damage(targets.into_iter().map(|target| (target, amount)), *unpreventable, ctx, dp)
            }

            EffectPrimitive::DrawCards(amount) => {
                let count = self.evaluate_amount(amount, ctx, None)?;
                // **One instruction per player, whatever `count` is** (CR 121.2a;
                // Alms Collector's ruling counts the word "draw"), its performer
                // doing the draws. Players draw in `players_in`'s APNAP order (CR 121.2c).
                let players = self.each_player_acted_on(recipient, targets, ctx);
                for player in players {
                    self.execute_action(
                        GameAction::DrawCards { player, n: count },
                        &actx,
                    )?;
                }
                Ok(())
            }

            // CR 701.17a — **one batch, N members**: "puts that many cards" is one
            // move, so a "one or more cards" trigger fires once (CR 603.2c) and each
            // card is its own event for Leyline of the Void (CR 614.5). A short
            // library mills what it has (CR 701.17b), every card taken before any moves.
            EffectPrimitive::Mill(amount) => {
                let count = self.evaluate_amount(amount, ctx, None)? as usize;
                let Some(player_id) = self.player_acted_on(recipient, targets, ctx) else {
                    return Ok(());
                };
                let batch: Vec<GameAction> = self
                    .get_player(player_id)?
                    .top_of_library(count)
                    .map(|object| GameAction::ZoneChange {
                        object,
                        from: Zone::Library,
                        to: Zone::Graveyard,
                        act: ZoneChangeAct::Milled,
                    })
                    .collect();
                if batch.is_empty() {
                    return Ok(());
                }
                self.execute_actions(batch, &actx)?;
                Ok(())
            }

            // CR 121.5 — "put the top N cards of your library into your hand" is
            // not a draw. It is built like `Mill`, with the hand for the
            // graveyard: one batch, the cards taken before any moves, so a short
            // library gives as many as there are and an empty one gives nothing.
            EffectPrimitive::PutTopCardsIntoHand(amount) => {
                let count = self.evaluate_amount(amount, ctx, None)? as usize;
                let Some(player_id) = self.player_acted_on(recipient, targets, ctx) else {
                    return Ok(());
                };
                let batch: Vec<GameAction> = self
                    .get_player(player_id)?
                    .top_of_library(count)
                    .map(|object| GameAction::ZoneChange {
                        object,
                        from: Zone::Library,
                        to: Zone::Hand,
                        act: ZoneChangeAct::Put,
                    })
                    .collect();
                if batch.is_empty() {
                    return Ok(());
                }
                self.execute_actions(batch, &actx)?;
                Ok(())
            }

            // CR 701.9a — **one batch, N members**, as `Mill`: chosen, then moved
            // together, so "one or more cards" fires once for a Mind Rot, and each
            // card is a CR 616.1 decision of its own (Library of Leng's ruling). CR
            // 701.9b's chooser: `Affected` asks the player, `AtRandom` reads `rng`.
            EffectPrimitive::Discard(amount, chooser) => {
                let count = self.evaluate_amount(amount, ctx, None)? as usize;
                let Some(player_id) = self.player_acted_on(recipient, targets, ctx) else {
                    return Ok(());
                };
                let hand = self.get_player(player_id)?.hand.clone();
                let chosen = match chooser {
                    DiscardChooser::Affected => {
                        crate::decision::ask::ask_discard(
                            actx.dp, self, player_id, &hand, count, Some(ctx.source),
                        )
                    }
                    DiscardChooser::AtRandom => self.random_cards_from(&hand, count),
                };
                if chosen.is_empty() {
                    return Ok(());
                }
                let batch: Vec<GameAction> = chosen
                    .into_iter()
                    .map(|object| GameAction::ZoneChange {
                        object,
                        from: Zone::Hand,
                        to: Zone::Graveyard,
                        act: ZoneChangeAct::Discarded,
                    })
                    .collect();
                self.execute_actions(batch, &actx)?;
                Ok(())
            }

            // CR 701.22 — the instruction, and the performer does the rest.
            EffectPrimitive::Scry(amount) => {
                let n = self.evaluate_amount(amount, ctx, None)?;
                let Some(player_id) = self.player_acted_on(recipient, targets, ctx) else {
                    return Ok(());
                };
                self.execute_action(GameAction::Scry { player: player_id, n }, &actx)?;
                Ok(())
            }

            EffectPrimitive::GainLife(amount) => {
                let amount = self.evaluate_amount(amount, ctx, None)?;
                let Some(player_id) = self.player_acted_on(recipient, targets, ctx) else {
                    return Ok(());
                };
                self.execute_action(GameAction::GainLife {
                    player: player_id,
                    amount,
                    source: ctx.effect_source(),
                }, &actx)?;
                Ok(())
            }

            // "Each opponent loses 1 life" is one event, a member each, in the
            // APNAP order `players_in` gave them.
            EffectPrimitive::LoseLife(amount) => {
                let amount = self.evaluate_amount(amount, ctx, None)?;
                let players = self.each_player_acted_on(recipient, targets, ctx);
                let batch = players
                    .into_iter()
                    .map(|player| GameAction::LoseLife { player, amount, damage_source: None })
                    .collect();
                self.execute_actions(batch, &actx)?;
                Ok(())
            }

            // CR 119.5 — "gains or loses the necessary amount of life". A proposal of
            // whichever one it is, never a write to the total: Exquisite Archangel's
            // "-4 becomes 20 is a 24-life gain" is what a Rhox Faithmender doubles and
            // a Skullcrack refuses. Equal totals propose nothing; a 0 gain is a
            // non-event (CR 119.10) and a 0 loss a no-op.
            EffectPrimitive::SetLifeTotal(amount) => {
                let target = self.evaluate_amount(amount, ctx, None)? as i64;
                let Some(player) = self.player_acted_on(recipient, targets, ctx) else {
                    return Ok(());
                };
                let current = self.get_player(player)?.life_total;
                if target > current {
                    self.execute_action(GameAction::GainLife {
                        player,
                        amount: (target - current) as u64,
                        source: ctx.effect_source(),
                    }, &actx)?;
                } else if target < current {
                    self.execute_action(GameAction::LoseLife {
                        player,
                        amount: (current - target) as u64,
                        damage_source: None,
                    }, &actx)?;
                }
                Ok(())
            }

            // CR 104.3e / 104.2b — the game's end as an effect. Proposed, so
            // "you can't lose" refuses one and "if you would lose" replaces
            // one, exactly as for a state-based loss; a player who has
            // already left is gated here, as the SBA check gates them.
            EffectPrimitive::LoseGame => {
                let Some(player) = self.player_acted_on(recipient, targets, ctx) else {
                    return Ok(());
                };
                if self.in_game(player) {
                    self.execute_action(
                        GameAction::PlayerLoses { player },
                        &actx,
                    )?;
                }
                Ok(())
            }
            EffectPrimitive::WinGame => {
                let Some(player) = self.player_acted_on(recipient, targets, ctx) else {
                    return Ok(());
                };
                if self.in_game(player) {
                    self.execute_action(GameAction::PlayerWins { player }, &actx)?;
                }
                Ok(())
            }

            // CR 701.13a — move to exile from wherever the object is: the resolved
            // targets (CR 608.2b has re-checked them), or `ThisObject`'s slice —
            // "exile this creature" on a rider (Exquisite Archangel) and "Exile
            // Stunning Reversal" as a spell's last instruction, which CR 608.2m lets
            // finish resolving from exile. One batch, for `Destroy`'s reason (CR 608.2f).
            EffectPrimitive::Exile => {
                if let EffectRecipient::NoneNamed = recipient {
                    return Err(format!(
                        "an `EffectPrimitive::Exile` on {:?} names nothing to exile; use `ThisObject` or a target",
                        ctx.source
                    ));
                }
                let batch = self.events_for(primitive, targets, ctx)?;
                self.execute_actions(batch, &actx)?;
                Ok(())
            }

            // CR 610.3 — the exile, unless its event has already happened
            // since the spell was cast or the ability triggered (610.3a, b).
            // Then the return it waits to make, of what it exiled.
            EffectPrimitive::ExileUntil { until, refers_to, under } => {
                let referred: Vec<ObjectRef> = match refers_to {
                    None => Vec::new(),
                    Some(_) => {
                        let ix = walk.instance_cursor;
                        walk.instance_cursor += 1;
                        ctx.targets
                            .instance(ix)
                            .iter()
                            .filter_map(|t| match t {
                                ObjectOrPlayerId::Object(id) => self.object_ref(*id),
                                ObjectOrPlayerId::Player(_) => None,
                            })
                            .collect()
                    }
                };
                let spell = || self.object_ref(ctx.source).ok_or_else(|| format!("{} is not in the game", ctx.source));
                let source = match ctx.ability_source {
                    Some(source) => source,
                    None => spell()?,
                };
                if self.until_has_happened(until, ctx.ability_source, &referred)? {
                    return Ok(());
                }
                let mark = self.events.next_seq();
                let batch = self.events_for(&EffectPrimitive::Exile, targets, ctx)?;
                if batch.is_empty() {
                    return Ok(());
                }
                self.execute_actions(batch, &actx)?;
                let returns = self.exiled_since(ctx.stamp(), mark);
                self.wait_to_return(until.as_ref().clone(), source, &referred, returns, *under, ctx.controller, ctx.cause())?;
                Ok(())
            }

            // CR 500.7 — scheduling, not a mutation: the extra turn becomes a
            // `GameAction::BeginTurn` proposal when the drainer reaches it, which is
            // what a skip replaces (CR 614.10a). Pushed, because "the most recently
            // created turn will be taken first".
            EffectPrimitive::TakeExtraTurn => {
                let Some(player) = self.player_acted_on(recipient, targets, ctx) else {
                    return Ok(());
                };
                walk.extra_turn = Some(self.schedule_extra_turn(player));
                Ok(())
            }

            // CR 603.7, registered as the resolution reaches it. The source is CR
            // 603.7d–f's: an ability's source (603.7e), else the spell (603.7d) or the
            // object whose replacement a rider is (603.7f) — never an ability's stack
            // object, which CR 608.2n removes. X is CR 107.3n's. A reflexive one
            // (CR 603.12) asks about "that action", the walk's last.
            EffectPrimitive::CreateDelayedTrigger(template) => {
                let resolving = self.resolving_for(ctx);
                let resolution =
                    resolving.map(|_| CreatingResolution { stamp: ctx.stamp(), that_action: walk.last_action });
                let source = match ctx.ability_source {
                    Some(source) => source,
                    None => self
                        .object_ref(ctx.source)
                        .ok_or_else(|| format!("the source {} of a delayed triggered ability is not in the game", ctx.source))?,
                };
                let turn = match template.turn {
                    DelayedTurn::NoneNamed => TriggerTurn::Any,
                    DelayedTurn::NextTurn => TriggerTurn::LaterThan(self.turn_number),
                    DelayedTurn::ThatExtraTurn => TriggerTurn::Extra(walk.extra_turn.ok_or_else(|| {
                        format!(
                            "a delayed trigger on {} names \"that turn\", and its resolution scheduled no extra turn before it",
                            ctx.source
                        )
                    })?),
                };
                let provenance = DelayedProvenance {
                    source,
                    // The resolving object's card: the spell's, or for an
                    // ability the source's, which its stack object was built
                    // from.
                    source_card: std::sync::Arc::clone(&self.get_object(ctx.source)?.card_data),
                    controller: ctx.controller,
                    created_by: resolving.and_then(|r| r.identity),
                    x_value: resolving.and_then(|r| r.x_value),
                    turn,
                    resolution,
                    cause: ctx.cause(),
                };
                // CR 603.7c — its "that card" is what this resolution
                // remembered; a template that names one with nothing
                // remembered is a card missing its `Effect::Remember`.
                let names_referred_object = template.def.trigger_binding_reads().contains(TriggerBindingReads::REFERRED)
                    || template.def.condition.events().iter().any(TriggerEvent::watches_referred);
                if names_referred_object && walk.remembered.is_none() {
                    return Err(format!(
                        "a delayed trigger on {} refers to an object its resolution never remembered (`Effect::Remember`)",
                        ctx.source
                    ));
                }
                self.create_delayed_trigger(template, provenance, walk.remembered.clone().unwrap_or_default())?;
                Ok(())
            }

            // CR 500.8 — scheduling, like the extra turn: the phases become
            // `GameAction::BeginPhase` proposals when the drainer reaches them,
            // inserted at `cursor + 1` for "directly after the specified phase". A
            // resolution outside a phase splices nothing: the cursor is `None` only
            // between a turn beginning and its first phase, when nothing can be
            // resolving, and a `Vec` insert past its end would panic.
            EffectPrimitive::AddPhases { phases, after } => {
                let Some(cursor) = self.turn_plan.cursor else {
                    return Ok(());
                };
                let in_a_main_phase = matches!(self.phase.phase_type, PhaseType::Precombat | PhaseType::Postcombat);
                if *after == ExtraPhasesAfter::ThisMainPhase && !in_a_main_phase {
                    return Ok(());
                }
                let at = cursor + 1;
                self.turn_plan.phases.splice(
                    at..at,
                    phases.iter().map(|&phase_type| PlannedPhase { phase_type }),
                );
                Ok(())
            }

            // CR 106.6a's event from a spell — Dark Ritual. `tapped_for_mana`
            // is `false` by CR 106.12's definition and CR 605.5b ("a spell can
            // never be a mana ability"), which is why Mana Reflection leaves
            // it at three: its first ruling, and the definition says it first.
            EffectPrimitive::ProduceMana(output) => {
                let producer = crate::engine::mana::ManaProducer { id: ctx.effect_source(), tapped_for_mana: false, lki: None };
                self.produce_mana(output, ctx.controller, producer, ctx, &actx)
            }

            EffectPrimitive::CounterSpell => {
                for target in targets {
                    if let ObjectOrPlayerId::Object(id) = target {
                        self.counter_spell(*id, ctx, &actx)?;
                    }
                }
                Ok(())
            }

            EffectPrimitive::CounterAbility => {
                for target in targets {
                    if let ObjectOrPlayerId::Object(id) = target {
                        self.counter_ability(*id, ctx, &actx)?;
                    }
                }
                Ok(())
            }

            // CR 701.6a — "counter that spell or ability", by what it is.
            EffectPrimitive::CounterSpellOrAbility => {
                for target in targets {
                    if let ObjectOrPlayerId::Object(id) = target {
                        if self.is_spell_on_stack(*id) {
                            self.counter_spell(*id, ctx, &actx)?;
                        } else {
                            self.counter_ability(*id, ctx, &actx)?;
                        }
                    }
                }
                Ok(())
            }

            // CR 608.2d — choose as this step runs, and keep the answer for
            // the steps after it. Nothing chosen (no one to choose, no player
            // to name) keeps nothing, and a step that reads it does not
            // happen.
            EffectPrimitive::Choose { value, choosers, excludes_previous_choices, is_secret_choice } => {
                self.choose_and_keep(value, choosers, *excludes_previous_choices, *is_secret_choice, ctx, dp, walk)
            }
            // "Then those numbers are revealed": one record, which every
            // player sees. A kind nothing chose was passed over before this
            // step acts (CR 608.2b), so there is something to reveal.
            EffectPrimitive::RevealChoices(kind) => {
                let answers = self.answers_for(*kind, AnswerScope::AllChoices, ctx).unwrap_or_default().into_iter().cloned().collect();
                self.emit_event(GameEvent::ChoicesRevealed { answers }, ctx.cause())
            }

            // CR 118.12's payment is the whole of an `Effect::Optional`, whose
            // arm offers it to its chooser. A mandatory one answers "started
            // to pay" whatever the payment then does, and is not built.
            EffectPrimitive::Pay { .. } => Err(format!(
                "a payment on {:?} is not the whole of an `Effect::Optional`: \"[a player] may pay\" and \"unless [a player] pays\" are, \
                 their chooser paying (CR 118.12a)",
                ctx.source
            )),

            // === Destroy and untap ===

            EffectPrimitive::Destroy { .. } => {
                // CR 701.8a. **One batch** (CR 608.2f): a wipe's deaths are one event,
                // which CR 615.7's allocation and CR 603.2c's "one or more" read.
                // Indestructible is a "can't" (CR 702.12b, 614.17) that `is_prohibited`
                // asks ahead of the pipeline, so a self-replacement still sees the
                // proposal (614.17c). Off the battlefield, destroy does nothing (701.8b).
                let batch = self.events_for(primitive, targets, ctx)?;
                self.execute_actions(batch, &actx)?;
                Ok(())
            }

            EffectPrimitive::Attach => {
                // "Attach this permanent to target ..." (CR 702.6a). The
                // attachment is the ability's source; a spell has none to attach.
                if ctx.ability_source.is_none() {
                    return Err("EffectPrimitive::Attach resolved from a spell: only an ability has a permanent to attach".to_string());
                }
                // CR 608.2b partial resolution: the performer is loud, so the caller
                // checks. The Equipment may have left after activation (CR 301.5b: nothing
                // happens), by identity: one that left and came back is a new object
                // the ability does not know (CR 400.7). The target's legality was
                // re-checked against the recipient before `resolve_effect`, which is CR
                // 701.3b's "doesn't move".
                let Some(attachment) = self.this_object(ctx).filter(|id| self.battlefield.contains_key(id)) else {
                    return Ok(());
                };
                for target in targets {
                    if let ObjectOrPlayerId::Object(host) = target {
                        if !self.battlefield.contains_key(host) {
                            continue;
                        }
                        self.execute_action(
                            GameAction::Attach { attachment, host: *host },
                            &actx,
                        )?;
                    }
                }
                Ok(())
            }

            EffectPrimitive::Untap => {
                // CR 701.26b, in the order found (a sweep's in id order): stun
                // counters (CR 122.1d) make two effects want one untap, so the members
                // reach a CR 616.1 prompt. CR 608.2b: a spell whose targets are not *all*
                // illegal still resolves and does as much as it can, so a target that
                // has left is skipped. The performer is loud, which makes checking here
                // the caller's job — the shape `EffectPrimitive::Destroy` above has.
                let ids = self.permanents_among(targets);
                if ids.is_empty() {
                    return Ok(());
                }
                // One batch: CR 701.26b's untaps here happen simultaneously,
                // and CR 603.2c's "whenever one or more permanents untap"
                // reads the batch rather than its members — the same argument
                // the untap step's own sweep makes.
                let objects: Vec<ObjectOrPlayerId> = ids.into_iter().map(ObjectOrPlayerId::Object).collect();
                let batch = self.events_for(primitive, &objects, ctx)?;
                self.execute_actions(batch, &actx)?;
                Ok(())
            }

            // === Continuous effect primitives ===

            EffectPrimitive::ModifyPowerToughness(power_expr, toughness_expr, duration) => {
                let power = self.evaluate_amount(power_expr, ctx, None)? as i32;
                let toughness = self.evaluate_amount(toughness_expr, ctx, None)? as i32;
                // CR 608.2h — a resolving spell locks its value in as it
                // resolves, so this is `Fixed` even though the card text
                // said "X". Static abilities are the ones that stay live.
                self.add_resolution_effect(
                    ctx,
                    &actx,
                    Layer::Layer7cModifyPT,
                    *duration,
                    self.permanents_among(targets),
                    EffectModification::ModifyPowerToughness { power: PtValue::Fixed(power), toughness: PtValue::Fixed(toughness) },
                )?;
                Ok(())
            }

            EffectPrimitive::SetPowerToughness(power_expr, toughness_expr, duration) => {
                let power = self.evaluate_amount(power_expr, ctx, None)? as i32;
                let toughness = self.evaluate_amount(toughness_expr, ctx, None)? as i32;
                self.add_resolution_effect(
                    ctx,
                    &actx,
                    Layer::Layer7bSetPT,
                    *duration,
                    self.permanents_among(targets),
                    EffectModification::SetPowerToughness { power: PtValue::Fixed(power), toughness: PtValue::Fixed(toughness) },
                )?;
                Ok(())
            }

            // === Copy effects (CR 707, layer 1a) ===
            EffectPrimitive::Copy { roles, except, duration } => {
                self.apply_copy(roles, except, *duration, targets, ctx, dp)
            }

            EffectPrimitive::SwitchPowerToughness(duration) => {
                self.add_resolution_effect(
                    ctx,
                    &actx,
                    Layer::Layer7dSwitchPT,
                    *duration,
                    self.permanents_among(targets),
                    EffectModification::SwitchPowerToughness,
                )?;
                Ok(())
            }

            // === Layer 5: color-changing effects ===

            EffectPrimitive::ChangeColor(color_change, duration) => {
                use crate::types::effects::ColorChange;
                let modification = match color_change {
                    ColorChange::Add(c) => EffectModification::AddColor(*c),
                    ColorChange::Set(colors) => EffectModification::SetColors(colors.clone()),
                    ColorChange::RemoveAll => EffectModification::RemoveAllColors,
                };
                self.add_resolution_effect(
                    ctx,
                    &actx,
                    Layer::Layer5Color,
                    *duration,
                    self.permanents_among(targets),
                    modification,
                )?;
                Ok(())
            }

            // === Layer 4: type-changing effects ===

            EffectPrimitive::ChangeType(type_change, duration) => {
                let affected = self.permanents_among(targets);
                if affected.is_empty() || self.never_starts(*duration, ctx) {
                    return Ok(());
                }
                // A TypeChange may produce several Layer 4 rows: CR 613.6 makes them
                // siblings ("the parts of the effect each apply in their appropriate
                // layers") and CR 613.7b makes them share a timestamp — one resolution,
                // one moment of creation.
                self.settle_before_a_resolution_effect(&actx)?;
                let timestamp = self.allocate_timestamp();
                for modification in type_change.modifications() {
                    self.add_resolution_row(ctx, Layer::Layer4Type, *duration, timestamp, affected.clone(), modification);
                }
                Ok(())
            }

            // === Layer 6 — ability adding and removing (CR 613.1f) ===
            //
            // The resolution half: "target creature gains/loses ..." spells, whose
            // affected set is fixed as the effect begins (CR 611.2c).

            EffectPrimitive::GrantFlagKeyword(keyword, duration) => {
                self.add_resolution_effect(
                    ctx,
                    &actx,
                    Layer::Layer6Ability,
                    *duration,
                    self.permanents_among(targets),
                    EffectModification::GrantFlagKeyword(*keyword),
                )?;
                Ok(())
            }

            EffectPrimitive::LoseFlagKeyword(keyword, duration) => {
                self.add_resolution_effect(
                    ctx,
                    &actx,
                    Layer::Layer6Ability,
                    *duration,
                    self.permanents_among(targets),
                    EffectModification::LoseFlagKeyword(*keyword),
                )?;
                Ok(())
            }

            EffectPrimitive::LoseAbility(ability_id, duration) => {
                self.add_resolution_effect(
                    ctx,
                    &actx,
                    Layer::Layer6Ability,
                    *duration,
                    self.permanents_among(targets),
                    EffectModification::LoseAbility(*ability_id),
                )?;
                Ok(())
            }

            EffectPrimitive::LoseAllAbilities(duration) => {
                self.add_resolution_effect(
                    ctx,
                    &actx,
                    Layer::Layer6Ability,
                    *duration,
                    self.permanents_among(targets),
                    EffectModification::LoseAllAbilities,
                )?;
                Ok(())
            }

            EffectPrimitive::GrantAbility(def, duration) => {
                let grantees = self.permanents_among(targets);
                let granted = self.add_resolution_effect(
                    ctx,
                    &actx,
                    Layer::Layer6Ability,
                    *duration,
                    grantees.clone(),
                    EffectModification::GrantAbility(def.clone()),
                )?;

                // CR 613.7a clause 2: a granted static ability's own effects take the
                // *later* of this effect's timestamp and the grantee's, so a permanent
                // that entered after the grant was created keeps its own.
                // `static_effect_timestamp` takes the max; this supplies the second candidate.
                if let Some((granted_at, row)) = granted {
                    for grantee in grantees {
                        self.register_granted_static_effects(
                            def, row, grantee, granted_at, *duration, ctx.controller,
                        );
                    }
                }
                Ok(())
            }

            // CR 701.7a — **one proposal, whatever N is**, one event by CR 614.16's
            // "one or more tokens"; `create_tokens` makes its entries one batch. The
            // def repeated `count` times lets a doubler repeat each def in place
            // (`replacement-architecture.md` §3.1).
            EffectPrimitive::CreateTokens(definition, amount) => {
                let count = self.evaluate_amount(amount, ctx, None)?;
                let Some(controller) = self.player_acted_on(recipient, targets, ctx) else {
                    return Ok(());
                };
                // CR 800.4b — no token is created for a player who has left — and
                // CR 800.4d's first sentence at the same line, since CR 111.2 makes the
                // two rules name one player here. A rule checked ahead of the proposal,
                // like CR 508.8's: there is no event here for a replacement to see.
                if self.left_a_multiplayer_game(controller) {
                    return Ok(());
                }
                let defs = vec![definition.clone(); count as usize];
                let attacking = definition.enters_attacking.as_ref().map(|word| self.enters_attacking_candidates(word, ctx)).transpose()?;
                self.execute_action(
                    GameAction::CreateTokens { defs, controller, attacking },
                    &ActionContext::resolving(dp, ctx),
                )
            }

            // === Regeneration (CR 701.19) ===

            // CR 701.19a's shield, built by the engine because the rule names every
            // part: `Uses::Once` "the next time", `UntilEndOfTurn` "this turn",
            // `Prevent` "instead", and the `then` rider its sentence.
            EffectPrimitive::Regenerate => {
                let recorded = self.target_refs(targets);
                for object in self.permanents_among(targets) {
                    let controller = get_effective_controller(self, object)
                        .unwrap_or(ctx.controller);
                    let def = ReplacementDef::new(
                        EventPattern::Destroy { source: None },
                        ObjectSet::Fixed(vec![object]),
                        Rewrite::Prevent,
                    )
                    .once()
                    .regeneration()
                    .with_then(crate::types::replacement::regeneration_rider());
                    self.replacement_effects.add(RegisteredReplacementEffect {
                        id: ReplacementEffectId::UNASSIGNED,
                        source: ctx.effect_source(),
                        resolution: ctx.stamp(),
                        made_by_text: self.text_of_the_ability_resolving(ctx),
                        controller,
                        generated_by: ctx.generated_by,
                        duration: Duration::UntilEndOfTurn,
                        created_on_turn: self.turn_number,
                        targets: recorded.clone(),
                        def,
                    });
                }
                Ok(())
            }

            // === Replacement and prevention effects from a resolution (CR 614.3, 615.7) ===

            // `Effect::Replacement` with a duration: the card authors the def and the
            // duration, the resolution supplies targets, controller (CR 611.2c) and
            // turn. The recipient says when the set is fixed: `Target`, `Choose` and
            // `FilteredPermanents` now, one row each (CR 615.11, Samite
            // Censer-Bearer's ruling); `NoneNamed` at each event (Safe Passage's).
            // Per-target shapes author an empty `Fixed`, as `Restrict` does.
            EffectPrimitive::CreateReplacement(def, duration, pattern_fill) => {
                if self.never_starts(*duration, ctx) {
                    return Ok(());
                }
                // CR 113.7a — an ability's source is the object that has it,
                // so a row an activated ability makes names the permanent, not
                // the ephemeral stack object CR 608.2n deletes at the end of
                // resolution. A spell's is the spell.
                let source = ctx.effect_source();

                // CR 609.7a — the source is chosen when the effect is created, before the
                // rows are built, since every row a recipient makes watches the same
                // source. `None` means nothing to choose from, a no-op by CR 101.3.
                let def = match pattern_fill {
                    PatternFill::Authored => (**def).clone(),
                    PatternFill::ChosenDamageSource => {
                        match self.fill_chosen_damage_source(def, ctx, dp)? {
                            Some(filled) => filled,
                            None => return Ok(()),
                        }
                    }
                };
                let def = &def;

                let authored_empty = def.affected == AffectedSet::NOTHING;
                let fill_object = |id: ObjectId| {
                    let mut row = (*def).clone();
                    row.affected.objects = ObjectSet::Fixed(vec![id]);
                    row
                };
                let fill_player = |pid: PlayerId| {
                    let mut row = (*def).clone();
                    row.affected.players = PlayerSet::Fixed(vec![pid]);
                    row
                };
                let rows: Vec<ReplacementDef> = match recipient {
                    EffectRecipient::Target(..)
                    | EffectRecipient::Choose(..)
                    | EffectRecipient::TheChosen(_)
                    | EffectRecipient::ChosenThisWay(_)
                    | EffectRecipient::AllOf(_)
                    | EffectRecipient::ThisObject
                    | EffectRecipient::TriggerEventObject(_)
                    | EffectRecipient::TriggerEventPlayer
                    | EffectRecipient::Referenced
                    | EffectRecipient::AttackedBy(_)
                    | EffectRecipient::DefendingPlayer(_) => {
                        debug_assert!(
                            authored_empty,
                            "an `EffectPrimitive::CreateReplacement` on {:?} with a targeting \
                             recipient authored a non-empty affected set, which the \
                             resolution then overwrote with its own targets. Write \
                             `AffectedSet::NOTHING`.",
                            ctx.source
                        );
                        targets
                            .iter()
                            .filter_map(|t| match t {
                                // A target that left the battlefield since it
                                // was chosen is CR 608.2b's illegal one: the
                                // rest resolve, it gets nothing.
                                ObjectOrPlayerId::Object(id) if self.battlefield.contains_key(id) => {
                                    Some(fill_object(*id))
                                }
                                ObjectOrPlayerId::Object(_) => None,
                                ObjectOrPlayerId::Player(pid) => Some(fill_player(*pid)),
                            })
                            .collect()
                    }
                    EffectRecipient::SameTargetInstanceAs(_) => return Err(back_reference(recipient, ctx)),
                    // A row per player (Kitsune Palliator) is `codebase-state.md` item 94's.
                    EffectRecipient::EachOf(_) => {
                        return Err(format!(
                            "an `EffectPrimitive::CreateReplacement` on {:?} names each of several players; item 94",
                            ctx.source
                        ));
                    }
                    // A row on a permanent of a player's choice waits for its card.
                    EffectRecipient::ChosenBy(_) => {
                        return Err(format!("{:?} on an `EffectPrimitive::CreateReplacement` is not built", recipient));
                    }
                    // CR 615.11 — one row per applicable *permanent*, fixed at resolution and
                    // ordered because the rows are offered to CR 616.1 prompts in registration
                    // order. A row on a card in another zone is §3.3 source 2 and needs
                    // CR 113.6 (`roadmap-v2.md` A5) before it could fire.
                    EffectRecipient::FilteredObjectsIn(..) => {
                        return Err(format!(
                            "an `EffectPrimitive::CreateReplacement` on {:?} has a zone-reaching recipient; see roadmap-v2.md A5",
                            ctx.source
                        ));
                    }
                    EffectRecipient::FilteredPermanents(_) => {
                        debug_assert!(
                            authored_empty,
                            "an `EffectPrimitive::CreateReplacement` on {:?} with a filter \
                             recipient authored a non-empty affected set; the filter \
                             is what names the permanents, one row each (CR 615.11).",
                            ctx.source
                        );
                        self.permanents_among(targets).into_iter().map(fill_object).collect()
                    }
                    // As authored — a `Filter` and/or a `PlayerSet`, asked at
                    // each event. "You" is `PlayerSet::You`, resolved against
                    // the row's controller; there is no second way to say it.
                    EffectRecipient::NoneNamed | EffectRecipient::Controller => {
                        if authored_empty {
                            return Err(format!(
                                "an `EffectPrimitive::CreateReplacement` on {:?} names no target, \
                                 no filter and no player, so its row could never apply. \
                                 Give it a `Target` recipient, a `FilteredPermanents` \
                                 recipient, or an `ObjectSet::Filter`/`PlayerSet` of \
                                 its own.",
                                ctx.source
                            ));
                        }
                        vec![(*def).clone()]
                    }
                    EffectRecipient::Host => {
                        return Err(format!(
                            "an `EffectPrimitive::CreateReplacement` on {:?} has a `Host` recipient, \
                             which only a static ability's continuous effect can have.",
                            ctx.source
                        ))
                    }
                };
                let recorded = self.target_refs(targets);
                for row in rows {
                    self.replacement_effects.add(RegisteredReplacementEffect {
                        id: ReplacementEffectId::UNASSIGNED,
                        source,
                        resolution: ctx.stamp(),
                        made_by_text: self.text_of_the_ability_resolving(ctx),
                        controller: ctx.controller,
                        generated_by: ctx.generated_by,
                        duration: *duration,
                        created_on_turn: self.turn_number,
                        targets: recorded.clone(),
                        def: row,
                    });
                }
                Ok(())
            }

            // === "Can't" effects (CR 101.2) ===

            // One registry row per resolved target, and the **resolution supplies
            // the affected set** — a card file cannot name a target it has not yet
            // chosen (`EffectPrimitive::Regenerate`'s reason). The authored set is therefore
            // required to be an empty `Fixed`, and the `debug_assert` says so. The
            // `Duration` is the card's, never the engine's: CR 608.2c hands scope to a
            // human reader (`cant-effects-architecture.md` §9 finding 1).
            EffectPrimitive::Restrict(def, duration) => {
                if self.never_starts(*duration, ctx) {
                    return Ok(());
                }
                // **A restriction naming nobody waits for the resolution's targets**:
                // an empty `Fixed` beside `Nobody`, filled one row per target, since one
                // row naming both would make a second copy a no-op under CR 614.5.
                // Anything else is complete as authored (Skullcrack's `Everyone`).
                let mut rows: Vec<RestrictionDef> = Vec::new();
                let fill = |set: ObjectSet| {
                    let mut filled = def.clone();
                    let affected = filled.restriction.affected_mut();
                    affected.objects = set;
                    filled
                };
                if *def.restriction.affected() == AffectedSet::NOTHING {
                    match recipient {
                        // CR 611.2c's second sentence: a "can't" modifies no
                        // characteristic, so its set is not fixed, and a creature
                        // arriving later is in it (Magmatic Chasm's ruling). One
                        // row whose set is the filter, asked of each query with
                        // this row's controller and source.
                        EffectRecipient::FilteredPermanents(filter) => {
                            rows.push(fill(ObjectSet::battlefield_filter(filter.clone())));
                        }
                        _ => {
                            for object in self.permanents_among(targets) {
                                rows.push(fill(ObjectSet::Fixed(vec![object])));
                            }
                        }
                    }
                } else {
                    rows.push(def.clone());
                }
                for def in rows {
                    self.restrictions.add(RegisteredRestriction {
                        id: RestrictionId::UNASSIGNED,
                        source: ctx.effect_source(),
                        controller: ctx.controller,
                        duration: *duration,
                        created_on_turn: self.turn_number,
                        def,
                    });
                }
                Ok(())
            }

            // CR 701.21a. **The targeted player chooses, not the spell's controller**
            // (Diabolic Edict): the resolution-time selection whose candidates
            // `cant-effects-architecture.md` §4.9 filters, so Sigarda asks nothing.
            // Not destruction (CR 701.21a), hence its own `ZoneChangeAct`.
            EffectPrimitive::Sacrifice => {
                // A named permanent is the resolution's controller's to
                // sacrifice, and only while they control it and no "can't"
                // forbids it; a chosen one was chosen from its chooser's own,
                // past the same "can't".
                let named = !matches!(recipient, EffectRecipient::ChosenBy(_));
                let mut batch = Vec::new();
                for target in targets {
                    let ObjectOrPlayerId::Object(id) = *target else { continue };
                    if named && (!controls(self, id, ctx.controller) || !self.admits(primitive, id, targets, ctx)?) {
                        continue;
                    }
                    batch.extend(self.event_for(primitive, id, targets, ctx)?);
                }
                // CR 118.12 — nothing to sacrifice is an action that could not
                // be started.
                if batch.is_empty() {
                    walk.last_cost_answer = Some(CostAnswer::Cant);
                    return Ok(());
                }
                self.execute_actions(batch, &actx)?;
                Ok(())
            }

            // === Combat and damage housekeeping ===

            EffectPrimitive::Tap | EffectPrimitive::BecomeBlocked => {
                // One batch: CR 608.2f processes a spell's actions over several
                // objects simultaneously.
                let batch = self.events_for(primitive, targets, ctx)?;
                self.execute_actions(batch, &actx)?;
                Ok(())
            }

            // NOT REPLACEABLE: CR 506.4. Writes `PermanentState` directly: 506.4 defines a
            // *consequence* with seven causes, and this arm is one of them. The CR
            // does not forbid "can't be removed from combat"; it puts that card's
            // enforcement at all seven causes, which makes it a `RestrictionDef`
            // consulted by each (`cant-effects-architecture.md`) and not a
            // replaceable event here → `replacement-architecture.md` §8a. It is
            // announced, as every cause announces it.
            EffectPrimitive::RemoveFromCombat => {
                let objects = self.permanents_among(targets);
                let removed = self.remove_from_combat(&objects);
                self.announce_removal_from_combat(removed, ctx.cause())
            }

            // NOT REPLACEABLE: a direct write because nothing replaces *this* removal — Pyramids, the
            // one printed card that removes all damage, uses it as a replacement's
            // substituted event. Not by analogy to the CR 514.2 cleanup wipe, a
            // rule's action a card can switch off (`Restriction::RuleDoesNotApply`),
            // where this is an effect's.
            EffectPrimitive::RemoveAllDamage => {
                for object in self.permanents_among(targets) {
                    if let Some(entry) = self.battlefield.get_mut(&object) {
                        entry.damage_marked = 0;
                        entry.damaged_by_deathtouch = false;
                    }
                }
                Ok(())
            }

            // === Counters (CR 122) ===
            //
            // Both propose rather than writing `PermanentState.counters`: CR 614.16's
            // doublers replace a counter mutation, and CR 122.1c/d's own replacement
            // effects *produce* one ("instead remove a stun counter from it").

            // One batch: CR 608.2f processes a spell's actions over several
            // objects simultaneously, which is what lets a single CR 614.16
            // doubler see all of them.
            // "Each creature you control" is the permanents the filter matches
            // as the effect resolves (CR 611.2c's set, fixed then).
            EffectPrimitive::AddCounters { .. } | EffectPrimitive::RemoveCounters(..) => {
                let objects: Vec<ObjectOrPlayerId> = self
                    .permanents_among(targets)
                    .into_iter()
                    .map(ObjectOrPlayerId::Object)
                    .collect();
                // Who puts them on is the instruction's to name, asked once as
                // it applies (CR 608.2d), and `event_for` reads it per object.
                let named;
                let primitive = match primitive {
                    EffectPrimitive::AddCounters { kind, amount, put_by } if !objects.is_empty() => {
                        let put_by = PlayerRef::Player(self.player_the_instruction_names(put_by, targets, ctx, dp)?);
                        named = EffectPrimitive::AddCounters { kind: *kind, amount: amount.clone(), put_by };
                        &named
                    }
                    _ => primitive,
                };
                let batch = self.events_for(primitive, &objects, ctx)?;
                self.execute_actions(batch, &actx)?;
                Ok(())
            }

            // "You get {E}{E}" — the same event with a player as its subject,
            // so Winding Constrictor's "if you would get one or more counters"
            // watches it through the one arm.
            EffectPrimitive::GetCounters { kind, amount, put_by } => {
                let n = self.evaluate_amount(amount, ctx, None)? as u32;
                let Some(player) = self.player_acted_on(recipient, targets, ctx) else {
                    return Ok(());
                };
                let by = self.player_the_instruction_names(put_by, targets, ctx, dp)?;
                self.execute_action(
                    GameAction::AddCounters {
                        subject: ObjectOrPlayerId::Player(player),
                        counter: *kind,
                        n,
                        by,
                    },
                    &actx,
                )?;
                Ok(())
            }

            // === Layer 2 — control-changing effects (CR 613.1b) ===

            EffectPrimitive::GainControl { new_controller, duration } => {
                // A filter names permanents (Mob Rule); a target may also be a
                // spell, which has a controller too (CR 108.4).
                let affected = self.collect_permanent_or_spell_targets(targets);
                // Nothing to take is no choice of who takes it.
                if affected.is_empty() {
                    return Ok(());
                }
                // `You` rather than `ctx.controller`, though they name the
                // same player: on a `Resolution` row, `FilterPlayers::you()`
                // reads `ContinuousEffect.controller`, which CR 611.2c
                // locked at resolution. `Owner` is each object's own (CR
                // 108.3), read per object by the walk (Homeward Path).
                // Anyone else is settled now.
                let new_controller = match new_controller {
                    PlayerRef::You | PlayerRef::Owner => new_controller.clone(),
                    other => PlayerRef::Player(self.player_the_instruction_names(other, targets, ctx, dp)?),
                };
                self.add_resolution_effect(
                    ctx,
                    &actx,
                    Layer::Layer2Control,
                    *duration,
                    affected,
                    EffectModification::SetController(new_controller),
                )?;
                Ok(())
            }

            // CR 701.24a — the recipient says whose library. `ThisObject` is the
            // source's owner's, "shuffle it into its owner's library" on a rider that
            // already moved it (Darksteel Colossus), read wherever the card went (CR
            // 108.3); a commander sent to the command zone instead still shuffles it
            // (CR 701.24c). No card shuffles per matching object, so filters are refused.
            EffectPrimitive::ShuffleLibrary => {
                let players: Vec<PlayerId> = match recipient {
                    EffectRecipient::Controller => vec![ctx.controller],
                    EffectRecipient::ThisObject => vec![self.source_owner_of(ctx)?],
                    EffectRecipient::NoneNamed => {
                        return Err(format!(
                            "an `EffectPrimitive::ShuffleLibrary` on {:?} names no library; use `Controller` or `ThisObject`",
                            ctx.source
                        ));
                    }
                    EffectRecipient::Target(..)
                    | EffectRecipient::Choose(..)
                    | EffectRecipient::TheChosen(_)
                    | EffectRecipient::ChosenThisWay(_)
                    | EffectRecipient::AllOf(_)
                    | EffectRecipient::TriggerEventObject(_)
                    | EffectRecipient::TriggerEventPlayer
                    | EffectRecipient::Referenced
                    | EffectRecipient::AttackedBy(_)
                    | EffectRecipient::DefendingPlayer(_) => targets
                        .iter()
                        .filter_map(|t| match t {
                            ObjectOrPlayerId::Player(pid) => Some(*pid),
                            ObjectOrPlayerId::Object(id) => {
                                self.objects.get(id).map(|obj| obj.owner)
                            }
                        })
                        .collect(),
                    EffectRecipient::SameTargetInstanceAs(_) => return Err(back_reference(recipient, ctx)),
                    // Refused at the atom: "each player shuffles" waits for its card,
                    // and a library is no object to choose.
                    EffectRecipient::EachOf(_) | EffectRecipient::ChosenBy(_) => {
                        return Err(format!("{:?} on an `EffectPrimitive::ShuffleLibrary` is not built", recipient));
                    }
                    EffectRecipient::FilteredPermanents(_)
                    | EffectRecipient::FilteredObjectsIn(..)
                    | EffectRecipient::Host => {
                        return Err(format!(
                            "an `EffectPrimitive::ShuffleLibrary` on {:?} has a filter recipient, \
                             and a library is a player's, not an object's",
                            ctx.source
                        ));
                    }
                };
                // One batch, not a loop: "each player shuffles" (Timetwister) is N
                // libraries shuffled at once, which CR 704.3's batching and CR 101.4's
                // APNAP order want as one event of N members, one per library — a
                // shuffle stays a fact about one player's library (CR 701.24a).
                let batch: Vec<GameAction> = players
                    .into_iter()
                    .map(|player| GameAction::ShuffleLibrary { player })
                    .collect();
                if !batch.is_empty() {
                    self.execute_actions(batch, &actx)?;
                }
                Ok(())
            }

            // Each object from where it is now, as one event (CR 608.2f),
            // under its owner's control or the effect's controller's.
            EffectPrimitive::ReturnToBattlefield { under, counters, tapped, attacking } => {
                let attacking = attacking.as_ref().map(|word| self.enters_attacking_candidates(word, ctx)).transpose()?;
                let mut returns = Vec::new();
                for target in targets {
                    let ObjectOrPlayerId::Object(object) = *target else { continue };
                    let controller = self.return_controller(object, *under, ctx.controller)?;
                    returns.push(ReturningObject {
                        object,
                        to: Zone::Battlefield,
                        controller,
                        counters: counters.clone(),
                        tapped: *tapped,
                        attacking: attacking.clone(),
                        cause: actx.cause,
                    });
                }
                self.return_objects(&returns, &actx)
            }

            EffectPrimitive::ReturnToHand => {
                let batch = self.events_for(primitive, targets, ctx)?;
                self.execute_actions(batch, &actx)?;
                Ok(())
            }

            // Into its owner's library, then each such library is shuffled
            // (CR 701.24a), as one event of one member per library.
            EffectPrimitive::ShuffleIntoLibrary => {
                let batch = self.events_for(primitive, targets, ctx)?;
                let mut owners: Vec<PlayerId> = Vec::new();
                for action in &batch {
                    if let GameAction::ZoneChange { object, .. } = action
                        && let Ok(owner) = self.get_object(*object).map(|o| o.owner)
                        && !owners.contains(&owner)
                    {
                        owners.push(owner);
                    }
                }
                self.execute_actions(batch, &actx)?;
                let shuffles: Vec<GameAction> = owners.into_iter().map(|player| GameAction::ShuffleLibrary { player }).collect();
                if !shuffles.is_empty() {
                    self.execute_actions(shuffles, &actx)?;
                }
                Ok(())
            }

            // === Unimplemented primitives — `backlog.md` §2.5 ===

            EffectPrimitive::PutOnTopOfLibrary
            | EffectPrimitive::PutOnBottomOfLibrary
            | EffectPrimitive::Surveil(_)
            | EffectPrimitive::Fight => {
                Err(format!("EffectPrimitive {:?} not yet implemented", primitive))
            }
        }
    }

    // --- Helpers: a resolution's continuous effect (CR 611.2c) ---

    /// Record a one-row continuous effect a resolving spell or ability
    /// creates over `affected`, its set fixed as the effect begins
    /// (CR 611.2c) — the resolution-time counterpart of
    /// `GameState::register_static_effects`.
    ///
    /// **This changes no object.** It appends one row to the registry; the
    /// characteristics it implies are recomputed from that row on every
    /// `compute_characteristics` call. Duration expiry removes the row, and
    /// there is nothing to undo because nothing was ever written.
    ///
    /// Returns the row's timestamp and id, so a caller that must register
    /// further rows against the same moment, or name the instance a grant
    /// made, can. `None` means `affected` is empty, in which case no row is
    /// written and no timestamp is burned.
    fn add_resolution_effect(
        &mut self,
        ctx: &ResolutionContext,
        actx: &ActionContext,
        layer: Layer,
        duration: Duration,
        affected: Vec<ObjectId>,
        modification: EffectModification,
    ) -> Result<Option<(Timestamp, EffectId)>, String> {
        if affected.is_empty() || self.never_starts(duration, ctx) {
            return Ok(None);
        }
        self.settle_before_a_resolution_effect(actx)?;
        let timestamp = self.allocate_timestamp();
        Ok(Some((timestamp, self.add_resolution_row(ctx, layer, duration, timestamp, affected, modification))))
    }

    /// CR 611.2b — "if the 'for as long as' duration never starts, the
    /// effect does nothing": the object it lasts as long as is the ability's
    /// own, and it has left the battlefield or become a new object there (CR
    /// 400.7, Sower of Temptation's ruling), or, for "as long as you control"
    /// it, is no longer this resolution's controller's. A spell is never on
    /// the battlefield to last as long as.
    fn never_starts(&self, duration: Duration, ctx: &ResolutionContext) -> bool {
        if !duration.ends_with_its_source() {
            return false;
        }
        let Some(watched) = ctx.ability_source else { return true };
        if !self.battlefield.contains_key(&watched.id) || self.object_ref(watched.id) != Some(watched) {
            return true;
        }
        duration.ends_with_control_of_its_source() && get_effective_controller(self, watched.id) != Some(ctx.controller)
    }

    /// CR 603.2: what an earlier instruction's effect did to a controller or
    /// a combatant (CR 603.10d, 506.4) is an event as it happens, so it is
    /// announced before the next effect is written rather than merged into
    /// the next batch's. Inside a batch, as a rider's resolution is, the
    /// batch's close settles it.
    fn settle_before_a_resolution_effect(&mut self, actx: &ActionContext) -> Result<(), String> {
        if self.nesting.batch_depth > 0 || self.nesting.dispatch_depth > 0 {
            return Ok(());
        }
        self.settle_layer_consequences(actx)
    }

    /// One row of a resolution's continuous effect at `timestamp`, which the
    /// caller allocates: a type change's sibling rows share one (CR 613.7b),
    /// so the caller settles once, before the effect's first row.
    fn add_resolution_row(
        &mut self,
        ctx: &ResolutionContext,
        layer: Layer,
        duration: Duration,
        timestamp: Timestamp,
        affected: Vec<ObjectId>,
        modification: EffectModification,
    ) -> EffectId {
        // A row a resolution writes may move control, and the change looks
        // back (CR 603.10d): Act of Treason's steal is read with whatever its
        // own resolution did first.
        self.keep_frames_before_control_change(layer == Layer::Layer2Control);
        self.continuous_effects.add(ContinuousEffect {
            id: EffectId::UNASSIGNED,
            source: ctx.effect_source(),
            origin: EffectOrigin::Resolution,
            layer,
            duration,
            controller: ctx.controller,
            created_on_turn: self.turn_number,
            timestamp,
            affected_objects: ObjectSet::Fixed(affected),
            modification,
        })
    }

    /// CR 613.7a clause 2 — register the continuous effects generated by a
    /// static ability that an effect *granted* to `grantee`.
    ///
    /// > A continuous effect generated by a static ability has the same
    /// > timestamp as the object the static ability is on, **or the timestamp of
    /// > the effect that created the ability, whichever is later.**
    ///
    /// `granting_timestamp` is that second clause, and `static_effect_timestamp`
    /// takes the max. Without it a granted "creatures you control get +1/+1"
    /// would sort as though it had been printed on a permanent that has been on
    /// the battlefield for ten turns, and lose to effects it should beat.
    ///
    /// **Existence comes for free.** The rows are `EffectOrigin::StaticAbility`
    /// keyed on the id the grant's instance carries on `grantee` (`row` is the
    /// granting row), so `compute::static_ability_still_exists` re-asks at every
    /// layer whether `grantee` still has that instance. If the
    /// grant stops applying, or a later Layer 6 effect strips the ability, the
    /// derived effect retires with it. Nothing extra to maintain.
    ///
    /// **Only reachable when the grantee set is known at grant time**, which is
    /// every resolution-time grant (CR 611.2c fixes the affected set as the
    /// effect begins). A *static* ability that grants a static ability over a filter
    /// has a set that changes with the board, so it derives nothing — that is
    /// the remaining half of Deferred Migrations item 7.
    fn register_granted_static_effects(
        &mut self,
        granted: &AbilityDef,
        row: EffectId,
        grantee: ObjectId,
        granting_timestamp: Timestamp,
        duration: Duration,
        controller: PlayerId,
    ) {
        use crate::objects::card_data::AbilityType;

        // The expected path, not a guard: most granted abilities are triggered,
        // activated or mana abilities, and only a static one generates a
        // continuous effect, so everything else registers nothing and still lands
        // on the object via the Layer 6 row.
        if granted.ability_type != AbilityType::Static {
            return;
        }

        // Deliberately does NOT check `is_characteristic_defining`: a Layer 6
        // grant is none of CR 604.3a(2)'s routes to a CDA, and the grant arm in
        // `layers::compute` clears the flag as it lands, so the object holds an
        // *ordinary* static ability and treating it as one is the only right
        // answer (`CLAUDE.md`).

        // The lowering `register_static_effects` uses, for the reason
        // `static_primitive_rows`' doc gives: a granted "creatures you control
        // get +1/+1" must produce the row a printed one does. Assertions included —
        // a grant that lowers to nothing is exactly as inert and as invisible.
        let label = format!("granted ability {:?}", granted.id);
        for (clause, affected, rows) in GameState::static_ability_rows(granted, &label) {
            let timestamp =
                self.static_effect_timestamp(grantee, granted, Some(granting_timestamp));

            for (layer, modification) in rows {
                // A granted static whose effect lands in layers 1–5 would fail silently:
                // below layer 6 the existence check (CR 604.2) reads a frame from before
                // the grant, and nothing lets a layer 6 grant reach back (CR 613.8a).
                // No printed grant is of a type-, color- or subtype-defining static.
                // Layer 6 itself is fine: the pass sees the grant at the derived row's
                // turn (CR 613.7a's Rune of Flight), and clause 2's timestamp sorts it first.
                debug_assert!(
                    layer >= Layer::Layer6Ability,
                    concat!(
                        "granted static ability generates a {:?} effect. A grant ",
                        "applies at layer 6, so the CR 604.2 existence check ",
                        "reads a pre-grant frame at any layer below it and this ",
                        "effect will not apply; layers 1-5 have no CR mechanism ",
                        "and no known card."
                    ),
                    layer
                );

                self.continuous_effects.add(ContinuousEffect {
                    id: EffectId::UNASSIGNED,
                    source: grantee,
                    origin: EffectOrigin::StaticAbility { ability: granted.id.granted_by(row), clause },
                    layer,
                    duration,
                    controller,
                    created_on_turn: self.turn_number,
                    timestamp,
                    affected_objects: affected.clone(),
                    modification,
                });
            }
        }
    }

    /// CR 707.4 — "[objects] become a copy of [object] [for a duration]".
    ///
    /// Three steps, in this order and for CR reasons rather than convenience:
    /// resolve the two roles (which is where the CR 707.4 choice is made),
    /// capture (CR 707.2, once — 707.2b/2c), register one layer 1a row whose
    /// affected set is `Fixed` (CR 611.2c).
    ///
    /// **CR 707.4's three free clauses.** "The change doesn't cause
    /// enters-the-battlefield or leaves-the-battlefield abilities to trigger.
    /// This also doesn't change any noncopy effects presently affecting the
    /// permanent." Both fall out of the carrier: registering a row is not a zone
    /// change, and layers 2—7 are not touched. That is the clearest single
    /// piece of evidence that a row is the right carrier and a `CardData` swap
    /// is not.
    fn apply_copy(
        &mut self,
        roles: &CopyRoles,
        except: &[CopyException],
        duration: Duration,
        targets: &[ObjectOrPlayerId],
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
    ) -> Result<(), String> {
        if self.never_starts(duration, ctx) {
            return Ok(());
        }
        // --- 1. The two roles -------------------------------------------
        let (donor, affected): (ObjectId, Vec<ObjectId>) = match roles {
            CopyRoles::RecipientsCopyChosen(filter) => {
                // CR 608.2b — a target that has left the battlefield is simply
                // skipped, and with nothing left to affect there is no effect
                // and so no choice to make. Asking first would prompt for a
                // decision that changes nothing.
                let recipients = self.permanents_among(targets);
                if recipients.is_empty() {
                    return Ok(());
                }
                let candidates: Vec<ObjectId> = crate::oracle::legality::
                    enumerate_legal_selections(self, filter, None, ctx.controller)
                    .into_iter()
                    .filter_map(|t| match t {
                        ObjectOrPlayerId::Object(id) => Some(id),
                        ObjectOrPlayerId::Player(_) => None,
                    })
                    .collect();
                // None is CR 101.3's impossible instruction, and the whole
                // effect does nothing.
                if candidates.is_empty() {
                    return Ok(());
                }
                let donor = crate::decision::ask::ask_choose_object_to_copy(dp, self, ctx.controller, ctx.source, &candidates);
                (donor, recipients)
            }
            CopyRoles::ThisObjectCopiesRecipient => {
                // "This creature" is found by identity (CR 400.7): a source
                // that left and came back is not the creature the ability is
                // of, and the copy finds nothing to change.
                let (Some(&donor), Some(this)) =
                    (self.permanents_among(targets).first(), self.this_object(ctx))
                else {
                    return Ok(());
                };
                if !self.battlefield.contains_key(&this) {
                    return Ok(());
                }
                (donor, vec![this])
            }
            CopyRoles::FilteredCopyRecipient { filter, exclude_donor } => {
                let Some(&donor) = self.permanents_among(targets).first() else {
                    return Ok(());
                };
                // In the battlefield's id order, because the row's `Fixed` set
                // is read back by the sweeps' consumers and reaches a log and a
                // count.
                let affected: Vec<ObjectId> = self
                    .battlefield.keys()
                    .filter(|&id| !(*exclude_donor && id == donor))
                    .filter(|&id| self.matches_for_effect(id, filter, ctx))
                    .collect();
                (donor, affected)
            }
        };
        if affected.is_empty() {
            return Ok(());
        }

        // --- 2. The capture (CR 707.2) ----------------------------------
        //
        // Once, here, and never re-derived (CR 707.2b; CR 611.2c for a
        // resolution's) — the opposite of every other continuous effect here,
        // and the whole reason `CopyFrom` carries values rather than an `ObjectId`.
        let Some(captured) = crate::engine::layers::copiable_values(self, donor) else {
            return Ok(());
        };
        let except = if except.is_empty() { Vec::new() } else { self.with_this_ability(except, ctx)? };
        // CR 707.9c: "doesn't copy" keeps each copying object's own value, so a
        // copy over several objects that keeps one is a row per object.
        let keeps_own_value = except.iter().any(|exception| matches!(exception, CopyException::DoesNotCopy(_)));
        let row_subjects: Vec<Vec<ObjectId>> =
            if keeps_own_value { affected.iter().map(|&id| vec![id]).collect() } else { vec![affected] };
        // One effect, whatever its rows: settled before the first write.
        self.settle_before_a_resolution_effect(&ActionContext::resolving(dp, ctx))?;
        for affected in row_subjects {
            let mut values = captured.clone();
            if !except.is_empty() {
                self.make_copy_exceptions(&mut values, &except, &affected)?;
            }
            // CR 613.7, 707.4: a copy that lasts as long as its object hides
            // every earlier copy of it for that whole time, so the earlier
            // ones retire rather than stay one row more per re-copy. After the
            // capture, since 707.9c's own value is read through them.
            if duration == Duration::Indefinite {
                for &object in &affected {
                    self.continuous_effects.retire_earlier_copies_of(object);
                }
            }

            // --- 3. The row (CR 613.2a) ---------------------------------
            //
            // Each copied ability is tagged with the row, as a Layer 6 grant
            // is: a second copy of the same donor is a second instance of each
            // of its abilities, and the rows a copied static ability generates
            // must apply only while their own copy is the one showing (item 16b).
            let row = self.continuous_effects.next_id();
            for ability in std::sync::Arc::make_mut(&mut values.abilities) {
                ability.id = ability.id.copied_by(row);
            }
            // A timestamp per row, though CR 613.7b gives the effect one: the
            // rows are allocated together and affect different objects, so
            // their order is unobservable, while one timestamp would make them
            // one `EffectGroup`, and CR 613.6 would hold every row to the
            // first one's object.
            let timestamp = self.allocate_timestamp();
            self.add_resolution_row(
                ctx,
                Layer::Layer1Copy,
                duration,
                timestamp,
                affected.clone(),
                EffectModification::CopyFrom(std::sync::Arc::new(values.clone())),
            );

            // `copy-effects-architecture.md` §4.7 leg 2: the row alone makes
            // the copy *have* the ability; it does not make the ability *do*
            // anything.
            self.register_copied_static_effects(&values, &affected, timestamp, duration);
        }
        Ok(())
    }

    /// `except` with "it has this ability" made the ability it names: the one
    /// resolving, which [`GameState::resolving`] identifies.
    ///
    /// An ability on the stack exists apart from its source (CR 113.7a), so
    /// the def is the source's while the source still has that instance, and
    /// otherwise a trigger's own: an effect in response that took the ability
    /// away does not take "this ability" from the copy. A rebuilt def is held
    /// to what `CardDataBuilder::build` does, its instances of "target" listed.
    fn with_this_ability(&self, except: &[CopyException], ctx: &ResolutionContext) -> Result<Vec<CopyException>, String> {
        use crate::objects::card_data::AbilityType;
        use crate::types::effects::CharacteristicChange;
        let names_it = |e: &CopyException| matches!(e, CopyException::Modifies(CharacteristicChange::GainsThisAbility));
        if !except.iter().any(names_it) {
            return Ok(except.to_vec());
        }
        let identity = self
            .resolving
            .as_ref()
            .and_then(|resolving| resolving.identity)
            .ok_or("\"except it has this ability\" on a resolution that is not an ability's")?;
        let source = identity.source.id;
        let this = match crate::oracle::characteristics::effective_ability(self, source, identity.ability) {
            Some(def) => (*def).clone(),
            None => {
                let trigger = ctx.trigger.as_ref().ok_or_else(|| {
                    format!("{source}'s ability {} is gone and only a trigger carries its own def", identity.ability)
                })?;
                let effect = Effect::Triggered(std::sync::Arc::clone(&trigger.def));
                // PRE-LAYER ZONE: the printed text, which a rebuilt def carries
                // for the window and no rule reads.
                let printed = self.objects.get(&source).and_then(|obj| {
                    crate::objects::card_data::printed_place(&obj.card_data.abilities, identity.ability)
                        .map(|place| obj.card_data.abilities[place].rules_text)
                });
                crate::objects::card_data::AbilityDef::new(AbilityType::Triggered, printed.unwrap_or_else(|| "".into()), effect)
                    .with_id(identity.ability)
            }
        };
        Ok(except
            .iter()
            .map(|e| if names_it(e) { CopyException::Modifies(CharacteristicChange::GainsAbility(this.clone())) } else { e.clone() })
            .collect())
    }

    /// CR 707.9a–c — make a resolution's copy exceptions on the captured
    /// values, so they are the copy's copiable values (707.9b) and a copy of
    /// the copy has them too.
    ///
    /// "It doesn't copy that creature's color" keeps the copying object's own
    /// value (707.9c), read here, which is why [`Self::apply_copy`] hands a
    /// copy that keeps one a single object per row. 707.9e's additions and
    /// 707.9f's conditions are an entry's, and refused.
    fn make_copy_exceptions(
        &self,
        values: &mut crate::engine::layers::copy::CopiableValues,
        except: &[CopyException],
        affected: &[ObjectId],
    ) -> Result<(), String> {
        for exception in except {
            match exception {
                CopyException::Modifies(_) | CopyException::DoesNotCopy(_) => {}
                CopyException::Additionally(_) | CopyException::If(..) => {
                    return Err(format!("{exception:?} is about a permanent entering (CR 707.9e, 707.9f), not a resolution's copy"));
                }
            }
        }
        let own = match affected {
            [only] => crate::engine::layers::copiable_values(self, *only),
            _ => None,
        };
        let exceptions: Vec<&CopyException> = except.iter().collect();
        values.except(&exceptions, own.as_ref())
    }

    /// CR 609.7a — ask for the source of damage a
    /// [`EffectPrimitive::CreateReplacement`] names and write it into the def's
    /// pattern.
    ///
    /// > 609.7a ... The source is chosen when the effect is created.
    ///
    /// **The pattern field, not the affected set** — which is the whole reason
    /// `PatternFill` exists beside the recipient. Circle of Protection: Red's
    /// row is around *you* and watches *one object*; a `Choose` recipient
    /// could carry the object and would then have nothing left to say the row
    /// is about a player.
    ///
    /// `Ok(None)` is CR 101.3's impossible instruction: with no legal source
    /// there is nothing to choose and no row worth adding. `Err` is reserved
    /// for a def whose pattern has no `SourcePattern` to fill, which is a card
    /// that would silently do nothing.
    fn fill_chosen_damage_source(
        &self,
        def: &ReplacementDef,
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
    ) -> Result<Option<ReplacementDef>, String> {
        use crate::types::replacement::EventPattern;

        let EventPattern::DealDamage { source: Some(pattern), .. } = &def.pattern else {
            return Err(format!(
                "an `EffectPrimitive::CreateReplacement` on {:?} asks for CR 609.7a's chosen \
                 source, but its pattern is {:?} — only an \
                 `EventPattern::DealDamage` with a `SourcePattern` has a field to \
                 write the choice into.",
                ctx.source, def.pattern
            ));
        };
        // The shape is the card's and the object is the resolution's, so an
        // authored id would be one the choice then overwrote —
        // `EffectPrimitive::Restrict`'s `debug_assert` one level down.
        debug_assert!(
            pattern.object.is_none(),
            "an `EffectPrimitive::CreateReplacement` on {:?} authored a chosen damage source \
             ({:?}) that the resolution then overwrote. Write \
             `SourcePattern::chosen()` or `SourcePattern::matching(..)`.",
            ctx.source,
            pattern.object
        );

        let candidates = crate::oracle::legality::damage_sources(self, None);
        // None is CR 101.3's impossible instruction, and the effect does nothing.
        if candidates.is_empty() {
            return Ok(None);
        }
        let chosen = crate::decision::ask::ask_choose_damage_source_to_prevent_or_replace(dp, self, ctx.controller, ctx.source, &candidates);

        let mut filled = def.clone();
        if let EventPattern::DealDamage { source: Some(pattern), .. } = &mut filled.pattern {
            pattern.object = Some(chosen);
        }
        Ok(Some(filled))
    }

    /// [`EffectRecipient::ChosenBy`]: each player the chooser names picks, in
    /// APNAP order (CR 101.4), from the choice's scope, and every pick comes
    /// back in that order for the verb to act on at once. A candidate is one
    /// the verb's own event may act on (CR 101.2).
    fn choose_as_it_applies(
        &mut self,
        primitive: &EffectPrimitive,
        choice: &Choice,
        declared: DeclaredInstances<'_>,
        walk: &mut ResolutionWalk,
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
    ) -> Result<Vec<ObjectOrPlayerId>, String> {
        let choosers: Vec<PlayerId> = match &choice.chooser {
            chooser @ (EffectRecipient::Target(..) | EffectRecipient::SameTargetInstanceAs(_)) => {
                match instance_of(chooser, declared, &mut walk.instance_cursor) {
                    Some((ix, _)) => ctx
                        .targets
                        .instance(ix)
                        .iter()
                        .filter_map(|t| match t {
                            ObjectOrPlayerId::Player(pid) => Some(*pid),
                            ObjectOrPlayerId::Object(_) => None,
                        })
                        .collect(),
                    None => Vec::new(),
                }
            }
            chooser => self
                .players_named_by(chooser, ctx)?
                .ok_or_else(|| format!("{:?} names no player to make a choice", chooser))?,
        };
        let mut chosen = Vec::new();
        for player in choosers {
            for pick in &choice.picks {
                let mut candidates = Vec::new();
                // "A permanent of their choice of that type": the pick's
                // filter with what a choose step kept written in. A type
                // never chosen describes no permanent to pick.
                let among = self.filter_as_read_now(&pick.filter, ctx)?;
                match (choice.among, &among) {
                    (ChoiceScope::ChoosersPermanents, Some(among)) => {
                        for id in crate::oracle::board::permanents_controlled_by(self, player) {
                            if self.matches_for_effect(id, among, ctx)
                                && self.admits(primitive, id, &[], ctx)?
                            {
                                candidates.push(ObjectOrPlayerId::Object(id));
                            }
                        }
                    }
                    (ChoiceScope::ChoosersPermanents, None) => {}
                }
                let count = match &pick.count {
                    PickCount::Exactly(amount) => self.evaluate_amount(amount, ctx, None)? as usize,
                    PickCount::All => {
                        chosen.extend(candidates);
                        continue;
                    }
                };
                let n = count.min(candidates.len());
                chosen.extend(crate::decision::ask::ask_choose_without_targeting(
                    dp, self, player, ctx.source, &candidates, n, n,
                ));
            }
        }
        Ok(chosen)
    }

    /// The event `primitive` proposes for one object: the one table an object
    /// verb's batch and a choice's "can't" check both read, so the event a
    /// candidate is checked against is the event performed. `None` for an
    /// object the verb cannot act on where it is; `Err` for a verb that acts
    /// on no object.
    fn event_for(
        &self,
        primitive: &EffectPrimitive,
        object: ObjectId,
        targets: &[ObjectOrPlayerId],
        ctx: &ResolutionContext,
    ) -> Result<Option<GameAction>, String> {
        let is_permanent = self.battlefield.contains_key(&object);
        Ok(match primitive {
            EffectPrimitive::Destroy { cant_be_regenerated } => {
                is_permanent.then_some(GameAction::Destroy { object, cant_be_regenerated: *cant_be_regenerated })
            }
            // CR 701.13a — from wherever the object is.
            EffectPrimitive::Exile => self.objects.get(&object).map(|obj| GameAction::ZoneChange {
                object,
                from: obj.zone,
                to: Zone::Exile,
                act: ZoneChangeAct::Put,
            }),
            EffectPrimitive::Sacrifice => is_permanent.then_some(GameAction::ZoneChange {
                object,
                from: Zone::Battlefield,
                to: Zone::Graveyard,
                act: ZoneChangeAct::Sacrificed,
            }),
            // To its owner's hand or library (CR 400.3), from wherever it is.
            EffectPrimitive::ReturnToHand | EffectPrimitive::ShuffleIntoLibrary => {
                let to = if matches!(primitive, EffectPrimitive::ReturnToHand) { Zone::Hand } else { Zone::Library };
                self.objects.get(&object).map(|obj| GameAction::ZoneChange { object, from: obj.zone, to, act: ZoneChangeAct::Put })
            }
            EffectPrimitive::Tap => is_permanent.then_some(GameAction::Tap { object }),
            EffectPrimitive::BecomeBlocked => is_permanent.then_some(GameAction::BecomeBlocked { attacker: object }),
            EffectPrimitive::Untap => is_permanent.then_some(GameAction::Untap { object }),
            EffectPrimitive::AddCounters { kind, amount, put_by } => match is_permanent {
                false => None,
                true => Some(GameAction::AddCounters {
                    subject: ObjectOrPlayerId::Object(object),
                    counter: *kind,
                    n: self.evaluate_amount(amount, ctx, None)? as u32,
                    by: self.resolve_player_ref(put_by, targets, ctx)?,
                }),
            },
            // CR 608.2c: the resolution's controller removes them.
            EffectPrimitive::RemoveCounters(counter, amount) => match is_permanent {
                false => None,
                true => Some(GameAction::RemoveCounters {
                    subject: ObjectOrPlayerId::Object(object),
                    counter: *counter,
                    n: self.evaluate_amount(amount, ctx, None)? as u32,
                    by: Some(ctx.controller),
                }),
            },
            other => return Err(format!("{:?} acts on no object, so it has no event for {}", other, object)),
        })
    }

    /// [`Self::event_for`] over the objects of a target slice, in its order.
    fn events_for(
        &self,
        primitive: &EffectPrimitive,
        targets: &[ObjectOrPlayerId],
        ctx: &ResolutionContext,
    ) -> Result<Vec<GameAction>, String> {
        let mut batch = Vec::new();
        for target in targets {
            if let ObjectOrPlayerId::Object(id) = *target {
                batch.extend(self.event_for(primitive, id, targets, ctx)?);
            }
        }
        Ok(batch)
    }

    /// May the verb act on `object` at all: it has an event there, and no
    /// "can't" forbids the event this resolution would cause (CR 101.2 —
    /// `cant-effects-architecture.md` §4.9's candidate filter).
    fn admits(
        &self,
        primitive: &EffectPrimitive,
        object: ObjectId,
        targets: &[ObjectOrPlayerId],
        ctx: &ResolutionContext,
    ) -> Result<bool, String> {
        Ok(match self.event_for(primitive, object, targets, ctx)? {
            None => false,
            Some(action) => !crate::engine::restriction::is_prohibited(
                self,
                &crate::engine::restriction::Query::EventHappens {
                    action: &action,
                    cause: ctx.cause(),
                    lookahead: None,
                },
            ),
        })
    }

    /// `filter` asked of `id` for this resolution's effect: "you" is its
    /// controller (CR 109.5) and "another" is other than its source, the
    /// object `ResolutionContext::effect_source` names (`codebase-state.md`
    /// item 229).
    fn matches_for_effect(&self, id: ObjectId, filter: &ObjectFilter, ctx: &ResolutionContext) -> bool {
        let identity = self.filter_identity_for(ctx);
        self.object_matches_filter(ObjectInformation::Current(id), filter, &mut TextReferents { game: self, you: ctx.controller, identity })
    }

    /// The identities a filter in this resolution's text reads: "another" is
    /// other than its source, and its trigger's event names "that creature".
    fn filter_identity_for<'a>(&'a self, ctx: &'a ResolutionContext) -> FilterIdentity<'a> {
        let named = self.condition_objects(ctx.ability_source, ctx.trigger.as_ref());
        FilterIdentity::for_text_of(ctx.effect_source(), EarlierTargets::None).naming(named)
    }

    /// CR 701.6a — a spell countered goes to its owner's graveyard, through
    /// `change_zone` so the CR 614 pipeline sees it, and the `StackEntry`
    /// goes with it. An object that is no spell on the stack is not one to
    /// counter this way.
    fn counter_spell(&mut self, id: ObjectId, ctx: &ResolutionContext, actx: &ActionContext) -> Result<(), String> {
        // Its controller read while it is a spell (CR 108.4a: a card in a
        // graveyard has none), and its frame as the move took it, for CR
        // 603.10e's look-back at the spell.
        if !self.stack.contains(&id) || !self.is_spell_on_stack(id) {
            return Ok(());
        }
        let Some(controller) = crate::oracle::characteristics::get_effective_controller(self, id) else { return Ok(()) };
        let spell = self.object_ref(id).ok_or_else(|| format!("countering {id}, which is in no zone"))?;
        self.change_zone(id, crate::types::zones::Zone::Graveyard, ZoneChangeAct::Countered, actx)?;
        let lki = self.lki(spell).cloned().ok_or_else(|| format!("countering {id}, which left the stack unframed"))?;
        debug_assert_eq!(lki.characteristics().controller, controller, "{id}'s frame names another controller than the stack's");
        let countered = crate::events::event::GameEvent::SpellCountered { countered_by: self.existence_for_record(ctx.source)?, lki };
        self.emit_event(countered, actx.cause)
    }

    /// CR 701.6b's ability: it ceases to exist, removed from the stack and
    /// put into no zone.
    fn counter_ability(&mut self, id: ObjectId, ctx: &ResolutionContext, actx: &ActionContext) -> Result<(), String> {
        if self.stack.contains(&id)
            && let Some(entry) = self.ability_leaves_the_stack(id)
            && let Some(identity) = entry.ability_ref
        {
            let countered_by = self.existence_for_record(ctx.source)?;
            let countered = crate::events::event::GameEvent::AbilityCountered { identity, controller: entry.controller, countered_by };
            self.emit_event(countered, actx.cause)?;
        }
        Ok(())
    }

    /// The objects or players one member of an `AllOf` recipient names, as that
    /// recipient would on its own: this object, the object or player that
    /// played a part in the triggering event, the object a delayed trigger
    /// refers to, or each permanent a filter matches now. A member that
    /// targets or chooses is refused loudly: its instance would need a place
    /// in the announcement, which a group does not give it yet.
    fn resolve_group_member(&self, member: &EffectRecipient, ctx: &ResolutionContext) -> Result<Vec<ObjectOrPlayerId>, String> {
        Ok(match member {
            EffectRecipient::ThisObject => self.this_object(ctx).map(ObjectOrPlayerId::Object).into_iter().collect(),
            EffectRecipient::TriggerEventObject(_) | EffectRecipient::TriggerEventPlayer | EffectRecipient::Referenced => {
                self.bound_targets(member, ctx)?
            }
            EffectRecipient::FilteredPermanents(filter) => {
                self.permanents_matching(filter, ctx)?.into_iter().map(ObjectOrPlayerId::Object).collect()
            }
            other => {
                return Err(format!(
                    "{other:?} is no member an `AllOf` resolves on {:?}: a member is this object, a trigger's bound fact or a filtered sweep",
                    ctx.source
                ));
            }
        })
    }

    /// "Each [permanent] you control": every permanent the filter matches
    /// now, in id order for the CR 616.1 prompt and the log. CR 611.2c
    /// fixes that set as the effect begins, so a creature that becomes an Elf
    /// later is not in it (Elvish Warmaster's third ruling).
    fn permanents_matching(&self, filter: &ObjectFilter, ctx: &ResolutionContext) -> Result<Vec<ObjectId>, String> {
        let Some(filter) = self.filter_as_read_now(filter, ctx)? else { return Ok(Vec::new()) };
        Ok(self.battlefield.keys().filter(|&id| self.matches_for_effect(id, &filter, ctx)).collect())
    }

    /// `targets` as a row keeps them: each object by identity, at the epoch
    /// it has now. An object an earlier part of this effect moved is the one
    /// it moved, which CR 400.7j lets the rest of the effect find.
    fn target_refs(&self, targets: &[ObjectOrPlayerId]) -> Vec<crate::types::ids::ObjectOrPlayer> {
        targets.iter().filter_map(|&target| self.target_ref(target)).collect()
    }

    /// The text of the ability `ctx` is resolving, while its source has it:
    /// what a row it makes keeps. `None` for a spell.
    fn text_of_the_ability_resolving(&self, ctx: &ResolutionContext) -> Option<&'static str> {
        let identity = self.resolving.as_ref().filter(|resolving| resolving.id == ctx.source)?.identity?;
        crate::decision::question::index_and_text_of_effective_ability(self, identity.source.id, identity.ability).rules_text()
    }

    /// The permanents among what an atom acts on, those on the battlefield
    /// now: a target that left is CR 608.2b's illegal one, and gets nothing.
    fn permanents_among(&self, found: &[ObjectOrPlayerId]) -> Vec<ObjectId> {
        found.iter()
            .filter_map(|t| {
                if let ObjectOrPlayerId::Object(id) = t
                    && self.battlefield.contains_key(id) {
                    return Some(*id);
                }
                None
            })
            .collect()
    }

    /// Resolved targets that are on the battlefield **or** the stack — CR
    /// 108.4's "a card doesn't have a controller unless that card represents a
    /// permanent or spell".
    ///
    /// The wider sibling of `permanents_among`, and only Layer 2
    /// wants it: every other continuous effect describes a characteristic a
    /// permanent has, while control is the one thing a spell also has.
    fn collect_permanent_or_spell_targets(&self, targets: &[ObjectOrPlayerId]) -> Vec<ObjectId> {
        targets
            .iter()
            .filter_map(|t| match t {
                ObjectOrPlayerId::Object(id)
                    if self.battlefield.contains_key(id)
                        || self.stack_entries.contains_key(id) =>
                {
                    Some(*id)
                }
                _ => None,
            })
            .collect()
    }

    // --- Helper: evaluate AmountExpr ---

    /// Where the resolution in progress starts in the event window: the
    /// number its first record would take, whatever that record turns out to
    /// be. "Dealt this way" reads the resolution's damage records from there.
    fn resolution_began_at(&self) -> Result<crate::events::event::EventId, String> {
        self.resolving
            .as_ref()
            .map(|resolving| resolving.began_at)
            .ok_or_else(|| "damage dealt this way has no meaning outside a resolution".to_string())
    }

    /// An amount's value. `announced_x` is the X announced for a spell or
    /// ability that is not resolving yet (CR 601.2b), which a count of
    /// targets reads as its targets are announced (CR 601.2c); `None` reads
    /// the X of the object resolving.
    pub(crate) fn evaluate_amount(
        &self,
        amount: &AmountExpr,
        _ctx: &ResolutionContext,
        announced_x: Option<u64>,
    ) -> Result<u64, String> {
        match amount {
            AmountExpr::Fixed(n) => Ok(*n),
            // CR 107.3 — the X chosen for the spell or ability resolving, which
            // its stack entry carried since the cast, and a delayed trigger's
            // its creator's (107.3n). A rider resolves no stack object, and has
            // none.
            AmountExpr::X => {
                self.note_binding_read(_ctx, TriggerBindingReads::X);
                announced_x
                    .or_else(|| self.resolving_for(_ctx).and_then(|resolving| resolving.x_value))
                    .ok_or_else(|| format!("{} resolves with no X chosen for AmountExpr::X to read", _ctx.source))
            }
            // The permanents a selector names, as they are now (CR 608.2h),
            // "you" the resolution's controller: Ajani, Nacatl Avenger's "the
            // number of creatures you control".
            // A hand's size, which any player may count (CR 402.3): "discard
            // your hand" is a discard of this many.
            AmountExpr::CountOf(set) => {
                if let Some(whose) = set.whose_hand() {
                    let player = self.resolve_player_ref(whose, _ctx.targets.all(), _ctx)?;
                    return Ok(self.get_player(player)?.hand.len() as u64);
                }
                let filter = match set {
                    ObjectSet::Filter { filter, zones } if *zones == ZoneSet::BATTLEFIELD => filter,
                    other => return Err(format!("CountOf({other:?}) resolution not yet implemented")),
                };
                let filter = self
                    .filter_as_read_now(filter, _ctx)?
                    .ok_or_else(|| format!("{amount:?} on {:?} counts what a choice describes, and the choice was never made", _ctx.source))?;
                let counted = self.battlefield.keys().filter(|&id| self.matches_for_effect(id, &filter, _ctx));
                Ok(counted.count() as u64)
            }
            AmountExpr::CardTypesAmong(_set) => {
                Err("CardTypesAmong amount resolution not yet implemented".to_string())
            }
            AmountExpr::Plus(inner, n) => Ok(self.evaluate_amount(inner, _ctx, announced_x)? + n),
            // "You" is the controller, and the text's "this" its source: the
            // permanent whose ability it is (CR 113.7a), not the ability.
            AmountExpr::History(span, history) => {
                let (you, source) = (_ctx.controller, _ctx.effect_source());
                let mut filter_matches =
                    |filter: &ObjectFilter, object: ObjectInformation<'_>| self.object_matches_filter_of_source(object, filter, you, source);
                Ok(self.history.total(history, *span, you, self.turn_number, &mut filter_matches, &|_| {}))
            }
            AmountExpr::TargetPower => {
                Err("TargetPower amount resolution not yet implemented".to_string())
            }
            // "That many" on a triggered ability: the matched records' amount,
            // through the arm's projection. Refused outside a trigger and for
            // an arm that carries no quantity, rather than answering 0.
            AmountExpr::TriggerEventAmount => {
                let binding = _ctx.trigger.as_ref().ok_or_else(|| {
                    "TriggerEventAmount has no meaning outside a triggered ability's resolution".to_string()
                })?;
                self.note_binding_read(_ctx, TriggerBindingReads::AMOUNT);
                self.bound_amount(binding).ok_or_else(|| {
                    format!("{:?} carries no amount for TriggerEventAmount to read", binding.event())
                })
            }
            // "The sacrificed creature's power": the one object its payment
            // used by that act, as it last existed (CR 608.2h), since the move
            // that paid the cost ended that existence.
            AmountExpr::ValueOf(object, value) => {
                let ObjectAntecedent::PaidWith(act) = object else {
                    return Err(format!("{amount:?}: only an object a payment used is read as a `ValueOf` yet"));
                };
                let resolving = self.resolving_for(_ctx).ok_or_else(|| format!("{amount:?} has no meaning outside a resolving spell or ability"))?;
                let mut used = resolving.cost_choices.used_by(*act);
                let (Some(one), None) = (used.next(), used.next()) else {
                    return Err(format!("{amount:?} reads one object, and {} used none or several", _ctx.source));
                };
                let chars = one.object().and_then(|existence| self.lki(existence)).map(Lki::characteristics).ok_or_else(|| {
                    format!("{amount:?}: {one:?} moved to pay a cost, and no last known information answers for it, which is a missed capture")
                })?;
                let read = match value {
                    ObjectValue::Power => chars.power,
                    ObjectValue::Toughness => chars.toughness,
                };
                Ok(read.unwrap_or(0).max(0) as u64)
            }
            // "The chosen number", "that many": what a choose step kept. A
            // step that reads a number never chosen is passed over before it
            // acts (`reads_a_choice_never_made`, CR 608.2b), so one met here
            // is a read its list does not name.
            // "Loses that much life" after "each player with the highest
            // number": the highest number chosen this way.
            AmountExpr::HighestNumberChosen => {
                let highest = self.filtered_answers(AnswerFilter::HighestNumber, _ctx)?.unwrap_or_default().first().map(|answer| &answer.value);
                match highest {
                    Some(ChosenValue::Number(number)) => Ok(*number),
                    Some(other) => Err(format!("{amount:?} on {:?} reads a number, and the answer is {other:?}", _ctx.source)),
                    None => Err(format!("{amount:?} on {:?} reads the highest number chosen, and no number was", _ctx.source)),
                }
            }
            AmountExpr::CountOfAnswers(filter) => match self.filtered_answers(*filter, _ctx)? {
                Some(answers) => Ok(answers.len() as u64),
                None => Err(format!("{amount:?} on {:?} counts the answers to a choice never made", _ctx.source)),
            },
            AmountExpr::TheChosen(kind) => match self.the_single_answer(*kind, AnswerScope::LatestChoice, _ctx)? {
                Some(ChosenValue::Number(number)) => Ok(*number),
                Some(other) => Err(format!("{amount:?} on {:?} reads a number, and the choice kept {other:?}", _ctx.source)),
                None => Err(format!("{amount:?} on {:?} reads a number no choose step has kept", _ctx.source)),
            },
            // "Its power", "its toughness" (CR 608.2h). A negative value is
            // no amount: Paladin of Atonement's ruling gains nothing, and
            // loses nothing, for toughness below 0.
            AmountExpr::TriggerEventPower(role) | AmountExpr::TriggerEventToughness(role) => {
                let binding = _ctx.trigger.as_ref().ok_or_else(|| {
                    format!("{:?} has no meaning outside a triggered ability's resolution", amount)
                })?;
                self.note_binding_read(_ctx, TriggerBindingReads::CHARACTERISTICS | TriggerBindingReads::event_role(*role));
                let chars = self.bound_characteristics(binding, *role).ok_or_else(|| {
                    format!(
                        "{:?}: the bound object has left since the event and no last known information answers for it, which is a missed capture",
                        amount
                    )
                })?;
                let value = match amount {
                    AmountExpr::TriggerEventPower(_) => chars.power,
                    _ => chars.toughness,
                };
                Ok(value.unwrap_or(0).max(0) as u64)
            }
            // The source's counters as CR 608.2h reads it: as it last existed
            // once it has left, a dies trigger's own or a sacrifice paid as the
            // cost; on the battlefield, where the ability expected it, while
            // it is still that object. Neither is a missed capture.
            AmountExpr::ThisObjectsCounters(kind) => {
                self.note_binding_read(_ctx, TriggerBindingReads::SOURCE);
                if let Some(lki) = self.source_lki(_ctx) {
                    return Ok(u64::from(lki.counters(*kind)));
                }
                let source = self.this_object(_ctx).ok_or_else(|| {
                    format!(
                        "{:?}: the source of {} has left and no last known information answers for it, which is a missed capture",
                        amount, _ctx.source
                    )
                })?;
                Ok(self.battlefield.get(&source).map_or(0, |entry| u64::from(entry.counter_count(*kind))))
            }
            // "This creature's power" is a *replacement effect's* question: CR 614.12
            // asks it of a permanent about to enter, and
            // `replacement::evaluate_enter_template` is the one evaluator that knows
            // whether to read the board or the look-ahead frame (Master Biomancer).
            AmountExpr::ThisObjectsPower => Err(
                "ThisObjectsPower has no meaning at resolution time; it is evaluated against the CR 614.12 frame when an entry replacement is applied"
                    .to_string(),
            ),
            AmountExpr::TargetToughness => {
                Err("TargetToughness amount resolution not yet implemented".to_string())
            }
            // The damage records this resolution performed, whichever object
            // dealt them (Windswift Slice's creature); a rider's or a mana
            // ability's are another resolution's. The window holds them
            // until the resolution ends.
            AmountExpr::DamageDealtThisWay | AmountExpr::ExcessDamageDealtThisWay => {
                let excess_only = matches!(amount, AmountExpr::ExcessDamageDealtThisWay);
                Ok(self
                    .events
                    .resolution_records(_ctx.stamp(), self.resolution_began_at()?)
                    .map(|record| match &record.event {
                        GameEvent::DamageDealt { excess, .. } if excess_only => *excess,
                        GameEvent::DamageDealt { amount, .. } => *amount,
                        _ => 0,
                    })
                    .sum())
            }
            // The discards this resolution performed, one record a card (CR
            // 701.9a), as the damage above is this resolution's own.
            AmountExpr::DiscardedThisWay => Ok(self
                .events
                .resolution_records(_ctx.stamp(), self.resolution_began_at()?)
                .filter(|record| matches!(record.event, GameEvent::ZoneChange { act: ZoneChangeAct::Discarded, .. }))
                .count() as u64),
            // CR 615.5's "that much"/"that many". Only a rider sets the field, so
            // outside a `ReplacementDef::then` this leaf asks a question its context
            // cannot answer, and a 0 would be silently wrong.
            AmountExpr::ReplacedAmount => match _ctx.replaced_event {
                Some(ReplacedEvent::Damage { amount, .. } | ReplacedEvent::Amount(amount)) => Ok(amount),
                Some(ReplacedEvent::NoAmount) => {
                    Err("ReplacedAmount: the event this rider replaced carried no amount".to_string())
                }
                None => Err("ReplacedAmount has no meaning outside a CR 615.5 rider".to_string()),
            },
            // Doubling Cube's "each type of unspent mana you have": the
            // controller's pool now, restricted units counted by their type
            // (CR 106.6 — a restriction "doesn't affect the mana's type").
            AmountExpr::UnspentMana(mana_type) => {
                Ok(self.get_player(_ctx.controller)?.mana_pool.unspent(*mana_type))
            }
            // The other number a CR 615.5 rider may refer to, which only damage
            // has, and the same refusal outside one.
            AmountExpr::DamagePrevented => match _ctx.replaced_event {
                Some(ReplacedEvent::Damage { prevented, .. }) => Ok(prevented),
                Some(ReplacedEvent::Amount(_) | ReplacedEvent::NoAmount) => {
                    Err("DamagePrevented: the event this rider replaced was not damage".to_string())
                }
                None => Err("DamagePrevented has no meaning outside a CR 615.5 rider".to_string()),
            },
            // Saturating rather than checked: the inner amount is a damage or life
            // number and the factor is printed on a card, and a debug panic or a
            // release wrap is not an answer. `AmountRewrite::Multiplier` saturates too.
            AmountExpr::Multiply(inner, n) => {
                Ok(self.evaluate_amount(inner, _ctx, announced_x)?.saturating_mul(*n))
            }
            // CR 103.4's number is the game's, and never below zero.
            AmountExpr::StartingLifeTotal => Ok(self.starting_life.max(0) as u64),
            // Meaningful only inside the layer walk, where "it" is the object
            // the continuous effect is being applied to. A resolving spell has
            // no such object — see `compute::evaluate_pt_value`.
            AmountExpr::AffectedManaValue => Err(
                "AffectedManaValue has no meaning at resolution time; it is evaluated \
                 per-object during the layer walk"
                    .to_string(),
            ),
        }
    }

    // --- Helper: determine which player an effect applies to ---

    /// "Its owner" of the resolving effect's source (CR 108.3), wherever the
    /// source has gone (`owner_of`).
    fn source_owner_of(&self, ctx: &ResolutionContext) -> Result<PlayerId, String> {
        let source = ctx.effect_source();
        self.owner_of(source).ok_or_else(|| format!("{source} is gone, and nothing kept its last known information to say who owned it"))
    }

    /// The player an instruction names as it is applied (CR 608.2d): who
    /// puts the counters on for `EffectPrimitive::AddCounters` and `GetCounters`
    /// (CR 122.6a's shape on a proposal), who chooses for `Effect::Optional`,
    /// and who gains control for `GainControl`. "An opponent" none of its
    /// recipients is (Akroan Horse's, which targets no one) is its
    /// controller's choice among the opponents still in the game, asked only
    /// when there are two or more. Every other reference reads as
    /// [`Self::resolve_player_ref`] reads it.
    fn player_the_instruction_names(
        &self,
        who: &PlayerRef,
        recipients: &[ObjectOrPlayerId],
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
    ) -> Result<PlayerId, String> {
        if matches!(who, PlayerRef::Opponent) && Self::opponent_among(recipients, ctx).is_none() {
            let opponents = self.opponents_of(ctx.controller);
            if opponents.len() > 1 {
                let (is_secret_choice, choosing_for_player) = (false, ctx.controller);
                return Ok(crate::decision::ask::ask_choose_player(dp, self, ctx.controller, ctx.effect_source(), is_secret_choice, choosing_for_player, &opponents));
            }
        }
        self.resolve_player_ref(who, recipients, ctx)
    }

    /// The opponent among the objects and players an instruction acts on,
    /// when one is: a targeted opponent, for every printed shape.
    fn opponent_among(recipients: &[ObjectOrPlayerId], ctx: &ResolutionContext) -> Option<PlayerId> {
        recipients.iter().find_map(|recipient| match recipient {
            ObjectOrPlayerId::Player(pid) if *pid != ctx.controller => Some(*pid),
            _ => None,
        })
    }

    /// `You` is the effect's controller — every printed one-shot, and the
    /// card writes it. `Opponent` is the opponent among the instruction's
    /// recipients when one is, else the only opponent still in the game;
    /// with several, an instruction asks
    /// ([`Self::player_the_instruction_names`]), and a read, which cannot
    /// ask, is loud. `NamedBy` is the player a recipient names: a trigger's
    /// "that player" (Bold Plagiarist's "*they* put", ward's payer).
    /// `ControllerOf` is the controller of the object one names (Mana Leak's
    /// "its controller").
    fn resolve_player_ref(
        &self,
        by: &PlayerRef,
        recipients: &[ObjectOrPlayerId],
        ctx: &ResolutionContext,
    ) -> Result<PlayerId, String> {
        Ok(match by {
            PlayerRef::You => ctx.controller,
            PlayerRef::Player(pid) => *pid,
            PlayerRef::Owner => self.source_owner_of(ctx)?,
            PlayerRef::Opponent => {
                match Self::opponent_among(recipients, ctx) {
                    Some(pid) => pid,
                    None => {
                        let opponents = self.opponents_of(ctx.controller);
                        match opponents.as_slice() {
                            [only] => *only,
                            others => {
                                return Err(format!(
                                    "a read names \"an opponent\" none of its recipients is, and player {} has {} \
                                     opponents in the game: the choice is the instruction's (CR 608.2d), \
                                     which a read cannot ask",
                                    ctx.controller,
                                    others.len()
                                ))
                            }
                        }
                    }
                }
            }
            PlayerRef::DefendingPlayer(creature) => self.defending_player_of(*creature, ctx).ok_or_else(|| {
                format!("{:?} on {:?} names \"defending player\", and its creature attacks nothing", by, ctx.source)
            })?,
            // CR 802.2a: with two or more, which one is the controller's choice.
            PlayerRef::AnyDefendingPlayer => {
                let defending: Vec<PlayerId> =
                    self.players_in_game_apnap().into_iter().filter(|&player| self.is_defending_player(player)).collect();
                match defending.as_slice() {
                    [only] => *only,
                    others => {
                        return Err(format!(
                            "{:?} on {:?} names \"defending player\" with no creature to settle which, and \
                             there are {} defending players: the controller's choice (CR 802.2a) is not asked here",
                            by,
                            ctx.source,
                            others.len()
                        ))
                    }
                }
            }
            PlayerRef::NamedBy(recipient) => self.player_named_by(recipient, ctx)?,
            PlayerRef::ControllerOf(recipient) => self.controller_of_the_object_named_by(recipient, ctx)?,
            PlayerRef::AnyPlayer => {
                return Err(format!(
                    "\"any player\" on {:?} names no one player: an `Effect::Optional`'s chooser asks each in turn (CR 101.4), and nothing else reads it",
                    ctx.source
                ))
            }
            PlayerRef::Named(PlayerAntecedent::ChoosingFor) => {
                return Err(format!(
                    "{:?} names the player a choice is for outside what a choose step chooses among, which is the one place it is written in",
                    ctx.source
                ))
            }
        })
    }

    /// `PlayerRef::NamedBy`'s player: the one `recipient` names as the
    /// instruction applies, "that player" a trigger's binding or "target
    /// player" an announced instance. A recipient naming no one is loud, since
    /// a payer who cannot be found is a card written against a recipient that
    /// cannot name one; so is one naming an object, whose controller is
    /// `PlayerRef::ControllerOf`'s to name.
    fn player_named_by(&self, recipient: &EffectRecipient, ctx: &ResolutionContext) -> Result<PlayerId, String> {
        match self.first_named_by(recipient, ctx)? {
            Some(ObjectOrPlayerId::Player(player)) => Ok(player),
            Some(ObjectOrPlayerId::Object(id)) => Err(format!(
                "{recipient:?} names the object {id:?} where {:?}'s instruction names a player; \"its controller\" is `PlayerRef::ControllerOf`",
                ctx.source
            )),
            None => Err(format!("{recipient:?} names no one as {:?}'s instruction applies", ctx.source)),
        }
    }

    /// `PlayerRef::ControllerOf`'s player: the controller, now, of the object
    /// `recipient` names as the instruction applies (CR 108.4), Mana Leak's
    /// target spell's. Loud where it names no object, a player included.
    fn controller_of_the_object_named_by(&self, recipient: &EffectRecipient, ctx: &ResolutionContext) -> Result<PlayerId, String> {
        match self.first_named_by(recipient, ctx)? {
            Some(ObjectOrPlayerId::Object(id)) => crate::oracle::characteristics::get_effective_controller(self, id)
                .ok_or_else(|| format!("{recipient:?} names {id:?}, which no player controls as {:?}'s instruction applies", ctx.source)),
            Some(ObjectOrPlayerId::Player(player)) => Err(format!(
                "{recipient:?} names player {player} where {:?}'s instruction names an object's controller; that player is `PlayerRef::NamedBy`",
                ctx.source
            )),
            None => Err(format!("{recipient:?} names no object as {:?}'s instruction applies", ctx.source)),
        }
    }

    /// The first object or player `recipient` names for a player word that
    /// holds it, `PlayerRef::NamedBy` or `ControllerOf`: an announced
    /// instance, a trigger's binding, or a player a choose step kept.
    fn first_named_by(&self, recipient: &EffectRecipient, ctx: &ResolutionContext) -> Result<Option<ObjectOrPlayerId>, String> {
        let named = match recipient {
            EffectRecipient::SameTargetInstanceAs(ix) => ctx.targets.instance(*ix).to_vec(),
            // "That player", where a choose step kept one. A chosen object's
            // controller is no word yet.
            EffectRecipient::TheChosen(kind) => match self.the_single_answer(*kind, AnswerScope::LatestChoice, ctx)? {
                Some(ChosenValue::Player(player)) => vec![ObjectOrPlayerId::Player(*player)],
                _ => Vec::new(),
            },
            EffectRecipient::ChosenThisWay(kind) => match self.the_single_answer(*kind, AnswerScope::AllChoices, ctx)? {
                Some(ChosenValue::Player(player)) => vec![ObjectOrPlayerId::Player(*player)],
                _ => Vec::new(),
            },
            EffectRecipient::TriggerEventPlayer | EffectRecipient::TriggerEventObject(_) | EffectRecipient::Referenced => {
                self.bound_targets(recipient, ctx)?
            }
            other => {
                return Err(format!("{other:?} names no player for {:?}'s instruction; an instance or a trigger's fact does", ctx.source))
            }
        };
        Ok(named.first().copied())
    }

    /// CR 118.12 — `payer` may pay `mana` and `others` as the effect resolves;
    /// whether they did. Offered only when they can (CR 118.3), so one who
    /// can't is not asked and doesn't: Mana Leak counters a tapped-out
    /// player's spell. An X in `mana` is the one the resolving spell or
    /// ability has (CR 107.3a, 107.3i: Clash of Wills' {X}); with none, it is
    /// chosen as the payment is taken (107.3f), as an "any amount" is. Then
    /// mana abilities are activated (CR 605.3a), and the costs are paid in the
    /// order written (CR 608.2c) under the resolution's own cause. A window
    /// that ends with the cost unpaid is the payer declining: what they made
    /// stays in their pool (CR 106.4), and nothing is reversed, since CR
    /// 732.1's reversal is a cast's or an activation's. An amount they chose
    /// and could not pay is the offer's error, not their decline: they are
    /// asked again, below that amount, and may still decline
    /// (`mana-architecture.md#what-a-shortcut-in-the-check-may-get-wrong`).
    fn offer_payment(
        &mut self,
        payer: PlayerId,
        mana: Option<&ManaCost>,
        others: &[Cost],
        ctx: &ResolutionContext,
        dp: &dyn DecisionProvider,
    ) -> Result<bool, String> {
        // "This" in a cost is the object whose text asks (CR 113.7a); every
        // prompt names what is paid for, the resolving spell or ability.
        let source = ctx.effect_source();
        let announced_x = self.resolving_for(ctx).and_then(|resolving| resolving.x_value);
        let x_to_choose = mana.filter(|mana| mana.x_symbol_count() > 0 && announced_x.is_none());
        // An "any amount" is offered among the costs and never paid as one:
        // the amount chosen is added to the mana, and the rest are paid.
        let any_amount_of_mana = others.iter().find_map(|cost| match cost {
            Cost::AnyAmountOfMana(unit) => Some(*unit),
            _ => None,
        });
        let others_to_pay: Vec<Cost> = others.iter().filter(|cost| !matches!(cost, Cost::AnyAmountOfMana(_))).cloned().collect();
        let amounts_to_choose = others.len() - others_to_pay.len() + usize::from(x_to_choose.is_some());
        if amounts_to_choose > 1 {
            return Err(format!("{:?}'s payment has {amounts_to_choose} amounts to choose, an X or an \"any amount\" each, and one payment chooses one amount", ctx.source));
        }
        if x_to_choose.is_some() && payer != ctx.controller {
            return Err(format!(
                "{:?} asks player {payer} to pay an X no one has chosen: CR 107.3f gives that choice to the controller, and no card asks another payer for it",
                ctx.source
            ));
        }
        let as_offered = mana.map(|mana| match announced_x {
            Some(x) => mana.with_x_as(x),
            None => mana.clone(),
        });
        let offer = mana_then(as_offered.clone(), &others_to_pay);
        let least = mana_then(as_offered.as_ref().map(|mana| mana.with_x_as(0)), &others_to_pay);
        if !self.in_game(payer) || !self.can_pay_as_it_resolves(&least, payer, source) {
            return Ok(false);
        }
        let on_the_battlefield = self.battlefield.contains_key(&source).then_some(source);
        // Each retry offers less than the amount that failed, so the asking ends.
        let mut failed_at: Option<u64> = None;
        let (costs, amount) = loop {
            // As written, the "any amount" among them.
            let question = Question::PayCostsAsEffectResolves { source: ctx.source, costs: mana_then(as_offered.clone(), others) };
            if !crate::decision::ask::ask_yes_or_no(question, dp, self, payer, ctx.source) {
                return Ok(false);
            }
            let (costs, amount) = match (x_to_choose, any_amount_of_mana) {
                (Some(with_x), _) => {
                    let payable_amounts = crate::oracle::x_values::payable_values_of_x(self, payer, with_x, &others_to_pay, on_the_battlefield);
                    let variable_cost = Cost::Mana(with_x.clone());
                    let x = crate::decision::ask::ask_choose_amount_of_mana_to_pay(dp, self, payer, ctx.source, variable_cost, payable_amounts.less_than(failed_at));
                    (mana_then(Some(with_x.with_x_as(x)), &others_to_pay), Some(x))
                }
                (None, Some(unit)) => {
                    let payable_amounts = crate::oracle::x_values::payable_amounts_of_any_amount(self, payer, &offer, unit, on_the_battlefield);
                    let variable_cost = Cost::AnyAmountOfMana(unit);
                    let amount = crate::decision::ask::ask_choose_amount_of_mana_to_pay(dp, self, payer, ctx.source, variable_cost, payable_amounts.less_than(failed_at));
                    let mana = as_offered.clone().unwrap_or_else(ManaCost::zero).plus_amount_of(unit, amount);
                    (mana_then(Some(mana), &others_to_pay), Some(amount))
                }
                (None, None) => (offer.clone(), None),
            };
            self.run_mana_ability_window(payer, ctx.source, &costs, dp);
            if self.can_pay_costs(&costs, payer, source).is_ok() {
                break (costs, amount);
            }
            match amount {
                Some(failed) if failed > 0 => failed_at = Some(failed),
                _ => return Ok(false),
            }
        };
        let actx = ActionContext::resolving(dp, ctx);
        let plan = self.plan_payment_as_written(&costs, payer, source, ctx.source, &actx)?;
        self.pay_costs(&plan, payer, source, &actx)?;
        // Once paid, so a decline leaves no X behind for the next payer.
        if let Some(amount) = amount {
            self.choose_x_as_it_resolves(amount, ctx)?;
        }
        Ok(true)
    }

    /// CR 107.3f — the X a payment's amount chooses as the resolution makes
    /// it, which the rest of the resolution reads and a delayed trigger it
    /// creates carries (107.3n).
    fn choose_x_as_it_resolves(&mut self, x: u64, ctx: &ResolutionContext) -> Result<(), String> {
        let resolving = self
            .resolving
            .as_mut()
            .filter(|resolving| resolving.id == ctx.source)
            .ok_or_else(|| format!("{:?} chooses X as it resolves, and no stack object of its is resolving", ctx.source))?;
        if let Some(announced) = resolving.x_value {
            return Err(format!("{:?} has X {announced} already, and a payment's amount would be a second (CR 107.3f)", ctx.source));
        }
        resolving.x_value = Some(x);
        Ok(())
    }

    /// The players `group` names, over the seats still in the game, each once,
    /// in APNAP order (CR 101.4): the active player first, then the rest in
    /// turn order.
    fn players_in(&self, group: &Players, ctx: &ResolutionContext) -> Result<Vec<PlayerId>, String> {
        let named = match group.named {
            NamedPlayers::Nobody => None,
            NamedPlayers::ReplacedEventsPlayer => ctx.targets.instance(0).iter().find_map(|t| match t {
                ObjectOrPlayerId::Player(pid) => Some(*pid),
                ObjectOrPlayerId::Object(_) => None,
            }),
        };
        // "Each opponent who chose silence": only those whose answer the
        // filter keeps; none where nothing was chosen.
        let who_chose: Option<Vec<PlayerId>> = match group.answer_filter {
            None => None,
            Some(filter) => Some(self.players_who_chose(filter, ctx)?),
        };
        let in_group = |player: PlayerId| {
            (group.relation.contains(ctx.controller, player) || named == Some(player))
                && who_chose.as_ref().is_none_or(|who_chose| who_chose.contains(&player))
        };
        Ok(self.players_in_game_apnap().into_iter().filter(|&p| in_group(p)).collect())
    }

    /// A resolving effect's own "if" (CR 608.2c). CR 118.12's answer is the
    /// walk's to give, inside `All` too; every other leaf is the board's.
    fn resolution_condition_holds(
        &self,
        condition: &Condition,
        ctx: &ResolutionContext,
        walk: &ResolutionWalk,
    ) -> Result<bool, String> {
        Ok(match condition {
            Condition::CostAnswer(answer) => walk.last_cost_answer == Some(*answer),
            // CR 700.2's record, which only the resolution has: "if you chose
            // [that mode]".
            Condition::ModeChosen(mode) => walk.chosen_modes.as_ref().is_some_and(|modes| modes.contains(mode)),
            // What this resolution's choose steps kept: "if you are one of
            // those players", "if each opponent chose silence".
            Condition::PlayerIsAmong(player, group) => {
                let player = self.resolve_player_ref(player, &[], ctx)?;
                self.players_in(group, ctx)?.contains(&player)
            }
            Condition::EachPlayerChose(group, filter) => {
                let players = self.players_in(group, ctx)?;
                let who_chose = self.players_who_chose(*filter, ctx)?;
                !players.is_empty() && players.iter().all(|player| who_chose.contains(player))
            }
            Condition::GetsMoreVotes(word) => self.gets_more_votes(word, ctx)?,
            Condition::AllOf(conditions) => {
                for condition in conditions {
                    if !self.resolution_condition_holds(condition, ctx, walk)? {
                        return Ok(false);
                    }
                }
                true
            }
            Condition::Not(condition) => !self.resolution_condition_holds(condition, ctx, walk)?,
            // CR 109.5 — a resolving spell's or ability's "you" is its
            // controller, whatever has become of its source since; and the
            // source and "it" are read as they last existed once they have
            // left (CR 113.7a, 608.2h).
            other => {
                let source = ctx.effect_source();
                let objects = self.condition_objects(ctx.ability_source, ctx.trigger.as_ref());
                crate::engine::layers::condition::settled_holds(other, self, source, Some(ctx.controller), objects)
            }
        })
    }

    /// The players whose answer chosen this way `filter` keeps, in the
    /// order they gave it; nobody for a choice never made.
    fn players_who_chose(&self, filter: AnswerFilter, ctx: &ResolutionContext) -> Result<Vec<PlayerId>, String> {
        let answers = self.filtered_answers(filter, ctx)?.unwrap_or_default();
        Ok(answers.iter().filter_map(|answer| answer.choosing_for_player).collect())
    }

    /// The answers chosen this way that `filter` keeps, in the order given:
    /// those that are its word, or the highest number. `None` for a choice
    /// never made.
    fn filtered_answers(&self, filter: AnswerFilter, ctx: &ResolutionContext) -> Result<Option<Vec<&ChoiceAnswer>>, String> {
        let Some(answers) = self.answers_for(filter.kind(), AnswerScope::AllChoices, ctx) else { return Ok(None) };
        Ok(Some(match filter {
            AnswerFilter::Word(word) => answers.into_iter().filter(|answer| answer.value == ChosenValue::Word(word)).collect(),
            AnswerFilter::HighestNumber => {
                let numbers = answers
                    .iter()
                    .map(|answer| match answer.value {
                        ChosenValue::Number(number) => Ok(number),
                        ref other => Err(format!("{:?} picks out the highest number, and an answer was {other:?}", ctx.source)),
                    })
                    .collect::<Result<Vec<u64>, String>>()?;
                let highest = numbers.iter().max().copied();
                answers.into_iter().zip(numbers).filter(|(_, number)| Some(*number) == highest).map(|(answer, _)| answer).collect()
            }
            AnswerFilter::MostChosen(_) => {
                let most_chosen = Tally::of(&answers).map_err(|error| format!("{:?}: {error}", ctx.source))?.most_chosen();
                answers.into_iter().filter(|answer| most_chosen.contains(&&answer.value)).collect()
            }
        }))
    }

    /// "If time gets more votes": whether `word` was chosen this way more
    /// often than any other word. On a tie for most no word gets more votes,
    /// which is what "or the vote is tied" reads (Plea for Power).
    fn gets_more_votes(&self, word: &'static str, ctx: &ResolutionContext) -> Result<bool, String> {
        let answers = self.answers_for(ChoiceKind::Word, AnswerScope::AllChoices, ctx).unwrap_or_default();
        let tally = Tally::of(&answers).map_err(|error| format!("{:?}: {error}", ctx.source))?;
        Ok(tally.chosen_more_than_any_other() == Some(&ChosenValue::Word(word)))
    }

    /// "The player or planeswalker it's attacking" (CR 506.3): what
    /// `creature` is attacking, read as CR 608.2h reads it. A creature still
    /// on the battlefield answers with its attack now, and nothing once it has
    /// left combat; one that left the battlefield answers with the attack it
    /// left with (Fathom Fleet Swordjack's ruling).
    fn attacked_by(&self, creature: ObjectAntecedent, ctx: &ResolutionContext) -> Vec<ObjectOrPlayerId> {
        let objects = self.condition_objects(ctx.ability_source, ctx.trigger.as_ref());
        let attack = objects.object_for(creature, ctx.effect_source()).and_then(|it| it.attacking(self));
        match attack {
            Some(AttackTarget::Player(player)) => vec![ObjectOrPlayerId::Player(player)],
            Some(AttackTarget::Planeswalker(id) | AttackTarget::Battle(id)) => vec![ObjectOrPlayerId::Object(id)],
            None => Vec::new(),
        }
    }

    /// CR 508.4: what a creature this resolution puts onto the battlefield
    /// attacking may attack, read as it resolves, since only the resolution
    /// holds the binding that "that player" and "the same as that creature"
    /// name: everything that can be attacked, for its controller's choice;
    /// the named player's that `among` matches; or what the other creature is
    /// attacking, or was as it left (CR 702.49c). The entry's performer
    /// checks the candidate again as the creature enters (CR 508.4a).
    fn enters_attacking_candidates(&self, word: &EntersAttacking, ctx: &ResolutionContext) -> Result<EntersAttackingCandidates, String> {
        let candidates = match word {
            EntersAttacking::Chosen => self.what_can_be_attacked(),
            // "That player or a planeswalker they control": the named player's
            // defenses that `among` admits, with "you" the controller's and
            // each filter read from the source.
            EntersAttacking::Player { player, among } => match self.named_player(player, ctx)? {
                Some(named) => {
                    let names_player = |who: &PlayerRef, player: PlayerId| self.resolve_player_ref(who, &[], ctx).ok() == Some(player);
                    let matches_permanent = |filter: &ObjectFilter, id: ObjectId| {
                        self.object_matches_filter_of_source(ObjectInformation::Current(id), filter, ctx.controller, ctx.effect_source())
                    };
                    self.what_can_be_attacked()
                        .into_iter()
                        .filter(|&target| {
                            defending_player_for(self, target) == Some(named) && among.admits(target, &names_player, &matches_permanent)
                        })
                        .collect()
                }
                None => Vec::new(),
            },
            EntersAttacking::SameAs(creature) => {
                let objects = self.condition_objects(ctx.ability_source, ctx.trigger.as_ref());
                objects.object_for(*creature, ctx.effect_source()).and_then(|it| it.attacking(self)).into_iter().collect()
            }
        };
        Ok(EntersAttackingCandidates { candidates })
    }

    /// The one player `recipient` names as this resolution reads it, for an
    /// instruction that names a player beside its own recipient ("attacking
    /// that player"). Loud for a recipient that names no one player: "each
    /// opponent" names several, and an instance of "target" is the atom's own.
    fn named_player(&self, recipient: &EffectRecipient, ctx: &ResolutionContext) -> Result<Option<PlayerId>, String> {
        match (recipient, self.players_named_by(recipient, ctx)?) {
            (EffectRecipient::EachOf(_), _) | (_, None) => {
                Err(format!("{recipient:?} names no one player to attack, on {:?}", ctx.source))
            }
            (_, Some(players)) => Ok(players.first().copied()),
        }
    }

    /// The players `recipient` names from the resolution's context alone:
    /// "you", "each opponent" in APNAP order (CR 101.4), "defending player",
    /// "that player". `None` for a recipient that names objects, or players
    /// only through an instance of "target", which the walk reads.
    fn players_named_by(&self, recipient: &EffectRecipient, ctx: &ResolutionContext) -> Result<Option<Vec<PlayerId>>, String> {
        Ok(Some(match recipient {
            EffectRecipient::NoneNamed | EffectRecipient::Controller => vec![ctx.controller],
            EffectRecipient::EachOf(group) => self.players_in(group, ctx)?,
            EffectRecipient::DefendingPlayer(creature) => self.defending_player_of(*creature, ctx).into_iter().collect(),
            EffectRecipient::TriggerEventPlayer | EffectRecipient::TriggerEventObject(_) | EffectRecipient::Referenced => self
                .bound_targets(recipient, ctx)?
                .into_iter()
                .filter_map(|target| match target {
                    ObjectOrPlayerId::Player(player) => Some(player),
                    ObjectOrPlayerId::Object(_) => None,
                })
                .collect(),
            // "That player", "each player chosen this way": each player the
            // answers chose, once; no one where it chose nothing.
            EffectRecipient::TheChosen(kind) | EffectRecipient::ChosenThisWay(kind) => {
                let scope = match recipient {
                    EffectRecipient::TheChosen(_) => AnswerScope::LatestChoice,
                    _ => AnswerScope::AllChoices,
                };
                let mut players: Vec<PlayerId> = Vec::new();
                for answer in self.answers_for(*kind, scope, ctx).unwrap_or_default() {
                    if let ChosenValue::Player(player) = answer.value
                        && !players.contains(&player)
                    {
                        players.push(player);
                    }
                }
                players
            }
            EffectRecipient::ThisObject
            | EffectRecipient::Target(..)
            | EffectRecipient::Choose(..)
            | EffectRecipient::SameTargetInstanceAs(_)
            | EffectRecipient::AllOf(_)
            | EffectRecipient::AttackedBy(_)
            | EffectRecipient::FilteredPermanents(_)
            | EffectRecipient::FilteredObjectsIn(..)
            | EffectRecipient::Host
            | EffectRecipient::ChosenBy(_) => return Ok(None),
        }))
    }

    /// "Defending player" for `creature` (CR 508.5), read as `attacked_by`
    /// reads it.
    fn defending_player_of(&self, creature: ObjectAntecedent, ctx: &ResolutionContext) -> Option<PlayerId> {
        let objects = self.condition_objects(ctx.ability_source, ctx.trigger.as_ref());
        objects.object_for(creature, ctx.effect_source())?.defending_player(self, &|_| {})
    }

    /// CR 113.7a, 608.2h — the ability's source's last known information,
    /// once it has left the zone it was in, as the resolving object reads it
    /// (`lki_as_resolving_reads`): the creature that died for a trigger
    /// on its own death. `None` while the source is there, and for a spell,
    /// which resolves where it was cast. A source nothing framed reads where
    /// it is now.
    fn source_lki(&self, ctx: &ResolutionContext) -> Option<Lki> {
        self.lki_as_resolving_reads(ctx.ability_source?).cloned()
    }

    /// What `Effect::Remember`'s instruction acted on, as it left them (CR
    /// 603.7c, 400.7). A verb that moves things: each object its records put
    /// into a public zone, and each token it made in one, if it is still
    /// there (`put_into_since`), so a move a replacement sent elsewhere (Rest
    /// in Peace's exile) is still "that card". A verb that moves nothing: each
    /// object it acted on, as it is. Either way, each player it named.
    fn remembered_since(
        &self,
        primitive: &EffectPrimitive,
        acted_on: &[ObjectOrPlayerId],
        ctx: &ResolutionContext,
        mark: crate::events::event::EventId,
    ) -> Referred {
        let players = acted_on
            .iter()
            .filter_map(|t| match t {
                ObjectOrPlayerId::Player(pid) => Some(*pid),
                ObjectOrPlayerId::Object(_) => None,
            })
            .collect();
        let objects = match primitive.moves_into() {
            Some(_) => self
                .put_into_since(ctx.stamp(), mark)
                .into_iter()
                .map(|(object, _)| RememberedObject::now(object))
                .collect(),
            None => {
                let mut objects: Vec<RememberedObject> = Vec::new();
                for t in acted_on {
                    if let ObjectOrPlayerId::Object(id) = t
                        && let Some(object) = self.object_ref(*id)
                        && !objects.iter().any(|r| r.object == object)
                    {
                        objects.push(RememberedObject::now(object));
                    }
                }
                objects
            }
        };
        Referred { objects, players }
    }

    /// What resolution `stamp` put into a public zone from `mark` on and is
    /// still there, once each: every object it moved, as the object its move
    /// made (CR 400.7e), with the zone it came from, and every token it
    /// created, which came from no zone (CR 111.2). Wherever the move went,
    /// a replacement's destination included, the effect can find it (CR
    /// 400.7j; 701.17c for a mill; Rescue from the Underworld's fourth
    /// ruling), and in a hand or a library it can't.
    pub(crate) fn put_into_since(
        &self,
        stamp: ResolutionStamp,
        mark: crate::events::event::EventId,
    ) -> Vec<(ObjectRef, Option<Zone>)> {
        let mut put: Vec<(ObjectRef, Option<Zone>)> = Vec::new();
        for record in self.events.resolution_records(stamp, mark) {
            let moved = match &record.event {
                GameEvent::ZoneChange { from, to, .. } => record.event.new_object().map(|o| (o, Some(*from), *to)),
                GameEvent::TokenCreated { token, zone, .. } => Some((*token, None, *zone)),
                _ => None,
            };
            if let Some((object, from, to)) = moved
                && to.is_public()
                && self.find(object).is_some_and(|o| o.zone == to)
                && !put.iter().any(|(seen, _)| *seen == object)
            {
                put.push((object, from));
            }
        }
        put
    }

    /// Note that the triggered ability resolving for `ctx` read `fact` of its
    /// entry, which its def must name (`stack::binding_reads_are_named`); a
    /// debug build's check, so a release build notes nothing.
    pub(crate) fn note_binding_read(&self, ctx: &ResolutionContext, fact: TriggerBindingReads) {
        #[cfg(debug_assertions)]
        if let Some(resolving) = self.resolving_for(ctx) {
            resolving.binding_reads_noted.set(resolving.binding_reads_noted.get() | fact);
        }
        #[cfg(not(debug_assertions))]
        let _ = (ctx, fact);
    }

    /// The stack object resolving for `ctx`; a CR 615.5 rider resolves none.
    fn resolving_for(&self, ctx: &ResolutionContext) -> Option<&crate::state::game_state::ResolvingObject> {
        self.resolving.as_ref().filter(|resolving| resolving.id == ctx.source)
    }

    /// CR 113.7a's "this [object]" for a resolution: the ability's source,
    /// found by identity (CR 400.7), else the spell or replacement source itself
    /// while it is still where the effect found it. `None` is the object
    /// being gone, which the primitive meets as an empty target slice.
    pub(crate) fn this_object(&self, ctx: &ResolutionContext) -> Option<ObjectId> {
        self.note_binding_read(ctx, TriggerBindingReads::SOURCE);
        match ctx.ability_source {
            // Or, for an Aura's trigger on its enchanted permanent leaving, the
            // card the Aura became in its owner's graveyard (CR 400.7f).
            Some(source) => self.find(source).map(|_| source.id).or_else(|| {
                let found = ctx.trigger.as_ref()?.source_found_in_graveyard?;
                self.find(found).map(|_| found.id)
            }),
            None => {
                let id = ctx.source;
                let here = self.battlefield.contains_key(&id)
                    || self.stack_entries.contains_key(&id)
                    || self.resolving_for(ctx).is_some();
                here.then_some(id)
            }
        }
    }

    /// The players a player verb acts on: each of an `EachOf` group, which
    /// `players_in` put in the targets in APNAP order; each player a choose
    /// step's answers chose ("each player chosen this way"), once and while
    /// in the game; or else the one the recipient names, if it names one.
    fn each_player_acted_on(&self, recipient: &EffectRecipient, targets: &[ObjectOrPlayerId], ctx: &ResolutionContext) -> Vec<PlayerId> {
        match recipient {
            EffectRecipient::EachOf(_) | EffectRecipient::TheChosen(_) | EffectRecipient::ChosenThisWay(_) => targets
                .iter()
                .filter_map(|t| match t {
                    ObjectOrPlayerId::Player(pid) if self.in_game(*pid) => Some(*pid),
                    ObjectOrPlayerId::Player(_) | ObjectOrPlayerId::Object(_) => None,
                })
                .collect(),
            _ => self.player_acted_on(recipient, targets, ctx).into_iter().collect(),
        }
    }

    /// The one player a player verb acts on, or nobody. "You" is the
    /// controller. Every other recipient that names a player was found
    /// before the verb, into `targets`, and a recipient that found none
    /// names nobody: a target that went illegal is not affected (CR 608.2b),
    /// a trigger's player may be unable to be found (CR 603.6), and a player
    /// who has left the game is no one's (CR 800.4a). The verb then does
    /// nothing; it never falls to the controller.
    fn player_acted_on(&self, recipient: &EffectRecipient, targets: &[ObjectOrPlayerId], ctx: &ResolutionContext) -> Option<PlayerId> {
        match recipient {
            EffectRecipient::NoneNamed | EffectRecipient::Controller => Some(ctx.controller),
            _ => targets.iter().find_map(|target| match target {
                ObjectOrPlayerId::Player(player) if self.in_game(*player) => Some(*player),
                _ => None,
            }),
        }
    }
}

/// `resolve_primitive` is handed the clause an instance was **declared** with,
/// never a back-reference to it — `targeting::instance_of` resolves
/// `EffectRecipient::SameTargetInstanceAs` before the primitive sees it. Reaching one here
/// means the walk was bypassed, which is a wiring error rather than a card's.
fn back_reference(recipient: &EffectRecipient, ctx: &ResolutionContext) -> String {
    format!(
        "a primitive on {:?} was handed {:?}, a back-reference to an instance of \"target\" rather than the clause that declared it (CR 115.3). Resolve it through `targeting::instance_of`.",
        ctx.source, recipient
    )
}

/// A payment's costs as `plan_payment_as_written` pays them: its mana
/// component first, then the rest in the order written.
fn mana_then(mana: Option<ManaCost>, others: &[Cost]) -> Vec<Cost> {
    mana.map(Cost::Mana).into_iter().chain(others.iter().cloned()).collect()
}

/// `filter` less every object an answer in `chosen_before` chose: "other
/// than those chosen", for a choice or a vote past earlier ones. Built for a
/// permanent's filter, the only one such a step reads.
fn other_than_chosen_before<'a>(
    filter: Cow<'a, ObjectOrPlayerFilter>,
    chosen_before: &[ChosenValue],
    source: ObjectId,
) -> Result<Cow<'a, ObjectOrPlayerFilter>, String> {
    let objects: Vec<ObjectRef> = chosen_before
        .iter()
        .flat_map(|answer| match answer {
            ChosenValue::Objects(objects) => objects.clone(),
            ChosenValue::Divided(shares) => shares.iter().map(|(object, _)| *object).collect(),
            _ => Vec::new(),
        })
        .collect();
    Ok(match &*filter {
        _ if objects.is_empty() => filter,
        ObjectOrPlayerFilter::Permanent(among) => Cow::Owned(ObjectOrPlayerFilter::Permanent(among.clone().other_than(ObjectFilter::OneOf(objects)))),
        other => return Err(format!("{source:?} chooses {other:?} other than those chosen, which is built for a permanent's filter")),
    })
}

/// Each target CR 608.2b left in `survivors` with its share of `division`,
/// found by identity, since one instance never holds a target twice (CR
/// 601.2c). A survivor with no share is a divided clause that resolved with
/// nothing announced, which is a wiring error rather than a card's.
fn shares_of_surviving_targets(
    division: &[(ObjectOrPlayer, u64)],
    survivors: &[ObjectOrPlayerId],
    ctx: &ResolutionContext,
) -> Result<Vec<(ObjectOrPlayerId, u64)>, String> {
    let share_of = |target: ObjectOrPlayerId| division.iter().find(|(divided, _)| divided.id() == target).map(|&(_, share)| share);
    survivors
        .iter()
        .map(|&target| {
            let share = share_of(target).ok_or_else(|| format!("{target:?} on {:?} has no share of a division CR 601.2d announced", ctx.source))?;
            Ok((target, share))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    /// The X announced for a count of targets, before anything resolves, is
    /// read through the evaluator's own arithmetic (CR 601.2b-c); with
    /// nothing announced and nothing resolving there is no X.
    #[test]
    fn an_announced_x_is_read_through_the_amounts_arithmetic() {
        let game = GameState::new(2, 20);
        let ctx = ResolutionContext::untargeted(crate::types::ids::ObjectId::UNASSIGNED, 0, GeneratedBy::Spell);
        let twice_x_plus_one = AmountExpr::Plus(Box::new(AmountExpr::Multiply(Box::new(AmountExpr::X), 2)), 1);
        assert_eq!(game.evaluate_amount(&twice_x_plus_one, &ctx, Some(3)), Ok(7));
        assert!(game.evaluate_amount(&AmountExpr::X, &ctx, None).is_err());
    }

    /// CR 615.5's two numbers are a rider's: outside one both leaves refuse.
    /// Inside one, each refuses an event that lacks its number, saying so
    /// rather than "outside a rider", and damage that was not prevented reads 0.
    #[test]
    fn a_riders_numbers_are_read_only_inside_a_rider() {
        let game = GameState::new(2, 20);
        let outside = ResolutionContext::untargeted(crate::types::ids::ObjectId::UNASSIGNED, 0, GeneratedBy::Spell);
        let read = |amount: AmountExpr, ctx: &ResolutionContext| game.evaluate_amount(&amount, ctx, None);
        let inside = |event: ReplacedEvent| ResolutionContext { replaced_event: Some(event), ..outside.clone() };
        assert!(read(AmountExpr::ReplacedAmount, &outside).is_err_and(|e| e.contains("outside a CR 615.5 rider")));
        assert!(read(AmountExpr::DamagePrevented, &outside).is_err_and(|e| e.contains("outside a CR 615.5 rider")));

        let zone_change = inside(ReplacedEvent::NoAmount);
        assert!(read(AmountExpr::ReplacedAmount, &zone_change).is_err_and(|e| e.contains("carried no amount")));
        assert!(read(AmountExpr::DamagePrevented, &zone_change).is_err_and(|e| e.contains("was not damage")));

        let draw = inside(ReplacedEvent::Amount(2));
        assert_eq!(read(AmountExpr::ReplacedAmount, &draw), Ok(2));
        assert!(read(AmountExpr::DamagePrevented, &draw).is_err_and(|e| e.contains("was not damage")));

        let unpreventable = inside(ReplacedEvent::Damage { amount: 3, prevented: 0 });
        assert_eq!(read(AmountExpr::ReplacedAmount, &unpreventable), Ok(3));
        assert_eq!(read(AmountExpr::DamagePrevented, &unpreventable), Ok(0));
    }
    use super::*;
    use crate::objects::card_data::CardDataBuilder;
    use crate::objects::object::GameObject;
    use crate::state::battlefield::PermanentState;
    use crate::types::card_types::*;
    use crate::types::mana::ManaType;
    use crate::types::zones::Zone;
    use crate::test_support::test_dp;

    fn setup_game_with_creature() -> (GameState, ObjectId) {
        let mut game = GameState::new(2, 20);

        let bears = CardDataBuilder::new("Grizzly Bears")
            .mana_cost(crate::types::mana::ManaCost::build(&[ManaType::Green], 1))
            .color(crate::types::colors::Color::Green)
            .card_type(CardType::Creature)
            .subtype(Subtype::Creature(CreatureType::Bear))
            .power_toughness(2, 2)
            .build();

        let obj = GameObject::new(bears, 0, Zone::Battlefield);
        let id = game.add_object(obj);
        let entry = PermanentState::new(id, 0, 1);
        game.insert_battlefield_entity(id, entry);

        (game, id)
    }

    fn bolt_ctx(source: ObjectId, targets: Vec<ObjectOrPlayerId>) -> ResolutionContext {
        ResolutionContext {
            source,
            ability_source: None,
            controller: 0,
            generated_by: crate::events::cause::GeneratedBy::Spell,
            targets: ChosenTargets::one(targets),
            replaced_event: None,
            trigger: None,
        }
    }

    #[test]
    fn test_deal_damage_to_creature() {
        let (mut game, bears_id) = setup_game_with_creature();

        let bolt = Effect::Instruction(
            EffectPrimitive::DealDamage { amount: AmountExpr::Fixed(3), unpreventable: false },
            EffectRecipient::Target(ObjectOrPlayerFilter::Any, crate::types::effects::TargetCount::Exactly(1)),
        );

        let ctx = bolt_ctx(bears_id, vec![ObjectOrPlayerId::Object(bears_id)]);
        game.resolve_effect(&bolt, &ctx, &test_dp()).unwrap();

        assert_eq!(game.battlefield.get(&bears_id).unwrap().damage_marked, 3);
    }

    #[test]
    fn test_deal_damage_to_player() {
        let (mut game, bears_id) = setup_game_with_creature();

        let bolt = Effect::Instruction(
            EffectPrimitive::DealDamage { amount: AmountExpr::Fixed(3), unpreventable: false },
            EffectRecipient::Target(ObjectOrPlayerFilter::Any, crate::types::effects::TargetCount::Exactly(1)),
        );

        let ctx = bolt_ctx(bears_id, vec![ObjectOrPlayerId::Player(1)]);
        game.resolve_effect(&bolt, &ctx, &test_dp()).unwrap();

        assert_eq!(game.players[1].life_total, 17);
    }

    #[test]
    fn test_draw_cards() {
        let (mut game, bears_id) = setup_game_with_creature();

        // Put some cards in player 0's library
        for _ in 0..5 {
            let card = CardDataBuilder::new("Forest")
                .card_type(CardType::Land)
                .build();
            let obj = GameObject::in_library(card, 0);
            let oid = game.add_object(obj);
            game.players[0].library.push(oid);
        }

        let draw = Effect::Instruction(
            EffectPrimitive::DrawCards(AmountExpr::Fixed(2)),
            EffectRecipient::Controller,
        );
        let ctx = bolt_ctx(bears_id, vec![]);
        game.resolve_effect(&draw, &ctx, &test_dp()).unwrap();

        assert_eq!(game.players[0].hand.len(), 2);
        assert_eq!(game.players[0].library.len(), 3);
    }

    #[test]
    fn test_gain_life() {
        let (mut game, bears_id) = setup_game_with_creature();

        let heal = Effect::Instruction(
            EffectPrimitive::GainLife(AmountExpr::Fixed(5)),
            EffectRecipient::Controller,
        );
        let ctx = bolt_ctx(bears_id, vec![]);
        game.resolve_effect(&heal, &ctx, &test_dp()).unwrap();

        assert_eq!(game.players[0].life_total, 25);
    }

    #[test]
    fn test_sequence_bolt_and_draw() {
        let (mut game, bears_id) = setup_game_with_creature();

        // Put cards in library
        for _ in 0..3 {
            let card = CardDataBuilder::new("Forest")
                .card_type(CardType::Land)
                .build();
            let obj = GameObject::in_library(card, 0);
            let oid = game.add_object(obj);
            game.players[0].library.push(oid);
        }

        let effect = Effect::Sequence(vec![
            Effect::Instruction(
                EffectPrimitive::DealDamage { amount: AmountExpr::Fixed(2), unpreventable: false },
                EffectRecipient::Target(ObjectOrPlayerFilter::Any, crate::types::effects::TargetCount::Exactly(1)),
            ),
            Effect::Instruction(
                EffectPrimitive::DrawCards(AmountExpr::Fixed(1)),
                EffectRecipient::Controller,
            ),
        ]);

        let ctx = bolt_ctx(bears_id, vec![ObjectOrPlayerId::Player(1)]);
        game.resolve_effect(&effect, &ctx, &test_dp()).unwrap();

        assert_eq!(game.players[1].life_total, 18);
        assert_eq!(game.players[0].hand.len(), 1);
    }

    // --- Indestructible guard tests ---

    #[test]
    fn test_sba_indestructible_survives_destroy() {
        // 702.12b — Destroy effect does nothing to an indestructible permanent.
        let mut game = GameState::new(2, 20);

        let data = CardDataBuilder::new("Darksteel Myr")
            .card_type(CardType::Creature)
            .subtype(Subtype::Creature(CreatureType::Myr))
            .power_toughness(0, 1)
            .flag_keyword(crate::types::keywords::FlagKeyword::Indestructible)
            .build();
        let obj = GameObject::new(data, 0, Zone::Battlefield);
        let target_id = game.add_object(obj);
        let entry = PermanentState::new(target_id, 0, 1);
        game.insert_battlefield_entity(target_id, entry);

        // Create a source for the destroy effect
        let bolt_data = CardDataBuilder::new("Doom Blade")
            .card_type(CardType::Instant)
            .build();
        let bolt_obj = GameObject::new(bolt_data, 0, Zone::Hand);
        let source_id = game.add_object(bolt_obj);

        let destroy = Effect::Instruction(
            EffectPrimitive::Destroy { cant_be_regenerated: false },
            EffectRecipient::Target(ObjectOrPlayerFilter::Creature, crate::types::effects::TargetCount::Exactly(1)),
        );
        let ctx = bolt_ctx(source_id, vec![ObjectOrPlayerId::Object(target_id)]);
        game.resolve_effect(&destroy, &ctx, &test_dp()).unwrap();

        // Creature should still be on the battlefield
        assert!(game.battlefield.contains_key(&target_id));
    }
}

