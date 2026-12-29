use std::sync::Arc;

use crate::engine::audit::assert_shortcut_agrees;
use crate::engine::combat::keywords::lethal_damage_owed;
use crate::engine::keywords::{add_lifelink_gain, apply_deathtouch_flag, deals_damage_with_keyword};
use crate::engine::replacement::{AppliedReplacements, BatchMember, JustBeforeEntry, SubjectGroup};
use crate::engine::resolve::ResolutionContext;
use crate::events::cause::{EventCause, GameRule, SpecialAction, StateBasedAction, TurnBasedAction};
use crate::events::event::{AppliedReplacement, DepartedObject, EventId, GameEvent, UnattachRoute};
use crate::state::game_state::{GameResult, GameState, Phase, PhaseType, StepType};
use crate::objects::object::GameObject;
use crate::types::effects::{CounterKind, EntersAttacking, TokenDefinition};
use crate::types::ids::{ExtraTurnId, IdCollection, IdMap, IdSet, ObjectId, ObjectOrPlayerId, ObjectRef, PlayerId};
use crate::types::keywords::FlagKeyword;
use crate::types::mana::{ManaAtom, ManaType};
use crate::types::replacement::{EnterMods, EntersAttackingCandidates};
use crate::types::counted_enum;
use crate::types::triggers::Lki;
use crate::types::zones::Zone;
use crate::decision::ask::{ask_choose_what_entering_creature_attacks, ask_scry};
use crate::decision::provider::DecisionProvider;
use crate::state::layer_memo::GatedWalkInput;

/// Re-exported for every existing reader of `engine::actions::ZoneChangeAct`.
///
/// The definition lives in `types::zones`, alongside `Zone`, which
/// is the vocabulary it qualifies. The mover is `EventPattern::ZoneChange`:
/// a replacement effect watching "would be put into a graveyard from the
/// battlefield" has to name the act, `EventPattern` lives in `types`, and
/// `src/types/` has no `crate::engine` edge to spend.
pub use crate::types::zones::ZoneChangeAct;

/// How many batches may nest before the engine calls it a loop of its own
/// making — see `NestingGuards::batch_depth`.
///
/// **An engine invariant, not a rule.** With every nested batch carrying its
/// lineage, CR 614.5 bounds every replacement chain, so a chain deeper than
/// any legitimate one means a lineage was lost or a rider re-proposes its
/// own event. **Not CR 104.4b's detector**: a mandatory loop the rules allow
/// runs through triggers, and its detector is `backlog.md`'s loop entry.
/// `fuzz_games` prints the deepest nesting a run reached (`Max batch
/// depth`); the bound is that number with headroom — 7 across 1,600 games,
/// both pools at two seats and four, 2026-09-13.
const BATCH_NESTING_LIMIT: usize = 32;

/// Phase 1's answer: the members as decided, in batch order, and what phase
/// 2 needs besides them.
struct DecidedBatch {
    members: Vec<BatchMember>,
    /// The riders their replacements queued (CR 615.5).
    riders: Vec<crate::engine::replacement::Rider>,
    /// The batch id the members' before-entering events perform under, when
    /// an entry decided any.
    just_before_entry_window: Option<crate::events::event::BatchId>,
}

/// Who is asking for a mutation, and what caused it.
///
/// `execute_action` has no `DecisionProvider` of its own, and CR 616.1 needs
/// one: when two or more replacement effects want the same event, *the affected
/// object's controller* chooses which to apply — not the controller of the
/// effect. Rather than thread a bare `&dyn DecisionProvider`, this carries the
/// second thing the pipeline wants, so the plumbing is paid for once.
///
/// - `dp` answers the CR 616.1 ordering prompt.
/// - `cause` is what a "can't" and a replacement effect ask of the proposal
///   ("a spell or ability an opponent controls causes"), and what the
///   performer's records name (`replacement-architecture.md` §2b.3).
///
/// One constructor per kind of cause, so a proposal says what caused it where
/// it is made. An entry point that starts a rule's action — a turn's units, a
/// land play, the state-based check, combat damage, a cast, an activation —
/// builds its own for each action it takes and takes only the provider from
/// its caller, whose cause would be the wrong one.
pub struct ActionContext<'a> {
    pub dp: &'a dyn DecisionProvider,
    pub cause: EventCause,
}

impl<'a> ActionContext<'a> {
    /// A test or a tool moving objects directly (`EventCause::Harness`). Not
    /// compiled for the engine, so production cannot fall back to it; a
    /// harness binary, built without tests, writes the cause out where it
    /// needs one (`fuzz_games --tokens`).
    #[cfg(any(test, feature = "test-support"))]
    pub fn new(dp: &'a dyn DecisionProvider) -> Self {
        ActionContext { dp, cause: EventCause::Harness }
    }

    /// A mutation proposed by a resolving spell or ability, a rider or a mana
    /// ability: its effect (CR 609.1).
    pub fn resolving(dp: &'a dyn DecisionProvider, resolution: &ResolutionContext) -> Self {
        ActionContext { dp, cause: resolution.cause() }
    }

    /// A cost `player` pays for the spell or the ability's source `paying_for`
    /// (CR 601.2h, 602.2b).
    pub fn paying_cost(dp: &'a dyn DecisionProvider, player: PlayerId, paying_for: ObjectId) -> Self {
        ActionContext { dp, cause: EventCause::Cost { player, paying_for } }
    }

    /// `player` casting a spell (CR 601.2).
    pub fn casting(dp: &'a dyn DecisionProvider, player: PlayerId) -> Self {
        ActionContext { dp, cause: EventCause::Casting(player) }
    }

    /// `player` activating an ability (CR 602.2).
    pub fn activating(dp: &'a dyn DecisionProvider, player: PlayerId) -> Self {
        ActionContext { dp, cause: EventCause::Activating(player) }
    }

    /// `player` taking a special action (CR 116).
    pub fn special_action(dp: &'a dyn DecisionProvider, player: PlayerId, action: SpecialAction) -> Self {
        ActionContext { dp, cause: EventCause::SpecialAction { player, action } }
    }

    /// A turn-based action (CR 703.4).
    pub fn turn_based(dp: &'a dyn DecisionProvider, action: TurnBasedAction) -> Self {
        ActionContext { dp, cause: EventCause::TurnBasedAction(action) }
    }

    /// A state-based action (CR 704.5, 704.6).
    pub fn state_based(dp: &'a dyn DecisionProvider, action: StateBasedAction) -> Self {
        ActionContext { dp, cause: EventCause::StateBasedAction(action) }
    }

    /// A rule acting with no action taken.
    pub fn game_rule(dp: &'a dyn DecisionProvider, rule: GameRule) -> Self {
        ActionContext { dp, cause: EventCause::GameRule(rule) }
    }

    /// The same provider with another cause: a batch member whose cause is its
    /// own (CR 704.3's one event of several rules), or an effect a replacement
    /// generates while the event it replaces is decided (CR 614.13).
    pub(crate) fn caused_by(&self, cause: EventCause) -> ActionContext<'a> {
        ActionContext { dp: self.dp, cause }
    }
}

/// A game action that is *about to happen*.
///
/// The pre-mutation counterpart to `GameEvent`, which records what *did*
/// happen. The engine builds a `GameAction` and passes it through
/// `execute_action`; the CR 614 pipeline (`apply_replacements`, inside
/// `execute_actions`) sits between the proposal and the mutation, so a
/// proposal can be modified, replaced or dropped before it is carried out.
///
/// `PartialEq` because `ordering_cannot_change_outcome`'s fourth shape claims
/// two members would substitute the *same* event, and its debug check has to
/// be able to say so; two proposals are the same proposal when every field
/// agrees.
#[derive(Debug, Clone, PartialEq)]
pub enum GameAction {
    /// Deal damage from a source to a target.
    DealDamage {
        source: ObjectId,
        target: ObjectOrPlayerId,
        amount: u64,
        is_combat: bool,
        /// CR 615.12 — "the damage can't be prevented", as a fact about **this
        /// event** rather than about its source.
        ///
        /// The rule prints in three shapes and only this one is a property of
        /// the event: Pinpoint Avalanche's "the damage can't be prevented"
        /// says nothing about the next damage the same spell's controller
        /// deals. The other two — a resolution's "damage can't be prevented
        /// this turn" and a static ability's "damage can't be prevented" —
        /// are `Restriction::ApplyReplacement { kind: Prevention }`, asked at
        /// the same site this flag is (`replacement-architecture.md` §9, RD
        /// decision 6).
        ///
        /// It rides on the event and not on the source because it has to
        /// survive a redirect: CR 614.9 moves "the same damage", so
        /// `Rewrite::Retarget` copies this along with `is_combat`.
        unpreventable: bool,
        /// `source` as it last existed, when an effect has it deal damage
        /// after it left the zone the effect expected it in (CR 608.2h):
        /// what lifelink, deathtouch and a shield's source match read then
        /// (CR 702.15c, 702.2e, 609.7b), through
        /// `oracle::characteristics::damage_source_characteristics`, and
        /// which existence dealt it (CR 400.7), which a chosen source is
        /// matched against (CR 609.7a). `None` while it is there, and its
        /// current characteristics answer. A rewrite of "the same damage"
        /// keeps it.
        source_lki: Option<Lki>,
    },

    /// **The instruction to draw** (CR 121.2, 121.2a) — "draw N cards",
    /// including N = 1.
    ///
    /// > 121.2a An instruction to draw multiple cards can be modified by
    /// > replacement effects that refer to the number of cards drawn. This
    /// > modification occurs before considering any of the individual card
    /// > draws.
    ///
    /// **Every draw instruction proposes this, "draw a card" included**, and
    /// Alms Collector's ruling is why it has to: *"to determine whether a player
    /// is instructed to draw multiple once or instructed multiple times to draw
    /// one card, count how many times the word 'draw' is used."* One "draw" of
    /// two cards is one of these with `n = 2`; two "draw a card"s are two of
    /// these with `n = 1`. An engine that skipped the instruction level for
    /// `n = 1` would have no event to tell the two apart on.
    ///
    /// Performing it proposes `n` individual [`Self::DrawCard`]s **one at a
    /// time**, each completing before the next is proposed (CR 121.2, 121.6b),
    /// and each inheriting this event's CR 614.5 applied set: the draws are this
    /// event at finer grain rather than events it caused, which is §3.2d's
    /// lineage rule and the reason two Teferi's Ageless Insights draw four cards
    /// instead of hanging.
    ///
    /// `n = 0` is an instruction that draws nothing. It still reaches the
    /// pipeline: CR 614.7a's "never happens" is 120.8's and 119.10's, each
    /// printed about its own event, and CR 121.2 says only that the player
    /// performs that many individual draws.
    DrawCards {
        player: PlayerId,
        n: u64,
    },

    /// A single card draw (CR 121.1) — **the inner event**, and
    /// [`Self::DrawCards`]'s performer is its only producer. Which of its
    /// player's draws it is, is counted, not carried (`DrawFilter`).
    DrawCard {
        player: PlayerId,
    },

    /// A player gains life.
    GainLife {
        player: PlayerId,
        amount: u64,
        source: ObjectId,
    },

    /// A player loses life.
    ///
    /// **Including from damage.** CR 120.3a makes life loss one of damage's
    /// *results*, so `DealDamage`'s performer proposes one of these, contained
    /// in the damage's batch the way lifelink's gain is — which lets Bloodletter
    /// of Aclazotz double the loss while a shield that already applied to the
    /// damage does not apply again (§3.2d containment,
    /// `replacement-architecture.md` §9 RD decision 4).
    ///
    /// `damage_source` is the fact that decomposition would otherwise destroy:
    /// the source of the damage this loss is a result of (CR 120.3a), which
    /// `GameEvent::LifeChanged` keeps naming and Ali from Cairo's "damage that
    /// would reduce your life total" reads. Whether a loss is an effect's or a
    /// cost's is the proposal's cause (`ActionContext::cause`), not this.
    LoseLife {
        player: PlayerId,
        amount: u64,
        damage_source: Option<ObjectId>,
    },

    /// Move an object from one zone to another.
    ///
    /// `act` is set by the caller and is required — see [`ZoneChangeAct`].
    ZoneChange {
        object: ObjectId,
        from: Zone,
        to: Zone,
        act: ZoneChangeAct,
    },

    /// Untap a permanent.
    Untap {
        object: ObjectId,
    },

    /// Tap a permanent.
    Tap {
        object: ObjectId,
    },

    /// CR 509.1h's "an effect says that it becomes blocked": an unblocked
    /// attacking creature becomes a blocked one that no creature blocks. A
    /// replacement effect may watch it, as it may any event (CR 614.1), and
    /// none printed does, so it has no `EventPattern` arm.
    BecomeBlocked {
        attacker: ObjectId,
    },

    /// Attach an Aura, Equipment or Fortification to a permanent (CR 701.3a).
    ///
    /// A proposal because CR 603's "becomes attached" triggers read the
    /// performed stream, and because `GameState::attach` is the one writer
    /// of both sides of the link — a resolution that wrote it directly would
    /// be a second one. The performer writes through it and is loud when
    /// either end is off the battlefield; attaching to the host it is already
    /// on performs nothing (CR 701.3b). No `EventPattern` arm yet: no card
    /// replaces an attach, and an arm the pipeline cannot apply is worse than
    /// a missing one (`replacement-architecture.md` §3.2a).
    Attach {
        attachment: ObjectId,
        host: ObjectId,
    },

    /// Unattach an Aura, Equipment or Fortification from whatever it is
    /// attached to and leave it on the battlefield (CR 701.3d's first
    /// sentence) — CR 704.5n's and 704.5p's state-based action.
    ///
    /// A proposal because "becomes unattached" triggers read the performed
    /// stream (CR 603.10c), and because a state-based check decides it with
    /// the check's other members against one board (CR 704.3): a creature
    /// that animates an Equipment and dies in the same check leaves it
    /// attached to a creature, and only the board before the check says so.
    /// An attachment that is attached to nothing performs nothing (CR
    /// 603.2e), including one whose leaving earlier in the same event
    /// unattached it (CR 701.3d). No `EventPattern` arm, for
    /// [`Self::Attach`]'s reason.
    Unattach {
        attachment: ObjectId,
    },

    /// Put counters on a permanent, or give them to a player (CR 122.1).
    ///
    /// A proposal rather than a direct write because CR 614.16's counter
    /// doublers replace it, and because CR 122.1c/d's own replacement effects
    /// have to be able to *make* one: "instead remove a stun counter from it" is
    /// a proposed event, not bookkeeping.
    ///
    /// **Not the event for counters a permanent enters with.** CR 122.6 folds
    /// those into the entry, so they ride on `EnterBattlefield`'s `mods` and
    /// `EventPattern::AddCounters` watches the entry through a second door.
    ///
    /// `by` is the player putting them on (Vorinclex, Monstrous Raider's
    /// ruling "cares deeply about who is putting the counters on"), a `PlayerId`
    /// rather than an `Option` because every producer has one. A cost that puts
    /// counters is not an effect and must not be matched by CR 614.16's
    /// watchers; no cost produces this yet (`codebase-state.md`, "Found by RE-5").
    AddCounters {
        subject: ObjectOrPlayerId,
        counter: CounterKind,
        n: u32,
        by: PlayerId,
    },

    /// Take counters off a permanent, or away from a player (CR 122.1).
    ///
    /// The substituted event for CR 122.1c's shield counter and CR 122.1d's
    /// stun counter, and the CR 615.5 rider for the shield's prevention half.
    ///
    /// `n` is a maximum: removing three counters from a permanent that has one
    /// removes one, which is CR 609.3's "only as much as possible" and what
    /// `PermanentState::remove_counters` already reports. **That is the rule
    /// for an effect's instruction, and a cost never reaches it**: CR 118.3
    /// lets no player pay a cost they cannot pay in full, so a cost that
    /// removes counters — paying {E}, a loyalty ability's minus — is validated
    /// against the count before it proposes anything, where `Cost::Sacrifice`
    /// counts its candidates (`engine::costs`; `Cost::RemoveCounters` is the
    /// unimplemented arm there).
    ///
    /// `by` is the player removing them, where an instruction, an effect or a
    /// cost does (CR 608.2c: Vampire Hexmage's "remove all counters" is its
    /// controller's; a shield counter's replacement is its effect's
    /// controller's), and `None` where a rule does and names no player: CR
    /// 704.5q, and damage to a planeswalker (CR 120.3c).
    RemoveCounters {
        subject: ObjectOrPlayerId,
        counter: CounterKind,
        n: u32,
        by: Option<PlayerId>,
    },

