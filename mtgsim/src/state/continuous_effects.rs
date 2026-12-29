//! Storage for active continuous effects (CR 613).
//!
//! This is the data owner — lives on GameState. The computation logic
//! lives in `engine/layers/compute.rs`.

use std::sync::Arc;

use crate::engine::layers::types::{ContinuousEffect, EffectId, EffectModification, EffectOrigin, Layer, Timestamp};
use crate::state::duration_registry::{DurationRegistry, DurationRow};
use crate::types::ids::RowId;
use crate::types::effects::{Duration, ObjectSet};
use crate::types::ids::{IdSet, ObjectId, PlayerId};
use crate::types::triggers::EventKindMask;
use crate::engine::actions::GameActionKindMask;
use crate::types::zones::ZoneSet;

/// CR 613.7's storage order: layer first, then timestamp, with the registry's
/// own id breaking ties. `effects_in_layer` binary-searches on it.
impl DurationRow for ContinuousEffect {
    type SortKey = (Layer, Timestamp);

    fn id(&self) -> RowId {
        self.id
    }
    fn set_id(&mut self, id: RowId) {
        self.id = id;
    }
    fn source(&self) -> ObjectId {
        self.source
    }
    fn duration(&self) -> Duration {
        self.duration
    }
    fn controller(&self) -> PlayerId {
        self.controller
    }
    fn created_on_turn(&self) -> u32 {
        self.created_on_turn
    }
    fn sort_key(&self) -> Self::SortKey {
        (self.layer, self.timestamp)
    }
    fn refers_to(&self, object: ObjectId) -> bool {
        self.affected_objects.refers_to(object)
    }
    fn remove_reference_to(&mut self, object: ObjectId) -> bool {
        self.affected_objects.remove_reference_to(object)
    }
}

