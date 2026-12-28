//! The board-wide sequential pass — CR 613.3, 613.6, 613.7 and 604.2 applied
//! the way the CR states them (`layers-architecture.md` §13b).
//!
//! CR 613 applies a layer to the whole board at once: each application's
//! reads — whether the ability generating it still exists, who "you" is, what
//! it applies to, what a count comes to — see everything applied *earlier in
//! the same layer*. Humility beside Citanul Hierophants is the board in the
//! pool that needs it: the grant's CR 604.2 existence check has to see
//! Humility's strip, applied earlier in layer 6, or a creature under Humility
//! taps for {G}.
//!
//! One [`Board`] is one pass: the working set, one live frame per member,
//! advanced layer by layer. The unit of ordering inside a layer is an
//! [`Application`] — one effect's rows in the layer, one member's own CDA,
//! or one of its counters — sorted once on a key that is CR 613.3 and
//! CR 613.7c read together, and then applied in CR 613.8's order: the
//! key's, except that an application waits for anything it depends on, the
//! dependencies being decided against the live board and re-decided after
//! every application (`resolve_order_within_layer`). "Depends on" is
//! CR 613.8a(b) read literally — would applying the other change this one's
//! existence, what it applies to, or what it does — answered by a static
//! check on the frame fields each reads and writes (`Channels`) and, for the
//! pairs that leaves, by applying the other under a journal and looking
//! (`depends_on`).
//!
//! **What is a member: every object some row can reach**, read off the
//! `ObjectSet` variants. `Filter` rows reach the zones they name; `Host` rows
//! reach a permanent; `ThisObjectOnly` rows reach their source, wherever it is
//! (Grist, the Hunger Tide is a creature card in a hand); `Fixed` rows name
//! what they name, anywhere. So: every battlefield entity, then the
//! look-ahead's entering object, then whatever `Fixed` rows name and the
//! sources that join, then the public zones filter rows reach.
//!
//! **A library or a hand a row reaches is left out** (`left_out_zones`).
//! Nothing in a pass reads a card there unless it is a source that joins, so
//! the pass notes what it found about each row reaching the zone, and a card
//! there is walked alone with those notes when something asks
//! (`layers-architecture.md` §13e). Everything else keeps a walk of its own
//! that applies only its CDAs (CR 604.3, all zones) and reads a member's
//! frame from the live board when nested inside a pass, or from the memo
//! otherwise (`compute::compute_non_member`).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::ops::{BitOr, BitOrAssign, Deref};
use std::sync::Arc;

use crate::types::history::ObjectFact;
use crate::engine::layers::cda;
use crate::engine::layers::condition;
use crate::engine::layers::explain::{AppliedBy, RecordedStep, Recorder, StepResult};
use crate::engine::layers::compute::{
    apply_resolved, base_controller, compute_non_member, object_matches_filter,
    resolve_modification, seed_frame, FilterPlayers, Resolved, LAYER_ORDER,
};
use crate::engine::layers::lookahead::Lookahead;
use crate::engine::layers::types::*;
use crate::state::battlefield::{EnteredAs, PermanentState};
use crate::state::game_state::GameState;
use crate::types::card_types::Subtype;
use crate::types::effects::{
    ObjectSet, AmountExpr, CharacteristicChange, Condition, CounterKind, ObjectFilter, ObjectValue, PlayerFact, PlayerRef,
    };
use crate::types::ids::{AbilityId, IdCollection, IdMap, IdSet, ObjectId, PlayerId};
use crate::types::keywords::FlagKeyword;
use crate::types::zones::{Zone, ZoneSet};
use crate::state::layer_memo::{GatedInputs, GatedWalkInput};

/// One pass's state: the working set and its live frames.
///
/// Also the read-side view every evaluator takes. The two ways to hold one:
/// **live**, inside a pass, where a member's frame is the map's; and
/// **settled**, for a top-level non-member query, where there are no live
/// frames and a member's frame is the memo's (`compute_characteristics`).
/// The evaluators ask [`Board::frame_of`] and never care which.
pub(super) struct Board<'l> {
    /// Members in walk order: battlefield entities by CR 613.7 timestamp,
    /// then the entering object, then `Fixed`-named objects and joining
    /// sources in row order, then the objects a zone-reaching row names, in
    /// their zones' own order.
    members: Vec<ObjectId>,
    /// How many of `members`, from the front, are battlefield entities —
    /// the prefix a count over the battlefield enumerates (§5b's boundary:
    /// the entering object is visible to filters and invisible to counts).
    ///
    /// **Named for the battlefield because it must keep meaning it.** Every
    /// CR-level count the walk makes slices this prefix, so a member appended
    /// anywhere but after it joins every "creatures you control" count in the
    /// game — which is what a zone-reaching row would otherwise do to a
    /// graveyard card. `entities` and not `objects`: CR 109.1's "object"
    /// spans every zone, which is exactly what this excludes.
    battlefield_entities: usize,
    frames: IdMap<ObjectId, EffectiveCharacteristics>,
    live: bool,
    /// CR 613.6 — the set of members a CR-level effect first applied to,
    /// which its later-layer rows apply to without re-running the filter or
    /// the existence check. Keyed by `EffectGroup`, not `EffectId`: March of
    /// the Machines is two rows and one effect.
    started: HashMap<EffectGroup, Vec<ObjectId>>,
    /// ...but only when some group has more than one row. For a single-row
    /// group the set is written after its only row and never read, and
    /// maintaining it was 70% of a static-heavy walk before this gate (measured
    /// 2026-09-06).
    track_started: bool,
    pub(super) lookahead: Option<&'l Lookahead>,
    /// Non-member frames at a layer ceiling, for reads that leave the
    /// working set — Tarmogoyf counting graveyard cards. Keyed the way the
    /// old per-call frame cache was, and bounded the way it was: a read at
    /// ceiling `c` only ever requests ceilings below `c`.
    sub: RefCell<IdMap<(ObjectId, usize), Arc<EffectiveCharacteristics>>>,
    /// The hidden zones this pass leaves out (`left_out_zones`). A card there
    /// is not a member: it is walked alone with `notes`.
    left_out: ZoneSet,
    /// What this pass noted about each row reaching `left_out`, in the order
    /// it applied them (`layers-architecture.md` §13e decision 1). Empty when
    /// nothing is left out.
    notes: Vec<RowNote>,
    /// Each member's `PermanentState::entered_as`, in walk order: the copy
    /// and the edits its entry fixed (CR 614.1c), which apply from state
    /// rather than a row. The look-ahead's member is past tense too, since
    /// CR 614.12 asks about it as it would exist on the battlefield. Noted by
    /// the seed off the entity it already reads, so a board with none pays
    /// for an empty list.
    entered_as: Vec<EnteredAsNote>,
    /// The gated inputs this pass read (`GatedWalkInput`), which the memo
    /// keeps with its frames when it stores them.
    gated_reads: Cell<GatedInputs>,
}

/// One member's `PermanentState::entered_as`, as the layers apply it: the
/// copy at 1a, and each edit lowered once per pass to what it does at each
/// layer.
struct EnteredAsNote {
    object: ObjectId,
    copy: Option<Arc<crate::engine::layers::copy::CopiableValues>>,
    edits: Vec<(Layer, EffectModification)>,
}

impl EnteredAsNote {
    /// `object`'s note. An edit can make several modifications (a `Types`
    /// edit one per axis it changes), so each is lowered here, once a pass.
    fn new(object: ObjectId, entered_as: &EnteredAs) -> EnteredAsNote {
        let edits = entered_as.edits.as_deref().unwrap_or_default();
        EnteredAsNote {
            object,
            copy: entered_as.copy.clone(),
            edits: edits.iter().flat_map(CharacteristicChange::modifications).collect(),
        }
    }
}

/// What a pass noted about one row as it applied it, for the cards it leaves
/// out: a card in a library or a hand is walked alone with these notes,
/// against its own frame (`compute::compute_non_member`).
#[derive(Debug)]
pub(crate) struct RowNote {
    pub(super) layer_index: usize,
    pub(super) row: Arc<ContinuousEffect>,
    pub(super) membership: EffectMembershipTest,
}

/// How a card the pass left out is tested for a noted row's membership,
/// walked alone later: `Affected` without its members, since such a card was
/// never among them.
#[derive(Debug, Clone, Copy)]
pub(super) enum EffectMembershipTest {
    /// CR 613.6 — the effect started in an earlier layer or row, so the row
    /// applies to a card exactly when the card matched where it started.
    Locked,
    /// Read from the row's filter here: the effect exists (CR 604.2), and
    /// this is who "you" was (CR 109.5), off the source's frame as the pass
    /// had it then. A walk after the pass could recover neither: an ability
    /// removed at layer 6 still made its effect at layer 5, as Painter's
    /// Servant under Humility still colors every card in a library.
    Fresh { you: PlayerId },
}

/// Where a pass puts the cards in the libraries and hands a row reaches.
///
/// Every pass the engine runs leaves them out (`left_out_zones`), and a card
/// there is walked alone with the pass's notes. The debug audit needs the
/// answer that walk must match, so it runs one pass with those cards in
/// (`compute::audit_left_out`). A release build has no audit, and so no
/// `InPass`.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum HiddenCards {
    LeftOut,
    #[cfg(debug_assertions)]
    InPass,
}

/// A frame handed out by [`Board::frame_of`]: borrowed from the live map, or
/// shared from the memo or the non-member cache.
pub(super) enum FrameRef<'a> {
    Live(&'a EffectiveCharacteristics),
    Shared(Arc<EffectiveCharacteristics>),
}

impl Deref for FrameRef<'_> {
    type Target = EffectiveCharacteristics;
    fn deref(&self) -> &EffectiveCharacteristics {
        match self {
            FrameRef::Live(frame) => frame,
            FrameRef::Shared(frame) => frame,
        }
    }
}

impl<'l> Board<'l> {
    /// The read-side view for a top-level non-member query: no live frames,
    /// members answered by the memo.
    pub(super) fn settled() -> Self {
        Board {
            members: Vec::new(),
            battlefield_entities: 0,
            frames: IdMap::new(),
            live: false,
            started: HashMap::new(),
            track_started: false,
            lookahead: None,
            sub: RefCell::new(IdMap::new()),
            left_out: ZoneSet::EMPTY,
            notes: Vec::new(),
            entered_as: Vec::new(),
            gated_reads: Cell::new(GatedInputs::NONE),
        }
    }

