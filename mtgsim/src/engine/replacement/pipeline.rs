//! The CR 616.1 loop (`replacement-architecture.md` §4.1).

use std::collections::HashSet;

use crate::engine::actions::{ActionContext, GameAction};
use crate::engine::restriction::{is_prohibited, prohibition, Prohibition, Query};
use crate::events::cause::{EventCause, GeneratedBy};
use crate::types::costs::Cost;
use crate::events::event::{AppliedReplacement, GameEvent, ResolutionStamp};
use crate::events::unasked::{Elision, Unasked, UnaskedAnswer};
use crate::types::card_types::{CardType, Subtype, Supertype};
use crate::types::restriction::ReplacementKindFilter;
use crate::state::game_state::GameState;
use crate::state::trace::{render_debug, render_subject, Record, RecordKind};
use crate::types::effects::{
    ObjectSet, AmountExpr, CharacteristicChange, CounterKind, Effect, ObjectFilter, PlayerRef, TokenDefinition, ValueIs,
};
use crate::engine::layers::types::EffectiveCharacteristics;
use crate::engine::resolve::ReplacedEvent;
use crate::objects::card_data::AbilityType;
use crate::types::replacement::{TokenKind, TokenSubstitution};
use crate::types::ids::{ObjectId, ObjectOrPlayerId, PlayerId};
use crate::types::mana::{ManaAtom, ManaType};
use crate::types::replacement::{
    AmountRewrite, AuxiliaryMove, CopyDonor, EnterMods, EnterModsTemplate, EntryCounters, EntryCountersTemplate,
    EventPattern, ReplacementDef,
    RetargetSpec, GameActionTemplate, Rewrite, TapStatus, TemplateAmount, Uses,
};
use crate::types::zones::{DrawFilter, Zone};
use crate::types::history::{CountIs, ObjectFact};
use crate::oracle::characteristics::{get_effective_power, get_effective_types, ObjectInformation};
use crate::decision::ask::ask_allocate_prevention_amount_among_incoming_damage_sources;
use crate::decision::ask::ask_yes_or_no;
use crate::decision::question::{Question, DecisionOption, EntersWith, ChosenPlayerRole};
use crate::decision::ask::ask_choose_other_objects_to_move_as_object_enters;
use crate::decision::ask::{ask_choose_object_to_copy, ask_may_choose_object_to_copy};
use crate::decision::ask::ask_choose_player_as_object_enters;
use crate::decision::ask::ask_choose_replacement_effect_to_apply;

use super::entry_copy::enter_as_copy;
use super::gather::{applies_to, must_choose_among};
use super::{
    chooser_for, gather, subject_of, AppliedReplacements, EntryFrame, ReplacementInstance,
    ReplacementInstanceId,
};

/// The "and also" half of an applied replacement, queued for after the event.
///
/// **Two rules, depending on which kind of effect queued it**, and only one of
/// them is CR 615.5:
///
/// > 615.5. Some *prevention* effects also include an additional effect ... The
/// > prevention takes place at the time the original event would have happened;
/// > the rest of the effect takes place immediately afterward.
///
/// A rider on a plain replacement has no such rule and needs none. CR 614.1a's
/// "instead" plus the effect's own text make the additional action part of what
/// happens instead — Kalitas exiles the creature *and* makes a Zombie — and CR
/// 614.6 says "a modified event occurs instead". Performing the substituted
/// event and then the rest is that modified event, in order.
///
/// Queued when its replacement is *applied* and resolved by the caller after
/// the surviving event is performed — never mid-loop. During the loop nothing
/// has happened yet: the loop is deciding what the event *is*, so a rider run
/// inside it would run before the event it rides on.
#[derive(Debug, Clone)]
pub(crate) struct Rider {
    /// The object whose effect this belongs to. Becomes the rider's
    /// `ResolutionContext::source`.
    pub source: ObjectId,
    /// What generated the replacement effect this rider is the rest of.
    pub generated_by: GeneratedBy,
    /// CR 614.5's applied set for the event this rider is the rest of, as it
    /// stood when the rider was queued, its own effect included, and handed to
    /// every proposal the rider makes. An effect that applies later has yet to
    /// reach this half of the modified event: Ghosts of the Innocent halves Eye
    /// for an Eye's damage whichever of the two the player applies first.
    ///
    /// A rider's proposals are "modified events that may replace that
    /// event", not new events: Alms Collector's *"you and that player each
    /// draw a card"* is one replaced event with two draws, and its own ruling
    /// is that an effect already applied "can't be applied again to the
    /// resulting events". Given a fresh set instead, two Reflections and two
    /// Collectors across two seats handed one draw back and forth until the
    /// stack overflowed (`replacement-architecture.md` §11 item 77).
    pub lineage: AppliedReplacements,
    pub controller: PlayerId,
    /// The event's subject. Becomes the rider's single resolved target, so
    /// `EffectRecipient::Target` in a `then` names the object or the player the
    /// replacement was about.
    ///
    /// An object or a player rather than an object id: a rider on a *player* event
    /// (Reverse Damage's gain, Angel of Suffering's mill) has to name the player
    /// (`replacement-architecture.md` §11 item 16).
    pub subject: Option<ObjectOrPlayerId>,
    /// Becomes the rider's `ResolutionContext::replaced_event`.
    pub replaced_event: ReplacedEvent,
    pub effect: Effect,
}

/// What applying a rewrite to one event did — what a rider reads, and what a
/// use is spent by (`replacement-architecture.md` §9, RD decision 7).
#[derive(Debug, Clone, Copy)]
struct Applied {
    /// Did the rewrite change the event? CR 609.7b's "prevents no damage or
    /// replaces no damage" from the other side: a `Uses::Once` effect is spent
    /// only when this is true.
    took_effect: bool,
    /// How much damage it prevented (CR 615.1a's arms only; 0 otherwise).
    ///
    /// **A number and not an `Option`, because 0 is a real answer here rather
    /// than a missing one.** A doubler prevents zero damage; that is what
    /// CR 615.1a's definition says about it, and `AmountRewrite::prevented`
    /// already reports it as 0 for the same reason. An `Option` would make
    /// every reader decide what `None` meant, and every one of them would
    /// answer "treat it as 0".
    ///
    /// The absence that *is* meaningful is one level out:
    /// `ResolutionContext::replaced_event` is `None` outside a CR 615.5 rider,
    /// and a rider whose event was not damage has no prevented amount at all —
    /// where the question has no answer — while damage that was not prevented
    /// is `ReplacedEvent::Damage` with `prevented` 0, which is the number
    /// Reverse Damage's "life equal to the damage prevented this way" needs.
    prevented: u64,
}

impl Applied {
    /// An application that changed nothing and prevented nothing: a declined
    /// copy, a payment made instead of the rest of an "enters with", the
    /// start of a loop's tally.
    const CHANGED_NOTHING: Applied = Applied { took_effect: false, prevented: 0 };
}

/// One member of a batch, from its proposal to its performance: CR 704.3
/// decides every member against one board, then performs them all, and these
/// are the facts that carries between the two.
#[derive(Debug, Clone)]
pub(crate) struct BatchMember {
    /// Its place in the batch as proposed, which phase 2 performs in: CR 101.4
    /// orders the choices, and the events are simultaneous but observable (a
    /// graveyard is ordered).
    pub place: usize,
    /// The proposal, as its group's CR 616.1 loop rewrites it, and `None` once
    /// dropped (CR 614.6, 614.7a, 614.17).
    pub event: Option<GameAction>,
    /// What caused it: the batch's cause, or its own rule's in CR 704.3's sweep
    /// and its own exile's in CR 610.3d's returns.
    pub cause: EventCause,
    /// CR 614.5's applied set its group's loop ended with, which a performer
    /// that decomposes hands on (§3.2d).
    pub applied: AppliedReplacements,
    /// A destruction's move (CR 701.8a), its inner event, decided right after
    /// its group against the same board (CR 704.3, 614.4) and performed right
    /// after it. `None` for every other member, and for a destruction that was
    /// replaced or stopped, which no longer moves anything.
    pub inner_move: Option<Box<BatchMember>>,
    /// What this entry's replacements decided to happen right before it
    /// enters. Empty for every member but an entry with a CR 614.13 move.
    pub just_before_entry: JustBeforeEntry,
}

impl BatchMember {
    /// The object it gives a timestamp (CR 613.7d), or that its destruction's
    /// move does: it arrives in a zone, or is created in one.
    pub(crate) fn object_stamped(&self) -> Option<ObjectId> {
        match self.event.as_ref()? {
            GameAction::EnterBattlefield { object, .. } | GameAction::CreateTokenIn { object, .. } => Some(*object),
            GameAction::ZoneChange { object, from, to, .. } if from != to => Some(*object),
            _ => self.inner_move.as_ref().and_then(|inner| inner.object_stamped()),
        }
    }

    pub(crate) fn proposed(place: usize, action: GameAction, cause: EventCause) -> Self {
        BatchMember {
            place,
            event: Some(action),
            cause,
            applied: AppliedReplacements::EMPTY,
            inner_move: None,
            just_before_entry: JustBeforeEntry::NONE,
        }
    }
}

/// The events that happen **immediately before** a batch's entries, as one
/// event of their own: what an entry's replacements chose as they applied,
/// CR 614.13's other objects that change zones (devour's sacrifices) and the
/// life a CR 614.12 choice pays. Not "some time before": nothing comes
/// between them and the entries, which Wood Elemental's, Overlaid Terrain's
/// and Shimatsu's rulings put "right before" the permanent enters. Every
/// entry of one batch shares the event: "all creatures devoured this way are
/// sacrificed at the same time" (Thunder-Thrash Elder's ruling).
///
/// Decided in phase 1 with the entry, so a count read in the same CR 616.1
/// loop is what will happen (CR 614.6 drops a move it prevents), and
/// performed in phase 2 ahead of the entries. Until then an object chosen to
/// move is where it was, so its own effects still apply to the entry: a
/// devoured Master Biomancer still gives the devouring creature its counters
/// (CR 616.1f, and 614.13a's objects that "will also change zones").
/// `Default` only for `EntrySelectionScope`'s own derive; code names
/// [`Self::NONE`].
#[derive(Debug, Clone, Default)]
pub(crate) struct JustBeforeEntry {
    /// Decided, in the order they perform.
    pub members: Vec<BatchMember>,
    /// The riders the replacements on them queued (CR 615.5), run once they
    /// have been performed.
    pub riders: Vec<Rider>,
}

impl JustBeforeEntry {
    /// Nothing to happen before the entry: every member but an entry with a
    /// CR 614.13 move or a CR 614.12 payment.
    pub(crate) const NONE: JustBeforeEntry = JustBeforeEntry { members: Vec::new(), riders: Vec::new() };

    pub(crate) fn is_empty(&self) -> bool {
        self.members.is_empty() && self.riders.is_empty()
    }

    /// Add `more` after these, as later events of the same moment: each
    /// member's place is renumbered to follow the ones already here, so
    /// they perform in the order they were decided.
    pub(crate) fn append(&mut self, more: JustBeforeEntry) {
        let first = self.members.len();
        self.members.extend(more.members.into_iter().enumerate().map(|(i, member)| BatchMember { place: first + i, ..member }));
        self.riders.extend(more.riders);
    }
}

/// The members of one batch that share a subject (`plans/glossary.md`), in
/// the order CR 616.1 decides them.
#[derive(Debug)]
pub(crate) struct SubjectGroup {
    pub subject: Option<ObjectOrPlayerId>,
    pub members: Vec<BatchMember>,
}

/// One applicable effect in a group's iteration, with the members it applies
/// to (positions into the group's member list, in member order).
struct Candidate {
    instance: ReplacementInstance,
    members: Vec<usize>,
}

/// The amount a proposal carries, for a rider that refers to it (CR 615.5).
///
/// **Matched exhaustively, with no `_` arm**, for `EntryWrites::unmatches`'
/// reason: a `GameAction` variant added later has to be classified rather than
/// defaulting to "no amount". The failure a fallthrough would cause is quiet at
/// the point it happens and loud in the wrong place — `AmountExpr::ReplacedAmount`
/// would refuse inside a rider, saying the replaced event carried no amount,
/// about an event that carried one.
///
/// `AddCounters`/`RemoveCounters` carry a count of *counters*, not the amount
/// CR 615.5's "that much" is about, and no rider reads one; the first that does
/// changes these two arms and says why.
fn event_amount(action: &GameAction) -> Option<u64> {
    match action {
        GameAction::DealDamage { amount, .. }
        | GameAction::GainLife { amount, .. }
        | GameAction::LoseLife { amount, .. } => Some(*amount),
        // CR 121.2a's "the number of cards drawn" is exactly what CR 615.5's
        // "that many" would mean about a draw instruction, so the instruction
        // reports it and the individual draw does not — one card, and no rider
        // says "that many" about one.
        GameAction::DrawCards { n, .. } => Some(*n),
        // CR 614.16's "that many" is the count proposed, and it is what a
        // rider saying "that many" about a creation would mean.
        GameAction::CreateTokens { defs, .. } => Some(defs.len() as u64),
        // CR 701.22a's N. Eligeth's "draw **that many** cards instead" reads
        // it through `TemplateAmount::ReplacedAmount`; it is the instruction's
        // number, so a short library does not shrink it, which is CR 701.22d's
        // "even if some or all of those actions were impossible".
        GameAction::Scry { n, .. } => Some(*n),
        // CR 106.6a's "the amount of mana produced": every unit, plain and
        // restricted alike — what Deep Water's "instead of any other type"
        // keeps through `TemplateAmount::ReplacedAmount`, and what a rider's
        // "that much" would mean about a production.
        GameAction::ProduceMana { mana, special, .. } => {
            Some(mana.iter().map(|(_, n)| n).sum::<u64>() + special.len() as u64)
        }
        GameAction::AddCounters { .. }
        | GameAction::RemoveCounters { .. }
        | GameAction::DrawCard { .. }
        | GameAction::CreateTokenIn { .. }
        | GameAction::ZoneChange { .. }
        | GameAction::Untap { .. }
        | GameAction::Tap { .. }
        | GameAction::BecomeBlocked { .. }
        | GameAction::Attach { .. }
        | GameAction::Unattach { .. }
        | GameAction::TokenCeasesToExist { .. }
        | GameAction::Destroy { .. }
        | GameAction::EnterBattlefield { .. }
        // A shuffle has no amount: CR 701.24a randomizes a whole library.
        | GameAction::ShuffleLibrary { .. }
        // A turn's number is not an amount: no rider says "that many" about a
        // turn, a phase or a step, and 614.10b — the one rule that makes a
        // skip do something afterwards — has zero printed cards.
        | GameAction::BeginTurn { .. }
        | GameAction::BeginPhase { .. }
        | GameAction::BeginStep { .. }
        // A game's end has no amount; Stunning Reversal's "draw seven" is a
        // number printed on the card, not one read off the loss.
        | GameAction::PlayerLoses { .. }
        | GameAction::PlayerWins { .. }
        | GameAction::GameEndsInADraw => None,
    }
}

/// What generated a replacement effect, for what it causes beyond rewriting
/// its event: a registered row is its creating spell's or ability's, a static
/// ability's is its own, and a counter's is the counter's (CR 122.1c/d/h).
fn replacement_generator(game: &GameState, chosen: &ReplacementInstance) -> Result<GeneratedBy, String> {
    match chosen.id {
        ReplacementInstanceId::StaticAbility { .. } => Ok(GeneratedBy::StaticAbility),
        ReplacementInstanceId::Counter(_, counter, _) => Ok(GeneratedBy::Counters(counter)),
        ReplacementInstanceId::Registered(id) => game
            .replacement_effects
            .iter()
            .find(|row| row.id == id)
            .map(|row| row.generated_by)
            .ok_or_else(|| format!("replacement row {id} applied and was gone before what it causes was proposed")),
        ReplacementInstanceId::GameRule(_, rule) => Err(format!(
            "{rule:?} is a rule acting as a replacement effect (CR 903.9b), and causes nothing beyond its rewrite"
        )),
    }
}

/// What a replacement effect's own events are caused by — its rider's (CR
/// 615.5), its CR 614.13 moves, the counters it puts on an entering
/// permanent: its effect, under its controller.
pub(super) fn caused_by_replacement(game: &GameState, chosen: &ReplacementInstance) -> Result<EventCause, String> {
    Ok(EventCause::Effect {
        resolution: ResolutionStamp { source: chosen.source, controller: chosen.controller },
        generated_by: replacement_generator(game, chosen)?,
    })
}

/// Where a proposal moves its object, for whether a rewrite changed it: a
/// move's destination, the battlefield for an entry, `None` for any other
/// event. Entering is a zone change, proposed as its own arm because it
/// carries what CR 614.1c's effects modify (tapped, counters, a copy), and a
/// rewrite can turn one arm into the other (Containment Priest's exile), so
/// both are asked.
fn destination(action: &GameAction) -> Option<Zone> {
    match action {
        GameAction::ZoneChange { to, .. } => Some(*to),
        GameAction::EnterBattlefield { .. } => Some(Zone::Battlefield),
        _ => None,
    }
}

/// CR 614.7a / 120.8 / 119.10 — the proposals that describe an event which
/// never happens, so there is nothing for a replacement effect to replace.
///
/// > 120.8. If a source would deal 0 damage, it does not deal damage at all.
/// > ... replacement effects that would increase the damage dealt by that
/// > source, or would have that source deal that damage to a different object
/// > or player, have no event to replace, so they have no effect.
///
/// **The proposal side is where this rule lives, not the performer.**
/// `EventPattern::DealDamage` carries no amount constraint, so a 0-damage
/// proposal that reaches the loop is one a shield counter's prevention half
/// applies to — spending a counter (CR 615.5's rider) on an event CR 614.7a
/// says never happened. Combat cannot produce one, because CR 510.1a filters
/// 0-power attackers out of the assignment, but `EffectPrimitive::DealDamage` does no
/// such filtering: any X=0 or computed-0 damage effect proposes it.
///
/// Re-asked every iteration, like `is_prohibited`: CR 616.1f rewrites the event
/// between iterations, and a prevention that reduces damage to 0 arrives here
/// by that road.
///
/// Life *gain* is here on CR 119.10's own words — "if a player gains 0 life, no
/// life gain event would occur, and these effects won't apply". Life *loss* and
/// counter changes of 0 have no such rule, so their no-op guards stay in
/// `perform_action`, where they are local conveniences rather than CR 614.7a.
///
/// **A scry 0 is here and a `DrawCards { n: 0 }` still is not**, and the
/// difference is that the rules say so in one case and not the other.
/// CR 701.22b: "If a player is instructed to scry 0, **no scry event occurs**.
/// Abilities that trigger whenever a player scries won't trigger." That is
/// CR 120.8's and CR 119.10's sentence about a third event, so scry joins them.
///
/// **Nothing here says a card is drawn when N is 0, and nothing ever draws
/// one.** The event a `DrawCards { n: 0 }` describes is CR 121.2a's
/// *instruction* — the thing a replacement effect "that refers to the number
/// of cards drawn" modifies — and performing it runs a loop zero times, so no
/// `DrawCard` is proposed and no `CardDrawn` is emitted. What is being said is
/// narrower than it looks: no rule states that an instruction of zero is not an
/// event, where CR 120.8, 119.10 and 701.22b each state exactly that about
/// their own (`replacement-architecture.md`, RE-2's decision 3).
///
/// Scry 0 matters twice: an Eligeth would otherwise turn it into a draw of
/// zero, and the performer would write a `Scried` line CR 701.22b says must
/// fire nothing.
fn never_happens(action: &GameAction) -> bool {
    match action {
        GameAction::DealDamage { amount, .. } => *amount == 0,
        GameAction::GainLife { amount, .. } => *amount == 0,
        GameAction::Scry { n, .. } => *n == 0,
        _ => false,
    }
}