    /// Destroy a permanent (CR 701.8).
    ///
    /// **The outer event.** Its inner `ZoneChange { to: Graveyard, act:
    /// Destroyed }` is decided with it, under the same cause and against the
    /// same board, and performed right after it (`BatchMember::inner_move`), so a
    /// destruction is two events and a replacement can watch either. Which of
    /// CR 701.8b's two ways destroyed it — an effect, or a state-based action
    /// (704.5g/h) — is the cause, which CR 122.1c's shield counter reads ("as
    /// the result of an effect"). The CR draws the two events' line itself: CR
    /// 122.1c's shield counter replaces "would be destroyed", CR 122.1h's
    /// finality counter replaces "would be put into a graveyard from the
    /// battlefield". The two overlap rather than nest — CR 701.8b keeps a
    /// sacrifice out of the first, and a destruction whose graveyard move is
    /// itself replaced never reaches the second. One event cannot answer both.
    ///
    /// Indestructible is **not** checked here and is not a replacement effect.
    /// CR 702.12b makes it a "can't" (CR 614.17), which is checked ahead of the
    /// pipeline and wins — see `engine::restriction::is_prohibited`.
    ///
    /// `cant_be_regenerated` is "Destroy target creature. It can't be
    /// regenerated": no regeneration shield is applied to this destruction
    /// (CR 701.19c), and to no other. The pipeline reads it and nothing here
    /// does, as damage's `unpreventable`.
    Destroy {
        object: ObjectId,
        cant_be_regenerated: bool,
    },

    /// A permanent enters the battlefield (CR 614.1c/d) — **the one proposal
    /// for entering, and it is the zone change.**
    ///
    /// Entering *is* the move onto the battlefield (CR 614.1c, 603.6a), so no
    /// `ZoneChange { to: Battlefield }` is ever proposed: `change_zone` routes
    /// a battlefield destination here, and the performer moves the card,
    /// announces that `ZoneChange`, builds the entity and announces the entry.
    /// A zone-change-shaped pattern watches it as the move (Worms of the Earth,
    /// Grafdigger's Cage) and an entry-shaped one as the arrival (Root Maze);
    /// they share one CR 616.1 step (`replacement-architecture.md` §11 item 20).
    ///
    /// `from` is the zone the card is coming from, or `None` for a token,
    /// which is created in the battlefield zone (`GameState::create_tokens`).
    ///
    /// `controller` is CR 110.2b's **default** — the owner for a land drop or a
    /// token, the player who put the spell on the stack for a resolving
    /// permanent spell — the value Layer 2 modifies, not the answer
    /// `get_effective_controller` gives.
    ///
    /// `mods` starts empty (`EnterMods::NONE`; CR 306.5b's loyalty is an
    /// ability the walk gives a planeswalker, gathered like any "enters with")
    /// and accumulates as CR 616.1f iterates:
    /// [`Rewrite::EnterWith`](crate::types::replacement::Rewrite::EnterWith)
    /// merges a status, counters and edits, and
    /// [`Rewrite::EnterAsCopy`](crate::types::replacement::Rewrite::EnterAsCopy)
    /// sets the copy.
    ///
    /// `act` is the zone change's, or `None` for a token: a fact about the
    /// event, read by `EventPattern::ZoneChange`'s `act` when it watches an
    /// entry. Whether a permanent spell entering was cast is CR 400.7d's fact,
    /// on the resolving spell, and not this.
    EnterBattlefield {
        object: ObjectId,
        from: Option<Zone>,
        controller: PlayerId,
        mods: EnterMods,
        act: Option<ZoneChangeAct>,
    },

    /// An effect creates one or more tokens (CR 111, 701.7a) — **the outer
    /// event**, the one CR 614.16's doublers replace: "if an effect would
    /// create one or more tokens under your control, it creates twice that
    /// many of those tokens instead".
    ///
    /// `defs` is a `Vec` and not a `(def, n)` pair, as §3.1 decided for
    /// Academy Manufactor's "one of each" and Anointed Procession's ruling
    /// ("twice as many of each kind"): a multiplier repeats each def in
    /// place, and a heterogeneous creation stays one event. The subject is
    /// `controller`, the player the tokens are created under — their owner
    /// (CR 111.2) and CR 616.1's chooser.
    ///
    /// Performing it creates the objects and proposes **every entry as one
    /// batch** — contained events with fresh applied sets (CR 616.1g),
    /// joining this event's batch id — so two tokens entering together are
    /// each decided against the board before either entered (CR 614.12;
    /// `codebase-state.md` item 46), and a "can't enter" that drops one
    /// un-creates it (CR 111.5). The event is reported as decided whatever
    /// became of its entries; the log counts creations by
    /// [`GameEvent::TokenCreated`].
    CreateTokens {
        defs: Vec<TokenDefinition>,
        controller: PlayerId,
        /// What a token whose definition enters attacking may attack (CR
        /// 508.4), as the creating effect's resolution read it. `None` for a
        /// creation no resolution read, where "its controller chooses" is
        /// everything that can be attacked.
        attacking: Option<EntersAttackingCandidates>,
    },

    /// A token is created in a zone that is not the battlefield — the
    /// substituted form of a token's entry, Hallowed Moonlight's "exile it
    /// instead" applied to something that was never anywhere.
    ///
    /// **An appearance, not a move.** A card's substituted entry is a
    /// [`Self::ZoneChange`] from where the card is; a token has no `from`,
    /// and the honest event is the token being created in exile (its ruling:
    /// "put into exile instead and then ceases to exist"). `ZoneChange.from`
    /// stays a `Zone` — an `Option` there is a catchall-shaped `None` on
    /// every card move for one token's sake — so `pipeline::substitute`
    /// returns this instead, and CR 704.5d takes it from there.
    ///
    /// **No `EventPattern` arm, deliberately** — one of the exemptions from
    /// `replacement-architecture.md` §3.2a's one-arm-per-variant, which
    /// `EventPattern`'s doc lists. Nothing prints "if a token would be
    /// created in exile", and an arm the pipeline cannot apply is worse than
    /// a missing one. `substitute` is its only producer.
    CreateTokenIn {
        object: ObjectId,
        zone: Zone,
    },

    /// A token that is not on the battlefield ceases to exist (CR 704.5d,
    /// 111.7) — no zone change, since it goes to no zone.
    ///
    /// A proposal so CR 704.3 decides it with the check's other members,
    /// against the board before any of them is performed: a token that dies
    /// in a check ceases to exist at the next one. No `EventPattern` arm, for
    /// [`Self::Attach`]'s reason: nothing replaces a token ceasing to exist.
    /// Announced as `TokenCeasedToExist`.
    TokenCeasesToExist {
        object: ObjectId,
    },

    /// A turn begins (CR 500.11, 614.10) — **the unit a "skip your next turn"
    /// replaces**.
    ///
    /// The subject is `player`, so CR 616.1's chooser is the player whose turn
    /// it is and Eon Hub's four-player form asks nobody. Its performer writes
    /// `turn_number` / `active_player` and announces
    /// [`GameEvent::TurnBegin`](crate::events::event::GameEvent::TurnBegin),
    /// which item 6's "at the beginning of" triggers will read.
    ///
    /// `turn` is the number this turn *would* be — `turn_number + 1` — and a
    /// dropped proposal never advances it: `begin_turn` is the only writer of
    /// a player's turns, so a turn that does not begin expires no "until your
    /// next turn" effect and starts no CR 302.6 clock (CR 614.10a).
    ///
    /// CR 500.7's extra turns and the natural rotation are the *schedule* the
    /// proposal is built from (`GameState::next_turn_taker`), and `extra_turn`
    /// says which queue entry this turn is, `None` for a natural turn: four
    /// printed replacement effects replace "a player would begin an extra
    /// turn" (CR 614.10), and the turn that begins takes the id from here
    /// (`GameState::extra_turn`), so "that turn" (Final Fortune) is one
    /// turn and a skipped one never comes.
    BeginTurn {
        player: PlayerId,
        turn: u32,
        extra_turn: Option<ExtraTurnId>,
    },

    /// A phase begins (CR 500.11, 614.10) — Moment of Silence's unit.
    ///
    /// The subject is the active player, which is what makes Moment of
    /// Silence's ruling fall out rather than be coded: a row on a player who
    /// is not the active player watches nothing, so "if cast on a player when
    /// it is not their turn, it has no effect".
    ///
    /// A skipped phase proposes none of its steps (CR 500.11's "proceed past
    /// it as though it didn't exist"), which is the drainer's rule, not this
    /// performer's.
    BeginPhase {
        phase: PhaseType,
        player: PlayerId,
    },

    /// A step begins (CR 500.11, 614.10) — Yawgmoth's Bargain's and Eon Hub's
    /// unit.
    ///
    /// The subject is the active player, as for [`Self::BeginPhase`]. Turn-based
    /// actions are **not** performed here: CR 703.4's actions are their own
    /// events, the untap sweep needs its own batch for CR 603.2c, and a
    /// performer nests a proposal only when the outer event is real without it
    /// (`replacement-architecture.md` §11 item 20). The drainer runs them after
    /// this event, and only for a step that began.
    BeginStep {
        step: StepType,
        player: PlayerId,
    },

    /// CR 104.3 — this player would lose the game. The event's subject is the
    /// player.
    ///
    /// Proposed by the state-based-action check for CR 704.5a–c and 704.6c,
    /// one member per player whatever the number of reasons (CR 704.7 — Lich's
    /// Mirror's ruling: "a single Lich's Mirror will replace all of them"),
    /// caused by the first reason's subrule in CR order; and by
    /// `EffectPrimitive::LoseGame` for CR 104.3e, caused by its effect. Why the
    /// player lost is that cause and nothing here: no rule decides from it
    /// (CR 603.9's triggers fire "regardless of the reason"). Concession
    /// (104.3a) is a *leave* that then loses and is not proposed through here.
    PlayerLoses {
        player: PlayerId,
    },

    /// CR 701.22 — a player scries N. The event's subject is the player.
    ///
    /// **An event because a card replaces it**: Eligeth, Crossroads Augur's
    /// "if you would scry a number of cards, draw that many cards instead"
    /// (the other of the two printed "would scry" clauses is a trigger).
    ///
    /// Its performer looks at the top `n`, asks where they go, and reorders
    /// the library **in the arm** — it proposes nothing, because CR 701.22
    /// moves no card between zones and there is no `ZoneChange` to make. What
    /// it announces is [`GameEvent::Scried`](crate::events::event::GameEvent::Scried),
    /// which CR 701.22d's "an ability that triggers whenever a player scries"
    /// will read.
    ///
    /// `n` is the *instruction's* number, not the count of cards actually
    /// there: CR 701.22a looks at the top N and a shorter library has fewer,
    /// which CR 701.22d's "even if some or all of those actions were
    /// impossible" then covers. `n = 0` never reaches the performer —
    /// CR 701.22b says no scry event occurs, which is `replacement::
    /// never_happens`' business ahead of the pipeline.
    Scry {
        player: PlayerId,
        n: u64,
    },

    /// CR 701.24a — a player shuffles their library. The event's subject is
    /// the player.
    ///
    /// **An event because abilities trigger on it** (CR 701.24b, e, f —
    /// Psychic Surgery's "whenever an opponent shuffles their library"), and
    /// because the chokepoint invariant admits no other writer of a library's
    /// order in play: `GameState::shuffle_library` is the performer, and the
    /// pre-game shuffle in `Game::setup` is the one direct call, before any
    /// event can be watched. No `EventPattern` arm, like `Attach` and
    /// `CreateTokenIn`: nothing printed says "would shuffle … instead".
    ///
    /// Proposed by `EffectPrimitive::ShuffleLibrary`; a "shuffle it into its owner's
    /// library" is a `ZoneChange` of its own ahead of this (CR 701.24c).
    /// Announced as
    /// [`GameEvent::LibraryShuffled`](crate::events::event::GameEvent::LibraryShuffled).
    ShuffleLibrary {
        player: PlayerId,
    },

    /// CR 104.2b — this player would win the game. The event's subject is the
    /// player.
    ///
    /// Proposed by `EffectPrimitive::WinGame` and substituted by Laboratory Maniac's
    /// `GameActionTemplate::PlayerWins`. CR 104.2a's win is **not** proposed:
    /// it is the outcome a batch of losses implies, recorded when that batch
    /// settles (`GameState::settle_game_result`), because "overrides all
    /// effects that would preclude that player from winning" is a rule with
    /// nothing for a replacement or a "can't" to see.
    PlayerWins {
        player: PlayerId,
    },

    /// CR 104.4 — the game ends in a draw. Proposed by the engine's two
    /// bounds on a run that does not end: the state-based check that keeps
    /// performing and the dispatch that keeps nesting (CR 104.4b), each with
    /// `GameRule::MandatoryLoop` as its cause.
    ///
    /// **No `EventPattern` arm**: nothing printed replaces a draw, and an
    /// effect that makes the game one works beside Platinum Angel (its fourth
    /// ruling), so no "can't" refuses it either. A draw is no loss, so CR
    /// 603.9's "whenever a player loses the game" never sees one.
    GameEndsInADraw,

    /// CR 106.6a / 106.12b — **the mana production event**: a spell or
    /// ability adds mana to a player's pool. The event's subject is `player`.
    ///
    /// Proposed by `resolve_mana_effect` for a mana ability and
    /// `EffectPrimitive::ProduceMana` for a spell, performed by the one arm that
    /// writes the pool and announces [`GameEvent::ManaAdded`]. The subject is
    /// the player and not the permanent because CR 616.1's chooser is "the
    /// affected player" and a spell's production (Dark Ritual) has no
    /// permanent; which permanent was tapped is `EventPattern::ProduceMana`'s
    /// `source` question.
    ///
    /// `mana` is the plain units by type and `special` the restricted ones,
    /// **one [`ManaAtom`] per unit**, because CR 106.6a's "any restrictions …
    /// will apply to all mana produced" is a fact about each unit: a
    /// multiplier repeats the atoms. A `Vec` and not a map, since the event
    /// reaches the log.
    ///
    /// `tapped_for_mana` is CR 106.12's definition — a mana ability of that
    /// permanent whose activation cost includes {T} — read off the ability's
    /// costs at activation, never off the payment plan. A spell (CR 605.5b)
    /// and a triggered mana ability (CR 605.1b) both propose `false`, which is
    /// why Mana Reflection doubles neither. Read by a replacement off this
    /// proposal (CR 106.12b) and by a trigger off the performed event
    /// (CR 106.12a); no rewrite touches it.
    ProduceMana {
        player: PlayerId,
        source: ObjectId,
        mana: Vec<(ManaType, u64)>,
        special: Vec<ManaAtom>,
        tapped_for_mana: bool,
        /// `source` as it last existed, where its own mana ability's cost
        /// moved it before the mana was made (CR 608.2h); `None` while it is
        /// where it was.
        source_lki: Option<Lki>,
    },

}

counted_enum! {
    /// The kind of a proposed [`GameAction`], without its fields: one variant
    /// per variant there.
    ///
    /// **The one table a replacement pattern's discriminant test is written
    /// from.** `pattern_watches` asks `EventPattern::action_kinds` before its
    /// match refines, and the gather files each printed source under the same
    /// kinds, so the gate and the matcher cannot disagree about which pattern
    /// watches which proposal (`EventKind` is the trigger side's twin).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum GameActionKind {
        DealDamage,
        DrawCards,
        DrawCard,
        GainLife,
        LoseLife,
        ZoneChange,
        Untap,
        Tap,
        BecomeBlocked,
        Attach,
        Unattach,
        AddCounters,
        RemoveCounters,
        Destroy,
        EnterBattlefield,
        CreateTokens,
        CreateTokenIn,
        TokenCeasesToExist,
        BeginTurn,
        BeginPhase,
        BeginStep,
        PlayerLoses,
        Scry,
        ShuffleLibrary,
        PlayerWins,
        GameEndsInADraw,
        ProduceMana,
    }
}

impl GameActionKind {
    /// How many words a [`GameActionKindMask`] needs to hold every kind.
    pub const WORDS: usize = GameActionKind::COUNT.div_ceil(64);

    /// This proposal's kind. Exhaustive, so a new `GameAction` variant does
    /// not compile until it names one.
    pub fn of(action: &GameAction) -> GameActionKind {
        match action {
            GameAction::DealDamage { .. } => GameActionKind::DealDamage,
            GameAction::DrawCards { .. } => GameActionKind::DrawCards,
            GameAction::DrawCard { .. } => GameActionKind::DrawCard,
            GameAction::GainLife { .. } => GameActionKind::GainLife,
            GameAction::LoseLife { .. } => GameActionKind::LoseLife,
            GameAction::ZoneChange { .. } => GameActionKind::ZoneChange,
            GameAction::Untap { .. } => GameActionKind::Untap,
            GameAction::Tap { .. } => GameActionKind::Tap,
            GameAction::BecomeBlocked { .. } => GameActionKind::BecomeBlocked,
            GameAction::Attach { .. } => GameActionKind::Attach,
            GameAction::Unattach { .. } => GameActionKind::Unattach,
            GameAction::AddCounters { .. } => GameActionKind::AddCounters,
            GameAction::RemoveCounters { .. } => GameActionKind::RemoveCounters,
            GameAction::Destroy { .. } => GameActionKind::Destroy,
            GameAction::EnterBattlefield { .. } => GameActionKind::EnterBattlefield,
            GameAction::CreateTokens { .. } => GameActionKind::CreateTokens,
            GameAction::CreateTokenIn { .. } => GameActionKind::CreateTokenIn,
            GameAction::TokenCeasesToExist { .. } => GameActionKind::TokenCeasesToExist,
            GameAction::BeginTurn { .. } => GameActionKind::BeginTurn,
            GameAction::BeginPhase { .. } => GameActionKind::BeginPhase,
            GameAction::BeginStep { .. } => GameActionKind::BeginStep,
            GameAction::PlayerLoses { .. } => GameActionKind::PlayerLoses,
            GameAction::Scry { .. } => GameActionKind::Scry,
            GameAction::ShuffleLibrary { .. } => GameActionKind::ShuffleLibrary,
            GameAction::PlayerWins { .. } => GameActionKind::PlayerWins,
            GameAction::GameEndsInADraw => GameActionKind::GameEndsInADraw,
            GameAction::ProduceMana { .. } => GameActionKind::ProduceMana,
        }
    }