    /// The working set, seeded from printed characteristics — layer 0.
    ///
    /// `asked` is the object the pass is for when that object is in the
    /// battlefield zone with no entity — a token whose entry is being decided,
    /// which the CR 614.17 predicate asks about through the plain entry. Such
    /// an object is a member of the pass that asks about it and of no other:
    /// it is invisible to a count, no row's affected set changes for its
    /// presence, and so every other member's frame is the same with it as
    /// without. That is also why two of them never need an order between
    /// them.
    ///
    /// `hidden` is `LeftOut` for every pass the engine runs; the debug audit
    /// alone puts the hidden zones' cards in, to compare against.
    fn seed(
        game: &GameState,
        lookahead: Option<&'l Lookahead>,
        asked: Option<ObjectId>,
        hidden: HiddenCards,
    ) -> Self {
        let left_out = match hidden {
            HiddenCards::LeftOut => left_out_zones(game),
            #[cfg(debug_assertions)]
            HiddenCards::InPass => ZoneSet::EMPTY,
        };
        let mut members = game.battlefield_ids();
        let battlefield_entities = members.len();
        let mut seen: IdSet<ObjectId> = members.iter().copied().collect();
        if let Some(l) = lookahead
            && seen.insert(l.object) {
            members.push(l.object);
        }
        if let Some(id) = asked
            && game.objects.contains_key(&id) && seen.insert(id) {
            members.push(id);
        }
        for effect in game.continuous_effects.iter() {
            if let ObjectSet::Fixed(ids) = &effect.affected_objects {
                for id in ids {
                    if game.objects.contains_key(id) && seen.insert(*id) {
                        members.push(*id);
                    }
                }
            }
            // A battlefield source is in `seen` already, which settles it
            // before its zone is looked up.
            if matches!(effect.origin, EffectOrigin::StaticAbility { .. })
                && !seen.contains(&effect.source)
                && let Some(source) = game.objects.get(&effect.source)
                && source_joins(effect, source.zone, left_out)
            {
                seen.insert(effect.source);
                members.push(effect.source);
            }
        }
        // A zone-reaching row's objects, appended **last** so `battlefield_entities`
        // stays the prefix every count slices, each zone in its own order (CR
        // 404.3), a non-battlefield member's stand-in for a timestamp. Free on a
        // board with no zone-reaching card; `left_out` takes libraries and hands
        // back out. A `would_be` row's candidates are `[source]` alone (§5b).
        let reached = game.continuous_effects.summary().reachable_zones.beyond_battlefield();
        for zone in reached.without(left_out).iter() {
            for id in game.zone_ids_ordered(zone) {
                if game.objects.contains_key(&id) && seen.insert(id) {
                    members.push(id);
                }
            }
        }

        let track_started = game.continuous_effects.summary().any_multi_row_group
            || lookahead.is_some_and(|l| l.summary.any_multi_row_group);

        let mut board = Board {
            members,
            battlefield_entities,
            frames: IdMap::new(),
            live: true,
            started: HashMap::new(),
            track_started,
            lookahead,
            sub: RefCell::new(IdMap::new()),
            left_out,
            notes: Vec::new(),
            entered_as: Vec::new(),
            gated_reads: Cell::new(GatedInputs::NONE),
        };
        for &id in &board.members {
            let Some(obj) = game.objects.get(&id) else { continue };
            game.diagnostics.record_layer_frame();
            // The controller seed and CR 302.6's clock come from the entity —
            // the real one, or the one the performer would build for the
            // entering object — and from CR 108.4's other arms otherwise.
            let (controller, since) = match board.entity(game, id) {
                Some(entity) => {
                    if !entity.entered_as.is_empty() {
                        board.entered_as.push(EnteredAsNote::new(id, &entity.entered_as));
                    }
                    (entity.controller, entity.control_began_turn)
                }
                None => (base_controller(game, id, lookahead).unwrap_or(obj.owner), 0),
            };
            let frame = seed_frame(&obj.card_data, controller, since);
            board.frames.insert(id, frame);
        }
        board
    }

    fn entering(&self, id: ObjectId) -> Option<&'l Lookahead> {
        self.lookahead.filter(|l| l.object == id)
    }

    /// **Accessor 1**: the battlefield entity a member seeds from and reads
    /// counters off — the real one for a permanent, the one the performer
    /// would build for the entering object (`Lookahead::entity`). `None` for
    /// anything that is neither.
    ///
    /// The look-ahead answers first even when a real entity exists for the
    /// same id: the caller asked what the object would be under the proposal.
    pub(super) fn entity<'a>(&self, game: &'a GameState, id: ObjectId) -> Option<&'a PermanentState>
    where
        'l: 'a,
    {
        if let Some(l) = self.entering(id) {
            return Some(&l.entity);
        }
        game.battlefield.get(&id)
    }

    /// **Accessor 1b**: a member's CR 613.7 timestamp — the object's own
    /// (CR 613.7d), or for the entering object the one it *would* receive.
    ///
    /// The second arm is why this is a function rather than a field read: an
    /// object whose entry is being decided is still in its source zone and
    /// carries that zone's timestamp, which is older than every permanent on
    /// the board, where CR 614.12 asks what it would be once it has entered.
    pub(super) fn timestamp_of(&self, game: &GameState, id: ObjectId) -> Timestamp {
        match self.entering(id) {
            Some(l) => l.entity_timestamp,
            None => game.object_timestamp(id),
        }
    }

    /// Is `id` in one of `zones` — the gate a filter row asks before matching?
    ///
    /// The *zone* rather than entity membership, which admits a token created
    /// in the zone with no entity yet.
    ///
    /// **The entering object is asked about as though it were already on the
    /// battlefield, and that is CR 614.12 rather than a convenience.** The
    /// look-ahead exists to ask what the object *would be* once it has
    /// entered, so a row reaches it iff the row reaches the battlefield; its
    /// source zone is not the question. That is the whole of ATOM-614.12-001:
    /// Yixlid Jailer's graveyard-scoped "lose all abilities" does **not** reach
    /// a Scarwood Treefolk entering *from* a graveyard, so it enters tapped —
    /// the CR's own worked example.
    ///
    /// A `Fixed`-named member is admitted to the working set wherever it is
    /// (`Board::seed`), and still fails this gate unless a row names its zone.
    pub(super) fn in_zones_or_entering(&self, game: &GameState, id: ObjectId, zones: ZoneSet) -> bool {
        if self.entering(id).is_some() {
            return zones.contains(Zone::Battlefield);
        }
        matches!(game.objects.get(&id), Some(obj) if zones.contains(obj.zone))
    }

    fn has_frame(&self, id: ObjectId) -> bool {
        self.frames.contains_key(&id)
    }

    /// The battlefield, in id order, for a count over it.
    pub(super) fn battlefield_ids(&self, game: &GameState) -> Vec<ObjectId> {
        if self.live {
            self.members[..self.battlefield_entities].to_vec()
        } else {
            game.battlefield_ids()
        }
    }

    /// `id`'s frame as the walk should see it *now*: a member's live frame
    /// mid-pass, or its memoized frame from outside one; a non-member walked
    /// to `ceiling`, the frame as of the end of layer `ceiling - 1`, walked
    /// with the pass's notes when it is a card the pass leaves out.
    ///
    /// `None` only when `id` is not in the object store.
    pub(super) fn frame_of(&self, game: &GameState, id: ObjectId, ceiling: usize) -> Option<FrameRef<'_>> {
        if let Some(frame) = self.frames.get(&id) {
            return Some(FrameRef::Live(frame));
        }
        // A member's frame is the pass's, never a lone walk's, read through
        // `pass_membership` as the top-level entry does: a member need not be on
        // the battlefield, and `compute_non_member` would drop the very row that
        // made it one. What is left is whether this pass leaves the card out.
        let is_left_out = if self.live {
            game.objects.get(&id).is_some_and(|obj| self.left_out.contains(obj.zone))
        } else {
            match pass_membership(game, id) {
                PassMembership::Member => {
                    return crate::engine::layers::compute::compute_characteristics(game, id).map(FrameRef::Shared);
                }
                PassMembership::LeftOut => true,
                PassMembership::ZoneOnly | PassMembership::NonMember => false,
            }
        };
        if let Some(frame) = self.sub.borrow().get(&(id, ceiling)) {
            return Some(FrameRef::Shared(Arc::clone(frame)));
        }
        // A live pass's notes are complete below the layer it is in, which is
        // all a walk to `ceiling` reads.
        let frame = match (is_left_out, self.live) {
            (false, _) => compute_non_member(game, self, id, ceiling, &[])?,
            (true, true) => compute_non_member(game, self, id, ceiling, &self.notes)?,
            (true, false) => {
                let notes = crate::engine::layers::compute::pass_notes(game);
                compute_non_member(game, self, id, ceiling, &notes)?
            }
        };
        let frame = Arc::new(frame);
        self.sub.borrow_mut().insert((id, ceiling), Arc::clone(&frame));
        Some(FrameRef::Shared(frame))
    }

    /// That this pass read `input`.
    pub(super) fn note_gated_read(&self, input: GatedWalkInput) {
        self.gated_reads.set(self.gated_reads.get().with(input));
    }

    /// The gated inputs this pass read.
    pub(super) fn gated_reads(&self) -> GatedInputs {
        self.gated_reads.get()
    }

    /// Hand the frames over, for the memo, and the notes when this pass left
    /// a zone out: the memo's two halves, stored at one epoch. The frames'
    /// order is a `HashMap`'s and is unobservable: the memo is keyed, never
    /// iterated.
    pub(super) fn into_frames_and_notes(self) -> (IdMap<ObjectId, EffectiveCharacteristics>, Option<Vec<RowNote>>) {
        let notes = (!self.left_out.is_empty()).then_some(self.notes);
        (self.frames, notes)
    }

    /// Note how this pass found `row`'s affected set as it applies it, when
    /// the row reaches a zone the pass leaves out.
    ///
    /// The row is found in its registry slice by id, for the `Arc` the note
    /// keeps. A look-ahead's own rows are in no registry, and never come here.
    fn note(&mut self, game: &GameState, layer_index: usize, row: &ContinuousEffect, membership: EffectMembershipTest) {
        let stored = game
            .continuous_effects
            .effects_in_layer(LAYER_ORDER[layer_index])
            .iter()
            .find(|stored| stored.id == row.id);
        debug_assert!(stored.is_some(), "a row reaching a left-out zone is a registry row");
        if let Some(stored) = stored {
            self.notes.push(RowNote { layer_index, row: Arc::clone(stored), membership });
        }
    }

    /// Whether `row` reaches a zone this pass leaves out.
    fn reaches_left_out(&self, row: &ContinuousEffect) -> bool {
        matches!(&row.affected_objects, ObjectSet::Filter { zones, .. } if !(*zones & self.left_out).is_empty())
    }

    /// Whether the notes hold the row `group`'s effect started on.
    fn start_noted(&self, group: EffectGroup) -> bool {
        self.notes
            .iter()
            .any(|note| matches!(note.membership, EffectMembershipTest::Fresh { .. }) && note.row.group() == group)
    }

    /// One member's frame, consuming the pass.
    pub(super) fn take(mut self, id: ObjectId) -> Option<EffectiveCharacteristics> {
        self.frames.remove(&id)
    }

    /// Every member's frame, consuming the pass.
    pub(super) fn into_frames(self) -> IdMap<ObjectId, EffectiveCharacteristics> {
        self.frames
    }
}

/// One thing a layer applies — CR 613.8's unit of ordering: an effect's rows
/// in this layer, one member's CDA, or one of its counters. The word means
/// exactly this throughout the module; applying one is [`perform`], and what
/// it did, to a pass a recorder watches, is a [`RecordedStep`].
pub(super) struct Application<'a> {
    kind: Kind<'a>,
    timestamp: Timestamp,
    tiebreak: Tiebreak,
    /// CR 613.8a(b)'s questions as the channels answering them reads, fixed
    /// at the start of the layer. The static half of the dependency check.
    reads: Reads,
    /// The channels this application writes on whatever it applies to.
    writes: Channels,
}

enum Kind<'a> {
    /// One CR-level effect's rows in this layer, in id order — an
    /// `EffectGroup` restricted to the layer — or, `would_be`, the entering
    /// object's own rows under a look-ahead, which CR 614.12 clause (2)
    /// applies to the entering object alone.
    ///
    /// **The effect is the unit, not the row.** Ashaya's "Forest lands in
    /// addition to their other types" is one effect and two rows here
    /// (`AddType(Land)`, `AddSubtype(Forest)`); ordered row by row, Blood
    /// Moon could apply between them, and the CR 613.6 locked set would then
    /// paint Forest onto lands Blood Moon had just made Mountains. CR 613.8
    /// says "effect" throughout, and the judge answer in
    /// `plans/references/` applies Ashaya as one step.
    Effect { rows: Vec<&'a ContinuousEffect>, would_be: bool },
    /// One member's own application: its CDA (which must still be on it
    /// when its turn comes, CR 604.2), a keyword counter (CR 122.1b), a
    /// P/T counter kind (CR 122.1a), or what it entered as (CR 614.1c).
    /// Affects the member and nothing else.
    Own { object: ObjectId, own: OwnApplication, modification: EffectModification },
}

/// Which of those a member's own application is. CR 604.2's existence check
/// reads it, and `explain` reports it as what applied.
#[derive(Clone, Copy)]
enum OwnApplication {
    Cda(AbilityId),
    KeywordCounter(FlagKeyword),
    PtCounters(CounterKind, u32),
    EnteredAsCopy,
    EnteredWith,
}

impl OwnApplication {
    /// CR 604.2 for a CDA: taken off the member before its turn came, so it
    /// applies to nothing. Nothing else of a member's own can be taken away
    /// mid-layer.
    fn stripped(self, board: &Board<'_>, object: ObjectId) -> bool {
        matches!(self, OwnApplication::Cda(ability) if !cda_still_there(board, object, ability))
    }
}