/// The CR 616.1 loop: decide what event actually happens, for every member
/// of a batch that is about one subject.
///
/// **Decisions are per `(batch, subject)`; rewrites are per member**
/// (`replacement-architecture.md` §9, RD decision 3; §11 items 15 and 24).
/// `group` is every batch member sharing one [`subject_of`] — the two
/// blockers' damage to one attacker, two attackers' damage to one player —
/// and it gets **one** applied set, one chooser and one loop: a chosen
/// instance is applied to each member it applies to, its rider queued once
/// with the members' amounts summed, its use spent once by what the whole
/// application did. A rewrite that moves a member's subject breaks the
/// premise, so the members split into a subject group each, and each finishes
/// in this same loop from the applied set so far. Two printed rulings are what
/// fixed the unit. Kalitas's
/// says N opposing creatures dying at once make N Zombies — N subjects, N
/// applications — and CR 122.1c's says two blockers hitting one creature with
/// shield counters remove **one** counter — one subject, one application. The
/// per-member shape got the second wrong; a per-batch shape would get the
/// first wrong; the subject is the key both agree on. And it is the *batch*
/// that scopes it, not the turn: CR 510.4's two combat damage steps are two
/// batches, so a first striker and a regular blocker spend two counters.
///
/// Writes onto each member what happens to it — its `event`, `None` when the
/// event does not happen at all (CR 614.6) — **and the group's applied set**,
/// which is what a performer that decomposes hands to the events it decomposes
/// into (§3.2d; the `inherited` paragraph below is the same rule from the
/// other end). Queued riders are pushed onto `riders` in application order and
/// are the caller's to resolve *after* performing the surviving events,
/// including for a member that ended as `None`, since CR 615.12 makes a rider
/// unconditional once queued.
///
/// `later` is the rest of the batch — the groups not yet decided, at their
/// proposed amounts — read for one thing only: CR 615.7's allocation is per
/// *instance*, over every member it applies to whatever their subjects, so a
/// count spanning "you and permanents you control" is asked once here and its
/// answer kept on `GameState` for the groups after (`PreventionAllocationScope`).
///
/// `inherited` is §3.2d's lineage rule: a **decomposed** event continues its
/// parent's applied set (`DrawCards{2}` → two `DrawCard`s), a **contained**
/// event of a different kind starts a fresh one (`CreateTokens` →
/// `EnterBattlefield`). Without inheritance on decomposition, Teferi's Ageless
/// Insight re-applies to its own output and the game hangs — so this parameter
/// is the termination argument, not a nicety.
pub(crate) fn apply_replacements(
    game: &mut GameState,
    group: &mut [BatchMember],
    later: &[SubjectGroup],
    ctx: &ActionContext,
    inherited: &AppliedReplacements,
    riders: &mut Vec<Rider>,
) -> Result<(), String> {
    debug_assert!(
        group.windows(2).all(|pair| pair[0].event.as_ref().map(subject_of) == pair[1].event.as_ref().map(subject_of)),
        "a subject group is one subject's"
    );
    // An entry is its own subject, so the CR 614.12 frame below — built for
    // one entering permanent — is built for a group of one.
    debug_assert!(
        group.len() == 1
            || !group.iter().any(|m| matches!(m.event, Some(GameAction::EnterBattlefield { .. }))),
        "an entry shares its subject with nothing"
    );

    let mut applied: AppliedReplacements = inherited.clone();
    // Declining is tracked separately from CR 614.5's applied set: CR 903.9b is
    // both `exempt_from_614_5` and optional, so a decline recorded only in the
    // applied set is re-offered forever — a hang (`CLAUDE.md`; §11 item 14).
    let mut declined: HashSet<ReplacementInstanceId> = HashSet::new();
    // Which exempt effect has applied, if any — see `check_exempt_terminates`,
    // which owns the whole termination argument for the effects CR 614.5 does
    // not govern.
    let mut exempt_applied: Option<ReplacementInstanceId> = None;

    let mut iteration: u64 = 0;
    let mut subject_moved = false;
    // Unbounded on purpose: every iteration consumes something finite — CR 614.5's
    // `applied`, `declined`, or `check_exempt_terminates`'s slot — and nothing
    // touches the board between iterations (riders queue, §4.1a).
    loop {
        iteration += 1;
        // CR 614.7a — a non-event has nothing to replace; ahead of the "can't" check,
        // and per member, since a prevention can empty one member of a group.
        for m in group.iter_mut() {
            if m.event.as_ref().is_some_and(never_happens) {
                m.event = None;
            }
        }
        // CR 616.1 — a redirect can leave the group's events affecting two
        // subjects, and each one's own player chooses for it, in APNAP order.
        if std::mem::take(&mut subject_moved) && regroup_by_subject(game, group) {
            give_applied_set(group, applied.clone());
            let mut start = 0;
            while let Some(subject) = group.get(start).and_then(|m| m.event.as_ref()).map(subject_of) {
                let same_subject = |m: &&BatchMember| m.event.as_ref().map(subject_of) == Some(subject);
                let end = start + group[start..].iter().take_while(same_subject).count();
                apply_replacements(game, &mut group[start..end], later, ctx, &applied, riders)?;
                start = end;
            }
            return Ok(());
        }
        // Owned, because the gather below walks `group` mutably; one small
        // clone per iteration of a loop that runs once for most proposals.
        let Some(first) = group.iter().find_map(|m| m.event.clone()) else {
            give_applied_set(group, applied);
            return Ok(());
        };

        // Not the group's key: a `Rewrite::Retarget` (CR 614.9) moves an event's
        // subject, and every question below — chooser, prompt, counter subject —
        // is the event's. Re-derived per iteration for the same reason `gather`
        // is (CR 616.1f).
        let subject = subject_of(&first);

        // CR 614.12 / 614.17d — the frame both questions below read for an
        // entering permanent, built once per iteration and computed only if a
        // filter asks. Per iteration and not per event, because clause (1)
        // says the frame accounts for the replacements already applied.
        let frame = EntryFrame::new(game, &first);
        // The trace sink's record of this iteration: built only in a traced
        // game, filled as the loop decides, written at whichever exit it takes.
        let mut trace = game.trace_is_on().then(|| IterationTrace::new(iteration, &first, &subject));

        // CR 614.4 — gathered against live state at proposal, per member, keyed by
        // CR 614.5's identity: one instance over two members is one candidate.
        let mut candidates: Vec<Candidate> = Vec::new();
        for (pos, m) in group.iter_mut().enumerate() {
            let Some(event) = m.event.as_ref() else {
                continue;
            };
            // CR 614.17: a "can't" is checked ahead of the pipeline and wins (CR 101.2);
            // never a `ReplacementDef`, or a player could decline it. Re-asked every
            // iteration because CR 614.17c lets a self-replacement change the event's type.
            let prohibited = prohibition(
                game,
                &Query::EventHappens {
                    action: event,
                    // What caused this event, for a "can't" that names a source (Sigarda's
                    // family).
                    cause: ctx.cause,
                    lookahead: Some(&frame),
                },
            );
            if let (Some(t), Some(prohibited)) = (&mut trace, prohibited) {
                t.prohibited.push((m.place, prohibited));
            }
            let blocked = prohibited.is_some();
            let mut any = false;
            for c in gather(game, event, ctx, blocked, &frame)
                .into_iter()
                // CR 614.5, with CR 903.9b as the rules' only stated exception.
                .filter(|c| c.def.exempt_from_614_5 || !applied.contains(&c.id))
                // No exception to this one — see `declined`.
                .filter(|c| !declined.contains(&c.id))
            {
                any = true;
                match candidates.iter_mut().find(|k| k.instance.id == c.id) {
                    Some(k) => k.members.push(pos),
                    None => candidates.push(Candidate { instance: c, members: vec![pos] }),
                }
            }
            // CR 614.17c: a blocked event can only be replaced by a
            // self-replacement effect, and with none left to offer it does
            // not happen.
            if blocked && !any {
                m.event = None;
            }
        }
        if let Some(t) = &mut trace {
            t.candidates(&candidates, group);
            t.frame_computed = frame.computed();
        }
        if candidates.is_empty() {
            if let Some(t) = trace {
                game.trace(|| t.record(game, group));
            }
            give_applied_set(group, applied);
            return Ok(());
        }

        // CR 616.1a–e's ladder: everything below the first non-empty step is
        // not a choice this pass has.
        let choosable = must_choose_among(candidates, |c| c.instance.def.class);
        if let Some(t) = &mut trace {
            t.bucket(&choosable);
        }

        // CR 616.1 / 400.6 — the affected object's controller (or its owner if
        // it has no controller) or the affected player. One subject, so one
        // chooser for the whole group.
        let chooser = chooser_for(game, &first);
        if let Some(t) = &mut trace {
            t.chooser = chooser;
        }

        // **Never prompt with fewer than two candidates** (`CLAUDE.md`; §11 item 7),
        // and never for a choice with one outcome (§11 item 19):
        // `ordering_cannot_change_outcome` is the provable form, and `unsuppressed`
        // is what the debug build checks it against after the rewrite.
        let mut unsuppressed: Vec<(ReplacementInstance, Vec<usize>)> = Vec::new();
        let (chosen, decided) = if choosable.len() == 1 {
            (choosable.into_iter().next().expect("len checked"), Decided::Single)
        } else if ordering_cannot_change_outcome(game, ctx, &applied, &choosable, subject_object(subject), &first, &frame) {
            let mut rest = choosable.into_iter();
            let first = rest.next().expect("len checked");
            // The instance rather than its id, and it costs nothing: `rest`
            // owns these and was dropping them. The fourth shape's check needs
            // the *rewrite* to compute its premise the other way.
            unsuppressed = rest.map(|c| (c.instance, c.members)).collect();
            if let Some(chooser) = chooser {
                game.note_unasked(chooser, Unasked::OneGame(Elision::ReplacementOrder), || {
                    let question = Question::ChooseReplacementEffectToApply { affected_object: subject_object(subject) };
                    (question, UnaskedAnswer::Picks(vec![DecisionOption::Replacement(game.replacement_option(&first.instance, &frame))]))
                });
            }
            (first, Decided::OrderInvariant)
        } else {
            let Some(chooser) = chooser else {
                // Nobody to ask. An object with neither controller nor owner is
                // not a board state the engine can produce, so this is a bug
                // rather than a rules corner — and taking the first candidate
                // silently would make it an unreproducible one.
                return Err(format!(
                    "CR 616.1 needs a chooser for {:?} and the affected object has \
                     neither a controller nor an owner",
                    subject
                ));
            };
            let effects = choosable.iter().map(|c| game.replacement_option(&c.instance, &frame)).collect();
            let index = ask_choose_replacement_effect_to_apply(ctx.dp, game, chooser, subject_object(subject), effects);
            (choosable.into_iter().nth(index).expect("index validated by ask_*"), Decided::Asked)
        };
        if let Some(t) = &mut trace {
            t.decided = decided;
            t.choice = Some(render_debug(&chosen.instance.id));
        }
        let Candidate { instance: chosen, members: applicable } = chosen;

        // "You **may** … instead": declining marks it applied — the offer is CR 614.5's
        // one opportunity, and without the mark the loop re-gathers it forever — but
        // spends no use, so a declined regeneration shield stays for the next event.
        // A rewrite whose own choice includes choosing nothing asks the "may" there.
        if chosen.def.optional && !chosen.def.rewrite.asks_its_own_may() {
            let chooser = chooser.ok_or_else(|| {
                format!("optional replacement on {:?} has no player to ask", subject)
            })?;
            game.diagnostics.record_replacement_prompt();
            // An effect that is one addition to one entry is asked by what the
            // permanent would enter with; any other "may" can name only the effect.
            let accepted = match sole_enters_with(game, &chosen, group, &applicable)? {
                Some((entering_object, enters_with)) => {
                    let question = Question::HaveObjectEnterWith { entering_object, replacement_effect_source: chosen.source, enters_with };
                    ask_yes_or_no(question, ctx.dp, game, chooser, entering_object)
                }
                None => {
                    let question = Question::ApplyOptionalReplacement { affected_object: subject_object(subject), replacement_effect_source: chosen.source };
                    ask_yes_or_no(question, ctx.dp, game, chooser, chosen.source)
                }
            };
            if !accepted {
                // Marking it applied is CR 614.5's "one opportunity" — being
                // offered and refusing *is* the opportunity.
                applied.decline(chosen.id);
                declined.insert(chosen.id);
                if let Some(mut t) = trace.take() {
                    t.optional = Some(OptionalAnswer::Declined);
                    game.trace(|| t.record(game, group));
                }
                continue;
            }
            if let Some(t) = &mut trace {
                t.optional = Some(OptionalAnswer::Accepted);
            }
        }

        // The one rewrite that differs per member: Mending Hands' count facing two
        // attackers at once, split by CR 615.7's allocation. Every other rewrite
        // applies identically to each member. Harm's Way, which splits one event into
        // two, is a member insertion and unbuilt (§11 item 23).
        let shares = match (&chosen.def.rewrite, chosen.def.uses) {
            (Rewrite::Amount(AmountRewrite::PreventRemaining), Uses::NextDamage(remaining)) => {
                Some(next_damage_shares(game, ctx, &chosen, remaining, group, &applicable, later)?)
            }
            _ => None,
        };

        // Apply to each member it applies to, in member order. The rider
        // reads the members' amounts summed — CR 615.7's last sentence, "such
        // effects count only the amount of damage" — and the use is spent by
        // what the whole application did (decision 7).
        let mut replaced_amount: Option<u64> = None;
        let mut replaced_damage = false;
        let mut outcome = Applied::CHANGED_NOTHING;
        let mut redirected = false;
        for (k, &pos) in applicable.iter().enumerate() {
            let event = group[pos].event.take().expect("gathered this iteration, so live");
            let went_to = destination(&event);
            if let Some(amount) = event_amount(&event) {
                replaced_amount = Some(replaced_amount.unwrap_or(0) + amount);
            }
            replaced_damage |= matches!(event, GameAction::DealDamage { .. });
            let share = shares.as_ref().map(|s| s[k]);
            // Kept for `check_order_invariance`'s fourth shape, which asks what
            // a *different* member would have substituted for this same event.
            // Debug-only work, so the clone is behind the same gate.
            let before = cfg!(debug_assertions).then(|| event.clone());
            let (next, did) = apply_rewrite(game, ctx, &chosen, event, subject, share)?;
            outcome.took_effect |= did.took_effect;
            outcome.prevented += did.prevented;
            if let Some(next) = &next {
                // CR 616.1f — the modified event is what the next iteration
                // re-gathers against, which is how CR 616.2's "a replacement
                // effect can become applicable as the result of another"
                // works without any special case.
                check_exempt_terminates(game, &chosen, next, ctx.cause, &mut exempt_applied)?;
                // A debug-only read, so it puts back what it touched: a debug
                // build's trace and counters are a release build's (item 210).
                if let Some(before) = &before
                    && !unsuppressed.is_empty()
                {
                    game.unobserved(|| {
                        check_order_invariance(game, ctx, &chosen, before, next, subject, pos, &unsuppressed)
                    });
                }
            }
            redirected |= next.as_ref().is_some_and(|next| destination(next) != went_to);
            subject_moved |= next.as_ref().is_some_and(|next| subject_of(next) != subject);
            // CR 614.6 — `None` here means this member's event does not
            // happen. Queued riders still run.
            group[pos].event = next;
        }
        // CR 615.13 — the application is the event, so it is announced as the
        // batch decides; unpreventable damage (CR 615.12) prevented none.
        if let Some(target) = subject.filter(|_| replaced_damage && outcome.prevented > 0) {
            let event = GameEvent::DamagePrevented {
                recipient: target.for_record(game)?,
                amount: outcome.prevented,
                by: chosen.id,
            };
            game.emit_event(event, caused_by_replacement(game, &chosen)?)?;
        }
        // Into the set once applied, before the next iteration gathers (CR
        // 614.5); CR 903.9b's exempt effect never joins it.
        if !chosen.def.exempt_from_614_5 {
            applied.apply(AppliedReplacement {
                instance: chosen.id,
                by: caused_by_replacement(game, &chosen)?,
                redirected,
            });
        }

        // Queued, not resolved (§4.1a). A later replacement in the same loop
        // further modifying or even dropping the event does not un-queue this.
        if let Some(then) = chosen.def.then.clone() {
            riders.push(Rider {
                source: chosen.source,
                generated_by: replacement_generator(game, &chosen)?,
                lineage: applied.without_redirects(),
                controller: chosen.controller,
                subject,
                // One kind of event per group, since a pattern matches one
                // `GameAction` arm, and damage always carries its amount.
                replaced_event: match (replaced_damage, replaced_amount) {
                    (true, Some(amount)) => ReplacedEvent::Damage { amount, prevented: outcome.prevented },
                    (_, Some(amount)) => ReplacedEvent::Amount(amount),
                    (_, None) => ReplacedEvent::NoAmount,
                },
                effect: then,
            });
        }

        consume_use(game, &chosen, outcome);
        if let Some(mut t) = trace.take() {
            t.rewrite = Some(render_debug(&chosen.def.rewrite));
            game.trace(|| t.record(game, group));
        }
    }
}

/// Whether a moved subject left `group`'s events affecting more than one
/// subject. If so `group` is sorted so each subject's members sit together, in
/// the order CR 101.4 gives CR 616.1's choosers, and the members with no event
/// left go last.
fn regroup_by_subject(game: &GameState, group: &mut [BatchMember]) -> bool {
    let mut subjects: Vec<Option<ObjectOrPlayerId>> = Vec::new();
    for event in group.iter().filter_map(|m| m.event.as_ref()) {
        if !subjects.contains(&subject_of(event)) {
            subjects.push(subject_of(event));
        }
    }
    if subjects.len() < 2 {
        return false;
    }
    // A subject with no chooser sorts after every seat, as in `subject_groups`.
    let no_chooser = game.players.len();
    let no_event = no_chooser + 1;
    group.sort_by_key(|m| match &m.event {
        Some(event) => (
            chooser_for(game, event).map_or(no_chooser, |player| game.apnap_index(player)),
            subjects.iter().position(|subject| *subject == subject_of(event)),
        ),
        None => (no_event, None),
    });
    true
}

/// The group's final applied set, given to each member. The set itself goes to
/// the last member, so the common group of one copies nothing.
fn give_applied_set(group: &mut [BatchMember], applied: AppliedReplacements) {
    if let Some((last, rest)) = group.split_last_mut() {
        for member in rest {
            member.applied = applied.clone();
        }
        last.applied = applied;
    }
}

/// The trace sink's view of one CR 616.1 iteration — what the hand-authored
/// pages record per step: the candidates and their verdicts, whether the
/// look-ahead frame was consulted, each member a "can't" stopped, the bucket,
/// the chooser, the choice or its suppression, the rewrite, and what each
/// member became.
///
/// Accumulated rather than written in one place because an iteration has
/// three exits — nothing gathered, an optional declined, an effect applied —
/// and each is a different verdict on the same candidates. Exists only in a
/// traced game (`game.trace_is_on()`), so the untraced path allocates nothing.
struct IterationTrace {
    iteration: u64,
    event: String,
    subject: String,
    frame_computed: bool,
    /// One row per applicable effect the gather found this iteration.
    candidates: Vec<CandidateRow>,
    /// Each member a "can't" stopped (CR 614.17), by batch index, and the
    /// restriction that did.
    prohibited: Vec<(usize, Prohibition)>,
    chooser: Option<PlayerId>,
    decided: Decided,
    choice: Option<String>,
    optional: Option<OptionalAnswer>,
    rewrite: Option<String>,
}

/// One row of [`IterationTrace::candidates`]: an applicable replacement
/// effect, the batch members it applies to, and whether it reached the
/// bucket.
struct CandidateRow {
    id: String,
    source: ObjectId,
    class: String,
    /// Batch indices, not group positions, so the row joins the `batch`
    /// record the way `results` does.
    members: Vec<usize>,
    /// Survived CR 616.1a–e's ladder — one of the effects the chooser chose
    /// among, or the one applied unasked.
    bucket: bool,
}