    /// This kind's word in a mask, and its bit within that word.
    const fn place(self) -> (usize, u64) {
        let index = self as usize;
        (index / 64, 1 << (index % 64))
    }
}

/// A set of [`GameActionKind`]s: what a printed replacement source is filed
/// under in `GameState::replacement_ability_sources`, and what a named grant
/// or copy row's abilities watch (`RegistryScopeSummary`). Built as
/// `EventKindMask` is, as many words wide as [`GameActionKind::WORDS`] says.
/// `Default` only because `RegistryScopeSummary` derives it; a filing spells
/// its empty value [`Self::EMPTY`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GameActionKindMask([u64; GameActionKind::WORDS]);

impl GameActionKindMask {
    pub const EMPTY: GameActionKindMask = GameActionKindMask([0; GameActionKind::WORDS]);

    pub const fn of(kind: GameActionKind) -> GameActionKindMask {
        GameActionKindMask::EMPTY.with(kind)
    }

    pub const fn with(self, kind: GameActionKind) -> GameActionKindMask {
        let (word, bit) = kind.place();
        let mut words = self.0;
        words[word] |= bit;
        GameActionKindMask(words)
    }

    pub const fn without(self, kind: GameActionKind) -> GameActionKindMask {
        let (word, bit) = kind.place();
        let mut words = self.0;
        words[word] &= !bit;
        GameActionKindMask(words)
    }

    pub fn contains(self, kind: GameActionKind) -> bool {
        let (word, bit) = kind.place();
        self.0[word] & bit != 0
    }

    pub fn intersects(self, other: GameActionKindMask) -> bool {
        self.0.iter().zip(other.0.iter()).any(|(a, b)| a & b != 0)
    }

    pub fn is_empty(self) -> bool {
        self.0.iter().all(|&word| word == 0)
    }
}

impl std::ops::BitOr for GameActionKindMask {
    type Output = GameActionKindMask;
    fn bitor(mut self, other: GameActionKindMask) -> GameActionKindMask {
        self |= other;
        self
    }
}

impl std::ops::BitOrAssign for GameActionKindMask {
    fn bitor_assign(&mut self, other: GameActionKindMask) {
        for (word, theirs) in self.0.iter_mut().zip(other.0) {
            *word |= theirs;
        }
    }
}

/// CR 303.4h — whether `id`, as it entered, is a permanent that can enter
/// attached: an Aura, Equipment or Fortification.
fn can_enter_attached(game: &GameState, id: ObjectId) -> bool {
    use crate::types::card_types::{ArtifactType, EnchantmentType, Subtype};
    [
        Subtype::Enchantment(EnchantmentType::Aura),
        Subtype::Artifact(ArtifactType::Equipment),
        Subtype::Artifact(ArtifactType::Fortification),
    ]
    .iter()
    .any(|subtype| crate::oracle::characteristics::has_subtype(game, id, subtype))
}

/// Which of CR 120.3's results a damage event has, read off the target.
///
/// > 120.3. Damage dealt to a permanent or player has one or more of the
/// > following results, depending on ...
///
/// A struct rather than an `if` chain because "one or more" is the rule's own
/// word: a creature planeswalker takes 120.3c **and** 120.3e, and an `else`
/// anywhere in the arm would silently make it take one. One
/// `compute_characteristics` call answers both questions — the target's
/// *effective* types, so March of the Machines' animated artifact takes marked
/// damage and Gideon does not stop being a planeswalker.
///
/// The four absent results are named in the arm that reads this; each is one
/// more field here and one more block there.
#[derive(Debug, Clone, Copy)]
struct DamageResults {
    /// CR 120.3e.
    mark_damage: bool,
    /// CR 120.3a.
    lose_life: bool,
    /// CR 120.3c.
    remove_loyalty: bool,
}

impl DamageResults {
    /// A player takes exactly one of the eight results today (CR 120.3a);
    /// 120.3b and 120.3g will add poison beside it.
    const PLAYER: Self = DamageResults {
        mark_damage: false,
        lose_life: true,
        remove_loyalty: false,
    };

    /// The results damage to `id` has, read off its **effective** types.
    fn for_object(game: &GameState, id: ObjectId) -> Self {
        use crate::types::card_types::CardType;
        // One walk, two questions, and no clone of the type set: this runs on
        // every damage event, and combat is where damage lives.
        let (creature, planeswalker) = crate::engine::layers::compute_characteristics(game, id)
            .map(|chars| {
                (
                    chars.types.contains(&CardType::Creature),
                    chars.types.contains(&CardType::Planeswalker),
                )
            })
            .unwrap_or((false, false));
        DamageResults {
            mark_damage: creature,
            lose_life: false,
            remove_loyalty: planeswalker,
        }
    }
}

impl GameState {
    /// CR 120.10's lethal damage to each creature or planeswalker `decided`
    /// deals damage to, in batch order: a creature's is `lethal_damage_owed`'s
    /// reading, at most 1 once a deathtouch source deals it any (Aegar, the
    /// Freezing Flame's fourth ruling); a planeswalker's is its loyalty, which
    /// deathtouch does not touch; a creature planeswalker's the smaller, which
    /// makes CR 120.10's greatest excess. A battle's joins with its defense
    /// counters (CR 120.3h, `backlog.md` §2.23).
    fn lethal_damage_to_recipients<'a>(&self, decided: impl Iterator<Item = &'a GameAction>) -> Vec<(ObjectId, u64)> {
        let mut recipients: Vec<(ObjectId, bool)> = Vec::new();
        for action in decided {
            let GameAction::DealDamage { source, source_lki, target: ObjectOrPlayerId::Object(id), amount, .. } = action else {
                continue;
            };
            let deathtouch = *amount > 0 && deals_damage_with_keyword(self, *source, source_lki.as_ref(), FlagKeyword::Deathtouch);
            match recipients.iter_mut().find(|(recipient, _)| recipient == id) {
                Some((_, any_deathtouch)) => *any_deathtouch |= deathtouch,
                None => recipients.push((*id, deathtouch)),
            }
        }
        recipients
            .into_iter()
            .filter_map(|(id, deathtouch)| {
                let results = DamageResults::for_object(self, id);
                let as_creature = results.mark_damage.then(|| lethal_damage_owed(self, id, &[], deathtouch));
                let as_planeswalker =
                    results.remove_loyalty.then(|| u64::from(self.counter_count_of(ObjectOrPlayerId::Object(id), CounterKind::Loyalty)));
                let lethal = match (as_creature, as_planeswalker) {
                    (Some(creature), Some(planeswalker)) => creature.min(planeswalker),
                    (Some(lethal), None) | (None, Some(lethal)) => lethal,
                    (None, None) => return None,
                };
                Some((id, lethal))
            })
            .collect()
    }

    /// The part of `amount` dealt to `recipient` past the damage still lethal
    /// to it in this batch (CR 120.10); 0 for a permanent that is neither a
    /// creature nor a planeswalker.
    fn calculate_excess_damage(&self, recipient: ObjectId, amount: u64) -> u64 {
        self.lethal_damage_left.iter().find(|(id, _)| *id == recipient).map_or(0, |(_, left)| amount.saturating_sub(*left))
    }

    /// Count `amount` toward the damage still lethal to `recipient`, so the
    /// batch's later damage to it measures its excess against what is left.
    fn reduce_lethal_damage_left(&mut self, recipient: ObjectId, amount: u64) {
        if let Some((_, left)) = self.lethal_damage_left.iter_mut().find(|(id, _)| *id == recipient) {
            *left = left.saturating_sub(amount);
        }
    }
}

impl GameState {
    /// Execute a game action: mutate state and emit the corresponding event.
    ///
    /// This is the central chokepoint for all game-state mutations that are
    /// observable (i.e., that triggered abilities and replacement effects care
    /// about).
    ///
    /// `apply_replacements` sits between the proposal and the mutation
    /// (CR 614, 615, 616) and may modify or drop the action before it is
    /// performed — the one-member form of `execute_actions`.
    pub fn execute_action(
        &mut self,
        action: GameAction,
        ctx: &ActionContext,
    ) -> Result<(), String> {
        self.execute_actions(vec![action], ctx).map(|_| ())
    }

    /// Execute a set of actions as **one event** (CR 704.3, 510.2, 502.1).
    ///
    /// Three rules need an event *set* rather than an event, and none of them
    /// is reachable from a loop of `execute_action` calls:
    ///
    /// - **CR 704.3** — state-based actions are performed "simultaneously as a
    ///   single event".
    /// - **CR 704.7** — "if multiple state-based actions would have the same
    ///   result at the same time, a single replacement effect will replace all
    ///   of them". That is a same-result dedupe *on the batch*, upstream of the
    ///   pipeline, and it needs the whole set in hand.
    /// - **CR 615.7** — one prevention shield facing several simultaneous
    ///   damage sources: its controller chooses which damage it prevents, and
    ///   the choice cannot exist unless all of the damage is proposed at once.
    ///
    /// Every event the batch emits carries one [`BatchId`](crate::events::event::BatchId),
    /// which is what **CR 603.2c** needs: "an ability triggers only once each
    /// time its trigger event occurs. However, it can trigger repeatedly if one
    /// event contains multiple occurrences." Both readings hang off the batch
    /// boundary. "Whenever one or more creatures die" has the whole batch as its
    /// trigger event and fires once; "whenever a creature dies" fires once per
    /// occurrence inside it. Without a boundary the engine cannot tell them
    /// apart.
    ///
    /// **Each member keeps its own applied set** when the pipeline lands.
    /// CR 614.5 is per *event* and batch members are separate events: Kalitas
    /// dying alongside several opponent creatures exiles every one of them from
    /// one static replacement, applied once per death. Nothing here has to
    /// arrange that, but nothing here may assume otherwise
    /// (`replacement-architecture.md` §4.2).
    ///
    /// **Routing a sweep through here makes its order observable.** CR 616.1
    /// prompts when two effects want one event, so the order the batch is built
    /// in is part of a decision — build it from the battlefield table's walk,
    /// in id order, never from a hash map's.
    /// Returns the events that were actually performed, in batch order.
    ///
    /// Not the proposals: a CR 614 replacement can modify an event or drop it
    /// entirely, so the returned vector is what the game saw. The customer is
    /// the pipeline itself — `EffectPrimitive::Regenerate` and the SBA sweep both
    /// need to know whether the thing they proposed survived.
    pub fn execute_actions(
        &mut self,
        batch: Vec<GameAction>,
        ctx: &ActionContext,
    ) -> Result<Vec<GameAction>, String> {
        self.execute_batch(batch.into_iter().map(|action| (action, ctx.cause)).collect(), ctx)
    }

    /// [`Self::execute_actions`] for one event whose members have causes of
    /// their own, each decided and stamped with its member: CR 704.3's
    /// state-based actions, each its own rule's (CR 704.5, 704.6), and CR
    /// 610.3d's returns, each its own exile's effect. `ctx` is the event's,
    /// between its members.
    pub(crate) fn execute_caused_actions(
        &mut self,
        members: Vec<(GameAction, EventCause)>,
        ctx: &ActionContext,
    ) -> Result<Vec<GameAction>, String> {
        self.execute_batch(members, ctx)
    }

    /// [`Self::execute_actions`]' body, each proposal with its cause.
    fn execute_batch(
        &mut self,
        proposals: Vec<(GameAction, EventCause)>,
        ctx: &ActionContext,
    ) -> Result<Vec<GameAction>, String> {
        // The outermost batch dispatches its window at its close. A nested one
        // joined an enclosing window and dispatches nothing of its own.
        let outermost = self.nesting.batch_depth == 0;
        // A change the layers' output made since the last proposal, as a
        // resolution's earlier instruction did, is settled before this one
        // (CR 603.4's instant): Act of Treason's change of control, before its
        // untap.
        if outermost && self.nesting.dispatch_depth == 0 {
            self.settle_layer_consequences(ctx)?;
        }
        let previous = self.events.open_or_join_batch();
        let (mark, window) = (self.events.next_seq(), self.events.current_batch());
        // A rider's proposals continue the replaced event's applied set
        // (CR 614.5, `Rider::lineage`); every other batch starts fresh. Taken, not
        // read: the batches nested inside the rider's own event are contained and
        // carry sets of their own. Put back afterwards for the rider's next proposal.
        let rider_lineage = self.rider_lineage.take();
        let none_applied = AppliedReplacements::EMPTY;
        let inherited = rider_lineage.as_ref().unwrap_or(&none_applied);
        // A new lineage either way for the decomposition count: a rider's
        // draw inside a doubled draw starts counting from zero, or the
        // invariant `execute_actions_decomposing` asserts — depth bounded by
        // the inherited set — would be asked across two lineages at once.
        let outer_depth = std::mem::replace(&mut self.nesting.decomposition_depth, 0);
        self.nesting.batch_depth += 1;
        let result = match self.execute_batch_inner(proposals, ctx, inherited) {
            // A nested batch's riders are part of the window it joined.
            Ok((performed, riders)) if !outermost => self.resolve_riders(riders, ctx).map(|()| (performed, Vec::new())),
            decided => decided,
        };
        self.nesting.batch_depth -= 1;
        self.nesting.decomposition_depth = outer_depth;
        self.rider_lineage = rider_lineage;
        // What the batch did to other permanents' controllers and types is
        // part of it, so its own triggers read the board after that (CR
        // 603.10, 506.4): settled while its window is open.
        let settled = if outermost && self.nesting.dispatch_depth == 0 && result.is_ok() {
            self.settle_layer_consequences(ctx)
        } else {
            Ok(())
        };
        self.events.close_batch(previous);
        settled?;
        let (performed, riders) = result?;
        #[cfg(debug_assertions)]
        if outermost && self.nesting.dispatch_depth == 0 {
            self.assert_no_row_outlives_its_object();
        }
        if outermost {
            // CR 603.2, at the batch's close: the window is the event. Every
            // permanent on the battlefield after it, the newcomers included, is
            // checked for an enters trigger that matches it (603.6a), so two
            // creatures entering together each see the other enter; and a "one
            // or more" trigger fires once for it (603.2c).
            self.dispatch_batch(mark, window, ctx)?;
            self.execute_riders(riders, ctx)?;
        }
        Ok(performed)
    }

    /// The dispatch at a batch door: the window, when this was the outermost
    /// batch and it performed. `triggers-architecture.md` §4.1.
    fn dispatch_after_batch(
        &mut self,
        result: Result<Vec<GameAction>, String>,
        mark: crate::events::event::EventId,
        window: Option<crate::events::event::BatchId>,
        ctx: &ActionContext,
    ) -> Result<Vec<GameAction>, String> {
        let performed = result?;
        if self.nesting.batch_depth == 0 {
            self.dispatch_batch(mark, window, ctx)?;
        }
        Ok(performed)
    }

    /// [`Self::execute_actions`], but the batch's CR 616.1 loop starts from
    /// `inherited` rather than from an empty applied set.
    ///
    /// **One caller, and it needs a rule to exist** — CR 121.2's decomposition
    /// of a draw instruction into individual draws. The batch joins the
    /// enclosing one exactly as [`Self::execute_actions`] does, because the
    /// inner draws *are* the result of the outer instruction; the only
    /// difference is what CR 614.5's applied set starts as.
    ///
    /// A second caller needs §3.2d's argument made again, and it is **not**
    /// "these are nested" — every nested call in the crate is nested. It is
    /// that the inner event is the outer one **at finer grain** rather than an
    /// event the outer one caused. `DealDamage`'s contained `LoseLife` and a
    /// token creation's entries are the other shape, and each takes the fresh
    /// set `execute_actions` gives it. The name says *decomposing* rather than
    /// *inheriting* because the inheritance is the consequence and the
    /// decomposition is the claim a second caller has to make.
    ///
    /// **The debug assertion is the lineage rule computed the other way.** A
    /// call at depth `d` exists because `d - 1` substitutions happened above it,
    /// and a substitution that is not CR 903.9b-exempt inserts an instance into
    /// the applied set — so `d <= inherited.len() + 1` on any correct board, and
    /// the bound is derived rather than chosen. Break the inheritance and depth
    /// climbs while the set does not, which fires here at depth 2, before the
    /// recursion is deep enough to overflow the stack and take the whole test
    /// binary with it. No exempt draw replacement exists (CR 903.9b is about
    /// commanders), and the first one would relax this by exactly its count.
    pub(crate) fn execute_actions_decomposing(
        &mut self,
        batch: Vec<GameAction>,
        ctx: &ActionContext,
        inherited: &AppliedReplacements,
    ) -> Result<Vec<GameAction>, String> {
        self.nesting.decomposition_depth += 1;
        debug_assert!(
            self.nesting.decomposition_depth <= inherited.len() + 1,
            "a decomposed event at depth {} inherited only {} applied effects: \
             CR 614.5's set is what bounds the nesting, so the lineage is broken \
             (replacement-architecture.md section 3.2d)",
            self.nesting.decomposition_depth,
            inherited.len()
        );
        let previous = self.events.open_or_join_batch();
        let (mark, window) = (self.events.next_seq(), self.events.current_batch());
        self.nesting.batch_depth += 1;
        let proposals = batch.into_iter().map(|action| (action, ctx.cause)).collect();
        // Always inside the instruction's batch, so its riders are part of it.
        let result = self
            .execute_batch_inner(proposals, ctx, inherited)
            .and_then(|(performed, riders)| self.resolve_riders(riders, ctx).map(|()| performed));
        self.nesting.batch_depth -= 1;
        self.events.close_batch(previous);
        self.nesting.decomposition_depth -= 1;
        // CR 121.2: this card's draw has ended, and the next is decided after
        // it, so the summaries count it now rather than at the window's close.
        if result.is_ok() {
            let drawn: Vec<EventId> = self.events.records_since(mark).iter().map(|r| r.seq).collect();
            self.advance_history(&drawn);
        }
        self.dispatch_after_batch(result, mark, window, ctx)
    }