/// Cheap, registry-wide facts that let `compute_characteristics` skip work it
/// would otherwise have to do per object per layer.
///
/// `layers-architecture.md` §5.1 describes this struct with three more fields
/// (`touches_hidden_zones`, `touches_stack`, `has_active_cdas`) for the
/// hidden-zone fast path and CDA handling. Those land with the systems that
/// need them; the struct is introduced here with the one field that has a
/// caller, so the later work extends it rather than growing a parallel counter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegistryScopeSummary {
    /// True iff some `EffectGroup` has more than one row in the registry.
    ///
    /// CR 613.6's "started applying" bookkeeping only changes an answer for a
    /// CR-level effect the registry split across several rows — a single-row
    /// group is marked as started immediately after its only row applies, and
    /// nothing ever reads the mark. When this is false, `compute.rs` skips the
    /// bookkeeping entirely rather than hashing an `EffectGroup` twice per
    /// effect per layer. Worth 3.3x on a static-heavy board; see the comment
    /// on the `started` set in `apply_effects`.
    pub any_multi_row_group: bool,

    /// True iff some row can change an object's controller — i.e. some
    /// `EffectModification::SetController` is registered.
    ///
    /// `oracle::characteristics::get_effective_controller` needs this because
    /// CR 109.5 resolves a static ability's "you" against the source's
    /// *effective* controller, and asking for that means a layer walk of the
    /// source. When this is false, `chars.controller` provably cannot differ
    /// from the value the walk seeds it with — `PermanentState.controller`, or
    /// the owner off the battlefield — because Layer 2 is the only channel that
    /// writes it: no CDA lives in Layer 2 (CR 613.4a lists only 7a), and no
    /// counter touches controller. So the field read is the walk's answer, not
    /// an approximation.
    ///
    /// **Load-bearing, not a trim.** Forcing it off cost 83.7 → 107.2 ms/game on
    /// `fuzz_games --games 200 --seed 12345` with a control-changing card in the
    /// pool (2026-08-23); some twenty callers sit behind it, several inside
    /// per-permanent sweeps. A sharper per-object version was built and measured
    /// and is not faster — `codebase-state.md`'s "Before Layers" item 13 has the
    /// numbers, so it does not get rebuilt on the same reasoning.
    pub any_control_changing: bool,

    /// True iff some row can write a name (`EffectModification::writes_name`):
    /// a copy (CR 707.2), or a text-changing effect that renames (CR
    /// 612.5–612.9). When it is false, an object's name is its card's unless it
    /// entered as a copy or is face-down (CR 708.2a), which the event record's
    /// names lean on (`NamesAsAnnounced`).
    pub any_name_writing_row: bool,

    /// True iff some row grants an ability whose body is an
    /// `Effect::Replacement` — i.e. some object on the battlefield may have a
    /// replacement ability that it did not print.
    ///
    /// The other half of `engine::replacement::gather`'s fast-path gate.
    /// `GameState::replacement_ability_sources` records printed replacement
    /// abilities at ETB; a Layer 6 `GrantAbility` can put one on an object that
    /// never printed it, and nothing at ETB could have known. Between the two
    /// the gate is **sound**: an object can only *have* a static replacement
    /// ability if it printed one or a registry row granted it one.
    ///
    /// Narrower than "any grant at all" on purpose. Granting keywords and
    /// abilities is common — the gate would be permanently on, and the fast
    /// path would buy nothing on exactly the boards that are most expensive to
    /// walk.
    ///
    /// **Two fields, and "unattributed" is their word for it**: a
    /// replacement ability an object has on its effective list without
    /// having printed it, which neither printed set
    /// (`GameState::replacement_ability_sources`, its zone twin) can name.
    /// Two producers put one there, a Layer 6 grant and a copy row (CR 707.2a),
    /// and the gather needs to know *where such an object can be*, because it
    /// sweeps every zone a static ability can function in (CR 113.6) and a
    /// grant into a hand — Aminatou, Veil Piercer's shape — puts one on an
    /// object the battlefield sweep never visits. A row answers by its
    /// affected set, and the two shapes answer differently:
    ///
    /// - a `Filter` row names **zones**, and those go here — the gather walks
    ///   each of them whole while the row exists;
    /// - a `ThisObjectOnly`, `Fixed` or `Host` row names **objects**, and its
    ///   abilities' kinds go in [`Self::named_unattributed_replacement_kinds`]
    ///   — the gather reads the named objects off the rows, wherever they are,
    ///   for a proposal of one of those kinds, and walks no zone.
    ///
    /// `EMPTY` in both is "no such row", the structural zero every board
    /// without a grant or copy of a replacement ability gets.
    pub unattributed_replacement_zones: ZoneSet,

    /// The kinds of proposal the replacement abilities a grant or copy row
    /// over a named set (`ThisObjectOnly`, `Fixed`, `Host`) puts on its objects can
    /// answer ([`replacement_ability_kinds`]) — see
    /// [`Self::unattributed_replacement_zones`]. The gather reads those rows'
    /// objects only for a proposal of one of these kinds, as the dispatcher
    /// reads `named_unattributed_trigger_kinds`. Exact by construction: the
    /// rows' named objects are read wherever they are, so a `ThisObjectOnly` grant
    /// from a source in a graveyard is found there without the summary having
    /// to know which zone that is.
    pub named_unattributed_replacement_kinds: GameActionKindMask,

    /// True iff some row grants an ability whose body is an
    /// `Effect::Restriction` — i.e. some object on the battlefield may have a
    /// restriction ability that it did not print.
    ///
    /// The other half of `engine::restriction::is_prohibited`'s gate, and a
    /// separate flag rather than a widening of the replacement fields for
    /// their own stated reason: the two sweeps read different ability bodies,
    /// so a shared flag would turn each one's fast path on for the other's
    /// cards. Still a bool, and still split from its copied twin: the
    /// restriction sweep visits the battlefield alone, and its zone leg is
    /// owed against Abrupt Decay (`codebase-state.md` main item 146).
    pub any_granted_restriction: bool,

    /// True iff some `EffectModification::CopyFrom` row's captured values carry
    /// a static restriction ability.
    ///
    /// The copy leg of the *other* gate (`engine::restriction::predicate`,
    /// `copy-effects-architecture.md` §4.7). A summary flag rather than an
    /// insert into `GameState::restriction_ability_sources`, for that set's
    /// own reason: it is "a set rather than a count, so it cannot drift",
    /// cleared only at `cleanup_zone_state`, and a copy row can **expire**
    /// with no zone change. The summary is recomputed from the rows on every
    /// mutation, so it cannot drift at all. The replacement gate's copy leg
    /// is folded into the two unattributed fields above, since a copy row
    /// answers "where" the way a grant row does.
    pub any_copied_restriction: bool,

    /// True iff some row grants an ability whose body is an
    /// `Effect::CostModification` (through an "as long as" wrapper or not),
    /// and its copied twin — the granted and copied legs of
    /// `engine::cost_determination::cost_modifications_for`'s gate, split from the four flags
    /// above for their reason: the three sweeps read different ability
    /// bodies, so a shared flag would open each one's fast path for the
    /// others' cards. When either is on the gather sweeps every permanent
    /// rather than its source set (`cost-architecture.md` §3.1).
    pub any_granted_cost_modification: bool,
    pub any_copied_cost_modification: bool,

    /// True iff some row grants an ability whose body is an
    /// `Effect::TriggerMultiplier`, and its copied twin: the granted and
    /// copied legs of the dispatch's count (CR 603.2d), which sweeps every
    /// permanent while either is on, for the reason the pair above does.
    pub any_granted_trigger_multiplier: bool,
    pub any_copied_trigger_multiplier: bool,

    /// Where an object may carry a triggered ability it did not print — a
    /// Layer 6 grant, or a copy whose captured list carries one (CR 707.2a)
    /// — when the row names zones: a `Filter` row, whose zones the
    /// dispatcher walks whole while it exists.
    ///
    /// One field and not the granted and copied pair it was, for
    /// `unattributed_replacement_zones`' reason: the dispatcher's gate only
    /// ever reads the two OR-ed, so the split was a distinction no reader
    /// made.
    pub unattributed_trigger_zones: ZoneSet,
    /// The record kinds those `Filter` rows' triggered abilities read. The
    /// dispatcher walks their zones for every window, but the state check
    /// walks them only when this holds `BoardState`.
    pub unattributed_trigger_kinds: EventKindMask,

    /// The record kinds the triggered abilities read that a row naming its
    /// objects puts on them (`ThisObjectOnly`, `Fixed`, `Host`): a Cryptoplasm's
    /// copy of itself, a grant to one creature. `EMPTY` is no such row. The
    /// dispatcher reads the named objects off the rows, as the replacement
    /// gather's named leg does, and only for a window carrying one of these
    /// kinds, as the printed leg's mask does (`triggers-architecture.md` §11).
    pub named_unattributed_trigger_kinds: EventKindMask,

    /// The sources of every row that writes an ability list — a copy (Layer
    /// 1), a Layer 6 grant or removal of an ability, or a Layer 4 type change,
    /// since CR 305.6 and 305.7 give and take abilities with a land's type
    /// and a type is what the other rows' filters read (Blood Moon strips
    /// the lands Ashaya, Soul of the Wild makes). A batch that departs one of
    /// them can leave a surviving object with one list before the event and
    /// another after it, and CR 603.10 reads the one before
    /// (`engine::triggers::LookBackSnapshot`). Only a row that ends with its
    /// source ([`ContinuousEffect::ends_with_its_source`]): a resolution's
    /// "until end of turn" grant outlives the permanent whose ability made
    /// it, so that permanent leaving changes no list. Empty on a board with
    /// no such row, which is then one probe per batch.
    pub ability_list_sources: IdSet<ObjectId>,

    /// The union of every row's [`ObjectSet::reachable_zones`] — which zones
    /// the registry can name an object in at all.
    ///
    /// **The guard that keeps a zone-reaching filter free**
    /// (`layers-architecture.md` §13c decision 2). `Board::seed`'s working set
    /// is the battlefield plus whatever `beyond_battlefield()` names, so on
    /// every board that plays no zone-reaching card this is
    /// `ZoneSet::BATTLEFIELD` and the seed, `membership` and
    /// `compute_non_member` cost what they would without the field. That is a
    /// structural zero rather than a measured one, which matters because the
    /// alternative is walking every card in every library: four seats is ~400
    /// members a pass instead of ~40. Where a row does reach a library or a
    /// hand, the pass leaves those zones out (`layers::board::left_out_zones`)
    /// and a card there is walked only when something asks about it
    /// (`layers-architecture.md` §13e).
    ///
    /// A set rather than a `touches_hidden_zones: bool` confines the sweep to the
    /// zone a card actually reaches — Yixlid Jailer costs graveyards, not
    /// libraries (`codebase-state.md` layers item 9).
    ///
    /// **It is also the blast radius a finer memo invalidation would need**
    /// (owner review, 2026-09-14). The memo is keyed on the global `layer_epoch`,
    /// so any registry mutation invalidates every stored frame; invalidating only
    /// what a change can reach means naming the zones whose objects can have
    /// moved, which for a row arriving or leaving is exactly this field plus the
    /// battlefield. The radius must be the **union** of the masks before and
    /// after the mutation — a row being *removed* stops reaching the zone it
    /// reached, and the objects it was reaching are the ones whose frames are
    /// now stale.
    pub reachable_zones: ZoneSet,
}