/// The last component of the sort key: the order of applications that share
/// a timestamp. Where the CR orders them, the arm order is the CR's: a
/// member's own static rows before what it entered as, the order CR 613.7n
/// gives the like case. Elsewhere it is only a total order, process-independent
/// in every arm (`CLAUDE.md`, determinism). Rows and counters never share a
/// timestamp (both come from one counter), so the ties it decides are an
/// object's several CDA modifications, one object's several effects, and a
/// member's rows beside what it entered as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Tiebreak {
    /// Member index in walk order, then the modification's index in the
    /// object's CDA list.
    Cda(usize, usize),
    /// The effect's first registry id — assigned in registration order and
    /// never reused, which is CR 613.7a's "relative order remains the same".
    Row(EffectId),
    /// Index in `Lookahead::rows` of the effect's first row; those carry no id.
    WouldBeRow(usize),
    Keyword(FlagKeyword),
    Counter(u8),
    /// The copy a member entered as. One per member, at that member's own
    /// timestamp, so it never decides a tie.
    EntryCopy,
    /// An edit a member entered as (CR 614.1c), by its place among the
    /// member's edits, which is the order their effects applied. At the
    /// member's own timestamp, and after the member's own static rows there.
    EntryEdit(usize),
}

impl Application<'_> {
    fn is_cda(&self) -> bool {
        matches!(self.kind, Kind::Own { own: OwnApplication::Cda(_), .. })
    }

    /// What applied, as an explanation names it.
    fn applied_by(&self) -> AppliedBy {
        match &self.kind {
            Kind::Effect { rows, .. } => {
                AppliedBy::Effect { source: rows[0].source, origin: rows[0].origin, effect: rows[0].id }
            }
            Kind::Own { own, .. } => match *own {
                OwnApplication::Cda(ability) => AppliedBy::Cda { ability },
                OwnApplication::KeywordCounter(keyword) => AppliedBy::KeywordCounter { keyword },
                OwnApplication::PtCounters(kind, count) => AppliedBy::PtCounters { kind, count },
                OwnApplication::EnteredAsCopy => AppliedBy::EnteredAsCopy,
                OwnApplication::EnteredWith => AppliedBy::EnteredWith,
            },
        }
    }

    /// CR 613.3 — CDAs first, then timestamp order; CR 613.7c puts counters
    /// on the same clock as rows, so they interleave rather than follow.
    fn key(&self) -> (bool, Timestamp, Tiebreak) {
        (!self.is_cda(), self.timestamp, self.tiebreak)
    }

    /// The object whose frame this application's existence and "you" are
    /// read from: an effect's source, or the member an `Own` belongs to.
    fn source_object(&self) -> ObjectId {
        match &self.kind {
            Kind::Effect { rows, .. } => rows[0].source,
            Kind::Own { object, .. } => *object,
        }
    }
}

// ---------------------------------------------------------------------------
// Channels — the static half of CR 613.8a(b).
//
// "Applying the other would change the text or the existence of the first
// effect, what it applies to, or what it does to any of the things it applies
// to." Each of those is a read of some frame field, and every modification
// writes a known set of them, so disjoint sets settle a pair without touching
// the board. Text is layer 3 and is not modeled.
// ---------------------------------------------------------------------------

/// A set of `EffectiveCharacteristics` fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Channels(u16);

impl Channels {
    const NONE: Channels = Channels(0);
    const TYPES: Channels = Channels(1 << 0);
    const SUBTYPES: Channels = Channels(1 << 1);
    const SUPERTYPES: Channels = Channels(1 << 2);
    const COLORS: Channels = Channels(1 << 3);
    const ABILITIES: Channels = Channels(1 << 4);
    const KEYWORDS: Channels = Channels(1 << 5);
    const CONTROLLER: Channels = Channels(1 << 6);
    const POWER: Channels = Channels(1 << 7);
    const TOUGHNESS: Channels = Channels(1 << 8);
    const MANA_COST: Channels = Channels(1 << 9);
    const ALL: Channels = Channels((1 << 10) - 1);

    fn intersects(self, other: Channels) -> bool {
        self.0 & other.0 != 0
    }
}

impl BitOr for Channels {
    type Output = Channels;
    fn bitor(self, rhs: Channels) -> Channels {
        Channels(self.0 | rhs.0)
    }
}

impl BitOrAssign for Channels {
    fn bitor_assign(&mut self, rhs: Channels) {
        self.0 |= rhs.0;
    }
}

/// Does gaining this subtype also gain an ability? CR 305.6: a land with a
/// basic land type has that type's mana ability, and `land_types` writes it.
fn subtype_writes_abilities(subtype: &Subtype) -> bool {
    matches!(subtype, Subtype::Land(lt) if lt.is_basic_land_type())
}

/// What a modification writes on each object it is applied to.
///
/// Over-approximate where the target decides: `AddSubtype(Forest)` on a
/// creature writes no ability, but the static check has no target in hand,
/// and an extra hypothetical costs a frame clone where a missed one costs a
/// wrong order.
fn writes_of(modification: &EffectModification) -> Channels {
    use EffectModification::*;
    match modification {
        CopyFrom(_) => Channels::ALL,
        SetController(_) => Channels::CONTROLLER,
        AddType(_) | RemoveType(_) | SetTypes(_) => Channels::TYPES,
        AddSubtype(s) => {
            if subtype_writes_abilities(s) {
                Channels::SUBTYPES | Channels::ABILITIES
            } else {
                Channels::SUBTYPES
            }
        }
        RemoveSubtype(_) => Channels::SUBTYPES,
        // CR 305.7 — setting a land to a basic land type strips its
        // abilities and keywords and grants a mana ability.
        SetSubtypes(set) => {
            if set.iter().any(subtype_writes_abilities) {
                Channels::SUBTYPES | Channels::ABILITIES | Channels::KEYWORDS
            } else {
                Channels::SUBTYPES
            }
        }
        AddSupertype(_) | RemoveSupertype(_) | SetSupertypes(_) => Channels::SUPERTYPES,
        AddColor(_) | SetColors(_) | RemoveAllColors => Channels::COLORS,
        GrantFlagKeyword(_) | LoseFlagKeyword(_) => Channels::KEYWORDS,
        GrantAbility(_) | LoseAbility(_) => Channels::ABILITIES,
        LoseAllAbilities => Channels::ABILITIES | Channels::KEYWORDS,
        SetPowerToughness { .. } | ModifyPowerToughness { .. } | SwitchPowerToughness => {
            Channels::POWER | Channels::TOUGHNESS
        }
    }
}

/// What an application reads, split by whose frame: `source` is read off the
/// object the application belongs to (its existence, CR 604.2; its "you",
/// CR 109.5), `members` off every member it might apply to or count.
///
/// The split is what makes the static check sharp. A source read can only
/// change if the other application *reaches the source*, which is a
/// membership test on what the other affects; a member read can change if the
/// other reaches anything at all.
#[derive(Debug, Clone, Copy, Default)]
struct Reads {
    source: Channels,
    members: Channels,
}

impl Reads {
    /// Whether nothing another application writes can reach what this one
    /// does: a counter's, or what a member entered as.
    fn are_none(self) -> bool {
        !self.source.intersects(Channels::ALL) && !self.members.intersects(Channels::ALL)
    }
}

/// The channels a filter's leaves read.
///
/// `you_channel` is not about control-changing effects — it is what
/// *resolving the word "you"* costs, on the source's frame. CR 109.5 makes a
/// static ability's "you" the source's **current** controller, so reading it
/// is a read of `CONTROLLER` on the source and the parameter is
/// `Channels::CONTROLLER`; a resolution row's "you" was fixed when it
/// resolved and reading it costs nothing, so the parameter is
/// `Channels::NONE`. Only leaves that mention a player pay it.
fn filter_reads(filter: &ObjectFilter, out: &mut Reads, you_channel: Channels) {
    match filter {
        // Identity leaves read no characteristic: no layer can make an object
        // something other than itself, so neither a member's frame nor the
        // source's is touched.
        ObjectFilter::All | ObjectFilter::Token | ObjectFilter::NotThisObject => {}
        // What an object did is the log's, gated by its rows; a player the
        // fact names resolves "you" off the source.
        ObjectFilter::ThisTurn(fact) | ObjectFilter::ThisCombat(fact) => {
            if let ObjectFact::DealtDamageTo { player: Some(PlayerRef::You | PlayerRef::Opponent), .. } = fact {
                out.source |= you_channel;
            }
        }
        ObjectFilter::ByType(_) => out.members |= Channels::TYPES,
        ObjectFilter::BySubtype(_) => out.members |= Channels::SUBTYPES,
        ObjectFilter::BySupertype(_) => out.members |= Channels::SUPERTYPES,
        ObjectFilter::ByColor(_) => out.members |= Channels::COLORS,
        ObjectFilter::ByController(player) => {
            out.members |= Channels::CONTROLLER;
            if matches!(player, PlayerRef::You | PlayerRef::Opponent) {
                out.source |= you_channel;
            }
        }
        // Ownership is off the object, but "you" still resolves off the source.
        ObjectFilter::ByOwner(player) => {
            if matches!(player, PlayerRef::You | PlayerRef::Opponent) {
                out.source |= you_channel;
            }
        }
        // The number compared with is plain by the time the walk asks.
        ObjectFilter::WithValue { value, .. } => {
            out.members |= match value {
                ObjectValue::Power => Channels::POWER,
                ObjectValue::Toughness => Channels::TOUGHNESS,
            }
        }
        // A counter is no layer's output; a counter write bumps the layer
        // epoch instead.
        ObjectFilter::WithCounters { .. } => {}
        // Identity, and a word the table refuses unread.
        ObjectFilter::OneOf(_) | ObjectFilter::TheChosen(_) | ObjectFilter::ChosenThisWay(_) | ObjectFilter::AnsweredObject(_) => {}
        ObjectFilter::And(a, b) | ObjectFilter::Or(a, b) => {
            filter_reads(a, out, you_channel);
            filter_reads(b, out, you_channel);
        }
        ObjectFilter::Not(inner) => filter_reads(inner, out, you_channel),
    }
}

/// Whether `filter` reads the mana value of what it is matched against,
/// through `filter_reads`' arms, which a new leaf cannot skip.
pub(crate) fn filter_reads_mana_value(filter: &ObjectFilter) -> bool {
    let mut reads = Reads::default();
    filter_reads(filter, &mut reads, Channels::NONE);
    reads.members.intersects(Channels::MANA_COST)
}

/// The channels a dynamic amount reads, mirroring `compute::evaluate_amount`'s
/// arms: a count reads its filter's leaves on every member; a graveyard type
/// count reads types (of non-members, which no application reaches — kept
/// exact rather than clever); mana value is the affected object's own.
fn amount_reads(amount: &AmountExpr, out: &mut Reads, you_channel: Channels) {
    match amount {
        // A hand's size is off `GameState`; whose hand is "you". Any set but
        // a hand and a battlefield filter is one `evaluate_amount` refuses.
        AmountExpr::CountOf(set) => {
            if set.whose_hand().is_some() {
                out.source |= you_channel;
            } else if let ObjectSet::Filter { filter, zones } = set
                && *zones == ZoneSet::BATTLEFIELD
            {
                filter_reads(filter, out, you_channel);
            }
        }
        AmountExpr::CardTypesAmong(_) => out.members |= Channels::TYPES,
        AmountExpr::AffectedManaValue => out.members |= Channels::MANA_COST,
        AmountExpr::Plus(inner, _) => amount_reads(inner, out, you_channel),
        // The counts and the pools are off `GameState`; "you" is the source's
        // controller.
        AmountExpr::History(..) | AmountExpr::UnspentMana(_) => out.source |= you_channel,
        // Every arm left is a number or one `evaluate_amount` refuses, and
        // each is listed so a new leaf is a compile error here, as a new
        // `Condition` is in `condition_reads`.
        AmountExpr::Fixed(_)
        | AmountExpr::X
        | AmountExpr::ThisObjectsPower
        | AmountExpr::ThisObjectsCounters(_)
        | AmountExpr::TriggerEventAmount
        | AmountExpr::TriggerEventPower(_)
        | AmountExpr::TriggerEventToughness(_)
        | AmountExpr::TargetPower
        | AmountExpr::TargetToughness
        | AmountExpr::DamageDealtThisWay
        | AmountExpr::ExcessDamageDealtThisWay
        | AmountExpr::DiscardedThisWay
        | AmountExpr::ReplacedAmount
        | AmountExpr::Multiply(..)
        | AmountExpr::DamagePrevented
        | AmountExpr::StartingLifeTotal
        | AmountExpr::ValueOf(..)
        | AmountExpr::TheChosen(_)
        | AmountExpr::HighestNumberChosen
        | AmountExpr::CountOfAnswers(_) => {}
    }
}