    /// The sacrifices devour just chose, or the 2 life a shockland's
    /// controller just chose to pay: each is put through its own CR 616.1
    /// loop now, so every replacement that watches it has had its say (a
    /// finality counter exiling a devoured creature), and held, decided but
    /// not performed, for the batch to perform immediately before its entries
    /// ([`JustBeforeEntry`]). Nothing moves and no life is lost here.
    ///
    /// Returns how many of `moves` will happen, which is the count devour
    /// multiplies: a move a replacement prevented (CR 614.6) sacrifices no
    /// creature, and one it redirected still sacrifices it (CR 701.21a,
    /// 702.82a). A payment's count goes unread.
    ///
    /// Every entry's held events of one batch are one event (Thunder-Thrash
    /// Elder's ruling), so they share one batch id: the first opens it and
    /// the rest use it again, and the loops that decided them are traced
    /// under the event they make. Each starts a fresh applied set, being
    /// contained in the entry rather than a finer grain of it.
    pub(crate) fn decide_just_before_entry(&mut self, moves: Vec<GameAction>, ctx: &ActionContext) -> Result<u32, String> {
        // AUXILIARY-MOVE: CR 614.13's moves are no result of the entry; they
        // happen right before it, so they are an event of their own
        // (`replacement-architecture.md` §4.2).
        let previous = match self.entry_selection.just_before_entry_window {
            Some(window) => self.events.reopen_batch(window),
            None => {
                let previous = self.events.open_new_batch();
                self.entry_selection.just_before_entry_window = self.events.current_batch();
                previous
            }
        };
        let outer_lineage = std::mem::replace(&mut self.nesting.decomposition_depth, 0);
        self.nesting.batch_depth += 1;
        let mark = self.events.next_seq();
        let proposals = moves.into_iter().map(|action| (action, ctx.cause)).collect();
        let decided = self.decide_members(proposals, ctx, &AppliedReplacements::EMPTY);
        self.nesting.batch_depth -= 1;
        self.nesting.decomposition_depth = outer_lineage;
        self.events.close_batch(previous);
        // The window is dispatched from the record its perform starts at, so a
        // record made under it now would reach no trigger.
        debug_assert!(
            self.events.next_seq() == mark,
            "deciding the events right before an entry performed {} of them",
            self.events.next_seq().0 - mark.0
        );
        let Some(DecidedBatch { members, riders, just_before_entry_window }) = decided? else { return Ok(0) };
        // A move stays a move: no rewrite turns one into an entry (a move onto
        // the battlefield is refused as a proposal), so none has events of its
        // own to happen before it, which nothing here would perform.
        debug_assert!(
            just_before_entry_window.is_none() && members.iter().all(|m| m.just_before_entry.is_empty()),
            "a CR 614.13 move decided events to happen before an entry of its own"
        );
        let moved = members.iter().filter(|m| m.event.is_some()).count() as u32;
        self.entry_selection.just_before_entry.append(JustBeforeEntry { members, riders });
        Ok(moved)
    }

    /// What a batch's entries decided to happen right before they enter,
    /// performed as one event under the window that decided it, dispatched
    /// at its close, then its riders (CR 615.5). A devoured creature's death
    /// triggers ahead of the entry's, and both wait for the next priority.
    fn perform_just_before_entry(
        &mut self,
        before: JustBeforeEntry,
        window: crate::events::event::BatchId,
        ctx: &ActionContext,
    ) -> Result<(), String> {
        let previous = self.events.reopen_batch(window);
        let mark = self.events.next_seq();
        let outer_lineage = std::mem::replace(&mut self.nesting.decomposition_depth, 0);
        self.nesting.batch_depth += 1;
        let counted = before.members.iter().filter(|m| m.event.is_some()).count();
        let result = self.perform_members(before.members, before.riders.len(), ctx);
        self.nesting.batch_depth -= 1;
        self.nesting.decomposition_depth = outer_lineage;
        self.events.close_batch(previous);
        let performed = result?;
        // What devour counted is what was performed, as one event.
        debug_assert!(
            performed.len() == counted && self.events.records_since(mark).iter().all(|r| r.stamp.batch == Some(window)),
            "the moves and payments a batch's entries decided on perform as one event, each one counted: \
             {} performed of {counted}",
            performed.len()
        );
        self.dispatch_batch(mark, Some(window), ctx)?;
        self.execute_riders(before.riders, ctx)
    }

    /// One batch's two phases, decide and perform, handing back the riders its
    /// replacements queued for the caller to run (`execute_riders`, or
    /// `resolve_riders` inside an enclosing window).
    ///
    /// **Split out from its callers because Rust has no `finally`.**
    /// [`Self::execute_actions`] and [`Self::execute_actions_decomposing`] each
    /// open a batch, and both must run `close_batch` on every exit path,
    /// including the several `?` that can leave this function with an `Err`.
    /// Putting the body here lets each wrapper be open / call / close with no
    /// early return of its own. A `Drop` guard is the other way to get that and
    /// cannot be used here: the guard would have to hold `&mut GameState` to
    /// close the batch, which is the borrow this function is already holding.
    ///
    /// **Deciding is separated from performing, and that is CR 704.3.** "The
    /// game checks for any of the listed conditions ... then performs all
    /// applicable state-based actions simultaneously as a single event" — so
    /// every member's replacements are chosen against one board, the board as
    /// it was before any of them happened. It is also what CR 614.4 wants for a
    /// simultaneous event: the effect must exist before *the* event, and the
    /// event is the whole batch. What the entries decided to happen right
    /// before they enter ([`JustBeforeEntry`]) is performed between the two, as
    /// an event of its own.
    fn execute_batch_inner(
        &mut self,
        proposals: Vec<(GameAction, EventCause)>,
        ctx: &ActionContext,
        inherited: &AppliedReplacements,
    ) -> Result<(Vec<GameAction>, Vec<crate::engine::replacement::Rider>), String> {
        let Some(DecidedBatch { members: mut decided, riders, just_before_entry_window }) =
            self.decide_members(proposals, ctx, inherited)?
        else {
            return Ok((Vec::new(), Vec::new()));
        };
        let mut before = JustBeforeEntry::NONE;
        for member in &mut decided {
            before.append(std::mem::take(&mut member.just_before_entry));
        }
        if !before.is_empty() {
            let window = just_before_entry_window
                .ok_or_else(|| "an entry decided events to happen before it with no batch id to perform them under".to_string())?;
            self.perform_just_before_entry(before, window, ctx)?;
        }
        let stamped: Vec<ObjectId> = decided.iter().filter_map(BatchMember::object_stamped).collect();
        let performed = self.perform_members(decided, riders.len(), ctx)?;
        self.settle_simultaneous_timestamps(stamped, ctx);
        Ok((performed, riders))
    }

    /// Phase 1: every member decided against one board (CR 616.1, 704.3), in
    /// batch order, with the riders their replacements queued; `None` once the
    /// game has ended (CR 104.1). An entry's before-entering events ride on
    /// its member.
    fn decide_members(
        &mut self,
        proposals: Vec<(GameAction, EventCause)>,
        ctx: &ActionContext,
        inherited: &AppliedReplacements,
    ) -> Result<Option<DecidedBatch>, String> {
        use crate::engine::replacement::{apply_replacements, Rider};
        use crate::engine::trace_records;

        // CR 111.8 — a token that has left the battlefield "remains in its
        // current zone instead" of moving again. A rule, so no event: nothing
        // is proposed, and no replacement sees it, and its place goes with it.
        let mut members: Vec<BatchMember> = Vec::with_capacity(proposals.len());
        for (action, cause) in proposals {
            if !self.moves_a_token_not_on_the_battlefield(&action) {
                members.push(BatchMember::proposed(members.len(), action, cause));
            }
        }

        // CR 104.1 — "a game ends immediately". Asked at the chokepoint so every
        // proposal after the batch that ended the game stops at one line: the rest
        // of a resolution, a decomposition's remaining inners, the ending batch's
        // riders (Stunning Reversal's survivor wins before the rider's seven draws).
        // The ending batch's own members all perform; they were one event.
        if self.result.is_some() {
            return Ok(None);
        }

        // Loud rather than a draw: a nesting this deep is a lost lineage, the
        // engine's mistake (`BATCH_NESTING_LIMIT`), and a rules answer would hide
        // it. The `Err` unwinds to the harness, which counts it as an error.
        self.diagnostics.record_batch_depth(self.nesting.batch_depth as u64);
        if self.nesting.batch_depth > BATCH_NESTING_LIMIT {
            return Err(format!(
                "batches nested {} deep, past the {} any legitimate chain reaches: a proposal \
                 loop the applied set did not end (CR 614.5), so a nested batch lost its \
                 lineage or a rider re-proposes its own event",
                self.nesting.batch_depth, BATCH_NESTING_LIMIT
            ));
        }

        // Entering is the zone change, and `EnterBattlefield` is its only
        // proposal: a `ZoneChange` onto the battlefield here has bypassed
        // `change_zone`'s routing and would be performed with no entity.
        debug_assert!(
            !members
                .iter()
                .any(|m| matches!(m.event, Some(GameAction::ZoneChange { to: Zone::Battlefield, .. }))),
            "a ZoneChange onto the battlefield is not a proposal: entering is proposed as \
             GameAction::EnterBattlefield, which change_zone routes to \
             (replacement-architecture.md section 9, RC-4b)"
        );

        // --- Phase 1: decide (CR 616.1), per subject, in APNAP order of chooser
        //
        // CR 616.1's last sentence sends simultaneous choices to CR 101.4's APNAP
        // order, and only this loop can order them. **The unit is the subject
        // group** (§9's RD decision 3): one loop and one applied set per object or
        // player, so one shield counter goes for two blockers (CR 122.1c) while N
        // deaths stay N subjects. CR 101.4d's restart is not built: nothing here
        // creates a replacement effect. CR 614.13a/b's exclusions and CR 615.7's
        // answers belong to these entries, saved and restored like the stamp,
        // and filled before the first member is decided.
        let outer_selection = std::mem::take(&mut self.entry_selection);
        self.entry_selection.entering = members
            .iter()
            .filter_map(|m| match m.event {
                Some(GameAction::EnterBattlefield { object, .. }) => Some(object),
                _ => None,
            })
            .collect();
        let outer_allocations = std::mem::take(&mut self.prevention_allocations);

        let mut groups = self.subject_groups(members);

        // The trace sink's first emit point: the proposals as they entered,
        // and the subject groups CR 616.1 will decide them in.
        self.trace(|| trace_records::batch(self, &groups, inherited.len()));

        let mut riders: Vec<Rider> = Vec::new();
        let mut decided_ok = Ok(());
        for g in 0..groups.len() {
            // The groups after this one are read, never decided, here: CR
            // 615.7's count is allocated across every member it applies to.
            let (through_this, later) = groups.split_at_mut(g + 1);
            let subject = through_this[g].subject;
            let group = &mut through_this[g].members;
            // A group is one subject's, and where members name their own causes
            // CR 704.7's dedupe left one member per subject, so the group's cause
            // is its member's. No group is empty; `ctx.cause` only spares an index.
            let group_ctx = ctx.caused_by(group.first().map_or(ctx.cause, |m| m.cause));
            let decided = apply_replacements(self, group, later, &group_ctx, inherited, &mut riders)
                .and_then(|()| self.decide_destruction_moves(group, later, ctx, &mut riders))
                .map(|()| self.decide_entry_attacks(group, ctx));
            if let Err(e) = decided {
                decided_ok = Err(e);
                break;
            }
            self.attach_just_before_entry(group, subject);
        }
        let just_before_entry_window = self.entry_selection.just_before_entry_window;
        self.entry_selection = outer_selection;
        self.prevention_allocations = outer_allocations;
        decided_ok?;

        // Batch order, not APNAP: CR 101.4 sequenced the choices, and the events
        // are simultaneous, though observable (a graveyard is ordered).
        let mut members: Vec<BatchMember> = groups.into_iter().flat_map(|g| g.members).collect();
        members.sort_by_key(|m| m.place);
        Ok(Some(DecidedBatch { members, riders, just_before_entry_window }))
    }

    /// What `group`'s CR 616.1 loop decided to happen immediately before its
    /// entry, onto that entry. An entry the loop stopped or turned into
    /// another event never happens as an entry, and neither do they (CR
    /// 614.6), nor is a payment among them a cost chosen for CR 614.12b: the
    /// costs chosen for that entry go with them.
    fn attach_just_before_entry(&mut self, group: &mut [BatchMember], subject: Option<ObjectOrPlayerId>) {
        let before = std::mem::take(&mut self.entry_selection.just_before_entry);
        if before.is_empty() {
            return;
        }
        if let Some(entry) = group.iter_mut().find(|m| matches!(m.event, Some(GameAction::EnterBattlefield { .. }))) {
            entry.just_before_entry.append(before);
            return;
        }
        if let Some(ObjectOrPlayerId::Object(entering)) = subject {
            self.entry_selection.costs_chosen.retain(|chosen| chosen.entering != entering);
        }
    }

    /// Phase 2: `decided` performed in batch order, as one event, returning
    /// what was performed. `rider_count` is how many riders the batch
    /// queued, for the trace.
    fn perform_members(
        &mut self,
        decided: Vec<BatchMember>,
        rider_count: usize,
        ctx: &ActionContext,
    ) -> Result<Vec<GameAction>, String> {
        use crate::engine::trace_records;

        // CR 120.10's lethal damage, off the board the batch decided against:
        // a member's damage marks and removes loyalty as it performs.
        let lethal_damage = self.lethal_damage_to_recipients(decided.iter().filter_map(|m| m.event.as_ref()));
        let outer_lethal_damage = std::mem::replace(&mut self.lethal_damage_left, lethal_damage);

        // CR 603.10's "immediately prior to the event": a survivor's abilities
        // change only if a decided member removes an ability-changing effect's
        // source, so then the lists are saved now (`LookBackSnapshot`).
        let snapshot = self
            .departs_an_ability_list_source(decided.iter().filter_map(|m| m.event.as_ref()))
            .then(|| self.look_back_frames())
            .filter(|frames| !frames.is_empty());
        // The departing members' own frames, for the same reason: taken as each
        // moved, a later one would see an earlier one gone (item 174).
        let frames_from = self.lki_captures.len();
        self.capture_lki(decided.iter().filter_map(|m| Some((m.event.as_ref()?, m.applied.len() > 0, m.cause))));
        // The dispatch audit's snapshot of every object that could carry a
        // triggered ability, when it is on (§4.10).
        let audit_frames = self.audit_frames();
        let performed_from = self.events.next_seq().0;

        // --- Phase 2: perform, in batch order -------------------------------
        //
        // Rendered first, in a traced game only, for `batch_end`'s record.
        let decided_rendered: Option<Vec<Option<String>>> = self.trace_is_on().then(|| {
            decided
                .iter()
                .map(|m| m.event.as_ref().map(crate::state::trace::render_debug))
                .collect()
        });
        let mut performed = Vec::with_capacity(decided.len());
        let mut performed_ok = Ok(());
        // Lifelink's gain is a result of this batch's damage (CR 120.3f), one
        // event per source across its members (CR 702.15e), proposed once they
        // have all performed and inside the batch (CR 120.4c). Damage dealt by a
        // nested batch or a CR 615.5 rider is summed by that call's own loop, so
        // it gains in a separate event and is never counted twice.
        let mut lifelink_gains = Vec::new();
        for member in decided {
            let Some(action) = member.event else { continue };
            // Each member performs under its own cause, which its records carry.
            let member_ctx = ctx.caused_by(member.cause);
            #[cfg(debug_assertions)]
            let blocks_before = (self.combat_blocks(), self.events.next_seq());
            let mut result = self.perform_action(action.clone(), &member_ctx, &member.applied);
            #[cfg(debug_assertions)]
            if result.is_ok() {
                self.assert_blocks_announced(&blocks_before.0, blocks_before.1);
            }
            // A destruction's move, decided with it, happens right after it
            // (CR 701.8a) and is no event of the batch's own: what the batch
            // performed is the destruction.
            if result.is_ok()
                && let Some(inner) = member.inner_move
                && let Some(movement) = inner.event
            {
                result = self.perform_action(movement, &member_ctx, &inner.applied);
            }
            if let Err(e) = result {
                performed_ok = Err(e);
                break;
            }
            if let GameAction::DealDamage { source, source_lki, amount, .. } = &action {
                add_lifelink_gain(self, &mut lifelink_gains, *source, source_lki.as_ref(), *amount);
            }
            performed.push(action);
        }
        if performed_ok.is_ok() {
            for gain in lifelink_gains {
                if let Err(e) = self.execute_action(
                    GameAction::GainLife { player: gain.player, amount: gain.amount, source: gain.source },
                    ctx,
                ) {
                    performed_ok = Err(e);
                    break;
                }
            }
        }
        self.lki_captures.truncate(frames_from);
        self.lethal_damage_left = outer_lethal_damage;
        performed_ok?;
        self.trace(|| trace_records::batch_end(self, decided_rendered.as_deref().unwrap_or(&[]), rider_count));
        let window = self.events.current_batch();
        let performed_range = performed_from..self.events.next_seq().0;
        if let Some(frames) = snapshot {
            self.look_back_snapshots.push(crate::engine::triggers::LookBackSnapshot {
                window,
                performed: performed_range.clone(),
                frames,
            });
        }
        if let Some(frames) = audit_frames {
            self.file_audit_snapshot(crate::engine::triggers::LookBackSnapshot {
                window,
                performed: performed_range,
                frames,
            });
        }

        // CR 104.2a / 104.4a are read off the batch, not off a member: two players
        // losing in one state-based check is one simultaneous event whose outcome
        // is a draw, and a performer that asked "is anyone left" after the first
        // would have crowned the second (Stunning Reversal's four-player ruling).
        if performed.iter().any(|a| matches!(a, GameAction::PlayerLoses { .. })) {
            self.settle_game_result();
        }

        Ok(performed)
    }