impl RegistryScopeSummary {
    /// The flags for one list of rows, in one pass.
    ///
    /// The registry's own rows, or the rows a `layers::lookahead::Lookahead`
    /// holds *outside* it for an entering object — the walk's gates have to
    /// answer the same way for both, so one function computes both.
    pub fn of<'a>(effects: impl IntoIterator<Item = &'a ContinuousEffect>) -> Self {
        use crate::engine::layers::types::{EffectGroup, EffectModification};

        let mut seen: std::collections::HashSet<EffectGroup> = std::collections::HashSet::new();
        let mut summary = RegistryScopeSummary::default();
        for effect in effects {
            if !seen.insert(effect.group()) {
                summary.any_multi_row_group = true;
            }
            summary.reachable_zones |= effect.affected_objects.reachable_zones();
            summary.any_name_writing_row |= effect.modification.writes_name();
            // Where an object carrying an ability this row puts on it can be:
            // a `Filter` row says which zones, a named row says which objects,
            // for the kinds its abilities answer.
            let replacement_kinds = replacement_ability_kinds(effect);
            if !replacement_kinds.is_empty() {
                match &effect.affected_objects {
                    ObjectSet::Filter { zones, .. } => summary.unattributed_replacement_zones |= *zones,
                    ObjectSet::ThisObjectOnly | ObjectSet::Fixed(_) | ObjectSet::Host => {
                        summary.named_unattributed_replacement_kinds |= replacement_kinds
                    }
                }
            }
            // A triggered ability this row puts on what it reaches: a
            // `Filter` row's zones are walked whole, a named row's objects are
            // read by name, for the kinds its abilities read.
            let triggered_kinds = triggered_ability_kinds(effect);
            if !triggered_kinds.is_empty() {
                match &effect.affected_objects {
                    ObjectSet::Filter { zones, .. } => {
                        summary.unattributed_trigger_zones |= *zones;
                        summary.unattributed_trigger_kinds |= triggered_kinds;
                    }
                    ObjectSet::ThisObjectOnly | ObjectSet::Fixed(_) | ObjectSet::Host => {
                        summary.named_unattributed_trigger_kinds |= triggered_kinds
                    }
                }
            }
            if matches!(
                effect.modification,
                EffectModification::CopyFrom(_)
                    | EffectModification::GrantAbility(_)
                    | EffectModification::LoseAbility(_)
                    | EffectModification::LoseAllAbilities
                    | EffectModification::AddType(_)
                    | EffectModification::RemoveType(_)
                    | EffectModification::SetTypes(_)
                    | EffectModification::AddSubtype(_)
                    | EffectModification::RemoveSubtype(_)
                    | EffectModification::SetSubtypes(_)
                    | EffectModification::AddSupertype(_)
                    | EffectModification::RemoveSupertype(_)
                    | EffectModification::SetSupertypes(_)
            ) && effect.ends_with_its_source()
            {
                summary.ability_list_sources.insert(effect.source);
            }
            match &effect.modification {
                EffectModification::SetController(_) => summary.any_control_changing = true,
                EffectModification::GrantAbility(def) => {
                    if def.effect.restrictions().next().is_some() {
                        summary.any_granted_restriction = true;
                    }
                    if def.effect.cost_modifications().next().is_some() {
                        summary.any_granted_cost_modification = true;
                    }
                    if def.effect.trigger_multipliers().next().is_some() {
                        summary.any_granted_trigger_multiplier = true;
                    }
                }
                // CR 707.2a — the captured list is scanned rather than counted,
                // because both gates ask about a *body*, not about a copy. A
                // copy of a vanilla creature must not turn either fast path on.
                EffectModification::CopyFrom(values) => {
                    for ability in values.abilities.iter() {
                        if ability.effect.restrictions().next().is_some() {
                            summary.any_copied_restriction = true;
                        }
                        if ability.effect.cost_modifications().next().is_some() {
                            summary.any_copied_cost_modification = true;
                        }
                        if ability.effect.trigger_multipliers().next().is_some() {
                            summary.any_copied_trigger_multiplier = true;
                        }
                    }
                }
                _ => {}
            }
        }
        summary
    }

}