/// The channels a condition reads. CR 604.2 makes "as long as [X]" part of
/// the same existence question as the ability list, so this is read at the
/// same moment and gated the same way by CR 613.6's lock.
///
/// `you_channel` is `filter_reads`' — the cost of resolving "you" on the
/// source, `CONTROLLER` for a static and nothing for a resolution.
///
/// **Every arm is spelled out and there is no wildcard, on purpose.** A new
/// `Condition` variant fails to compile here until it is given an arm, which
/// is the only mechanical guard there is: a leaf that reads a frame and says
/// nothing here produces a wrong *order*, not a wrong value, so a test of the
/// leaf's own answer would pass. The existence read is
/// `Reads::source |= ABILITIES`, and a source read is a dependency only when
/// the other application reaches the source — so a condition that another
/// effect in the layer flips on some *other* object would otherwise never
/// reach the hypothetical ("lands you control are basic" beside a layer-4
/// static conditioned on controlling a Forest).
fn condition_reads(condition: &Condition, out: &mut Reads, you_channel: Channels) {
    match condition {
        Condition::Player { fact, .. } => player_fact_reads(fact, out, you_channel),
        // Which player is off combat state, which no layer writes, but a
        // planeswalker attacked is answered by its controller.
        Condition::DefendingPlayer { fact, .. } => {
            out.members |= Channels::CONTROLLER;
            player_fact_reads(fact, out, you_channel);
        }
        // The host is read through the filter; *which* object is the host is
        // `attached_to`, which no layer writes.
        Condition::HostMatches(filter) => filter_reads(filter, out, you_channel),
        // The source's tapped status, its counters and how it was
        // cast are off `GameState`, and the resolution's leaves never
        // evaluate in a walk at all.
        Condition::ThisObjectUntapped
        | Condition::ThisObjectTapped
        | Condition::CounterCount { .. }
        | Condition::SpellWasKicked
        | Condition::ModeChosen(_)
        | Condition::CostAnswer(_)
        | Condition::PlayerIsAmong(..)
        | Condition::EachPlayerChose(..)
        | Condition::GetsMoreVotes(_) => {}
        // The counts are off `GameState`; "you" is the source's controller.
        Condition::ThisTurn(..) | Condition::LastTurn(..) | Condition::SinceYourLastTurn(..) | Condition::ThisGame(..) => {
            out.source |= you_channel;
        }
        // A resolution's count, off `GameState`, and a trigger's counts, off
        // its records.
        Condition::ResolvedThisTurn(_) | Condition::CounterCountReached { .. } => {}
        // A conjunction reads what its clauses read, with no wildcard inside. Most
        // printed "or" is inside a clause (Abzan Kin-Guard's "white **or** black
        // permanent" is an `ObjectFilter::Or`); `Condition::Or` lands with the
        // first card that joins two whole conditions (`layers-architecture.md` §15.1).
        Condition::AllOf(conditions) => {
            for condition in conditions {
                condition_reads(condition, out, you_channel);
            }
        }
        Condition::Not(condition) => condition_reads(condition, out, you_channel),
    }
}

/// What a fact about a player reads, for `condition_reads`.
fn player_fact_reads(fact: &PlayerFact, out: &mut Reads, you_channel: Channels) {
    match fact {
        // The controller test is the fact's, not the filter's, so it
        // reads CONTROLLER on every candidate whatever the filter says.
        PlayerFact::ControlsPermanent(filter) => {
            out.members |= Channels::CONTROLLER;
            out.source |= you_channel;
            filter_reads(filter, out, you_channel);
        }
        // Life totals are off `GameState`, not off any frame — only a
        // dynamic threshold reads one.
        PlayerFact::LifeAtLeast(amount) | PlayerFact::LifeAtMost(amount) => amount_reads(amount, out, you_channel),
        // A library's card count is off `GameState` too. A graveyard card
        // is a non-member, which no application reaches — `amount_reads`'
        // `CardTypesAmong` arm is kept exact for the same reason.
        PlayerFact::LibraryEmpty | PlayerFact::HandEmpty | PlayerFact::CardInGraveyard(_) => {}
    }
}

/// `condition_reads` for whatever condition sits on the ability generating
/// `effect` — read off the source's live frame, so a *granted* conditional
/// static is found as a printed one is.
fn conditional_reads_of(
    game: &GameState,
    board: &Board<'_>,
    effect: &ContinuousEffect,
    layer_index: usize,
    out: &mut Reads,
    you_channel: Channels,
) {
    let EffectOrigin::StaticAbility { ability: ability_id, clause } = effect.origin else { return };
    let Some(frame) = board.frame_of(game, effect.source, layer_index) else { return };
    let Some(ability) = frame.abilities.iter().find(|a| a.id == ability_id) else { return };
    if let Some(cond) = clause.condition_in(&ability.effect) {
        condition_reads(cond, out, you_channel);
    }
}

/// What a modification reads while being resolved — "what it does to the
/// things it applies to". Only the three resolving arms read anything.
fn modification_reads(modification: &EffectModification, out: &mut Reads, you_channel: Channels) {
    match modification {
        EffectModification::SetController(PlayerRef::You | PlayerRef::Opponent) => out.source |= you_channel,
        EffectModification::SetPowerToughness { power, toughness }
        | EffectModification::ModifyPowerToughness { power, toughness } => {
            for value in [power, toughness] {
                if let PtValue::Dynamic(amount) = value {
                    amount_reads(amount, out, you_channel);
                }
            }
        }
        _ => {}
    }
}

/// Does resolving this modification read the board at all? The cheap gate
/// on computing an `Observation`'s outcomes, and what keeps a row's zone in
/// the pass (`left_out_zones`' (a)).
pub(super) fn is_dynamic(modification: &EffectModification) -> bool {
    match modification {
        EffectModification::SetController(_) => true,
        EffectModification::SetPowerToughness { power, toughness }
        | EffectModification::ModifyPowerToughness { power, toughness } => {
            matches!(power, PtValue::Dynamic(_)) || matches!(toughness, PtValue::Dynamic(_))
        }
        _ => false,
    }
}

/// An effect's reads and writes for the layer, from its rows.
fn effect_channels(
    game: &GameState,
    board: &Board<'_>,
    layer_index: usize,
    rows: &[&ContinuousEffect],
) -> (Reads, Channels) {
    let first = rows[0];
    let is_static = matches!(first.origin, EffectOrigin::StaticAbility { .. });
    let you_channel = if is_static { Channels::CONTROLLER } else { Channels::NONE };
    let mut reads = Reads::default();
    // CR 613.6 — an effect that started in an earlier layer has its set and
    // its existence locked; only what it does can still depend on anything.
    let locked = board.track_started && board.started.contains_key(&first.group());
    if !locked {
        if is_static {
            reads.source |= Channels::ABILITIES;
            conditional_reads_of(game, board, first, layer_index, &mut reads, you_channel);
        }
        if let ObjectSet::Filter { filter, .. } = &first.affected_objects {
            filter_reads(filter, &mut reads, you_channel);
        }
    }
    let mut writes = Channels::NONE;
    for row in rows {
        modification_reads(&row.modification, &mut reads, you_channel);
        writes |= writes_of(&row.modification);
    }
    (reads, writes)
}

/// The rows that apply in `layer`: the registry's slice in CR 613.7 order,
/// then the entering object's would-be rows (CR 614.12 clause 2), which
/// carry the timestamp it would get and so sort last.
fn rows_in_layer<'a>(
    game: &'a GameState,
    lookahead: Option<&'a Lookahead>,
    layer: Layer,
) -> impl Iterator<Item = (&'a ContinuousEffect, Option<usize>)> + 'a {
    let own: &'a [ContinuousEffect] = lookahead.map(|l| l.rows.as_slice()).unwrap_or(&[]);
    game.continuous_effects
        .effects_in_layer(layer)
        .iter()
        .map(|row| (&**row, None))
        .chain(
            own.iter()
                .enumerate()
                .filter(move |(_, row)| row.layer == layer)
                .map(|(i, row)| (row, Some(i))),
        )
}

/// Everything `layer` applies, sorted on the one key.
fn applications_in_layer<'a, 'l: 'a>(
    game: &'a GameState,
    board: &Board<'l>,
    layer: Layer,
    layer_index: usize,
) -> Vec<Application<'a>> {
    let mut apps: Vec<Application<'a>> = Vec::new();

    // CR 613.3 — a member's own CDAs, read off its live ability list at the
    // start of the layer: that list is what earlier layers have already done
    // to it, which is how Humility strips Tarmogoyf's CDA before 7a reads it.
    if cda::CDA_LAYERS.contains(&layer) {
        for (index, &object) in board.members.iter().enumerate() {
            let frame = &board.frames[&object];
            let timestamp = board.timestamp_of(game, object);
            for (i, (ability, modification)) in cda::cda_modifications(frame, layer).into_iter().enumerate() {
                // A CDA's "you" is the object's own controller (CR 109.5),
                // which is its own frame's — the source, here.
                let mut reads = Reads { source: Channels::ABILITIES, members: Channels::NONE };
                modification_reads(&modification, &mut reads, Channels::CONTROLLER);
                let writes = writes_of(&modification);
                apps.push(Application {
                    kind: Kind::Own { object, own: OwnApplication::Cda(ability), modification },
                    timestamp,
                    tiebreak: Tiebreak::Cda(index, i),
                    reads,
                    writes,
                });
            }
        }
    }

    // CR 614.1c — what a member entered as, at its own timestamp: the copy from
    // layer 1a on (CR 707.5), so a later copy effect applies over it and gives it
    // back (CR 707.4); each edit at its layer after the member's own static rows,
    // CR 613.7n's order for the like case (CR 611.2e). Neither reads anything
    // (CR 613.8a).
    for note in &board.entered_as {
        let mut push_own = |own: OwnApplication, modification: EffectModification, tiebreak: Tiebreak| {
            let writes = writes_of(&modification);
            apps.push(Application {
                kind: Kind::Own { object: note.object, own, modification },
                timestamp: board.timestamp_of(game, note.object),
                tiebreak,
                reads: Reads::default(),
                writes,
            });
        };
        if layer == Layer::Layer1Copy && let Some(values) = &note.copy {
            push_own(OwnApplication::EnteredAsCopy, EffectModification::CopyFrom(Arc::clone(values)), Tiebreak::EntryCopy);
        }
        for (i, (at, modification)) in note.edits.iter().enumerate() {
            if *at == layer {
                push_own(OwnApplication::EnteredWith, modification.clone(), Tiebreak::EntryEdit(i));
            }
        }
    }

    // Rows bundled into effects: one `EffectGroup` per layer, rows in id
    // order. First-seen order here is unobservable — the sort below decides.
    let mut by_group: HashMap<(EffectGroup, bool), usize> = HashMap::new();
    let mut effects: Vec<(Vec<&'a ContinuousEffect>, Option<usize>)> = Vec::new();
    for (effect, would_be) in rows_in_layer(game, board.lookahead, layer) {
        let key = (effect.group(), would_be.is_some());
        match by_group.get(&key) {
            Some(&i) => effects[i].0.push(effect),
            None => {
                by_group.insert(key, effects.len());
                effects.push((vec![effect], would_be));
            }
        }
    }
    for (rows, would_be) in effects {
        let first = rows[0];
        debug_assert!(
            rows.iter().all(|r| r.timestamp == first.timestamp),
            "one effect's rows carry one timestamp (CR 613.7a/b)"
        );
        let (reads, writes) = effect_channels(game, board, layer_index, &rows);
        apps.push(Application {
            kind: Kind::Effect { rows, would_be: would_be.is_some() },
            timestamp: first.timestamp,
            tiebreak: would_be.map(Tiebreak::WouldBeRow).unwrap_or(Tiebreak::Row(first.id)),
            reads,
            writes,
        });
    }

    // Keyword counters (CR 122.1b) are a second source of layer 6 effects,
    // and CR 613.7c timestamps them; P/T counters (CR 122.1a) are layer 7c's
    // (CR 613.4c) on the same clock. Both read off accessor 1, so the
    // entering object's are the counters it would enter with.
    if layer == Layer::Layer6Ability || layer == Layer::Layer7cModifyPT {
        for &object in &board.members {
            let Some(entity) = board.entity(game, object) else { continue };
            if entity.counters().is_empty() {
                continue;
            }
            for (kind, stack) in entity.counters() {
                if stack.count == 0 {
                    continue;
                }
                match layer {
                    Layer::Layer6Ability => {
                        if let Some(keyword) = kind.keyword_granted() {
                            let modification = EffectModification::GrantFlagKeyword(keyword);
                            let writes = writes_of(&modification);
                            apps.push(Application {
                                kind: Kind::Own { object, own: OwnApplication::KeywordCounter(keyword), modification },
                                timestamp: stack.timestamp,
                                tiebreak: Tiebreak::Keyword(keyword),
                                reads: Reads::default(),
                                writes,
                            });
                        }
                    }
                    Layer::Layer7cModifyPT => {
                        // TODO: CR 122.1a's other kinds (+2/+2, +0/+1) when
                        // `CounterKind` grows them — `codebase-state.md`, "Before
                        // card breadth" item 3, which names this arm's twin.
                        let count = i32::try_from(stack.count).unwrap_or(i32::MAX);
                        let (delta, rank) = match kind {
                            CounterKind::PlusOnePlusOne => (count, 0),
                            CounterKind::MinusOneMinusOne => (-count, 1),
                            _ => continue,
                        };
                        let modification = EffectModification::ModifyPowerToughness {
                            power: PtValue::Fixed(delta),
                            toughness: PtValue::Fixed(delta),
                        };
                        let writes = writes_of(&modification);
                        apps.push(Application {
                            kind: Kind::Own { object, own: OwnApplication::PtCounters(*kind, stack.count), modification },
                            timestamp: stack.timestamp,
                            tiebreak: Tiebreak::Counter(rank),
                            reads: Reads::default(),
                            writes,
                        });
                    }
                    _ => unreachable!(),
                }
            }
        }
    }

    apps.sort_by_key(Application::key);
    apps
}

