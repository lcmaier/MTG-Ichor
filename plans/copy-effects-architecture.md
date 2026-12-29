# Copy Effects — CR 707, 712, 708, 729, and Layer 1

> **Status:** design, authored 2026-08-29 in answer to `codebase-state.md` →
> "Was the critical path complete? — audited 2026-08-27", which ran the "can't"
> discovery backwards as a detector and found this gap. CV-1, CV-2a, CV-2b and
> CV-1b have landed (§7a–§7d); the named phases in §7's table are unbuilt.
> **Authority:** the copy model — what a copiable value *is* in this engine,
> which mechanism each population uses, where a copy is produced, and the phase
> sequencing for CR 707 / 712 / 708 / 729 and CR 613.2's Layer 1. Where this
> contradicts `codebase-state.md`, that file wins on *what exists*; this file
> wins on *what is being built*. `CLAUDE.md` → "Critical path to v1" still owns
> the ordering against the other phases (this document proposes item **5c**).
> **Companions:** `layers-architecture.md` owns CR 613 and this document is a
> customer of its §5.2 termination argument and its §6 CDA provenance table —
> read both before §3. `replacement-architecture.md` §2a is as-built truth for
> every type Phase RB shipped and nothing here contradicts it; §5/§5c own the
> ETB look-ahead frame that §5.1 below re-scopes.
> **Supersedes:** ticket **D5** ("copy system") in
> `plans/archive/implementation-plan-final.md`, which 20 corpus atoms still cite.
> D5 was never built; nothing has to be unwound.

---

## 0. The budget — why this stays tight

The copy corpus is **1,093 clauses over 752 cards** that print the word, plus
**517 double-faced cards, 304 face-down producers and 34 mutate cards** that do
not. Four commitments, each falsifiable.

**One. A card is data, not code.** Adding a copy card touches `src/cards/*.rs`
and nothing else. The failure this rules out by name is an `EffectPrimitive::Clone`,
`EffectPrimitive::TokenCopy`, `EffectPrimitive::CopySpell` family — one primitive per
mechanic, which §3.3 replaces with one capture and four *producers* that all
carry the same payload.

**Two. There is one payload and it is a snapshot.** CR 707.2b and 707.2c make
copying a point-in-time capture, not a live reference. That single fact decides
the type (§3.2), refutes the CR 613.8 blocker (§5.2), keeps
`layers-architecture.md` §5.2's termination argument intact (§5.2), and is the
one invariant whose violation would move this whole track behind critical-path
item 7. It is stated as a rule, not an implementation detail.

**Three. The claim was measured, not asserted.** Every card was pulled and each
copy clause classified by *which engine mechanism would have to produce it*
(`plans/references/copy-census.py`, run 2026-08-29). §2.1's answer is six
mechanisms, of which the engine has **none**. The residual after classification
is 2 clauses and they are printed in §2.6. The script also audits its own rule
labels against `MTG-Rules/versions/tmnt.txt` at startup, which is the direct
answer to `rb-review.md` theme J1 — a census whose labels are wrong is worse
than no census, because it is citable.

**Four. Performance has one designated lever, and it is a gate that already
exists and is about to become unsound.** A Layer 1 row sits at the top of
`compute_characteristics`, the hottest path in the engine. It also defeats two
ETB-time scans that today decide what `gather` and the continuous-effect
registry ever look at (§4.7). Fixing those is not a follow-up; it is CV-1's
deliverable, because the failure mode is a card that silently does nothing.

**What this does *not* claim.** CR 712 (double-faced cards) is a second card
model, not a copy mechanism, and §4.5 scopes it as such rather than pretending
Layer 1 absorbs it. CR 729 (merging) and CR 708 (face-down) are named, sized and
given phases of their own (**`face-down-and-morph`**, **`merging-and-meld`**) rather than a type surface here
— with the one shape constraint they impose recorded in §3.2 so the door stays
open. And CR 707.10's
spell copies touch no layer at all; putting them in a "copy phase" because they
share a word would be the same error the tier table exists to prevent.

---

## 1. Verdict — the seam, answered first

### 1.1 The CR decides it, and the answer is "Layer 1 owns application, CR 707 owns the payload"

The question the audit asked was whether Layer 1 or CR 707 owns copying. It is
not a choice; CR 613.2c settles it in one sentence:

> **613.2c** After all rules and effects in layer 1 have been applied, the
> object's characteristics are its copiable values. (See rule 707.2.)

So **copiable values are the *output* of layer 1, not an input to it.** CR 707
defines what a copiable value is; CR 613.2a is where a copy effect is applied
and ordered. The engine's copiable-values object follows directly:

> **The copiable values of an object are `layers::copy::copiable_values(game, id)`:
> `board::frame_at_ceiling(game, id, END_OF_LAYER_1)`, taken into an owned
> `CopiableValues` at the moment the copy effect starts to apply** (and
> `copiable_values_on_battlefield` for every permanent in one
> `compute_board_to` pass), at the ceiling the existing `LAYER_ORDER` array
> already indexes.

This is worth stating as the doc's headline because it means the engine does
**not** need a new concept. It needs one new `EffectModification` arm, one
capture call at an existing entry point, and a rule about what the arm may
store.

### 1.2 One mechanism, not two — and the `CardData` swap is rejected

The audit's framing offered three candidates: a `CardData` swap at ETB, a Layer
1 row, or both, per population. **The answer is layer 1a's `CopyFrom` for
every permanent that copies another object** — a registry row for a copy that
begins after entry (Tier C), and the permanent's own
`PermanentState::entered_as`, applied at its timestamp, for one that entered as
a copy (Tier B); a token copy's values are its own `CardData` (§3.3, producer
3) — and the `CardData` swap is wrong
for three independent reasons. Recording all three because each kills it alone:

1. **It breaks the graveyard, via CR 400.7.** `move_object` preserves the
   `ObjectId` and the `GameObject`, so a swapped `Arc<CardData>` follows the
   permanent out of play. A Clone copying Grizzly Bears would be a *Grizzly
   Bears card* in its owner's graveyard, castable and searchable as one. CR
   707.2's copiable values are values of the permanent; the card is still Clone.
   `card_data` is documented as "the immutable printed card definition" and that
   doc comment is load-bearing.
2. **It has no timestamp, so it cannot be ordered.** CR 613.2a applies copy
   effects "in timestamp order". A base-characteristics swap is applied before
   layer 1 by construction and therefore sits outside the ordering that CR 707.3
   ("Objects that copy the object will use the new copiable values") requires
   when two copy effects meet.
3. **It cannot end.** 68 of Tier C's 81 clauses are `until end of turn`
   (§2.1). A swap has no `Duration` and nothing to expire.

The cost of the single mechanism is one indirection on the hottest path, and
§7's CV-1 measures it rather than assuming it.

### 1.3 The one rule that makes all of this hold

> **A copy row stores a snapshot of *values*, never a link to the donor.**
> `CopyFrom(Arc<CopiableValues>)`, captured once. The `Arc` shares that one
> immutable capture among the rows, forks and entries holding it, and nothing
> it points at can change. Never `CopyOf(ObjectId)`, resolved during the layer
> walk.

Three consequences, each argued where it belongs, and each of which flips if the
rule is broken:

- CR 707.2b ("changing the copiable values of the original object won't cause
  the copy to change") and 707.2c ("determined only at the time that effect
  first starts to apply") are *satisfied by construction* rather than by an
  explicit severing step.
- Under CR 613.8a(b), a value-carrying copy row is **independent of every other
  layer 1 effect** — nothing another effect does can change its text, its
  existence, what it applies to, or what it does. So copy work does **not**
  queue behind critical-path item 7. A row linked to its donor would be dependent
  and it would. → §5.2.
- A row linked to its donor would ask for another object's ceiling-1 frame from
  *inside* layer index 0, which is not a strict descent and therefore breaks
  `layers-architecture.md` §5.2's termination argument outright — two permanents
  copying each other is a real board, and CR 613.8b's dependency-loop fallback
  has no counterpart in the frame cache. → §5.2.

### 1.4 Why now

Three ordering facts.

1. **RC-4 is scheduled to produce a `CopyOnEnter` and it must not.**
   `replacement-architecture.md` §9 lists "the CR 616.1b/c buckets" in RC-4's
   scope. 616.1c cannot be produced without the whole capture-and-row spine
   below. §5.1 resolves this and the answer moves the split — which is the
   deadline this document was written against, and the reason it lands before
   RC-4 starts rather than after.
2. **`rb-review.md` I9 attached an obligation to this document by name**, and
   it turns out to have a twin nobody had found (§4.7). Two ETB-time scans read
   printed abilities; a Layer 1 copy defeats both; the failure mode of each is a
   card that silently does nothing, which is this project's named worst outcome.
3. **At authoring (2026-08-29), two shipped enum arms had no producer and
   one shipped comment was wrong about who would give them one** (CV-2a has
   since given `CopyAsEnters`, then `CopyOnEnter`, its producer). `ReplacementClass::CopyOnEnter` and
   `BackFaceUp` (`types/replacement.rs:324,326`) ship under a doc comment saying
   they arrive "in Phase RC-B". They do not; they arrive here. `Layer1Copy`
   (`engine/layers/types.rs:43`) is documented as "still a stub: the variant
   exists, nothing produces an effect in it".

---

## 2. Scope, measured

Every number below is `python plans/references/copy-census.py`, run 2026-08-29.
The mechanism table counts **clauses**; the population table counts **cards**.
They overlap by construction and are never summed. Neither is a work estimate —
§7 is.

### 2.1 The mechanism table

**Cards is the unit that matters here; clauses are shown for provenance only.**
The clause count is how the classifier partitions the corpus — that is what
produced the six mechanisms — but it is a poor size estimate for copying, and
that is a real difference from `cant-census.py`. A "can't" card can carry several
*independent* restrictions needing different enforcement points, so clauses are
the work. A copy card carries one mechanism and then a rider sentence about it
("You may choose new targets for the copy"), so **clauses count sentences, not
work**. Tier D is the extreme case: 542 clauses over 306 cards, because 186 of
those clauses are one shared CR 707.10c prompt.

| Tier | Mechanism the engine must build | CR | Cards | Clauses | Built? |
|---|---|---|---:|---:|---|
| **A** | Token copy — `CreateTokens` carrying copiable values | 707.1, 111.1 | **306** | 318 | ❌ |
| **B** | Enters as a copy — a CR 616.1c replacement | 707.5, 616.1c | **69** | 69 | ✅ CV-2a, CV-2b (`Rewrite::EnterAsCopy`), with the facilities §4.1a's "Not in CV-2" table names still owed |
| **C** | Becomes a copy — a Layer 1a continuous effect | 707.4, 707.2c | **81** | 81 | ✅ CV-1 (turn-bounded: Cytoshape, Mirrorweave) and CV-1b (copies that last: Cryptoplasm), §7a and §7d |
| **D** | Spell / ability copy — a stack object, **no layer** | 707.10 | **306** | 542 | ❌ |
| **E** | Cast a copy — create in the zone, then cast | 707.12–14 | **47** | 73 | ❌ |
| **F** | *Copy as subject* — the rules read a copy, nothing is produced | 707.1, 707.11 | 8 | 8 | n/a |
| ? | unclassified | — | 2 | 2 | printed in §2.6 |

Tiers A and D are the largest, and **D needs no layer system at all** — a copy
of a spell is a new object on the stack (CR 707.10), and its hard parts are the
retargeting rules rather than characteristics. That inversion — biggest
population, least coupling — is why §7 can ship it independently of everything
else.

Tier C is 81 cards and is the one that needs Layer 1, a timestamp and a
duration. **Size and difficulty run in opposite directions here**, which is the
one thing this table is shaped to make visible.

### 2.2 The population table — what the word search cannot see

Half the copiable-values corpus never prints "copy". A transforming DFC is a
copiable-values question (CR 712.2 → 613.2a) that says *transform*; a morph
creature is one (CR 708.2) that says *face down*; a mutate creature is one (CR
729.2a) that says *mutate*. Card counts, Commander-legal alongside:

| Population | CR | Cards | Commander-legal |
|---|---|---:|---:|
| Nonmodal DFC (transform) | 712.2 | **396** | 388 |
| Modal DFC | 712.3 | **100** | 98 |
| Meld | 712.4 | 21 | 21 |
| Flip card | 710.1 | 25 | 19 |
| Face-down producers (morph/megamorph/manifest/disguise/cloak) | 708.2a | **304** | 294 |
| Mutate — merges with a permanent | 729.1 | 34 | 34 |
| Says "transform" | 701.27 | 286 | 285 |
| Says "face down" | 708.2 | 113 | 105 |

**120 double-faced cards can *be* a commander** (88 transform + 32 modal). That
is the single number that decides §6.

### 2.3 Three things the detector's table got wrong

The 2026-08-27 audit is the reason this document exists and its conclusion is
correct. Three of its cells are not, and they are corrected here and in
`codebase-state.md` in the same PR.

| Claim | Correction |
|---|---|
| "CR 707 (copying), 712 (DFC/meld), 613.2 (Layer 1), **706**" | **706 is Rolling a Die.** The intended section is **708, Face-Down Spells and Permanents** — which is Layer 1b, has 10 uncovered atoms, and is a genuine member of the cluster |
| "**2,890** double-faced cards" | `is:dfc` is 2,890 and **2,243 of them are `layout:art_series`** — art cards with a signature on the back, not playable Magic and with no copiable values to model. Add `double_faced_token` (80) and `reversible_card` (71) and the rules-relevant population is **517**: 396 transform + 100 modal + 21 meld. The conclusion survives at 517; the *scoping* argument does not survive at 2,890, because a 5.6× overstatement is what turns "schedule it" into "schedule it first" |
| The cluster is 707 + 712 + 613.2 + 708 | **CR 729, Merging with Permanents, is a fourth member and it is named by CR 613.2a itself** — "This includes copy effects (see rule 707) *and changes to an object's characteristics determined by merging an object with a permanent (see rule 729)*". 19 uncovered atoms, 34 mutate cards, and CR 729.2a is explicitly "a copiable effect whose timestamp is the time the objects merged". Out of scope for v1 (§6), but it is Layer 1a and the detector missed it |

**The detector itself is not impeached by this.** It found a real gap with the
right shape; what it got wrong is what a headline Scryfall count always gets
wrong, and the fix is the one this project already wrote down: *check breadth
with counts, and check what the count includes*. The census script now prints
the decomposition (`--decompose`) so the next reader cannot repeat it.

### 2.4 The teardown split — 25 clauses out of 150

**What ends a copy row decides the phase boundary, and an earlier draft split
this on the wrong axis.** That draft asked "source-scoped or filter-scoped?" and
answered 133/17. Both the question and the answer were wrong:

- **`ObjectSet` is three-valued, not two**, and CR 611.2c decides which one a
  copy row gets: *"If a continuous effect generated by the resolution of a spell
  or ability modifies the characteristics … the set of objects it affects is
  determined when that continuous effect begins. After that point, the set won't
  change."* So a resolution's copy row is **`ObjectSet::Fixed`** however the
  card is worded — "target creature becomes a copy" and "each other creature
  becomes a copy" both lock their set at resolution. Only a *static* ability
  over a class produces a live `Filter`. The draft's 17 "filter-scoped" clauses
  are almost all `Fixed`.
- **Teardown does not key on `ObjectSet` at all.** It keys on where the row
  came from and how long it lasts.

`copy-census.py --scope`, on the axis that actually maps onto the engine:

| Population | Clauses | What ends the row | Blocked on item 10? |
|---|---:|---|---|
| **Tier B** — enters as a copy | **69** | No row: the copy is state on the entering permanent and leaves with its `PermanentState` | **No** |
| **Tier C, turn-bounded** | **56** | `remove_expired_at_cleanup`. Source is the stack object, so `remove_by_source` never fires — but the row is gone at CR 514.2 anyway | **No** — exposure is the rest of the turn, which is exactly a pump spell's |
| **Tier C, indefinite** | **25** | **Nothing.** Never expires, and `remove_by_source` cannot reach it | **Yes** (§5.3); CR 400.7's prune ends it since CV-1b (§7d) |

**25 clauses, and the script prints all 25 by name** — Dimir Doppelganger,
Lazav the Multifarious, True Polymorph, Metamorphic Alteration and the rest.
That is the real CV-1/CV-1b boundary, and it is a third the size of the draft's
but genuinely blocking where the draft's was not.

### 2.5 What the engine has today

As built. At authoring (2026-08-29) nothing in this table had a producer: it
was scaffolding, as `ReplacementClass` was before RB.

| Piece | Where | State |
|---|---|---|
| `Layer::Layer1Copy` | `engine/layers/types.rs` | 1a has producers: `CopyFrom` rows from `EffectPrimitive::Copy` (CV-1b), and the copy a permanent entered as, from `PermanentState::entered_as` (CV-2a); 1b has none until `face-down-and-morph` |
| `LAYER_ORDER` slot | `engine/layers/compute.rs` | Present, index 0. Sublayer split 1a/1b missing (`face-down-and-morph`) |
| `ReplacementClass::CopyAsEnters` / `BackFaceUp` | `types/replacement.rs` | `CopyAsEnters` (renamed from `CopyOnEnter`) comes from `Rewrite::EnterAsCopy` through `ReplacementClass::from_rewrite` (Clone, Spark Double); `BackFaceUp` has none until `double-faced-cards` |
| `GameObject.is_copy: bool` | `objects/object.rs` | No writer. Read by `engine/leaving.rs`'s CR 707.10 "not a card" leg and by the scenario writer (§3.5) |
| `EffectPrimitive::CreateTokens` | `engine/resolve.rs` | Proposes `GameAction::CreateTokens` from a `TokenDefinition`; no token-copy path yet (`token-copies`) |
| Copiable-values capture | `layers::copy::copiable_values` | ✅ CV-1, at `END_OF_LAYER_1` |
| CR 712 faces on `CardData` | — | ❌ — `CardData` has one face (`double-faced-cards`) |
| CR 708 face-down state | `PermanentState.face_down` | The flag exists; no layer reads it (`face-down-and-morph`) |

### 2.6 The residual

Two clauses no bucket caught, printed rather than rounded away. Neither is a
seventh mechanism:

| Card | Clause | Where it belongs |
|---|---|---|
| God-Eternal Kefnet | "That copy costs {2} less to cast." | Tier E with a cost modification — CR 707.9's exception shape, but applied to a *cast* copy rather than to characteristics |
| Spellweaver Helix | "…you may copy the other." | Tier E; "the other" is an anaphor to an exiled card and no regex over one clause can resolve it |

Two named oddities the CR itself singles out are *not* residual — they are
bucketed, and worth naming because the CR gives each its own rule: **Garth
One-Eye** (CR 707.13, a copy of a card defined by name, created outside the
game) and **Magar of the Magic Strings** (CR 707.14, a copy of a card by noted
name using CR 608.2h's last-existed characteristics). Both are Tier E, both are
out of v1 scope, and both are the kind of card that is cheap once the capture
exists and impossible before it.

---

## 3. The model

### 3.1 The claim

> **A copy is a snapshot of an object's post-layer-1 characteristics, stored as
> a value that layer 1a applies: a row, or the state of a permanent that
> entered as a copy.** Every producer — a replacement as a permanent
> enters, a resolution, a static ability, a token creation — differs only in
> *when it captures* and *what carries the result*. There is one capture
> function and one modification arm.

Three properties follow, and all three are properties the CR states rather than
conveniences:

- **The capture happens once and is never re-derived.** Two rules, and they
  cover different producers — an earlier draft cited only the second and
  over-generalized it. **CR 707.2b** is the general statement: "Once an object
  has been copied, changing the copiable values of the original object won't
  cause the copy to change." **CR 707.2c** adds the *static-ability* case
  specifically — "the copiable values that effect grants are determined only at
  the time that effect first starts to apply" — and says nothing about
  resolutions. For a resolution the timing comes from **CR 611.2c** instead,
  which locks the affected set when the effect begins, together with CR 707.2's
  definition of copiable values as values read at the moment of copying. All
  three point the same way; only 707.2c is narrow, and citing it alone was the
  draft's error. This is the opposite of how every other continuous effect in
  this engine works — a Layer 6 grant is re-evaluated at every walk.
- **What is captured is post-layer-1, not printed** (CR 613.2c). So a Clone
  copying a Clone copying a Bear gets a Bear, and a copy of a face-down creature
  gets 708.2a's 2/2, for the same one reason.
- **Status, counters, stickers and non-copy effects are not captured**
  (CR 707.2's last sentence). Tapped-ness, control, damage, +1/+1 counters and
  every Layer 2–7 row on the copied object are excluded — which falls out of
  capturing at ceiling 1 and is worth an assertion, because a capture taken
  past `END_OF_LAYER_1`, or a sublayer added to `LAYER_ORDER` without moving
  that const, would silently start copying anthems (the `debug_assert` in
  `copiable_values` pins it).

### 3.2 `CopiableValues` — the type surface

```rust
/// CR 707.2 — the values a copy acquires, captured once (CR 707.2b/2c).
///
/// This is `EffectiveCharacteristics` as of the end of layer 1 (CR 613.2c),
/// minus the fields CR 707.2 excludes because they are status or control
/// rather than characteristics. It is a *value*: nothing in it points at the
/// object it was captured from, which is what makes a copy row independent
/// under CR 613.8a(b) (see the architecture doc §5.2).
pub struct CopiableValues {
    pub name: String,
    /// `Option`, matching `EffectiveCharacteristics`. CR 708.2a's face-down
    /// characteristics include *no mana cost*, and CR 111.6 gives a token none
    /// either — both are capture subjects, so a bare `ManaCost` cannot
    /// represent them.
    pub mana_cost: Option<ManaCost>,
    pub colors: HashSet<Color>,
    pub types: CardTypes,
    pub subtypes: Subtypes,
    pub supertypes: HashSet<Supertype>,
    pub flag_keywords: HashSet<FlagKeyword>,
    /// CR 707.2a — a copy acquires abilities because they derive from rules
    /// text, not by copying "the abilities" separately. Carries each
    /// `AbilityDef.is_characteristic_defining` verbatim: CR 604.3a(2)'s third
    /// clause (§3.4). Shared, and still a value: every writer to a frame's
    /// list goes through `Arc::make_mut`.
    pub abilities: Arc<Vec<AbilityDef>>,
    pub power: Option<i32>,
    pub toughness: Option<i32>,
    /// CR 707.2 and CR 306.5b — a copy of a planeswalker enters with the
    /// copied number's worth of loyalty counters.
    pub loyalty: Option<i32>,
}
```

As built (`engine/layers/copy.rs`). The design also carried
`back_face: Option<Box<CopiableValues>>`, for CR 707.8a's double-faced token
copy; it is not on the type, and `double-faced-cards` adds it with CR 712's faces (§4.5).

Deliberately **not** `EffectiveCharacteristics` reused: that type carries
`controller` and `control_since_turn`, and CR 707.2 excludes both. A copy that
carried a controller would be a Layer 2 effect wearing a Layer 1 costume, and
the `RegistryScopeSummary::any_control_changing` fast path (gated in
`get_effective_controller`, which then answers `compute::base_controller`)
proves its correctness on the claim that **Layer 2 is the only channel that
writes controller**. Reusing the bigger type would make
that claim false by accident. This is the one place where a smaller type is
protecting an existing optimization's soundness argument, so it is worth the
duplication.

**The one arm this adds to `EffectModification`:**

```rust
    // --- Layer 1a (CR 613.2a) ---
    /// Behind an `Arc`, as `GrantAbility` is. A pointer, because this is the
    /// largest payload in the enum and stored inline it would enlarge every
    /// row the layer walk iterates. An `Arc` rather than a `Box`, because the
    /// registry is cloned with every fork (§9 item 4).
    CopyFrom(Arc<CopiableValues>),
```

**Growth contract.** `EffectModification` grows one arm per *characteristic
channel*, and `CopyFrom` replaces every channel at once, which is what layer 1
means. A second layer-1 arm is a claim that CR 613.2 has a third sublayer; the
two it has are `CopyFrom` (1a) and face-down (1b), and §4.6 says why face-down
should be derived from `PermanentState` state rather than added here.

### 3.3 The four producers

All four build the same `CopiableValues`. They differ in what carries it.

| # | Producer | CR | Carrier | Tier | Phase |
|---|---|---|---|---|---|
| 1 | A resolution or an activated ability | 707.4, 707.2c | A `ContinuousEffect` row with a `Duration` | C | CV-1 |
| 2 | A replacement as a permanent enters | 707.5, 616.1c | `Rewrite::EnterAsCopy` → `EnterMods.copy`, then state on the entering permanent's `PermanentState`; no row | B | CV-2 |
| 3 | Token creation | 707.1, 111.1 | The new object's own `Arc<CardData>`, built from the capture | A | `token-copies` |
| 4 | A copy of a spell or ability | 707.10 | A new stack object; **no row, no layer** | D, E | `spell-copies` |

Producer 3 is the exception that proves §1.2's rule: a token has **no printed
card**, so writing its capture into `Arc<CardData>` is not a swap — it is the
token's only identity, exactly as `TokenDefinition::card_data` (`types/effects.rs`)
already builds one from a `TokenDefinition`; `engine/actions.rs`'s `create_tokens`
calls it as it performs `GameAction::CreateTokens`. A token copy that dies goes nowhere (CR
111.7 / SBA 704.5d), so §1.2's graveyard objection does not arise.

Producer 2 needs no row, and **CR 707.4** is what shows that is safe: a
permanent that is copying a permanent can copy a *different* object while
remaining on the battlefield, without re-entering. That re-copy is a Tier C
row, applied over the entry state at layer 1a by timestamp, and the entry
copy shows again when the row ends — a pair a base-characteristics swap could
not express.

### 3.4 CDA provenance — where the handing happens

`layers-architecture.md` §6's provenance table already has the row: *"Copy
effect (Layer 1), text-changing effect (Layer 3) — rides along on the def — CR
604.3a(2), third clause."* This document states where "rides along" is
implemented, and the answer is **the capture, and nowhere else**:

- `CopiableValues.abilities` is cloned out of the source's ceiling-1
  `EffectiveCharacteristics.abilities`, `is_characteristic_defining` flags
  included. That is the whole of the normal case, and it is free.
- **The trap is CR 707.9d**, and it is the one place the capture must actively
  *drop* a flag:

  > **707.9d** When applying a copy effect that doesn't copy a certain
  > characteristic, retains one or more original values for a certain
  > characteristic, or provides a specific set of values for a certain
  > characteristic, any characteristic-defining ability … of the object being
  > copied that defines that characteristic is not copied.

  So "…as a copy of that creature, except it's a 0/1" must **remove the copied
  object's P/T-defining CDA**, not merely set P/T afterwards — otherwise the CDA
  re-derives at Layer 7a and overwrites the exception. `139 of 331` printed
  "as a copy"/"that's a copy" cards carry the word "except" (`--decompose`), so
  this is the common case, not a corner.
- **707.9d's own carve-out**: exceptions of the form "in addition to its other
  types" do *not* drop the CDA. One `if` in the exception applier, and it needs
  a test, because getting it backwards makes Sakashima-style cards silently
  wrong rather than loudly broken.
- A **Layer 6 `GrantAbility` still clears the flag**, unchanged. Copying is
  layer 1 and grants are layer 6; they meet only in the sense that a copied
  ability list can later be added to.

### 3.5 What is deliberately not a copy effect

- **CR 712 transform** is not a copy effect. It changes *which face* is up; the
  copiable values are then read off that face (CR 707.8). Modelled as card data
  with two faces plus a status bit, not as a Layer 1 row (§4.5).
- **CR 708 face-down** is Layer **1b**, a sibling sublayer, and is derived from
  `PermanentState` state rather than registered (§4.6).
- **CR 729 merging** *is* a Layer 1a copiable effect by CR 729.2a and would use
  `CopyFrom` — but it needs a permanent represented by several components, which
  is a `PermanentState` change, not a copy change. That is **`merging-and-meld`** (§6).
- **`GameObject.is_copy`** is a *provenance* flag, not a mechanism. It should be
  set by producers 3 and 4 (a token copy, a spell copy) and stay false for 1 and
  2, whose objects are ordinary permanents with a row on them. It has no writer
  yet. Its one engine reader is the CR 707.10 "not a card" leg in
  `engine/leaving.rs`'s CR 800.4a stack sweep, plus the scenario writer's report.
  That reader needs `is_copy` set on every copy of a spell and never on an
  object represented by a card, and a cast copy of a card (CR 707.12) also
  satisfies it — so `spell-copies`'s first writer must give the flag that meaning, or
  migrate the reader if it deletes the flag.

---

## 4. The production points, one at a time

### 4.1 Tier B — enters as a copy (CR 707.5 / 616.1c)

**69 cards, 65 of them source-scoped.** Clone's "You may have this creature
enter as a copy of any creature on the battlefield" is a replacement effect
that modifies how the permanent enters, and CR 707.5 is explicit that "It
doesn't enter the battlefield, and then become a copy."

It is a `ReplacementDef` whose rewrite is `Rewrite::EnterAsCopy`, which is
what files it under 616.1c: the class, `CopyAsEnters`, is derived from the
rewrite, and an `Instead` would have been 616.1e's. The pattern is RC-2's
`EventPattern::EnterBattlefield`, `optional: true` is the "you may", and the
captured values ride `EnterMods.copy` onto the permanent's `PermanentState`.
`must_choose_among` already orders 616.1c ahead of 616.1e. **The choice of
what to copy is CR 707.6's** — "the object's controller will get to make any 'as [this] enters'
choices for it" — which is a `DecisionProvider` prompt, and the CR 616.1
two-candidate short-circuit does *not* apply to it: it is a choice *within* one
replacement, not a choice *among* replacements.

Three things this must get right, each with a rule behind it:

- **The copy is on the permanent at placement, before ETB triggers are
  collected** (CR 707.5's last sentence: "any enters-the-battlefield triggered
  abilities of the copy will have a chance to trigger" — *of the copy*, meaning
  the copied object's, meaning the copy exists first).
- **Copied "enters with" abilities take effect** (CR 707.5, same sentence). So
  the captured ability list must be re-scanned for ETB replacements — which is
  §4.7's problem, appearing here for the first time.
- **CR 707.6: choices made for the copied permanent are not copied.** The
  capture is characteristics only; `PermanentState` is not consulted.

### 4.1a CR 707.9's exceptions on an entry copy — the vocabulary, as built (CV-2b)

**Built with CV-2b, 2026-09-29** (§7c, landed): `CopyException` in
`types/effects.rs`, `EntryCopyTemplate.except` and `EntryCopy { values, added }`
in `types/replacement.rs`, 707.9a–d made on the captured values in
`engine/layers/copy.rs`, and 707.9e–f decided on the entry in
`engine/replacement/entry_copy.rs`. CV-1b's "except it has this ability"
(Dimir Doppelganger) and `token-copies`'s embalm and eternalize reuse the vocabulary
whole, so its design and the decisions it rests on stay here, live.

#### The design: an arm per sub-rule of CR 707.9, with open content

The first draft of this decision had one arm per printed shape
(`GainsAbility`, `SetsName`, `SetsPowerToughness` and so on). A printed or
custom card whose edit the list did not name would then need a new arm, which
is the retrofit the review asked about. So `CopyException` instead has one arm
per sub-rule of CR 707.9 that permits an exception, and each arm's content is
vocabulary the engine already has. It lives in `types/effects.rs` beside
`CopyRoles`, because CV-1b's "except it has this ability" (Dimir Doppelganger)
and `token-copies`'s embalm and eternalize are the same algebra.

```rust
/// CR 707.9 — one exception to a copy effect. One arm per sub-rule: a new
/// arm needs a new rule, and a new card is data.
pub enum CopyException {
    /// 707.9a–b: one edit to one copiable characteristic.
    Modifies(CharacteristicChange),
    /// 707.9c: "it doesn't copy that creature's color" (Vesuvan
    /// Doppelganger, the only printed card) — the copy keeps its own.
    DoesNotCopy(Characteristic),
    /// 707.9e: an additional effect on the entry; a later copy cancels it.
    Additionally(EnterModsTemplate),
    /// 707.9f: applies only if the result, without this exception, matches.
    If(ObjectFilter, Vec<CopyException>),
}

// `CharacteristicChange`, the edit vocabulary, is defined with its two
// placements in `replacement-architecture.md` §3.5.
```

**One edit vocabulary, placed two ways** (the owner, 2026-09-28, at CV-2a's
review). The entry-state PR (RG, landed 2026-09-28; the vocabulary is
`replacement-architecture.md` §3.5), before this one on `roadmap-v2.md` A6c,
built `CharacteristicChange` with its first placement: Master Biomancer's "as a Mutant
in addition to its other types", held as how the permanent entered and applied
at the edit's own layer, which leaves it out of the copiable values (CR 707.2's
last sentence). CV-2b's is the second: inside a copy, where CR 707.9b makes the
edit part of the copiable values. The "except it has flying" and "base power
and toughness 1/1" exceptions of Tier C and token copies are this second
placement too, so CV-1b and `token-copies` reuse `CopyException` whole.

- **A new card is data, printed or custom.** Every 707.9a–c exception edits a
  characteristic on CR 707.2's list, and that list is the definition of
  copiable values, so a new category needs the CR to change first.
  `ColorChange` and `TypeChange` are layers 4 and 5's own types, so an edit a
  continuous effect can make, a copy exception can make. A value the engine
  cannot compute yet (Hulking Metamorph's "equal to this creature's power",
  Dominion Saboteur's copied counters) grows a leaf, an `AmountExpr` where a
  number is, and never an arm.
- **9d is derived, not authored.** An edit that *sets* a characteristic a CDA
  can define (colors, subtypes, P/T, per CR 604.3a(1)), or a `DoesNotCopy` of
  one, drops the donor's CDAs that define it. An additive edit drops nothing:
  `TypeChange`'s add axes are "in addition to its other types", so the
  carve-out is a property of the edit rather than a case. CR 707.9d names
  types for its carve-out; "in addition to its other colors" (Lazotep
  Convert) is read the same way, and that reading is recorded here. One
  function beside `cda_layer` in `layers/cda.rs` says which characteristic a
  CDA defines.
- **9e and 9f reuse the entry's and the filter's vocabularies.**
  `EnterModsTemplate` says what the entry additionally gets (a status,
  counters, amounts, a putter; never an edit, which is `Modifies`).
  `ObjectFilter` says "if it's a creature", read off the CR 614.12 frame of
  the result, because Spark Double's eighth ruling says "use the
  characteristics of Spark Double as it enters". The frame is the copy without
  the exception being checked, with every other exception that applies: an
  unconditional one always, and a conditional one when the same check,
  made without both, says it does (707.9f's "taking into account any other
  exceptions that effect includes"). An `If` inside an `If` is refused, since
  `ObjectFilter::And` already says "if it's both". `EntryCopy.added` records
  what an exception added, and a later copy in the same entry removes exactly
  that.
- **The growth contract is `Rewrite`'s:** a new arm needs the CR sub-rule that
  permits it. 707.9g, a linked triggered ability (Wall of Stolen Identity), is
  the one known next arm, and it comes with CR 603.11's linked abilities (the
  table below says why TR-3's reflexive triggers are not it).

#### The Kaito board: a copied planeswalker whose type hangs on its counters (decided 2026-09-29)

**The board.** Kaito, Bane of Nightmares: "During your turn, as long as
Kaito has one or more loyalty counters on him, he's a 3/4 Ninja creature and
has hexproof", and his seventh ruling says that while he is a creature he is
not a planeswalker. On his controller's turn, with counters on him, he is a
creature that player controls, so their Spark Double may copy him, cast from
hand. The copy takes Kaito's printed values (CR 707.2), minus legendary
(707.9b).

**The rules, in the order they apply.**
- CR 616.1c puts the copy first: it must be chosen before any 616.1e effect.
- CR 707.9f decides both conditional exceptions as the copy applies, each
  against "the resulting permanent's characteristics ... if the copy effect
  were applied without that exception, taking into account any other
  exceptions that effect includes", read off the CR 614.12 frame.
- CR 614.5 gives the copy one opportunity, so CR 616.1f's re-gather never
  offers it again. The +1/+1 exception is not a later candidate. "Once
  counters are on it, does it apply too?" is answered inside the copy's
  application by 707.9f, or not at all.
- CR 616.1f then gathers what the frame, with the copy's counters on it,
  still has: CR 306.5b's ability only while it is a planeswalker
  (`replacement-architecture.md` §3.5), and Oath of Gideon only while its
  filter matches.

**Every reading, worked.**

| The look-ahead (CR 614.12) | 707.9f's frame | +1/+1 | Loyalty from the copy | Then | Enters with |
|---|---|---|---|---|---|
| counts entry counters (the engine: `lookahead-entry-counters`) | the words: every other exception that applies | yes | 1 | a 4/5 creature, not a planeswalker: nothing more is gathered | **1 loyalty and one +1/+1** |
| counts entry counters | as reviewed: unconditional exceptions only | no | 1 | a 3/4 creature: nothing more | 1 loyalty |
| does not (Arixmethes's ruling; Spark Double's #7, "printed ... plus one") | either: no counter changes the frame | no | 1 | a planeswalker: CR 306.5b's 4, and Oath's 1 | 5 loyalty, or 6 beside Oath |

The first row, step by step. The +1/+1 exception, checked without itself: the
loyalty exception, checked without both, sees no counters and a planeswalker,
so it applies there, and with its counter the frame is a creature, so the
+1/+1 exception applies. The loyalty exception, checked without itself: the
+1/+1 exception, checked without both, sees a planeswalker and no creature, so
it does not apply there, and with nothing added the frame is a planeswalker,
so the loyalty exception applies. Both apply. The second row gives the
loyalty counter, and then fails 707.9f's own test for the +1/+1 exception:
without it and with the loyalty exception, which that row says applies, the
result is a creature.

**Every order: there is one, and no prompt but the donor.** Beside Oath of
Gideon nothing changes. Once the copy's loyalty counter is on it the frame is
a creature, so neither CR 306.5b nor Oath is gathered. A Clone copying Kaito
gets 4 or 1 in its controller's order, as Kaito does (RG's trace C), because
its frame has no counters when the 616.1e effects are gathered. Spark
Double's additional counter lands first, at 616.1c, and costs it CR 306.5b's
four, so it gets fewer loyalty counters than a Clone. That is what a judge
meant by "either outcome results in Spark Double being weird".

**The evidence, dated.** Nothing official answers this board, and WotC has
been asked it twice.
- Spark Double's rulings #7 and #8 (2019-05-03), five years before Kaito: a
  copied planeswalker gets "printed on the card plus one"; "use the
  characteristics of Spark Double as it enters"; a Gideon Blackblade copied
  on your turn gets both counters. Kaito's #7 (2024-09-20): with counters on
  your turn he is a creature and not a planeswalker.
- Asked, unanswered. MrMervius on X (2024-09-22), in the thread where Jess
  Dunks, then rules manager, called Arixmethes "a really interesting
  contradiction" (2024-09-03): if the look-ahead counts entry counters,
  Spark Double copying Kaito on your turn enters with one loyalty counter.
  The same player asked Matt Tabak directly on Bluesky (2025-03-28), under
  Tabak's post reading Arixmethes by 614.12's text. Neither has a visible
  reply.
- Staff, on the look-ahead: `replacement-architecture.md` §5e's evidence,
  and since then Tabak on Kaito beside Solemnity (2025-05-19): he is not
  convinced the rules cover it, and the rules team is considering it.
- A judge's answer: Cranial Insertion #4344 (2025-01-13, Carsten Haese) keeps
  a ninjutsu Kaito from Containment Priest because the look-ahead's Kaito has
  no counters. That is the ruling's reading, which gives Spark Double 5. No
  judge source found discusses one conditional exception deciding the other's
  condition.
- Players, r/mtgrules "Kaito Clones question" (2024-09-24): one answer moved
  from 4 + 1 loyalty to 1, on "a copy's own exception doesn't count", which
  is the reviewed rule. Another read 707.9f's "taking into account any other
  exceptions" and gave both counters. MrMervius also offered ordering the
  additional counter against CR 306.5b's, which CR 616.1c rules out, since
  the exception is part of the copy effect chosen at that step.

**The decision, by `engineering-practices.md#when-a-ruling-and-the-cr-disagree`.**
- **The loyalty count rests on `lookahead-entry-counters`.** Ruling #7
  predates Kaito by five years and says "printed on the card plus one" of
  every planeswalker Spark Double copies; on Kaito's board that is 5, which is
  Arixmethes's reading of the look-ahead, and the row already decides that
  reading. So the row gains this board, and ruling #7 has its
  `// RULING-DEVIATION:` test here. Every planeswalker whose type does not
  hang on its own counters gets printed plus one, as #7 says (Loyalty Probe,
  and Grist's clause).
- **The +1/+1 counter needs a decision of its own.** 707.9f does not say how
  two conditional exceptions are read when each one's effect decides the
  other's condition, and it arises only where the look-ahead sees an entry's
  counters. No official statement addresses it (WotC was asked the board and
  has not answered), so §3.4b's third rule takes the reading that fits the
  neighboring rules: the words, the only reading here that passes 707.9f's
  own test. A new row, `copy-exception-conditions`. Its switch: whether
  707.9f's frame includes the other conditional exceptions that apply, one
  line in the applier.
- **One test pins both**,
  `spark_double_copying_kaito_gets_one_loyalty_counter_and_a_plus_one`:
  Spark Double, cast from hand, copying RG's Kaito-shaped fixture enters with one loyalty counter and one +1/+1 counter,
  a 4/5 Ninja creature and not a planeswalker, and Oath of Gideon beside it
  changes nothing. Under the table's other two readings it would enter with
  1 loyalty and no +1/+1, or with 5.

#### The printed population, which sizes the donor and exception arms

`o:"enter as a copy" game:paper -is:funny`, `unique=cards`: **60 cards**, plus
The Mimeoplasm ("enters as a copy") and Mystic Reflection ("enter as copies"),
so **62** (Scryfall, 2026-09-28). 58 say "you may have", and the two that do
not (Essence of the Wild, Infinite Reflection) name a fixed donor. 42 print
"except".

| Arm | CR | Printed (of 62) | Test |
|---|---|---:|---|
| `CopyDonor::Chosen` over the battlefield | 707.6 | 52 | Clone, Spark Double |
| `CopyDonor::ThisObject` / `Host` | 707.5 | 1 / 1 | fixtures |
| `Modifies(Types(..))` | 707.9b | 19 add-only; 3 "isn't legendary"; 2 set types | Spark Double; a Copy Artifact-shaped fixture |
| `Modifies(GainsAbility \| GainsFlagKeyword)` | 707.9a | 19 print "it has" | fixtures |
| `Modifies(Name)` | 707.9b | 3 | fixture |
| `Modifies(PowerToughness)` | 707.9b, 9d | 3 at a fixed P/T | a Quicksilver Gargantuan-shaped fixture over Tarmogoyf |
| `DoesNotCopy(Colors)` | 707.9c, 9d | 1 (Vesuvan Doppelganger) | a Vesuvan-shaped fixture over Culling Drone |
| `Additionally(..)` | 707.9e | 5; Spark Double's and Moritte's need nothing else | Spark Double |
| `If(..)` | 707.9f | 2 (Spark Double, Moritte) | Spark Double |

**Not in CV-2, and the facility each waits for.** Each is a Phase 8 card's.
None needs a new arm: each is a leaf or a facility the PR does not have (§4,
RE-4's exception), and each lands with its card.

| Facility | Printed | What is missing |
|---|---|---|
| a donor off the battlefield | Body Double, Activated Sleeper, Lazotep Convert, Superior Spider-Man, The Fourteenth Doctor, The Master | an `ObjectOrPlayerFilter` over a graveyard or exile. `enumerate_legal_selections` enumerates the battlefield, the stack and players; the capture already reads `game.objects` |
| an exception that reads the donor, not the result | Dominion Saboteur (its counters; a preview card on 2026-09-28, so no ruling or rules change says how yet), Undercover Operative (its controller), Flesh Duplicate (its vanishing) | a condition axis on the chosen object; 9f reads the result |
| an exception that reads the entering card | Hulking Metamorph (this creature's P/T), Sakashima of a Thousand Faces (its other abilities) | the entering object's printed values beside the donor's |
| X | Altered Ego | the resolving spell's X at the choice; `PermanentState.x_value` is written after it |
| a candidate filter on payment or arrival | Mockingbird (mana spent), Sakashima's Protege (entered this turn) | the `ObjectFilter` leaves. The facts exist (`CastFacts.mana_spent`, `entered_battlefield_turn`); Protean Raider's raid is not in this row, since its condition is TR-2a's `TurnFact::AttackersDeclared` |
| CR 707.9g's linked triggered ability | Wall of Stolen Identity | a `CopyException` arm for 707.9g; CR 603.11's link from the replacement to its "when you do" trigger (linked abilities, `backlog.md` §2.2), since TR-3c's `DelayedDuration::Reflexive` is CR 603.12's, made by a resolution, and does not reach a printed linked trigger; and a "for as long as you control" `Duration` |
| changeling | Omni-Changeling, Moritte | a CDA for every creature type |
| a donor chosen by a resolution | Mystic Reflection | `CopyDonor::Object`, filled at creation in `PatternFill`'s shape, and a "the next time one or more" batch scope |
| CR 614.13's move with a copy | The Mimeoplasm | `EnterAfterMoving` and `EnterAsCopy` in one application |
| embalm's token | Vizier of Many Faces | `token-copies` |
| "except it has this ability", the copy's own ability given back to it | Unstable Shapeshifter, Dimir Doppelganger, Vesuvan Doppelganger's upkeep copy (all Tier C) | a `GainsAbility` leaf naming the ability that makes the copy, filled as it applies, since a def cannot contain itself. CV-1b's |

### 4.2 Tier C — becomes a copy (CR 707.4 / 707.2c)

**81 cards.** Two sub-shapes with different `Duration`s and one shared row:

- **From a resolution** — Cytoshape, Mirrorweave, Polymorphous Rush.
  `Duration::UntilEndOfTurn` overwhelmingly. `EffectPrimitive::Copy { source, target,
  duration }` registers the row; this is the *only* new primitive the whole
  design asks for, and it is generic across all 81 cards for the same reason
  `EffectPrimitive::Restrict` is generic across the "can't" corpus.
- **From an activated or static ability** — Vesuvan Doppelganger, Shapesharer.
  CR 707.2c's "determined only at the time that effect first starts to apply"
  is what makes the static case a capture rather than a live view, and it is the
  clause that makes a static copy ability behave unlike every other static
  ability in the engine. Worth a comment at the capture site; it is not
  recoverable from the code.

**The producer's type surface, decided in CV-1.** `EffectPrimitive::Copy` needs one
bit the `{ source, target, duration }` sketch above does not have: **the two
cards CV-1 ships bind the atom's target to opposite roles.** Cytoshape targets
the permanent that *becomes* a copy and chooses the donor; Mirrorweave targets
the *donor* and affects every other creature. So the primitive carries which
role the atom's own recipients play, and where the other role comes from:

```rust
/// Which role the atom's recipients play, and where the other role comes from.
/// One arm per *role binding*, not per card — Tier C splits into these two, and
/// Polymorphous Rush's Strive targets are the first arm with n > 1.
pub enum CopyRoles {
    /// The recipients become copies of a permanent **chosen** as the effect
    /// resolves (CR 707.4; not targeted). Cytoshape, Polymorphous Rush.
    RecipientsCopyChosen(ObjectOrPlayerFilter),
    /// The recipient supplies the values and every permanent matching the
    /// filter becomes a copy of it. Mirrorweave, Mirrorform.
    FilteredCopyRecipient { filter: ObjectFilter, exclude_donor: bool },
}

Copy(CopyRoles, Duration)
```

Rejected: a `{ from: .., to: .. }` product of two enums. Two of its four
combinations are nonsense — a recipient copying itself, and "each other" with no
donor to be other than — and encoding unreachable states is how an arm
eventually gets written for one.

> **A third arm, and exceptions on the primitive (CV-1b).**
> `CopyRoles::ThisObjectCopiesRecipient` is "this creature becomes a copy of
> [target]" (Cryptoplasm, Vesuvan Doppelganger's upkeep, Lazav), the family's
> usual shape. `EffectPrimitive::Copy { roles, except, duration }` makes CR
> 707.9a–c's exceptions at the capture, as an entry copy does, and
> `CharacteristicChange::GainsThisAbility` is "except it has this ability",
> made the resolving ability's def there, since a card cannot write it as
> data. Each copy row tags the abilities it copies (`AbilityId::copied_by`),
> so a re-copy of one donor is a second instance and its statics apply once.
> A copy over several objects that keeps each one's own value (707.9c) is a
> row per object, each with its own timestamp: one timestamp would make the
> rows one `EffectGroup`, and CR 613.6 would hold them all to the first
> row's object.

> **`exclude_donor` is a field because review found the card that needs it
> `false`.** The arm shipped as `OthersCopyRecipient(ObjectFilter)`, with the
> exclusion **structural**, on the reading that a class-scoped copy always says
> "each *other*". **Mirrorform** — "Each nonland permanent you control becomes a
> copy of target non-Aura permanent" — prints the same shape without the word,
> so its affected set includes the target, and the structural arm could not
> express it at all.
>
> **The census could not have caught this**, and that is the transferable part:
> `copy-census.py` partitions by *mechanism*, and Mirrorweave and Mirrorform are
> one mechanism. A one-word difference lives **inside** a bucket, which is §9
> item 8's finding in a second costume. Reading three cards from the bucket
> catches it; a partition never will. Now a practice line in
> `engineering-practices.md#cards-and-pools`: before making a word in a card's text
> structural, find two more cards in the bucket and check they print it.
>
> A permanent copying *itself* is very nearly a no-op — the capture is its own
> post-layer-1 state — but not exactly one, and CR-correctly so: the row carries
> its own `Duration`, so it holds those values past the expiry of an earlier copy
> row that put them there.

**The choice site, and what carries the chosen id (`codebase-state.md` item
40).** Cytoshape's donor is a CR 707.4 *choice* made on resolution, so it gets
its own decision site and its own `Question::ChooseObjectToCopy { copy_effect_source }`.
**Not `ChooseWithoutTargeting`, which a choice at resolution asks** — there the
chosen permanent *is* what the primitive acts on, and here it is the exact
opposite: the donor is the one permanent a copy effect does **not** change. A
`DecisionProvider` heuristic keyed on `ChooseWithoutTargeting` would read the donor as
the victim, which is backwards, and the `EffectRecipient` field is what would be
lying to it.

What carries the chosen id between the prompt and the row is **a local that
never spans a second decision**: `ask_choose_object_to_copy` returns it, the
capture runs, the row is registered, and the arm returns — one prompt, nothing
consulted across it. Item 40's invariant therefore holds by construction rather
than by care, and *that* is the property to preserve, not the locality: the
violator it contrasts with (`apply_replacements`) is a violator precisely
because it prompts repeatedly and reads its sets between prompts. A later phase
that splits this into two prompts — donor, then affected set — puts
outcome-bearing state on the stack and has to move it onto `GameState`.

**Prompting only with two or more candidates.** With exactly one nonlegendary
creature the choice is forced, and CV-1 takes it without asking — CR 102.2's
shape, the same one `ChoosePlayerAsObjectEnters` already uses. This is *not* CR
616.1's rule (that one is about which of several effects applies); it is the
same conclusion reached separately, and it is what keeps every scripted test at
zero new prompts.

**CR 707.4's re-copy**: "Some effects cause a permanent that's copying a
permanent to copy a different object while remaining on the battlefield. The
change doesn't cause enters-the-battlefield or leaves-the-battlefield abilities
to trigger. This also doesn't change any noncopy effects presently affecting the
permanent." All three clauses are free under the row model — replacing a row
fires no zone change, and Layer 2–7 rows are untouched — which is the clearest
single piece of evidence that the row is the right carrier.

### 4.3 Tier A — token copies (CR 707.1, 111.1)

**306 cards, the largest layer-touching bucket and the cheapest.**
`EffectPrimitive::CreateTokens` exists and builds an `Arc<CardData>` from a `TokenDefinition`;
this adds a second constructor that builds one from a `CopiableValues`. No row,
no layer, no duration.

Two rules that are easy to miss and cheap to honour:
- **CR 707.2's exclusions apply**: the token copy of a creature with three +1/+1
  counters has none.
- **CR 707.8a**: a token copy of a double-faced permanent is a *double-faced
  token* with both faces, which is what `CopiableValues.back_face` exists for.
  Unreachable until `double-faced-cards`, and the field is the reason `double-faced-cards` does not have to
  revisit `token-copies`.

### 4.4 Tiers D and E — the stack copy (CR 707.10, 707.12)

**306 + 47 cards, and they touch no layer, no registry and no characteristic.**
CR 707.10: "To copy a spell … means to put a copy of it onto the stack" — the
copy carries the original's characteristics *and all decisions made for it*
(modes, targets, X, costs). In this engine that is a `StackEntry` clone plus a
new `ObjectId`, and the interesting parts are all decision-shaped:

- **CR 707.10c** — "may choose new targets for the copy": 186 clauses, the
  single largest sub-bucket in the census. A `DecisionProvider` prompt reusing
  `enumerate_legal_selections`, with the rule's own leniency ("may leave any
  number of the targets unchanged, even if those targets would be illegal").
- **CR 707.10d/e** — copy-per-target and copy-with-a-named-target (Zada, Ink-
  Treader, Precursor Golem). N copies, ordered by their controller's choice.
- **CR 707.10a** — a copy in any zone but the stack ceases to exist, as an
  SBA. New SBA, and it is the reason `is_copy` should finally get a writer.
- **CR 707.10f** — a copy of a *permanent* spell becomes a token as it resolves,
  which is where Tier D rejoins Tier A.
- **CR 707.10b** — a copy of an ability has the same source as the original, and
  is "the same ability" for effects that count resolutions. That is a CR 603.7h
  identity question: the copy keeps the original's `StackEntry.ability_ref`
  (RA-2's `AbilityRef`) and advances the same resolution count
  (`triggers-architecture.md` §6.5). No TR phase builds ability copies, and
  §6.5 and §13 there give them to `spell-copies`, so `spell-copies` covers spell copies and
  *ability* copies (39 clauses) (§7's row, corrected 2026-10-12, A6p).

**Amended 2026-09-24 (`cr-coverage-audit.md` §4a, pass 3): the clone is not
the whole copy.** `StackEntry` now also holds facts about the cast and about
who put the spell on the stack, and CR 707.10 gives a copy the original's
value of none of them. The copy resets three fields:
- `cast_from` becomes `None`: "a copy of a spell isn't cast". The field's own
  doc already names `spell-copies`.
- `mana_spent` becomes `ManaSpent::NONE`: mana isn't an object
  (ATOM-707.10-003, Dawnglow Infusion).
- `controller` becomes the player the copy is put on the stack under, and that
  player also owns the new object: "controlled by the player under whose
  control it was put on the stack".

The copy keeps:
- the decisions: `chosen_targets` until 707.10c's prompt, `chosen_modes`,
  `x_value` and `cost_choices`;
- for an ability copy (707.10b), `ability_ref` and `trigger`;
- the objects that paid the original's costs, once item 30 records them.

A constructor such as `StackEntry::copy_of` is the one place those three
resets happen, so no copy path can keep them by forgetting. Tier E's cast copy
(707.12) goes through 601.2a–h and records its own.

**Amended 2026-09-24 (`cr-coverage-audit.md` §4a, pass 4): the original may
be gone.** A copy trigger can resolve after the spell it names has left the
stack, and Double Vision's and Galvanic Iteration's rulings still make the
copy; 70 triggers print "copy that spell". So `copy_of` clones its entry from
either place: the live `stack_entries` row, or the entry that
`triggers-architecture.md` §3.11 and §6.1 now keep in the LKI of
a stack object that left. The three resets apply the same way to both. Tier
E's copy of a card reads the frame's characteristics the same way, which is
God-Eternal Kefnet's ruling for a revealed card that has left the hand.

This tier is genuinely independent of the rest of this document, which is why
§7 lets it float.

### 4.5 CR 712 — faces (transform, modal, meld)

**517 cards; 496 of them transform or modal; 120 can be a commander.** This is
not a copy mechanism — it is a **second card model** — and the honest framing is
that CR 712 lands *beside* copy work and shares one seam with it.

What it needs: `CardData` gains a back face; `GameObject` or `PermanentState`
gains "which face is up"; CR 712.2's transform is a status change, not a
characteristic effect; CR 712.3's modal faces are chosen at cast time and never
change; CR 712.8's rules on which face's values apply in which zone.

The seams with this document, both narrow:
- **CR 707.8** — copying a DFC uses the copiable values of the face that is
  currently up. One line at the capture, once faces exist.
- **CR 616.1d / `ReplacementClass::BackFaceUp`** — "enters transformed" is a
  replacement, and it is the *only* place CR 712 touches the pipeline.

`BackFaceUp` therefore gets its producer in `double-faced-cards` and not in RC-4 (§5.1).

**Built in two halves, the transform half in v0.5 (the owner, 2026-10-31).** No
`tdc` card is double-faced, but four v0.5 builds have a rule for one: token
copies (CR 707.8a), spell copies (707.10g), face-down (712.15a) and a
commander's color identity (903.4d). The transform half lands before the first
three, so each builds its rule against a real card; `game-formats` lands
before it, and the transform half adds the back face to 903.4d's identity.

- **Its card is Ojer Taq, Deepest Foundation // Temple of Civilization**, for
  how much of its text is CR 712 and how little is anything else. It returns
  from the graveyard back face up (712.14a, `BackFaceUp`'s first producer). The
  Temple transforms by its own ability, only if it has not transformed since
  the ability went on the stack (701.27f). A land becomes a creature as the
  same permanent (712.18), so it can attack that turn if its controller has
  controlled the Temple since the turn began (CR 302.6). The token tripler
  appears with no arrival, which §4.7's face-change rule is for. The Temple's
  mana value is the front face's 6 (712.8e). Its one piece from outside CR 712
  is the Temple's "activate only if you attacked with three or more creatures
  this turn", which `permission-architecture.md` plans under CR 602.5; its
  tripling is Doubling Season's token arm at 3, and loads the engine the way
  `fuzz_games --tokens` does, which the owner counts in its favor.
- **The copies that tell the card from its characteristics** (CR 712.9's two
  examples). A Clone that copied Ojer Taq and dies stays in the graveyard: it
  is not a double-faced card, so it cannot be put onto the battlefield
  transformed (712.14a; Ojer Taq's ruling of 2023-11-10). A Glasspool Mimic
  that copied it is one, so its copied trigger returns it back face up, a
  tapped Glasspool Shore. Glasspool Mimic's ruling of 2020-09-25 says a modal
  double-faced card "can't be transformed or be put onto the battlefield
  transformed", but the baseline CR has no such rule: 712.9 lets every
  double-faced card but a meld card transform. Wizards dropped the rule with
  Marvel's Spider-Man (2025) and said it reaches older cards, so the CR wins:
  the Mimic's test answers that ruling with a `// RULING-DEVIATION:` and a row
  in `engineering-practices.md#when-a-ruling-and-the-cr-disagree`. The Mimic is a
  staged board in the transform half and is registered with the modal half,
  which plays its land face (712.12).
- **The modal half's card is Sea Gate Restoration // Sea Gate, Reborn**: a
  face chosen as it is cast (712.11b) or played as a land (712.12), and the
  front face alone in every other zone (712.8a). It never changes face on the
  battlefield, which is why it can wait.

### 4.6 CR 708 — face-down, and Layer 1b

**304 producers; `face-down-and-morph`, and undesigned here beyond the one constraint it puts on
the capture.** CR 708.2 makes the face-down characteristics *be* the copiable
values, so it is inside layer 1 by definition, and CR 613.2b puts it in sublayer
1b — after 1a.

The shape `layers-architecture.md` §7 already specifies is right and should be
kept: `PermanentState.face_down: bool` is canonical, and layer 1b
*synthesizes* 708.2a's 2/2 colorless no-name characteristics from the flag
rather than registering a row. Deriving from state the engine already owns is
the same call the 7c counter path made.

**One consequence for this document and it is the whole reason face-down is
mentioned at all:** a capture at ceiling "end of layer 1" gets 708.2a's 2/2 for
free, with no special case, *provided the ceiling is the end of 1b and not the
end of 1a*. That is one integer, and §5.4 is about the fact that three files
named the sublayers in the wrong order when this was written (CV-1 corrected
them).

**And one event `face-down-and-morph` owns, named at the post-RE audit (2026-09-15):** the
turn-face-up special action is the event CR 614.1e's replacements watch —
"As [this permanent] is turned face up …" — and `replacement-architecture.md`
§8a lists it as the one of its four missing kinds with an owner. Three printed
cards (Bubble Smuggler, Gift of Doom, Hooded Hydra; Scryfall, 2026-09-15); the
`GameAction` and its `EventPattern` arm land with the first morph creature
that is turned up, on RE's per-kind shape.

### 4.7 The three ETB scans a copy defeats — rb-review I9, and its twin

`rb-review.md` I9 attached one obligation to this document. Auditing it found a
second instance of the same bug, in the layer system rather than the pipeline.

**The general form**, which is the part worth keeping:

> **A fast-path gate must be derived from the same place the sweep reads.**
> `gather` reads the **effective** ability list; its gate reads two *sources* of
> ability. Every new way an ability can reach the effective list is a new leg on
> every such gate. Layer 1 (copy) and Layer 3 (text-change) are the two that do
> not exist yet, and **both must add a leg to every gate below.**

> **Correction, CV-1: there are two gates, not one.** This section was
> written before RS-1 shipped, and RS-1 built a second one to the same recipe -
> `restriction_ability_sources` + `RegistryScopeSummary::any_granted_restriction`,
> read at `restriction/predicate.rs:87`, under a comment that already named CV-1
> as the owner of its third leg. A copied "can't" is dead on every board that
> gate short-circuits, exactly as a copied replacement is. **CV-1 adds both
> legs.** The general rule below is unchanged and is what predicted the second
> one; recorded as a finding rather than quietly fixed, because the count is the
> point. The rule generates one leg per gate per new route to the effective
> ability list, and *the number of gates* is the term that grows.

**Leg 1 — `gather`'s gate (I9).** `game_state.rs:249` claims "between them the
gate is sound", resting on `replacement_ability_sources` (printed abilities,
inserted at ETB, `game_state.rs:760`) and
`RegistryScopeSummary::any_granted_replacement` (Layer 6 grants,
`continuous_effects.rs:73`). A Layer 1 copy of a permanent with a printed
replacement ability changes the effective ability list through neither. The
copy's replacement is silently dead on every board where the gate short-circuits
(`gather.rs:143`).

**The fix, specified: extend `RegistryScopeSummary` with a third flag.**

```rust
    /// True iff some row is an `EffectModification::CopyFrom` whose captured
    /// values carry a replacement ability. Third leg of `gather`'s gate: a
    /// copy reaches the effective ability list through neither of the other two.
    pub any_copied_replacement: bool,
```

Chosen over the alternative (inserting the copy's object into
`replacement_ability_sources` when the row is created) for one reason that is
not taste: a copy row can **expire** without a zone change, and
`replacement_ability_sources` is removed only at `cleanup_zone_state`
(`zones.rs:374`). The set would drift high. Drifting high is the *safe*
direction — it costs a wasted layer walk, never a wrong answer — but the field's
own doc comment says "a set rather than a count, **so it cannot drift**", and
quietly making that sentence false is worse than the extra field. The summary is
recomputed from the registry on every mutation, so it cannot drift at all.

> **As built: one leg for every unprinted route, not a flag per route.** RF
> folded the grant and copy flags into `RegistryScopeSummary::unattributed_replacement_zones`
> (a `Filter` row that grants or copies a replacement ability, by the zones it
> reaches) and `named_unattributed_replacement_kinds` (a row naming its
> objects, by the kinds of action its abilities answer, since the item 6
> audit's close), read by `gather` beside `replacement_ability_sources` and
> `off_battlefield_replacement_ability_sources`. The reasoning above, that the summary
> cannot drift where the set could, is why the leg is on the summary.

**A face change in place is a route onto the list too (2026-10-31).**
Transforming (CR 701.27), turning face up (708), merging (729) and flipping
(710) change what a permanent printed without an arrival, and
`register_static_effects` files the printed legs only as an object arrives. So
the build that brings each one either files every face a permanent could show
as it arrives, a superset that costs a wasted read and never an answer, or
re-files the printed legs at the change. Ojer Taq is the first test (§4.5): it
returns as the Temple, whose face has no replacement, and its token tripler
must work from the moment it transforms.

**Leg 2 — `register_static_effects`, and this one nobody had found.**
`game_state.rs:737` "Reads printed abilities on purpose" — deliberately, to
avoid circularity inside `place_on_battlefield`, and that reasoning is sound for
the case it was written for. (As built it reads the abilities the object
arrived with, printed or an entry copy's (CR 707.5), never a frame; its
`// ALLOW(printed, pre-layer zone):` tag says why: the registry it builds is the layer walk's
input. `perform_entry` runs it for the battlefield and `move_object` for every
other zone, so only a permanent that becomes a copy *later*, CR 707.4, needs
`register_copied_static_effects`.) But it means **a copy of a permanent with a static
continuous ability registers no row for that ability.** A Clone of a Glorious
Anthem is a Glorious Anthem that pumps nothing. Same failure mode as leg 1,
different registry, and it is *more* likely to be hit: static abilities are far
more common on creatures than replacement abilities.

The fix is not symmetric with leg 1, because here the *row itself* is missing
rather than a gate being wrong. CV-1 must re-run static registration against the
captured ability list at the moment a `CopyFrom` row is created or replaced, and
remove those rows when it expires. Sized in §7; it is the reason CV-1 is not a
one-arm PR.

> **As built (CV-1): `register_copied_static_effects`, and the "remove" half
> turned out to be free.** These rows are `EffectOrigin::StaticAbility`, so CR
> 604.2 re-checks at every layer whether the source still *has* the ability —
> against a frame that includes layer 1. A copy that expired, or that a CR 707.4
> re-copy superseded, takes the ability off that frame and the derived row stops
> applying on the very next walk, whatever the registry still holds. Hygiene is
> bought by giving each derived row the copy row's own `Duration`, so both expire
> in one CR 514.2 sweep and `remove_by_source` (since,
> `remove_rows_ending_with`) takes both on a zone change. The
> residue is a re-copy inside one turn: Deferred Migrations, and CV-1b's
> prerequisite rather than CV-1's bug.

**Leg 3 — anything Phase 6 adds.** Triggered-ability registration will want the
same ETB scan and must take the effective list or a copy's triggers will be
dead. Named here because critical-path item 6 has not started and this is
cheaper to say now than to find later.

> **As built (item 6).** `register_static_effects` files
> `GameState::trigger_sources` from the abilities a permanent entered with,
> printed or its entry copy's (CR 707.5). A later copy reaches the dispatcher
> through `triggered_ability_kinds`' `CopyFrom` arm, into the summary's
> `unattributed_trigger_zones` (a `Filter` row) or
> `named_unattributed_trigger_kinds` (a named row, read by
> `named_trigger_carriers`); dispatch reads the effective list through
> `compute_characteristics`. CR 603.2d's multiplier has the copied twin
> `any_copied_trigger_multiplier`.

**The other two summary flags, audited and clean.** `any_multi_row_group`
(`RegistryScopeSummary`, set when two rows share an `EffectGroup`, read by the
board pass) counts rows in the registry, and a copy row is a registry
row, so it is correct by construction. `any_control_changing` (gating
`get_effective_controller`, `oracle/board.rs` and the CR 603.10d control
sweep in `engine/triggers/control.rs`) rests on "Layer 2 is the only
channel that writes controller", and CR 707.2 excludes control from copiable
values, so a `CopyFrom` row cannot write one — **which is exactly why
`CopiableValues` must not reuse `EffectiveCharacteristics`** (§3.2).

---

## 5. Joins with what is already built

### 5.1 What RC-4 actually needs — the split moves

**The finding: RC-4's scope does not survive, and the fix makes RC-4 smaller.**

`replacement-architecture.md` §9 lists "the CR 616.1b/c buckets" in RC-4. Taken
literally that means RC-4 produces a `CopyOnEnter`, and producing one requires
`CopiableValues`, the capture, the Layer 1a arm, the row, and both legs of §4.7
— the whole of CV-1 plus CV-2. That is not a scope adjustment inside RC-4; it is
a different phase wearing RC-4's name.

**The resolution, and it needs no new machinery:**

| Bucket | CR | Producer | Where |
|---|---|---|---|
| `ControlChanging` | 616.1b | **stays in RC-4** | Layer 2 is shipped (critical-path item 4 ✅), so 616.1b is producible today |
| `CopyOnEnter` | 616.1c | **moves to CV-2** | needs the copy spine |
| `BackFaceUp` | 616.1d | **moves to `double-faced-cards`** | needs CR 712 faces |

(A record of the 2026-08-29 design pass. CV-2a built 616.1c's producer,
`Rewrite::EnterAsCopy`, and renamed the bucket `CopyAsEnters`; the RC-B cite
is gone from `types/replacement.rs`, §9 item 2.)

This is precisely the position `ReplacementClass` was designed for: RB shipped
all five arms with one producer, on the stated reasoning that "a bucket that
does not exist cannot be ordered". A bucket with no producer is the normal
state, not a debt. **RC-4 keeps 616.1b, drops 616.1c, and `types/replacement.rs:316`'s
"`ControlChanging` and `CopyOnEnter` in Phase RC-B" becomes half-true and should
be corrected to name this document.**

**So: is RC-4 blocked on this design? No — and that is the useful answer.**
RC-4 is blocked on RS-1 (CR 614.17d) as `cant-effects-architecture.md` §7 says,
and nothing here adds a second block. What this document buys RC-4 is
permission to *not* build a copy system, which is worth more than an unblock.

**One thing RC-4 does inherit**, and it is small: CR 707.5's "if the text that's
being copied includes any abilities that replace the enters-the-battlefield
event … those abilities will take effect" means the ETB look-ahead frame must
eventually read a *copied* ability list. RC-4's frame reads
`get_effective_abilities`, which is the right side of §4.7's rule, so this is
free at the frame and costs only the row existing first — i.e. CV-2 orders after
RC-4, never before.

### 5.2 The CR 613.8 join — refuted

**The claim to test:** Layer 1 copies generate dependency-ordering-sensitive
boards, so copy implementation queues behind critical-path item 7 the way `combat-requirements`
does.

**Refuted, and the reason is one rule.** CR 707.2b: "Once an object has been
copied, changing the copiable values of the original object won't cause the copy
to change." A copy is a snapshot. CR 613.8a(b) asks whether applying one effect
would change what another one does — and nothing can change what a snapshot
already holds. Copy rows are independent of each other, and of everything else
in layer 1a. **Item 7 is not a prerequisite for any CV phase.**

Two footnotes, and neither changes the answer:

- **CR 613.8 in `tmnt.txt` carries no examples** — 613.8a–c are three sentences
  and the example block older printings had is gone. So the paragraph above is
  read off 613.8a's criteria rather than off a worked case. Criterion (a) would
  confine the question to layer 1a anyway, and (c) is satisfied because a copy
  effect is never a CDA.
- **The snapshot is also what keeps `layers-architecture.md` §5.2's termination
  argument true.** That proof is "computing an object at ceiling C only ever
  requests ceilings < C". Resolving a copy *during* the walk would ask for the
  copied object's ceiling-1 frame from inside layer index 0 — not a strict
  descent, and two permanents copying each other is a legal board. Capturing
  once, outside the walk, means the recursion never happens. This is the engine
  half of §1.3 and the only part of it that is not just restating the CR.

**What this does not claim.** `double-faced-cards` (faces) and any future CR 729 work are *not*
covered by this argument, because a merged permanent's characteristics come from
its topmost component and that is a live relationship, not a snapshot. If
merging is ever built, re-ask 613.8a(b) for it specifically.

### 5.3 The CR 400.7 trap — what ends a copy effect

**The question:** `move_object` keeps `ObjectId` across zones and CR 400.7 is
unimplemented (`codebase-state.md` Deferred Migrations item 10). What ends a copy
effect when the permanent leaves the battlefield, and does the answer depend on
item 10 landing first?

> **An earlier draft answered this wrongly and the error is worth keeping**,
> because it was a *convention* assumed rather than checked. It claimed a Tier C
> copy row has "the copied permanent as **both** source and subject", so
> `remove_by_source` tears it down for free. **It does not.** Every
> resolution-created row in the engine is built with `source: ctx.source`
> (`resolve.rs:318,348,373`), and `ResolutionContext.source` is the *stack
> object* — `stack.rs:112` sets it to the resolving object's id, which for an
> activated ability is `put_on_stack.rs`'s ephemeral ability object. A stack object is
> never on the battlefield, so `cleanup_zone_state`'s `remove_by_source` is
> never called with it. The draft's "133 clauses need nothing new" was resting
> on a convention the engine does not have.

**The corrected answer, in three parts** (§2.4's table, and the split is by
origin and duration — not by `ObjectSet`):

1. **Tier B, all 69 clauses — free, and structurally so.** The copy is state
   on the entering permanent, whichever permanent's ability made it, and it
   leaves with the permanent's `PermanentState`. Its copied static abilities'
   rows are torn down by `remove_by_source` (since CV-1b,
   `remove_rows_ending_with`), like any printed static ability's.
   That is also a second way §1.2's `CardData` swap fails: a swapped card keeps
   the copy through the zone change, and a `PermanentState` does not survive
   one.
2. **Tier C turn-bounded, 56 clauses — ships, with the exposure the engine
   already tolerates.** The source is a stack object, so `remove_by_source`
   cannot help; the row expires at CR 514.2 cleanup instead. A creature that
   dies and returns *in the same turn* wears the copy again — which is exactly
   the Giant Growth bug item 10 describes, already shipped on every pump spell.
   **Not a reason to block a copy phase**: it is one bug, in one place, that
   item 10 fixes for pumps and copies together.
3. **Tier C indefinite, 25 clauses — this is the real dependency, and it is
   genuinely worse.** Dimir Doppelganger's copy has no duration. The row never
   expires *and* cannot be reached by `remove_by_source`, so it outlives its
   subject **without bound** — and because CR 400.7 preserves `ObjectId`, it
   re-attaches to whatever the returning object is. The asymmetry the draft
   failed to state is exactly this: a pump spell's exposure is one turn wide,
   an indefinite copy's is unbounded.

> **Resolved by CV-1b (2026-10-06, §7d).** The rule is item 10's, keyed on
> the affected object as this section asked. `move_object` prunes the mover
> from every row that names it, beside `remove_rows_ending_with` (the
> battlefield sweep that ends a static ability's rows and a resolution's rows
> that end with their source) and never instead of it. CR 400.7a–c's exceptions are taken narrowly: a permanent spell keeps
> its continuous rows and a prevention effect watching damage from it, and
> nothing else. An indefinite copy row now ends when its subject moves, and
> a copy that lasts retires the earlier copies of its object, which it hides
> for as long as both exist (`retire_earlier_copies_of`, the review round).
>
> **CR 400.7's twelve exceptions, and who owns each** (the review, 2026-10-07).
> Two keep a row today's cards can make: `break_references_to` spares 400.7a's
> continuous rows, and `move_object` re-points 400.7c's prevention shield at
> the permanent; five are a permission's, and the prune spares nothing for
> them yet.
>
> | CR | What carries over, or is found | Where | State |
> |---|---|---|---|
> | 400.7a | an effect on a permanent spell changing characteristics or control | the prune spares every continuous row from the stack to the battlefield | ✅; 400.7a-002, a text change, waits on Layer 3 (`backlog.md`) |
> | 400.7b | a static grant, to a permanent spell, of an ability that works on the battlefield (611.3d) | the grant's filter ("creature spells you cast") stops matching the permanent, so the resolution writes a row | ✗ `permission-design` (`permission-architecture.md` §5 question 6); ATOM-400.7b-001 |
> | 400.7c | prevention of damage from a permanent spell | the shield names its chosen source by identity (`SourcePattern.object`, an `ObjectRef`), which the prune never reaches; `move_object` re-points it at the permanent (`prevents_damage_from`) | ✅ |
> | 400.7d | facts a permanent keeps about the spell it was | `PermanentState.cast` (main item 9); mana spent is `mana-provenance` | ✅ but mana provenance |
> | 400.7e | a zone-change trigger finding the new object | TR-4 | 400.7e-001, -002 |
> | 400.7f | a leaves-the-battlefield trigger finding the Auras | TR-4 | 400.7f-001 |
> | 400.7g | a granted cast ability (Snapcaster Mage's flashback) on the spell | the cast spares its grant from the prune | ✗ `permission-design`, question 6; no atom |
> | 400.7h | the rest of an effect finding the spell it let be cast | the same | ✗ `permission-design`; no atom |
> | 400.7i | the rest of an effect finding the land it let be played | the same | ✗ `permission-design`; no atom |
> | 400.7j | the rest of an effect finding what it moved to a public zone | CR 608.2b's check runs once, as the resolution begins (`stack.rs`), and a later step finds the object by id | ✅; what a step does there is its primitive's (400.7j-001, Phase 8) |
> | 400.7k | after an uncast madness card, effects finding the discarded card | madness's permission (§1's census, "cast while something resolves") | ✗ `permission-design`, question 6; no atom |
> | 400.7m | stickers, and their effects, across public zones | `backlog.md` §2.45, scoped in by the owner (2026-10-07) where session 1 had ruled CR 123 out | ✗ no owner doc yet |

**Scheduling consequence:** **CV-1 shipped turn-bounded Tier C, CV-2 ships
Tier B, and CV-1b ships the indefinite 25 and is blocked on item 10.** §7
draws that line.

**The tempting shortcut, and why it is refused.** Copy rows could simply
register the *affected permanent* as `source`, buying teardown for free. Refused:
`ContinuousEffect.source` is documented (`engine/layers/types.rs`,
`EffectOrigin::StaticAbility`'s doc: "generated by a static ability of
`source`") as the object whose static ability generates the effect, and it is what the CR 604.2 existence
check reads. Overloading it to mean "the object this row dies with" would make
`remove_by_source` mean two different things depending on `EffectOrigin`, and the
next person to touch the existence check would have no way to know. **The
correct fix is item 10 keyed on the affected object**, which is item 10's own
diagnosis — it "removes only effects *sourced by* the leaving object, never
effects *targeting* it". Copy rows want the second half; so does every pump.

**CR 400.7's exception list does not reach copy effects.** 400.7a–c preserve
effects that changed a *permanent spell's* characteristics or controller, and
prevention effects. A copy row on a permanent is none of those.

**And a fact worth recording**, because it is the kind that gets expensive late:
item 10's subject-keyed teardown must run *alongside* `remove_by_source`, not
instead of it (since CV-1b, alongside `remove_rows_ending_with`, which also
spares a resolution's row whose duration outlives its source). Every static ability's rows are torn down by source, a printed
one's and those a permanent that entered as a copy registered off the copied
list, and a subject-keyed pass alone would leave them on a permanent that
changed zones.

### 5.4 Layer 1's sublayers are inverted in four places

> **A record: found 2026-08-29, corrected by CV-1 (2026-09-02)** at the four
> sites the table names — `layers-architecture.md` §7's bullets and its
> `Layer` block, `codebase-state.md`, and `compute.rs`'s `LAYER_ORDER` doc. The
> order is 1a copy, 1b face-down. 1a has producers (`CopyFrom` rows from
> `EffectPrimitive::Copy`, and entry copies through `PermanentState::entered_as`), and
> 1b has none until `face-down-and-morph`. The one integer is `layers::copy::END_OF_LAYER_1`,
> pinned by `copiable_values`'s `debug_assert`. The pass 5 docs audit
> (2026-10-22) corrected the inversion's last echoes in `layers-architecture.md`
> (§3.1, §3.2, §3.5, §7's implementation note, §15.2 item 2, and Phase LD's
> historical scope).

**Found while writing §4.6, and it is a fact rather than a preference.**
`tmnt.txt` says:

> **613.2a** Layer 1a: **Copiable effects** are applied. This includes copy
> effects (see rule 707) and changes … determined by merging …
> **613.2b** Layer 1b: **Face-down** spells and permanents have their
> characteristics modified as defined in rule 708.2.

Three places in this repository say the opposite — that 1a is face-down and 1b
is copy:

| Where | Text |
|---|---|
| `plans/layers-architecture.md` §7 | "**1a — face-down effects** … **1b — copy effects**" |
| `plans/layers-architecture.md:64–68` | the `Layer` code block: `Layer1aFaceDown` cited as "CR 613.2a", `Layer1bCopy` as "CR 613.2b" — both cites attached to the wrong sublayer |
| `plans/codebase-state.md`, Layers item 10 | "CR 613.2 splits layer 1 into face-down effects (1a) and copy effects (1b)" |
| `mtgsim/src/engine/layers/compute.rs:27` | "CR 613.2 splits layer 1 into face-down effects (1a) and copy effects (1b)" |

**No code is wrong**, because `Layer1Copy` collapses both and nothing produces
an effect in either. What is wrong is a derivation the docs share: all three
justify the order with *"a Clone copying a face-down creature must copy the 2/2
colorless characteristics, not the printed card (CR 707.2)"* — a **correct
conclusion from a wrong premise**. The 2/2 is not the result of face-down
applying first; it is CR 708.2's own sentence, "Any listed characteristics are
the copiable values of that object's characteristics", reinforced by CR 708.10
for the copy-of-a-face-down case specifically. The right order is copy then
face-down, and the 2/2 answer is unaffected.

**Why it matters at exactly one point:** §4.6's claim that a capture gets
708.2a's 2/2 for free depends on capturing at the end of **1b**. A reader who
believes 1b is copy would take the ceiling one sublayer too early and the bug
would appear only on boards with a face-down creature being copied — which is to
say, in Phase 8 and not in any test written before it.

`codebase-state.md` is corrected in this PR. `layers-architecture.md` §7 and
`compute.rs:27` are named in §11 as owed, and are deliberately not touched here:
this pass ships no `.rs` changes, and §7 of that document is its own authority.

---

## 6. v1 scope — everything, in an order

v1 is **4-player Commander through a GUI, and highly parallel AI games over the
CLI** (owner, 2026-08-24), and the longer-range target is **every card but the
genuinely obscure** (owner, 2026-08-30). An earlier draft of this section
scoped meld, mutate, face-down and flip cards *out* of v1 on population size and
effort. **That was wrong twice over and is withdrawn.**

**Why it was wrong on the merits.** Deferring these does not defer their cost,
it *raises* it, and this project already has the vocabulary for why. Meld and
mutate both need a permanent represented by **several components** (CR 729.2,
712.4), and "is this one object or several?" is a **fact**, not a feature —
`codebase-state.md`'s own triage. Facts are unrecoverable if not captured when
they exist, and adding one late means re-threading every system built in
between. `PermanentState` is single-component today and every phase on the
critical path writes more code against that assumption. **The cheapest moment to
decide whether a permanent can be several objects is before Phase 8 card
breadth, not after** — the same back-stop CR 613.8 has.

**Why it was wrong on the population.** 21 meld cards is not 21 cards' worth of
demand: Brisela, Voice of Nightmares is a played Commander card, and the meld
pairs are the kind of card people build decks around rather than the kind they
cut. Mutate is 34 cards and a whole mechanic with an identity. Neither is
Camouflage or Panglacial Wurm, which is the standard this project actually
holds — "most obscure", not "smallest bucket".

**So nothing here is out of v1.** What is left is an *order*, and the ordering
argument is about coupling, not worth:

| Population | Cards | Phase | Why here in the order |
|---|---:|---|---|
| Tier D/E — spell and cast copies | 306 + 47 | **`spell-copies`** | Zero coupling to layers, registry or pipeline. Can land first or last; nothing waits on it |
| Tier C — becomes a copy | 81 | **CV-1** | The spine every other CV phase carries |
| Tier B — enters as a copy | 69 | **CV-2** | Needs RC-2's `EnterBattlefield` event |
| Tier A — token copies | 306 | **`token-copies`** | Needs CV-1's capture; nothing needs it |
| CR 712 transform + modal DFC | 496 | **`double-faced-cards`** | A second card model. 486 Commander-legal and **120 can be a commander** |
| **Face-down** (CR 708) | **304 producers** | **`face-down-and-morph`** | Layer 1b, and CR 707.2 makes copiable values depend on face-down status — so it is coupled to CV-1's capture ceiling and to nothing else. Its bulk is a *casting* mechanism (CR 708.4: alternative costs, a turn-face-up special action), which is why it is its own phase rather than a rider on CV-1 |
| **Merging** (CR 729) + **meld** (CR 712.4) | 34 + 21 | **`merging-and-meld`** | The multi-component `PermanentState`. Last in this track because it is the largest structural change; its shape is fixed before the decks by `card-and-object-model`'s design, for the fact reason above, and its build comes after v0.5 (`route-review`, 2026-10-29) |
| **Flip cards** (CR 710) | 25 | **`double-faced-cards`** | Rides along once faces exist; CR 729.2h already couples them to merging |
| Garth One-Eye (707.13), Magar (707.14) | 2 | **`spell-copies`** | Cheap once the capture exists; the CR names each individually |

**There is no single total, and an earlier draft's "~1,300 cards" was a sum of
sets that overlap** — which §2's own header forbids. The two honest headline
numbers, and the measured overlap between them:

- **752 cards print a copy clause** (the mechanism table).
- **901 cards carry a face or state that is a copiable-values question** and
  mostly print no copy clause at all: 517 double-faced (§2.3's correction, not
  2,890) + 304 face-down producers + 55 merging/meld + 25 flip.
- **They overlap by 25 cards** — the transform/modal/meld cards that also print
  the word, printed by `copy-census.py`'s table-overlap line rather than assumed
  negligible. So the union is **1,628**, and that is the only figure in this
  document that is a sum of anything.

**One thing this section deliberately does not do: design `double-faced-cards` through `merging-and-meld`.**
Their rows above are populations, ordering and the coupling argument — not a
type surface. DFC is a second card model and merging is a `PermanentState`
change; each earns its own design pass **when it is next**, on the evidence
available then. Committing a shape for them now would be designing three phases
ahead of the first line of code, which is the failure this document is already
close enough to. → §9 item 10.

---

## 7. Sizing and the phase plan

Sized before writing and split in the doc, per `engineering-practices.md#sizing-a-phase`.
Every PR carries at least one consumer of what it builds. Sub-phases are
numbered **CV-1 … `merging-and-meld`** ("copiable values"). `CP` and `LC` were both taken —
`cards-unlocked-ledger.md`'s Running Totals uses `CP-A`…`CP-D` for checkpoints,
and `layers-architecture.md` §13 uses Phase `LC`.

| PR | Shape | Measured size | Risk |
|---|---|---|---|
| **CV-1 — the capture, the row, and the two legs** | `CopiableValues`, `EffectModification::CopyFrom`, the ceiling-1 capture, `EffectPrimitive::Copy`, `RegistryScopeSummary::any_copied_replacement`, and static re-registration off the captured list. Turn-bounded durations only. **Consumer: Cytoshape** — "Choose a nonlegendary creature on the battlefield. Target creature becomes a copy of that creature until end of turn": a resolution, `ObjectSet::Fixed` by CR 611.2c, `UntilEndOfTurn`, no trigger. Plus a Clone-of-an-Anthem probe for §4.7 leg 2 | **1** new `EffectModification` arm; **1** apply site (`compute.rs` layer index 0, which today applies nothing); **1** new field on `RegistryScopeSummary` + its recompute (`continuous_effects.rs:114`); **1** gate leg (`gather.rs:143`); **1** re-registration path against `register_static_effects` (`game_state.rs:737`). New type sized against `EffectiveCharacteristics` (12 fields) | **medium-high** — one line in the hottest path in the engine, and `layers-architecture.md` §12 measured an ungated existence check at 5.2×–8.0×. The deliverable is as much the `fuzz_games --games 200 --seed 12345` measurement as the behaviour |
| **CV-1b — indefinite-duration copies** | ✅ (§7d). `Duration::Indefinite` on a `CopyFrom` row, in one PR with `codebase-state.md` item 10 (CR 400.7). **Consumer: Cryptoplasm**, chosen over Dimir Doppelganger, whose graveyard target is TR-7's facility; and item 189's fixture | **25** clauses (§2.4); sized ~900 with item 10 | §7d |
| **CV-2a, CV-2b — enters as a copy** | Two PRs: CV-2a ✅ (§7b), CV-2b ✅ (§7c; its vocabulary is §4.1a). **CV-2a:** `PermanentState.entered_as_copy`, `Rewrite::EnterAsCopy`, the CR 707.6 choice and copiable loyalty; **consumer: Clone**. **CV-2b:** CR 707.9's exceptions; **consumer: Spark Double** | §7c | medium — RC-2 and RC-4 have landed |
| **`token-copies` — token copies** | A second `Arc<CardData>` constructor from `CopiableValues`; CR 707.10f's permanent-spell-copy-becomes-a-token path. **Consumer: "create a token that's a copy of target creature"** | **1** constructor beside `TokenDefinition::card_data` (`types/effects.rs`, called by `create_tokens` in `engine/actions.rs`); **1** `EffectPrimitive::CreateTokens` arm (`resolve.rs`, which proposes `GameAction::CreateTokens`; how a copy token reaches it is `token-copies`'s decision) | low — no row, no layer, no duration |
| **`spell-copies` — spell copies** | `StackEntry` copy, CR 707.10c's retarget prompt, 707.10d/e's per-target copies, 707.10a's cease-to-exist SBA, and `is_copy`'s first writer. **Consumer: Fork, then Zada** | **542** clauses but **1** new object path; **186** clauses are the 707.10c prompt alone; **1** new SBA. CR 707.10b's ability copies (**39** clauses) are `spell-copies`'s too: `triggers-architecture.md` §6.5 and §13 give them here, and no TR phase builds them (corrected 2026-10-12, A6p). Their readers' records ride with them: `codebase-state.md` items 256 ("copy that ability") and 257 (storm's count) | medium — largest population, and the retarget prompt reuses `enumerate_legal_selections` rather than inventing a path |
| **`double-faced-cards` — double-faced cards (CR 712)** | A back face on `CardData`, a face-up-side bit, CR 712.2 transform as a status change, 712.3 modal cast-time choice, 707.8's capture-the-up-face line, and the `BackFaceUp` producer for 616.1d. Each face keeps its own rules text and abilities, so a client can show both at once (the owner, 2026-10-01: Arena does, and v1's GUI needs it). **Consumers, in two halves (§4.5):** the transform half in v0.5, Ojer Taq, Deepest Foundation; the modal half after it, Sea Gate Restoration | **496** cards; touches `CardData`, the cast path (712.3's face choice), and one line of CV-1's capture | **highest** — it is a second card model, and it is the phase most likely to want its own split once someone counts `CardData`'s readers |
| **`face-down-and-morph` — face-down permanents and morph (CR 708)** | Layer 1b, `PermanentState.face_down`, 708.2a's synthesized 2/2, the CR 708.4 cast-face-down path and the turn-face-up special action. **Consumer: one morph creature, cast and turned up** | **304** producers; **1** new sublayer in `LAYER_ORDER`; the bulk is the *casting* path, not the layer | medium-high — **unsized here on purpose.** The layer half is small and known; the casting half needs its own count of `put_on_stack.rs`'s alternative-cost sites before anyone commits a number |
| **`split-and-adventure-style-cards` — split, flip, Adventure, Prototype and Omen cards** | The other characteristic sets `backlog.md` §2.41 names, on the card model `permission-architecture.md`'s `permission-design` settles beside it: which characteristics a spell is cast with, and which a card has elsewhere. Named at #282's review (the owner, 2026-10-23) for every card that casts as one of several faces, so a mechanic printed after the baseline rules joins it | sized by `permission-design` | — |
| **`merging-and-meld` — merging + meld (CR 729, 712.4)** | A multi-component `PermanentState`, 729.2a's topmost-component characteristics as a Layer 1a copiable effect, 729.3's component separation, 729.3b's exile timestamp ordering, and 729.3d's replacement-applies-to-all-components | 34 + 21 cards; **the largest structural change in this document** and the only one that touches a type every phase reads | **highest**: its shape is `card-and-object-model`'s, designed before the decks, and its build is after v0.5 (§6). **Unsized here on purpose**; it earns its own design pass |

### 7a. CV-1 — the capture, the row and the two legs — ✅ 2026-09-02

**Shipped.** `CopiableValues` captured at `END_OF_LAYER_1` (`engine/layers/copy.rs`), `EffectModification::CopyFrom` applied at `LAYER_ORDER[0]`, `EffectPrimitive::Copy(CopyRoles, Duration)`, `Question::ChooseObjectToCopy`, both gate legs, `register_copied_static_effects`; Cytoshape (pooled, 62 → 63) and Mirrorweave. Trace page `cv-1-a-copy-is-a-snapshot.html`.

→ The section as sized, what the building changed and the measurement: `plans/archive/copy-effects-architecture-landed.md`, "CV-1" (evicted 2026-09-11).

### 7b. CV-2a — enters as a copy (CR 707.5, 616.1c) — ✅ 2026-09-28

**Shipped.** `Rewrite::EnterAsCopy(EntryCopyTemplate)`, whose class
`CopyAsEnters` (renamed from `CopyOnEnter`) is derived from it, with
`CopyDonor::{Chosen, ThisObject, Host}`; the CR 707.6 choice by the entering
object's controller through `ChooseObjectToCopy { copy_effect_source }`, a "you may" being
a pick of none; `EnterMods::copy`, carried by the look-ahead's would-be
entity; `PermanentState::entered_as_copy`, which the board pass applies at
layer 1a at the permanent's timestamp and which leaves with the permanent;
registration reading the list the permanent entered with, so all four gates'
printed legs see an entry copy with no gate code changed; and loyalty as a
characteristic and a copiable value (CR 109.3, 707.2), with CR 306.5b asked
again of the copy. Clone, pooled (98 → 99). 32 tests, twelve atoms covered
and two partially. The engine arm is `IDENTICAL` to `main` on every counter,
at +0.01% instructions per decision (`fuzz-record.md`, CV-2a's block).
RG (2026-09-28) folded the field into `PermanentState::entered_as`, and
replaced the counter rebuild with CR 306.5b's gathered ability
(`replacement-architecture.md` §3.5).

**Decided at the close: no trace page.** The reads CV-2a adds ride structures
two pages already walk: the would-be entity of RC-4b's, and the layer-1a
snapshot of CV-1's. What changed is the answer they give for an entering
Clone, not the path that gives it.

→ The design as reviewed, what the building changed and the measurement:
`plans/archive/copy-effects-architecture-landed.md`, "CV-2a" (evicted
2026-09-28). CV-2b is §7c, landed, and its vocabulary §4.1a.

### 7c. CV-2b — CR 707.9's exceptions (Spark Double) — ✅ 2026-09-29

**Shipped.** `CopyException`, one arm per sub-rule of CR 707.9 (`Modifies`,
`DoesNotCopy`, `Additionally`, `If`), on `EntryCopyTemplate.except`. 707.9a–d
are made on the captured values once, at the capture, with 707.9d's drop
derived from what an exception sets or keeps, so layer 1a applies a finished
snapshot. 707.9e's status and counters go onto the entry, and
`EntryCopy { values, added }` records them, so a later copy of the same entry
takes them back. 707.9f checks each condition on a CR 614.12 look-ahead of
the copy without it, with every other exception that applies there.
`CharacteristicChange` gains the copy placement's `GainsAbility`,
`GainsFlagKeyword`, `PowerToughness` and `Name`, each refused at the entry door
until an entry card needs it. Spark Double, pooled (100 → 101) and cast from
hand; 33 tests, five atoms covered and four partially. The Kaito board
extended the register row `lookahead-entry-counters` and added
`copy-exception-conditions` (`engineering-practices.md#when-a-ruling-and-the-cr-disagree`), and Spark
Double's ruling #7 keeps a `// RULING-DEVIATION:` test. +1,901 lines of code
and tests.

The engine arm is `IDENTICAL` to `main` on every counter, at +0.12%
instructions per decision, 0.02 over the prediction: `EnterMods` grew 56 → 88
bytes, since `copy` now carries what its exceptions added (`fuzz-record.md`,
CV-2b's block).

**Trace page: `plans/traces/cv-2b-an-exception-is-checked-without-itself.html`**,
decided yes at the design review: the look-ahead of a copy not yet made, on
a plain legend, on the Kaito board, and under a later copy that takes a
counter back.

→ The design, live, where CV-1b and `token-copies` reuse it: §4.1a. The re-derivation,
the sites, size, tests and arms, and what the building changed:
`plans/archive/copy-effects-architecture-landed.md`, "CV-2b" (evicted
2026-09-29).

### 7d. CV-1b — copies that last, and CR 400.7's new object — ✅ landed 2026-10-06

**What shipped.** `codebase-state.md` item 10's rule and the indefinite copy
that needed it, in one PR (#230). A move ends every reference made before it:
- `DurationRegistry::remove_references_to` prunes the mover from each row
  that refers to it, an `ObjectSet::Fixed` set or CR 609.7a's chosen source,
  sparing a permanent spell's rows as CR 400.7a and 400.7c say (§5.3);
- a target is a `TargetRef`, its epoch compared at CR 608.2b;
- the applied set keys an object by `ObjectRef`;
- a permanent leaving the battlefield is removed from combat (CR 506.4).

`EffectPrimitive::Copy { roles, except, duration }` takes `Duration::Indefinite`
and CR 707.9a–c's exceptions, and each copy row tags the abilities it copies
(item 16b). For Cryptoplasm: `CopyRoles::ThisObjectCopiesRecipient`,
`CharacteristicChange::GainsThisAbility`, "another target" in a targeting
filter, and a "may" that announces its targets. Mirrorform is spelled as
printed, Cryptoplasm registered and pooled (103 → 104), and item 189's
take-back scales with a doubler. ATOM-611.2a-002, 707.4-001 and
COMP-ZONE-TRANSITION-001 covered; 400.7-001, -002, -003, 400.7a-001 partially.

**What moved on the way in.** The card-by-card hunt found five things the
sizing had not: CR 609.7a's chosen source and combat pairings are references
too, the second reachable and wrong; "another target" was TR-3b's facility;
"this ability" cannot be card data; and item 16b's re-copy applied a donor's
statics twice, which its own sized fix would have made worse. The review
fixed two more, a lasting copy retiring what it hides and 707.9c over several
objects; items 219, 220 and 222 are what it left.

**Measured** (`fuzz-record.md`, CV-1b's block). The rule's arm plays every
gameplay row as `main` does on both pools at two seats and four, at +0.23%
instructions per decision once a lookup left the gather's hot path; the
combat fix moves games at four seats; Cryptoplasm is reached in 58% of
two-seat games.

**Trace page: no**, the owner's to reverse, as RF's and RG's were: each
read the phase changes is one comparison at one site.

→ `plans/archive/copy-effects-architecture-landed.md`, "CV-1b" (the brief's
scope, what the hunt changed, the arms and the tests).

### 7.1 Where this sits in the interleaved order

`cant-effects-architecture.md` §7.1 holds the end-to-end reading of
`CLAUDE.md`'s critical path, and this document changes **three** of its rows and
adds a track. Its own summary framing extends cleanly:

> **Track R** turns events into things cards can modify (RC → RD → RE).
> **Track S** turns rules into things cards can forbid (RS-0 → `cant-pay-costs`).
> **Track V** turns objects into things cards can become (CV-1 → `merging-and-meld`).
> Track V meets Track R **twice**: RC-2 before CV-2, and RC-4 keeps 616.1b while
> giving 616.1c up to CV-2.

| Change to §7.1's list | Why |
|---|---|
| Step 8 (**RC-4**) loses 616.1c | §5.1 — it cannot produce one |
| **`spell-copies`** may be inserted anywhere from step 4 onward | No coupling to either existing track |
| **CV-1 → CV-2 → `token-copies`**, after RC-2 and RC-4 | The spine, then its consumers |
| **`double-faced-cards`** after CV-1 and `card-and-object-model`'s design: its transform half in v0.5, before `token-copies`, `spell-copies` and face-down's manifest half (the owner, 2026-10-31); its modal half after v0.5 | 496 cards, 120 of them potential commanders; four v0.5 builds have a rule for a double-faced card (§4.5) |
| **CV-1b** with item 10 as its consumer, after CV-2 — ✅ 2026-10-06 (§7d) | §5.3 — the indefinite 25; item 10 sized 2026-09-03, and Clone must be on the board before subject-keyed teardown is proven to leave Tier B's source-torn rows alone |
| **`face-down-and-morph`** after `card-and-object-model`'s design, its manifest half before the decks (Reality Shift); **`merging-and-meld`** after `double-faced-cards`, after v0.5 (`route-review`, 2026-10-29) | §6 — `merging-and-meld`'s multi-component permanent is a *fact*, and the back-stop is the same one item 7 has |

**Everything this document names now has an owner**, which was not true of the
earlier draft: CR 708 and CR 729 were "real, sized, and belong to nobody", which
is exactly the condition the detector exists to find. They are `face-down-and-morph` and `merging-and-meld`.
What is deliberately *not* here is their design (§6's closing note) — an owner
and an ordering is what a plan owes them; a type surface is what the phase
itself owes, on the evidence available then.

---

## 8. Testing — the atoms this owes

**101 atoms, 101 uncovered**, printed by `copy-census.py --atoms` (which reads
`spec.sqlite` so the number cannot drift from prose):

| CR | Section | Atoms | Uncovered | Corpus phase tags |
|---|---|---:|---:|---|
| 707 | Copying Objects | 30 | **30** | Phase 6 ×23, Phase 7 ×4, Phase 9 ×1, UNKNOWN ×2 |
| 712 | Double-Faced Cards | 36 | **36** | Phase 9 ×34, UNKNOWN ×2 |
| 729 | Merging with Permanents | 19 | **19** | Phase 9 ×19 |
| 708 | Face-Down Spells and Permanents | 10 | **10** | Phase 9 ×9, UNKNOWN ×1 |
| 613.2 | Layer 1 | 3 | **3** | Phase 6 ×2, Phase 8 ×1 |
| 710 | Flip Cards | 3 | **3** | Phase 9 ×3 |

**The phase vocabulary these atoms need**, which is the point of this section —
the corpus files CR 707 with *replacement effects* (Phase 6 ×23) and everything
else in Phase 9, and neither tag names a phase this project schedules:

| Corpus tag | Maps to | Count |
|---|---|---:|
| `D5`, `D5 (copy system)`, `D5 + Phase 7/9` | **CV-1 … `spell-copies`** | 26 |
| `NEW — DFC *` (712) | **`double-faced-cards`** | 34 |
| `NEW — Meld *` (712) | **`merging-and-meld`** | ~7 |
| `NEW — Face-down *` (708) | **`face-down-and-morph`** | 10 |
| `NEW — Merged permanent *` (729) | **`merging-and-meld`** | 19 |
| `NEW — Layer 1 sublayer / copiable values` (613.2) | **CV-1**, and §5.4 | 3 |

Four things to act on rather than read past:

1. **None of these atoms is in `specdb owed`'s default 38, and that is now a
   pattern worth fixing rather than working around.** `owed` filters
   `ticket LIKE 'NEW%'`, and the 707 atoms carry `D5` — so 26 of the most
   load-bearing atoms in this cluster sit only in `owed --all`'s 551. The same
   filter hid the "can't" cluster behind `L15` and `T21b`. **Two for two on the
   large gaps**, which is §9 item 11's subject and a one-line fix in a file this
   pass does not touch. Until then: `owed --all` and grep, or
   `copy-census.py --atoms`. The 712 / 708 / 729 atoms *do* say `NEW` but are
   tagged `Phase 9`, so those are correctly deferred rather than hidden.
2. **The corpus files CR 707 under Phase 6**, i.e. with triggered abilities and
   replacement effects. That is defensible — CR 616.1c is a replacement — but it
   is why the critical path never saw it, and re-tagging is *not* proposed here:
   `specdb.py build` regenerates from the session files, and rewriting 23
   authored atoms to fit a phase name is exactly the kind of edit that makes a
   corpus agree with a plan instead of with the rules.
3. **`specdb.py`'s `SHIPPED_PHASES` gains nothing until `double-faced-cards` lands**, and it
   should not gain `Phase 9` even then — Phase 9 also holds meld, face-down and
   merging, which §6 scopes out. The honest gate for this track is the CR
   707 / 613.2 slice, checked by hand at each CV phase's exit.
4. **Two atoms are marked `UNKNOWN` phase in 707 and two in 712.** Worth a read
   during CV-1 sizing; an `UNKNOWN` phase tag is how the corpus records that the
   author could not place it, which is a weak signal that the atom is
   cross-cutting.

---

## 9. Findings and open questions

1. **`register_static_effects` has the same hole `gather`'s gate has, and
   nobody had found it** (§4.7 leg 2). A copy of a permanent with a static
   continuous ability registers no row for it. This is the most consequential
   thing in this document and it is a *feature* gap rather than a fact gap, so
   it costs nothing today and CV-1's price to fix.

2. **`ReplacementClass`'s doc comment names the wrong phase.**
   `types/replacement.rs:316` says `ControlChanging` and `CopyOnEnter` arrive
   "in Phase RC-B". Per §5.1, `ControlChanging` arrives in RC-4 and `CopyOnEnter`
   in CV-2. A one-line correction owed by whichever PR touches that file next;
   deliberately not made here (no `.rs` changes in this pass). **Done** by
   2026-09-28: the comment, now at `types/replacement.rs:1661`, names CV-2.
   (Rewritten since: the comment above `ReplacementClass` now says only that
   `SelfReplacement` has no producer and `BackFaceUp` waits on `double-faced-cards`.)

3. **Layer 1's sublayers are named backwards in three places** (§5.4), with a
   correct conclusion drawn from a wrong premise in all three. Corrected in
   `codebase-state.md` here; owed by `layers-architecture.md` §7 and
   `compute.rs:27`. **Done** by CV-1 (2026-09-02), §5.4's note.

4. **Open: does `CopiableValues` want to be `Arc`, not `Box`?** Infinite
   Reflection and Essence of the Wild apply one capture to every creature a
   player controls, and Mystic Reflection to a whole batch of entering
   permanents. Under `Box`, each row clones the capture. Under `Arc`, one
   capture is shared and the row is a pointer — still a *value* in §1.3's sense,
   because the target of the `Arc` is immutable and detached from the copied
   object. **Not decided here**: it is the 15 class-scoped clauses `--scope`
   prints, the `Box` form is simpler to reason about, and the answer should
   arrive with CV-1's `fuzz_games` measurement rather than before it. Named so
   CV-1 does not accidentally foreclose it — which it would, if `CopiableValues`
   were made mutable-in-place.

   > **Answered: `Arc`, and the fork decided it, not the population.** CV-1
   > kept `Box` because Mirrorweave makes one row, not one per creature — CR
   > 611.2c locks the set as the effect begins, so one row carries one capture
   > under either type. #188 (244c64a, 2026-09-25) moved `CopyFrom` to `Arc`
   > for a different reason: the registry is cloned with every fork, and a
   > `Box` cost ten or more allocations per copy row. CV-2 carries the same
   > `Arc` on the entry proposal and the permanent's state. The per-walk cost
   > of *applying* a copy, a deep clone of the ability list into every frame,
   > went with A4f (`codebase-state.md` item 67): the frame shares the list.

5. **Open: what should `is_copy` mean?** CR 707.10a's cease-to-exist SBA needs
   "is a copy of a card" and "is a copy of a spell", which are different
   questions, and CR 707.11 ("an effect that refers to a permanent by name still
   tracks it even if it becomes a copy of something else") needs neither. The
   field exists, has no writer, and the honest options are: give it a precise
   CR 707.10a meaning in `spell-copies`, or delete it and let `spell-copies` introduce what it
   actually needs. **Recommend deciding in `spell-copies`, not before** — a flag with no
   reader has no cost, and inventing a meaning in CV-1 would be speculative.
   (Since RE-7 it has one reader, CR 800.4a's stack sweep in
   `engine/leaving.rs`, which reads it as "a copy of a spell, not a card"; `spell-copies`
   decides against that reader, §3.5.)

6. **Open: does the capture belong at ceiling "end of layer 1" or at a
   dedicated `copiable_values(game, id)` entry point?** They are the same
   computation; the difference is whether the ceiling constant is spelled at
   each call site. A named function is better documentation and gives §3.1's
   third property ("status, counters and non-copy effects are not captured") one
   place to assert itself. Weakly recommend the named function; it is a naming
   call and CV-1's author should make it.

   > **Answered in CV-1: the named function**, `layers::copy::copiable_values`,
   > and the reason turned out to be stronger than documentation. The ceiling is
   > `END_OF_LAYER_1`, a `const` beside it, with a `debug_assert` pinning what
   > the constant asserts — that it names layer 1's slot in `LAYER_ORDER` and
   > moves when that array does. Spelled at each call site instead, a later
   > sublayer split (`face-down-and-morph` adds 1b) would silently take every capture one
   > sublayer too early, which is Section 5.4's failure mode: visible only on a
   > board with a face-down creature being copied, i.e. not before Phase 8.

7. **CR 707.10b's ability copies are a CR 603.7h identity question, not a
   copy question.** "The copy is considered to be the same ability by effects
   that count how many times that ability has resolved during the turn" is the
   same durable `(source, ability)` identity RA-2 built `AbilityRef` for.
   39 clauses, `spell-copies`'s (§7; `triggers-architecture.md` §6.5 and §13), named
   here so `spell-copies` keeps §6.5's sentence.

8. **The clause is the wrong unit for copying, and `cant-census.py`'s success
   with it does not transfer.** A "can't" card can carry several *independent*
   restrictions needing different enforcement points, so a clause is a unit of
   work. A copy card carries one mechanism plus rider sentences about it, so a
   clause is a unit of *sentence*. §2.1 now leads with cards and keeps clauses
   only as provenance for how the six mechanisms were partitioned — which is the
   one job the clause classifier genuinely did. **The census remains worth its
   cost for the partition and for the population table; its headline number
   should not have been a clause count.** Recorded rather than quietly fixed,
   because the next census in this project will face the same choice and the
   deciding question is "can one card need this mechanism twice, independently?"

9. **`ReplacementClass::CopyOnEnter` is named backwards and now is the cheapest
   moment to rename it.** It reads as "enters, then copies", which is the exact
   reading **CR 707.5 goes out of its way to disclaim**: "It doesn't enter the
   battlefield, and then become a copy of that permanent." The CR's own phrasing
   is *as it enters*, so **`CopyAsEnters`** (or `CopyAsItEnters`) says what the
   bucket is. Not renamed here — this pass ships no `.rs` changes — but the
   argument for doing it soon is that the variant has **no producer, no test and
   no card**: it costs one `match` arm today and grows a consumer in CV-2.
   Sibling: 616.1d's `BackFaceUp` is fine, because "enters with its back face up"
   is the CR's own wording.

10. **This document should not design `double-faced-cards`, `face-down-and-morph` or `merging-and-meld`, and §6 deliberately
    does not.** They have populations, an owner and an ordering; they do not have
    a type surface, and giving them one now would be designing three phases
    ahead of the first line of code. **The honest risk this document carries is
    not that it is wrong — it is that it is the third design pass in a row with
    no implementation between them.** RB merged 2026-08-26; since then the tree
    has gained two architecture docs and no engine code. Nothing on the critical
    path is *blocked* on more design: RC-1 is a pure deletion sized at 11 sites,
    RS-0 is a pure refactor, RS-1 is net-deleting, and none of the three needs
    this file. **The recommendation, stated where a later reader will find it:
    build the next thing, and let `double-faced-cards`, `face-down-and-morph` and `merging-and-meld` be designed when they are next.**

11. **`specdb owed`'s default filter has now failed to surface both of the two
    large gaps anyone has gone looking for**, and that is a pattern rather than
    bad luck. `owed` filters `ticket LIKE 'NEW%'`, which is a filter on *how an
    atom was annotated*, standing in for a question about *what the plan
    schedules*. The "can't" cluster escaped it (tickets `L15`, `T21b`); the copy
    cluster escapes it (ticket `D5`). Both were found by `owed --all` plus a
    grep, which is the query `owed` should have been.

    **This is not an argument against the spec database.** The corpus is
    authored from a close CR read and is the reason both gaps were *findable* at
    all; `orphans` and `suspicious` catch real annotation errors and cost
    nothing; and `stats` answers the coverage question it was built for. The
    defect is one default in one subcommand.

    **The fix is small and belongs in its own PR** (out of scope here: this pass
    touches `plans/references/` only). Either drop the ticket filter and let
    `owed` group by rule prefix, or keep the filter and make `owed` print the
    `--all` count beside the filtered one, so a reader can never see "38" without
    also seeing "551". The second is a one-line change and would have surfaced
    both clusters. **A second escape, found at CV-2's design (2026-09-28):**
    the phase filter. `ATOM-707.5-002` is filed under Phase 7, which
    `SHIPPED_PHASES` leaves out, so even `owed --all` never lists it.

12. **CR 729.3d reaches into the RB pipeline, and `merging-and-meld` is where it lands.**
    "If multiple replacement effects could be applied to the event of a merged
    permanent leaving the battlefield … applying one of those replacement effects
    to the object applies it to all components" — that is a CR 614.5 applied-set
    question about an object that is several objects, and it is a sibling of
    `rb-review.md` H9's per-member-vs-per-affected-object question. Named so that
    whoever answers H9 for Phase RD knows a second customer exists, and so `merging-and-meld`
    does not discover it.

13. **Two facts for `card-and-object-model`, when it fixes what a copy holds.** CR
    709.5b makes the existence of each half of a shared type line part of the
    copiable values. CR 707.3's Tomoya example reads a flip card's copy through
    the copier's own status. Each gets a board there.

---

## 10. Explicitly out of scope

**Out of scope for this document is not out of scope for v1** — §6 withdrew that
framing. CR 708 (`face-down-and-morph`), CR 729 + meld (`merging-and-meld`) and CR 710 are *scheduled and
undesigned*: they have an owner, an ordering and a population here, and they get
their type surfaces from their own passes. What follows is out of scope
outright.

- **CR 613.8 itself** — critical-path item 7, and §5.2 argues this track does
  not need it.
- **Text-changing effects (Layer 3)** — unbuilt and owed: about 20
  vintage-legal cards need it (`engine/layers/types.rs`, `codebase-state.md`
  item 195). It is slotted as Phase 8's line item `text-changing-effects` (`roadmap-v2.md` §C),
  designed in `layers-architecture.md`. It is also §4.7's *other* missing gate
  leg, so the rule in §4.7 is written to cover it in advance.
- **Re-tagging the corpus** — §8 item 2.
- **`plans/archive/*`** — `CLAUDE.md`'s authority table says it is superseded;
  ticket `D5` is named in §0's header only so the 26 atoms citing it resolve.

---

## 11. Documents this owes

Written as part of the PR that lands this file:

- `CLAUDE.md` — critical-path item **5c** and one authority-table row. **No new
  invariant**: the copy invariants belong here until something is built, and the
  file is at its budget.
- `plans/codebase-state.md` — close its own 2026-08-27 demand for this document;
  fix the `706` → `708` cite; correct 2,890 → 517 with the decomposition; add
  CR 729 to the cluster; fix the Layers item-10 sublayer inversion (§5.4).
- `plans/cards-unlocked-ledger.md` — a Part 5 block, one 📋 row per CV phase.

Owed but deliberately **not** written here, because this pass ships no `.rs`
changes and does not edit documents it is not correcting. **Re-read at the pass
5 docs audit (2026-10-22):** every entry is discharged but `specdb.py`'s
filter — the inversion by CV-1 (§5.4's note; the layers doc's §6 pointer to CR
707.9d at that audit), `CopyOnEnter`'s cite and rename by CV-2a
(`types/replacement.rs`'s `ReplacementClass` doc), the gate's scoping in
`replacement_ability_sources`' doc, `cant-effects-architecture.md`'s closing
paragraph (rewritten 2026-08-30; it spells the bucket by its old name), and
`replacement-architecture.md` §9's RC-4 list, which went to the archive with
RC-4's body. The list as written:

- `plans/layers-architecture.md` §7 **and its `Layer` code block at :64–68** —
  the sublayer inversion (§5.4), and a pointer here from §6's provenance table
  for CR 707.9d (§3.4).
- `plans/cant-effects-architecture.md:1281` — its closing "nobody has scheduled
  it" paragraph is now stale in five ways: copy effects have an owning doc, a
  critical-path slot (5c), 101 uncovered atoms not 66, 517 double-faced cards
  not 2,890, and RC-4 is no longer the phase that produces a `CopyOnEnter`.
- `mtgsim/src/engine/layers/compute.rs:27` — the same inversion, in the comment
  that `LAYER_ORDER` carries.
- `mtgsim/src/types/replacement.rs:316,324` — `CopyOnEnter`'s phase cite (§9
  item 2) and the rename to `CopyAsEnters` (§9 item 9), which is cheapest while
  the variant still has no producer.
- `plans/specdb.py` — `owed`'s default ticket filter (§9 item 11). Its own PR.
- `mtgsim/src/state/game_state.rs:249` — scope the "between them the gate is
  sound" claim, per `rb-review.md` I9, to "sound until Layer 1 or Layer 3 exist".
- `plans/replacement-architecture.md` §9 — RC-4's bucket list, per §5.1.

When `double-faced-cards` lands: delete `plans/references/copy-census.py` if §2 has no remaining
customer.