/// The record kinds the triggered abilities a row puts on the objects it
/// reaches can read — a Layer 6 grant of one, or a copy whose captured list
/// carries them (CR 707.2a) — and `EMPTY` for a row that puts none: the
/// dispatcher's granted and copied legs, `replacement_ability_kinds`' twin.
/// Asked by the summary to say where such an object can be and what it can
/// read, and by the dispatcher to read a named row's objects for a window of
/// one of those kinds.
pub fn triggered_ability_kinds(effect: &ContinuousEffect) -> EventKindMask {
    use crate::engine::layers::types::EffectModification;
    
    let kinds = |def: &crate::objects::card_data::AbilityDef| match def.effect.as_trigger() {
        Some(trigger) => trigger.record_kinds(),
        None => EventKindMask::EMPTY,
    };
    match &effect.modification {
        EffectModification::GrantAbility(def) => kinds(def),
        EffectModification::CopyFrom(values) => {
            values.abilities.iter().fold(EventKindMask::EMPTY, |mask, ability| mask | kinds(ability))
        }
        _ => EventKindMask::EMPTY,
    }
}

/// The kinds of proposal the static replacement abilities this row puts on
/// the objects it affects can answer from where those objects are — a Layer
/// 6 grant of one, or a copy whose captured list carries one (CR 707.2a) —
/// and `EMPTY` for a row that puts none: `triggered_ability_kinds`' twin.
/// Through an "as long as" clause too, since the gather sees through it.
/// Asked by the summary to say where such an object can be and what it can
/// answer, and by `engine::replacement::gather`'s named leg to read a row's
/// objects for a proposal of one of those kinds.
pub fn replacement_ability_kinds(effect: &ContinuousEffect) -> GameActionKindMask {
    use crate::engine::layers::types::EffectModification;

    let kinds = |def: &crate::objects::card_data::AbilityDef| {
        def.effect.replacements().fold(GameActionKindMask::EMPTY, |mask, (_, replacement)| mask | replacement.action_kinds_in_place())
    };
    match &effect.modification {
        EffectModification::GrantAbility(def) => kinds(def),
        EffectModification::CopyFrom(values) => {
            values.abilities.iter().fold(GameActionKindMask::EMPTY, |mask, ability| mask | kinds(ability))
        }
        _ => GameActionKindMask::EMPTY,
    }
}

/// Owns all active continuous effects in the game.
///
/// The `Vec`, the id counter and the CR 514.2 expiry hooks live in
/// [`DurationRegistry`], which this type owns and delegates to; what stays here
/// is what is specific to *layered* effects — the CR 613.7 layer slice and the
/// summary flags.
#[derive(Debug, Clone)]
pub struct ContinuousEffectRegistry {
    effects: DurationRegistry<ContinuousEffect>,
    summary: RegistryScopeSummary,
}

impl ContinuousEffectRegistry {
    pub fn new() -> Self {
        ContinuousEffectRegistry {
            effects: DurationRegistry::new(),
            summary: RegistryScopeSummary::default(),
        }
    }

    /// Registry-wide summary flags. See `RegistryScopeSummary`.
    pub fn summary(&self) -> &RegistryScopeSummary {
        &self.summary
    }

    /// How many times the rows have changed — one half of
    /// `GameState::layer_epoch`. The rows are a layer-walk input, and this is
    /// their bump: `DurationRegistry` counts every add, remove and in-place
    /// edit that actually changed a row, so a CR 514.2 expiry pass that
    /// removes nothing — both run every turn — costs no memoized frame, and
    /// an in-place re-stamp costs exactly one.
    pub fn mutations(&self) -> u64 {
        self.effects.generation()
    }

    /// The id the next [`Self::add`] will assign, read without advancing it:
    /// CR 614.12's look-ahead names its would-be rows by it, so a grant among
    /// them mints the id its registration will (`AbilityId::granted_by`).
    pub fn next_id(&self) -> EffectId {
        self.effects.next_id()
    }