/// How an iteration's choice was made: nothing to choose, one candidate,
/// several with one outcome (`ordering_cannot_change_outcome`), or a
/// CR 616.1 prompt.
#[derive(Clone, Copy)]
enum Decided {
    None,
    Single,
    OrderInvariant,
    Asked,
}

impl Decided {
    fn name(self) -> &'static str {
        match self {
            Decided::None => "none",
            Decided::Single => "single",
            Decided::OrderInvariant => "order_invariant",
            Decided::Asked => "asked",
        }
    }
}

/// A "you may … instead" effect's answer (CR 614.1a).
#[derive(Clone, Copy)]
enum OptionalAnswer {
    Accepted,
    Declined,
}

impl OptionalAnswer {
    fn name(self) -> &'static str {
        match self {
            OptionalAnswer::Accepted => "accepted",
            OptionalAnswer::Declined => "declined",
        }
    }
}

impl IterationTrace {
    fn new(iteration: u64, first: &GameAction, subject: &Option<ObjectOrPlayerId>) -> Self {
        IterationTrace {
            iteration,
            event: render_debug(first),
            subject: render_subject(*subject),
            frame_computed: false,
            candidates: Vec::new(),
            prohibited: Vec::new(),
            chooser: None,
            decided: Decided::None,
            choice: None,
            optional: None,
            rewrite: None,
        }
    }

    fn candidates(&mut self, candidates: &[Candidate], group: &[BatchMember]) {
        self.candidates = candidates
            .iter()
            .map(|c| CandidateRow {
                id: render_debug(&c.instance.id),
                source: c.instance.source,
                class: render_debug(&c.instance.def.class),
                members: c.members.iter().map(|&pos| group[pos].place).collect(),
                bucket: false,
            })
            .collect();
    }

    fn bucket(&mut self, choosable: &[Candidate]) {
        for c in &mut self.candidates {
            c.bucket = choosable.iter().any(|k| render_debug(&k.instance.id) == c.id);
        }
    }

    fn record(self, game: &GameState, members: &[BatchMember]) -> Record {
        let mut r = crate::engine::trace_records::in_the_open_batch(RecordKind::ReplacementPipeline, game);
        r.field_u64("iteration", self.iteration);
        r.field_str("subject", &self.subject);
        r.field_str("event", &self.event);
        r.field_bool("frame_computed", self.frame_computed);
        r.key("candidates").begin_array();
        for c in &self.candidates {
            r.begin_object();
            r.field_str("id", &c.id);
            r.field_u64("source", c.source.raw());
            r.field_str("class", &c.class);
            r.field_usizes("members", &c.members);
            r.field_bool("bucket", c.bucket);
            r.end();
        }
        r.end();
        r.key("prohibited").begin_array();
        for (i, prohibition) in &self.prohibited {
            let (by, words) = prohibition.by.as_recorded();
            r.begin_object();
            r.field_u64("i", *i as u64);
            r.field_u64("source", prohibition.source.raw());
            r.field_str("by", by);
            r.field_opt_str("words", words);
            r.end();
        }
        r.end();
        r.field_opt_u64("chooser", self.chooser.map(|p| p as u64));
        r.field_str("decided", self.decided.name());
        r.field_opt_str("choice", self.choice.as_deref());
        r.field_opt_str("optional", self.optional.map(OptionalAnswer::name));
        r.field_opt_str("rewrite", self.rewrite.as_deref());
        r.key("results").begin_array();
        for m in members {
            r.begin_object();
            r.field_u64("i", m.place as u64);
            r.field_opt_str("event", m.event.as_ref().map(render_debug).as_deref());
            r.end();
        }
        r.end();
        r
    }
}

/// CR 615.7's allocation: how much of a "prevent the next N damage" count each
/// of the group's applicable members is given.
///
/// > 615.7 … If damage would be dealt to the shielded permanent or player by
/// > two or more applicable sources at the same time, the player or the
/// > controller of the permanent chooses which damage the shield prevents.
///
/// **Per instance, over every batch member it applies to, asked once.** The
/// buckets are this group's applicable members plus every not-yet-decided
/// member of the batch the instance also applies to, at their current amounts
/// — Divine Deflection's "you and/or permanents you control" spans subjects,
/// and its ruling is "you don't decide until the point at which the damage
/// would be dealt", so a later group's doubling chosen ahead of the count moves
/// that member and not the allocation (§9's recorded corner). The answer is
/// kept on `GameState` (`PreventionAllocationScope`, `codebase-state.md` item
/// 40) and a later group's loop reads its own shares from it rather than
/// asking again. **Never with one source**: with one, every point is prevented
/// unasked, and nothing is recorded.
///
/// One chooser across the buckets, asserted rather than guessed: every printed
/// multi-subject count is scoped to one player and that player's permanents.
fn next_damage_shares(
    game: &mut GameState,
    ctx: &ActionContext,
    chosen: &ReplacementInstance,
    remaining: u64,
    members: &[BatchMember],
    applicable: &[usize],
    later: &[SubjectGroup],
) -> Result<Vec<u64>, String> {
    // This group's applicable members: place in the batch, damage source, amount.
    let mut here: Vec<(usize, ObjectId, u64)> = Vec::with_capacity(applicable.len());
    for &pos in applicable {
        let m = &members[pos];
        match m.event.as_ref() {
            Some(GameAction::DealDamage { source, amount, .. }) => here.push((m.place, *source, *amount)),
            other => {
                return Err(format!(
                    "replacement {:?} prevents \"the remaining\" damage but matched {:?}, \
                     which is not damage. Its `EventPattern` and its `Rewrite` describe \
                     different events.",
                    chosen.id, other
                ))
            }
        }
    }

    // Asked already, by an earlier group of this batch: read our shares.
    if let Some(stored) = game.prevention_allocations.shares_for(chosen.id) {
        return Ok(here
            .iter()
            .map(|(place, _, amount)| {
                stored
                    .iter()
                    .find(|(p, _)| p == place)
                    .map(|(_, share)| *share)
                    .unwrap_or(0)
                    .min(*amount)
                    .min(remaining)
            })
            .collect());
    }

    // The buckets: here, then the later members the instance also applies to,
    // each with the chooser CR 616.1 would give its own group.
    let mut buckets: Vec<(usize, ObjectId, u64, Option<PlayerId>)> = here
        .iter()
        .map(|&(place, source, amount)| {
            let action = members.iter().find(|m| m.place == place).and_then(|m| m.event.as_ref());
            (place, source, amount, action.and_then(|a| chooser_for(game, a)))
        })
        .collect();
    for m in later.iter().flat_map(|g| &g.members) {
        if let Some(action @ GameAction::DealDamage { source, amount, .. }) = &m.event
            && applies_to(game, chosen, action, subject_of(action), ctx.cause, None) {
            buckets.push((m.place, *source, *amount, chooser_for(game, action)));
        }
    }

    if buckets.len() == 1 {
        return Ok(vec![remaining.min(buckets[0].2)]);
    }

    // One chooser across every bucket, or this is a def that names two sides —
    // matched in one expression, so there is no second, unreachable check for
    // a reader to explain (`codebase-state.md`, the RD-2 review, item 98).
    let chooser = match buckets[0].3 {
        Some(p) if buckets.iter().all(|b| b.3 == Some(p)) => p,
        _ => {
            return Err(format!(
                "replacement {:?}'s CR 615.7 count applies to simultaneous damage whose \
                 subjects have different choosers ({:?}); every printed \"next N damage\" \
                 effect is scoped to one player and that player's permanents, so this is a \
                 def that names two sides.",
                chosen.id,
                buckets.iter().map(|b| b.3).collect::<Vec<_>>()
            ))
        }
    };
    game.diagnostics.record_prevention_allocation();
    let offer: Vec<(ObjectId, u64)> = buckets.iter().map(|b| (b.1, b.2)).collect();
    let shares = ask_allocate_prevention_amount_among_incoming_damage_sources(ctx.dp, game, chooser, chosen.source, remaining, &offer);

    // Recorded before anything is applied, so a fork at a later group's
    // prompt sees it (item 40), and so the later group reads rather than asks.
    game.prevention_allocations.allocations.push((
        chosen.id,
        buckets.iter().zip(&shares).map(|(b, s)| (b.0, *s)).collect(),
    ));
    Ok(shares[..here.len()].to_vec())
}

/// Does CR 616.1's ordering prompt here have more than one outcome? `false`
/// means it does, and the affected player is asked. The name is the
/// question's, not the implementation's (`codebase-state.md` item 65).
///
/// **A commutation table** (`backlog.md` §2.29 has the shape list it replaced
/// and why each shape was wrong). Each candidate is classified by what its
/// application does to the event another candidate could read —
/// [`Commuting`] — and the prompt is suppressed when every pair of members
/// commutes on every counter kind both touch; a pair with no commuting cell
/// is asked.
///
/// **What it checks** (§4.1's first half). Per member, def data: the rewrite's
/// arm, the pattern's kind and [`EventPattern::reads_the_amount`], a
/// template's kinds, status and edits and whether its amounts read the frame
/// (`EnterModsTemplate::is_fixed`), and the affected set against what the
/// bucket writes ([`EntryWrites`], the feeds table of
/// `replacement-architecture.md` §3.5). Plus two reads, for an entry
/// only: which kinds its mods hold now ([`kinds_present`]), and whether the
/// entering object's own characteristics hang on its status or counters,
/// off the frame the loop already built. Per pair, [`commutes`], a pure
/// function of two classes and that kind set. The shared clauses —
/// mandatory, static, under CR 614.5, not counter-derived, no rider — are
/// what the whole argument assumes: an optional is a second prompt whose
/// answer can differ per order; a `Uses::Once` or `NextDamage` spends a
/// registry row; an exempt effect may re-apply; a counter-derived instance is
/// re-synthesized per gather; riders queue in choice order and run in queue
/// order (CR 615.5), so two members that both carry one make the order
/// observable in the log even when the board is identical.
///
/// **What happens if it runs twice** (§4.1's second half), per class — the
/// property each commuting cell rests on, and what [`check_order_invariance`]
/// computes the other way in debug builds:
/// - *Multiplier by n ≥ 1*: multiplication commutes and leaves every kind on
///   "one or more"'s side, so no member falls out of applicability
///   (re-gather). Over an entry its filter must be mods-invariant, since
///   +1/+1 counters feed power — item 47's condition (c).
/// - *Additive*: addition commutes with addition on any kind; with a
///   multiplier only on disjoint kinds (3 → 6 → 8 or 3 → 5 → 10, Torbran's
///   ruling); with an `EnterWith` only on kinds the mods already hold, since
///   CR 614.5 gives the plus one opportunity and a kind written afterwards is
///   not raised (re-gather).
/// - *Mods-adding*: an `EnterWith` writes kinds, a status and edits that only
///   add, and reads none — fixed amounts, or a source that is not the
///   entering object (the frame it would read, §5b) — over a set no member's
///   write can unmatch ([`EntryWrites::can_unmatch`]). Two merge in either
///   order unless they set opposite statuses, where the one applied last
///   wins (re-gather); beside a multiplier it commutes only on disjoint
///   kinds, since doubling before or after the write differs.
/// - *Draw doubler*: [`draw_doubler_commutes`] — the product, on inners that
///   carry one cause (re-gather against the first inner).
/// - *Substitute*: one instance-invariant, idempotent `Instead` shared by its
///   peers, so every trace ends at `T(e)` whatever `k` (each suppressed
///   member substituted, and the chosen one re-applied to its own output).
///   Beside a multiplier only the kind-changing creation with `count:
///   ReplacedAmount` and `mode: Replace` commutes — repeating defs and
///   replacing each matched def reach the same count either way, Divine
///   Visitation beside Parallel Lives, the pair `backlog.md` §2.29 named as
///   the sixth shape (re-gather).
/// - *Exit*: one `Instead(ZoneChangeTo)` on an entry absorbs everything a
///   mods-shaped member or an arithmetic one writes — applied last it
///   discards the mods, applied first nothing entry-shaped matches what is
///   left (substituted against the entry with its mods disturbed). Two exits
///   are a real choice.
///
/// **Expiry conditions**, each a compile error somewhere (`codebase-state.md`
/// item 47): a new `EnterModsTemplate` field breaks `is_fixed` and
/// [`EntryWrites::of_candidates`]; a new `CharacteristicChange` arm breaks
/// `CharacteristicChange::adds` and [`EntryWrites::of_candidates`]; a new `ObjectFilter`
/// leaf breaks [`EntryWrites::unmatches`]; a new `Condition` leaf breaks
/// `Condition::reads_entry_state`; a new
/// `EventPattern::EnterBattlefield` field breaks `pattern_watches`' entry arm;
/// a new pattern arm breaks [`EventPattern::reads_the_amount`]; a new template
/// arm breaks [`template_is_instance_invariant`] and [`template_is_idempotent`];
/// a new `Rewrite` or `AmountRewrite` arm breaks [`classify`]. Whoever fixes
/// the error re-reads the cell it lands in. The exit cell goes false the day
/// [`substitute`]'s `ZoneChangeTo` leg reads the entry's mods, which the debug
/// check asks of every exit suppression.
fn ordering_cannot_change_outcome(
    game: &GameState,
    ctx: &ActionContext,
    applied: &AppliedReplacements,
    choosable: &[Candidate],
    entering: Option<ObjectId>,
    event: &GameAction,
    frame: &EntryFrame<'_>,
) -> bool {
    if !choosable.iter().all(|c| shared_clauses_hold(&c.instance)) {
        return false;
    }
    let writes = match event {
        GameAction::EnterBattlefield { .. } => {
            EntryWrites::of_candidates(choosable, entering.and_then(|id| frame.frame_of(id)))
        }
        _ => EntryWrites::default(),
    };
    let Some(classes) = choosable
        .iter()
        .map(|c| classify(&c.instance, entering, event, &writes))
        .collect::<Option<Vec<Commuting>>>()
    else {
        return false;
    };
    let present = kinds_present(event);
    (0..classes.len())
        .all(|i| (i + 1..classes.len()).all(|j| commutes(&classes[i], &classes[j], &present)))
        && !counters_invite_a_multiplier(game, ctx, applied, choosable, event)
}

/// The feeds table's premise (d): can the order of two counter-writing
/// members change what a multiplier then does?
///
/// A multiplier applies to an entry only once the entry carries counters of a
/// kind it watches (CR 616.2: it becomes applicable after a member applies),
/// and it multiplies what is there at that moment. Adaptive Shimmerer ("enters
/// with three +1/+1 counters") entering under Master Biomancer (+2) beside
/// Doubling Season:
/// - Shimmerer first (3), then Doubling Season (6), then Biomancer: 8. Or
///   Biomancer (5), then Doubling Season: 10.
/// - Biomancer first (2), then Doubling Season (4), then Shimmerer: 7. Or
///   Shimmerer (5), then Doubling Season: 10.
///
/// The two members commute with each other (3 + 2 is 2 + 3), which is all
/// [`commutes`] can see, but 8 is reachable only if Shimmerer goes first, so
/// the first choice has to be asked.
///
/// The check, only for a bucket with two or more counter-writing members:
/// build the entry as it would stand after all of them (one counter of each
/// kind they write, put on by whoever each names, CR 122.6a), gather against
/// it, and look for a multiplier (an `Amount` rewrite other than a plus, not
/// a member, not yet applied) whose pattern watches kinds that at least two
/// members write. A plus is left out: it adds its one amount once whenever
/// it applies, so no member's order moves it.
fn counters_invite_a_multiplier(
    game: &GameState,
    ctx: &ActionContext,
    applied: &AppliedReplacements,
    choosable: &[Candidate],
    event: &GameAction,
) -> bool {
    let GameAction::EnterBattlefield { object, from, controller, mods, act } = event else {
        return false;
    };
    let writers: Vec<(&ReplacementInstance, Kinds)> = choosable
        .iter()
        .filter_map(|c| match &c.instance.def.rewrite {
            Rewrite::EnterWith(t) if !t.counters.is_empty() => {
                Some((&c.instance, Kinds::These(t.counters.iter().map(|row| row.counter).collect())))
            }
            _ => None,
        })
        .collect();
    if writers.len() < 2 {
        return false;
    }
    let mut written = mods.clone();
    for (instance, _) in &writers {
        let Rewrite::EnterWith(template) = &instance.def.rewrite else { continue };
        for row in &template.counters {
            let by = row.by.as_ref().and_then(|named| player_putting_counters(game, instance, *object, named).ok());
            written.merge(&EnterMods { counters: vec![EntryCounters { counter: row.counter, n: 1, by }], ..EnterMods::NONE });
        }
    }
    let proposal = GameAction::EnterBattlefield {
        object: *object,
        from: *from,
        controller: *controller,
        mods: written,
        act: *act,
    };
    let frame = EntryFrame::new(game, &proposal);
    gather(game, &proposal, ctx, false, &frame)
        .into_iter()
        .filter(|c| !applied.contains(&c.id) && !choosable.iter().any(|k| k.instance.id == c.id))
        .filter(|c| matches!(&c.def.rewrite, Rewrite::Amount(a) if !matches!(a, AmountRewrite::Plus(_))))
        .any(|multiplier| {
            let watched = kinds_of(&multiplier.def.pattern);
            writers.iter().filter(|(_, kinds)| !watched.disjoint(kinds)).count() >= 2
        })
}

/// The clauses every commuting cell assumes of a member — see
/// [`ordering_cannot_change_outcome`].
fn shared_clauses_hold(instance: &ReplacementInstance) -> bool {
    let def = &instance.def;
    !def.optional
        && def.then.is_none()
        && matches!(def.uses, Uses::Static)
        && !def.exempt_from_614_5
        && !matches!(instance.id, ReplacementInstanceId::Counter(..))
}

/// What a candidate's application does to the event that another candidate
/// could read — [`ordering_cannot_change_outcome`]'s classes. A candidate with
/// no class keeps CR 616.1's question.
#[derive(Debug, Clone, PartialEq)]
enum Commuting<'a> {
    /// `Amount(Multiplier(n ≥ 1))` on a pattern that reads no amount, over the
    /// kinds it touches.
    Multiplier(Kinds),
    /// `Amount(Plus(k))`, over the kinds it touches.
    Additive(Kinds),
    /// An `EnterWith` that writes these kinds, and this status if any, and
    /// reads nothing an application changes.
    ModsAdding { kinds: Kinds, status: Option<TapStatus> },
    /// [`draw_doubler_commutes`]'s member.
    DrawDoubler,
    /// An instance-invariant, idempotent `Instead`, compared by rewrite
    /// equality with its peers.
    Substitute(&'a Rewrite),
    /// `Instead(ZoneChangeTo)` on an entry.
    Exit,
}

/// The counter kinds a member touches: a counter pattern's one kind; every
/// kind for a pattern with no kind axis, since damage, life and a creation
/// have one amount; the kinds an `EnterWith` writes.
#[derive(Debug, Clone, PartialEq)]
enum Kinds {
    All,
    These(Vec<CounterKind>),
}

impl Kinds {
    fn disjoint(&self, other: &Kinds) -> bool {
        match (self, other) {
            (Kinds::These(a), Kinds::These(b)) => a.iter().all(|k| !b.contains(k)),
            (Kinds::All, Kinds::These(b)) | (Kinds::These(b), Kinds::All) => b.is_empty(),
            (Kinds::All, Kinds::All) => false,
        }
    }

    /// These kinds minus `present` — what an `EnterWith` would write *new*.
    fn without(&self, present: &[CounterKind]) -> Kinds {
        match self {
            Kinds::All => Kinds::All,
            Kinds::These(v) => {
                Kinds::These(v.iter().copied().filter(|k| !present.contains(k)).collect())
            }
        }
    }
}

/// The kinds a pattern is about — a counter pattern's kind, or every kind.
fn kinds_of(pattern: &EventPattern) -> Kinds {
    match pattern {
        EventPattern::AddCounters { counter: Some(k), .. } => Kinds::These(vec![*k]),
        _ => Kinds::All,
    }
}