/// CR 604.2 — does the static ability that generates `effect` still exist,
/// *now*, on the source's frame as the pass has built it so far? ("These
/// effects are active as long as the permanent with the ability remains on
/// the battlefield and has the ability"; CR 611.3b says the same.)
///
/// Registry membership does not answer this: the row was registered when the
/// permanent entered, and CR 305.7 or Layer 6 can take the ability away later
/// without touching the registry — including earlier in this very layer.
///
/// `EffectOrigin::Resolution` effects (CR 613.7b) always exist: a resolution
/// already happened and cannot be taken back.
///
/// **"As long as [X]" is the same question.** A conditional static's rows are
/// the inner atom's, registered unconditionally; the condition stays on the
/// ability, which this function already fetches from the live frame, and the
/// effect exists iff the condition holds there and then (§13b decision 5).
/// CR 613.6 covers the later layers of a multi-layer effect — once it has
/// started applying, a condition going false does not retract it — because
/// the locked set is consulted before this function is called.
///
/// Existence is not the same as surviving, and only existence is decided
/// here: an instant's first-strike grant exists for the turn no matter what,
/// but Humility, applying later in layer 6, still clears the keyword it
/// granted. That is ordering inside a layer, which CR 613.8 and the sort key
/// decide.
fn static_ability_still_exists(
    game: &GameState,
    board: &Board<'_>,
    effect: &ContinuousEffect,
    layer_index: usize,
) -> bool {
    let (ability_id, clause) = match effect.origin {
        EffectOrigin::Resolution => return true,
        EffectOrigin::StaticAbility { ability, clause } => (ability, clause),
    };
    // Source is gone from the object store entirely.
    let Some(frame) = board.frame_of(game, effect.source, layer_index) else { return false };
    let Some(ability) = frame.abilities.iter().find(|a| a.id == ability_id) else { return false };
    // CR 113.6b's statement, **the leg that retires Wonder's row**: asked at every
    // layer, so an exiled Wonder stops granting on the next walk with nothing
    // reconciling the registry (§13d decision 3). `in_zones_or_entering`, since a
    // CR 614.12 look-ahead's object is still in its source zone.
    if ability.effect.stated_zones().is_some_and(|zones| !board.in_zones_or_entering(game, effect.source, zones)) {
        return false;
    }
    clause.condition_in(&ability.effect).is_none_or(|cond| condition::holds(cond, game, board, effect.source, layer_index, None, condition::ConditionReferents::NONE))
}

/// CR 604.2 for a CDA: still on the object, and still characteristic-defining
/// there, when its turn comes.
fn cda_still_there(board: &Board<'_>, object: ObjectId, ability: AbilityId) -> bool {
    board.frames[&object]
        .abilities
        .iter()
        .any(|a| a.id == ability && a.is_characteristic_defining)
}

/// The members `effect` applies to, decided against the live board (CR
/// 611.2c's "determined when the effect begins" is per application here).
fn affected_members(
    game: &GameState,
    board: &Board<'_>,
    effect: &ContinuousEffect,
    would_be: bool,
    layer_index: usize,
) -> Vec<ObjectId> {
    match &effect.affected_objects {
        named @ (ObjectSet::ThisObjectOnly | ObjectSet::Fixed(_) | ObjectSet::Host) => {
            named.named_objects(game, effect.source).into_iter().flatten().filter(|id| board.has_frame(*id)).collect()
        }
        ObjectSet::Filter { filter, zones } => {
            // §5b's asymmetry (`replacement-architecture.md`): the entering
            // object's own row is in its frame and reaches no other member,
            // because it is not on the battlefield yet and CR 604.3 makes
            // its static abilities function there.
            let candidates: &[ObjectId] = if would_be {
                std::slice::from_ref(&effect.source)
            } else {
                &board.members
            };
            let mut players = FilterPlayers::for_row_deriving_you(effect, game, board, layer_index);
            candidates
                .iter()
                .copied()
                .filter(|&id| {
                    // In one of the row's zones, checked first so a member the
                    // row does not reach costs no filter evaluation — which is
                    // every graveyard card on a board whose rows are all
                    // battlefield-scoped.
                    board.in_zones_or_entering(game, id, *zones)
                        && object_matches_filter(filter, id, &board.frames[&id], &mut players)
                })
                .collect()
        }
    }
}

/// The members a row affects right now, and where that answer came from.
enum Affected {
    /// The generating ability is gone (CR 604.2): the row applies to nothing.
    Gone,
    /// CR 613.6 — the effect started in an earlier layer, or an earlier row
    /// of it in this one; this is the set it locked, and neither the filter
    /// nor the existence check is asked again.
    Locked(Vec<ObjectId>),
    /// Decided against the live board just now.
    Fresh(Vec<ObjectId>),
}

fn row_affected(
    game: &GameState,
    board: &Board<'_>,
    effect: &ContinuousEffect,
    would_be: bool,
    layer_index: usize,
) -> Affected {
    if board.track_started
        && let Some(locked) = board.started.get(&effect.group()) {
        return Affected::Locked(locked.clone());
    }
    if !static_ability_still_exists(game, board, effect, layer_index) {
        return Affected::Gone;
    }
    Affected::Fresh(affected_members(game, board, effect, would_be, layer_index))
}

/// What `app` would apply to if it applied now. Empty when its ability is
/// gone, when its filter matches nothing, or when a CDA has been stripped.
fn affected_by(game: &GameState, board: &Board<'_>, layer_index: usize, app: &Application<'_>) -> Vec<ObjectId> {
    match &app.kind {
        Kind::Effect { rows, would_be } => match row_affected(game, board, rows[0], *would_be, layer_index) {
            Affected::Gone => Vec::new(),
            Affected::Locked(t) | Affected::Fresh(t) => t,
        },
        Kind::Own { object, own, .. } => {
            if own.stripped(board, *object) {
                Vec::new()
            } else {
                vec![*object]
            }
        }
    }
}

/// The pre-images a hypothetical application overwrote, so it can be taken
/// back: each frame it touched (saved before its first write), and each CR
/// 613.6 lock it recorded (with what was there, if anything).
///
/// The hypothetical applies to the live board through the same functions
/// the real application uses, so every read the check makes afterwards —
/// existence, "you", the filter, a count — sees it without a second code
/// path; this is what makes that safe.
#[derive(Default)]
struct Journal {
    frames: Vec<(ObjectId, EffectiveCharacteristics)>,
    locks: Vec<(EffectGroup, Option<Vec<ObjectId>>)>,
}

impl Journal {
    fn save_frame(&mut self, board: &Board<'_>, id: ObjectId) {
        if !self.frames.iter().any(|(saved, _)| *saved == id) {
            self.frames.push((id, board.frames[&id].clone()));
        }
    }

    fn restore(self, board: &mut Board<'_>) {
        for (group, previous) in self.locks.into_iter().rev() {
            match previous {
                Some(set) => board.started.insert(group, set),
                None => board.started.remove(&group),
            };
        }
        for (id, frame) in self.frames {
            board.frames.insert(id, frame);
        }
    }
}

/// Apply one modification to the members it affects, resolving each against
/// the board before any frame is written.
fn write_affected(
    game: &GameState,
    board: &mut Board<'_>,
    layer_index: usize,
    modification: &EffectModification,
    origin: Option<&ContinuousEffect>,
    affected: &[ObjectId],
    journal: &mut Option<Journal>,
) {
    for &target in affected {
        // Resolved before the frame is mutated: a dynamic amount may read the
        // member being modified — a creature counting "creatures you control"
        // counts itself — and a half-applied frame must not be what it sees.
        let resolved = resolve_modification(modification, game, board, target, layer_index, origin);
        if let Some(journal) = journal.as_mut() {
            journal.save_frame(board, target);
        }
        let frame = board.frames.get_mut(&target).expect("a target is a member");
        apply_resolved(&resolved, frame, target);
    }
}

/// Apply `app` to every member it affects — for real, or under a `journal`
/// that lets it be taken back. The narrow half of
/// [`perform_telling_reached`]: a game's pass reads nothing of what it reached.
fn perform(game: &GameState, board: &mut Board<'_>, layer_index: usize, app: &Application<'_>, journal: &mut Option<Journal>) {
    perform_telling_reached(game, board, layer_index, app, journal, None);
}