    /// The id an add will assign after `adds` more, `0` being
    /// [`Self::next_id`]: the rest of a look-ahead's would-be rows.
    pub fn next_id_after(&self, adds: usize) -> EffectId {
        self.effects.next_id_after(adds)
    }

    /// Run a mutation against the rows, then rebuild the summary.
    ///
    /// Every mutating method funnels through here. The summary is derived
    /// state, and a path that skipped the rebuild would show up as a silently
    /// skipped existence check — the exact class of bug the Layer 2 phase
    /// existed to remove.
    fn mutating<R>(&mut self, f: impl FnOnce(&mut DurationRegistry<ContinuousEffect>) -> R) -> R {
        let out = f(&mut self.effects);
        self.recompute_summary();
        out
    }

    /// Remove the rows a static ability of `source` generated, leaving every
    /// row a *resolution* created (CR 613.7b) in place.
    ///
    /// **The zone-general counterpart of [`Self::remove_rows_ending_with`],
    /// and narrower than it on purpose** (LK, `layers-architecture.md` §13d
    /// decision 3): it spares a resolution's "for as long as" too, which off
    /// the battlefield has no source on the battlefield to last as long as. A
    /// resolving instant registers its row with `source` = the spell and then
    /// moves stack → graveyard, so a broader sweep on *that* zone change would
    /// delete every pump spell's effect as the spell hit the graveyard.
    ///
    /// **Hygiene, in the sense that the answer is the same either way** — not
    /// a trade against correctness. CR 604.2's existence check re-asks at
    /// every layer whether the ability is still there and still functions
    /// where its source now is, so a row this failed to remove would apply to
    /// nothing. What the call buys is that a card bouncing between two zones
    /// does not accumulate dead rows.
    pub fn remove_static_by_source(&mut self, source: ObjectId) -> Vec<Arc<ContinuousEffect>> {
        self.mutating(|rows| {
            rows.retain(|row| !row.generated_by_a_static_ability_of(source))
        })
    }

    /// CR 613.7a, third sentence: `source` received a new timestamp, so every
    /// effect its static abilities generate receives it too, keeping their
    /// relative order. Rows from resolutions (CR 613.7b) keep the timestamp of
    /// the effect that created them and are not touched. Returns how many rows
    /// moved. `GameState::attach` is the caller (CR 613.7e).
    pub fn retime_static_rows(&mut self, source: ObjectId, timestamp: Timestamp) -> usize {
        self.mutating(|rows| {
            rows.update_rows(
                |row| row.generated_by_a_static_ability_of(source) && row.timestamp != timestamp,
                |row| row.timestamp = timestamp,
            )
        })
    }

    /// Recompute `summary` from scratch.
    ///
    /// A full walk on every mutation rather than incremental counters: adds and
    /// removes are rare next to reads, and a counter that drifts would show up
    /// as a silently skipped existence check.
    fn recompute_summary(&mut self) {
        self.summary = RegistryScopeSummary::of(self.effects.iter());

        debug_assert!(
            self.effects.is_sorted(),
            "registry order invariant violated after mutation"
        );
    }

    /// Register a new continuous effect. Returns its unique ID.
    ///
    /// Placement is `DurationRegistry::add`'s: `(layer, timestamp)` from
    /// `sort_key`, then the id it just allocated. `EffectId` as the sub-order is
    /// doing real work rather than breaking an accidental tie — see
    /// `effects_in_layer`.
    pub fn add(&mut self, effect: ContinuousEffect) -> EffectId {
        // CR 604.3a(3) — a CDA affects only the object that has it, so it needs no
        // `ObjectSet` and never becomes a registry row; `layers::cda` applies them
        // off the object's own ability list. Layer 7a is the CDA-only sublayer, so
        // a row landing here was routed through registration and would apply twice.
        debug_assert!(
            effect.layer != Layer::Layer7aCdaPT,
            "Layer 7a is applied intrinsically, never from the registry (CR 604.3a(3)); effect from source {:?} tried to register there",
            effect.source
        );

        self.mutating(|rows| rows.add(effect))
    }

    /// Remove a specific effect by its ID. Returns the removed effect if found.
    pub fn remove(&mut self, id: EffectId) -> Option<Arc<ContinuousEffect>> {
        self.mutating(|rows| rows.remove(id))
    }

    /// Remove all effects generated by a given source object.
    pub fn remove_by_source(&mut self, source: ObjectId) -> Vec<Arc<ContinuousEffect>> {
        self.mutating(|rows| rows.remove_by_source(source))
    }

    /// Remove the rows that end as `source` leaves the battlefield
    /// ([`ContinuousEffect::ends_with_its_source`]): its static abilities'
    /// and a resolution's "for as long as" it is there. A resolution's row
    /// with any other duration names `source` too (CR 113.7a) and outlives
    /// it (CR 611.2a).
    pub fn remove_rows_ending_with(&mut self, source: ObjectId) -> Vec<Arc<ContinuousEffect>> {
        self.mutating(|rows| rows.retain(|row| !(row.source == source && row.ends_with_its_source())))
    }

    /// [`DurationRegistry::remove_rows_ending_with_control_of`], through
    /// [`Self::mutating`] only when a row would end, since every control
    /// sweep asks it of every change.
    pub fn remove_rows_ending_with_control_of(&mut self, source: ObjectId, new_controller: PlayerId) -> Vec<Arc<ContinuousEffect>> {
        let ends = |row: &ContinuousEffect| {
            row.source == source && row.duration.ends_with_control_of_its_source() && row.controller != new_controller
        };
        if !self.effects.iter().any(ends) {
            return Vec::new();
        }
        self.mutating(|rows| rows.remove_rows_ending_with_control_of(source, new_controller))
    }