/// The kinds an entry's mods hold now, with one or more of each; empty for
/// any other event.
fn kinds_present(event: &GameAction) -> Vec<CounterKind> {
    match event {
        GameAction::EnterBattlefield { mods, .. } => {
            mods.counters.iter().filter(|r| r.n >= 1).map(|r| r.counter).collect()
        }
        _ => Vec::new(),
    }
}

/// A member's class on this event, or `None` for one the table has no word
/// for. **Matched exhaustively over `Rewrite` and `AmountRewrite`**, so a new
/// arm has to classify itself rather than defaulting to "safe" — the one
/// place the expiry conditions are a compile error for the arithmetic.
fn classify<'a>(
    instance: &'a ReplacementInstance,
    entering: Option<ObjectId>,
    event: &GameAction,
    writes: &EntryWrites,
) -> Option<Commuting<'a>> {
    let def = &instance.def;
    let on_entry = matches!(event, GameAction::EnterBattlefield { .. });
    // A filter over an entering permanent reads the CR 614.12 frame, which
    // what the bucket writes feeds; over a finished permanent it reads the
    // board, which no count in the proposal touches.
    let arithmetic_ok = !def.pattern.reads_the_amount()
        && (!on_entry || !writes.can_unmatch(&def.affected.objects));
    match &def.rewrite {
        Rewrite::Amount(AmountRewrite::Multiplier(n)) => {
            (*n >= 1 && arithmetic_ok).then(|| Commuting::Multiplier(kinds_of(&def.pattern)))
        }
        Rewrite::Amount(AmountRewrite::Plus(_)) => {
            arithmetic_ok.then(|| Commuting::Additive(kinds_of(&def.pattern)))
        }
        // A halving can carry a kind from one to zero, out of "one or more";
        // the prevention arms spend a count or allocate; the floor reads a
        // life total. Each is a real order beside anything.
        Rewrite::Amount(
            AmountRewrite::Halve(_)
            | AmountRewrite::PreventHalf(_)
            | AmountRewrite::PreventUpTo(_)
            | AmountRewrite::PreventRemaining
            | AmountRewrite::LifeFloor(_),
        ) => None,
        // Reads the frame only when the source is the object being computed,
        // so anything else is a board read and commutes. An edit that sets or
        // removes is an order, as two copies are: the later one wins.
        Rewrite::EnterWith(t) => ((t.is_fixed() || Some(instance.source) != entering)
            && t.edits.iter().all(CharacteristicChange::adds)
            && !writes.can_unmatch(&def.affected.objects))
        .then(|| Commuting::ModsAdding {
            kinds: Kinds::These(t.counters.iter().map(|c| c.counter).collect()),
            status: t.status,
        }),
        // Devour prompts and moves the board; a control change is CR 616.1b's
        // own forced step; a prevention and a redirection change what the
        // others read. A copy rewrites every characteristic the others read,
        // and the later of two replaces the earlier.
        Rewrite::EnterAfterMoving(_)
        | Rewrite::EnterUnderControlOf(_)
        | Rewrite::EnterAsCopy(_)
        | Rewrite::Prevent
        | Rewrite::Retarget(_) => None,
        Rewrite::Instead(template) => {
            if on_entry && is_exit(&def.rewrite) {
                return Some(Commuting::Exit);
            }
            if draw_doubler_commutes(def, event) {
                return Some(Commuting::DrawDoubler);
            }
            (template_is_instance_invariant(template) && template_is_idempotent(template))
                .then_some(Commuting::Substitute(&def.rewrite))
        }
    }
}

/// The table: do two members' applications reach one outcome in either
/// order? `present` is the kinds an entry's mods hold before either applies.
/// The cells that commute are listed; every other pair is a real choice.
fn commutes(a: &Commuting, b: &Commuting, present: &[CounterKind]) -> bool {
    use Commuting::*;
    match (a, b) {
        (Multiplier(_), Multiplier(_)) | (Additive(_), Additive(_)) => true,
        (Multiplier(m), Additive(p)) | (Additive(p), Multiplier(m)) => m.disjoint(p),
        (Multiplier(m), ModsAdding { kinds: w, .. }) | (ModsAdding { kinds: w, .. }, Multiplier(m)) => {
            m.disjoint(w)
        }
        (Additive(p), ModsAdding { kinds: w, .. }) | (ModsAdding { kinds: w, .. }, Additive(p)) => {
            p.disjoint(&w.without(present))
        }
        // CR 110.5b — the last status applied is the one the permanent
        // enters with, so two that differ are an order.
        (ModsAdding { status: Some(x), .. }, ModsAdding { status: Some(y), .. }) => x == y,
        (ModsAdding { .. }, ModsAdding { .. }) => true,
        (DrawDoubler, DrawDoubler) => true,
        (Substitute(x), Substitute(y)) => x == y,
        (Multiplier(_), Substitute(r)) | (Substitute(r), Multiplier(_)) => {
            replaces_that_many(r)
        }
        (Exit, ModsAdding { .. } | Multiplier(_) | Additive(_))
        | (ModsAdding { .. } | Multiplier(_) | Additive(_), Exit) => true,
        _ => false,
    }
}

/// The substitutes a multiplier commutes with: a creation replaced
/// kind-for-kind by "that many" — repeating each def and replacing each
/// matched def reach the same count either way — and a mana production
/// retyped at its own amount, Deep Water beside Mana Reflection, where
/// retype-then-double and double-then-retype are one event. An `Append` does
/// not (the appended count is read once), a `Fixed` retype does not
/// (`Fixed(1)` then ×2 is 2, ×2 then `Fixed(1)` is 1 — Contamination beside
/// Mana Reflection is CR 616.1's real question), and every other template is
/// about a different event.
fn replaces_that_many(rewrite: &Rewrite) -> bool {
    matches!(
        rewrite,
        Rewrite::Instead(GameActionTemplate::CreateTokens {
            count: TemplateAmount::ReplacedAmount,
            mode: TokenSubstitution::Replace,
            ..
        }) | Rewrite::Instead(GameActionTemplate::ProduceMana {
            amount: TemplateAmount::ReplacedAmount,
            ..
        })
    )
}

/// The exit an entry can take instead of entering — [`Commuting::Exit`].
fn is_exit(rewrite: &Rewrite) -> bool {
    matches!(rewrite, Rewrite::Instead(GameActionTemplate::ZoneChangeTo { .. }))
}

/// [`Commuting::DrawDoubler`]'s clause: a doubler that leaves the draw where
/// it is and applies to every inner the decomposition makes.
///
/// `player: None` keeps the subject, so the members differ only in `n` and the
/// total is their product. The `place` test is the premise's second half: a
/// substitute's inners fall where the draw would have and later, so a member
/// asking for a draw other than the draw step's first applies to all of them
/// once it applies to the draw, and one asking for the turn's second card
/// applies to some and not others, and the orders diverge.
fn draw_doubler_commutes(def: &ReplacementDef, event: &GameAction) -> bool {
    let EventPattern::DrawCard { place } = def.pattern else {
        return false;
    };
    let Rewrite::Instead(GameActionTemplate::DrawCards {
        n: TemplateAmount::Fixed(n),
        player: None,
    }) = &def.rewrite
    else {
        // A `ReplacedAmount` doubler would be the identity and would commute
        // with anything, but nothing prints one — and a member with no class
        // keeps CR 616.1's question, which is the safe direction for a
        // premise.
        return false;
    };
    matches!(event, GameAction::DrawCard { .. })
        && *n >= 1
        && place.is_none_or(|place| place == DrawFilter::NotFirstInDrawStep)
}


/// Does this template produce the same `GameAction` whichever instance applies
/// it?
///
/// The leaf table [`Commuting::Substitute`] rests on. Matched
/// exhaustively, so a new template arm has to classify itself rather than
/// defaulting to "safe" — and the two `false`s are the reason the table is not
/// a constant.
fn template_is_instance_invariant(template: &GameActionTemplate) -> bool {
    match template {
        // Built from the event's own object, `from` and `cause`.
        GameActionTemplate::ZoneChangeTo { .. } => true,
        // Built from the event's subject.
        GameActionTemplate::RemoveCountersFromAffected { .. } => true,
        // `None` keeps the event's own player; `PlayerRef::You` is
        // `chosen.controller` and `Owner`/`Opponent` are refused by
        // `draw_recipient`, so only the explicit `You` varies per instance.
        GameActionTemplate::DrawCards { player, .. } => {
            !matches!(player, Some(PlayerRef::You))
        }
        // CR 609.6's source is the *applying* effect's own, which is exactly
        // what varies between two otherwise-identical statics — and it is
        // visible on `GameEvent::LifeChanged` and to item 6's "whenever a
        // source causes you to gain life".
        GameActionTemplate::GainLife { .. } => false,
        // A substituted loss carries no damage source.
        GameActionTemplate::LoseLife { .. } => true,
        // Built from the event's subject: "you win" on Laboratory Maniac is
        // the drawing player, who is also its controller by the def's
        // `PlayerSet::You`, so no instance's own field reaches the event.
        GameActionTemplate::PlayerWins => true,
        // Built from the template's def and the event's defs; the applying
        // instance contributes its pattern's kind, which is def data.
        GameActionTemplate::CreateTokens { .. } => true,
        // The type and the amount are def data, identical across two Deep
        // Waters; the units come from the event.
        GameActionTemplate::ProduceMana { .. } => true,
    }
}

/// Does applying this template to its own output produce that output again?
///
/// [`Commuting::Substitute`]'s second clause, and the one that
/// is actually load-bearing: order can change how many of the shared members
/// apply, so the shape needs `T^k(e) = T(e)`.
///
/// **Every arm is idempotent today for one structural reason** — an `Instead`
/// *overwrites* the event rather than accumulating into it, and the only field
/// any template reads off the event is one the previous application already set
/// to the value it will read. `TemplateAmount::ReplacedAmount` is the case to
/// look at: applied to a gain of 3 it produces a loss of 3, and applied to
/// *that* it reads 3 again.
///
/// Matched exhaustively, so a new arm classifies itself. The arm that would
/// answer `false` is one whose output depends on the event in a way that
/// compounds — "loses twice that much life instead" as a template rather than
/// as an `AmountRewrite`, which is why doubling lives on that type.
///
/// **Why `k` is not pinned.** `applies_to` resolves the affected sets against
/// *each instance's own* controller and source, so two defs that are `==` as
/// data can differ on one event (`PlayerSet::Opponents` around two different
/// permanents is the printed case): order can change **which** members apply
/// and **how many**, and idempotence is what makes that not matter. `Rewrite`
/// derives `PartialEq`, so "the same rewrite" is def data; nothing here
/// compares game state. **The residual, named:** a candidate that becomes
/// applicable only after the rewrite (CR 616.2) joins a later `choosable`
/// beside whichever members have not applied, and those differ by order.
/// Their *outcomes* are equal by the argument above; what differs is the
/// source list a prompt would name, no printed card reaches it, and it is a
/// different question from the one the predicate answers.
fn template_is_idempotent(template: &GameActionTemplate) -> bool {
    match template {
        GameActionTemplate::ZoneChangeTo { .. } => true,
        GameActionTemplate::RemoveCountersFromAffected { .. } => true,
        GameActionTemplate::DrawCards { .. } => true,
        GameActionTemplate::GainLife { .. } => true,
        GameActionTemplate::LoseLife { .. } => true,
        // Derived rather than read off: `T(e)` preserves the subject, so T(T(e)) = T(e)
        // — and a win is terminal (CR 104.1), so no k > 1 trace is ever performed.
        // Two Laboratory Maniacs on one draw are one outcome, no prompt.
        GameActionTemplate::PlayerWins => true,
        // Retyping twice is retyping once, and `Fixed(n)` twice is `Fixed(n)`.
        GameActionTemplate::ProduceMana { .. } => true,
        // Replacing is idempotent — the Angels a second Visitation would
        // replace are Angels already. Appending is not: a second Chatterfang
        // joins Squirrels to the Squirrels, and how many is the order's, so
        // two of them keep CR 616.1's question.
        GameActionTemplate::CreateTokens { mode, .. } => {
            matches!(mode, TokenSubstitution::Replace)
        }
    }
}

/// The kind a creation pattern names, or `None` for any pattern that is not
/// one — a rewrite over a creation reads it off the applying instance.
fn pattern_kind(pattern: &EventPattern) -> Option<&TokenKind> {
    match pattern {
        EventPattern::CreateTokens { kind } => kind.as_ref(),
        _ => None,
    }
}

/// Does `def` fall under `kind`? No kind is every kind.
fn kind_matches(kind: Option<&TokenKind>, def: &TokenDefinition) -> bool {
    kind.is_none_or(|k| k.matches(def))
}

/// What the members of a bucket over an entry (glossary: **bucket**, sense 2)
/// can write on the entering object: the feeds table of
/// `replacement-architecture.md` §3.5, read for those members, and the
/// question premise (a) asks of it — can a write make a member stop
/// applying? One that makes a member *start* applying is CR 616.2's case, a
/// candidate on the next iteration and no order now.
///
/// The union over every member, a member's own writes included: the
/// conservative direction, since no member unmatches itself by applying.
/// `EnterMods::copy` feeds everything and has no row, because its one writer
/// is CR 616.1c's step, which never shares a bucket with these.
#[derive(Debug, Default)]
struct EntryWrites {
    /// +1/+1 counters: power up, and toughness with it (CR 122.1a).
    raises_power: bool,
    /// -1/-1 counters: power down, and toughness with it.
    lowers_power: bool,
    /// What the members' edits add.
    added_types: Vec<CardType>,
    added_subtypes: Vec<Subtype>,
    added_supertypes: Vec<Supertype>,
    /// The kinds of counter the members put on, which a filter counting
    /// counters reads; every kind when a member multiplies any counter.
    counter_kinds: Vec<CounterKind>,
    every_counter_kind: bool,
    /// A write the table cannot follow value by value: an edit that sets or
    /// removes, whose member has no class anyway, or a status or counter
    /// write where the entering object's own characteristics hang on its
    /// status or counters.
    feeds_all: bool,
}

impl EntryWrites {
    /// Classify each candidate's rewrite by what it writes on the entering
    /// object, and take the union. `entering` is that object's frame, read
    /// for the table's last row.
    fn of_candidates(choosable: &[Candidate], entering: Option<&EffectiveCharacteristics>) -> Self {
        let mut writes = EntryWrites::default();
        let mut writes_state = false;
        for candidate in choosable {
            let def = &candidate.instance.def;
            match &def.rewrite {
                Rewrite::EnterWith(template) => {
                    // In full: a new field is a new row of the table. A cost
                    // writes nothing on the entering object; what paying it
                    // skips is the status, counters and edits beside it.
                    let EnterModsTemplate { status, counters, edits, unless_paid: _ } = template;
                    writes_state |= status.is_some() || !counters.is_empty();
                    for row in counters {
                        writes.add_counter_kind(row.counter);
                    }
                    for edit in edits {
                        writes.add_edit(edit);
                    }
                }
                // Devour's counters, one kind per chosen object.
                Rewrite::EnterAfterMoving(aux) => {
                    if let Some((counter, _)) = aux.per_chosen {
                        writes_state = true;
                        writes.add_counter_kind(counter);
                    }
                }
                // A doubler or a plus at an entry writes more of what it watches.
                Rewrite::Amount(_) => {
                    writes_state = true;
                    match kinds_of(&def.pattern) {
                        Kinds::All => {
                            writes.raises_power = true;
                            writes.lowers_power = true;
                            writes.every_counter_kind = true;
                        }
                        Kinds::These(kinds) => kinds.into_iter().for_each(|k| writes.add_counter_kind(k)),
                    }
                }
                // CR 616.1b's and 616.1c's own steps, and rewrites that write
                // nothing on the entering object.
                Rewrite::EnterUnderControlOf(_)
                | Rewrite::EnterAsCopy(_)
                | Rewrite::Instead(_)
                | Rewrite::Prevent
                | Rewrite::Retarget(_) => {}
            }
        }
        if writes_state && entering.is_some_and(characteristics_depend_on_entry_state) {
            writes.feeds_all = true;
        }
        writes
    }

    /// What a counter of this kind feeds: power, and the filters that count
    /// counters.
    fn add_counter_kind(&mut self, counter: CounterKind) {
        if !self.counter_kinds.contains(&counter) {
            self.counter_kinds.push(counter);
        }
        match counter {
            CounterKind::PlusOnePlusOne => self.raises_power = true,
            CounterKind::MinusOneMinusOne => self.lowers_power = true,
            // A keyword counter feeds keywords, which no leaf reads
            // (CR 122.1b); any other kind feeds nothing.
            _ => {}
        }
    }

    /// What an edit adds, or that it writes a whole axis.
    fn add_edit(&mut self, edit: &CharacteristicChange) {
        if !edit.adds() {
            self.feeds_all = true;
            return;
        }
        // A new arm records what it adds here, and `unmatches` reads it.
        match edit {
            CharacteristicChange::Types(change) => {
                self.added_types.extend(&change.add_types);
                self.added_subtypes.extend(change.add_subtypes.iter().cloned());
                self.added_supertypes.extend(&change.add_supertypes);
            }
            // No leaf reads an ability or a keyword, and the entry door
            // refuses both until one has an entry placement.
            CharacteristicChange::GainsAbility(_)
            | CharacteristicChange::GainsThisAbility
            | CharacteristicChange::GainsFlagKeyword(_) => {}
            // Sets, which returned above as feeding every leaf.
            CharacteristicChange::PowerToughness(..) | CharacteristicChange::Name(_) => {}
        }
    }

    /// Can a write in this bucket make `affected` stop matching the entering
    /// object? `ThisObjectOnly`, `Fixed` and `Host` match by id, and no entry
    /// moves an object between the zones a `Filter` names.
    fn can_unmatch(&self, affected: &ObjectSet) -> bool {
        match affected {
            ObjectSet::ThisObjectOnly | ObjectSet::Fixed(_) | ObjectSet::Host => false,
            ObjectSet::Filter { filter, .. } => self.feeds_all || self.unmatches(filter, false),
        }
    }

    /// Can a write turn `filter` from matching to not — or, `negated`, from
    /// not matching to matching? Matched exhaustively, so a new leaf has to
    /// be classified rather than defaulting to "safe".
    fn unmatches(&self, filter: &ObjectFilter, negated: bool) -> bool {
        match filter {
            // An entry is the one write that makes an object have entered
            // this turn, been cast this turn or come under its controller's
            // control this turn, and none makes it attack, block or die.
            ObjectFilter::ThisTurn(ObjectFact::Entered | ObjectFact::WasCast | ObjectFact::CameUnderControl) => negated,
            // Identity, and control and ownership, which no 616.1e member writes.
            ObjectFilter::All
            | ObjectFilter::Token
            | ObjectFilter::ThisTurn(_)
            | ObjectFilter::ThisCombat(_)
            | ObjectFilter::NotThisObject
            | ObjectFilter::OneOf(_)
            | ObjectFilter::TheChosen(_)
            | ObjectFilter::ChosenThisWay(_)
            | ObjectFilter::AnsweredObject(_)
            | ObjectFilter::ByController(_)
            | ObjectFilter::ByOwner(_) => false,
            // An added value can only turn its leaf on.
            ObjectFilter::ByType(t) => negated && self.added_types.contains(t),
            ObjectFilter::BySubtype(s) => negated && self.added_subtypes.contains(s),
            ObjectFilter::BySupertype(s) => negated && self.added_supertypes.contains(s),
            // No edit adds a color yet.
            ObjectFilter::ByColor(_) => false,
            // A +1/+1 counter raises power and toughness alike, and a -1/-1
            // lowers both. A raise unmatches "at most" and "less than", a
            // drop "at least", and either "exactly"; negated, the reverse.
            // An amount still to be read can move either way.
            ObjectFilter::WithValue { is, .. } => {
                let (raised, lowered) = if negated {
                    (self.lowers_power, self.raises_power)
                } else {
                    (self.raises_power, self.lowers_power)
                };
                match &**is {
                    _ if !matches!(is.amount(), AmountExpr::Fixed(_)) => self.raises_power || self.lowers_power,
                    ValueIs::AtMost(_) | ValueIs::LessThan(_) => raised,
                    ValueIs::AtLeast(_) => lowered,
                    ValueIs::Exactly(_) => self.raises_power || self.lowers_power,
                }
            }
            // An entry only adds counters, which can turn "at least" on and
            // "at most" off, and "exactly" either way.
            ObjectFilter::WithCounters { kind, count } => {
                let adds = self.every_counter_kind
                    || kind.map_or(!self.counter_kinds.is_empty(), |kind| self.counter_kinds.contains(&kind));
                adds && match count {
                    CountIs::AtLeast(_) => negated,
                    CountIs::AtMost(_) => !negated,
                    CountIs::Exactly(_) => true,
                }
            }
            ObjectFilter::And(a, b) | ObjectFilter::Or(a, b) => {
                self.unmatches(a, negated) || self.unmatches(b, negated)
            }
            ObjectFilter::Not(inner) => self.unmatches(inner, !negated),
        }
    }
}