    /// [`Self::resolve_riders`] as a batch of their own, dispatched at its
    /// close, the way `execute_actions` performs proposals: the riders of a
    /// batch that dispatches its own window, run once that window has been
    /// dispatched (`replacement-architecture.md` §2b.6). CR 603.4 checks a
    /// trigger "when the trigger event occurs", so the event is read before
    /// any rider changes the board, and CR 615.5's "immediately afterward"
    /// makes the riders' events a second event to a "one or more" trigger.
    fn execute_riders(&mut self, riders: Vec<crate::engine::replacement::Rider>, ctx: &ActionContext) -> Result<(), String> {
        if riders.is_empty() {
            return Ok(());
        }
        let previous = self.events.open_new_batch();
        let (mark, window) = (self.events.next_seq(), self.events.current_batch());
        self.nesting.batch_depth += 1;
        let result = self.resolve_riders(riders, ctx);
        self.nesting.batch_depth -= 1;
        self.events.close_batch(previous);
        result?;
        self.dispatch_batch(mark, window, ctx)
    }

    /// The batch's members in their subject groups, in the order CR 616.1
    /// decides them: each member placed active-player-first by its CR 616.1
    /// chooser (CR 101.4's APNAP), then grouped by subject in that order.
    ///
    /// Stable within a player, so a sweep that built its batch from the
    /// battlefield's walk keeps its id order among its own members.
    fn subject_groups(&self, mut members: Vec<BatchMember>) -> Vec<SubjectGroup> {
        use crate::engine::replacement::{chooser_for, subject_of};

        let n = self.players.len();
        members.sort_by_key(|m| {
            // `None` — an object with neither controller nor owner — sorts
            // last; the pipeline errors on it rather than guessing, and this
            // keeps that error deterministic.
            match m.event.as_ref().and_then(|a| chooser_for(self, a)) {
                Some(p) => self.apnap_index(p),
                None => n,
            }
        });
        // Nearly every batch: one member, and no group to find it.
        if members.len() == 1 {
            return members
                .into_iter()
                .filter_map(|member| Some(SubjectGroup { subject: member.event.as_ref().map(subject_of)?, members: vec![member] }))
                .collect();
        }
        let mut groups: Vec<SubjectGroup> = Vec::new();
        // A subject's place among `groups`, only ever looked up: N entries are
        // N subjects, and a search of the groups would pay N each.
        let mut place_of: std::collections::HashMap<_, usize> = std::collections::HashMap::new();
        for member in members {
            // Every member is still its proposal here, so none is skipped.
            let Some(subject) = member.event.as_ref().map(subject_of) else { continue };
            let place = *place_of.entry(subject).or_insert_with(|| {
                groups.push(SubjectGroup { subject, members: Vec::new() });
                groups.len() - 1
            });
            groups[place].members.push(member);
        }
        groups
    }

    /// Each destruction `group` decided proposes its move (CR 701.8a), and the
    /// move is decided now, with it, against the board no member of the batch
    /// has changed yet. CR 704.3 decides every member
    /// against one board, and CR 614.4 wants a replacement to exist before the
    /// event, which is the batch: Kalitas dying beside an opponent's creature
    /// still exiles it, whichever of them the batch performs first.
    ///
    /// An inner event, so it is decided right after its outer, in its group's
    /// place in CR 101.4's order, and its riders join the batch's (CR 615.5,
    /// after the whole event). A fresh applied set: the move is contained in
    /// the destruction, not a finer grain of it (§3.2d). A destruction that was
    /// replaced (a regeneration, a shield counter) or stopped is no longer a
    /// `Destroy`, and one of an object already gone keeps the performer's own
    /// loud refusal.
    fn decide_destruction_moves(
        &mut self,
        group: &mut [BatchMember],
        later: &[SubjectGroup],
        ctx: &ActionContext,
        riders: &mut Vec<crate::engine::replacement::Rider>,
    ) -> Result<(), String> {
        use crate::engine::replacement::apply_replacements;

        for member in group.iter_mut() {
            let Some(GameAction::Destroy { object, .. }) = member.event else { continue };
            if !self.battlefield.contains_key(&object) {
                continue;
            }
            let movement = GameAction::ZoneChange {
                object,
                from: Zone::Battlefield,
                to: Zone::Graveyard,
                act: ZoneChangeAct::Destroyed,
            };
            let mut inner = BatchMember::proposed(member.place, movement, member.cause);
            let member_ctx = ctx.caused_by(member.cause);
            apply_replacements(self, std::slice::from_mut(&mut inner), later, &member_ctx, &AppliedReplacements::EMPTY, riders)?;
            member.inner_move = Some(Box::new(inner));
        }
        Ok(())
    }

    /// Resolve the riders a batch queued, in application order, inside
    /// whatever batch is open, so their events join it; [`Self::execute_riders`]
    /// gives them a batch of their own. See [`Rider`](crate::engine::replacement::Rider)
    /// for which rule gives a rider its timing (CR 615.5 for a prevention
    /// effect, CR 614.1a/614.6 for a plain replacement). "Immediately
    /// afterward" means after the events happened, not mid-loop, and a rider
    /// is unconditional once queued (CR 615.12), so each runs even for a member
    /// whose event was dropped entirely.
    ///
    /// Each one's `ResolutionContext` names the event's subject as the single resolved
    /// target, so a `then` written with `EffectRecipient::Target` acts on the
    /// object *or the player* the replacement was about and one written with
    /// `EffectRecipient::Controller` acts for the effect's own controller. The
    /// actions it proposes **carry the replaced event's applied set**
    /// (`Rider::lineage`, CR 614.5): they are the rest of the replacement's
    /// effect. Events nested inside them are contained and start fresh.
    ///
    /// A player subject becomes an `ObjectOrPlayerId::Player` rather than being
    /// flattened away: Angel of Suffering's "prevent that damage and mill twice
    /// that many cards" mills the player the damage was aimed at.
    fn resolve_riders(&mut self, riders: Vec<crate::engine::replacement::Rider>, ctx: &ActionContext) -> Result<(), String> {
        for rider in riders {
            self.resolve_rider(rider, ctx)?;
        }
        Ok(())
    }

    /// One of [`Self::resolve_riders`].
    fn resolve_rider(
        &mut self,
        rider: crate::engine::replacement::Rider,
        ctx: &ActionContext,
    ) -> Result<(), String> {
        use crate::engine::resolve::ResolutionContext;

        let rctx = ResolutionContext {
            source: rider.source,
            ability_source: None,
            controller: rider.controller,
            generated_by: rider.generated_by,
            // CR 615.5's rider acts on the replaced event's subject, which is
            // one thing and therefore one instance. A draw is replaced by
            // nothing, so no rider has the game for its subject.
            targets: crate::engine::targeting::ChosenTargets::one(rider.subject.into_iter().collect()),
            replaced_event: Some(rider.replaced_event),
            trigger: None,
        };
        let outer = self.rider_lineage.replace(rider.lineage);
        let result = self.resolve_effect(&rider.effect, &rctx, ctx.dp);
        self.rider_lineage = outer;
        result
    }

    /// Convenience wrapper for the most common zone change: caller knows the
    /// destination but doesn't want to hand-roll the `from` lookup.
    ///
    /// This is the intended public path for zone changes. A battlefield
    /// destination is routed to [`Self::propose_entry`], because entering is
    /// the zone change (`GameAction::EnterBattlefield`); every other
    /// destination proposes `GameAction::ZoneChange`. Either way the
    /// replacement pipeline (CR 614) sees the movement. `draw_card` and
    /// `play_land` route through here too, which is why a draw from an empty
    /// library reaches the pipeline at all (CR 121.6a). One production mover
    /// sits below the chokepoint and no more: `cast_spell`'s CR 601.2a move,
    /// in both directions — the permanent `// ALLOW(write, cast-rollback):` exemption, which
    /// is announced at 601.2i once the spell is cast.
    pub fn change_zone(
        &mut self,
        object: ObjectId,
        to: Zone,
        act: ZoneChangeAct,
        ctx: &ActionContext,
    ) -> Result<(), String> {
        let from = self.get_object(object)?.zone;
        if to == Zone::Battlefield {
            if from == Zone::Battlefield {
                // Already there: nothing moves and nothing enters — the same
                // no-op `perform_zone_change` makes of any `from == to`.
                return Ok(());
            }
            let controller = self.default_enter_controller(object)?;
            self.propose_entry(object, Some(from), controller, Some(act), EnterMods::NONE, ctx)?;
            return Ok(());
        }
        self.execute_action(GameAction::ZoneChange { object, from, to, act }, ctx)
    }