    /// CR 400.7 — [`DurationRegistry::remove_references_to`], through
    /// [`Self::mutating`] only when a row refers to `object`, so the summary
    /// is rebuilt for a write and not for every move. The same name as the
    /// method it wraps, as [`Self::remove_by_source`] has: this registry's
    /// writes all rebuild the summary. Returns whether a row changed.
    pub fn remove_references_to(&mut self, object: ObjectId) -> bool {
        if !self.effects.iter().any(|row| row.refers_to(object)) {
            return false;
        }
        self.mutating(|rows| rows.remove_references_to(object, |_| false))
    }

    /// CR 613.7 and 707.4 — `object` is taking a copy that lasts as long as
    /// it does, which hides every earlier copy a resolution made of it for
    /// that whole time: a copy row sets every copiable value (CR 707.2, its
    /// exceptions made at the capture), and the later one applies last. So
    /// `object` leaves each such row, a row left about nothing goes, and so do
    /// the rows its copied static abilities generated for `object`
    /// (`AbilityId::copied_by`). Returns whether a row changed.
    ///
    /// A resolution's rows only, whose timestamps are fixed (CR 613.7b). A
    /// static ability's copy row has its source's, which CR 613.7e can move
    /// past the new copy's, so it may show again.
    pub fn retire_earlier_copies_of(&mut self, object: ObjectId) -> bool {
        let hidden: Vec<EffectId> = self
            .effects
            .iter()
            .filter(|row| {
                row.origin == EffectOrigin::Resolution
                    && matches!(row.modification, EffectModification::CopyFrom(_))
                    && row.affected_objects.refers_to(object)
            })
            .map(|row| row.id)
            .collect();
        if hidden.is_empty() {
            return false;
        }
        self.mutating(|rows| {
            rows.remove_references_to(object, |row| !hidden.contains(&row.id));
            rows.retain(|row| {
                !(row.source == object
                    && matches!(row.origin, EffectOrigin::StaticAbility { ability, .. }
                        if ability.granting_row().is_some_and(|copy| hidden.contains(&copy))))
            });
        });
        true
    }

    /// All effects in a layer, already in application order (CR 613.7).
    ///
    /// No sorting happens here. The rows are *maintained* in
    /// `(layer, timestamp, id)` order by `add`, so a layer is a contiguous
    /// range and this is two binary searches and a slice.
    ///
    /// `EffectId` is the sub-order within a timestamp, and it is doing real
    /// work rather than breaking an accidental tie: CR 613.7a gives every
    /// continuous effect from a static ability of one object *the object's*
    /// timestamp, so all of an object's static-ability effects share one by
    /// design. Ids are assigned in registration order and never reused, which
    /// is what 613.7a's "the relative order of those timestamps remains the
    /// same" asks for.
    ///
    /// Removals preserve order for the same reason — see
    /// `DurationRegistry::retain`.
    ///
    /// Timestamp order only: the board pass (`engine::layers::board`) applies
    /// CR 613.8's dependency order over this slice.
    pub fn effects_in_layer(&self, layer: Layer) -> &[Arc<ContinuousEffect>] {
        debug_assert!(self.effects.is_sorted(), "registry order invariant violated");
        let all = self.effects.as_slice();
        let lo = all.partition_point(|e| e.layer < layer);
        let hi = all.partition_point(|e| e.layer <= layer);
        &all[lo..hi]
    }

    /// Iterate over all registered effects.
    pub fn iter(&self) -> impl Iterator<Item = &ContinuousEffect> {
        self.effects.iter()
    }

    /// Returns true if no effects are registered.
    pub fn is_empty(&self) -> bool {
        self.effects.is_empty()
    }

    /// Number of registered effects.
    pub fn len(&self) -> usize {
        self.effects.len()
    }

    /// Remove effects that expire during the cleanup step (rule 514.2).
    pub fn remove_expired_at_cleanup(
        &mut self,
        active_player: PlayerId,
        current_turn: u32,
    ) -> Vec<Arc<ContinuousEffect>> {
        self.mutating(|rows| rows.remove_expired_at_cleanup(active_player, current_turn))
    }

    /// Remove effects that expire at the start of a player's turn.
    pub fn remove_expired_at_turn_start(
        &mut self,
        active_player: PlayerId,
        current_turn: u32,
    ) -> Vec<Arc<ContinuousEffect>> {
        self.mutating(|rows| rows.remove_expired_at_turn_start(active_player, current_turn))
    }