/// Does the entering object have a static ability that changes its own
/// characteristics under a condition on its status or counters? The feeds
/// table's last row, asked of each layer change's own clause.
fn characteristics_depend_on_entry_state(chars: &EffectiveCharacteristics) -> bool {
    use crate::types::effects::Condition;
    chars.abilities.iter().any(|ability| {
        ability.ability_type == AbilityType::Static
            && ability.effect.static_members().any(|(condition, _)| condition.is_some_and(Condition::reads_entry_state))
            && GameState::static_ability_atoms(ability, &chars.name)
                .into_iter()
                .any(|(clause, ..)| clause.condition_in(&ability.effect).is_some_and(Condition::reads_entry_state))
    })
}

/// The debug-build check on [`ordering_cannot_change_outcome`]: after
/// the suppressed choice applied to a member, every candidate it was chosen
/// over that applied to that member must still apply to the rewritten event,
/// or the predicate admitted something that reads what an application
/// changes and the prompt it skipped was real.
///
/// Computes the theorem's premise the other way, as `layers-architecture.md`
/// §12 item 3 asks of any semantics-assuming shortcut. Debug builds only,
/// because it is a second gather per suppressed prompt and its
/// `record_replacement_gather` would move the fixtures table; the release
/// binary trusts the leaf table.
///
/// **The draw shape asks about a different event, and that is the point.** A
/// suppressed draw doubler does not apply to the `DrawCards` the chosen one
/// produced — no `EventPattern::DrawCard` watches an instruction — it applies to
/// the inners that instruction decomposes into. So for that shape the gather is
/// taken against the **first inner**, which is the one carrying the parent's
/// cause; the premise's `Effect` clause is what makes checking one inner enough.
///
/// **And the substitute cell asks a different *question*, not a different event.**
/// Its members share one `Instead`, so a suppressed one does not have to keep
/// applying — Tainted Remedy's own ruling is that it stops. What that shape
/// claims instead is that every member would have produced the *same* event, so
/// that is what is asserted, by running each suppressed member's own
/// [`substitute`] against the event the chosen one replaced. A shape that cannot
/// be checked the same way needs its own check rather than an exemption
/// (`replacement-architecture.md` §11 item 55).
fn check_order_invariance(
    game: &GameState,
    ctx: &ActionContext,
    chosen: &ReplacementInstance,
    before: &GameAction,
    next: &GameAction,
    subject: Option<ObjectOrPlayerId>,
    member: usize,
    unsuppressed: &[(ReplacementInstance, Vec<usize>)],
) {
    if !cfg!(debug_assertions) || unsuppressed.is_empty() {
        return;
    }
    let mine: Vec<&(ReplacementInstance, Vec<usize>)> =
        unsuppressed.iter().filter(|(_, m)| m.contains(&member)).collect();
    if mine.is_empty() {
        return;
    }

    // The substitute cell: one shared `Instead`, so the claim is sameness of
    // output rather than continued applicability.
    if let Rewrite::Instead(_) = &chosen.def.rewrite
        && mine.iter().all(|(i, _)| i.def.rewrite == chosen.def.rewrite) {
        for (instance, _) in &mine {
            let Rewrite::Instead(template) = &instance.def.rewrite else {
                unreachable!("equal to the chosen rewrite, which is an `Instead`");
            };
            let theirs = substitute(instance, template, before.clone(), subject);
            debug_assert!(
                theirs.as_ref().ok() == Some(next),
                "CR 616.1 prompt suppressed as order-invariant was not: {:?} would \
                 have produced {:?} where {:?} produced {:?}. \
                 `template_is_instance_invariant` admitted a substitute that reads \
                 the applying effect.",
                instance.id,
                theirs,
                chosen.id,
                next
            );
        }
        // The second clause, checked where it is cheap: applying the same
        // substitute to its own output must not move it, or `k` — how many
        // of the shared members ended up applying, which order *can* change
        // — becomes observable.
        let Rewrite::Instead(template) = &chosen.def.rewrite else {
            unreachable!("matched one line above");
        };
        if let Ok(again) = substitute(chosen, template, next.clone(), subject) {
            debug_assert!(
                &again == next,
                "CR 616.1 prompt suppressed as order-invariant was not: {:?} is not idempotent — it took {:?} to {:?}. Order decides how many of the shared members apply, so a substitute that compounds makes that observable.",
                chosen.id,
                next,
                again
            );
        }
        return;
    }

    // The exit cell: the exit is applied first, so continued applicability is not
    // the claim — the claim is that its substitute ignores what the mods-shaped
    // and arithmetic members would have written, checked against the same entry
    // with its mods disturbed.
    if is_exit(&chosen.def.rewrite) {
        if let (
            Rewrite::Instead(template),
            GameAction::EnterBattlefield { object, from, controller, mods, act },
        ) = (&chosen.def.rewrite, before)
        {
            let mut disturbed = mods.clone();
            disturbed.status =
                Some(if disturbed.enters_tapped() { TapStatus::Untapped } else { TapStatus::Tapped });
            disturbed.counters.push(EntryCounters {
                counter: CounterKind::PlusOnePlusOne,
                n: 1,
                by: None,
            });
            let with_mods = GameAction::EnterBattlefield {
                object: *object,
                from: *from,
                controller: *controller,
                mods: disturbed,
                act: *act,
            };
            let theirs = substitute(chosen, template, with_mods, subject);
            debug_assert!(
                theirs.as_ref().ok() == Some(next),
                "CR 616.1 prompt suppressed as order-invariant was not: the exit {:?} \
                 reads the entry's mods — {:?} against the disturbed entry, {:?} \
                 against the proposed one.",
                chosen.id,
                theirs,
                next
            );
        }
        return;
    }

    let probe = match next {
        GameAction::DrawCards { player, .. } => GameAction::DrawCard { player: *player },
        other => other.clone(),
    };
    let frame = EntryFrame::new(game, &probe);
    let still: Vec<ReplacementInstanceId> = gather(game, &probe, ctx, false, &frame)
        .into_iter()
        .map(|c| c.id)
        .collect();
    for (instance, _) in &mine {
        debug_assert!(
            still.contains(&instance.id),
            "CR 616.1 prompt suppressed as order-invariant was not: {:?} stopped applying to {:?}",
            instance.id,
            probe
        );
    }
}

/// The termination argument for the one class of effect CR 614.5 does not
/// govern — the whole of it, in one place.
///
/// CR 614.5 is what makes the CR 616.1f loop finite: one opportunity per effect,
/// finitely many effects. CR 903.9b is the rules' only exemption from it, so an
/// exempt effect never enters the `applied` set and nothing there stops the loop
/// re-offering it forever.
///
/// **The rules are safe doing that because of two facts, and this checks both**
/// — they are properties of the `ReplacementDef`, and a `ReplacementDef` is data
/// a card file writes, so the engine cannot assume what the CR can.
///
/// 1. **An exemption's rewrite takes the event out of its own pattern.** 903.9b
///    watches a move to hand or library and produces a move to the command zone,
///    which is neither, so it cannot feed itself. It comes back only if some
///    *other* effect pushes the event toward hand or library again — and every
///    other effect is under CR 614.5, so each re-entry costs an applied-set
///    slot. That is what makes "may apply more than once to the same event"
///    bounded rather than infinite.
/// 2. **At most one exemption applies to one event.** Two exempt effects can
///    each satisfy (1) alone and still rewrite each other's events forever,
///    consuming nothing. 903.9b is the only exemption in the rules, so this
///    costs nothing today; a second one must arrive with a CR cite *and* a
///    fresh termination argument, which is what the error says.
///
/// Together with the `applied` and `declined` sets, this is why the loop needs
/// no iteration cap: every iteration spends a finite resource, and a failure is
/// reported at the application that causes it rather than N iterations later
/// with nothing to point at.
fn check_exempt_terminates(
    game: &GameState,
    chosen: &ReplacementInstance,
    next: &GameAction,
    cause: EventCause,
    exempt_applied: &mut Option<ReplacementInstanceId>,
) -> Result<(), String> {
    if !chosen.def.exempt_from_614_5 {
        return Ok(());
    }
    // A spent one-shot cannot be re-gathered whatever its rewrite does
    // (`consume_use` removed the row), so it bounds itself and takes part in
    // neither check — including not claiming the single-exemption slot, which
    // it could not use again anyway.
    if matches!(chosen.def.uses, Uses::Once) {
        return Ok(());
    }

    // Fact 2.
    match *exempt_applied {
        Some(first) if first != chosen.id => {
            return Err(format!(
                "two effects exempt from CR 614.5 applied to one event, {:?} \
                 and {:?}. Each may be individually well-behaved and the two \
                 can still rewrite each other's events forever, spending no \
                 applied-set slot — so the CR 616.1f loop has no termination \
                 argument left. CR 903.9b is meant to be the rules' only \
                 exemption; a second needs a CR cite and a fresh argument.",
                first, chosen.id
            ));
        }
        _ => *exempt_applied = Some(chosen.id),
    }

    // Fact 1.
    let frame = EntryFrame::new(game, next);
    if applies_to(game, chosen, next, subject_of(next), cause, Some(&frame)) {
        return Err(format!(
            "replacement {:?} is exempt from CR 614.5 and still applies to its \
             own output {:?}, so the CR 616.1f loop cannot terminate. An \
             exemption is bounded only by the rewrite taking the event out of \
             the effect's own pattern; this one's `EventPattern` and `Rewrite` \
             describe the same event.",
            chosen.id, next
        ));
    }
    Ok(())
}

fn subject_object(subject: Option<ObjectOrPlayerId>) -> Option<ObjectId> {
    match subject {
        Some(ObjectOrPlayerId::Object(id)) => Some(id),
        Some(ObjectOrPlayerId::Player(_)) | None => None,
    }
}

/// Spend the chosen effect by what its application did — after
/// `apply_rewrite`, never before (`replacement-architecture.md` §9, RD
/// decision 7; §11 item 22).
///
/// > 609.7b … If for any reason the shield prevents no damage or replaces no
/// > damage, the shield isn't used up.
///
/// So `Uses::Once` (CR 701.19a's regeneration shield, CR 615.8's "next time")
/// removes the registry row only when the rewrite took effect — regeneration
/// always does, since a `Prevent` on a `Destroy` cannot do nothing — and
/// `Uses::NextDamage` is reduced by exactly the damage prevented (CR 615.7),
/// which for an unpreventable event (CR 615.12) or a `Once` half that rounded
/// to nothing is 0. Either way a shield spent on one group of a batch is gone
/// or reduced when the next group asks, because this writes game state.
///
/// A counter-derived effect consumes nothing here on purpose: CR 122.1c/d make
/// the counter removal the *substituted event* or the rider, which propose
/// through `execute_action` like every other mutation. See `Uses`' own docs.
fn consume_use(game: &mut GameState, chosen: &ReplacementInstance, outcome: Applied) {
    match chosen.def.uses {
        Uses::Static => {}
        Uses::Once => {
            if !outcome.took_effect {
                return;
            }
            if let ReplacementInstanceId::Registered(row) = chosen.id {
                game.replacement_effects.remove(row);
            } else {
                debug_assert!(
                    false,
                    "`Uses::Once` on a {:?}, which has no row to remove. A one-shot \
                     replacement has to live in the registry — a static ability and \
                     a counter are both re-derived on every gather, so 'spent' has \
                     nowhere to be recorded and the effect would apply forever.",
                    chosen.id
                );
            }
        }
        Uses::NextDamage(_) => {
            if let ReplacementInstanceId::Registered(row) = chosen.id {
                game.replacement_effects.spend_next_damage(row, outcome.prevented);
            } else {
                debug_assert!(
                    false,
                    "`Uses::NextDamage` on a {:?}, which has no row to count down on. A \
                     CR 615.7 count has to live in the registry, for `Uses::Once`'s reason.",
                    chosen.id
                );
            }
        }
    }
}

/// CR 615.12 — may a prevention effect prevent anything here?
///
/// > 615.12. Some effects state that damage "can't be prevented." If
/// > unpreventable damage would be dealt, any applicable prevention effects are
/// > still applied to it. Those effects won't prevent any damage, but any
/// > additional effects they have will take place. Existing damage prevention
/// > shields won't be reduced by damage that can't be prevented.
///
/// **The rule's three printed shapes meet here and nowhere else** (§9's RD
/// decision 6). `unpreventable` is the per-event one — Pinpoint Avalanche's
/// "the damage can't be prevented" — and `Restriction::ApplyReplacement`
/// unions the other two: a resolution's "damage can't be prevented this turn"
/// as a registry row, and a static ability's as a sweep off the source's
/// effective ability list.
///
/// **Asked at application, not at `gather`'s door**, and the two rules say so
/// in different words: CR 701.19c makes a regeneration shield "not applied"
/// (so `push_if_applicable` withholds it), while this one applies the effect
/// and lets it prevent nothing. Merging the two sites would make one of the
/// two rules wrong.
///
/// The caller then reports `prevented: 0` and `took_effect: false`, which is
/// how the last sentence is enforced: `consume_use` spends a `NextDamage`
/// count by the damage prevented and a `Uses::Once` row only when the rewrite
/// took effect (decision 7). The rider is queued regardless, by the caller —
/// that is the middle sentence, and `AmountExpr::DamagePrevented` reading 0 is
/// what makes "if damage is prevented this way" need no `Effect::Conditional`.
fn is_unpreventable(game: &GameState, unpreventable: bool, subject: Option<ObjectOrPlayerId>) -> bool {
    unpreventable
        || is_prohibited(
            game,
            &Query::ReplacementApplies { kind: ReplacementKindFilter::Prevention, subject },
        )
}