/// [`perform`], telling `reached`, when a caller asks, each member it
/// affected, once.
fn perform_telling_reached(
    game: &GameState,
    board: &mut Board<'_>,
    layer_index: usize,
    app: &Application<'_>,
    journal: &mut Option<Journal>,
    mut reached: Option<&mut Vec<ObjectId>>,
) {
    match &app.kind {
        Kind::Effect { rows, would_be } => {
            for row in rows {
                let (affected, fresh) = match row_affected(game, board, row, *would_be, layer_index) {
                    Affected::Gone => continue,
                    Affected::Locked(affected) => (affected, false),
                    Affected::Fresh(affected) => (affected, true),
                };
                // A card left out of the pass is walked with this note (§13e
                // decision 1), so it is taken for the real application
                // alone, never under a hypothetical's journal. "You"
                // is read here, before the row writes anything, which is when
                // `affected_members` read it. A look-ahead's own row reaches its
                // source alone (§5b), wherever its filter points. A locked row
                // is noted wherever it points when its effect started on a
                // noted row, since CR 613.6 applies it to that start's set.
                let noted = journal.is_none()
                    && !*would_be
                    && !board.left_out.is_empty()
                    && (board.reaches_left_out(row) || (!fresh && board.start_noted(row.group())));
                if noted {
                    let set = if fresh {
                        EffectMembershipTest::Fresh { you: FilterPlayers::for_row_deriving_you(row, game, board, layer_index).you() }
                    } else {
                        EffectMembershipTest::Locked
                    };
                    board.note(game, layer_index, row, set);
                }
                let lock = (fresh && board.track_started).then(|| row.group());
                if let Some(group) = lock {
                    // Recorded even when empty: CR 613.6 locks the set at the
                    // layer the effect starts in, and an effect that found
                    // nothing there finds nothing later either.
                    if let Some(journal) = journal.as_mut() {
                        journal.locks.push((group, board.started.get(&group).cloned()));
                    }
                    board.started.insert(group, affected.clone());
                }
                write_affected(game, board, layer_index, &row.modification, Some(row), &affected, journal);
                if let Some(reached) = reached.as_deref_mut() {
                    let mut seen: IdSet<ObjectId> = reached.iter().copied().collect();
                    reached.extend(affected.into_iter().filter(|target| seen.insert(*target)));
                }
            }
        }
        Kind::Own { object, own, modification } => {
            if own.stripped(board, *object) {
                return;
            }
            write_affected(game, board, layer_index, modification, None, &[*object], journal);
            if let Some(reached) = reached {
                reached.push(*object);
            }
        }
    }
}

/// [`perform`], with `recorder` told the members `app` affected and what it
/// did to the object being explained: its frame before and after, or why
/// `app` did not affect it. That is decided before `app` applies, as
/// `perform`'s first `row_affected` decides it: whether its set could name
/// the object at all, and if the set does not include it, why not.
fn perform_recorded(
    game: &GameState,
    board: &mut Board<'_>,
    layer_index: usize,
    app: &Application<'_>,
    waited_for: Vec<ObjectId>,
    recorder: &mut Recorder,
) {
    let watched = recorder.watched().filter(|&id| could_name(game, board, app, id));
    // The object's frame, and why the application would miss it, both read
    // before it writes anything.
    let seen = watched.and_then(|id| {
        let before = board.frames.get(&id)?.clone();
        Some((id, before, missed(game, board, layer_index, app, id)))
    });
    let mut affected = Vec::new();
    perform_telling_reached(game, board, layer_index, app, &mut None, Some(&mut affected));
    let watched = seen.map(|(id, before, missed)| match board.frames.get(&id) {
        Some(after) if affected.contains(&id) => StepResult::Applied { before, after: after.clone() },
        _ => missed,
    });
    recorder.push(RecordedStep {
        layer: LAYER_ORDER[layer_index],
        by: app.applied_by(),
        timestamp: Some(app.timestamp),
        affected,
        watched,
        waited_for,
    });
}

/// Whether `app`'s set could name `id` at all: its own application, a row
/// whose filter reaches its zone, or a row that names it, its source or its
/// host. The rows a filter does not reach are not explained to it.
fn could_name(game: &GameState, board: &Board<'_>, app: &Application<'_>, id: ObjectId) -> bool {
    match &app.kind {
        Kind::Own { object, .. } => *object == id,
        Kind::Effect { rows, would_be } => {
            let row = rows[0];
            if *would_be {
                return row.source == id;
            }
            match &row.affected_objects {
                named @ (ObjectSet::ThisObjectOnly | ObjectSet::Fixed(_) | ObjectSet::Host) => {
                    named.named_objects(game, row.source).into_iter().flatten().any(|named| named == id)
                }
                ObjectSet::Filter { zones, .. } => board.in_zones_or_entering(game, id, *zones),
            }
        }
    }
}

/// Why `app` would not reach `id`, were it not to, read before it applies.
fn missed(game: &GameState, board: &Board<'_>, layer_index: usize, app: &Application<'_>, id: ObjectId) -> StepResult {
    match &app.kind {
        Kind::Own { .. } => StepResult::Gone,
        Kind::Effect { rows, would_be } => match row_affected(game, board, rows[0], *would_be, layer_index) {
            Affected::Gone => StepResult::Gone,
            Affected::Locked(set) if !set.contains(&id) => StepResult::LockedOut,
            Affected::Locked(_) | Affected::Fresh(_) => StepResult::NotMatched,
        },
    }
}

// ---------------------------------------------------------------------------
// The hypothetical — CR 613.8a(b) read literally.
// ---------------------------------------------------------------------------

/// A resolving arm's answer, comparable. `AsIs` modifications carry their own
/// answer and are never observed.
#[derive(Debug, PartialEq)]
enum Outcome {
    Controller(Option<(PlayerId, u32)>),
    SetPt(Option<(i32, i32)>),
    ModifyPt(Option<i32>, Option<i32>),
}

/// CR 613.8a(b)'s three questions about one application, answered against
/// the board as it is: does the effect exist, what does it apply to, and
/// what does it do to each of those things. Two observations of the same
/// application, one on either side of a hypothetical, differ exactly when
/// the hypothetical is a dependency.
#[derive(Debug, PartialEq)]
struct Observation {
    exists: bool,
    affected: Vec<ObjectId>,
    does: Vec<Outcome>,
}

fn observe(game: &GameState, board: &Board<'_>, layer_index: usize, app: &Application<'_>) -> Observation {
    let (exists, affected, modifications): (bool, Vec<ObjectId>, Vec<(&EffectModification, Option<&ContinuousEffect>)>) =
        match &app.kind {
            Kind::Effect { rows, would_be } => {
                let (exists, affected) = match row_affected(game, board, rows[0], *would_be, layer_index) {
                    Affected::Gone => (false, Vec::new()),
                    Affected::Locked(t) | Affected::Fresh(t) => (true, t),
                };
                (exists, affected, rows.iter().map(|r| (&r.modification, Some(*r))).collect())
            }
            Kind::Own { object, own, modification } => {
                let exists = !own.stripped(board, *object);
                let affected = if exists { vec![*object] } else { Vec::new() };
                (exists, affected, vec![(modification, None)])
            }
        };
    let mut does = Vec::new();
    for (modification, origin) in modifications {
        if !is_dynamic(modification) {
            continue;
        }
        for &target in &affected {
            let outcome = match resolve_modification(modification, game, board, target, layer_index, origin) {
                Resolved::AsIs(_) | Resolved::Grant(..) => continue,
                Resolved::Controller(c) => Outcome::Controller(c),
                Resolved::SetPt(pt) => Outcome::SetPt(pt),
                Resolved::ModifyPt(p, t) => Outcome::ModifyPt(p, t),
            };
            does.push(outcome);
        }
    }
    Observation { exists, affected, does }
}

/// CR 613.8a — does `a` depend on `b`?
///
/// Clause (a), the same layer, holds by construction. Clause (c) is a flag
/// comparison. Clause (b) is decided in two steps: the static channel check
/// (what `a` reads against what `b` writes, and — for a read of `a`'s own
/// source — whether `b` reaches that source at all), then, for the pairs it
/// cannot settle, the hypothetical: apply `b` to the live board under a
/// journal, observe `a` again, take `b` back. "The dependency has to be
/// actual for the current game state being built, not theoretical" (the
/// judge answer in `plans/references/`): Blood Moon depends on Ashaya only
/// while there is a nontoken creature for Ashaya to reach.
///
/// `b_affected` memoizes what `b` affects across the pairs of one iteration.
fn depends_on(
    game: &GameState,
    board: &mut Board<'_>,
    layer_index: usize,
    a: &Application<'_>,
    b: &Application<'_>,
    b_affected: &mut Option<Vec<ObjectId>>,
) -> bool {
    // CR 613.8a(c).
    if a.is_cda() != b.is_cda() {
        return false;
    }
    let on_source = a.reads.source.intersects(b.writes);
    let on_members = a.reads.members.intersects(b.writes);
    if !on_source && !on_members {
        return false;
    }
    let affected = b_affected.get_or_insert_with(|| affected_by(game, board, layer_index, b));
    if affected.is_empty() {
        return false;
    }
    if !on_members && !affected.contains(&a.source_object()) {
        return false;
    }

    game.diagnostics.record_dependency_check();
    let before = observe(game, board, layer_index, a);
    let mut journal = Some(Journal::default());
    perform(game, board, layer_index, b, &mut journal);
    let after = observe(game, board, layer_index, a);
    journal.expect("the journal was handed in").restore(board);
    before != after
}

/// Which pending application applies next — a position in `pending`, which
/// is in key order.
///
/// CR 613.8b: an application with no unapplied dependency is ready; the
/// members of a dependency loop are ready together and apply in timestamp
/// order. Both are "in a source component of the dependency graph's
/// condensation", and the earliest such application by the layer's key is
/// the next one — which is also what "waits to apply until just after all of
/// those effects have been applied" gives, since the moment the last
/// dependency applies the waiter is a candidate and sorts by its own key.
///
/// The fast path is the common case: the key-first application depends on
/// nothing, which the channel check almost always settles without a
/// hypothetical, and then it is next. One that reads nothing is settled with
/// no check, and that is what keeps a board of N creatures with counters, N
/// applications in a layer, linear. Only when the first does depend on something
/// is the whole graph built — over a handful of applications, so the closure
/// is Floyd–Warshall rather than anything cleverer.
///
/// `head_waits_on`, when given, gains each pending application the head
/// depends on, as indexes into `apps`: what an explanation says it waited for.
fn next_ready(
    game: &GameState,
    board: &mut Board<'_>,
    layer_index: usize,
    apps: &[Application<'_>],
    pending: &[usize],
    head_waits_on: Option<&mut Vec<usize>>,
) -> usize {
    let m = pending.len();
    if m == 1 {
        return 0;
    }
    let head = &apps[pending[0]];
    if head.reads.are_none() {
        return 0;
    }
    let mut affected: Vec<Option<Vec<ObjectId>>> = (0..m).map(|_| None).collect();
    let mut head_depends = vec![false; m];
    let mut head_waits = false;
    for j in 1..m {
        head_depends[j] = depends_on(game, board, layer_index, head, &apps[pending[j]], &mut affected[j]);
        head_waits |= head_depends[j];
    }
    if !head_waits {
        return 0;
    }
    if let Some(waits_on) = head_waits_on {
        for j in (1..m).filter(|&j| head_depends[j]) {
            if !waits_on.contains(&pending[j]) {
                waits_on.push(pending[j]);
            }
        }
    }

    let mut depends = vec![vec![false; m]; m];
    depends[0] = head_depends;
    for i in 1..m {
        for j in 0..m {
            if i != j {
                depends[i][j] =
                    depends_on(game, board, layer_index, &apps[pending[i]], &apps[pending[j]], &mut affected[j]);
            }
        }
    }
    // Transitive closure: `depends[i][j]` becomes "i waits, directly or
    // through others, on j".
    for k in 0..m {
        for i in 0..m {
            if depends[i][k] {
                for j in 0..m {
                    if depends[k][j] {
                        depends[i][j] = true;
                    }
                }
            }
        }
    }
    // A source component: everything i waits on waits back on i.
    for i in 0..m {
        if (0..m).all(|j| j == i || !depends[i][j] || depends[j][i]) {
            return i;
        }
    }
    unreachable!("a finite dependency graph's condensation has a source component")
}

/// Apply `layer` — CR 613.8's loop: decide dependencies against the live
/// board, apply the earliest ready application, re-evaluate (CR 613.8c),
/// until nothing is pending.
///
/// It applies as it orders, which is why §9's reserved `Vec<EffectId>`
/// return could not exist: after the k-th application the order of the rest
/// is a function of the first k. `recorder`, when given, is told each
/// application as it applies, with what it waited for (`explain`).
fn resolve_order_within_layer(
    game: &GameState,
    board: &mut Board<'_>,
    layer_index: usize,
    apps: Vec<Application<'_>>,
    mut recorder: Option<&mut Recorder>,
) {
    let mut pending: VecDeque<usize> = (0..apps.len()).collect();
    // Per application, what it waited for: kept only for a recorder, so the
    // game's own passes allocate nothing here.
    let mut waits: Vec<Vec<usize>> = if recorder.is_some() { vec![Vec::new(); apps.len()] } else { Vec::new() };
    while let Some(&head) = pending.front() {
        let next = next_ready(game, board, layer_index, &apps, pending.make_contiguous(), waits.get_mut(head));
        let Some(index) = pending.remove(next) else { break };
        match recorder.as_deref_mut() {
            None => {
                perform(game, board, layer_index, &apps[index], &mut None);
            }
            Some(recorder) => {
                let waited_for = waits[index].iter().map(|&j| apps[j].source_object()).collect();
                perform_recorded(game, board, layer_index, &apps[index], waited_for, recorder);
            }
        }
    }
}

/// One pass under a look-ahead: the working set plus the entering object,
/// through every layer.
pub(super) fn compute_board<'l>(game: &GameState, lookahead: Option<&'l Lookahead>) -> Board<'l> {
    compute_board_to(game, lookahead, None, LAYER_ORDER.len())
}