    /// Allocate the next timestamp value.
    pub fn next_timestamp(counter: &mut Timestamp) -> Timestamp {
        let ts = *counter;
        *counter += 1;
        ts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::layers::types::*;
    use crate::types::effects::Duration;
    use crate::types::ids::new_object_id;
    use crate::test_support::continuous_effect_on;

    /// A row selecting its source through `ThisObjectOnly`, the variant these
    /// tests were written against; `Fixed(vec![source])` agrees with it only
    /// while the source is the one member.
    fn make_effect(source: ObjectId, layer: Layer, timestamp: Timestamp) -> ContinuousEffect {
        let pump = EffectModification::ModifyPowerToughness {
            power: PtValue::Fixed(1),
            toughness: PtValue::Fixed(1),
        };
        ContinuousEffect {
            affected_objects: ObjectSet::ThisObjectOnly,
            ..continuous_effect_on(source, layer, timestamp, pump)
        }
    }

    #[test]
    fn test_add_and_iter() {
        let mut reg = ContinuousEffectRegistry::new();
        let src = new_object_id();
        let id = reg.add(make_effect(src, Layer::Layer7cModifyPT, 1));
        assert_eq!(id, RowId::stamped_by_a_fresh_registry(1));
        assert_eq!(reg.len(), 1);
        assert_eq!(reg.iter().next().unwrap().id, RowId::stamped_by_a_fresh_registry(1));
        assert_eq!(reg.add(make_effect(src, Layer::Layer7cModifyPT, 2)), RowId::stamped_by_a_fresh_registry(2), "ids ascend");
    }

    #[test]
    fn test_remove_by_id() {
        let mut reg = ContinuousEffectRegistry::new();
        let src = new_object_id();
        let id1 = reg.add(make_effect(src, Layer::Layer7cModifyPT, 1));
        let _id2 = reg.add(make_effect(src, Layer::Layer7cModifyPT, 2));
        assert_eq!(reg.len(), 2);

        let removed = reg.remove(id1);
        assert!(removed.is_some());
        assert_eq!(reg.len(), 1);
    }

    /// CR 613.7a's third sentence, as `GameState::attach` asks for it: the
    /// source's static rows take the new timestamp and keep their relative
    /// order and their ids; its resolution rows (CR 613.7b) and every other
    /// source's rows are untouched; and the walk's epoch sees exactly one
    /// change — none at all when nothing had to move.
    #[test]
    fn test_retime_static_rows_moves_only_the_sources_static_rows() {
        let mut reg = ContinuousEffectRegistry::new();
        let src = new_object_id();
        let other = new_object_id();
        let ability = crate::types::ids::new_ability_id();
        let static_row = |ts| {
            let mut e = make_effect(src, Layer::Layer6Ability, ts);
            e.origin = EffectOrigin::StaticAbility { ability, clause: RowClause::Ability };
            e
        };
        let a = reg.add(static_row(1));
        let b = reg.add(static_row(1));
        let resolution = reg.add(make_effect(src, Layer::Layer6Ability, 2));
        let theirs = reg.add(make_effect(other, Layer::Layer6Ability, 3));
        // A static row of the same source in another layer moves with them and
        // stays in its own layer's range.
        let mut seven_c = make_effect(src, Layer::Layer7cModifyPT, 1);
        seven_c.origin = EffectOrigin::StaticAbility { ability, clause: RowClause::Ability };
        let c = reg.add(seven_c);
        let before = reg.mutations();

        assert_eq!(reg.retime_static_rows(src, 9), 3);
        assert_eq!(reg.mutations(), before + 1, "one write, one bump");

        let order: Vec<(EffectId, Timestamp)> =
            reg.effects_in_layer(Layer::Layer6Ability).iter().map(|e| (e.id, e.timestamp)).collect();
        assert_eq!(order, vec![(resolution, 2), (theirs, 3), (a, 9), (b, 9)]);
        let seven: Vec<(EffectId, Timestamp)> =
            reg.effects_in_layer(Layer::Layer7cModifyPT).iter().map(|e| (e.id, e.timestamp)).collect();
        assert_eq!(seven, vec![(c, 9)]);

        assert_eq!(reg.retime_static_rows(src, 9), 0, "already there");
        assert_eq!(reg.mutations(), before + 1, "and a no-op does not bump");
    }

    /// A fork shares the rows, so a CR 613.7e re-stamp on the fork copies only
    /// the row it re-stamps, and the original keeps its timestamps.
    #[test]
    fn a_forks_retime_copies_only_the_row_it_writes() {
        let mut reg = ContinuousEffectRegistry::new();
        let (src, other) = (new_object_id(), new_object_id());
        let ability = crate::types::ids::new_ability_id();
        for (source, ts) in [(src, 1), (other, 2)] {
            let mut e = make_effect(source, Layer::Layer6Ability, ts);
            e.origin = EffectOrigin::StaticAbility { ability, clause: RowClause::Ability };
            reg.add(e);
        }
        let mut fork = reg.clone();

        assert_eq!(fork.retime_static_rows(src, 9), 1);

        let stamps = |reg: &ContinuousEffectRegistry| -> Vec<(ObjectId, Timestamp)> {
            reg.iter().map(|e| (e.source, e.timestamp)).collect()
        };
        assert_eq!(stamps(&reg), vec![(src, 1), (other, 2)], "the original is untouched");
        assert_eq!(stamps(&fork), vec![(other, 2), (src, 9)]);
        let (was, now) = (reg.effects_in_layer(Layer::Layer6Ability), fork.effects_in_layer(Layer::Layer6Ability));
        assert!(Arc::ptr_eq(&was[1], &now[0]), "the row it did not write is still shared");
        assert!(!Arc::ptr_eq(&was[0], &now[1]));
    }

    #[test]
    fn test_remove_by_source() {
        let mut reg = ContinuousEffectRegistry::new();
        let src_a = new_object_id();
        let src_b = new_object_id();
        reg.add(make_effect(src_a, Layer::Layer7cModifyPT, 1));
        reg.add(make_effect(src_a, Layer::Layer6Ability, 2));
        reg.add(make_effect(src_b, Layer::Layer7cModifyPT, 3));

        let removed = reg.remove_by_source(src_a);
        assert_eq!(removed.len(), 2);
        assert_eq!(reg.len(), 1);
        assert_eq!(reg.iter().next().unwrap().source, src_b);
    }

    /// The battlefield sweep ends a static row (CR 611.3b) and a resolution's
    /// "for as long as" (611.2b), and leaves a resolution's "until end of
    /// turn" (611.2a); the look-back gate counts the same two as a source
    /// whose departure changes an ability list.
    #[test]
    fn the_battlefield_sweep_ends_only_the_rows_that_end_with_their_source() {
        let mut reg = ContinuousEffectRegistry::new();
        let src = new_object_id();
        let grant = |duration, origin| {
            let mut e = make_effect(src, Layer::Layer6Ability, 1);
            e.modification = EffectModification::LoseAllAbilities;
            e.duration = duration;
            e.origin = origin;
            e
        };
        let ability = crate::types::ids::new_ability_id();
        reg.add(grant(Duration::WhileThisObjectOnBattlefield, EffectOrigin::StaticAbility { ability, clause: RowClause::Ability }));
        reg.add(grant(Duration::WhileThisObjectOnBattlefield, EffectOrigin::Resolution));
        let lasting = reg.add(grant(Duration::UntilEndOfTurn, EffectOrigin::Resolution));
        assert!(reg.summary().ability_list_sources.contains(&src));

        let removed = reg.remove_rows_ending_with(src);
        assert_eq!(removed.len(), 2);
        assert_eq!(reg.iter().map(|row| row.id).collect::<Vec<_>>(), vec![lasting]);
        assert!(
            !reg.summary().ability_list_sources.contains(&src),
            "a row that outlives its source changes no list as it leaves"
        );
    }

    // COVERS-PARTIAL: ATOM-613.7-001
    #[test]
    fn test_effects_in_layer_sorted_by_timestamp() {
        let mut reg = ContinuousEffectRegistry::new();
        let src = new_object_id();
        reg.add(make_effect(src, Layer::Layer7cModifyPT, 5));
        reg.add(make_effect(src, Layer::Layer7cModifyPT, 2));
        reg.add(make_effect(src, Layer::Layer6Ability, 3));
        reg.add(make_effect(src, Layer::Layer7cModifyPT, 8));

        let layer7c = reg.effects_in_layer(Layer::Layer7cModifyPT);
        assert_eq!(layer7c.len(), 3);
        assert_eq!(layer7c[0].timestamp, 2);
        assert_eq!(layer7c[1].timestamp, 5);
        assert_eq!(layer7c[2].timestamp, 8);
    }

    #[test]
    fn test_is_empty() {
        let mut reg = ContinuousEffectRegistry::new();
        assert!(reg.is_empty());
        let src = new_object_id();
        reg.add(make_effect(src, Layer::Layer7cModifyPT, 1));
        assert!(!reg.is_empty());
    }

    // COVERS-PARTIAL: ATOM-611.2a-001
    #[test]
    fn test_remove_expired_at_cleanup_removes_until_end_of_turn() {
        let mut reg = ContinuousEffectRegistry::new();
        let src = new_object_id();
        // UntilEndOfTurn effect
        reg.add(make_effect(src, Layer::Layer7cModifyPT, 1));
        // WhileThisObjectOnBattlefield effect (should NOT be removed)
        let mut permanent_effect = make_effect(src, Layer::Layer7cModifyPT, 2);
        permanent_effect.duration = Duration::WhileThisObjectOnBattlefield;
        reg.add(permanent_effect);

        assert_eq!(reg.len(), 2);
        let removed = reg.remove_expired_at_cleanup(0, 1);
        assert_eq!(removed.len(), 1);
        assert_eq!(reg.len(), 1);
        assert_eq!(reg.iter().next().unwrap().duration, Duration::WhileThisObjectOnBattlefield);
    }

    #[test]
    fn test_remove_expired_at_turn_start_until_your_next_turn() {
        let mut reg = ContinuousEffectRegistry::new();
        let src = new_object_id();

        // Effect created by player 0 on turn 1, duration UntilYourNextTurn
        let mut effect = make_effect(src, Layer::Layer7cModifyPT, 1);
        effect.duration = Duration::UntilYourNextTurn;
        effect.controller = 0;
        effect.created_on_turn = 1;
        reg.add(effect);

        // Turn 1, player 0's turn — should NOT expire (same turn it was created)
        let removed = reg.remove_expired_at_turn_start(0, 1);
        assert_eq!(removed.len(), 0);
        assert_eq!(reg.len(), 1);

        // Turn 2, player 1's turn — should NOT expire (wrong player)
        let removed = reg.remove_expired_at_turn_start(1, 2);
        assert_eq!(removed.len(), 0);
        assert_eq!(reg.len(), 1);

        // Turn 3, player 0's next turn — SHOULD expire
        let removed = reg.remove_expired_at_turn_start(0, 3);
        assert_eq!(removed.len(), 1);
        assert_eq!(reg.len(), 0);
    }

    // The extra-turn case is `tests/phase_re1_integration_test.rs`,
    // `until_your_next_turn_expires_on_a_real_extra_turn`: it resolves Time
    // Walk and watches the row go, so the claim is made against the engine's
    // CR 500.7 turn queue rather than a hand-written turn number.
}