    /// Perform the actual state mutation and emit the event.
    ///
    /// Separated from `execute_action` so the replacement pipeline can call it
    /// with the final, possibly-modified action.
    ///
    /// `lineage` is this event's own CR 616.1 applied set, and exactly one arm
    /// reads it — the one that **decomposes**. Every other nested proposal here
    /// is **containment** and takes the fresh set `execute_action` gives it
    /// (`plans/glossary.md`; `replacement-architecture.md` §3.2d).
    fn perform_action(
        &mut self,
        action: GameAction,
        ctx: &ActionContext,
        lineage: &AppliedReplacements,
    ) -> Result<(), String> {
        match action {
            // `unpreventable` is read by the pipeline and by nothing here:
            // CR 615.12 is a fact about which *effects* may prevent this
            // damage, and by the time the event is performed every effect has
            // had its say.
            GameAction::DealDamage { source, source_lki, target, amount, is_combat, unpreventable: _ } => {
                // No 0-amount guard: CR 614.7a's 0 damage is `never_happens`'s, ahead of
                // the pipeline. **CR 120.3's results, each off the target's own type**,
                // so a creature planeswalker gets 120.3c *and* 120.3e; 120.3b/d/g are
                // `backlog.md` §2.6's and 120.3h §2.23's.
                let results = match &target {
                    ObjectOrPlayerId::Object(id) => {
                        if !self.battlefield.contains_key(id) {
                            return Err(format!(
                                "Target object {} not on battlefield", id
                            ));
                        }
                        DamageResults::for_object(self, *id)
                    }
                    ObjectOrPlayerId::Player(_) => DamageResults::PLAYER,
                };

                // > 120.3e Damage dealt to a creature ... causes that much
                // > damage to be marked on that creature.
                //
                // Gated on the type: an object that is neither a creature nor a
                // planeswalker takes no result at all.
                if results.mark_damage
                    && let ObjectOrPlayerId::Object(id) = &target {
                    self.battlefield.get_mut(id).expect("membership checked")
                        .damage_marked += amount as u32;
                }

                apply_deathtouch_flag(self, source, source_lki.as_ref(), &target);
                let excess = match target {
                    ObjectOrPlayerId::Object(id) => {
                        let excess = self.calculate_excess_damage(id, amount);
                        self.reduce_lethal_damage_left(id, amount);
                        excess
                    }
                    ObjectOrPlayerId::Player(_) => 0,
                };

                // CR 903.10a — if a commander deals combat damage to a
                // player, accumulate it per-commander on the damaged player.
                // The 21-damage loss check is the SBA at CR 704.6c.
                if is_combat
                    && let ObjectOrPlayerId::Player(pid) = &target {
                    let is_cmdr = self.objects.get(&source)
                        .map(|o| o.is_commander)
                        .unwrap_or(false);
                    if is_cmdr {
                        let entry = self.get_player_mut(*pid)?
                            .commander_damage_taken
                            .entry(source)
                            .or_insert(0);
                        *entry = entry.saturating_add(amount as u32);
                    }
                }

                let dealt_by = match &source_lki {
                    Some(lki) => lki.object(),
                    None => self.existence_for_record(source)?,
                };
                self.emit_event(GameEvent::DamageDealt {
                    source: dealt_by,
                    source_lki,
                    recipient: target.for_record(self)?,
                    amount,
                    excess,
                    is_combat,
                }, ctx.cause)?;

                // CR 120.3a — **a contained proposal, not a subtraction**, in this
                // damage's batch (CR 120.4c/d) with a fresh applied set (§3.2d): Bloodletter
                // doubles it, a shield spent on the damage does not apply again. Its
                // performer emits `LifeChanged`, naming the damage's source.
                if results.lose_life
                    && let ObjectOrPlayerId::Player(pid) = &target {
                    self.execute_action(
                        GameAction::LoseLife { player: *pid, amount, damage_source: Some(source) },
                        ctx,
                    )?;
                }

                // CR 120.3c, a proposal as any counter change is. `n` is a ceiling
                // (`remove_counters` reports what it took); CR 704.5i does the killing.
                if results.remove_loyalty
                    && let ObjectOrPlayerId::Object(id) = &target {
                    self.execute_action(
                        GameAction::RemoveCounters {
                            subject: ObjectOrPlayerId::Object(*id),
                            counter: CounterKind::Loyalty,
                            n: amount as u32,
                            by: None,
                        },
                        ctx,
                    )?;
                }

                Ok(())
            }

            // CR 121.2's draws one at a time, each its own batch with its riders run
            // before the next (CR 121.6b). `lineage` starts each inner's CR 614.5
            // applied set from the instruction's (§3.2d): two Teferi's Ageless Insights
            // draw four rather than hang. `n == 0` loops zero times.
            GameAction::DrawCards { player, n } => {
                for _ in 0..n {
                    self.execute_actions_decomposing(vec![GameAction::DrawCard { player }], ctx, lineage)?;
                }
                Ok(())
            }

            GameAction::DrawCard { player } => {
                // Delegate to `draw_card`, which handles empty-library flagging
                // (CR 121.6a) and proposes the library→hand move through
                // `change_zone` — so the move is a nested batch member, not a
                // second emitter.
                self.draw_card(player, ctx)?;
                Ok(())
            }

            GameAction::GainLife { player, amount, source } => {
                // Same as `DealDamage` above: CR 119.10 makes a 0-life gain a
                // non-event, so `replacement::never_happens` drops it upstream.
                let old_life = self.get_player(player)?.life_total;
                let p = self.get_player_mut(player)?;
                // An amount has no top (CR 107.1b: "choose a number"), and a
                // life total is signed, so one past its range is its edge.
                p.life_total = p.life_total.saturating_add(i64::try_from(amount).unwrap_or(i64::MAX));
                let new_life = p.life_total;
                self.bump_layer_epoch_if_read(GatedWalkInput::LifeTotals);

                self.emit_event(GameEvent::LifeChanged {
                    player_id: player,
                    old: old_life,
                    new: new_life,
                    source: self.existence_for_record(source).ok(),
                }, ctx.cause)?;

                Ok(())
            }

            GameAction::LoseLife { player, amount, damage_source } => {
                // Stays here, unlike `GainLife`'s: CR 119.10 is written about
                // life *gain* only, and no rule makes a 0 life loss a
                // non-event. A local no-op guard, not CR 614.7a.
                if amount == 0 {
                    return Ok(());
                }
                let old_life = self.get_player(player)?.life_total;
                let p = self.get_player_mut(player)?;
                p.life_total = p.life_total.saturating_sub(i64::try_from(amount).unwrap_or(i64::MAX));
                let new_life = p.life_total;
                self.bump_layer_epoch_if_read(GatedWalkInput::LifeTotals);

                self.emit_event(GameEvent::LifeChanged {
                    player_id: player,
                    old: old_life,
                    new: new_life,
                    // CR 120.3a's loss names the damage's source.
                    source: damage_source.and_then(|source| self.existence_for_record(source).ok()),
                }, ctx.cause)?;

                Ok(())
            }

            // The move and its announcement are `perform_zone_change`'s, which
            // the `EnterBattlefield` arm shares — the log cannot tell which arm
            // moved a card, and must not be able to.
            GameAction::ZoneChange { object, from, to, act } => {
                // Loud: entering is `EnterBattlefield`'s, and a move into the
                // zone here would leave an object with no entity.
                if to == Zone::Battlefield {
                    return Err(format!(
                        "ZoneChange {:?}→Battlefield for {} reached the performer; entering is \
                         proposed as EnterBattlefield, which change_zone routes to",
                        from, object
                    ));
                }
                self.perform_zone_change(object, from, to, act, ctx.cause, lineage.applied())
            }

            GameAction::Untap { object } => {
                // Loud: an untap proposed for something not on the battlefield
                // is a caller bug, not a no-op. The caller checks legality —
                // see `EffectPrimitive::Untap` in resolve.rs and CR 608.2b.
                let entry = self.battlefield.get_mut(&object).ok_or_else(|| {
                    format!("Cannot untap {}: not on the battlefield", object)
                })?;
                // CR 701.26b — only tapped permanents can be untapped — and
                // CR 603.2e makes "becomes untapped" a transition, not a state.
                if !entry.tapped {
                    return Ok(());
                }
                entry.tapped = false;
                self.bump_layer_epoch_if_read(GatedWalkInput::TappedStatus);
                self.emit_event(GameEvent::Untapped { object: self.existence_for_record(object)? }, ctx.cause)?;
                Ok(())
            }

            GameAction::Attach { attachment, host } => {
                // Loud at both ends, like `Tap`: the caller checks CR 608.2b
                // legality and this asserts its precondition. `attach` itself
                // refuses silently, which is right for the state writer and
                // wrong for a performer.
                if !self.battlefield.contains_key(&attachment) {
                    return Err(format!("Cannot attach {}: not on the battlefield", attachment));
                }
                if !self.battlefield.contains_key(&host) {
                    return Err(format!("Cannot attach to {}: not on the battlefield", host));
                }
                let unattached_from = self.battlefield[&attachment].attached_to.and_then(|former| self.object_ref(former));
                // CR 701.3b — already there: the effect does nothing, and
                // nothing "becomes attached" (CR 603.2e's transition rule).
                if self.attach(attachment, host) {
                    // CR 701.3d: leaving the first host is becoming unattached
                    // from it, in the same event and ahead of the attach.
                    if let (Some(former), Some(moved)) = (unattached_from, self.object_ref(attachment)) {
                        self.announce_unattached(moved, former, UnattachRoute::AttachedElsewhere, false, false, ctx.cause)?;
                    }
                    let (attachment, host) = (self.existence_for_record(attachment)?, self.existence_for_record(host)?);
                    self.emit_event(GameEvent::Attached { attachment, host, former_host: unattached_from }, ctx.cause)?;
                }
                Ok(())
            }

            GameAction::Unattach { attachment } => {
                // Loud only for an object that does not exist. One that left
                // the battlefield was unattached by leaving (CR 701.3d), which
                // its move announced.
                if !self.objects.contains_key(&attachment) {
                    return Err(format!("Cannot unattach {}: no such object", attachment));
                }
                let former_host = self.battlefield.get(&attachment).and_then(|entry| entry.attached_to);
                let (Some(former_host), Some(unattached)) =
                    (former_host.and_then(|host| self.object_ref(host)), self.object_ref(attachment))
                else {
                    return Ok(());
                };
                self.detach(attachment);
                self.announce_unattached(unattached, former_host, UnattachRoute::AttachedToNothing, false, false, ctx.cause)
            }

            GameAction::Tap { object } => {
                let entry = self.battlefield.get_mut(&object).ok_or_else(|| {
                    format!("Cannot tap {}: not on the battlefield", object)
                })?;
                // CR 701.26a — only untapped permanents can be tapped — and
                // CR 603.2e makes "becomes tapped" a transition, not a state.
                if entry.tapped {
                    return Ok(());
                }
                entry.tapped = true;
                self.bump_layer_epoch_if_read(GatedWalkInput::TappedStatus);
                self.emit_event(GameEvent::Tapped { object: self.existence_for_record(object)? }, ctx.cause)?;
                Ok(())
            }

            GameAction::BecomeBlocked { attacker } => {
                // CR 603.2e: "becomes blocked" is a transition, so an attacker
                // already blocked, or no longer attacking, becomes nothing.
                let Some(attack) = self.battlefield.get_mut(&attacker).and_then(|entry| entry.attacking.as_mut()) else {
                    return Ok(());
                };
                if attack.is_blocked {
                    return Ok(());
                }
                attack.is_blocked = true;
                self.bump_layer_epoch_if_read(GatedWalkInput::Combat);
                self.emit_event(GameEvent::BecameBlocked { attacker: self.existence_for_record(attacker)? }, ctx.cause)?;
                Ok(())
            }

            // A count of zero is a no-op here and not in `replacement::never_happens`:
            // CR 614.7a is about damage and life gain, and "one or more" is asked by
            // the pattern (`gather::pattern_watches`), so a count a halving took to
            // zero matches nothing further and arrives here.
            GameAction::AddCounters { subject, counter, n, by } => {
                if n == 0 {
                    return Ok(());
                }
                match subject {
                    ObjectOrPlayerId::Object(object) => {
                        if !self.battlefield.contains_key(&object) {
                            return Err(format!(
                                "Cannot put counters on {}: not on the battlefield", object
                            ));
                        }
                        // A CR 122.1 replacement counter files the permanent among
                        // `replacement_counter_holders` in the writer itself.
                        self.add_counters(object, counter, n);
                    }
                    ObjectOrPlayerId::Player(player) => {
                        self.get_player_mut(player)?.add_counters(counter, n);
                    }
                }
                let now = self.counter_count_of(subject, counter);
                let subject = subject.for_record(self)?;
                self.emit_event(GameEvent::CountersPutOn { subject, counter_type: counter, n, by, now }, ctx.cause)?;
                Ok(())
            }

            GameAction::RemoveCounters { subject, counter, n, by } => {
                if n == 0 {
                    return Ok(());
                }
                // CR 609.3 — only as much as possible. Both removers report how
                // many were actually there, and a removal of nothing is not an
                // event: CR 603.2e's transition rule is the same shape the
                // `Tap`/`Untap` arms follow.
                let removed = match subject {
                    ObjectOrPlayerId::Object(object) => {
                        if !self.battlefield.contains_key(&object) {
                            return Err(format!(
                                "Cannot remove counters from {}: not on the battlefield", object
                            ));
                        }
                        self.remove_counters(object, counter, n)
                    }
                    ObjectOrPlayerId::Player(player) => {
                        self.get_player_mut(player)?.remove_counters(counter, n)
                    }
                };
                if removed == 0 {
                    return Ok(());
                }
                let now = self.counter_count_of(subject, counter);
                let subject = subject.for_record(self)?;
                self.emit_event(GameEvent::CountersRemovedFrom { subject, counter_type: counter, n: removed, by, now }, ctx.cause)?;
                Ok(())
            }

            // CR 701.8a — "move it from the battlefield to its owner's graveyard".
            // The **outer** event, which performs nothing of its own: its move was
            // decided with it in phase 1 (`decide_destruction_moves`), and phase 2
            // performs that move right after this arm.
            GameAction::Destroy { object, .. } => {
                // Loud, like `Tap`/`Untap`: destroying something off the battlefield does
                // nothing (CR 701.8b), and CR 608.2b's partial resolution is the caller's
                // check (`CLAUDE.md`); a lenient arm would only hide a future bug.
                if !self.battlefield.contains_key(&object) {
                    return Err(format!(
                        "Cannot destroy {}: not on the battlefield", object
                    ));
                }
                Ok(())
            }

            // CR 614.1c/d's event, and the zone change that entering is. The
            // move is `perform_zone_change`'s; the entity and the entry's
            // announcement are `perform_entry`'s, the only emitter of
            // `GameEvent::PermanentEnteredBattlefield`.
            GameAction::EnterBattlefield { object, from, controller, mods, act } => {
                match (from, act) {
                    (Some(Zone::Battlefield), _) => {
                        return Err(format!(
                            "entry of {} from the battlefield: it is already a permanent",
                            object
                        ));
                    }
                    (Some(from), Some(act)) => {
                        self.perform_zone_change(object, from, Zone::Battlefield, act, ctx.cause, lineage.applied())?;
                    }
                    // A token: created in the zone, so there is no move to
                    // perform (`create_tokens`). What there is to announce is
                    // CR 111.2's first sentence — the token is created — and
                    // its second is `perform_entry`'s.
                    (None, None) => {
                        self.announce_token_created(object, Zone::Battlefield, ctx.cause)?;
                    }
                    (from, act) => {
                        return Err(format!(
                            "entry of {} names from={:?} and act={:?}; a move has both and a \
                             token has neither",
                            object, from, act
                        ));
                    }
                }
                self.perform_entry(object, controller, &mods, ctx.cause)?;
                // CR 303.4f: an Aura entering attached becomes attached as it
                // enters, in this event and after the arrival. CR 303.4h: one
                // that entered as no Aura, Equipment or Fortification enters
                // unattached, and so does one whose object has gone.
                if let Some(host) = mods.attached_to
                    && can_enter_attached(self, object)
                    && self.attach(object, host)
                {
                    let (attachment, host) = (self.existence_for_record(object)?, self.existence_for_record(host)?);
                    self.emit_event(GameEvent::Attached { attachment, host, former_host: None }, ctx.cause)?;
                }
                Ok(())
            }

            // CR 111 / 701.7a — the outer event. The objects, then every
            // entry as one contained batch; `create_tokens` says why.
            GameAction::CreateTokens { defs, controller, attacking } => {
                self.create_tokens(&defs, controller, attacking.as_ref(), ctx)
            }

            // The substituted form of a token's entry: an appearance in a
            // zone that is not the battlefield, announced as the creation it
            // is. `put_token_into` performs; this arm announces.
            GameAction::CreateTokenIn { object, zone } => {
                self.put_token_into(object, zone)?;
                self.announce_token_created(object, zone, ctx.cause)
            }

            GameAction::TokenCeasesToExist { object } => {
                let token = self.get_object(object)?;
                let zone = token.zone;
                if !token.is_token || zone == Zone::Battlefield {
                    return Err(format!("{} cannot cease to exist: CR 704.5d is a token's off the battlefield", object));
                }
                let ended = self.existence_for_record(object)?;
                self.remove_from_zone_collection(object, zone)?;
                self.remove_object(object);
                self.emit_event(GameEvent::TokenCeasedToExist { token: ended }, ctx.cause)?;
                Ok(())
            }

            // --- Turn structure (CR 500, 614.10) ----------------------------
            //
            // Three small performers, each writing the field that makes its unit the
            // one happening and announcing what "at the beginning of" triggers read.
            // Turn-based actions and expiries are separate events (CR 703.4, 500.4)
            // the drainer runs after the proposal survives (`engine::turns`).
            GameAction::BeginTurn { player, turn, extra_turn } => {
                // `begin_turn` is the one writer of a player's turns, so a
                // turn that is skipped starts no CR 302.6 clock and expires no
                // "until your next turn" effect (CR 614.10a).
                self.begin_turn(turn, player);
                self.extra_turn = extra_turn;
                self.priority_player = player;
                self.emit_event(GameEvent::TurnBegin { player, turn_number: turn }, ctx.cause)?;
                Ok(())
            }

            GameAction::BeginPhase { phase, player } => {
                // `Phase::new` would fill in the phase's first step; the step is
                // its own proposal, and a phase whose first step is skipped
                // must not look as though that step is happening.
                self.phase = Phase { phase_type: phase, step: None };
                self.emit_event(GameEvent::PhaseBegin { phase, player }, ctx.cause)?;
                Ok(())
            }

            GameAction::BeginStep { step, player } => {
                self.phase.step = Some(step);
                self.emit_event(GameEvent::StepBegin { step, player }, ctx.cause)?;
                Ok(())
            }

            // CR 701.22a, whole in this arm and proposing nothing: top and bottom are
            // places in one zone (CR 400.1). `looked_at` is what is there, a short
            // library still a scry (701.22d); `n = 0` never arrives (701.22b).
            GameAction::Scry { player, n } => {
                let looked_at: Vec<ObjectId> = self.get_player(player)?.top_of_library(n as usize).collect();
                let k = looked_at.len();
                let source = ctx.cause.resolution().map(|r| r.source);
                let (top, bottom) = ask_scry(ctx.dp, self, player, &looked_at, n, source);

                // Rebuilt rather than rotated, since each group may have been reordered.
                // Bottom-most first is the vector's direction, so each group goes in
                // reversed: element 0 of `top` and `bottom` is the card nearest the top.
                let p = self.get_player_mut(player)?;
                let keep = p.library.len() - k;
                let mut rebuilt: Vec<ObjectId> = Vec::with_capacity(p.library.len());
                rebuilt.extend(bottom.iter().rev().copied());
                rebuilt.extend(p.library[..keep].iter().copied());
                rebuilt.extend(top.iter().rev().copied());
                p.library = rebuilt;

                // CR 701.22d — announced after the process, and announced even
                // when the library had nothing to look at. `k` is Elrond,
                // Master of Healing's count and `n` the instruction's; the
                // two differ exactly when the library was short.
                self.emit_event(GameEvent::Scried {
                    player_id: player,
                    n,
                    looked_at: k as u64,
                }, ctx.cause)?;
                Ok(())
            }

            // CR 701.24a — the one in-game writer of a library's order. Announced
            // even for a library of zero or one cards, which is CR 701.24e's
            // "abilities that trigger when a library is shuffled will still trigger".
            GameAction::ShuffleLibrary { player } => {
                self.get_player(player)?;
                self.shuffle_library(player);
                self.emit_event(GameEvent::LibraryShuffled { player_id: player }, ctx.cause)?;
                Ok(())
            }

            // --- The game's end (CR 104) ------------------------------------
            //
            // Loud on a player who has left: the check gates on `player_lost`, so a
            // second loss is a caller's bug. CR 704.5b's flag is the check's to clear,
            // and CR 104.2a and 104.4a are the batch's, settled after it performs.
            GameAction::PlayerLoses { player } => {
                if !self.in_game(player) {
                    return Err(format!("player {} has already left the game", player));
                }
                self.player_lost[player] = true;
                // A layer condition names only players still in the game, and a loss
                // may move nothing that bumps: nothing at two seats, and nothing of a
                // player who owns nothing at more.
                self.bump_layer_epoch();
                self.emit_event(GameEvent::PlayerLost { player_id: player }, ctx.cause)?;
                // CR 104.3 — a player who loses leaves — and CR 800.4a's four clauses
                // follow here rather than at the next state-based check: "it happens as
                // soon as the player leaves the game". Clause 4's exile is a result of
                // the departure, so its nested batch joins this one (§4.2).
                self.player_left_the_game(player, ctx)
            }

            // CR 104.1 — "immediately". Recorded here and read by everything that
            // asks whether the game is over; a recorded result is never overwritten.
            // CR 104.3f — win and lose at once → lose — has no producer and is
            // recorded, not built.
            GameAction::PlayerWins { player } => {
                if !self.in_game(player) {
                    return Err(format!("player {} has left the game and cannot win it", player));
                }
                self.end_game(GameResult::Winner(player));
                self.emit_event(GameEvent::PlayerWon { player_id: player }, ctx.cause)?;
                Ok(())
            }
            GameAction::GameEndsInADraw => {
                self.end_game(GameResult::Draw);
                self.emit_event(GameEvent::GameEndedInADraw, ctx.cause)?;
                Ok(())
            }

            // CR 106.6a / 106.12b — the pool's one writer. Nothing produced announces
            // nothing, guarded here since no rule makes it no event (unlike
            // `never_happens`'). The record folds restricted atoms into counts by type
            // (CR 106.6), so a doubled restricted Forest logs {G}{G}.
            GameAction::ProduceMana { player, source, mana, special, tapped_for_mana, source_lki } => {
                if mana.iter().all(|(_, n)| *n == 0) && special.is_empty() {
                    return Ok(());
                }
                self.diagnostics.record_mana_production();
                let pool = &mut self.get_player_mut(player)?.mana_pool;
                for (mana_type, n) in &mana {
                    if *n > 0 {
                        pool.add(*mana_type, *n);
                    }
                }
                for atom in &special {
                    pool.add_special(atom.clone());
                }
                self.bump_layer_epoch_if_read(GatedWalkInput::ManaPools);
                let mut announced: Vec<(ManaType, u64)> = Vec::with_capacity(mana.len());
                let units = mana.iter().copied().chain(special.iter().map(|a| (a.mana_type, 1)));
                for (mana_type, n) in units {
                    if n == 0 {
                        continue;
                    }
                    match announced.iter_mut().find(|(t, _)| *t == mana_type) {
                        Some((_, total)) => *total += n,
                        None => announced.push((mana_type, n)),
                    }
                }
                let source = match &source_lki {
                    Some(lki) => lki.object(),
                    None => self.existence_for_record(source)?,
                };
                self.emit_event(GameEvent::ManaAdded {
                    player_id: player,
                    source,
                    mana: announced,
                    tapped_for_mana,
                    source_lki,
                }, ctx.cause)?;
                Ok(())
            }
        }
    }