/// One pass stopped at `ceiling`: layers `LAYER_ORDER[..ceiling]` applied,
/// the frames as of the end of layer `ceiling - 1`. CR 613.2c's copiable
/// values are the one reader that wants less than the whole walk. `asked`
/// is [`Board::seed`]'s.
pub(super) fn compute_board_to<'l>(
    game: &GameState,
    lookahead: Option<&'l Lookahead>,
    asked: Option<ObjectId>,
    ceiling: usize,
) -> Board<'l> {
    compute_board_recorded(game, lookahead, asked, ceiling, None)
}

/// [`compute_board_to`], telling `recorder` each application in the order
/// applied: `explain`'s walk, and the layer tests' view of CR 613.8's
/// sequence.
pub(super) fn compute_board_recorded<'l>(
    game: &GameState,
    lookahead: Option<&'l Lookahead>,
    asked: Option<ObjectId>,
    ceiling: usize,
    recorder: Option<&mut Recorder>,
) -> Board<'l> {
    run_pass(game, lookahead, asked, ceiling, recorder, HiddenCards::LeftOut)
}

/// One full pass with every card in a hidden zone a row reaches in it:
/// what the debug audit compares a left-out card's
/// frame against (`layers-architecture.md` §13e decision 6).
#[cfg(debug_assertions)]
pub(super) fn compute_board_with_hidden_cards(game: &GameState) -> Board<'static> {
    run_pass(game, None, None, LAYER_ORDER.len(), None, HiddenCards::InPass)
}

fn run_pass<'l>(
    game: &GameState,
    lookahead: Option<&'l Lookahead>,
    asked: Option<ObjectId>,
    ceiling: usize,
    mut recorder: Option<&mut Recorder>,
    hidden: HiddenCards,
) -> Board<'l> {
    game.diagnostics.record_board_walk();
    let mut board = Board::seed(game, lookahead, asked, hidden);
    let watched = recorder.as_deref().and_then(Recorder::watched);
    if let Some(recorder) = recorder.as_deref_mut()
        && let Some(id) = watched
    {
        recorder.seeded(board.frames.get(&id));
    }
    for (layer_index, &layer) in LAYER_ORDER.iter().enumerate().take(ceiling) {
        let apps = applications_in_layer(game, &board, layer, layer_index);
        resolve_order_within_layer(game, &mut board, layer_index, apps, recorder.as_deref_mut());
        // CR 306.5b — a planeswalker's intrinsic ability, once its types are
        // settled. Each frame is its own, so the map's order is unobservable.
        if layer == Layer::Layer4Type {
            let before = watched.and_then(|id| board.frames.get(&id).cloned());
            for (&id, frame) in board.frames.iter_mut() {
                crate::engine::layers::intrinsic::add_intrinsic_entry_abilities(frame, id);
            }
            // Let-chains, not a tuple: a tuple would move the frame `before`
            // holds on every pass the game runs, where it is `None`.
            if let Some(recorder) = recorder.as_deref_mut()
                && let Some(id) = watched
                && let Some(before) = before
            {
                record_intrinsic(recorder, id, before, &board.frames[&id]);
            }
        }
    }
    board
}

/// CR 306.5b's ability as a step of `id`'s, when the end of layer 4 gave it
/// one: `before` is its frame ahead of the intrinsic abilities, `after` its
/// frame with them.
pub(super) fn record_intrinsic(
    recorder: &mut Recorder,
    id: ObjectId,
    before: EffectiveCharacteristics,
    after: &EffectiveCharacteristics,
) {
    if before.abilities.len() == after.abilities.len() {
        return;
    }
    recorder.push(RecordedStep {
        layer: Layer::Layer4Type,
        by: AppliedBy::IntrinsicLoyalty,
        timestamp: None,
        affected: vec![id],
        watched: Some(StepResult::Applied { before, after: after.clone() }),
        waited_for: Vec::new(),
    });
}

/// Whether `id` is one of the objects a layer pass computes together (its
/// members, `Board::seed`), which decides how the top-level entry computes
/// it.
pub(super) enum PassMembership {
    /// A battlefield entity, an object a `Fixed` row names, a source that
    /// joins (`source_joins`), or an object in a public zone some row reaches:
    /// a member of every pass. Rows are scanned rather than summarized —
    /// `Fixed` rows are few, and a miss is already a walk.
    Member,
    /// In the battlefield zone with no entity: a member of the pass that
    /// asks about it (see [`Board::seed`]).
    ZoneOnly,
    /// In a library or a hand some row reaches, and left out of every pass
    /// (`left_out_zones`): its own walk, with the pass's notes on each row
    /// reaching it.
    LeftOut,
    /// Reachable by no row: its own CDA walk.
    NonMember,
}

/// Whether `effect`'s source, in `source_zone`, is a member of every pass
/// even where no filter row reaches it (`layers-architecture.md` §13e
/// decision 2).
///
/// The pass reads a static row's source mid-layer — whether the ability still
/// exists (CR 604.2), who "you" is (CR 109.5) — and writes it when some row
/// reaches it. A walk of its own could not see what an earlier application in
/// the same layer did to it, so the source joins whenever a row can write it:
/// - **its own row, when that row is `ThisObjectOnly`.** `affected_members`
///   reaches a `ThisObjectOnly` source only through its frame in the pass, so a
///   static ability that changes its own card off the battlefield (CR 113.6b)
///   — Grist, the Hunger Tide being "a 1/1 Insect creature" everywhere but the
///   battlefield — would otherwise apply to nothing;
/// - **a row reaching its zone, when the pass leaves that zone out.** A
///   reached public zone is a member already. A hand card that grants flying
///   from the hand, beside Hollow Hands, is the case: the grant waits on the
///   strip (CR 613.8a) only if the pass can see the strip reach the source.
///
/// A resolution's row is neither: CR 613.7b fixes its "you" and its existence
/// is unconditional, so the pass never reads its source, and its set is
/// fixed as it begins (CR 611.2c), never `ThisObjectOnly`.
fn source_joins(effect: &ContinuousEffect, source_zone: Zone, left_out: ZoneSet) -> bool {
    matches!(effect.origin, EffectOrigin::StaticAbility { .. })
        && (matches!(effect.affected_objects, ObjectSet::ThisObjectOnly) || left_out.contains(source_zone))
}

/// The hidden zones a pass leaves out: every library and hand some row
/// reaches, less those the guard keeps in (`layers-architecture.md` §13e
/// decision 4).
///
/// A card is left out only where the pass could never read it, and two
/// things would let it:
/// - **(a) a row reaching the zone reads the board to resolve** (`is_dynamic`):
///   a count at 7c, or `SetController`'s "you" at layer 2. A walk after the
///   pass cannot see the frames it read mid-layer.
/// - **(b) two effects of one layer both reach the zone, and the pass's
///   CR 613.8 pre-check cannot rule the pair out** — `filter_reads` against
///   `writes_of`, the question `depends_on` asks before any hypothetical.
///   The hypothetical could then see a change in what one applies to
///   *through a card there*, and the order the pass decides on its members
///   would not be the whole board's. No printed card makes such a pair
///   depend; the pre-check's grain makes some of them look as though they
///   could (Biotransference's added Artifact beside Arcane Adaptation's
///   creature cards), and such a board keeps those zones in its passes.
///
/// Only an effect's *filter* is asked in (b): a condition reads the
/// battlefield, a graveyard or the source, and a dynamic amount is (a)'s.
///
/// Rows and nothing else, so `Board::seed` and `pass_membership` both call this
/// and cannot disagree. Empty, at one compare, on every board with no row
/// reaching a hidden zone.
pub(super) fn left_out_zones(game: &GameState) -> ZoneSet {
    let hidden = game.continuous_effects.summary().reachable_zones & ZoneSet::HIDDEN;
    if hidden.is_empty() {
        return ZoneSet::EMPTY;
    }
    // Per row reaching a hidden zone: its effect, its layer, the hidden zones
    // it reaches, and what its filter reads and its modification writes.
    let mut reaching: Vec<(EffectGroup, Layer, ZoneSet, Channels, Channels)> = Vec::new();
    let mut kept_in = ZoneSet::EMPTY;
    for row in game.continuous_effects.iter() {
        let ObjectSet::Filter { filter, zones } = &row.affected_objects else { continue };
        let reach = *zones & hidden;
        if reach.is_empty() {
            continue;
        }
        if is_dynamic(&row.modification) {
            kept_in |= reach;
            continue;
        }
        let is_static = matches!(row.origin, EffectOrigin::StaticAbility { .. });
        let you_channel = if is_static { Channels::CONTROLLER } else { Channels::NONE };
        let mut reads = Reads::default();
        filter_reads(filter, &mut reads, you_channel);
        reaching.push((row.group(), row.layer, reach, reads.members, writes_of(&row.modification)));
    }
    for (group, layer, reach, reads, _) in &reaching {
        for (other, other_layer, other_reach, _, writes) in &reaching {
            // One effect's rows are one application; CR 613.8a(a) pairs only
            // effects of one layer.
            if other == group || other_layer != layer {
                continue;
            }
            let shared = *reach & *other_reach;
            if !shared.is_empty() && reads.intersects(*writes) {
                kept_in |= shared;
            }
        }
    }
    hidden.without(kept_in)
}

pub(super) fn pass_membership(game: &GameState, id: ObjectId) -> PassMembership {
    if game.battlefield.contains_key(&id) {
        return PassMembership::Member;
    }
    let Some(zone) = game.objects.get(&id).map(|obj| obj.zone) else {
        return PassMembership::NonMember;
    };
    if zone == Zone::Battlefield {
        return PassMembership::ZoneOnly;
    }
    // In a zone some row reaches. Summarized rather than scanned: this is asked
    // for every card in every hidden zone the oracle ever queries, and the
    // summary answers `EMPTY` in one compare on any board with no zone-reaching
    // row. The zones the pass leaves out are worked out only for a card in a
    // reached hidden zone, the one card whose answer turns on them.
    let reached = game.continuous_effects.summary().reachable_zones.beyond_battlefield();
    let left_out = if (reached & ZoneSet::HIDDEN).contains(zone) {
        left_out_zones(game)
    } else {
        ZoneSet::EMPTY
    };
    // Every answer must agree with `Board::seed`, which appends the same
    // objects from the same scan and the same summary: a member the seed adds
    // and this call reports otherwise would be walked without the row that
    // made it a member.
    let named = game.continuous_effects.iter().any(|e| {
        matches!(&e.affected_objects, ObjectSet::Fixed(ids) if ids.contains(&id))
            || (e.source == id && source_joins(e, zone, left_out))
    });
    if named {
        return PassMembership::Member;
    }
    if left_out.contains(zone) {
        return PassMembership::LeftOut;
    }
    if reached.contains(zone) {
        return PassMembership::Member;
    }
    PassMembership::NonMember
}