/// Apply the chosen effect's [`Rewrite`] to the event (`replacement-architecture.md`
/// §3.2b).
///
/// **Takes the event by value.** The CR 616.1f loop replaces its `event` with
/// whatever this returns and never reads the old one again, so borrowing it
/// would only force `Rewrite::EnterWith` to clone an `EnterMods` it is about to
/// own. Clone pressure matters here beyond tidiness: a tree search clones
/// `GameState`, and this loop runs inside every proposal.
///
/// `game` and `ctx` are for the arms that ask a question as they apply:
/// `EnterWith` asks CR 614.17d whether its counters may be put on and
/// evaluates its amounts, `EnterUnderControlOf(Opponent)` may have to ask a
/// player which opponent, and `EnterAfterMoving` prompts for a set of objects
/// and moves them. `share` is CR 615.7's answer for this member — how much of
/// a `PreventRemaining` count it is given — decided by the caller across the
/// members at once, and `None` for every other arm.
///
/// **`&mut` because of that last one, and only that one.** CR 614.13 is the
/// rules' own statement that applying an entry replacement may move other
/// objects, so a rewrite is no longer a pure function of the event. Every
/// other arm still is. The moves are decided here and held on `GameState`
/// (`decide_just_before_entry`), and the batch performs them right before its
/// entries, so nothing here changes the board.
fn apply_rewrite(
    game: &mut GameState,
    ctx: &ActionContext,
    chosen: &ReplacementInstance,
    event: GameAction,
    subject: Option<ObjectOrPlayerId>,
    share: Option<u64>,
) -> Result<(Option<GameAction>, Applied), String> {
    // Every arm but `Amount` changes the event whenever it is chosen, and
    // prevents nothing (CR 615.1a).
    let changed = Applied { took_effect: true, prevented: 0 };
    match &chosen.def.rewrite {
        // CR 614.6 / 615.6 — the event does not happen. On damage the whole amount is
        // what CR 615.5's rider reads (Reverse Damage's gain), reported here because
        // only this arm knows the event was damage: a `Prevent` on a destruction is
        // regeneration and prevents no damage (CR 615.1). CR 615.12's first site: an
        // unpreventable event survives untouched and nothing is spent; `prevented_or_0`
        // is the shared consult, and the `Amount` arm below is the second site.
        Rewrite::Prevent => match &event {
            GameAction::DealDamage { amount, unpreventable, .. } => {
                if is_unpreventable(game, *unpreventable, subject) {
                    // Applied, prevented nothing, event untouched, nothing
                    // spent — and the caller queues the rider anyway.
                    Ok((Some(event), Applied::CHANGED_NOTHING))
                } else {
                    Ok((None, Applied { took_effect: true, prevented: *amount }))
                }
            }
            // Regeneration and CR 122.1c's shield counter: a `Prevent` on
            // anything but damage prevents no *damage* (CR 615.1 is about
            // damage), and CR 615.12 has nothing to say to it.
            _ => Ok((None, Applied { took_effect: true, prevented: 0 })),
        },

        // CR 614.1c/d — the event still happens; only *how* changes. Merged into the
        // proposal rather than substituted, so CR 616.1f's re-gather accumulates
        // ("enters tapped" plus "enters with two charge counters", in either order)
        // and CR 614.5's applied set is what makes the merge terminate. CR 101.2 at
        // the door: a "can't have counters put on it" refuses the counters (CR 614.17d).
        Rewrite::EnterWith(template) => match event {
            GameAction::EnterBattlefield { object, from, controller, mut mods, act } => {
                // CR 614.12: paid, the rest of the template does not apply, and
                // the effect applied and changed nothing (CR 614.5).
                if let Some(cost) = &template.unless_paid
                    && pays_as_object_enters(game, ctx, chosen, object, cost)?
                {
                    let event = GameAction::EnterBattlefield { object, from, controller, mods, act };
                    return Ok((Some(event), Applied::CHANGED_NOTHING));
                }
                let template = entry_counter_choices(game, ctx, chosen, object, controller, &mods, template)?;
                let extra = evaluate_enter_template(
                    game, &template, chosen, object, controller, &mods,
                )?;
                let extra = strip_prohibited_counters(game, object, controller, &mods, &extra, caused_by_replacement(game, chosen)?);
                mods.merge(&extra);
                Ok((Some(GameAction::EnterBattlefield { object, from, controller, mods, act }), changed))
            }
            other => Err(format!(
                "replacement {:?} modifies how a permanent enters but matched {:?}, \
                 which is not an entry. Its `EventPattern` and its `Rewrite` \
                 describe different events.",
                chosen.id, other
            )),
        },

        // CR 614.13 — choose, move, and count.
        Rewrite::EnterAfterMoving(aux) => match event {
            GameAction::EnterBattlefield { object, from, controller, mut mods, act } => {
                let extra = apply_auxiliary_move(game, ctx, chosen, aux, object)?;
                let extra = strip_prohibited_counters(game, object, controller, &mods, &extra, caused_by_replacement(game, chosen)?);
                mods.merge(&extra);
                Ok((Some(GameAction::EnterBattlefield { object, from, controller, mods, act }), changed))
            }
            other => Err(format!(
                "replacement {:?} moves other objects as a permanent enters (CR 614.13) \
                 but matched {:?}, which is not an entry. Its `EventPattern` and its \
                 `Rewrite` describe different events.",
                chosen.id, other
            )),
        },

        // CR 707.5 / 616.1c — choose the donor, capture it once, and carry the
        // values on the entry: the permanent enters as the copy, never as itself
        // first.
        Rewrite::EnterAsCopy(template) => match event {
            GameAction::EnterBattlefield { object, from, controller, mods, act } => {
                let Some(donor) = entry_copy_donor(game, ctx, chosen, &template.donor, controller)
                else {
                    // Declined, or nothing to copy (CR 101.3): the effect applied
                    // and changed nothing, which CR 614.5's applied set spends.
                    let event = GameAction::EnterBattlefield { object, from, controller, mods, act };
                    return Ok((Some(event), Applied::CHANGED_NOTHING));
                };
                let values = crate::engine::layers::copiable_values(game, donor).ok_or_else(|| {
                    format!("the donor {donor} of an entry copy has no object to capture")
                })?;
                // CR 306.5b is the copy's own ability now, gathered off its frame on
                // a later iteration (CR 707.2: its loyalty and its being a
                // planeswalker are the copy's).
                let mods = enter_as_copy(game, chosen, object, controller, mods, values, &template.except)?;
                Ok((Some(GameAction::EnterBattlefield { object, from, controller, mods, act }), changed))
            }
            other => Err(format!(
                "replacement {:?} makes a permanent enter as a copy but matched {:?}, \
                 which is not an entry. Its `EventPattern` and its `Rewrite` describe \
                 different events.",
                chosen.id, other
            )),
        },

        // CR 616.1b — the controller field of the proposal, and only that.
        Rewrite::EnterUnderControlOf(player_ref) => match event {
            GameAction::EnterBattlefield { object, from, mods, act, .. } => {
                let controller = entering_controller(game, ctx, chosen, object, player_ref)?;
                Ok((Some(GameAction::EnterBattlefield { object, from, controller, mods, act }), changed))
            }
            other => Err(format!(
                "replacement {:?} modifies under whose control a permanent enters but \
                 matched {:?}, which is not an entry. Its `EventPattern` and its \
                 `Rewrite` describe different events.",
                chosen.id, other
            )),
        },

        // CR 614.5's doublers and CR 615.10's partial prevention: the arm that reads
        // the amount the last application left, which is what makes CR 616.1's order
        // observable. CR 615.12's second site — both arms ask `is_unpreventable` the
        // same way (`replacement-architecture.md` §9, RD-4's "As landed").
        Rewrite::Amount(amount_rewrite) => match event {
            GameAction::DealDamage { source, source_lki, target, amount, is_combat, unpreventable } => {
                // CR 615.7's cap is the instance's count. `PreventRemaining`
                // on anything else, or a count on anything else, is a def
                // whose halves disagree — the same authoring error every
                // other arm reports.
                let arm = match (amount_rewrite, chosen.def.uses) {
                    (AmountRewrite::PreventRemaining, Uses::NextDamage(remaining)) => {
                        amount_rewrite.capped(share.unwrap_or(remaining))
                    }
                    (AmountRewrite::PreventRemaining, uses) => {
                        return Err(format!(
                            "replacement {:?} prevents \"the remaining\" damage but has \
                             {:?} rather than a `Uses::NextDamage` count to read the \
                             remaining from.",
                            chosen.id, uses
                        ))
                    }
                    (other, Uses::NextDamage(_)) => {
                        return Err(format!(
                            "replacement {:?} carries a `Uses::NextDamage` count but its \
                             rewrite is {:?}, which prevents no amount for the count to \
                             count down (CR 615.7 is about prevention shields).",
                            chosen.id, other
                        ))
                    }
                    // Refused here so `AmountRewrite::apply` never answers for it: the clamp is
                    // about a life total, and damage has none — Ali from Cairo watches the loss
                    // CR 120.3a contains inside the damage, the leg below.
                    (AmountRewrite::LifeFloor(_), _) => {
                        return Err(format!(
                            "replacement {:?} floors a life total but matched damage. \
                             CR 120.3a's contained loss is the event a floor is about, \
                             and the printed card says so: the effect \"does not prevent \
                             damage, it prevents the damage from turning into loss of \
                             life\".",
                            chosen.id
                        ))
                    }
                    (other, _) => *other,
                };
                // The consult is on the prevention arms only: Ghosts of the Innocent halves
                // Excruciator's unpreventable 7 to 3 and Gisela prevents none of it — why
                // `Halve` and `PreventHalf` are two arms (CR 615.12, §11 item 28).
                let (after, prevented) = if arm.prevents_damage() {
                    let prevented = if is_unpreventable(game, unpreventable, subject) {
                        0
                    } else {
                        arm.prevented(amount)
                    };
                    (amount - prevented, prevented)
                } else {
                    (arm.apply(amount), 0)
                };
                Ok((
                    Some(GameAction::DealDamage {
                        source,
                        source_lki,
                        target,
                        amount: after,
                        is_combat,
                        unpreventable,
                    }),
                    Applied { took_effect: after != amount, prevented },
                ))
            }

            // CR 119.3's gain and CR 120.3a's loss on the same arithmetic minus CR 615
            // (Rhox Faithmender, Bloodletter of Aclazotz, Ali from Cairo's clamp). A
            // prevention arm here is an authoring error: CR 615.1 is about damage.
            GameAction::GainLife { player, amount, source } => {
                let after = life_arithmetic(chosen, *amount_rewrite, amount, None)?;
                Ok((
                    Some(GameAction::GainLife { player, amount: after, source }),
                    Applied { took_effect: after != amount, prevented: 0 },
                ))
            }
            GameAction::LoseLife { player, amount, damage_source } => {
                // The clamp's board read: CR 614.1a lets Ali from Cairo modify the loss by
                // how much of it the total can take, a fact about the player now
                // (`codebase-state.md` item 53). A read, not a write.
                let life = game.get_player(player)?.life_total;
                let after = life_arithmetic(chosen, *amount_rewrite, amount, Some(life))?;
                Ok((
                    Some(GameAction::LoseLife { player, amount: after, damage_source }),
                    Applied { took_effect: after != amount, prevented: 0 },
                ))
            }

            // CR 614.16's token half (Parallel Lives, Anointed Procession, Doubling
            // Season). A multiplier repeats each def the kind matched **in place**
            // (`[A, B]` → `[A, A, B, B]`: "twice as many of each kind", Anointed
            // Procession's ruling), which keeps the creation's batch order and so its
            // CR 613.7 timestamps; an unmatched def is left alone. Every other arm is an
            // authoring error — a printed "plus" is `CreateTokens { mode: Append }`.
            GameAction::CreateTokens { defs, controller, attacking } => match amount_rewrite {
                AmountRewrite::Multiplier(n) => {
                    let n = usize::try_from(*n).map_err(|_| {
                        format!(
                            "replacement {:?} multiplies a token creation by {}, which no \
                             board can hold",
                            chosen.id, n
                        )
                    })?;
                    let kind = pattern_kind(&chosen.def.pattern);
                    let before = defs.len();
                    let defs: Vec<TokenDefinition> = defs
                        .into_iter()
                        .flat_map(|d| {
                            let times = if kind_matches(kind, &d) { n } else { 1 };
                            std::iter::repeat_n(d, times)
                        })
                        .collect();
                    let took_effect = defs.len() != before;
                    Ok((
                        Some(GameAction::CreateTokens { defs, controller, attacking }),
                        Applied { took_effect, prevented: 0 },
                    ))
                }
                other => Err(format!(
                    "replacement {:?} applies {:?} to a token creation; CR 614.16's token \
                     half is a multiplier, and the printed \"plus\" adds a named token, \
                     which is `GameActionTemplate::CreateTokens` and not arithmetic",
                    chosen.id, other
                )),
            },

            // CR 614.16's counter half — Doubling Season's second ability,
            // Hardened Scales' plus, Vorinclex's halving — over a count of
            // counters being put on a permanent or a player.
            GameAction::AddCounters { subject, counter, n, by } => {
                let after = counter_arithmetic(chosen, *amount_rewrite, n)?;
                Ok((
                    Some(GameAction::AddCounters { subject, counter, n: after, by }),
                    Applied { took_effect: after != n, prevented: 0 },
                ))
            }

            // CR 122.6's second door: the counters a permanent enters with are *put on*
            // it, so the arithmetic applies per matched kind in the entry's mods, with
            // the entry's controller as putter (CR 122.6a). A kind a halving takes to
            // zero leaves the mods — "enters with counters" is not "with zero counters".
            GameAction::EnterBattlefield { object, from, controller, mut mods, act } => {
                let EventPattern::AddCounters { counter: kind, by } = &chosen.def.pattern
                else {
                    return Err(format!(
                        "replacement {:?} changes an amount on an entry but its pattern is \
                         {:?}; only a `AddCounters` watches an entry's counters (CR 122.6)",
                        chosen.id, chosen.def.pattern
                    ));
                };
                let mut took_effect = false;
                let mut kept = Vec::with_capacity(mods.counters.len());
                for row in mods.counters.drain(..) {
                    let matched = kind.is_none_or(|c| c == row.counter)
                        && by
                            .as_ref()
                            .is_none_or(|set| set.contains(chosen.controller, row.putter(controller)));
                    let after =
                        if matched { counter_arithmetic(chosen, *amount_rewrite, row.n)? } else { row.n };
                    // CR 707.9e: a later copy takes back what this row would not
                    // hold without a copy's exception, scaled as the row is. The
                    // share becomes the row less the row without it, the same
                    // arithmetic on each; a row that was all share is no event
                    // without it, and nothing applies to nothing.
                    if matched
                        && let Some(share) = mods.copy.as_mut().and_then(|copy| {
                            copy.added.counters.iter_mut().find(|c| c.same_kind_and_putter(&row))
                        })
                    {
                        let without = row.n.saturating_sub(share.n);
                        let without_after =
                            if without > 0 { counter_arithmetic(chosen, *amount_rewrite, without)? } else { 0 };
                        share.n = after.saturating_sub(without_after);
                    }
                    took_effect |= after != row.n;
                    if after > 0 {
                        kept.push(EntryCounters { n: after, ..row });
                    }
                }
                mods.counters = kept;
                Ok((
                    Some(GameAction::EnterBattlefield { object, from, controller, mods, act }),
                    Applied { took_effect, prevented: 0 },
                ))
            }

            // CR 106.6a's mana multipliers (Mana Reflection, Nyxbloom Ancient): plain
            // entries scaled, each restricted atom repeated in place with its
            // restrictions (`ATOM-106.6a-001`). No card adds or halves mana by
            // replacement, so other arms are pairing errors.
            GameAction::ProduceMana { player, source, mana, special, tapped_for_mana, source_lki } => {
                match amount_rewrite {
                    AmountRewrite::Multiplier(n) => {
                        let times = usize::try_from(*n).map_err(|_| {
                            format!(
                                "replacement {:?} multiplies a mana production by {}, which no \
                                 pool can hold",
                                chosen.id, n
                            )
                        })?;
                        let scaled: Vec<(ManaType, u64)> =
                            mana.iter().map(|(t, a)| (*t, a.saturating_mul(*n))).collect();
                        let repeated: Vec<ManaAtom> = special
                            .iter()
                            .flat_map(|atom| std::iter::repeat_n(atom.clone(), times))
                            .collect();
                        let took_effect = scaled != mana || repeated.len() != special.len();
                        Ok((
                            Some(GameAction::ProduceMana {
                                player,
                                source,
                                mana: scaled,
                                special: repeated,
                                tapped_for_mana,
                                source_lki,
                            }),
                            Applied { took_effect, prevented: 0 },
                        ))
                    }
                    other => Err(format!(
                        "replacement {:?} applies {:?} to a mana production; CR 106.6a's \
                         increase is a multiplier, and the printed \"add an additional\" is \
                         CR 605.1b's triggered mana ability rather than a replacement",
                        chosen.id, other
                    )),
                }
            }

            // CR 701.22's count — Kenessos, Priest of Thassa's "scry that many cards plus
            // one instead", the one arithmetic "would scry" clause. The same
            // `counter_arithmetic` as the counter legs: a plain count, so the prevention
            // arms and the floor are pairing errors here too. A scry taken to 0 is not
            // dropped here: `never_happens` re-asks at the top of the next iteration.
            GameAction::Scry { player, n } => {
                let after = plain_arithmetic(chosen, *amount_rewrite, n)?;
                Ok((
                    Some(GameAction::Scry { player, n: after }),
                    Applied { took_effect: after != n, prevented: 0 },
                ))
            }

            // Pattern and rewrite describe different events — the same authoring error
            // every arm reports. `DrawCards` carries CR 121.2a's count for a rider to
            // read; `Rewrite::Amount`'s arithmetic is CR 615's and only about damage.
            other => Err(format!(
                "replacement {:?} changes an amount but matched {:?}, which has no `Rewrite::Amount` arm",
                chosen.id, other
            )),
        },

        // CR 614.9 — the same damage, somewhere else: `target` changes and nothing
        // else (Pariah's and Kor Chant's rulings). The re-check is here rather than
        // in `applies_to` because the difference is observable: a redirect whose
        // destination is gone is still gathered, offered and chosen, then does
        // nothing and is not spent (`ATOM-614.9-001`).
        Rewrite::Retarget(spec) => match event {
            GameAction::DealDamage { source, source_lki, target, amount, is_combat, unpreventable } => {
                // The two outcomes differ in one field and in what they claim:
                // a legal destination replaces `target` and took effect; an
                // illegal one is CR 614.9's "the effect does nothing", which
                // returns the event as proposed and spends nothing.
                let (target, outcome) = match retarget_destination(game, chosen, *spec, source, source_lki.as_ref())
                    .filter(|&to| redirection_is_legal(game, to, target))
                {
                    Some(to) => (to, Applied { took_effect: true, prevented: 0 }),
                    None => (target, Applied::CHANGED_NOTHING),
                };
                Ok((
                    Some(GameAction::DealDamage {
                        source,
                        source_lki,
                        target,
                        amount,
                        is_combat,
                        unpreventable,
                    }),
                    outcome,
                ))
            }
            // Its `EventPattern` and its `Rewrite` describe different events —
            // the same card-authoring error every other arm reports.
            other => Err(format!(
                "replacement {:?} redirects damage but matched {:?}, which is not damage",
                chosen.id, other
            )),
        },

        // Every leg is a pure function of the event and the applying instance
        // — see [`substitute`], which is where they live so that the fourth
        // suppression shape can call them without a board.
        Rewrite::Instead(template) => {
            substitute(chosen, template, event, subject).map(|a| (Some(a), changed))
        }
    }
}

/// A [`Rewrite::Amount`] over a count of counters — CR 614.16's counter half:
/// Doubling Season's multiplier, Hardened Scales' plus, Vorinclex's halving.
/// The prevention arms are CR 615's and about damage, and the clamp is about
/// a life total; both are the pairing error every other leg reports. A count
/// no `u32` can hold is refused rather than wrapped, `CreateTokens`' reason.
fn counter_arithmetic(
    chosen: &ReplacementInstance,
    arm: AmountRewrite,
    n: u32,
) -> Result<u32, String> {
    let after = plain_arithmetic(chosen, arm, n as u64)?;
    u32::try_from(after).map_err(|_| {
        format!(
            "replacement {:?} takes a counter count to {}, which no permanent or player can hold",
            chosen.id, after
        )
    })
}

/// [`Rewrite::Amount`]'s arithmetic over a **plain count** — a number with no
/// life total under it and nothing to prevent.
///
/// **Why this is a second function and not `counter_arithmetic` widened to
/// `u64`**: the ceiling is the two `u32` call sites —
/// `GameAction::AddCounters::n` and `EntryCounters::n`, because the counter
/// maps are `u32` — so a `u64` helper would hand each a number it still had
/// to narrow, with the same `try_from` and the same "which no permanent or
/// player can hold" message twice. A scry's N is CR 701.22a's `u64` and
/// narrows to nothing; routing it through the counter helper was a silent
/// wrap on a number a card could author, with a counter's error message.
///
/// The names stay two words apart on purpose: `count_arithmetic` beside
/// `counter_arithmetic` would be a coin flip at every call site.
///
/// **The refused arms are refused here, once.** A prevention arm (CR 615) is
/// about damage and a [`AmountRewrite::LifeFloor`] is about a life total; over
/// a plain count each is a def whose pattern and rewrite describe different
/// events, which is the same card-authoring error every other arm reports.
fn plain_arithmetic(
    chosen: &ReplacementInstance,
    arm: AmountRewrite,
    n: u64,
) -> Result<u64, String> {
    match arm {
        AmountRewrite::Multiplier(_) | AmountRewrite::Halve(_) | AmountRewrite::Plus(_) => {
            Ok(arm.apply(n))
        }
        other => Err(format!(
            "replacement {:?} applies {:?} to a plain count: counters being put on (CR 614.16), or cards scried (CR 701.22). That arithmetic is over a number, and a prevention (CR 615) or a life floor is about damage or a life total",
            chosen.id, other
        )),
    }
}

/// A [`Rewrite::Amount`] over a life event — CR 614.1a's arithmetic, with
/// CR 615's removed.
///
/// `life` is the affected player's life total, and `None` says the event is a
/// *gain*: the clamp has no meaning over one, because a gain cannot carry a
/// total downward past a floor.
///
/// **Two arms are refused rather than computed.** A prevention arm over a life
/// event is a def whose pattern and rewrite describe different events —
/// CR 615.1 is about damage and nothing else — and [`AmountRewrite::LifeFloor`]
/// over a gain is the same error from the other side. Both are card-authoring
/// mistakes, reported the way every other half-disagreeing `ReplacementDef` is.
fn life_arithmetic(
    chosen: &ReplacementInstance,
    arm: AmountRewrite,
    amount: u64,
    life: Option<i64>,
) -> Result<u64, String> {
    match (arm, life) {
        // "Damage that would reduce your life total to less than N reduces it
        // to N instead." The clamp is on the *loss*: how much of it the total
        // can take before reaching the floor, which is 0 from a total already
        // there. A floor never hands life back — see [`AmountRewrite::LifeFloor`].
        (AmountRewrite::LifeFloor(floor), Some(life)) => {
            Ok(amount.min(life.saturating_sub(floor).max(0) as u64))
        }
        (AmountRewrite::LifeFloor(_), None) => Err(format!(
            "replacement {:?} floors a life total but matched a life gain, which carries \
             no total downward. Its `EventPattern` and its `Rewrite` describe different \
             events.",
            chosen.id
        )),
        (other, _) if other.prevents_damage() => Err(format!(
            "replacement {:?} prevents damage but matched a life gain or loss. CR 615.1 is \
             about damage, and the loss CR 120.3a contains inside it is a different event: \
             an effect that modifies one is not a prevention effect.",
            chosen.id
        )),
        (other, _) => Ok(other.apply(amount)),
    }
}

/// The number a [`TemplateAmount`] stands for, against the event being replaced.
///
/// [`TemplateAmount::ReplacedAmount`] is CR 615.5's "that much" read one step
/// earlier than a rider reads it — off the event as it stands when the
/// substitution is applied, which is what Tainted Remedy's "loses that much
/// life" means after Alhammarret's Archive has doubled it.
fn template_amount(
    chosen: &ReplacementInstance,
    amount: TemplateAmount,
    event: &GameAction,
) -> Result<u64, String> {
    match amount {
        TemplateAmount::Fixed(n) => Ok(n),
        TemplateAmount::ReplacedAmount => event_amount(event).ok_or_else(|| {
            format!(
                "replacement {:?} substitutes an event sized by the replaced event's own \
                 amount (CR 615.5's \"that much\"), but {:?} carries none to read.",
                chosen.id, event
            )
        }),
    }
}