    /// The one performer of a move between zones: the stale check, the
    /// CR 603.10a frame, `move_object`, and the announcement.
    ///
    /// Shared by the `ZoneChange` arm and the `EnterBattlefield` arm rather
    /// than being the first one's body, because entering is a zone change and
    /// the log must not be able to tell which arm moved a card. `from == to`
    /// performs nothing, and is announced only when a replacement sent the
    /// move back where it was (`GameEvent::SameZoneMove`).
    fn perform_zone_change(
        &mut self,
        object: ObjectId,
        from: Zone,
        to: Zone,
        act: ZoneChangeAct,
        cause: EventCause,
        applied: Option<Arc<[AppliedReplacement]>>,
    ) -> Result<(), String> {
        // Loud: the proposal describes a board, and performing it against a
        // different one is a caller bug. The pipeline matches on `from`, so a
        // stale value is a wrong match, not a cosmetic mismatch.
        let actual = self.get_object(object)?.zone;
        if actual != from {
            return Err(format!(
                "ZoneChange proposed {:?}→{:?} for {}, which is in {:?}",
                from, to, object, actual
            ));
        }
        if from == to {
            if applied.is_none() {
                return Ok(());
            }
            let lki = self.take_captured_lki(object, from);
            return self.announce_same_zone_move(object, from, act, lki, applied, cause);
        }

        let leaving = self.object_ref(object).ok_or_else(|| format!("{object} moved from the {from:?}, and the store has no such object"))?;
        let departure = self.depart(object, from, Some(to));
        self.move_object(object, to)?;
        // CR 400.7f finds the Aura in its owner's graveyard only, so not one a
        // replacement exiled instead: `aura-found-in-graveyard`'s switch
        // (`engineering-practices.md#when-a-ruling-and-the-cr-disagree`), with
        // the same-event half's.
        if cause == EventCause::StateBasedAction(StateBasedAction::AuraAttachedIllegally) && to == Zone::Graveyard {
            self.aura_put_into_graveyard_by_sba(leaving);
        }
        self.announce_zone_change(leaving, from, to, act, departure.frame.clone(), applied, cause)?;
        self.announce_unattached_by_leaving(departure, cause)
    }

    /// **The only emitter of `GameEvent::SameZoneMove`**: a move a replacement
    /// kept in `zone`, which `perform_zone_change` performed by not moving it.
    fn announce_same_zone_move(
        &mut self,
        object: ObjectId,
        zone: Zone,
        act: ZoneChangeAct,
        lki: Option<Lki>,
        applied: Option<Arc<[AppliedReplacement]>>,
        cause: EventCause,
    ) -> Result<(), String> {
        let lki = lki.ok_or_else(|| format!("{object} was kept in the {zone:?} with no frame to announce it by"))?;
        self.emit_event(GameEvent::SameZoneMove { zone, act, applied, lki }, cause)
    }

    /// **The only emitter of `GameEvent::ZoneChange`.** Three callers, each of
    /// which performed the move it announces: [`Self::perform_zone_change`] for
    /// the `ZoneChange` and `EnterBattlefield` arms, and `cast_spell` at
    /// CR 601.2i for the move it made silently at 601.2a — the moment the spell
    /// becomes cast, which is the first moment that move is an event.
    ///
    /// `cause` is named rather than read off the open batch, because the
    /// CR 601.2i announcement is made outside every batch.
    pub(crate) fn announce_zone_change(
        &mut self,
        left: ObjectRef,
        from: Zone,
        to: Zone,
        act: ZoneChangeAct,
        lki: Option<Lki>,
        applied: Option<Arc<[AppliedReplacement]>>,
        cause: EventCause,
    ) -> Result<(), String> {
        let moved = self.get_object(left.id)?;
        let (owner, new_epoch) = (moved.owner, moved.zone_change_epoch);
        let departed = DepartedObject::new(left, owner, lki);
        self.emit_event(GameEvent::ZoneChange { departed, from, to, act, applied, new_epoch }, cause)?;
        Ok(())
    }

    /// **The only emitter of `GameEvent::Unattached`**, whose callers each
    /// performed the unattach they announce (CR 701.3d).
    pub(crate) fn announce_unattached(
        &mut self,
        attachment: ObjectRef,
        former_host: ObjectRef,
        route: UnattachRoute,
        attachment_left: bool,
        former_host_left: bool,
        cause: EventCause,
    ) -> Result<(), String> {
        self.emit_event(GameEvent::Unattached { attachment, former_host, route, attachment_left, former_host_left }, cause)?;
        Ok(())
    }

    /// **The only emitter of `GameEvent::TokenCreated`.** Two callers, each
    /// of which performed the placement it announces: the `EnterBattlefield`
    /// arm for a token entering, and the `CreateTokenIn` arm for a token
    /// created anywhere else. `owner` is CR 111.2's — the player who created
    /// it — and the definition is the one its creation made it from.
    pub(crate) fn announce_token_created(
        &mut self,
        object: ObjectId,
        zone: Zone,
        cause: EventCause,
    ) -> Result<(), String> {
        let owner = self.get_object(object)?.owner;
        let definition = self
            .tokens_being_created
            .get(&object)
            .map(Arc::clone)
            .ok_or_else(|| format!("{object} is announced as a token no creation made"))?;
        self.emit_event(GameEvent::TokenCreated { token: self.existence_for_record(object)?, owner, zone, definition }, cause)?;
        Ok(())
    }

    /// CR 614.1c's entry of a card as a proposal, or `None` where a rule
    /// refuses it ([`Self::entry_is_refused_by_a_rule`]). A token's is
    /// [`Self::create_tokens`]', which asks the rules once a run.
    ///
    /// It carries CR 110.5b's default and nothing else. What the rules give an
    /// object as it enters beyond that is an ability of the object (CR 306.5b's
    /// loyalty), which the pipeline gathers like any other (`layers::intrinsic`).
    pub(crate) fn entry_proposal(
        &mut self,
        object: ObjectId,
        from: Option<Zone>,
        controller: PlayerId,
        act: Option<ZoneChangeAct>,
    ) -> Option<GameAction> {
        if self.entry_is_refused_by_a_rule(object, controller) {
            return None;
        }
        Some(GameAction::EnterBattlefield { object, from, controller, mods: EnterMods::NONE, act })
    }

    /// Whether a rule refuses `object` entering under `controller`, ahead of
    /// any event.
    ///
    /// CR 800.4b — "if an object would be put onto the battlefield ... under
    /// the control of a player who has left the game, that object remains in
    /// its current zone". A rule, checked at the site like CR 508.8's and
    /// CR 800.4k's: there is no event here for a replacement effect to see.
    /// CR 304.4 and 307.4 are two more: an instant or a sorcery remains in its
    /// previous zone, and a token copy of one is never created (CR 111.5).
    fn entry_is_refused_by_a_rule(&self, object: ObjectId, controller: PlayerId) -> bool {
        use crate::types::card_types::CardType;
        if self.left_a_multiplayer_game(controller) {
            return true;
        }
        let types = crate::oracle::characteristics::get_effective_types(self, object);
        types.contains(&CardType::Instant) || types.contains(&CardType::Sorcery)
    }

    /// CR 111.8 — whether `action` moves a token that is off the battlefield.
    /// Such a token has left it, or was made elsewhere by a replacement
    /// (`CreateTokenIn`). 111.8 names only the first; the second is held
    /// too, since it ceases to exist at the next state-based check either
    /// way (111.7).
    fn moves_a_token_not_on_the_battlefield(&self, action: &GameAction) -> bool {
        match action {
            GameAction::ZoneChange { object, .. } | GameAction::EnterBattlefield { object, .. } => {
                self.objects.get(object).is_some_and(|o| o.is_token && o.zone != Zone::Battlefield)
            }
            _ => false,
        }
    }

    /// Propose CR 614.1c's entry — the one proposal for a card entering the
    /// battlefield, from `from`. (A token's entry is proposed by
    /// [`Self::create_tokens`], as a member of its creation's batch.)
    /// `instructed` is what the effect putting it there says about how it
    /// enters, which joins what the rules give the entry, ahead of any
    /// replacement (CR 614.1c): an Aura spell's host (CR 303.4f).
    ///
    /// Returns whether the entry was performed. `false` means the pipeline
    /// dropped it — CR 614.6, or a CR 614.17d "can't enter" — or CR 800.4b
    /// refused it, and the object is where it was, with nothing moved and
    /// nothing announced. An entry *substituted* by a zone change (Containment
    /// Priest's "exile it instead") was performed as that zone change and is
    /// `true`; a caller that needs to know where the card ended up asks the
    /// card (`resolve_top_of_stack`, CR 608.3e).
    pub(crate) fn propose_entry(
        &mut self,
        object: ObjectId,
        from: Option<Zone>,
        controller: PlayerId,
        act: Option<ZoneChangeAct>,
        instructed: EnterMods,
        ctx: &ActionContext,
    ) -> Result<bool, String> {
        let Some(mut entry) = self.entry_proposal(object, from, controller, act) else {
            return Ok(false);
        };
        if let GameAction::EnterBattlefield { mods, .. } = &mut entry {
            mods.merge(&instructed);
        }
        let performed = self.execute_actions(vec![entry], ctx)?;
        Ok(!performed.is_empty())
    }

    /// CR 508.4: a permanent put onto the battlefield attacking attacks what
    /// its controller chooses as it enters, once CR 616.1 has settled who
    /// that is: only of an attacking player during combat, since nothing else
    /// ever attacks (CR 506.2, 506.3b), and with one candidate answered
    /// unasked; the entry's performer checks the rest.
    fn decide_entry_attacks(&self, group: &mut [BatchMember], ctx: &ActionContext) {
        for member in group.iter_mut() {
            let Some(GameAction::EnterBattlefield { object, controller, mods, .. }) = &mut member.event else { continue };
            let Some(attack) = &mut mods.attacking else { continue };
            if attack.candidates.is_empty() || self.phase.phase_type != PhaseType::Combat || *controller != self.active_player {
                continue;
            }
            let chosen = ask_choose_what_entering_creature_attacks(ctx.dp, self, *controller, *object, &attack.candidates);
            attack.candidates = vec![chosen];
        }
    }