/// `id`'s frame as of the end of layer `ceiling - 1`, from outside any pass:
/// through a pass stopped there for a member, through its own walk otherwise.
pub(super) fn frame_at_ceiling(game: &GameState, id: ObjectId, ceiling: usize) -> Option<EffectiveCharacteristics> {
    game.objects.get(&id)?;
    match pass_membership(game, id) {
        PassMembership::Member => compute_board_to(game, None, None, ceiling).take(id),
        PassMembership::ZoneOnly => compute_board_to(game, None, Some(id), ceiling).take(id),
        PassMembership::LeftOut => {
            let notes = crate::engine::layers::compute::pass_notes(game);
            compute_non_member(game, &Board::settled(), id, ceiling, &notes)
        }
        PassMembership::NonMember => compute_non_member(game, &Board::settled(), id, ceiling, &[]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::{fixtures, printings};
    use crate::test_support::{put_on_battlefield, setup_two_player_game};

    /// The order layer 4 applied its effects in, as `(source, reached)`.
    fn layer_4_order(game: &GameState) -> Vec<(ObjectId, Vec<ObjectId>)> {
        let mut recorder = Recorder::order_only();
        compute_board_recorded(game, None, None, LAYER_ORDER.len(), Some(&mut recorder));
        recorder
            .steps()
            .iter()
            .filter(|step| step.layer == Layer::Layer4Type)
            .filter_map(|step| match step.by {
                AppliedBy::Effect { source, .. } => Some((source, step.affected.clone())),
                _ => None,
            })
            .collect()
    }

    /// The judge answer's board, entered in the reverse of the order it
    /// applies in: Opalescence, then Ashaya, then Blood Moon, and Urborg
    /// with nothing left to apply to — three rounds, six pairs, exactly as
    /// the answer walks it.
    #[test]
    fn the_four_card_board_applies_opalescence_ashaya_blood_moon_and_urborg_never() {
        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, printings::grizzly_bears(), 0);
        let _forest = put_on_battlefield(&mut game, printings::forest(), 0);
        let urborg = put_on_battlefield(&mut game, printings::urborg_tomb_of_yawgmoth(), 0);
        let moon = put_on_battlefield(&mut game, printings::blood_moon(), 0);
        let ashaya = put_on_battlefield(&mut game, printings::ashaya_soul_of_the_wild(), 0);
        let opalescence = put_on_battlefield(&mut game, printings::opalescence(), 0);

        let order = layer_4_order(&game);
        let sources: Vec<ObjectId> = order.iter().map(|(source, _)| *source).collect();
        assert_eq!(sources, vec![opalescence, ashaya, moon, urborg]);

        let reached = |i: usize| -> IdSet<ObjectId> { order[i].1.iter().copied().collect() };
        assert_eq!(reached(0), IdSet::from_iter([moon]), "Opalescence makes Blood Moon a creature");
        assert_eq!(
            reached(1),
            IdSet::from_iter([ashaya, moon, bears]),
            "Ashaya adds Forest Land to herself, Blood Moon and any other nontoken creatures"
        );
        assert_eq!(
            reached(2),
            IdSet::from_iter([urborg, ashaya, moon, bears]),
            "Blood Moon changes all nonbasic lands to type Mountain, affecting Ashaya and Urborg and any other nontoken creatures"
        );
        assert!(reached(3).is_empty(), "Urborg no longer has an effect so we're done in layer 4");
    }

    /// The two Blood Moon pairs, one hypothetical each way: Urborg reaches
    /// the check and depends; Blood Moon's reads never overlap Urborg's
    /// writes on any member, so its side is settled statically.
    #[test]
    fn urborg_waits_for_blood_moon_and_the_reverse_pair_is_settled_statically() {
        let mut game = setup_two_player_game();
        let urborg = put_on_battlefield(&mut game, printings::urborg_tomb_of_yawgmoth(), 0);
        let moon = put_on_battlefield(&mut game, printings::blood_moon(), 1);
        let before = game.diagnostics.dependency_checks();
        let order = layer_4_order(&game);
        assert_eq!(order.iter().map(|(source, _)| *source).collect::<Vec<_>>(), vec![moon, urborg]);
        assert!(order[1].1.is_empty(), "Urborg's ability is gone by its turn");
        assert_eq!(game.diagnostics.dependency_checks() - before, 1, "one hypothetical: Urborg against Blood Moon");
    }

    /// A conditional static waits for what can falsify its condition,
    /// and the trace is where the *order* is visible rather than only its
    /// result. The Clause enters first and applies last; when its turn comes
    /// the Taiga is a Mountain and it reaches nothing.
    ///
    /// The reverse pair is settled statically, which is why there is exactly
    /// one hypothetical: Blood Moon reads land types and supertypes, and the
    /// Clause writes a creature subtype on creatures.
    #[test]
    fn a_conditional_static_applies_after_what_falsifies_its_condition() {
        let mut game = setup_two_player_game();
        let taiga = put_on_battlefield(&mut game, crate::cards::printings::taiga(), 0);
        let clause = put_on_battlefield(&mut game, fixtures::simian_clause(), 0);
        let bears = put_on_battlefield(&mut game, printings::grizzly_bears(), 0);
        let moon = put_on_battlefield(&mut game, printings::blood_moon(), 1);

        let before = game.diagnostics.dependency_checks();
        let order = layer_4_order(&game);
        assert_eq!(
            order.iter().map(|(source, _)| *source).collect::<Vec<_>>(),
            vec![moon, clause],
            "the Clause entered first and still applies second"
        );
        assert_eq!(order[0].1, vec![taiga], "Blood Moon reaches the one nonbasic land");
        assert!(order[1].1.is_empty(), "and by the Clause's turn there is no Forest");
        assert_eq!(
            game.diagnostics.dependency_checks() - before,
            1,
            "one hypothetical: the Clause against Blood Moon"
        );
        let _ = bears;
    }




    /// A layer whose applications are pairwise independent under the channel
    /// check never reaches the hypothetical: anthems write power, and nothing
    /// in layer 7c reads it.
    #[test]
    fn a_pairwise_independent_layer_runs_no_hypothetical() {
        let mut game = setup_two_player_game();
        for _ in 0..3 {
            put_on_battlefield(&mut game, printings::grizzly_bears(), 0);
            put_on_battlefield(&mut game, printings::glorious_anthem(), 0);
        }
        let before = game.diagnostics.dependency_checks();
        compute_board(&game, None);
        assert_eq!(game.diagnostics.dependency_checks(), before);
    }

    /// CR 305.7 in the channel table: setting a land to a basic land type
    /// writes its abilities, which is the whole of Urborg's dependency.
    #[test]
    fn set_subtypes_to_a_basic_land_type_writes_abilities() {
        use crate::types::card_types::{CreatureType, LandType};
        let mountain = EffectModification::SetSubtypes(crate::types::card_types::Subtypes::from([Subtype::Land(LandType::Mountain)]));
        assert!(writes_of(&mountain).intersects(Channels::ABILITIES));
        let goblin = EffectModification::SetSubtypes(crate::types::card_types::Subtypes::from([Subtype::Creature(CreatureType::Goblin)]));
        assert!(!writes_of(&goblin).intersects(Channels::ABILITIES));
        assert!(writes_of(&goblin).intersects(Channels::SUBTYPES));
        assert!(!writes_of(&EffectModification::ModifyPowerToughness {
            power: PtValue::Fixed(1),
            toughness: PtValue::Fixed(1),
        })
        .intersects(Channels::TYPES));
    }

    /// A board with an object in every zone, and two players' worth of hands
    /// and libraries.
    fn every_zone() -> GameState {
        use crate::test_support::{
            put_in_command_zone, put_in_exile, put_in_graveyard, put_in_hand, put_in_library, put_spell_on_stack,
            vanilla_creature,
        };
        let mut game = setup_two_player_game();
        for player in 0..2 {
            put_on_battlefield(&mut game, printings::grizzly_bears(), player);
            put_in_hand(&mut game, vanilla_creature(2, 2, &[]), player);
            put_in_library(&mut game, vanilla_creature(2, 2, &[]), player);
            put_in_library(&mut game, printings::forest(), player);
            put_in_graveyard(&mut game, vanilla_creature(2, 2, &[]), player);
            put_in_exile(&mut game, vanilla_creature(2, 2, &[]), player);
        }
        put_in_command_zone(&mut game, vanilla_creature(2, 2, &[]), 0);
        put_spell_on_stack(&mut game, vanilla_creature(2, 2, &[]), 1);
        game
    }

    /// `Board::seed` and `pass_membership` agree on every object in every zone
    /// (`layers-architecture.md` §13e): a member the seed adds and
    /// `pass_membership` reports otherwise would be walked without the row that
    /// made it a member. And a card is `LeftOut` exactly when it sits in a
    /// zone `left_out_zones` names and nothing else makes it a member.
    #[test]
    fn seed_and_pass_membership_agree_on_every_zone() {
        use crate::test_support::{put_in_hand, put_in_library, continuous_effect_on};

        let mut boards: Vec<(&str, GameState)> = Vec::new();
        boards.push(("no row", every_zone()));

        let mut game = every_zone();
        put_on_battlefield(&mut game, fixtures::lattice_colorless_clause(), 0);
        boards.push(("Lattice's clause: every zone but the battlefield", game));

        let mut game = every_zone();
        put_on_battlefield(&mut game, fixtures::library_assassins(), 0);
        put_on_battlefield(&mut game, fixtures::library_artificer(), 1);
        boards.push(("the guard keeps the libraries in", game));

        let mut game = every_zone();
        put_on_battlefield(&mut game, fixtures::lattice_colorless_clause(), 0);
        put_in_hand(&mut game, fixtures::pocket_griffin(), 1);
        boards.push(("a static source in a hand left out", game));

        let mut game = every_zone();
        put_in_library(&mut game, fixtures::grist_insect_clause(), 1);
        boards.push(("a ThisObjectOnly source in a library nothing reaches", game));

        let mut game = every_zone();
        put_on_battlefield(&mut game, fixtures::lattice_colorless_clause(), 0);
        let named = put_in_library(&mut game, printings::grizzly_bears(), 1);
        let timestamp = game.allocate_timestamp();
        game.continuous_effects.add(continuous_effect_on(
            named,
            Layer::Layer7cModifyPT,
            timestamp,
            EffectModification::ModifyPowerToughness { power: PtValue::Fixed(1), toughness: PtValue::Fixed(1) },
        ));
        boards.push(("a Fixed-named card in a library left out", game));

        for (name, game) in &boards {
            let seeded: IdSet<ObjectId> = Board::seed(game, None, None, HiddenCards::LeftOut).members.into_iter().collect();
            let left_out = left_out_zones(game);
            for (id, obj) in game.objects.iter() {
                let membership = pass_membership(game, id);
                let member = matches!(membership, PassMembership::Member);
                assert_eq!(seeded.contains(&id), member, "{name}: {} in the {:?}", obj.card_data.name, obj.zone);
                if !member {
                    assert_eq!(
                        matches!(membership, PassMembership::LeftOut),
                        left_out.contains(obj.zone),
                        "{name}: {} in the {:?}",
                        obj.card_data.name,
                        obj.zone
                    );
                }
            }
        }
        // The boards say what they claim to.
        assert_eq!(left_out_zones(&boards[0].1), ZoneSet::EMPTY);
        assert_eq!(left_out_zones(&boards[1].1), ZoneSet::HIDDEN);
        assert_eq!(left_out_zones(&boards[2].1), ZoneSet::EMPTY, "both rows reach libraries alone, and the guard keeps them in");
        assert_eq!(left_out_zones(&boards[3].1), ZoneSet::HIDDEN);
    }

    /// A count of what happened is off `GameState`, and its "you" is the
    /// source's controller (CR 109.5), as the conditions that count the same
    /// history read it: "+1/+1 for each spell you've cast this turn" depends
    /// on whatever changes who controls its source.
    #[test]
    fn a_history_amount_reads_the_sources_controller() {
        use crate::types::effects::PlayerSet;
        use crate::types::history::{HistoryCount, HistorySpan, TurnFact};
        let cast = HistoryCount { players: PlayerSet::You, fact: TurnFact::SpellsCast, of: None };
        let mut reads = Reads::default();
        amount_reads(&AmountExpr::History(HistorySpan::ThisTurn, Box::new(cast)), &mut reads, Channels::CONTROLLER);
        assert_eq!((reads.source, reads.members), (Channels::CONTROLLER, Channels::NONE));
    }
}