/// The substitute event a [`Rewrite::Instead`] produces — CR 614.1a's "instead".
///
/// **A pure function of the event, the applying instance and the subject, and
/// the signature is what says so.** `apply_rewrite` takes `&mut GameState`
/// because CR 614.13's entry arm needs it; this one is extracted because
/// [`ordering_cannot_change_outcome`]'s fourth shape rests on the purity, and
/// its debug check calls this against an event it must not mutate.
///
/// # How big this gets
///
/// **One arm per [`GameActionTemplate`] variant, and a nested match only
/// where a template reads the replaced event's *fields* or its subject**:
/// `ZoneChangeTo`, `DrawCards`, `CreateTokens` and `ProduceMana` read fields,
/// the other four only [`subject_of`]. So it grows with templates, not
/// templates × actions: eight on 2026-10-08, against 574 printed "would …
/// instead" clauses (§3.2c) that needed no new `Rewrite` arm. **Split it, one
/// `fn substitute_<name>` per template, when a third template needs a nested
/// match**; the arms share no state, so the split is mechanical.
///
/// The two things it reads off `chosen` are exactly the two
/// [`template_is_instance_invariant`] is about: CR 609.6's source for a
/// substituted life gain, and the controller for a draw handed to
/// [`PlayerRef::You`].
fn substitute(
    chosen: &ReplacementInstance,
    template: &GameActionTemplate,
    event: GameAction,
    subject: Option<ObjectOrPlayerId>,
) -> Result<GameAction, String> {
    match (template, event) {
        // CR 614.6: the modified event is the one that happens, and a new
        // destination leaves the act — the discard, the sacrifice — performed.
        (
            GameActionTemplate::ZoneChangeTo { to },
            GameAction::ZoneChange { object, from, act, .. },
        ) => Ok(GameAction::ZoneChange { object, from, to: *to, act }),

        // Containment Priest, Hallowed Moonlight: the entry is the zone change
        // (CR 614.1c), so a card's substitute is one move from where it is, with
        // the entry's act, and it never becomes a permanent. A token has no
        // `from` — created in the zone, entity pending (`create_tokens`) — so its
        // substitute is the creation itself, elsewhere: `CreateTokenIn`, the
        // Moonlight ruling's appearance.
        (
            GameActionTemplate::ZoneChangeTo { to },
            GameAction::EnterBattlefield { object, from, act, .. },
        ) => match (from, act) {
            (Some(from), Some(act)) => Ok(GameAction::ZoneChange { object, from, to: *to, act }),
            (None, _) => Ok(GameAction::CreateTokenIn { object, zone: *to }),
            (Some(_), None) => Err(format!(
                "replacement {:?} redirects an entry of {:?} from a zone, and the entry \
                 names no act: only a token's entry has none",
                chosen.id, object
            )),
        },

        (GameActionTemplate::RemoveCountersFromAffected { counter, n }, _) => {
            match subject_object(subject) {
                // The effect's controller removes them, as its CR 615.5
                // rider does: for a shield or stun counter's own effect (CR
                // 122.1c, 122.1d), the protected permanent's controller.
                Some(object) => Ok(GameAction::RemoveCounters {
                    subject: ObjectOrPlayerId::Object(object),
                    counter: *counter,
                    n: *n,
                    by: Some(chosen.controller),
                }),
                None => Err(format!(
                    "a `RemoveCountersFromAffected` rewrite on {:?} has no affected \
                     object to take counters from",
                    chosen.id
                )),
            }
        }

        // CR 614.1a's "instead … draw": always the **instruction** (CR 121.2a), so
        // Alms Collector sees what it watches. Three printed legs — a draw replaced,
        // an instruction shrunk, a scry retyped — are RE-2's decisions
        // (`replacement-architecture.md` §9).
        (GameActionTemplate::DrawCards { n, player }, event) => {
            let n = template_amount(chosen, *n, &event)?;
            match event {
                GameAction::DrawCard { player: affected }
                | GameAction::DrawCards { player: affected, .. }
                | GameAction::Scry { player: affected, .. } => Ok(GameAction::DrawCards {
                    player: draw_recipient(chosen, player.as_ref(), affected)?,
                    n,
                }),
                // A template that cannot be built from this event is a card-
                // authoring error rather than a rules corner: the pattern is
                // what decides which events reach the rewrite, so a mismatch
                // means the two halves of one `ReplacementDef` disagree.
                other => Err(format!(
                    "replacement {:?} rewrites to a draw but matched {:?}, which is neither \
                     a card draw nor a scry. Its `EventPattern` and its `Rewrite` describe \
                     different events.",
                    chosen.id, other
                )),
            }
        }

        // CR 614.16's kind-changing substitution: the defs the kind matched are
        // replaced (Divine Visitation) or joined (Chatterfang, Xorn) by `count` of
        // the template's; unmatched defs keep their order and the new ones come
        // last, so a creation's timestamps stay its own.
        (
            GameActionTemplate::CreateTokens { def, count, mode },
            GameAction::CreateTokens { defs, controller, attacking },
        ) => {
            let kind = pattern_kind(&chosen.def.pattern);
            let matched = defs.iter().filter(|d| kind_matches(kind, d)).count();
            let n = match count {
                TemplateAmount::Fixed(n) => *n,
                TemplateAmount::ReplacedAmount => matched as u64,
            };
            let n = usize::try_from(n).map_err(|_| {
                format!("replacement {:?} substitutes {} tokens, which no board can hold", chosen.id, n)
            })?;
            let out: Vec<TokenDefinition> = match (mode, count) {
                // Each matched def becomes one of the template's, in place, keeping how the
                // creating effect said it enters — Divine Visitation's ruling ("anything
                // else specified … such as tapped, attacking … still applies").
                (TokenSubstitution::Replace, TemplateAmount::ReplacedAmount) => defs
                    .into_iter()
                    .map(|d| {
                        if kind_matches(kind, &d) {
                            TokenDefinition { enters_tapped: d.enters_tapped, enters_attacking: d.enters_attacking, ..def.clone() }
                        } else {
                            d
                        }
                    })
                    .collect(),
                (TokenSubstitution::Replace, TemplateAmount::Fixed(_)) => defs
                    .into_iter()
                    .filter(|d| !kind_matches(kind, d))
                    .chain(std::iter::repeat_n(def.clone(), n))
                    .collect(),
                (TokenSubstitution::Append, _) => {
                    defs.into_iter().chain(std::iter::repeat_n(def.clone(), n)).collect()
                }
            };
            Ok(GameAction::CreateTokens { defs: out, controller, attacking })
        }

        // CR 614.1a's kind changes: a draw becomes a gain (Words of Worship), a gain
        // a loss (Tainted Remedy). The subject does not move, so neither carries a
        // `player`; an object subject is the authoring error. A substituted
        // loss is no damage's — calling it damage would hand it to Ali from Cairo's
        // clamp, which watches CR 120.3a's loss only — and keeps the replaced
        // event's cause, as every substitute does (CR 614.6).
        (GameActionTemplate::GainLife { amount }, event) => match subject_of(&event) {
            Some(ObjectOrPlayerId::Player(player)) => Ok(GameAction::GainLife {
                    player,
                    amount: template_amount(chosen, *amount, &event)?,
                    // CR 609.6: the replacement effect's own source is the
                    // source of what it substitutes.
                    source: chosen.source,
                }),
            Some(ObjectOrPlayerId::Object(_)) | None => Err(format!(
                "replacement {:?} rewrites to a life gain but matched {:?}, whose subject \
                 is not a player. Its `EventPattern` and its `Rewrite` \
                 describe different events.",
                chosen.id, event
            )),
        },
        (GameActionTemplate::LoseLife { amount }, event) => match subject_of(&event) {
            Some(ObjectOrPlayerId::Player(player)) => Ok(GameAction::LoseLife {
                    player,
                    amount: template_amount(chosen, *amount, &event)?,
                    damage_source: None,
                }),
            Some(ObjectOrPlayerId::Object(_)) | None => Err(format!(
                "replacement {:?} rewrites to a life loss but matched {:?}, whose subject \
                 is not a player. Its `EventPattern` and its `Rewrite` \
                 describe different events.",
                chosen.id, event
            )),
        },

        // CR 106.12b's "of a specific type" (Deep Water, Contamination).
        // `ReplacedAmount` retypes each unit in place, restrictions kept (CR 106.6,
        // Deep Water's ruling); `Fixed(n)` carries what the old units carried,
        // defined only when they agree, as every printed one does, so a mixed
        // production is refused (the `Half-Bound Grove` fixture reaches it).
        (
            GameActionTemplate::ProduceMana { mana_type, amount },
            GameAction::ProduceMana { player, source, mana, special, tapped_for_mana, source_lki },
        ) => {
            let plain: u64 = mana.iter().map(|(_, n)| n).sum();
            let (mana, special) = match amount {
                TemplateAmount::ReplacedAmount => (
                    if plain > 0 { vec![(*mana_type, plain)] } else { Vec::new() },
                    special
                        .into_iter()
                        .map(|atom| ManaAtom { mana_type: *mana_type, ..atom })
                        .collect(),
                ),
                TemplateAmount::Fixed(n) => {
                    let count = usize::try_from(*n).map_err(|_| {
                        format!(
                            "replacement {:?} sets a mana production to {} units, which no \
                             pool can hold",
                            chosen.id, n
                        )
                    })?;
                    let all_free = special.is_empty();
                    let all_restricted_alike = plain == 0
                        && special.windows(2).all(|pair| pair[0] == pair[1]);
                    if all_free {
                        (vec![(*mana_type, *n)], Vec::new())
                    } else if all_restricted_alike {
                        let unit = ManaAtom { mana_type: *mana_type, ..special[0].clone() };
                        (Vec::new(), std::iter::repeat_n(unit, count).collect())
                    } else {
                        return Err(format!(
                            "replacement {:?} sets a mana production to {} {:?}, but the \
                             production's units disagree about their restrictions (free \
                             beside restricted, or two restrictions), and no rule says \
                             which the new mana carries (CR 106.6a is about an ability's \
                             restrictions applying to all of its mana). No printed mana \
                             ability produces such a mix; the first that does brings the \
                             ruling that decides this.",
                            chosen.id, n, mana_type
                        ));
                    }
                }
            };
            Ok(GameAction::ProduceMana { player, source, mana, special, tapped_for_mana, source_lki })
        }

        // CR 614.1a from a draw to the game's end (Laboratory Maniac). The affected
        // player wins: nothing printed hands a substituted win elsewhere, so there
        // is no `player` field until a card prints one.
        (GameActionTemplate::PlayerWins, event) => match subject_of(&event) {
            Some(ObjectOrPlayerId::Player(player)) => Ok(GameAction::PlayerWins { player }),
            Some(ObjectOrPlayerId::Object(_)) | None => Err(format!(
                "replacement {:?} rewrites to a win but matched {:?}, whose subject is \
                 not a player. Its `EventPattern` and its `Rewrite` describe \
                 different events.",
                chosen.id, event
            )),
        },

        // Its `EventPattern` and its `Rewrite` describe different events —
        // the same card-authoring error every other arm reports.
        (GameActionTemplate::CreateTokens { .. }, other) => Err(format!(
            "replacement {:?} substitutes a token creation but matched {:?}, which is not one",
            chosen.id, other
        )),
        (GameActionTemplate::ZoneChangeTo { .. }, other) => Err(format!(
            "replacement {:?} rewrites to a zone change but matched {:?}, which is \
             neither one nor an entry. Its `EventPattern` and its `Rewrite` describe \
             different events.",
            chosen.id, other
        )),
        (GameActionTemplate::ProduceMana { .. }, other) => Err(format!(
            "replacement {:?} retypes a mana production but matched {:?}, which is not \
             one. Its `EventPattern` and its `Rewrite` describe different events.",
            chosen.id, other
        )),
    }
}

/// Who a [`GameActionTemplate::DrawCards`] substitution hands the draw to.
///
/// `None` is the affected player — Thought Reflection and Teferi's Ageless
/// Insight both leave the draw where it was — and [`PlayerRef::You`] is the
/// effect's controller, which is Notion Thief's whole point.
///
/// **`Owner` and `Opponent` are refused rather than guessed.** A draw's subject
/// is a player, so there is no object for `Owner` to be the owner of; and
/// `Opponent` would need a prompt to pick one of several, which CR 616.1 has
/// nowhere to hang — the choice that rule defines is *which effect applies*,
/// not where an applied effect's draw lands. Nothing prints either one, each is
/// one printed card away from an arm, and an arm the pipeline cannot apply is
/// worse than a missing one.
fn draw_recipient(
    chosen: &ReplacementInstance,
    player: Option<&PlayerRef>,
    affected: PlayerId,
) -> Result<PlayerId, String> {
    match player {
        None => Ok(affected),
        Some(PlayerRef::You) => Ok(chosen.controller),
        Some(PlayerRef::Player(pid)) => Ok(*pid),
        Some(other) => Err(format!(
            "replacement {:?} substitutes a draw for {:?}, which names no player a draw \
             event has: a draw's subject is a player, not an object.",
            chosen.id, other
        )),
    }
}

/// Where a [`RetargetSpec`] sends the damage, before CR 614.9 is asked whether
/// that is still a legal place for it.
///
/// `None` is "there is nothing there to name" — an Aura attached to nothing,
/// or a damage source with neither controller nor owner — and the caller
/// treats it exactly as an illegal destination does, because CR 614.9's answer
/// to both is "the effect does nothing".
fn retarget_destination(
    game: &GameState,
    chosen: &ReplacementInstance,
    spec: RetargetSpec,
    damage_source: ObjectId,
    damage_source_lki: Option<&crate::types::triggers::Lki>,
) -> Option<ObjectOrPlayerId> {
    match spec {
        RetargetSpec::ToEffectSource => Some(ObjectOrPlayerId::Object(chosen.source)),
        // CR 303.4m, read now rather than captured — the same `attached_to`
        // read `ObjectSet::Host` makes, because an Aura registered its effect
        // before it was attached to anything.
        RetargetSpec::ToHost => crate::oracle::board::host_of(game, chosen.source)
            .map(ObjectOrPlayerId::Object),
        // CR 109.5 asked of the *damage's* source, wherever it is: a spell on
        // the stack has no battlefield entry, so this falls through to its
        // owner, which is its controller for every card cast from its owner's
        // own hand. A source that left before dealing it is asked as it last
        // existed (CR 608.2h).
        RetargetSpec::ToDamageSourceController => {
            ObjectInformation::of(damage_source, damage_source_lki).controller(game).map(ObjectOrPlayerId::Player)
        }
    }
}

/// CR 614.9's re-check, asked at the moment the rewrite is applied.
///
/// > If one of those permanents is no longer on the battlefield when the damage
/// > would be redirected, or is no longer a battle, creature, or planeswalker
/// > when the damage would be redirected, the effect does nothing. If damage
/// > would be redirected to or from a player who has left the game, the effect
/// > does nothing.
///
/// Both ends, because the rule names both: `to` is where the rewrite would send
/// the damage and `from` is where the proposal has it now.
///
/// **An existence-and-type check, not `validate_selection`.** Divine
/// Deflection's ruling draws the same line from the rider's side — *"whether
/// the targeted permanent or player is still a legal target is not checked"* —
/// and a legality re-check here would get shroud and protection wrong: a
/// redirect is not targeting (CR 115.1), so a hexproof creature is a perfectly
/// good destination.
fn redirection_is_legal(game: &GameState, to: ObjectOrPlayerId, from: ObjectOrPlayerId) -> bool {
    let destination_ok = match to {
        ObjectOrPlayerId::Player(pid) => game.in_game(pid),
        ObjectOrPlayerId::Object(id) => {
            game.battlefield.contains_key(&id) && {
                let types = get_effective_types(game, id);
                types.contains(&CardType::Creature)
                    || types.contains(&CardType::Planeswalker)
                    || types.contains(&CardType::Battle)
            }
        }
    };
    let origin_ok = match from {
        ObjectOrPlayerId::Player(pid) => game.in_game(pid),
        ObjectOrPlayerId::Object(_) => true,
    };
    destination_ok && origin_ok
}

/// The choices an entry's counters rows can carry (CR 122.6a), made as the
/// effect applies: which opponent puts a row's counters, where the effect
/// names "an opponent" and there is more than one (asked of the effect's
/// controller), and whether a putter who may decline puts them (asked of
/// that putter, once the count is known). Tribute has both (CR 702.104a);
/// any effect may write either. A row naming no putter needs no choice: its
/// counters are put on by the controller the permanent enters under, so
/// "enters under an opponent's control with two counters" is decided by the
/// control choice alone.
///
/// Returns the template with each such putter named and each declined row
/// gone. Nearly every entry's rows choose nothing, so it borrows the
/// template then, and only an entry that chooses pays for a copy.
///
/// The "may" of a whole effect is not asked here: [`sole_enters_with`].
fn entry_counter_choices<'t>(
    game: &GameState,
    ctx: &ActionContext,
    chosen: &ReplacementInstance,
    entering: ObjectId,
    controller: PlayerId,
    so_far: &EnterMods,
    template: &'t EnterModsTemplate,
) -> Result<std::borrow::Cow<'t, EnterModsTemplate>, String> {
    let chooses = |row: &EntryCountersTemplate| row.optional || matches!(row.by, Some(PlayerRef::Opponent));
    if !template.counters.iter().any(chooses) {
        return Ok(std::borrow::Cow::Borrowed(template));
    }
    let mut out = EnterModsTemplate { counters: Vec::with_capacity(template.counters.len()), ..template.clone() };
    for row in &template.counters {
        let mut row = row.clone();
        if let Some(PlayerRef::Opponent) = row.by {
            let putter = named_for_an_entry(game, chosen, entering, &PlayerRef::Opponent, "as the player putting counters on", |opponents| {
                Ok(ask_choose_player_as_object_enters(ctx.dp, game, chosen.controller, entering, chosen.source, ChosenPlayerRole::MayPutCountersOnEnteringObject, opponents))
            })?;
            row.by = Some(PlayerRef::Player(putter));
        }
        if row.optional {
            let alone = EnterModsTemplate { counters: vec![row.clone()], status: None, edits: Vec::new(), unless_paid: None };
            let offered = evaluate_enter_template(game, &alone, chosen, entering, controller, so_far)?;
            let Some(put) = offered.counters.first() else { continue };
            let enters_with = EntersWith::Counters { counter_type: put.counter, how_many: put.n };
            let question = Question::HaveObjectEnterWith { entering_object: entering, replacement_effect_source: chosen.source, enters_with };
            if !ask_yes_or_no(question, ctx.dp, game, put.putter(controller), entering) {
                continue;
            }
        }
        out.counters.push(row);
    }
    Ok(std::borrow::Cow::Owned(out))
}

/// CR 614.12's "as this enters, you may pay [cost]", asked of the effect's
/// controller as it applies: offered only when the cost is payable beside
/// every cost this event's entries chose already (CR 614.12b), and decided,
/// once taken, with the entry's other events right before it enters, as the
/// loss of life CR 119.4 says paying life is. Life is the payment built here
/// (CR 119.4: no more than the player's life in all; CR 119.8: not while a
/// "can't" stops them losing it), and any other cost is refused.
fn pays_as_object_enters(
    game: &mut GameState,
    ctx: &ActionContext,
    chosen: &ReplacementInstance,
    entering: ObjectId,
    cost: &Cost,
) -> Result<bool, String> {
    let payer = chosen.controller;
    let Cost::PayLife(life) = cost else {
        return Err(format!(
            "an entry replacement on {} asks {cost:?} as the permanent enters, and only paying life \
             has a payment here (CR 614.12b's combined payability is built for life)",
            chosen.source
        ));
    };
    let cause = EventCause::Cost { player: payer, paying_for: chosen.source };
    let payment = GameAction::LoseLife { player: payer, amount: *life, damage_source: None };
    let chosen_already: u64 = game
        .entry_selection
        .costs_chosen
        .iter()
        .filter(|chosen| chosen.payer == payer)
        .map(|chosen| match chosen.cost {
            Cost::PayLife(n) => n,
            _ => 0,
        })
        .sum();
    let life_total = game.get_player(payer)?.life_total;
    let payable = life_total >= (chosen_already + life) as i64
        && !is_prohibited(game, &Query::EventHappens { action: &payment, cause, lookahead: None });
    let question = Question::PayCostAsObjectEnters { entering_object: entering, replacement_effect_source: chosen.source, cost: cost.clone() };
    if !payable || !ask_yes_or_no(question, ctx.dp, game, payer, entering) {
        return Ok(false);
    }
    game.entry_selection.costs_chosen.push(crate::state::replacement_effects::EntryCostChosen { entering, payer, cost: cost.clone() });
    game.decide_just_before_entry(vec![payment], &ctx.caused_by(cause))?;
    Ok(true)
}