    /// The `CreateTokens` performer: the objects, then their entries as **one
    /// batch**.
    ///
    /// Each token is created in the battlefield zone with no entity and in no
    /// collection — the state the look-ahead frame's membership gate reads as
    /// "entering" and CR 704.5d reads as "on the battlefield" — and its entry
    /// carries no `from` and no cause. CR 110.2b's default controller is the
    /// player the creating effect gave it to, who is already its owner
    /// (CR 111.2); passed explicitly because a token never passed through the
    /// stack and so is never `GameState::resolving`.
    ///
    /// The entries are **contained** events (`replacement-architecture.md`
    /// §3.2d): one `execute_actions`, joining this batch's id, each with a
    /// fresh applied set. That order is CR 616.1g — "the second effect can't
    /// be chosen until after the first effect has been chosen" — read as the
    /// order of two loops: a doubler applied to the creation has been applied
    /// before any entry exists, and it is not offered again at one. And it is
    /// `codebase-state.md` item 46's plural entry: every member is decided
    /// against the board before any of them entered (CR 614.12), which is
    /// what "can't apply to any other permanent entering at the same time"
    /// means for a printed card.
    ///
    /// A member that did not perform — dropped by a "can't enter" (CR 614.17d)
    /// or by a `Prevent` — is CR 111.5's "the token is not created": the
    /// object goes, and un-creating it is no more an event than `add_object`
    /// was. A *substituted* member was created somewhere else
    /// (`CreateTokenIn`) and stays. The outer event is reported as decided
    /// whichever way its members went, on `DrawCards`' precedent against an
    /// empty library; the log counts creations by `TokenCreated`.
    fn create_tokens(
        &mut self,
        defs: &[TokenDefinition],
        controller: PlayerId,
        attacking: Option<&EntersAttackingCandidates>,
        ctx: &ActionContext,
    ) -> Result<(), String> {
        // One `Arc<CardData>` and one definition per run of equal defs: a
        // doubled creation repeats each def in place, and the repeats share
        // one printed text, which is what a token's CR 614.12 frame is shared
        // by (`shared_entering_frame`).
        let mut lowered: Option<(&TokenDefinition, std::sync::Arc<crate::objects::card_data::CardData>, Arc<TokenDefinition>)> =
            None;
        let mut run_is_refused = false;
        let mut ids = Vec::with_capacity(defs.len());
        let mut definitions = IdMap::new();
        let mut entries = Vec::with_capacity(defs.len());
        for def in defs {
            let opens_a_run = !lowered.as_ref().is_some_and(|(seen, ..)| *seen == def);
            let (data, definition) = match &lowered {
                Some((_, data, definition)) if !opens_a_run => (data.clone(), Arc::clone(definition)),
                _ => {
                    let (data, definition) = (def.card_data(), Arc::new(def.clone()));
                    lowered = Some((def, data.clone(), Arc::clone(&definition)));
                    (data, definition)
                }
            };
            // CR 111.2 — a token's owner is the controller of the effect that created
            // it, and `is_token` (CR 111.1) is what CR 704.5d and `ObjectFilter::Token`
            // read. Both set before it reaches the battlefield, since
            // `register_static_effects` runs inside `perform_entry`.
            let mut obj = GameObject::new(data, controller, Zone::Battlefield);
            obj.is_token = true;
            let id = self.add_object(obj);
            ids.push(id);
            definitions.insert(id, definition);
            // Asked once a run, since a walk reads nothing that tells equal
            // tokens apart (`shared_entering_frame`).
            if opens_a_run {
                run_is_refused = self.entry_is_refused_by_a_rule(id, controller);
            }
            if self.audit_is_on() {
                let walked = self.unobserved(|| self.entry_is_refused_by_a_rule(id, controller));
                assert_shortcut_agrees("a run's token entry", || format!("{id:?}"), vec![run_is_refused.to_string()], vec![walked.to_string()]);
            }
            if !run_is_refused {
                let mut mods = EnterMods::NONE;
                // "Create a tapped …" is the creating effect's own word on
                // how the token enters, so it joins what the rules give the
                // entry, ahead of any replacement (CR 614.1c).
                if def.enters_tapped {
                    mods.merge(&EnterMods::tapped());
                }
                // "... and attacking" is its word too (CR 508.4).
                if let Some(word) = &def.enters_attacking {
                    let candidates = match (attacking, word) {
                        (Some(read), _) => read.candidates.clone(),
                        (None, EntersAttacking::Chosen) => self.what_can_be_attacked(),
                        (None, EntersAttacking::Player { .. } | EntersAttacking::SameAs(_)) => Vec::new(),
                    };
                    mods.merge(&EnterMods { attacking: Some(Box::new(EntersAttackingCandidates { candidates })), ..EnterMods::NONE });
                }
                entries.push(GameAction::EnterBattlefield { object: id, from: None, controller, mods, act: None });
            }
        }
        let outer = std::mem::replace(&mut self.tokens_being_created, definitions);
        let performed = self.execute_actions(entries, ctx);
        self.tokens_being_created = outer;
        let created: IdSet<ObjectId> = performed?
            .iter()
            .filter_map(|a| match a {
                GameAction::EnterBattlefield { object, .. }
                | GameAction::CreateTokenIn { object, .. } => Some(*object),
                _ => None,
            })
            .collect();
        for id in ids {
            if !created.contains(&id) {
                self.remove_object(id);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::place_on_battlefield;
    use super::*;
    use crate::test_support::test_ctx;
    use crate::types::ids::ObjectOrPlayerId;
    use crate::objects::card_data::CardDataBuilder;
    use crate::objects::object::GameObject;
    use crate::types::card_types::*;
    use crate::types::keywords::FlagKeyword;
    use crate::types::mana::ManaType;

    fn setup_game_with_creature() -> (GameState, ObjectId) {
        let mut game = GameState::new(2, 20);
        game.record_events();

        let bears = CardDataBuilder::new("Grizzly Bears")
            .mana_cost(crate::types::mana::ManaCost::build(&[ManaType::Green], 1))
            .color(crate::types::colors::Color::Green)
            .card_type(CardType::Creature)
            .subtype(Subtype::Creature(CreatureType::Bear))
            .power_toughness(2, 2)
            .build();

        // `place_bare`, not `place_on_battlefield`: entering the battlefield is
        // an event now (CR 614.1c), and every assertion below counts the events
        // the *action under test* emitted. A fixture that announces itself is
        // the reason `test_support` keeps the two idioms apart.
        let id = crate::test_support::place_bare(&mut game, bears, 0);

        (game, id)
    }

    fn tap_events(game: &GameState) -> Vec<&'static str> {
        game.recorded_events().events().filter_map(|e| match e {
            GameEvent::Tapped { .. } => Some("tapped"),
            GameEvent::Untapped { .. } => Some("untapped"),
            _ => None,
        }).collect()
    }

    #[test]
    fn test_tap_emits_only_on_the_transition() {
        let (mut game, bears_id) = setup_game_with_creature();

        game.execute_action(GameAction::Tap { object: bears_id }, &test_ctx()).unwrap();
        assert!(game.battlefield.get(&bears_id).unwrap().tapped);
        assert_eq!(tap_events(&game), vec!["tapped"]);

        // CR 701.26a: only untapped permanents can be tapped. CR 603.2e: the
        // trigger event is the *change*, so a redundant tap announces nothing.
        game.execute_action(GameAction::Tap { object: bears_id }, &test_ctx()).unwrap();
        assert!(game.battlefield.get(&bears_id).unwrap().tapped);
        assert_eq!(tap_events(&game), vec!["tapped"], "a redundant tap is not a second event");
    }

    #[test]
    fn test_untap_emits_only_on_the_transition() {
        let (mut game, bears_id) = setup_game_with_creature();

        // Already untapped — CR 701.26b, nothing to untap, nothing announced.
        game.execute_action(GameAction::Untap { object: bears_id }, &test_ctx()).unwrap();
        assert!(tap_events(&game).is_empty());

        game.battlefield.get_mut(&bears_id).unwrap().tapped = true;
        game.execute_action(GameAction::Untap { object: bears_id }, &test_ctx()).unwrap();
        assert!(!game.battlefield.get(&bears_id).unwrap().tapped);
        assert_eq!(tap_events(&game), vec!["untapped"]);
    }

    #[test]
    fn test_tap_and_untap_are_loud_off_the_battlefield() {
        let (mut game, bears_id) = setup_game_with_creature();
        game.battlefield.remove(&bears_id);

        // Previously a silent no-op, against the loud-lowering doctrine. The
        // caller checks legality (CR 608.2b partial resolution); the performer
        // asserts its precondition.
        assert!(game.execute_action(GameAction::Tap { object: bears_id }, &test_ctx()).is_err());
        assert!(game.execute_action(GameAction::Untap { object: bears_id }, &test_ctx()).is_err());
        assert!(tap_events(&game).is_empty());
    }

    #[test]
    fn test_execute_deal_damage_to_creature() {
        let (mut game, bears_id) = setup_game_with_creature();

        game.execute_action(GameAction::DealDamage {
            source: bears_id,
            target: ObjectOrPlayerId::Object(bears_id),
            amount: 3,
            is_combat: false,
            unpreventable: false,
            source_lki: None,
        }, &test_ctx()).unwrap();

        assert_eq!(game.battlefield.get(&bears_id).unwrap().damage_marked, 3);
        // Should have emitted a DamageDealt event
        assert_eq!(game.recorded_events().len(), 1);
    }

    #[test]
    fn test_execute_deal_damage_to_player() {
        let (mut game, bears_id) = setup_game_with_creature();

        game.execute_action(GameAction::DealDamage {
            source: bears_id,
            target: ObjectOrPlayerId::Player(1),
            amount: 3,
            is_combat: false,
            unpreventable: false,
            source_lki: None,
        }, &test_ctx()).unwrap();

        assert_eq!(game.players[1].life_total, 17);
        // DamageDealt + LifeChanged
        assert_eq!(game.recorded_events().len(), 2);
    }

    #[test]
    fn test_execute_zero_damage_is_noop() {
        let (mut game, bears_id) = setup_game_with_creature();

        game.execute_action(GameAction::DealDamage {
            source: bears_id,
            target: ObjectOrPlayerId::Player(1),
            amount: 0,
            is_combat: false,
            unpreventable: false,
            source_lki: None,
        }, &test_ctx()).unwrap();

        assert_eq!(game.players[1].life_total, 20);
        assert_eq!(game.recorded_events().len(), 0);
    }

    #[test]
    fn test_execute_gain_life() {
        let (mut game, bears_id) = setup_game_with_creature();

        game.execute_action(GameAction::GainLife {
            player: 0,
            amount: 5,
            source: bears_id,
        }, &test_ctx()).unwrap();

        assert_eq!(game.players[0].life_total, 25);
        assert_eq!(game.recorded_events().len(), 1);
    }

    #[test]
    fn test_execute_lose_life() {
        let (mut game, _bears_id) = setup_game_with_creature();

        game.execute_action(GameAction::LoseLife {
            player: 0,
            amount: 3,
            damage_source: None,
        }, &test_ctx()).unwrap();

        assert_eq!(game.players[0].life_total, 17);
        assert_eq!(game.recorded_events().len(), 1);
    }

    #[test]
    fn test_execute_untap() {
        let (mut game, bears_id) = setup_game_with_creature();
        game.battlefield.get_mut(&bears_id).unwrap().tapped = true;

        game.execute_action(GameAction::Untap {
            object: bears_id,
        }, &test_ctx()).unwrap();

        assert!(!game.battlefield.get(&bears_id).unwrap().tapped);
    }

    // --- Lifelink tests (4h) ---

    fn setup_game_with_lifelink_creature() -> (GameState, ObjectId) {
        let mut game = GameState::new(2, 20);
        game.record_events();

        let data = CardDataBuilder::new("Lifelink Creature")
            .mana_cost(crate::types::mana::ManaCost::build(&[ManaType::White], 1))
            .color(crate::types::colors::Color::White)
            .card_type(CardType::Creature)
            .power_toughness(2, 3)
            .flag_keyword(FlagKeyword::Lifelink)
            .build();

        let obj = GameObject::new(data, 0, Zone::Battlefield);
        let id = game.add_object(obj);
        place_on_battlefield(&mut game, id, 0, &EnterMods::NONE);

        (game, id)
    }

    #[test]
    fn test_lifelink_combat_damage_gains_life() {
        let (mut game, lifelinker) = setup_game_with_lifelink_creature();

        game.execute_action(GameAction::DealDamage {
            source: lifelinker,
            target: ObjectOrPlayerId::Player(1),
            amount: 2,
            is_combat: true,
            unpreventable: false,
            source_lki: None,
        }, &test_ctx()).unwrap();

        // Player 1 took 2 damage: 20 - 2 = 18
        assert_eq!(game.players[1].life_total, 18);
        // Player 0 (controller) gained 2 life: 20 + 2 = 22
        assert_eq!(game.players[0].life_total, 22);
    }

    #[test]
    fn test_lifelink_noncombat_damage_gains_life() {
        let (mut game, lifelinker) = setup_game_with_lifelink_creature();

        game.execute_action(GameAction::DealDamage {
            source: lifelinker,
            target: ObjectOrPlayerId::Player(1),
            amount: 3,
            is_combat: false,
            unpreventable: false,
            source_lki: None,
        }, &test_ctx()).unwrap();

        assert_eq!(game.players[1].life_total, 17);
        assert_eq!(game.players[0].life_total, 23);
    }

    #[test]
    fn test_no_lifelink_no_life_gain() {
        let (mut game, bears_id) = setup_game_with_creature(); // no lifelink

        game.execute_action(GameAction::DealDamage {
            source: bears_id,
            target: ObjectOrPlayerId::Player(1),
            amount: 2,
            is_combat: true,
            unpreventable: false,
            source_lki: None,
        }, &test_ctx()).unwrap();

        assert_eq!(game.players[1].life_total, 18);
        // Player 0 should NOT have gained life
        assert_eq!(game.players[0].life_total, 20);
    }

    // --- LifeChanged's source field ---

    #[test]
    fn test_life_changed_event_includes_source() {
        // Deal combat damage with a lifelink creature; the resulting
        // LifeChanged events should carry the creature as source.
        let (mut game, lifelinker) = setup_game_with_lifelink_creature();

        game.execute_action(GameAction::DealDamage {
            source: lifelinker,
            target: ObjectOrPlayerId::Player(1),
            amount: 2,
            is_combat: true,
            unpreventable: false,
            source_lki: None,
        }, &test_ctx()).unwrap();

        // Events: DamageDealt, LifeChanged (damage to P1), LifeChanged (the
        // lifelink gain for P0, which the batch proposes once its damage has
        // all been dealt, CR 702.15e).
        let life_events: Vec<_> = game.recorded_events().events().filter_map(|e| {
            if let GameEvent::LifeChanged { player_id, old, new, source, .. } = e {
                Some((*player_id, *old, *new, source.map(|source| source.id)))
            } else {
                None
            }
        }).collect();

        assert_eq!(life_events.len(), 2);

        // P1 lost 2 life from the damage
        let (pid, old, new, src) = life_events[0];
        assert_eq!(pid, 1);
        assert_eq!(old, 20);
        assert_eq!(new, 18);
        assert_eq!(src, Some(lifelinker));

        // P0 gained 2 life from lifelink
        let (pid, old, new, src) = life_events[1];
        assert_eq!(pid, 0);
        assert_eq!(old, 20);
        assert_eq!(new, 22);
        assert_eq!(src, Some(lifelinker));
    }

    #[test]
    fn test_simultaneous_lifelink() {
        // Two lifelink creatures deal damage; each produces its own LifeChanged event.
        let mut game = GameState::new(2, 20);
        game.record_events();

        let make_lifelinker = |game: &mut GameState, name: &str| -> ObjectId {
            let data = CardDataBuilder::new(name)
                .mana_cost(crate::types::mana::ManaCost::build(&[ManaType::White], 1))
                .color(crate::types::colors::Color::White)
                .card_type(CardType::Creature)
                .power_toughness(2, 2)
                .flag_keyword(FlagKeyword::Lifelink)
                .build();
            let obj = GameObject::new(data, 0, Zone::Battlefield);
            let id = game.add_object(obj);
            place_on_battlefield(game, id, 0, &EnterMods::NONE);
            id
        };

        let creature_a = make_lifelinker(&mut game, "Lifelinker A");
        let creature_b = make_lifelinker(&mut game, "Lifelinker B");

        // Both deal combat damage to opponent
        game.execute_action(GameAction::DealDamage {
            source: creature_a,
            target: ObjectOrPlayerId::Player(1),
            amount: 2,
            is_combat: true,
            unpreventable: false,
            source_lki: None,
        }, &test_ctx()).unwrap();
        game.execute_action(GameAction::DealDamage {
            source: creature_b,
            target: ObjectOrPlayerId::Player(1),
            amount: 2,
            is_combat: true,
            unpreventable: false,
            source_lki: None,
        }, &test_ctx()).unwrap();

        // P1 took 4 total damage
        assert_eq!(game.players[1].life_total, 16);
        // P0 gained 4 total life from lifelink
        assert_eq!(game.players[0].life_total, 24);

        // Collect all LifeChanged events for P0 (lifelink gains)
        let lifelink_gains: Vec<_> = game.recorded_events().events().filter_map(|e| {
            if let GameEvent::LifeChanged { player_id: 0, source, .. } = e {
                Some(source.map(|source| source.id))
            } else {
                None
            }
        }).collect();

        assert_eq!(lifelink_gains.len(), 2);
        assert_eq!(lifelink_gains[0], Some(creature_a));
        assert_eq!(lifelink_gains[1], Some(creature_b));
    }

    // --- Commander damage tracking (CR 903.10a) ---

    fn setup_game_with_commander() -> (GameState, ObjectId) {
        let mut game = GameState::new(2, 40);

        let general = CardDataBuilder::new("Test General")
            .mana_cost(crate::types::mana::ManaCost::build(&[ManaType::Red], 2))
            .color(crate::types::colors::Color::Red)
            .card_type(CardType::Creature)
            .supertype(crate::types::card_types::Supertype::Legendary)
            .power_toughness(4, 4)
            .build();

        let mut obj = GameObject::new(general, 0, Zone::Battlefield);
        obj.is_commander = true;
        let id = game.add_object(obj);
        place_on_battlefield(&mut game, id, 0, &EnterMods::NONE);

        (game, id)
    }

    #[test]
    fn test_commander_combat_damage_accumulates() {
        let (mut game, cmdr) = setup_game_with_commander();

        game.execute_action(GameAction::DealDamage {
            source: cmdr,
            target: ObjectOrPlayerId::Player(1),
            amount: 4,
            is_combat: true,
            unpreventable: false,
            source_lki: None,
        }, &test_ctx()).unwrap();

        assert_eq!(game.players[1].life_total, 36);
        assert_eq!(game.players[1].commander_damage_taken.get(&cmdr).copied(), Some(4));
    }

    #[test]
    fn test_commander_combat_damage_stacks_across_hits() {
        let (mut game, cmdr) = setup_game_with_commander();

        for _ in 0..3 {
            game.execute_action(GameAction::DealDamage {
                source: cmdr,
                target: ObjectOrPlayerId::Player(1),
                amount: 7,
                is_combat: true,
                unpreventable: false,
                source_lki: None,
            }, &test_ctx()).unwrap();
        }

        // 3 × 7 = 21 — triggers the loss SBA when checked.
        assert_eq!(game.players[1].commander_damage_taken.get(&cmdr).copied(), Some(21));
    }

    #[test]
    fn test_commander_noncombat_damage_not_tracked() {
        // CR 903.10a applies only to combat damage.
        let (mut game, cmdr) = setup_game_with_commander();

        game.execute_action(GameAction::DealDamage {
            source: cmdr,
            target: ObjectOrPlayerId::Player(1),
            amount: 4,
            is_combat: false,
            unpreventable: false,
            source_lki: None,
        }, &test_ctx()).unwrap();

        assert_eq!(game.players[1].life_total, 36);
        assert!(!game.players[1].commander_damage_taken.contains_key(&cmdr));
    }

    #[test]
    fn test_noncommander_combat_damage_not_tracked() {
        // Only sources flagged `is_commander` contribute.
        let (mut game, bears_id) = setup_game_with_creature();

        game.execute_action(GameAction::DealDamage {
            source: bears_id,
            target: ObjectOrPlayerId::Player(1),
            amount: 2,
            is_combat: true,
            unpreventable: false,
            source_lki: None,
        }, &test_ctx()).unwrap();

        assert!(!game.players[1].commander_damage_taken.contains_key(&bears_id));
    }

    #[test]
    fn test_commander_damage_per_source_not_shared() {
        // Each commander accumulates its own counter on the damaged player.
        let mut game = GameState::new(2, 40);

        let build_cmdr = |game: &mut GameState, name: &str| -> ObjectId {
            let data = CardDataBuilder::new(name)
                .card_type(CardType::Creature)
                .supertype(crate::types::card_types::Supertype::Legendary)
                .power_toughness(3, 3)
                .build();
            let mut obj = GameObject::new(data, 0, Zone::Battlefield);
            obj.is_commander = true;
            let id = game.add_object(obj);
            place_on_battlefield(game, id, 0, &EnterMods::NONE);
            id
        };

        let cmdr_a = build_cmdr(&mut game, "General A");
        let cmdr_b = build_cmdr(&mut game, "General B");

        game.execute_action(GameAction::DealDamage {
            source: cmdr_a, target: ObjectOrPlayerId::Player(1), amount: 3, is_combat: true, unpreventable: false,
            source_lki: None,
        }, &test_ctx()).unwrap();
        game.execute_action(GameAction::DealDamage {
            source: cmdr_b, target: ObjectOrPlayerId::Player(1), amount: 3, is_combat: true, unpreventable: false,
            source_lki: None,
        }, &test_ctx()).unwrap();

        assert_eq!(game.players[1].commander_damage_taken.get(&cmdr_a).copied(), Some(3));
        assert_eq!(game.players[1].commander_damage_taken.get(&cmdr_b).copied(), Some(3));
    }

    #[test]
    fn test_lose_life_event_has_no_source() {
        // LoseLife (e.g., paying life as a cost) has no source object.
        let (mut game, _) = setup_game_with_creature();

        game.execute_action(GameAction::LoseLife {
            player: 0,
            amount: 3,
            damage_source: None,
        }, &test_ctx()).unwrap();

        let life_events: Vec<_> = game.recorded_events().events().filter_map(|e| {
            if let GameEvent::LifeChanged { source, .. } = e {
                Some(source.map(|source| source.id))
            } else {
                None
            }
        }).collect();

        assert_eq!(life_events.len(), 1);
        assert_eq!(life_events[0], None);
    }

    /// The nesting guard is loud and names the invariant it stands for. With
    /// every nested batch carrying its lineage nothing legitimate reaches it,
    /// so the test sets the depth by hand rather than building a chain.
    #[test]
    fn a_batch_nested_past_the_limit_is_an_error_not_a_draw() {
        let (mut game, bears) = setup_game_with_creature();
        game.nesting.batch_depth = BATCH_NESTING_LIMIT;

        let err = game
            .execute_action(GameAction::Tap { object: bears }, &test_ctx())
            .unwrap_err();

        assert!(err.contains("nested"), "{err}");
        assert!(game.result.is_none(), "an engine loop is an error, never a rules answer");
    }
}