/// The entering permanent and the one thing an optional "enters with" would
/// add to it: for "you may have this creature enter with a +1/+1 counter on
/// it", the creature and the counter (CR 614.1c).
///
/// `None` for an effect that adds more than one thing, changes what the
/// permanent is, or has a part that asks a question itself; its "may" is
/// then asked without saying what the permanent would enter with.
fn sole_enters_with(
    game: &GameState,
    chosen: &ReplacementInstance,
    group: &[BatchMember],
    applicable: &[usize],
) -> Result<Option<(ObjectId, EntersWith)>, String> {
    let (Rewrite::EnterWith(template), [only_member]) = (&chosen.def.rewrite, applicable) else {
        return Ok(None);
    };
    let Some(GameAction::EnterBattlefield { object, controller, mods, .. }) = group.get(*only_member).and_then(|member| member.event.as_ref()) else {
        return Ok(None);
    };
    if !template.edits.is_empty()
        || template.unless_paid.is_some()
        || template.counters.iter().any(|row| row.optional || matches!(row.by, Some(PlayerRef::Opponent)))
    {
        return Ok(None);
    }
    let would_enter_with = evaluate_enter_template(game, template, chosen, *object, *controller, mods)?;
    let enters_with = match (would_enter_with.status, would_enter_with.counters.as_slice()) {
        (Some(TapStatus::Tapped), []) => EntersWith::Tapped,
        (None, [put]) => EntersWith::Counters { counter_type: put.counter, how_many: put.n },
        _ => return Ok(None),
    };
    Ok(Some((*object, enters_with)))
}

/// Who `Rewrite::EnterUnderControlOf(player_ref)` puts the permanent under,
/// relative to the effect's controller.
///
/// `Opponent` with several opponents is a choice the effect's controller makes
/// — Xantcha's "an opponent of your choice" — and CR 614.12a says it is made
/// before the permanent enters, which this is.
fn entering_controller(
    game: &GameState,
    ctx: &ActionContext,
    chosen: &ReplacementInstance,
    object: ObjectId,
    player_ref: &PlayerRef,
) -> Result<PlayerId, String> {
    named_for_an_entry(game, chosen, object, player_ref, "as the controller of", |opponents| {
        Ok(ask_choose_player_as_object_enters(ctx.dp, game, chosen.controller, object, chosen.source, ChosenPlayerRole::ControlsEnteringObject, opponents))
    })
}

/// The object whose copiable values an entry copy captures, or `None` when
/// there is none: a declined "you may", or nothing the effect could copy
/// (CR 101.3).
///
/// A chosen donor is CR 707.6's "as [this] enters" choice, made by the entering
/// object's controller, which CR 616.1b has already settled. Its candidates are
/// on the battlefield in id order, and the entering object is not among
/// them, nor is anything entering beside it: each entry is decided against the
/// board as it stood (Clone's fifth ruling). CR 616.1's two-candidate rule is
/// about choosing *among* effects, so it has nothing to say here; one
/// candidate with a "you may" is still two outcomes.
fn entry_copy_donor(
    game: &GameState,
    ctx: &ActionContext,
    chosen: &ReplacementInstance,
    donor: &CopyDonor,
    controller: PlayerId,
) -> Option<ObjectId> {
    match donor {
        CopyDonor::ThisObject => Some(chosen.source),
        CopyDonor::Host => crate::oracle::board::host_of(game, chosen.source),
        CopyDonor::Chosen(selection) => {
            let candidates: Vec<ObjectId> =
                crate::oracle::legality::enumerate_legal_selections(game, selection, None, controller)
                    .into_iter()
                    .filter_map(|t| match t {
                        crate::types::ids::ObjectOrPlayerId::Object(id) => Some(id),
                        crate::types::ids::ObjectOrPlayerId::Player(_) => None,
                    })
                    .collect();
            match (candidates.as_slice(), chosen.def.optional) {
                ([], _) => None,
                (_, true) => ask_may_choose_object_to_copy(ctx.dp, game, controller, chosen.source, &candidates),
                (_, false) => Some(ask_choose_object_to_copy(ctx.dp, game, controller, chosen.source, &candidates)),
            }
        }
    }
}

/// CR 614.17d meets CR 122.6a: the counters `extra` would give an entering
/// permanent, minus every kind a "can't have counters put on it" refuses.
///
/// Asked as the event it is — `AddCounters`, since CR 122.6 says counters an
/// object "is given as it enters" are *put on* it — against the CR 614.12
/// frame of the object with `so_far` already applied, so "creatures you
/// control" reads the controller it would enter under and the types it would
/// have. Nothing is blocked and nothing is dropped: CR 101.2 refuses the
/// counters, and the entry goes on without them. That is Melira's ruling — a
/// creature you control that would enter with -1/-1 counters enters with none
/// — and Solemnity's.
///
/// `cause` is CR 101.2's — the effect that proposed them, the replacement's
/// own (`caused_by_replacement`), CR 306.5b's loyalty included, since that is the
/// permanent's own ability. The synthetic event's putter is CR 122.6a's
/// default, the controller the permanent enters under, which is what the
/// entry door reads too.
///
/// The status and the edits pass through untouched. No printed "can't"
/// refuses a status, and ATOM-614.17d-001's "creatures can't enter the
/// battlefield tapped" is a representative the corpus invented; it is claimed
/// for its counters half.
pub(super) fn strip_prohibited_counters(
    game: &GameState,
    object: ObjectId,
    controller: PlayerId,
    so_far: &EnterMods,
    extra: &EnterMods,
    cause: EventCause,
) -> EnterMods {
    if extra.counters.is_empty() {
        return extra.clone();
    }
    let frame = EntryFrame::for_entering(game, object, controller, so_far);
    let mut kept = EnterMods {
        status: extra.status,
        counters: Vec::with_capacity(extra.counters.len()),
        copy: extra.copy.clone(),
        edits: extra.edits.clone(),
        attached_to: extra.attached_to,
        attacking: extra.attacking.clone(),
    };
    for row in &extra.counters {
        let action = GameAction::AddCounters {
            subject: ObjectOrPlayerId::Object(object),
            counter: row.counter,
            n: row.n,
            by: row.putter(controller),
        };
        let refused = is_prohibited(
            game,
            &Query::EventHappens { action: &action, cause, lookahead: Some(&frame) },
        );
        if !refused {
            kept.counters.push(*row);
        }
    }
    kept
}

/// Turn an [`EnterModsTemplate`] into the [`EnterMods`] the event carries, by
/// evaluating each amount at the moment the effect is applied.
///
/// **Which board an amount reads is the whole of §5b, and it falls out of
/// `frame_of` rather than being decided here.** The frame is built for the
/// *entering* permanent with the mods applied so far (CR 614.12 clause 1), and
/// `frame_of(source)` answers only when the source *is* that permanent — so an
/// entering creature's own "with a counter for each ..." reads its hypothetical
/// self, and Master Biomancer, a permanent already on the battlefield, is read
/// off the real board. Elvish Archdruid entering under Biomancer therefore gets
/// **2** counters and not 3: Archdruid's own anthem is in Archdruid's frame and
/// in nothing else's.
///
/// A negative power is CR 122.6a's nothing rather than an error — no counters
/// are put on — matching `add_counters`' `u32`.
pub(super) fn evaluate_enter_template(
    game: &GameState,
    template: &EnterModsTemplate,
    chosen: &ReplacementInstance,
    entering: ObjectId,
    controller: PlayerId,
    so_far: &EnterMods,
) -> Result<EnterMods, String> {
    let source = chosen.source;
    if let Some(edit) = template.edits.iter().find(|edit| !edit.has_entry_placement()) {
        return Err(format!(
            "an entry replacement on {} makes {:?} as the permanent enters, and that edit has no \
             entry placement yet (`replacement-architecture.md` §3.5): it lands with the first \
             card that enters with it",
            source, edit
        ));
    }
    let edits = (!template.edits.is_empty()).then(|| template.edits.iter().cloned().collect());
    let mut out = EnterMods { status: template.status, edits, ..EnterMods::NONE };
    if template.counters.is_empty() {
        return Ok(out);
    }
    let frame = EntryFrame::for_entering(game, entering, controller, so_far);
    for row in &template.counters {
        let n = match &row.amount {
            AmountExpr::Fixed(n) => *n as i64,
            // CR 107.3m: the X chosen for the spell becoming the entering
            // object as it resolves. Any other entry reads 0, as the
            // permanent's own X is (107.3m's last clause).
            AmountExpr::X => game
                .resolving
                .as_ref()
                .filter(|resolving| resolving.id == entering)
                .and_then(|resolving| resolving.x_value)
                .unwrap_or(0) as i64,
            AmountExpr::ThisObjectsPower => match frame.frame_of(source) {
                Some(chars) => chars.power.unwrap_or(0) as i64,
                None => get_effective_power(game, source).unwrap_or(0) as i64,
            },
            other => {
                return Err(format!(
                    "an entry replacement on {} gives counters with amount {:?}, which \
                     `evaluate_enter_template` cannot read. CR 614.12 asks this question \
                     of a permanent that does not exist yet, so an amount here has to \
                     name a constant, the effect's own source, or the X of the spell \
                     becoming the permanent (CR 107.3m).",
                    source, other
                ))
            }
        };
        // CR 122.6a — the effect "may specify which player puts those
        // counters on it"; `None` stays the rule's default and is resolved
        // against the entry's controller where it is read, never here.
        let by = match &row.by {
            None => None,
            Some(player_ref) => Some(player_putting_counters(game, chosen, entering, player_ref)?),
        };
        if n > 0 {
            out.counters.push(EntryCounters { counter: row.counter, n: n as u32, by });
        }
    }
    Ok(out)
}

/// The player who puts an entering object's counters on it, where the effect
/// names one (CR 122.6a), resolved against the effect applying it.
///
/// "An opponent" names the one opponent there is. Among several it is
/// tribute's choice (CR 702.104a), which the entry makes as the effect
/// applies (`entry_counter_choices`) and names as a `PlayerRef::Player`; a
/// read that cannot ask, the CR 616.1b look-ahead, gets an `Err` and reads no
/// putter.
fn player_putting_counters(
    game: &GameState,
    chosen: &ReplacementInstance,
    entering: ObjectId,
    player_ref: &PlayerRef,
) -> Result<PlayerId, String> {
    named_for_an_entry(game, chosen, entering, player_ref, "as the player putting counters on", |opponents| match opponents {
        [only] => Ok(*only),
        several => Err(format!(
            "replacement {:?} names \"an opponent\" as the player putting counters on {}, and player {} has {} opponents in the game; name one as `PlayerRef::Player`",
            chosen.id,
            entering,
            chosen.controller,
            several.len()
        )),
    })
}

/// The player `player_ref` names for an entering object, relative to the
/// effect's controller: the controller it enters under, or the player putting
/// its counters on (CR 122.6a). The two differ only at an `Opponent` among
/// several, which `among_opponents` answers. Players who have lost are not
/// opponents (CR 800.4a), so a three-player game down to two names one.
fn named_for_an_entry(
    game: &GameState,
    chosen: &ReplacementInstance,
    entering: ObjectId,
    player_ref: &PlayerRef,
    role: &str,
    among_opponents: impl FnOnce(&[PlayerId]) -> Result<PlayerId, String>,
) -> Result<PlayerId, String> {
    let you = chosen.controller;
    Ok(match player_ref {
        PlayerRef::You => you,
        PlayerRef::Player(pid) => *pid,
        PlayerRef::ActivePlayer => game.active_player,
        PlayerRef::Owner => game
            .objects
            .get(&entering)
            .map(|obj| obj.owner)
            .ok_or_else(|| format!("entering object {} is not in the object store", entering))?,
        PlayerRef::Opponent => match game.opponents_of(you).as_slice() {
            [] => {
                return Err(format!(
                    "replacement {:?} names \"an opponent\" {role} {entering}, and player {you} has no opponent left in the game",
                    chosen.id
                ))
            }
            opponents => among_opponents(opponents)?,
        },
        PlayerRef::DefendingPlayer(_) | PlayerRef::AnyDefendingPlayer => {
            return Err(format!(
                "replacement {:?} names \"defending player\" {role} {entering}, which an entering object's replacement has no attacking creature to name",
                chosen.id
            ))
        }
        PlayerRef::NamedBy(_) | PlayerRef::ControllerOf(_) | PlayerRef::AnyPlayer | PlayerRef::Named(_) => {
            return Err(format!(
                "replacement {:?} names {player_ref:?} {role} {entering}, which only a resolving instruction reads",
                chosen.id
            ))
        }
    })
}

/// CR 614.13's application: choose a number of objects, decide their moves,
/// and report what the entering permanent gets for it.
///
/// The three things §9 said did not exist, in order.
///
/// 1. **The prompt.** Candidates are filtered by CR 614.13a/b
///    (`GameState::entry_selection`) and by CR 101.2 before they are offered,
///    which is the resolution-time choice's axis-1 shape: a Sigarda that makes a
///    creature unsacrificeable removes it from the list rather than letting it
///    be chosen and then refusing the move — the count would be wrong either
///    way, and only one of them is a *choice* the player was allowed to make.
/// 2. **The moves.** Proposed, never written: `decide_just_before_entry` puts
///    them through the whole CR 614 pipeline with fresh applied sets
///    (CR 614.5), so a finality counter still exiles a devoured creature and
///    Kalitas still gets its Zombie. They are decided now and performed right
///    before the entry, with every other entry's of the batch.
/// 3. **The count.** What will be performed, not what was picked. A move a
///    replacement dropped entirely never happens (CR 614.6), so it is not a
///    creature that was sacrificed; a move some effect redirected still is one.
///
/// CR 614.13b is recorded **before** the moves are decided, and the decided
/// moves wait on `GameState::entry_selection`, so the state a fork would need
/// at the next prompt is already in `GameState` (`codebase-state.md` item 40).
fn apply_auxiliary_move(
    game: &mut GameState,
    ctx: &ActionContext,
    chosen: &ReplacementInstance,
    aux: &AuxiliaryMove,
    entering: ObjectId,
) -> Result<EnterMods, String> {
    // "You" for CR 614.13a's choice. For devour and Sutured Ghoul the effect is
    // the entering permanent's own, printed or granted, so this is the
    // controller it will enter under (CR 110.2b, off the proposal); for a
    // filter-scoped effect it is the other permanent's controller, which is
    // what the card's "you" means.
    let you = chosen.controller;
    // The moves are caused by the replacement effect (CR 614.13), never by
    // whatever caused the entry. Devour sacrifices under the entering
    // creature's own ability, which the player making the sacrifices controls,
    // even when an opponent's spell put the creature onto the battlefield. So
    // Sigarda's "spells and abilities your opponents control" never stops them.
    let cause = caused_by_replacement(game, chosen)?;

    let candidates = auxiliary_candidates(game, aux, you, cause)?;
    if candidates.is_empty() {
        return Ok(EnterMods::NONE);
    }
    let max = aux
        .up_to
        .map(|n| n as usize)
        .unwrap_or(candidates.len())
        .min(candidates.len());
    if max == 0 {
        return Ok(EnterMods::NONE);
    }

    let picked = ask_choose_other_objects_to_move_as_object_enters(
        ctx.dp, game, you, entering, chosen.source, aux.to, &candidates, max,
    );
    if picked.is_empty() {
        return Ok(EnterMods::NONE);
    }
    game.entry_selection.chosen.extend(picked.iter().copied());

    let moves: Vec<GameAction> = picked
        .iter()
        .map(|&id| GameAction::ZoneChange {
            object: id,
            from: aux.from,
            to: aux.to,
            act: aux.act,
        })
        .collect();
    let moved = game.decide_just_before_entry(moves, &ctx.caused_by(cause))?;

    Ok(match aux.per_chosen {
        Some((counter, per)) if moved > 0 => EnterMods::with_counters(counter, moved * per.each(moved)),
        _ => EnterMods::NONE,
    })
}

/// Every object CR 614.13a lets this effect choose.
///
/// **Candidate scoping differs by zone, and the asymmetry is the CR's.** A
/// player zone *is* the scope — "creature cards from **your** graveyard" is the
/// chooser's own graveyard, in its own order — while the battlefield is one
/// shared zone where control and ownership diverge, so "creatures you control"
/// has to be a `ByController(You)` leaf on the effect's own filter. Both walk
/// an ordered collection, because a candidate list reaches a `DecisionProvider`
/// by index.
///
/// A zone with no card asking for it is an error rather than an empty list: an
/// arm the pipeline cannot apply is worse than a missing one, and a silently
/// empty candidate set is a devour that never devours.
fn auxiliary_candidates(
    game: &GameState,
    aux: &AuxiliaryMove,
    you: PlayerId,
    cause: EventCause,
) -> Result<Vec<ObjectId>, String> {
    let ids = auxiliary_zone(game, aux, you)?;
    Ok(ids.into_iter().filter(|&id| not_auxiliary(game, aux, you, cause, id).is_none()).collect())
}

/// The objects in the zone `aux` chooses from, in its order.
pub(crate) fn auxiliary_zone(game: &GameState, aux: &AuxiliaryMove, you: PlayerId) -> Result<Vec<ObjectId>, String> {
    match aux.from {
        Zone::Battlefield => Ok(game.battlefield_ids()),
        Zone::Graveyard => Ok(game.players[you].graveyard.clone()),
        other => Err(format!(
            "CR 614.13 auxiliary move reads {:?}, which has no candidate enumeration. \
             The battlefield and a player's graveyard are the two the printed cards \
             use; a third needs its ordering and its ownership scope stated.",
            other
        )),
    }
}

/// Why `id`, in `aux`'s zone, may not be chosen, if it may not. `cause` is the
/// move's: the replacement effect's own ([`caused_by_replacement`]).
pub(crate) fn not_auxiliary(
    game: &GameState,
    aux: &AuxiliaryMove,
    you: PlayerId,
    cause: EventCause,
    id: ObjectId,
) -> Option<NotAuxiliary> {
    // CR 614.13a/b, ahead of everything else: an excluded object is not
    // a candidate that fails a check, it is not a candidate.
    if game.entry_selection.entering.contains(&id) {
        return Some(NotAuxiliary::Entering);
    }
    if game.entry_selection.chosen.contains(&id) {
        return Some(NotAuxiliary::AlreadyChosen);
    }
    // The move is the effect's own (CR 614.13), so its "another" is other than
    // the effect's source.
    let chooses_it = match cause.resolution() {
        Some(stamp) => game.object_matches_filter_of_source(ObjectInformation::Current(id), &aux.filter, you, stamp.source),
        None => game.object_matches_filter_for_instance(id, &aux.filter, you, crate::engine::targeting::FilterIdentity::NONE),
    };
    if !chooses_it {
        return Some(NotAuxiliary::NotMatched);
    }
    // CR 101.2 on the move this choice would produce — the resolution-time choice's
    // axis-1 question.
    prohibition(
        game,
        &Query::EventHappens {
            action: &GameAction::ZoneChange { object: id, from: aux.from, to: aux.to, act: aux.act },
            cause,
            lookahead: None,
        },
    )
    .map(NotAuxiliary::Prohibited)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotAuxiliary {
    /// CR 614.13a: it is entering the battlefield in this event.
    Entering,
    /// CR 614.13b: an earlier entry in this event chose it already.
    AlreadyChosen,
    /// It is not what the effect chooses.
    NotMatched,
    /// CR 101.2: a "can't" forbids the move.
    Prohibited(Prohibition),
}
