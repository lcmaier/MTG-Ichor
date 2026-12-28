# CR Coverage Audit — what the plan cannot express

**Status: the instrument changed on 2026-08-31.** Pass A swept the frozen CR
for *dark* rules — ones nobody had examined — and came back with **zero
facts** across 199 families. It was not useless; it found its own generator
(§1). But it searched the wrong space, and this document is now the method
that replaces it: a **type-surface audit**. For each fact-bearing type, ask

> **What can the CR require in this area that this type cannot represent?**

`codebase-state.md` → "Was the critical path complete?" is the parent; this is
that detector made systematic. **Baseline:** `MTG-Rules/versions/tmnt.txt`,
frozen, effective 2026-02-27. The freeze is what makes a result durable.

---

## 0. The budget

This document owns the **method**, the **calibration bar**, and the **register
of what the audit has found**. It is not a findings dump: a finding that needs
action goes to `codebase-state.md`'s Deferred Migrations or to an owning
architecture doc, and §5 keeps one line and a pointer.

Anything a query can derive does not belong here. That now includes every
denominator the old draft argued from — `specdb.py audit` and `orphaned` print
them on demand, and a number quoted in prose is a number that rots.

---

## 1. Why the darkness sweep failed — and the distinction that survives it

Six gaps motivated this audit. Measured against the corpus afterward:

| Gap | Corpus atoms | Dark? |
|---|---:|---|
| Cost modification (CR 601.2f, 118) | 20+ | no |
| Casting from a non-hand zone (CR 601, 607) | 20+ | no |
| "Can't" effects (CR 101.2, 614.17, 613.11) | 20+ | no |
| Copy effects (CR 707, 712, 708, 729) | 20+ | no |
| CR 601/607 linked abilities | 20+ | no |
| **Voting (CR 701.38)** | **0** | **yes** |

Five of the six were examined in 2026-04 and then **orphaned** — classified
correctly, scoped too narrowly, and never given an owner. A darkness filter
removes them *before the sweep starts*. Only voting was dark, and it is the
only one with no atom at all.

**Darkness and ownership are different questions, and the corpus fails at
both, in opposite directions.**

```
darkness    "has anyone *looked* at this rule?"   ->  audit --dark
ownership   "does anyone *own* it?"               ->  orphaned
```

Verified in the tree: `audit --dark` catches voting and misses the other five;
`orphaned` catches the five and misses voting, which has no atom to orphan.
**Neither query over the corpus catches both** — which is why neither is the
instrument. Only 1 of the 6 was found by a query at all; the rest came from a
person asking a concrete question.

**This is the transferable lesson**, and it generalizes past this project: a
coverage metric measures the corpus, not the engine, and a corpus can be wrong
by omission *or* by staleness. The derived worklist both queries emit is
gitignored — regenerate it, never commit it.

**What the failed pass did land**, and it was worth the sessions:

- **Two generator defects.** `parse_rule_mentions` read one of the three shapes
  the corpus writes verdicts in, and the family-collapse sibling test was a
  string prefix that no lettered subrule can satisfy (`613.4a` does not start
  with `613.4.`). Together they had `audit` counting *unread* verdicts as
  unexamined rules. Fixed; the parser learned the shapes rather than the corpus
  being rewritten to match a regex.
- **A third, in `normalize_phase`** — a literal backspace where `\b` was meant,
  so two flags were permanently false. Same failure mode: a regex that silently
  matches nothing and reports a confident number anyway.
- **Corpus verdicts** ratifying judgments the sessions already held, in a shape
  the parser can see (CR 103.6, 305.9, 309–315, 713, 717).
- **`specdb.py orphaned`**, the ownership half.

> **The long-form record is [PR #69](https://github.com/lcmaier/MTG-Ichor/pull/69),
> deliberately closed rather than merged.** It is the argument for the method
> this document just dropped, kept as remote documentation of a wrong turn.
> Do not reopen it.

---

## 2. The method — the type surface

All six motivating gaps share one shape: **a type or a function could not
express what the CR requires.**

| Gap | The surface that couldn't say it |
|---|---|
| "Can't" effects | `is_blocked` was a predicate over one enum |
| Copy effects | nothing produced a Layer 1 effect |
| Cost modification | `apply_cost_modifications` is a passthrough |
| Non-hand casting | `check_cast_legality` hardcodes `Zone::Hand` |
| Voting | `DecisionProvider` is four index-shaped methods |

That is the definition of a **fact** in `codebase-state.md`'s fact/feature
triage — and **facts live in types, not in rules.** Auditing 3,120 rules
searched a space facts do not occupy.

**The triage question, unchanged from the old §3.3:**

> If this rule is true, does an existing type need a new field, or does an
> existing assumption need to become false?

- **No** → a feature. One line, move on. Do not size it, do not count cards.
- **Yes** → a **fact**. Name the type, name the phases that would encode its
  absence, and give it an owner and a back-stop.

**A "yes" is rare by construction** — six in the project's history. A sweep
that escalates twenty rows has misread the question. The test is not "is this
unimplemented", it is "would implementing this later require *unbuilding*
something".

**The unit is the type *and the functions that gate on it*.** §3 is why: one of
the six is invisible at the field level.

**Two checks per fact, added 2026-09-24** after item 30's shape was fixed twice
in review (§4a):

1. **Recorded when it exists, on the path production takes.** A type with a
   track that could hold the fact does not count if production never fills it,
   and a fact that exists only for a moment has to be captured in that moment.
2. **Its shape survives the rules that watch it.** At least a copy (CR 707.10:
   what a copy keeps and what it doesn't get), a zone change (CR 400.7), a
   control change, a replacement (CR 614: the modified event, not the proposed
   one), and per unit against aggregate.

---

## 3. Calibration — run the question against what you already know

**A method that cannot rediscover the facts you already have is the wrong
method, and you stop rather than sweep with it.** This check is exactly what
the failed pass skipped: it never asked whether darkness would have caught the
gaps that motivated it, and the answer was no for all six.

Run 2026-08-31, before the sweep:

| Known fact | Surface | Rediscovered? |
|---|---|---|
| Provenance of an event | `ActionContext` | ✅ `new()` means "no resolution"; nothing names a source |
| Multi-component permanent (CR 729) | `PermanentState` | ✅ one `object_id` per entity |
| Counters off the battlefield (CR 122.1a/b) | `GameObject` vs `PermanentState` | ✅ `counters` is on the battlefield sidecar only |
| A second card face (CR 712) | `CardData` | ✅ flat, single-face struct |
| N-player from day one | `GameState.players`, APNAP | ✅ correctly reports **no gap** — already a `Vec` with `apnap_index` |
| **Casting from a non-hand zone** | `check_cast_legality` | ⚠️ **not at the field level** |

**Five clean, one refinement.** The last is the useful result:
`StackEntry.cast_from` already represents the fact *correctly* — the type is
fine and the **function** gating on it is not. Asking the question of fields
alone would have missed it. So the unit is the type plus its gatekeepers, which
is how §2's table was framed in the first place.

The method passes. It is also honest about its own reach: **it finds what a
type cannot say, not what a type says wrongly.** Reviews own the other half.

**Run again 2026-09-24, for §2's two checks**, against item 30 as it stood at
`7a7820c`, before PR #181 reshaped it. The run was blind: a subagent worked in a
worktree at that commit, was not told what #181 changed, and had the checks
without their examples. **It re-found both halves.** The copy leg found that
the cost decisions held inside `Option<CastFacts>` answer "was it kicked" or
"was it cast" wrongly for a copy of a kicked permanent spell, which is #181's
`CostChoices`. Check 1 with the per-unit leg found that a unit's source is gone
at `pool.add`, so capturing it at CR 601.2h is too late, which is item 33's
slot. The worktree had no CR, since `MTG-Rules/` is untracked, so the run cited
rules from quotes in the tree. Its other readings are in §4a.

---

## 4. The sweep

Per type: read it, read the CR sections describing what it models, answer the
question. Run 2026-08-31 over seventeen types; the re-sweep's rows (§4a) follow
the first table.

| Type | What the CR wants that it can't say | Verdict |
|---|---|---|
| `GameObject` | face-down state in a non-battlefield zone (foretell, CR 702.143) | feature — a flag, same shape as `is_token` |
| `PermanentState` | CR 729 components; counters elsewhere | **known facts**, already owned |
| `CardData` | a back face (CR 712) | **known fact**, phase `double-faced-cards` |
| `AbilityDef` | a trigger condition; activation restrictions (CR 602.5d); functioning zone (CR 113.6) | trigger condition is **critical-path item 6**; the rest additive |
| `GameAction` | `Sacrifice`, `Exile`, `LoseGame`, … | feature **by contract** — one arm per variant, `CLAUDE.md` |
| `ActionContext` | who caused a non-resolution mutation | **known fact**, threaded at RA |
| `ResolutionContext` | divided/distributed amounts per target (CR 601.2d) | feature — same shape as `x_value`, already precedent |
| `EffectiveCharacteristics` | several names (CR 201.2a) | near-miss, §5.2 |
| `Effect` | durational replacement (CR 614.3) | feature — named, phase RD |
| `EffectPrimitive` | the unimplemented half of CR 701 | feature by contract |
| `Cost` | tap/sacrifice a permanent *other than* the source | feature — additive variant |
| `DecisionProvider` | a vote (CR 701.38); a card name (CR 201.4) | near-miss, §5.2 |
| `ContinuousEffect` | CR 611.2c's locked set; CR 613.8 dependency | **no gap** — `ObjectSet::Fixed` is exactly 611.2c; 613.8 is critical-path item 7 |
| `StackEntry` | **what was spent to pay the costs** | **FACT** — §5.1 |
| `ManaPool` | non-fungible mana — CR 106.6 restrictions, grants, persistence | **no gap in the type** (T12b built it); the *gatekeepers* are unwired — Deferred Migrations item 33. **Corrected 2026-09-24:** true of the restricted track only; the plain pool production uses drops a unit's source at `pool.add` (item 33) |
| `PlayerState` | continuous effects on player values and rules (CR 402.2, 613.10–613.11); counter *kinds* on players (CR 122.1) | features — `backlog.md` §2.15, §2.16; probed by Winter, Misanthropic Guide |
| `Zone` | per-viewer visibility; object identity across zones; CR 729 merging | **no gap** — every demand already owned (§2.9, item 6's LKI, `merging-and-meld`). `is_public()` exists, unconsumed |

**The last three rows were not in the original fourteen — each arrived by
probe, all on 2026-08-31.** `ManaPool` from `o:"this mana"` (227 cards);
`PlayerState` from a single card — Winter, Misanthropic Guide, whose
maximum-hand-size clause is CR 613.11's own worked example; `Zone` swept
beside it to close the question. Each verdict is what §3's refined unit
exists for: a type can be complete while its gatekeepers are not, which a
field-level read cannot see.

**The list now states its criterion: every type `GameState` transitively
owns that stores rule-relevant state.** The remainder under it,
dispositioned rather than swept: `GameConfig` (already probed — item 32's
`DeckLimits` was its finding); `AttackingInfo`/`BlockingInfo` (the combat phases' design
owns the combat-restriction surface); turn structure (one gap, extra turns —
`backlog.md` §2.17; skips are replacement effects, CR 614.10); the
`GameState`-level designations (monarch, initiative — session 9b atoms,
filed at Phase 7 as D15's source-less triggers); and the `GameAction`/event
vocabulary, which grows by contract (`CLAUDE.md`). A new type joins the
sweep the day it joins `GameState`. Card-population probes stay on as the
standing check that the criterion holds — three ran, three earned their
keep. *That promise lapsed between `3c322e5` and 2026-09-24, while `GameState`
went from 28 fields to 52; §4a is the catch-up. `check_type_surface.py` now
holds it: a pull request that adds a field this document does not name fails
(§4b).*

**Rows added by the re-sweep (2026-09-24, §4a): pass 1, replacement; pass 2, triggers; pass 3, cost; pass 4, the rest.**

| Type | What the CR wants that it can't say | Verdict |
|---|---|---|
| `PermanentState` *(re-read: `cast`, `cost_choices`)* | an "as it enters" choice (CR 614.12a, 707.6) | feature — `backlog.md` §2.2 |
| `ResolvingObject` *(for the entry)* | — | **no gap** — carries CR 400.7d's facts and the cost decisions to an "enters with" before the permanent exists |
| `ReplacementEffectRegistry` | a chosen source (CR 609.7a); targets held across a move (CR 400.7) | **built** — `targets: Vec<ObjectOrPlayer>`, each carrying its epoch, and a chosen source is `SourcePattern.object`, an `ObjectRef` (main item 10, closed by CV-1b, #230) |
| the applied set (`rider_lineage`, the loop's `lineage`) | which replacement redirected an event, once it has been performed (CR 702.35a) | **FACT** — §5.4 |
| `EntrySelectionScope` | what an entry's zone change chose, after the batch (CR 614.14, 702.82b) | feature — `backlog.md` §2.2 |
| `PreventionAllocationScope` | — | **no gap** — CR 615.7, scoped to the batch |
| `EventWindow` / `EventRecord` | the act of a zone change an "instead" redirected (CR 614.6, 701.9c) | **FACT** — §5.4 |
| `PendingTrigger` *(pass 2)* | — | **no gap** — the controller (CR 603.3a), the def and the source's card are all taken as it triggers |
| `TriggerBinding` *(pass 2)* | the object a move made (CR 400.7e, 603.6c), which the `ZoneChange` record does not carry | item 177 |
| `LkiCapture`, `LookBackSnapshot` *(pass 2)* | a status (items 14, 15); a departed permanent's cost decisions (CR 603.4, 113.7a) | built in TR-4a, item 14 closed (`triggers-architecture.md` §3.11); the other classes are item 15's, TR-4c |
| the window (`EventWindow`) *(pass 2)* | the state just after a record's own batch, once a rider has run (CR 603.4, 603.6a) | item 175, sharpened |
| `StackEntry` *(pass 3: `trigger`, `mana_spent`)* | the objects that paid (CR 707.10, 400.7d); what a copy of it may keep (CR 707.10) | item 30's open half, sharpened; `copy-effects-architecture.md` §4.4 amended |
| `CastFacts`, `CostChoices`, `ManaSpent` *(pass 3)* | a count of payments (multikicker, replicate, squad) | feature: the record can repeat, and the CR 601.2b announcement cannot ask for a number |
| `ManaPool` *(pass 3, re-read)* | a unit's source; restrictions (CR 106.6, 107.4h) | item 33, as corrected above |
| `TargetInstance` *(pass 3)* | a target that left and came back (CR 400.7) | **built** — `ObjectOrPlayer` carries the epoch, compared at CR 608.2b (main item 10, closed by CV-1b, #230) |
| `ResolvingObject` *(pass 3)* | — | **no gap** — CR 110.2b's default controller and CR 400.7d's facts, carried past the entry's removal |
| `GameObject` *(pass 4: `timestamp`)* | — | **no gap** — CR 613.7d–e and 613.7m built |
| `PlayerState` *(pass 4: `counters`)* | a team's shared poison (CR 701.34b) | feature, Phase 9's Two-Headed Giant |
| `RestrictionRegistry` *(pass 4)* | a target that left and came back; the object a "for as long as" watches | the first **built**: a move ends every reference to the object (main item 10, closed by CV-1b, #230); the second item 17 |
| `DurationRegistry` *(pass 4)* | the object a resolution's "for as long as" watches (CR 611.2b) | item 17, sharpened |
| `TurnPlan`, `turn_queue`, `turn_rotation` *(pass 4)* | a proposed turn being an extra one (CR 614.10) | `triggers-architecture.md` §3.9 amended |
| `GameResult`, `starting_life` *(pass 4)* | a team's win; a seat's own starting life (CR 103.4b, 103.4e) | features, Phase 9's variants |
| an entry's kept LKI *(pass 4, planned)* | a source or bound object leaving a hand or the stack (CR 113.7a, 608.2h) | item 169, sharpened |
| `CostChoices` *(pass 4, re-read)* | the player a payment chose (CR 702.174a) | item 30, sharpened |

---

## 4a. The re-sweep — facts that exist at one moment (2026-09-24)

**Why it ran.** Item 30 recorded one fact, and PR #181 had to fix its shape
twice. A unit's source looked like a missing field and was really the pool's
representation (item 33). "Kicked" was stored as part of how the spell was cast,
but CR 707.10 copies it to a copy that was never cast (`CostChoices`, beside
`CastFacts`). The 2026-08-31 sweep had found item 30 and still called
`ManaPool` "no gap in the type", which is true only of a track production never
fills. §2's two checks and §3's second run come from that.

**Sized before reading.**
- **Types.** Everything `GameState` owns through its fields' types (struct,
  enum and alias definitions under `mtgsim/src`, without card files, binaries
  or `#[cfg(test)]`) comes to **170** types, against 96 at `3c322e5`.
  - §4's criterion keeps the **43 that record something about this game**.
  - The rest are 96 vocabulary types (card text as data: `Effect`,
    `TriggerDef`, `ReplacementDef`, the filters), 18 ids and keys, 10
    instruments and caches, and 3 recomputed on every read
    (`EffectiveCharacteristics`, `CopiableValues`, `Resolved`).
  - The 43 make **23 units**. Types already swept and unchanged since
    (`ContinuousEffect` and its registry, `Phase`) are out, and a sub-part is
    read with its parent. `rider_lineage`, which holds CR 614.5's applied set,
    counts as a unit though it is a field rather than a type. The 23 are 5
    re-reads, 3 types that predate the sweep but were never in it, and 15 new.
- **CR lines.** Seven phrases read one moment's past, counted with
  `grep -E '^[0-9]{3}\.[0-9]+[a-z]?\.? ' tmnt.txt | grep -ciE '<phrase>'`:
  "chosen" 102, "this way" 59, "as .* enters" 47, "was paid" 21, "was cast" 20,
  "last known information" 14, "was spent" 3.
  - Together they hit **242** of 3,120 rule lines.
  - 77 of those are CR 702 keywords, 12 are CR 614–616, 4 are CR 603, 11 are
    casting, cost and mana, 5 are CR 707, and 133 belong to no one subsystem.

That is large, so the owner split it into four passes: **replacement, then
triggers, then cost, then the rest**. **All four ran on 2026-09-24.**

**Pass 1: replacement (CR 614–616).** Card counts are Scryfall's
`total_cards` for `game:paper -is:funny`, with the query beside each number.

| Fact | Where it lives | Recorded when it exists? | The rules that watch it | Verdict |
|---|---|---|---|---|
| How a permanent enters: tapped, its counters and who puts them (CR 614.1c–d) | `EnterMods` on the entry proposal, then `PermanentState` | yes | a copy entering applies the copied "enters with" (707.5, CV) | no gap; announcing the counters is "Before Triggered abilities" item 17 |
| An "as it enters" choice: a color, a creature type, a player, an anchor word (614.12a, 614.12c) | **nowhere**: no slot in `EnterMods` or `PermanentState` | — | a copy entering makes its own choice, and a permanent that becomes a copy later has none (707.6); it leaves with the permanent (400.7); a control change keeps it | feature with a constraint, `backlog.md` §2.2 (CR 607.2d). 208 cards, `o:/as [^.]*enters[^.]*, choose/`, of which 192 read "chosen" |
| What an entry's zone change chose: the cards Sutured Ghoul exiled (614.14), the creatures a devourer ate (702.82b) | `EntrySelectionScope.chosen`, for one batch. `AuxiliaryMove.per_chosen` turns it into counters | **no**: it is gone when the batch closes | a copy that gains the pair links anew (614.14); the exiled cards are new objects (400.7) | feature, `backlog.md` §2.2. Sutured Ghoul is item 59, already reachable and wrong. 8 readers: `o:"devoured"` 6, plus the entry pair "the exiled cards" 2 |
| The effects that have already applied to an event (614.5) | `lineage` per member in the loop; `rider_lineage` during a rider | yes, and a modified event or a rider inherits it | 903.9b's exemption is built; 717.6's is in §5.2 | no gap, but it is dropped once the event performs, and the next two rows need it |
| **What an "instead" left behind: the act of a redirected zone change** (614.6, 701.9c) | `GameEvent::ZoneChange.cause` | **yes, since 2026-09-24**: `ZoneChangeTo` names only a destination and keeps the event's `cause`. Found as **no**: it wrote its own | the rulings on Rest in Peace, Leyline of the Void and Nephalia Academy say the card was still discarded; CR 616.1f's re-gather; `triggers-architecture.md` §4 matches a sacrifice or discard on `cause` | **FACT**: item 176, found reachable and wrong, **fixed 2026-09-24**. The item stays open, re-scoped to the record's three facets: what was done, who did it, and the next row |
| Which replacement redirected an event ("when this card is exiled this way", 702.35a) | nowhere, once the event has been performed | no | — | item 176's third facet. 61 cards (`kw:madness`). CR 615.13's version already has a shape: `DamagePrevented.by` ("Before Triggered abilities" item 16) |
| The damage a prevention effect prevented (615.5, 615.13) | `Rider.prevented`, read by `AmountExpr::DamagePrevented`; `PreventionAllocationScope` for the batch | yes | CR 615.13's unit is one application, which the rider's number already is | no gap. 35 cards read it through a rider (`o:"prevented this way"`); the trigger is "Before Triggered abilities" item 16 (TR-5) |
| A chosen source, "a source of your choice" (609.7a) | nowhere: `SourceFilter` is `ControlledBy` only | — | 400.7c | feature: an additive `SourceFilter` arm that holds the source's identity. 65 cards (`o:"source of your choice"`) |
| A resolution-created row's targets (Divine Deflection) | `RegisteredReplacementEffect.targets` | yes | **400.7**: a bare `ObjectId` finds a target that left and came back | **built** — `targets: Vec<ObjectOrPlayer>` (main item 10, sharpened with a fourth kind of reference, closed by CV-1b, #230) |
| The entering spell's cost decisions, read by an "enters with" before the permanent exists (kicked, sunburst) | `ResolvingObject.cost_choices` and `.cast` | yes: `cost_choices()` checks the resolving object first | a copy of a kicked spell enters kicked (707.10) | no gap since #181. §3's run raised it, reading the tree from before #181 |

**One fact, and it is §5.1's shape again:** the event keeps the fact's
*outcome* and loses the fact itself. Item 30's mana arrived as counts per type.
Here the redirected move arrives as `Exiled`. A redirected discard is still a
discard, and trigger cards read the act: `trigger-survey.md` table two counts
555 behind "sacrifices" and 436 behind "discards".

**Pass 2: triggers (CR 603, 113.7a, 608.2h).** The four records, the window
they are dispatched from, and the shapes `triggers-architecture.md` has
already planned for them.

| Fact | Where it lives | Recorded when it exists? | The rules that watch it | Verdict |
|---|---|---|---|---|
| The trigger's controller (603.3a) and its ability as it triggered (113.7a) | `PendingTrigger.controller`; `TriggerBinding.def`, cloned out of the effective list | yes, at the dispatch | a later control change or Humility changes neither | no gap |
| The event's facts: who, and how much (603.2c, 608.2c) | the records, by `EventId`; nothing prunes the log within a game | yes | one trigger per occurrence or per window (TR-1); "that many" sums the records | no gap |
| **The object a move made** (400.7e, 603.6c) | `TriggerBinding.subject`, the epoch **at dispatch**; the `ZoneChange` record has none | **no**: the move stamps it and the dispatch reads it later | a second move before the window's dispatch; a `OncePerEvent` "them" (59 cards) | item 177 |
| The appearance before a departure (603.10a) | `LkiCapture`, then `ZoneChange.lki`; `LookBackSnapshot` for survivors | yes (TR-1, TR-1b) | status built in TR-4a (item 14); the other two classes are item 15's (TR-4c) | no gap beyond those |
| **A source's last known information after it triggered** (113.7a, 608.2h) | planned: §6.1's `kept_lki`, typed `Lki`, which §3.11 widens; since #285 the LKI store | planned | **the cost decisions**: §3.11 carried `cast` only, and #181 moved kicked, bargained and evoked out of it. 72 "if it was kicked" triggers | item 169 sharpened; §3.11 amended |
| **The intervening "if" at the trigger** (603.4) | `settled_holds` when the window closes | **no**, for a window with a rider: the rider has run (615.5) | a rider that changes the condition; a rider's newcomer asked about an earlier record (603.6a) | item 175 sharpened |
| **"Do this only once each turn"** (603.2h) | planned: `action_taken_this_turn`, keyed by the ability | planned | **a control change**: the rule keys the gate on "its source's controller". 34 cards | §3.5, §6.4 and §7 amended |
| A state trigger's re-arm (603.8); "only once each turn" | planned: sets of `AbilityRef`, which carries the epoch | planned | a zone change resets both (400.7) | no gap |
| A delayed trigger's provenance and objects (603.7a–h) | planned: `DelayedTrigger` (§3.9) | planned: controller, source and refs as of the creating instant | refs by epoch, from the performed records | no gap, but the refs read item 177's missing field |
| A copy of a triggered ability (707.10b) | a clone of its `StackEntry`: identity, binding, frame | yes | counted as the same ability (§6.5) | no gap |
| Modes on a trigger (603.3c); a damage source's keywords from its LKI (702.2e, 702.15c, 702.80b, 702.90d) | `StackEntry.chosen_modes`, never written (item 31); `has_keyword`, live | — | — | owned: `backlog.md` §2.7 and §2.6 |

**Pass 2's findings are all one moment read at another.** Item 177 reads, at
the dispatch, the identity a move created. Item 175 reads, after the rider, a
condition the event met. The other two are planned shapes written before a
rule or a split reached them: CR 603.2h's "its source's controller", and #181's
cost decisions. None is reachable today.

**Pass 3: cost (CR 601.2, 118, 106–107, 707.10).** The facts a cast records,
where each lands, and what CR 707.10 lets a copy keep.

| Fact | Where it lives | Recorded when it exists? | The rules that watch it | Verdict |
|---|---|---|---|---|
| Who cast it, and from where (601.2a, 400.7d) | `StackEntry.cast_from` → `CastFacts.by`/`.from` | yes | a copy isn't cast (707.10); after it leaves, §3.11's frame | no gap |
| The mana spent, by type (601.2h, 400.7d) | `StackEntry.mana_spent` → `CastFacts.mana_spent` | yes, from `ManaPool::pay`'s return, on the plain pool production uses | a unit's source is item 33's; expend (700.14) is a `TurnSummary` field authored with its card, and the payment is on the entry when `SpellCast` dispatches | no gap |
| The cost decisions (601.2b, 118.8–9) | `StackEntry` → `CostChoices` | yes | a copy keeps them (707.10). Multikicker (19 cards), replicate (19) and squad (15) count payments: the `Vec` can repeat an entry, but the announcement cannot ask for a number. 702.152b and 702.157b's per-instance identity goes with the printed position | feature; no gap in the record |
| X (107.3m, 107.3h) | `x_value`, `StackEntry` → `PermanentState` | yes | a copy keeps it (707.10) | no gap |
| Targets, one entry per instance (601.2c, 115.3) | `TargetInstance` | yes | a target that left and came back (400.7) | **built** — `ObjectOrPlayer` carries the epoch (main item 10, closed by CV-1b, #230) |
| Modes (601.2b, 700.2) | `chosen_modes`, never written | — (nothing is modal) | a copy keeps them | owned: item 31, `backlog.md` §2.7 |
| **The objects that paid** (601.2h, 400.7d) | `PaymentPlan.sacrifices`, until the cast completes | **no** | a copy uses the original's (707.10); Fling reads one object's power from its LKI; convoke's objects never move | item 30's open half, sharpened: beside the cost decisions, a list of identities. 34 + 6 readers |
| **What a copy of the spell gets** (707.10) | planned: `spell-copies`'s "`StackEntry` clone plus a new `ObjectId`" | planned | a clone keeps `cast_from`, `mana_spent` and `controller`, and 707.10 gives the copy none of the original's | `copy-effects-architecture.md` §4.4 amended |
| **Storm's count** (702.40a) | planned: the history log's cast rows ordered before the spell's own | planned | a spell cast in response is not "before it"; 33 cards | `triggers-architecture.md` §3.10 amended |
| A mana unit's source; restrictions (106.6, 107.4h) | dropped by the plain pool at `pool.add` | no | per unit | owned: item 33, slot `mana-provenance` |

**Pass 3 files no new item.** Production records each cost fact at its own
moment. The one it does not record, the objects that paid, was already item
30's open half. The findings are planned shapes around those facts:
- `spell-copies`'s clone would keep three things a copy doesn't get (CR 707.10).
- Item 30's objects must sit with what a copy keeps, the same split #181 made
  for kicked (CR 707.10).
- Storm's count would be read at the wrong moment (CR 702.40a).

**The remainder, dispositioned.** 13 of the 25 fields added since `3c322e5`
hold no fact about the game:
- the five fast-path gates over printed abilities, which are indexes and fall
  under `CLAUDE.md`'s gate rule: `cost_modification_ability_sources`,
  `restriction_ability_sources`, `trigger_sources`,
  `off_battlefield_replacement_ability_sources`, `off_battlefield_trigger_sources`;
- the layer walk's cache, `layer_epoch` and `layer_memo`;
- three instruments nothing may branch on: `diagnostics`, `dispatch_audit`,
  `trace`;
- `nesting`, whose type `NestingGuards` guards the engine rather than a rule;
- two id allocators, `next_trigger_id` and `next_object_id`.

**Carried to pass 3 from §3's run, and answered there.** `spell-copies`'s clone would
keep `mana_spent`, and also `cast_from` and `controller`, so
`copy-effects-architecture.md` §4.4 is amended. The multikicker count is a
feature: `CostChoices.additional` can repeat an entry, and the announcement
cannot yet ask for one.

**Fixed on sight: nothing.** The one wrong answer, item 176, needs a design line
and an A/B because it changes whether a CR 616.1 prompt appears, so it is an
item rather than an entry on the fix list.

**Pass 4: the rest.** The six types §4 listed, and the CR lines no pass had
read. `GameState`'s declaration had not changed since `c2dbf99`, so the list
stood.

| Fact | Where it lives | Recorded when it exists? | The rules that watch it | Verdict |
|---|---|---|---|---|
| An object's timestamp (613.7d, 613.7e) | `GameObject.timestamp` | yes: `add_object` and `move_object` stamp it, and `attach` stamps it again | simultaneous arrivals, in APNAP order and each player's own (613.7m); turning face up, transforming (613.7f–g) | no gap: 613.7m is built (`engine::simultaneous_timestamps`), 613.7f–g are `roadmap.md` D3, and 613.7n rides LH-2 |
| A player's counters (122.1) | `PlayerState.counters` | yes, through `perform_action`'s counter arms (RE-5) | proliferate (701.34a); a team's shared poison (701.34b) | no gap for v1: Two-Headed Giant is Phase 9's |
| A resolution's "can't", with its duration and its "you" (101.2, 611.2a, 611.2c) | `RegisteredRestriction` | yes | a target that left and came back (400.7); "for as long as this creature remains on the battlefield" (Suncleanser) | the first **built**: a move ends every reference to the object (main item 10, closed by CV-1b, #230); the second the next row |
| **The object a "for as long as" watches** (611.2b) | nowhere: a resolution's row records `source: ctx.source`, the resolving stack object | **no** | a flicker ends it (400.7); leaving before the resolution means it never starts (Sower of Temptation's ruling); a change of control ends it for good (Dragonlord Silumgar's ruling, and suspend's haste, 702.62a) | **item 17, sharpened.** 78 cards, nearly all resolutions: `o:"for as long as ~ remains on the battlefield"` 27, `o:"for as long as you control ~"` 51 |
| When a row ends (514.2, 611.2a) | `DurationRegistry`'s two expiry hooks | yes, for the turn-scoped arms | a step- or phase-scoped duration (500.4, 500.5) | owned: `backlog.md` §2.12 |
| This turn's phases, and the natural rotation (500.1, 500.7, 500.8) | `TurnPlan`, `turn_rotation` | yes | a skipped turn advances the rotation, and an extra turn does not (614.10a, 500.7) | no gap; extra steps are `backlog.md` §2.17 |
| **A turn being an extra one** (500.7) | popped off `turn_queue` by `next_turn_taker`; not on `GameAction::BeginTurn` | **no**: gone before the proposal | "if a player would begin an extra turn" (614.10): Stranglehold, Ugin's Nexus, Gerrard's Hourglass Pendant, Trouble in Pairs (`o:"begin an extra turn"`) | **`triggers-architecture.md` §3.9 amended** |
| Which extra turn "that turn" is (500.7, 603.7) | planned: §3.9's `ExtraTurnId` | planned | a skipped turn fires nothing (614.10a; Alchemist's Gambit's ruling) | no gap. "During that turn" (Alchemist's Gambit, Kang the Conqueror) is a duration on the same id; Emrakul, the Promised End's "after that turn" waits for CR 722, controlling another player |
| The game's end (104) | `result`, beside `player_lost` | yes, by the performer or at the batch's settlement | 104.2a and 104.4a at settlement; 104.3f | no gap for v1. 104.3f is on `replacement-architecture.md`'s "Out of RE" list; a team's win and a draw for some players (104.2c–d, 104.3h, 104.4d–h) are Phase 9's |
| A player's starting life (103.4) | `starting_life` | yes | "your starting life total" (Exquisite Archangel) | feature: one number is right while every seat starts equal, as in every v1 format. Archenemy and Vanguard (103.4b, 103.4e) give a seat its own |

**Then the CR lines**, in two sets. Both start from §4a's base grep and drop
the sections passes 1–3 owned, `grep -vE '^(61[456]|603|10[67]|11[78]|60[12]|707)\.'`:
- **73 lines no pass had read:** "chosen", and none of the other six phrases.
- **137 lines passes 1–3 had read for their own subsystem only:** any of the
  other six.

**CR 702's 77 lines, 16 of the first set and 61 of the second, are keyword
breadth**, the way §6 retired `audit --dark`. The pass swept only a line that
names something an object or a player keeps, as 702.82b's "it devoured" and
702.138b's "escaped" do:
- gift's chosen opponent (702.174a): the last row of the next table;
- suspend's haste "until you lose control of the spell or the permanent it
  becomes" (702.62a): item 17's control leg;
- cipher's encoding, which survives a change of control (702.99c): a linked
  record, `backlog.md` §2.2;
- tribute's "if tribute wasn't paid" (702.104b): an entry's own fact, §2.2;
- soulbond's pair, which ends with either creature's control, type or zone
  (702.95a): §2.6;
- a foretold or a plotted card (702.143c, 702.170d): §4's first row's flag,
  plus the turn it happened, carried into the cast at 601.2a because the spell
  is a new object;
- morph's and disguise's X (702.37f, 702.168e): `PermanentState.x_value`,
  written by the action that turns the permanent face up (`face-down-and-morph`).

**Combat (508, 509) was re-read rather than swept**, since `combat-restrictions` and `combat-requirements` own its
restrictions. `AttackingInfo.target` records 508.1b's choice, and `is_blocked`
keeps 509.1h's "remains blocked". TR-5e put each declared attacker's
defender on the `AttackersDeclared` record (item 11). What 508.7a's "still
considered to have attacked" and 802.2a's "before it was removed from combat"
read is TR-5f's combat history, fed by that record and by removal from
combat's own (`triggers-architecture.md` §12, TR-5e's decision 9). A creature put onto the battlefield attacking (508.4) has no
record, and no card reads its target after it leaves combat (`o:"onto the
battlefield attacking" o:"defending player"` 0, `o:"removed from combat"
o:"defending player"` 0).

**The rest were owned already:** targets (115: `chosen_targets` holds the
announcement that 115.9a and 115.9c count; main item 10), modes (700.2: item
31), card names (201.4: `backlog.md` §2.4), who can see what (101.4a, 406.4:
§2.9), casting from other zones (400.7g–i, 715.3d: §2.3), a source of your
choice (609.7a: pass 1), split cards and prototype (709, 718: `CardData`'s
known fact), a departed player's last known information (800.4i: "Before
Commander" item 4), and setup and the casual variants (103.1, 103.2, 103.6b,
123, 717, 728, 800.5, 801, 805, 807, 810, 901). **One feature has no owner
yet:** 307.5a's "cast any time a sorcery couldn't have been cast" is a fact
about the cast, and `CastFacts` gains it with its first card (`o:"couldn't
have been cast"` 10, Necromancy among them).

The lines gave two facts. The first began as a lead pass 3 left: God-Eternal
Kefnet copies a revealed card, and if the card leaves the hand first, its
ruling says "you'll copy it using its last known information".

| Fact | Where it lives | Recorded when it exists? | The rules that watch it | Verdict |
|---|---|---|---|---|
| **The last known information of a source or a bound object that left a zone other than the battlefield** (113.7a, 608.2h) | planned: §6.1's `kept_lki`, written by `capture_lki`; since #285 the LKI store | **no**: that frames what leaves the battlefield, and TR-4 widens it to 603.10a's three classes only | a card revealed in a hand leaves before the trigger resolves (God-Eternal Kefnet's ruling); a spell is countered before its copy trigger resolves, and the copy is still made (Double Vision's and Galvanic Iteration's rulings); 603.10e's `IsCountered` look-back | **item 169, sharpened; `triggers-architecture.md` §6.1 and §3.11 and `copy-effects-architecture.md` §4.4, amended.** `(o:"when " or o:"whenever ") o:"copy that spell"` 70; with `"copy that card"`, 3 |
| **The player a payment chose** (702.174a) | nowhere: `CostChoices.additional` holds the cost definitions paid | **no** | a copy of the spell keeps the opponent, and a permanent that enters as a copy does not (Into the Flood Maw's ruling), which is CR 707.10's side | **item 30, sharpened.** `kw:gift` 25. Behold's objects (701.4, `o:"behold"` 24) join the list |

**Three of pass 4's four findings are the re-sweep's shape again**: a fact
that exists at one moment and is read later from a place that does not hold
it. The object a "for as long as" watches is known at the resolution and never
written down. A turn's being an extra one is known when the queue is popped,
and gone by the proposal. The player a payment chose is gone when the cast
completes. The fourth is pass 2's shape: a planned frame, written before the
rule that reads it from every zone reached it. None is reachable today.

**The follow-up list**: three wrong citations, small enough to fix on sight.
All but one sit in `src/` comments, so they wait for a code PR, and the one in
a plan (main item 18) goes with its twin in the source. **All three were fixed
in item 176's PR (2026-09-24)**, the first code PR after the sweep.
- `PlayerState.counters`' doc says CR 613.7c timestamps counters on objects.
  The rule says "an object or player". Its conclusion, that no layer reads a
  player's, stands.
- Six CR 103 citations in `src/` are one off against `tmnt.txt`. The starting
  life total is 103.4, not 103.3 (`game_state.rs:373`, `types/effects.rs:119`,
  `resolve.rs:2020`). Opening hands are 103.5, not 103.4 (`turns.rs:51`). The
  starting player is 103.1 and their first turn 103.8, not 103.7
  (`game_state.rs:329`, `game.rs:118`).
- `remove_from_combat`'s doc (`game_state.rs:1467`) and main item 18 cite CR
  506.4b for "remains blocked", which `tmnt.txt` puts in 509.1h. The quoted
  wording is an older CR's.

---

## 4b. `GameState`'s fields, and where each was read

`plans/check_type_surface.py` fails a pull request whose `GameState` holds a
field this document does not name: §4's promise, made a gate on 2026-09-24 at
the owner's call. A field is named here once §2's question has been asked of
it, beside the pass that asked or the reason it holds nothing. The list itself
is derivable; where each name was read is not, and the gate needs the names.

- **The 26 fields `GameState` had at `3c322e5` and still has**, under §4's
  first table and the remainder it dispositioned: `objects`, `players`,
  `stack`, `stack_entries`, `resolving`, `battlefield`, `exile`, `command`,
  `turn_number`, `active_player`, `priority_player`,
  `phase`, `combat_had_attackers`, `blockers_declared`,
  `blocker_damage_divisions`, `dealt_first_strike_damage`, `next_timestamp`,
  `player_lost`, `skip_first_draw`, `continuous_effects`,
  `replacement_effects`, `replacement_ability_sources`,
  `next_zone_change_epoch`, `last_sba_check_epoch`, `events`, `rng`. The
  re-sweep read several again; §4's second table says which.
- **The 25 added since**, by the pass of §4a that read them:
  - pass 1: `entry_selection`, `prevention_allocations`, `rider_lineage`;
  - pass 2: `pending_triggers`, `look_back_snapshots`, `lki_captures`;
  - pass 4: `restrictions`, `turn_plan`, `turn_queue`, `turn_rotation`,
    `result`, `starting_life`;
  - no fact about the game (pass 3's remainder): `cost_modification_ability_sources`,
    `restriction_ability_sources`, `trigger_sources`,
    `off_battlefield_replacement_ability_sources`, `off_battlefield_trigger_sources`, `layer_epoch`,
    `layer_memo`, `diagnostics`, `dispatch_audit`, `trace`, `nesting`,
    `next_trigger_id`, `next_object_id`.
- **Added by TR-2a (2026-09-24)**, each asked §2's question as it landed:
  - `history`, which moved onto `PlayerState` in #186's review: every
    player's "this turn" quantities, one row per turn, recorded as each
    record is dispatched and read by the `Condition` history leaves. Each
    fact is counted on the row of the one player the record names
    (`triggers-architecture.md` §3.10). CR 103.5's opening hands are drawn
    in turn 0, which has no row.
  - `action_taken_this_turn`: CR 603.2h's gate, recorded by the resolution
    that takes the action and keyed by the ability and its controller, since
    the rule reads "its source's controller" (§3.5).
  - `triggered_this_turn`: "triggers only once each turn", recorded as the
    dispatcher queues the ability (Elvish Warmaster's ruling).
  - `resolutions_this_turn`: CR 603.7h's count, recorded off each
    `AbilityResolved` and keyed by the ability, not by its controller
    (Ashling the Pilgrim's ruling). All three end as the next turn begins.

  Lifelink's gain adds no field: each batch sums its own members' damage per
  source and proposes the gains before it closes (CR 702.15e; #186's review
  round 2).
- **Added by A6g's playable PR (2026-10-02)**, asked §2's question as it
  landed: `decision_log`, the writer a client attaches to be handed every
  answer the game gets and the passes the engine makes itself
  (`state::decision_log`). An observer's handle, as `trace` is: it holds no
  fact about the game, nothing branches on it and a clone has none, so there
  is nothing in it for the CR to require.
- **Added by SU-4, the replay (2026-10-03)**, asked §2's question as it
  landed: `stopped`, set when a provider stops a run of the game
  (`Game::until_stopped`) and read by every run entry, which refuses to
  continue it. A fact about the run and not the game: the board is the
  prompt's, no rule reads it, and there is nothing in it for the CR to
  require.
- **Added by TR-3a (2026-10-07)**, each asked §2's question as it landed:
  - `extra_turn`: the CR 500.7 extra turn the turn in progress is, by its
    queue entry's id, taken from `GameAction::BeginTurn`, where CR 614.10's
    "would begin an extra turn" reads it (pass 4's finding above). "During
    that turn" (Alchemist's Gambit) is a duration over the same id and needs
    no other fact; CR 500.7's extra turns for several players are an id
    each.
  - `delayed_triggers`: CR 603.7's registry. Each entry holds what CR
    603.7d–g fix as it is created (its source by identity, its controller,
    the creating ability, X), when it was created (603.7a), the turns it
    may trigger in, and, once its source has left, the frame the source left
    with (CR 113.7a's last known information). Since TR-3b it also names
    what its creator's instruction acted on (`Referred`, CR 603.7c,
    `Effect::Remember`); a reflexive trigger's window (603.12) is TR-3c's.
  - `next_extra_turn_id` and `next_delayed_trigger_id`: the counters the
    two ids come from; no fact about the game.
- **Added by TR-3b (2026-10-08)**:
  - `until_returns`: CR 610.3's returns waiting for their events, which are
    one-shot effects and no triggered abilities, so they are not on
    `delayed_triggers`. Each holds its event, a `TriggerEvent` the trigger
    matcher reads; the ability's source and any target the event refers to,
    by identity; what the exile moved, by identity, with its previous zone;
    and whose control a returned permanent enters under (610.3c). 135
    printed "until" exiles wait for a leaving (`o:/until .* leaves the
    battlefield/`), and Palace Jailer's for a monarch, so the event is not a
    leaving by type (#234's review).
- **Added by the TR-3b dev GUI PR (2026-10-09)**:
  - `next_until_return_id`: the counter a return's `UntilReturnId` comes
    from, which a client keeps a waiting return by; no fact about the game.
- **Added by TR-4c (2026-10-15)**:
  - `newcomer_trigger_sources`: a fast-path gate over printed abilities, the
    off-battlefield map's sibling for an object whose every trigger is on itself
    moving, which only the window that moved it can trigger; an index, no
    fact about the game, under `CLAUDE.md`'s gate rule as the five above.
- **Added by TR-4d (2026-10-15)**:
  - `control_effects_at_last_sweep`: whether a control-changing effect
    existed at the last control sweep, the sweep's gate beside the
    registry's `any_control_changing`, so control going back as the last
    such effect ends is still announced. A fact about the sweep, not the
    game: what changed hands is per permanent, on
    `PermanentState.announced_control` (CR 603.10d's "from")
    (`triggers-architecture.md` §12, TR-4d).
- **Changed by TR-5f (2026-10-17)**:
  - `history`, the game's own: TR-2a's three "this turn" sets,
    `action_taken_this_turn`, `triggered_this_turn` and
    `resolutions_this_turn`, moved from `GameState` into
    `state::history::GameHistory`, with the combat's rows beside them: what
    each existence did in each combat of a round, a declaration's attack or
    a removal from combat, which "attacked this turn" and CR 508.5's
    "defending player" read (`triggers-architecture.md` §12, TR-5f).
  - `combat_had_attackers`, renamed from `attacks_declared`: CR 508.8's
    "declared as attackers or put onto the battlefield attacking".
  - `settled_layer_epoch`: the layer epoch the last settlement of the
    layers' consequences read (`engine::layer_settlement`), its gate. A fact
    about the settlement, not the game, like `control_effects_at_last_sweep`.
- **Added by TR-5d (2026-10-19)**:
  - `lethal_damage_left`: CR 120.10's lethal damage for the batch being
    performed, each creature or planeswalker its damage is dealt to and how
    much more is lethal, taken before any member performs and spent by each
    `DealDamage`, so a record carries its share of the event's excess. Empty
    outside a batch, saved for a nested one as `prevention_allocations` is.
    A battle's lethal amount is its defense, which joins with CR 120.3h's
    counters (`backlog.md` §2.23); nothing else in CR 120.10 is unasked.
- **Added by TR-5g (2026-10-20)**:
  - `trigger_multiplier_sources`: the printed leg of CR 603.2d's count, a
    fast-path gate over the permanents a multiplier is printed on, the
    granted and copied legs being the registry summary's flags; an index,
    no fact about the game, under `CLAUDE.md`'s gate rule as
    `cost_modification_ability_sources` is.
  - `tokens_being_created`: the definition each token of the creation
    being performed was made from (CR 111.2, 701.7a), which its
    `TokenCreated` record carries, after any replacement substituted
    another. Empty outside a creation, saved for a nested one. CR 111.13's
    copy of a permanent spell is no creation and has no row; CR 707.2's
    token copies (`token-copies`) will make their definition from the copiable values,
    which a row can hold as it holds any other.
- **Added by CL-1 (2026-10-21)**:
  - `arrivals_since_last_sba_check`: what CR 704.5d and 704.6d can match since the last
    state-based check, each object by the existence that arrived (CR 400.7):
    a token arriving anywhere but the battlefield, a commander arriving in a
    graveyard or exile. CR 704.5d reads any token outside the battlefield
    however it got there, so both doors into a zone note one; CR 704.6d's
    "put into that zone since the last time state-based actions were
    checked" is the list's own window. A rule that reads another arrival is
    a new filter at the doors (`clone-architecture.md` decision 5).
  - `tokens_off_the_battlefield` (`board-scale`): CR 108.2b's token isn't a card, so a
    zone's lists hold none and every list reader is a card reader; this is how
    `zone_ids_ordered` still finds one in its zone until CR 704.5d ends it.
    `last_sba_check_epoch` stays, in a debug build only, as the window the
    old walk's assertion reads.
- **Added by `last-known-information-store` (2026-10-24)**:
  - `lki_store`: CR 113.7a's last known information, one entry per
    existence that has ended with its move framed (CR 400.7), kept for the
    game and keyed by object (`triggers-architecture.md` §3.11). It holds
    what each `Lki` holds, so what the CR can require that it cannot is the
    body's gap, not the store's: CR 400.7d's facts about how a spell was
    cast, which §3.11 leaves out until a leaf reads mana spent. A move
    nothing reads is not framed, which no rule asks about later.
- **Added by the item 6 audit's close (2026-10-30)**:
  - `replacement_counter_holders`: the permanents holding a shield, stun or
    finality counter (CR 122.1c/d/h), which the replacement gather reads in
    place of every permanent's counters. An index over `Counters`, no fact
    about the game, under `CLAUDE.md`'s gate rule as the five above; kept by
    the counters' only writers, all in `state/`.
- **Changed by the item 6 audit's close (2026-10-30)**:
  - `replacement_ability_sources`: an `IdMap` from each printed source to
    the kinds of proposal its replacement abilities can answer from the
    battlefield (`GameActionKindMask`), where it was a set. Still an index.

---

## 4c. Concepts and their owners

§2's question asks what a type cannot say. This section asks a second one of
every type the game holds: **which CR concept does each field hold, what does
the CR key that concept by, and which one holder owns it?** Last known
information sat in about twenty fields, each kept by the reader that needed
it, before #285 gave it one store keyed by existence; nobody had asked the
question of data, only of functions
(`engineering-practices.md#key-a-concept-before-storing-it`). The census ran
once, at `concept-census-and-register` (2026-10-24); this register is its
result, and `check_type_surface.py` keeps it true.

**Where it reads.** The types `GameState` holds, transitively, and
`GameAction`'s proposals, which carry values through the replacement
pipeline. It stops at what a card's text says, since a field there is a
word on a card and not a fact about a game, and at a borrow, which views a
value held elsewhere:

**Stops at:** `CardData`, `AbilityDef`, `TriggerDef`, `ReplacementDef`,
`RestrictionDef`, `CostModificationDef`, `TokenDefinition`, `DelayedTriggerTemplate`,
`TriggerMultiplierDef`, `Effect`, `ObjectFilter`, `Condition`, `Cost`,
`AmountExpr`, `TriggerEvent`, `TriggerSubject`, `EffectRecipient`,
`EffectPrimitive`, `EventPattern`, `Rewrite`, `ObjectSet`, `PlayerSet`, `PlayerRef`,
`GameActionTemplate`, `EnterModsTemplate`, `EntryCopyTemplate`,
`EntryCountersTemplate`, `TemplateAmount`, `ObjectOrPlayerFilter`,
`SourcePattern`, `ZoneChangePattern`, `HistoryCount`, `TriggerCondition`,
`CostSubject`, `ManaCost`; and at an observer's handle, which nothing in a
game branches on: `TraceHandle`, `RecorderHandle`, `DecisionLogHandle`,
`Diagnostics`, `DispatchAudit`.

**The rule** (decided at the census's review, 2026-10-24): one holder per
key, with no exception. A record's values are keyed by its event, so a
record keeping "who controlled it when it was countered" is that event's
holder, not a copy of the controller now. A handle to the owner's own
immutable value (an `Arc` clone of it) is a key. A key must be the CR's
key: an `ObjectId` where the concept is keyed by existence is a **narrow
key**, a finding of its own.

**How an entry reads, and what the gate checks.** Each concept below is a
heading, its CR rule, its key, and a **Query:** the rule that finds its
holders, either a type of its own (`type \`Lki\``) or a shared type and a
word in the field's name (`type \`PlayerId\` named \`owner\``). Each holding
type is a bullet, with a count where it holds more than one, and its role.
The gate runs every query over the types above and fails a type that holds
a concept its entry does not list, or a count that differs, in either
direction. It never reads a field's name for the count, so a renamed field
passes; a type renamed, or a holder added or removed, is a line to change
here.

### The concepts

Roles, as §4c's rule names them: *owner*; *moment*, a frame of the concept
at a moment the CR names, keyed by that moment (a record's event, a batch);
*hand-over*, a holder that has the value only until it passes it on, so one
holder has it at a time; *key*; and *copy*, a second holder for the same key,
each copy pointing at the item that owns its fix. The census's findings are
§5.5.

#### An object's existence
CR 109.1, 400.7. **Key:** the object and the zone change that made it, an
`ObjectRef`. **Query:** type `ZoneChangeEpoch`
- `GameObject` — owner: the existence the object is now.
- `ObjectRef` — key: the key itself.
- `GameEvent` — moment: `ZoneChange.new_epoch`, the existence a move made
  (CR 400.7e). The existence that left is its `DepartedObject`'s, the frame's or
  the unframed pair's (item 320, #289); every other record names each of its
  objects by an `ObjectRef` (item 328, `record-existences`), but the
  combat's `AttackTarget`, whose holders are under Combat.
- `GameState` ×2 — none: the epoch allocator, and a debug build's window
  for the state-based check's old walk.

#### Owner
CR 108.3. **Key:** the object, for its whole life. **Owner:** `GameObject`.
**Query:** type `PlayerId` named `owner`
- `GameObject` — owner.
- `LkiBody` — moment: the owner of an ended existence, which the object store
  loses at CR 704.5d and 800.4a.
- `GameEvent` — moment: `TokenCreated.owner`, CR 111.2's creator. A move's
  owner is its `DepartedObject`'s, and a kept move's its frame's (item 319, #289).
- `DepartedObject` — moment: an unframed departure's owner, which no frame holds.
- `DelayedTrigger` — hand-over: its source's owner, written once from
  `owner_of` as the entry is made, since a source can leave the store
  unframed before the entry reads it (item 247's T12, kept at #289).
- `UntilReturn` — hand-over: as `DelayedTrigger`'s; a return is no keeper.

#### Controller
CR 108.4, 110.2, 113.8, 603.3a, 613.1b. Several concepts share the word,
each with its own key: an object's controller, the layer walk's Layer 2
output; who put a permanent onto the battlefield (CR 110.2); a stack
object's; a triggered ability's while it waits; an effect's, as its source's
controller when it was created. **Query:** type `PlayerId` named `controller`
- `EffectiveCharacteristics` — owner: an object's controller now (Layer 2).
- `PermanentState` — owner of who put it onto the battlefield (CR 110.2),
  Layer 2's input. The controller the last control sweep announced is its
  `AnnouncedControl`, held once, in its frame when it kept one (item 324).
- `StackEntry` — owner: a spell's or ability's controller on the stack.
- `ResolvingObject` — owner: CR 110.2b's default controller, the player who
  put the resolving spell onto the stack.
- `PendingTrigger` — owner: a waiting trigger's controller (CR 603.3a).
- `DelayedTrigger` — owner: CR 603.7d–g's controller, fixed as it is created.
- `ContinuousEffect` — owner: the effect's controller, locked at its creation.
- `RegisteredReplacementEffect` — owner: as `ContinuousEffect`'s.
- `RegisteredRestriction` — owner: as `ContinuousEffect`'s.
- `UntilReturn` — owner: the exile's controller (CR 610.3c).
- `Rider` — hand-over: the replacement effect's controller (CR 615.5), from
  the instance that queued it to the effect it runs; it waits on `GameState`
  only while an entry's moves are decided (#294).
- `GameAction` ×2 — hand-over: the controller an entering permanent or token
  enters under, until the entry writes it.
- `StoredRunFrame` — none: the layer memo's key on a run's frame, a proposal's
  controller, read at its epoch and never past it.
- `ResolutionStamp` — moment: the resolving object's controller, as the event
  it caused happened.
- `RowFact` — moment: the controller of what targeted, as it targeted.
- `GameEvent` ×10 — moment: each record's own. A countered spell's and a
  control change's "from" are their frames' (item 319, #289).

#### Characteristics at a moment
CR 109.3, 613.1. **Key:** an existence and a moment. **Owner:** the layer
walk, which computes an object's characteristics now and keeps no history.
**Query:** type `EffectiveCharacteristics`
- `StoredFrame` — none: the layer memo's cache of a frame now, keyed by the
  epoch it was computed at and never read past it.
- `StoredRunFrame` — none: the same, a run of tokens' CR 614.12 frame.
- `LkiBody` — moment: an ended existence's, or a survivor's before an event.
- `RowFrame` — moment: a history row's object as the event left it.
- `AnnouncedControl` — hand-over: `Frame`, the frame as the last control
  sweep read it, until a change's record takes it; its controller is the one
  announced (item 324).

#### Last known information and frames before an event
CR 113.7a, 603.10a, 608.2h. **Key:** an ended existence, or (event,
existence) for a survivor's frame from just before an event, or (batch,
existence) for a survivor's list before a batch. **Owner:** the LKI store for
an ended existence; the record, or the snapshot, for the other two.
**Query:** type `Lki`
- `EndedExistences` — owner: the LKI store's entries, by existence.
- `GameEvent` ×6 — key for a source that left (`source_lki`) and a countered
  spell, handles to the store's own `Lki`; owner for a survivor's frame
  (`ControlChanged`, `SameZoneMove`).
- `DepartedObject` — key for a framed departure, a handle to the store's own
  `Lki`.
- `ObjectSnapshot` — owner: a survivor's frame before a batch.
- `RowFrame` — key: a handle to the store's or a record's `Lki`.
- `LkiCapture` — hand-over: the CR 603.10a frame taken before a batch
  performs, until the move files it in the store.
- `GameAction` ×2 — key: a proposal's handle to its source's frame.

#### Copiable values
CR 707.2, 707.5. **Key:** the copy effect, or the entering existence.
**Query:** type `CopiableValues`
- `EffectModification` — owner: a copy effect's captured values.
- `EnteredAs` — owner: what a permanent entered as a copy of.
- `EntryCopy` — hand-over: an entry's values until the permanent enters.

#### Timestamp
CR 613.7. **Key:** an object, for each zone it enters (CR 613.7d); an effect;
a kind of counter on a permanent (CR 613.7c). **Query:** type `Timestamp`
- `GameObject` — owner.
- `ContinuousEffect` — owner: the effect's.
- `CounterStack` — owner: the counters' of one kind.
- `GameState` — none: the allocator.

#### Zone
CR 400.1. **Key:** the object. **Owner:** `GameObject`; each zone's list
(`PlayerState`'s library, hand and graveyard, `GameState`'s stack, exile and
command zone) owns that zone's order (CR 401.4, 404.2, 405.2), and one
performer, `move_object`, writes both. **Query:** type `Zone`
- `GameObject` — owner.
- `StackEntry` — owner: the zone a spell was cast from (CR 601.2a).
- `CastFacts` — hand-over of `StackEntry`'s, kept by the permanent the spell
  became (CR 400.7d).
- `ObjectSnapshot` — moment: where a survivor was, before a batch.
- `UntilReturn` — owner: each exiled object's previous zone (CR 610.3).
- `GameAction` ×4 — owner: a proposal's zones.
- `GameEvent` ×6 — moment: each record's.
- `RowFact` ×5 — moment: each history row's.

#### Status
CR 110.5. **Key:** a permanent's existence. **Query:** type `TapStatus`;
type `bool` named `tapped`; type `bool` named `flipped`; type `bool` named
`face_down`; type `bool` named `phased_out`
- `PermanentState` ×4 — owner.
- `PermanentFacts` — moment: tapped, in an `Lki`.
- `EnterMods` — hand-over: the status an entering permanent will have (CR
  110.5b), until the entry writes it.
- `CopyAdditions` — hand-over: the status a copy exception replaced, which a
  later copy effect takes back (CR 707.9e).
- `GameAction` — owner: `ProduceMana.tapped_for_mana`, whether the mana came
  from tapping for mana (CR 106.12), the proposal's.
- `GameEvent` — moment: `ManaAdded.tapped_for_mana`, the record's.

#### Counters
CR 122.1, 122.2. **Key:** an existence or a player, and a kind. **Query:**
type `CounterKind`
- `Counters` — owner, a permanent's: `PermanentState`'s, read anywhere and
  changed only inside `state/`, where its writers keep
  `replacement_counter_holders`.
- `PlayerState` — owner, a player's.
- `PermanentFacts` — moment: in an `Lki`.
- `EntryCounters` — hand-over: the counters a permanent enters with (CR
  122.6a).
- `GameAction` ×2 — owner: a proposal's kind.
- `GameEvent` ×2 — moment: each record's.
- `GeneratedBy` — key: which counter's effect caused an event.
- `ReplacementInstanceId` — key: a counter's replacement effect (CR 122.1c).

#### Attachment
CR 301.5, 303.4, 701.3a. **Key:** the attachment's existence: it is attached
to one object. **Query:** type `ObjectId` named `attached_to`; type
`ObjectId` named `attached_by`; type `ObjectId` named `host`; type
`ObjectRef` named `host`
- `PermanentState` ×2 — owner, `attached_to`, and the host's end,
  `attached_by`, which "each Aura attached to it" reads; `GameState::attach`
  and `detach` write both, and item 322 checks that they agree.
- `PermanentFacts` ×2 — moment: both ends, in an `Lki`.
- `EnterMods` — hand-over: what an entering permanent will be attached to.
- `GameAction` — owner: a proposal's host.
- `GameEvent` ×3 — moment: each record's.
- `TriggeringEventObjects` — moment: a waiting trigger's event's.

#### Combat
CR 506.3–506.5, 508.1, 509.1. **Key:** a creature's existence, in the
combat. **Query:** type `AttackTarget`; type `AttackingInfo`; type
`BlockingInfo`; type `ObjectId` named `blocking`; type `ObjectRef` named
`blocking`; type `ObjectId` named `blocked_by`; type `bool` named `is_blocked`
- `PermanentState` ×2 — owner: what it attacks and what it blocks.
- `AttackingInfo` ×3 — owner of what it attacks and whether it is blocked
  (CR 509.1h), and the attacker's end of the blocks, `blocked_by`, written
  with the blocker's end by the declaration and each removal from combat:
  item 323 checks that they agree.
- `BlockingInfo` — owner of the blocks, from the blocker's end.
- `PermanentFacts` — moment: what it was attacking, in an `Lki`.
- `CombatExit` ×2 — moment: what it attacked or blocked as it left combat,
  the attackers it blocked by existence (item 328) and what it attacked as
  the combat's `AttackTarget`, by id, which no reader resolves later.
- `EntersAttackingCandidates` — owner: what an entering creature may attack
  (CR 508.4), the proposal's.
- `GameEvent` — moment: the declaration's.
- `RowFact` ×2 — moment: each history row's.

#### Marked damage
CR 120.6, 704.5h. **Key:** a permanent's existence. **Query:** type `u32`
named `damage_marked`; type `bool` named `damaged_by_deathtouch`
- `PermanentState` ×2 — owner: the damage marked, and whether a deathtouch
  source dealt any since the last state-based check.

#### Targets
CR 115.1, 601.2c. **Key:** a spell or ability on the stack and its instance
of "target". **Query:** type `Announcement`; type `TargetInstance`; type
`AnnouncedTargets`; type `ObjectOrPlayer` named `target`; type
`ObjectOrPlayer` named `targets`. An object or a player by reference is one
type for every role (item 291), so the field's name says which; a damage
record's is `recipient`.
- `StackEntry` — owner, through its `Announcement`.
- `Announcement` — owner: the effect's own instances, or for a modal effect
  each chosen mode's (item 413).
- `ChosenMode` — owner: the instances one chosen mode announced (CR 700.2c).
- `TargetInstance` — owner: the targets one instance chose, each with its share
  when CR 601.2d divided it.
- `RegisteredReplacementEffect` — hand-over: the targets of the resolution
  that made the row, which its rider reads once the stack object is gone.
- `ResolvingObject` — hand-over: the entry's, while the resolution has taken
  that entry off the game, so a resolving object still says what it announced.
- `GameEvent` — moment: the record's.
- `TriggeringEventObjects` — moment: a waiting trigger's event's, which
  the merge brought under the query.

#### A spell's or ability's choices
CR 107.3, 601.2b, 700.2. **Key:** the stack object, and through CR 400.7d the
permanent it became. **Query:** type `u64` named `x_value`; type `ChosenMode`
- `StackEntry` — owner of X.
- `Announcement` — owner of the modes chosen, each with its targets, written as
  they are announced and read as the effect resolves (`modes-chosen-and-resolved`,
  item 413).
- `ResolvingObject` — hand-over of X, to the permanent.
- `PermanentState` — owner: the X of the spell it was (CR 400.7d).
- `PendingTrigger` — owner: a delayed trigger's X, its creator's (CR 107.3n).
- `DelayedTrigger` — owner: as `PendingTrigger`'s.

#### Costs paid
CR 118.8, 118.9, 601.2h, 400.7d, 707.10. **Key:** the stack object, and
through CR 400.7d the permanent it became. **Query:** type `ManaSpent`; type
`CostChoices`; type `AlternativeCost`; type `AdditionalCost`; type `CastFacts`
- `StackEntry` ×2 — owner: the mana spent, and the cost decisions, one
  `CostChoices` as every later holder has (item 327).
- `CostChoices` ×2 — owner: the type itself.
- `ResolvingObject` ×2 — hand-over, to the permanent.
- `PermanentState` ×2 — owner: the spell it was (CR 400.7d).
- `CastFacts` — owner: the mana the spell it was spent.
- `LkiBody` — moment: an ended existence's.
- The objects that paid (CR 601.2h, 707.10) have no holder: item 30, slotted
  at `resolution-recipients-and-amounts`, makes `StackEntry`'s the owner.

#### Mana
CR 106.4. **Key:** a player. **Query:** type `ManaType`
- `ManaPool` — owner.
- `ManaAtom` — owner: a unit's type, in the pool's slow path.
- `GameAction` — owner: a proposal's.
- `GameEvent` — moment: the record's.

#### Life
CR 119.1, 103.4. **Key:** a player. **Query:** type `i64` named `life`;
type `i64` named `life_total`
- `PlayerState` — owner.
- `GameState` — owner of the starting life total, a concept of its own.

#### The turn a player's turn began
CR 302.6, 500.1. **Key:** a player. **Owner:** `PlayerHistory`, which
`GameState::begin_turn` alone writes. **Query:** type `u32` named
`last_turn_began`; type `u32` named `most_recent_turn`; type `u32` named
`previous_turn`
- `PlayerHistory` ×2 — owner of the turn a player's most recent turn began,
  which CR 302.6 measures against, and of the one before it, which "your
  last turn" reads on that player's own turn (item 326 removed
  `GameState`'s copy).

#### The turn a permanent entered, and control since
CR 302.6, 603.6. **Key:** a permanent's existence. **Query:** type `u32`
named `entered_battlefield_turn`; type `u32` named `entered_turn`; type `u32`
named `control_since_turn`; type `u32` named `control_began_turn`
- `PermanentState` ×2 — owner of the turn it entered, and of the turn control
  last moved, which seeds CR 302.6's clock (item 368).
- `EffectiveCharacteristics` — owner: control since, computed through Layer 2.
- `PermanentFacts` — moment: in an `Lki`.

#### Which record ended an existence
CR 400.7. **Key:** the existence. **Query:** type `EventId` named `left_at`

No holder: the departure record names the existence that left
(`DepartedObject`), and a remembered object is asked against the existence a
record names (item 321, #289). The two keepers' copies are gone.

### What no entry claims

Every holder in scope was read once at the census, and those no entry claims
hold no value another holder owns. `plans/references/concept-census.py
--unclaimed` lists them; they fall in five classes:

- **Keys**: ids, existences, events, batches and abilities' identities, each
  pointing at an owner. Each `ObjectId` was checked for a narrow key
  (`--narrow-keys`): the records' are item 320, and a registry row's source
  is item 17's.
- **What an effect or a cost does**, held by its own row or entry:
  `EffectModification`, `CharacteristicChange`, `TypeChange`, `PtValue`,
  `AdditionalCost`'s and `AlternativeCost`'s costs, a duration, a mana
  atom's restrictions and grants.
- **An event's own content**, which its record owns (decision 6): an amount,
  whether damage was combat damage, an act, the replacements that applied.
- **A count**: a history row's turn and combat, a tally, a stated count.
- **The engine's bookkeeping**: allocators, lengths and chunks of the shared
  stores, nesting guards, the layer memo's stamps, registry summaries and the
  fast-path gates' indices, which are derived from the board and say so.

## 4d. Words and their spellings

§4c asks of every field the game holds which concept it holds, and stops at
the types a card's text is written in. This section asks those types the
other question: **which word does each arm spell, and is that word spelled
anywhere else?** A card's text is written in roles (who an instruction acts
on, which player a filter names, what a trigger watches, how much), and each
role grew the words it needed a phase at a time, so "this object" came to be
spelled seven ways. A second spelling goes wrong when its readers disagree,
which is what main item 268 records of "that player". The census ran once,
at `vocabulary-census-and-register` (2026-10-26, #296), with
`plans/references/vocabulary-census.py`; this register is its result.

**Where it reads.** Every enum that §4c's **Stops at:** types hold,
transitively, through payloads and fields, stopping at the game's state and
the ids. Each reached enum is in one class below. The `words` class is the
entries under "The words", one per enum, a line per arm; every other class
spells no word for a thing, for the reason it gives.

**The rule** (decided at the census's review, 2026-10-26; narrowed at
`route-review`, 2026-10-29, its decision 4): a second spelling is folded
where it hides a hazard, one word read two ways (items 342 and 348), or
blocks a behavior ("target opponent", item 345). One spelling alone is not
a reason to sweep: #297 built those folds and was closed unmerged, the call
sites longer and the readers more generic, so their lines read **kept**. A
role holds the shared word type (`ObjectAntecedent` for an object, `PlayerRef` for
one player, `PlayerSet` for players a filter admits) where it answers
several of its words, and keeps its own arm where it answers one or is a
closed algebra (`Rewrite`'s payloads, `CLAUDE.md`'s growth contract).

**How an entry reads.** Each arm's line gives one verdict in bold: **owns**
(the one spelling of its word), **holds** (an arm wrapping a shared word
type), **kept** (a second spelling, with its reason), **folds** (a second
spelling, with the open item that folds it) or **not a word** (it names no
object, player or amount, with what it is instead). "The fields", below,
lines every field elsewhere whose type is a word type, the route by which
item 342's twenty arrived.

**A dated record, not a gate** (`route-review`, 2026-10-29, its decision 5).
`check_type_surface.py`'s third check held every arm and field to a line
here; with one spelling no longer swept, a line per arm the decks add is
upkeep that buys nothing, so the check is gone. The register is the census
of 2026-10-26, kept true where a fold lands or an item closes, and re-run
with `plans/references/vocabulary-census.py` when a design needs it.

### The classes

- **values** — a printed value, asked of a thing a word names:
  `ArtifactType`, `BattleType`, `CardType`, `Characteristic`, `Color`,
  `CounterKind`, `CreatureType`, `DungeonType`, `EnchantmentType`,
  `FlagKeyword`, `LandType`, `ManaGrant`, `ManaPersistence`,
  `ManaRestriction`, `ManaSymbol`, `ManaType`, `PersistenceExpiry`,
  `PhaseType`, `PlanarType`, `PlaneswalkerType`, `SpellType`, `StepType`,
  `Subtype`, `Supertype`, `Zone`
- **verbs** — an action or an event the CR names, owned by its chapter
  (`EventPattern` grows one arm per `GameAction` variant by contract):
  `AdditionalCost`, `AlternativeCost`, `AmountRewrite`, `CharacteristicChange`,
  `ColorChange`, `CopyException`, `Cost`, `CostChange`, `Effect`,
  `EventPattern`, `GameActionTemplate`, `GameRule`, `EffectPrimitive`,
  `PriorityAction`, `Restriction`, `Rewrite`, `RuleAction`, `SpecialAction`,
  `StateBasedAction`, `TokenSubstitution`, `TriggerEvent`, `TurnBasedAction`,
  `ZoneChangeAct`
- **facts** — a fact or a predicate asked of what a word names:
  `AttackOccurrence`, `BlockOccurrence`, `CostAnswer`, `CountIs`,
  `DestructionSourcePattern`, `DrawFilter`, `HistorySpan`,
  `LifeLossCausePattern`, `ObjectFact`, `PlayerFact`, `ReplacementKindFilter`,
  `TapStatus`, `TargetedBy`, `TriggerCondition`, `TurnFact`
- **settings** — how many, how often, how long, how rounded, which kind of
  ability: `AbilityType`, `ActivationRestriction`, `ChoiceSide`,
  `DelayedDuration`, `DelayedTurn`, `ExtraPhasesAfter`, `InherentAbility`,
  `ModalCount`, `Multiplicity`, `PatternFill`, `PickCount`, `ReflexiveForm`,
  `ReplacementClass`, `Rounding`, `TriggerLimit`, `TriggerOrigin`,
  `TriggerTier`, `Uses`, `OfferedNumbers`
- **keys** — a thing named by identity: `AttackTarget`, `ObjectOrPlayer`,
  `ObjectOrPlayerId`, `ReplacementInstanceId`
- **record** — the game's record and its observers, reached through a
  payload, which §4c reads: `Question`, `DecisionOption`,
  `CounterEffectKind`, `DepartedObject`, `Elision`, `EntersWith`, `ChosenPlayerRole`,
  `EventCause`, `GameEvent`, `GameRuleReplacement`, `GeneratedBy`, `Unasked`,
  `UnaskedAnswer`, `UnattachRoute`

### The words

#### `AmountExpr`
- `Fixed` — **owns** "a number printed on the card".
- `X` — **owns** "X" (CR 107.3).
- `CountOf` — **owns** "the number of [objects]", holding an `ObjectSet`.
- `CardTypesAmong` — **owns** "the number of card types among" (the Lhurgoyfs).
- `Plus` — **not a word**: arithmetic on another amount.
- `History` — **owns** "the amount of [what happened] in a span of turns".
- `AffectedManaValue` — **folds** into `ValueOf(Affected, ManaValue)` (item 269).
- `ThisObjectsPower` — **folds** into `ValueOf(ThisObject, Power)` (item 269).
- `ThisObjectsCounters` — **folds** into `ValueOf(ThisObject, Counters)` (item 269).
- `TriggerEventAmount` — **owns** "that many" on a triggered ability.
- `TriggerEventPower` — **folds** into `ValueOf(TriggerEventObject, Power)` (item 269).
- `TriggerEventToughness` — **folds** into `ValueOf(TriggerEventObject, Toughness)` (item 269).
- `TargetPower` — **folds** into `ValueOf(TargetOfInstance, Power)` (item 269).
- `TargetToughness` — **folds** into `ValueOf(TargetOfInstance, Toughness)` (item 269).
- `DamageDealtThisWay` — **owns** "the damage dealt this way".
- `ExcessDamageDealtThisWay` — **owns** "the excess damage dealt this way" (CR 120.10).
- `DiscardedThisWay` — **owns** "the cards discarded this way".
- `ReplacedAmount` — **owns** "that much" in a CR 615.5 rider.
- `Multiply` — **not a word**: arithmetic on another amount.
- `UnspentMana` — **owns** "the unspent mana you have" of one type.
- `DamagePrevented` — **owns** "the damage prevented this way" (CR 615.5).
- `StartingLifeTotal` — **owns** "your starting life total" (CR 103.4).

#### `ObjectAntecedent`
- `ThisObject` — **owns** "this object", the ability's source (CR 113.7).
- `TriggerEventObject` — **owns** "that creature", a trigger's participant (CR 608.2c).

#### `ChoiceScope`
- `ChoosersPermanents` — **owns** "a permanent of their choice", the chooser's own.

#### `Condition`
- `Player` — **holds** a `PlayerSet` and the fact asked of each player in it.
- `DefendingPlayer` — **folds** into `Player` over `PlayerSet::Player(DefendingPlayer(of))` (item 342).
- `SpellWasKicked` — **not a word**: a fact about the source's costs (CR 702.33d).
- `ModeChosen` — **not a word**: a fact about the modes chosen (CR 700.2).
- `AllOf` — **not a word**: a conjunction of conditions.
- `Not` — **not a word**: a negation.
- `HostMatches` — **kept**: the spellings read alike, so #297's fold into `ObjectMatches(ObjectAntecedent, ObjectFilter)` was retired with item 340 (`route-review`, 2026-10-29).
- `ThisObjectUntapped` — **kept** "this object is untapped": the feeds table reads it as entry state (`Condition::reads_entry_state`), which a general leaf would hide.
- `ThisObjectTapped` — **kept** "this object is tapped", for the same reason.
- `CounterCount` — **holds** an `ObjectAntecedent`.
- `ThisTurn` — **not a word**: a history count over this turn.
- `LastTurn` — **not a word**: a history count over the last turn.
- `SinceYourLastTurn` — **not a word**: a history count since your last turn.
- `ThisGame` — **not a word**: a history count over the game.
- `CounterCountReached` — **not a word**: CR 122.7's threshold of the source's counters.
- `ResolvedThisTurn` — **not a word**: how often this ability resolved this turn (CR 603.7h).
- `CostAnswer` — **not a word**: CR 118.12's answer to the action before.

#### `CopyDonor`
- `Chosen` — **holds** an `ObjectOrPlayerFilter`.
- `ThisObject` — **kept** "this object": `Rewrite`'s payloads are a closed algebra, each arm one the pipeline applies.
- `Host` — **kept** "enchanted creature", for the same reason.

#### `CopyRoles`
- `RecipientsCopyChosen` — **holds** an `ObjectOrPlayerFilter`.
- `ThisObjectCopiesRecipient` — **not a word**: which of two objects copies which (CR 707.4).
- `FilteredCopyRecipient` — **holds** an `ObjectFilter`.

#### `CostSubject`
- `Spells` — **holds** an `ObjectFilter`.
- `Itself` — **kept** "this spell": a cost effect's subject answers no other object word (CR 113.6d).

#### `DamageRecipient`
- `Any` — **kept**: the spellings read alike, so #297's fold into `ParticipantFilter` was retired with item 343 (`route-review`, 2026-10-29).
- `Player` — **kept**: the spellings read alike, so #297's fold into `ParticipantFilter` was retired with item 343 (`route-review`, 2026-10-29).
- `Object` — **kept**: the spellings read alike, so #297's fold into `ParticipantFilter` was retired with item 343 (`route-review`, 2026-10-29).

#### `DefenderFilter`
- `Player` — **kept**: the spellings read alike, so #297's fold into `ParticipantFilter` was retired with item 343 (`route-review`, 2026-10-29).
- `Permanent` — **kept**: the spellings read alike, so #297's fold into `ParticipantFilter` was retired with item 343 (`route-review`, 2026-10-29).
- `Or` — **kept**: the spellings read alike, so #297's fold into `ParticipantFilter` was retired with item 343 (`route-review`, 2026-10-29).

#### `DiscardChooser`
- `Affected` — **owns** "the discarding player chooses" (CR 701.9b).
- `AtRandom` — **not a word**: CR 701.9b's random discard.

#### `Duration`
- `UntilEndOfTurn` — **not a word**: a time (CR 514.2).
- `UntilYourNextTurn` — **not a word**: a time.
- `WhileThisObjectOnBattlefield` — **not a word**: a relation of time to the source.
- `WhileEnchanted` — **not a word**: a relation of time to the source's host.
- `WhileEquipped` — **not a word**: a relation of time to the source's host.
- `WhileYouControlThisObject` — **not a word**: a relation of time to the source's controller.
- `Indefinite` — **not a word**: no end (CR 611.2a).

#### `EffectRecipient`
- `NoneNamed` — **not a word**: an instruction that names nothing.
- `ThisObject` — **kept**: the spellings read alike, so #297's fold into `Object(ObjectAntecedent::ThisObject)` was retired with item 340 (`route-review`, 2026-10-29).
- `Controller` — **kept**: the spellings read alike, so #297's fold into `Player(PlayerRef::You)` was retired with item 341 (`route-review`, 2026-10-29).
- `Target` — **owns** "target [something]" (CR 115.1), holding an `ObjectOrPlayerFilter`.
- `Choose` — **owns** "choose [something]" (CR 608.2d), holding an `ObjectOrPlayerFilter`.
- `SameTargetInstanceAs` — **owns** "that target", an instance announced earlier (CR 115.3); a recipient refuses `ObjectAntecedent::TargetOfInstance`, its value-reading twin.
- `TriggerEventObject` — **kept**: the spellings read alike, so #297's fold into `Object(ObjectAntecedent::TriggerEventObject)` was retired with item 340 (`route-review`, 2026-10-29).
- `TriggerEventPlayer` — **kept**: the spellings read alike, so #297's fold into `Player(PlayerRef::TheEventsPlayer)` was retired with item 341 (`route-review`, 2026-10-29).
- `Referenced` — **kept**: the spellings read alike, so #297's fold into `Object(ObjectAntecedent::Referenced)` and `Player(PlayerRef::ReferredPlayer)` was retired with items 340 and 341 (`route-review`, 2026-10-29).
- `AttackedBy` — **owns** "the player or planeswalker it's attacking" (CR 506.3), holding an `ObjectAntecedent`.
- `DefendingPlayer` — **kept**: the spellings read alike, so #297's fold into `Player(PlayerRef::DefendingPlayer)` was retired with item 341 (`route-review`, 2026-10-29).
- `EachOf` — **holds** a `Players`, whose relation is a `PlayerSet`: "each opponent" acts on every player in it.
- `FilteredPermanents` — **kept**: the spellings read alike, so #297's fold into a constructor of `FilteredObjectsIn` was retired with item 344 (`route-review`, 2026-10-29).
- `FilteredObjectsIn` — **owns** "every object matching [a filter] in [zones]".
- `Host` — **kept**: the spellings read alike, so #297's fold into `Object(ObjectAntecedent::ThisObjectsHost)` was retired with item 340 (`route-review`, 2026-10-29).
- `AllOf` — **not a word**: a union of recipients, acted on at once (CR 608.2f).
- `ChosenBy` — **owns** "a [permanent] of their choice" as the effect applies (CR 608.2d), holding a `Choice`.

#### `EntersAttacking`
- `Chosen` — **not a word**: CR 508.4's choice by the controller.
- `Player` — **kept** "attacking that player" as an `EffectRecipient`: a player that is "target player" declares an instance of "target", which only a recipient can.
- `SameAs` — **holds** an `ObjectAntecedent` (CR 702.49c).

#### `EventRole`
- `Object` — **owns** the participant "the object the event is about".
- `DamageSource` — **owns** the participant "the source of the damage" (CR 120.1).
- `DamageRecipient` — **owns** the participant "the object dealt damage" (CR 120.1).
- `Attacker` — **owns** the participant "the attacking creature" (CR 508.1a).
- `Blocker` — **owns** the participant "the blocking creature" (CR 509.1g).
- `OtherCombatant` — **owns** the participant "the creature on the other side of a block".
- `Attacked` — **owns** the participant "the planeswalker or battle attacked" (CR 506.3).
- `Attachment` — **owns** the participant "the Aura, Equipment or Fortification" (CR 701.3).
- `Host` — **owns** the participant "the object it became attached to" (CR 701.3).
- `Target` — **owns** the participant "the object that became the target" (CR 115.1).
- `SpellOrAbility` — **owns** the participant "the spell or ability it became the target of".

#### `IdentityRef`
- `ThisAbility` — **owns** "this ability" (CR 603.7h's same ability).

#### `NamedPlayers`
- `Nobody` — **not a word**: no player named.
- `ReplacedEventsPlayer` — **folds** into `Players.named` naming the event's player, a rider's being its replaced event's player, since it reads a player by position (item 351).

#### `ObjectFilter`
- `All` — **not a word**: no criterion.
- `ByType` — **not a word**: a criterion on a card type.
- `BySubtype` — **not a word**: a criterion on a subtype.
- `BySupertype` — **not a word**: a criterion on a supertype.
- `ByColor` — **not a word**: a criterion on a color.
- `ByController` — **folds**: its `PlayerRef` becomes a `PlayerSet` (item 342).
- `PowerLE` — **not a word**: a criterion on power.
- `WithCounters` — **not a word**: a criterion on counters.
- `Token` — **not a word**: a criterion, CR 111.1.
- `ThisTurn` — **not a word**: a criterion on what the object did this turn.
- `ThisCombat` — **not a word**: a criterion on what it did this combat.
- `ByOwner` — **folds**: its `PlayerRef` becomes a `PlayerSet` (item 342).
- `NotThisObject` — **kept** "other than this object": a relation to an object ("another"), not a word for one.

- `And` — **not a word**: an intersection of criteria.
- `Or` — **not a word**: a union of criteria.
- `Not` — **not a word**: a complement.

#### `ObjectOrPlayerSubject`
- `Object` — **kept**: the spellings read alike, so #297's fold into `ParticipantFilter` was retired with item 343 (`route-review`, 2026-10-29).
- `Player` — **kept**: the spellings read alike, so #297's fold into `ParticipantFilter` was retired with item 343 (`route-review`, 2026-10-29).

#### `ObjectSet`
- `ThisObjectOnly` — **kept** "this object": a static's affected set answers only "this object" and "its host".
- `Filter` — **holds** an `ObjectFilter` and the zones it reads.
- `Fixed` — **owns** "the objects fixed as the effect began" (CR 611.2c).
- `Host` — **kept** "enchanted creature", for `ThisObjectOnly`'s reason.

#### `PerChosen`
- `Fixed` — **kept** "a number printed on the card", beside `AmountExpr::Fixed`: `Rewrite`'s payloads are a closed algebra (devour N, CR 702.82a).
- `Count` — **owns** "the number devoured this way".

#### `PlayerRef`
- `You` — **owns** "you" (CR 109.5).
- `Opponent` — **owns** "an opponent", one chosen as the instruction applies (CR 608.2d); its reading as any opponent in a filter moves to `PlayerSet::Opponents` (item 342).
- `Owner` — **folds**: read two ways, the source's owner in a filter and the owner of each object an instruction acts on, which the resolution row's `PlayerAntecedent` tells apart (item 348).
- `Player` — **owns** a player captured by id.
- `DefendingPlayer` — **owns** "defending player" (CR 508.5), holding an `ObjectAntecedent`.
- `AnyDefendingPlayer` — **folds** into `PlayerSet::DefendingPlayers` (item 342).

#### `PlayerSet`
- `Nobody` — **not a word**: no player.
- `You` — **kept** "you" as a set of one, beside `PlayerRef::You`: a relation in the family of `Opponents` and `Everyone`, and `Player(PlayerRef::You)` is refused (item 342).
- `Opponents` — **owns** "every opponent" (CR 102.2, 102.3).
- `Everyone` — **owns** "every player".
- `Fixed` — **owns** "the players fixed as the effect began".

#### `RetargetSpec`
- `ToEffectSource` — **kept** "this object": `Rewrite`'s payloads are a closed algebra.
- `ToHost` — **kept** "enchanted creature", for the same reason.
- `ToDamageSourceController` — **owns** "that source's controller", the replaced event's (CR 614.9).

#### `ReturnUnder`
- `Owner` — **kept** "its owner": CR 610.3c's owner is each returned object's, which no antecedent names.
- `You` — **kept** "under your control": with `Owner`, CR 610.3c's default and its one alternative.

#### `ObjectOrPlayerFilter`
- `Creature` — **kept**: the spellings read alike, so #297's fold into a constructor of `Permanent` was retired with item 344 (`route-review`, 2026-10-29).
- `Player` — **owns** "a player" as a candidate (`EffectRecipient::Target` owns "target"); it takes a `PlayerSet` for "target opponent" (item 345).
- `Any` — **owns** "any target" (CR 115.4), the CR's own name for its candidates.
- `Permanent` — **holds** an `ObjectFilter`.
- `Spell` — **owns** "a spell on the stack" as a candidate.
- `DamageSource` — **owns** "a source of damage", CR 609.7a's choice.
- `Another` — **kept** "another target", "any other target" (CR 601.2c, 115.4): a relation to the earlier instances in its scope, over any filter a player's among; it was `ObjectFilter::OtherThanInstance` until item 154.

#### `SourceFilter`
- `ControlledBy` — **folds**: its `PlayerRef` becomes a `PlayerSet` (item 342).

#### `TargetCount`
- `Exactly` — **kept** "a number printed on the card", beside `ExactAmount(Fixed(n))`: castability's `fewest()` reads it with no evaluator, at every priority.
- `UpTo` — **kept** "up to a printed number", for the same reason.
- `UpToAmount` — **holds** an `AmountExpr`.
- `ExactAmount` — **holds** an `AmountExpr`.

#### `TemplateAmount`
- `Fixed` — **kept** "a number printed on the card", beside `AmountExpr::Fixed`: `Rewrite`'s payloads are a closed algebra.
- `ReplacedAmount` — **kept** "that much", beside `AmountExpr::ReplacedAmount`, for the same reason.

#### `TriggerSubject`
- `ThisObject` — **kept**: the spellings read alike, so #297's fold into `Object(ObjectAntecedent::ThisObject)` was retired with item 340 (`route-review`, 2026-10-29).
- `Host` — **kept**: the spellings read alike, so #297's fold into `Object(ObjectAntecedent::ThisObjectsHost)` was retired with item 340 (`route-review`, 2026-10-29).
- `Filter` — **holds** an `ObjectFilter`.
- `Any` — **kept**: the spellings read alike, so #297's fold into `Filter(ObjectFilter::All)` was retired with item 340 (`route-review`, 2026-10-29).
- `Referenced` — **kept**: the spellings read alike, so #297's fold into `Object(ObjectAntecedent::Referenced)` was retired with item 340 (`route-review`, 2026-10-29).

### The fields

Every field or payload, outside the word entries above, whose type is a word
type (`PlayerRef`, `PlayerSet`, `ObjectAntecedent`, `ObjectFilter`, or an `Option`
of one), in a struct or enum the walk reaches: a role that names a word
through a field rather than an arm (widened at #296's handover, the owner,
2026-10-26). A tuple payload is `.0`. The same five verdicts; an `Option`'s
`None` asks nothing of its field.

- `AffectedSet.players` — **holds** a `PlayerSet`.
- `Players.relation` — **holds** a `PlayerSet`.
- `HistoryCount.players` — **holds** a `PlayerSet`.
- `HistoryCount.of` — **holds** an `ObjectFilter`.
- `Cost::Sacrifice.0` — **holds** an `ObjectFilter`.
- `Cost::Discard.0` — **holds** an `ObjectFilter`.
- `Cost::ExileFromGraveyard.0` — **holds** an `ObjectFilter`.
- `PlayerFact::ControlsPermanent.0` — **holds** an `ObjectFilter`.
- `PlayerFact::CardInGraveyard.0` — **holds** an `ObjectFilter`.
- `Pick.filter` — **holds** an `ObjectFilter`.
- `CopyException::If.0` — **holds** an `ObjectFilter`.
- `EventPattern::ZoneChange.object` — **holds** an `ObjectFilter`.
- `EventPattern::AddCounters.by` — **holds** a `PlayerSet`.
- `EventPattern::ProduceMana.source` — **holds** an `ObjectFilter`.
- `SourcePattern.filter` — **holds** an `ObjectFilter`.
- `AuxiliaryMove.filter` — **holds** an `ObjectFilter`.
- `TriggerMultiplierDef.abilities_of` — **holds** an `ObjectFilter`.
- `TargetedBy::Spell.0` — **holds** an `ObjectFilter`.
- `TriggerEvent::CastsSpell.spell` — **holds** an `ObjectFilter`.
- `TriggerEvent::IsCountered.spell` — **holds** an `ObjectFilter`.
- `TriggerEvent::AbilityTriggers.source` — **holds** an `ObjectFilter`.
- `EffectPrimitive::AddCounters.by` — **holds** a `PlayerRef`: the one player who puts the counters on.
- `EffectPrimitive::GetCounters.by` — **holds** a `PlayerRef`, the same.
- `EffectPrimitive::GainControl.to` — **holds** a `PlayerRef`: the one player who gains control.
- `Effect::Optional.chooser` — **holds** a `PlayerRef`: the one player who chooses.
- `Rewrite::EnterUnderControlOf.0` — **holds** a `PlayerRef`: the one player it enters under.
- `EntryCountersTemplate.by` — **holds** a `PlayerRef`: the one player who puts them on.
- `GameActionTemplate::DrawCards.player` — **holds** a `PlayerRef`: the one player who draws.
- `ObjectFact::DealtDamageTo.player` — **folds**: a filter, its `PlayerRef` becomes a `PlayerSet` (item 342).
- `TriggerEvent::ZoneChange.owner` — **folds**: a filter, its `PlayerRef` becomes a `PlayerSet` (item 342).
- `TriggerEvent::DrawsCard.player` — **folds**: a filter, as above (item 342).
- `TriggerEvent::PhaseBegins.whose` — **folds**: a filter, as above (item 342).
- `TriggerEvent::StepBegins.whose` — **folds**: a filter, as above (item 342).
- `TriggerEvent::TurnBegins.whose` — **folds**: a filter, as above (item 342).
- `TriggerEvent::GainsLife.player` — **folds**: a filter, as above (item 342).
- `TriggerEvent::LosesLife.player` — **folds**: a filter, as above (item 342).
- `TriggerEvent::EntersBattlefield.controller` — **folds**: a filter, as above (item 342).
- `TriggerEvent::BecomesTarget.controller` — **folds**: a filter, as above (item 342).
- `TriggerEvent::ActivatesAbility.player` — **folds**: a filter, as above (item 342).
- `TriggerEvent::CastsSpell.caster` — **folds**: a filter, as above (item 342).
- `TriggerEvent::IsCountered.caster` — **folds**: a filter, as above (item 342).
- `TriggerEvent::PlayerLoses.player` — **folds**: a filter, as above (item 342).
- `TriggerEvent::ShufflesLibrary.player` — **folds**: a filter, as above (item 342).
- `TriggerEvent::CountersPutOn.by` — **folds**: a filter, as above (item 342).
- `TriggerEvent::CountersRemovedFrom.by` — **folds**: a filter, as above (item 342).
- `TriggerEvent::ControlChanges.from` — **folds**: a filter, as above (item 342).
- `TriggerEvent::ControlChanges.to` — **folds**: a filter, as above (item 342).
- `TriggerEvent::CreatesToken.owner` — **folds**: a filter, as above (item 342).
- `TriggerEvent::Scries.player` — **folds**: a filter, as above (item 342).

---

## 5. Findings register

One line per finding, with a pointer to where it actually lives.

### 5.1 The fact — cost-payment provenance

**`StackEntry` records *that* a cost was paid, never *what paid it*.**
`chosen_alternative_cost` and `additional_costs_paid` hold the cost
*definitions*; both are written at cast and read by no production code. No
field anywhere records which mana was spent or which objects were spent.

Both are **destroyed by payment and unrecoverable afterward** — the provenance
shape exactly. The CR asks for them in at least five places:

| Rule | Needs |
|---|---|
| CR 400.7d | a permanent referencing the costs paid for the spell it was |
| CR 702.44a/b | Sunburst — counters per *color of mana spent* |
| CR 707.10 | a copy uses **the original's** paid objects (Fling) |
| CR 107.4h | snow `{S}` — mana *from a snow source* spent on a cost |
| CR 700.14 | expend N — mana spent to cast spells *this turn* |

**Why it is a fact and not a feature — and where it actually lands.** The
corpus already scheduled the readers, and it named this dependency first:
ATOM-702.44a-001 (sunburst) is ticketed *"DEFERRED — Phase 8. Requires
mana-color-spent tracking."* So **RC does not read this**, and an earlier draft
of this section back-stopped it there wrongly.

The earliest reader is **CV's spell-copy work** (CR 707.10, atoms under D5,
superseded by `copy-effects-architecture.md`), then **item 6** for CR 700.14's
expend, then **Phase 8** for sunburst itself.

**CR 707.10 splits the fact in half, and that is the part that must be designed
rather than bolted on.** A copy inherits the *objects* used to pay the
original's costs — the Fling case the CR spells out by name — but **not** the
mana, because "mana isn't an object" (the Dawnglow Infusion example). Both
halves are already atoms: ATOM-707.10-002 and ATOM-707.10-003. A copy spine
that treats cost-payment provenance as one undifferentiated blob gets this
wrong in one direction or the other.

`ManaPool.last_spent_grants` is already a partial, transient version of the
mana half — the engine knows it needs *something* here and drains it after one
`pay_with_plan` call.

**Not a rewrite.** `x_value` is the precedent and the rail: captured at cast,
carried `StackEntry` → `PermanentState` on resolution. This rides it, and
the rail survives RC-2's ETB rewrite either way.

→ **Owner: `codebase-state.md` Deferred Migrations item 30. Capture is
  independent of every scheduled phase and cheap whenever. The design
  constraint lands at CV — the 707.10 split above — which is where the
  back-stop belongs.** The mana half was captured by type 2026-09-23; a
  unit's source needs a per-unit pool and moved to item 33.

### 5.2 Near-misses

Recorded because §2 says a "yes" is rare, and a register is only credible if it
says what it looked at hardest. Each answered **no** — each is additive, and
none makes an existing assumption false.

- **CR 201.4, choose a card name.** `DecisionProvider`'s four methods are all an
  index into a supplied list or a number in a range; "the name of a card in the
  Oracle reference" has no list. A fifth method is additive across five impls.
  **This is voting's gap again** — whether the trait carries the CR's *choice
  shapes* — and 201.4 is a second witness for one still unowned.
- **CR 204.2, color indicator.** `CardData.color_indicator` has **zero readers
  and zero writers**; `compute_characteristics` seeds Layer 5 from `card.colors`
  alone. Dead forward-looking scaffolding — Deferred Migrations, not a fact —
  and its own doc comment names the phase that makes it live (`double-faced-cards`).
- **CR 607.4, an ability in more than one linked pair.** Constrains the
  representation before it exists: a link cannot be one `Option<AbilityId>` on
  `AbilityDef`. A free constraint for whoever takes linked abilities.
- **CR 201.2a / 612.7, an object with several names.** `Characteristics.name` is
  one `String`; 201.2a's "at least one name in common" wants a set. No on
  population, not on principle: exactly one comparison site exists (`sba.rs`'s
  CR 704.5j legend grouping), and both drivers — Spy Kit, name stickers — need
  Layer 3, which is unbuilt.
- **CR 717.6, an explicit exception to CR 614.5.** Attractions are out of scope,
  but 717.6's replacement "may apply more than once to the same event. This is
  an exception to rule 614.5." **The CR carves exceptions out of 614.5**, so
  whatever identity key RD settles on must express "exempt from the applied
  set" — the same shape CR 903.9b already needs.
- **CR 305.9, a land that is also another type.** Checked rather than assumed:
  `castable_spells` skips any card whose printed types include Land, so a Land
  Creature is never offered as a spell; `play_land` accepts it because it tests
  *for* the Land type rather than for Land alone. Both halves hold. Enforcement
  is at the enumeration boundary, which is "performers are loud; callers check
  legality" working as designed — worth stating because the obvious place to
  look for the guard is the wrong one.

### 5.3 Inherited, and now inventoried

Not findings of this audit — findings it inherited. All three have a home as of
2026-08-31: **`plans/backlog.md`**, which is where they are maintained. Kept here
as the register's record of what it handed over.

- **Cost modification** (CR 601.2f, 118). `apply_cost_modifications` is a
  passthrough stub with a test asserting so; `replacement-architecture.md` §9
  says it "needs a phase marker of its own … and it is not small". → backlog §2.1
- **Casting from a non-hand zone** (CR 601, 607). `check_cast_legality`
  hardcodes `Zone::Hand`. → backlog §2.3
- **Voting** (CR 701.38), and CR 201.4 with it — `DecisionProvider`'s choice
  shapes. Zero atoms, and the only one of the six that was genuinely dark.
  → backlog §2.4

**One correction, made while filing them: the "CR 601, 607" pairing above names
the verdict, not the atoms.** It reads as one mechanic and is two. No CR 601 or
607 atom under a shipped phase concerns a non-hand zone at all — those are filed
at Phase 8, correctly — and the 43 that are there decompose into casting-procedure
depth (25), **linked abilities (10, which no plan doc mentioned)**, cost pipeline
(7) and one already covered. Linked abilities was invisible precisely because it
was travelling under another mechanic's section number. → backlog §2.2, §3.

### 5.4 The re-sweep's findings (2026-09-24, §4a)

- **The act of a redirected zone change.** `Rewrite::Instead(ZoneChangeTo)`
  wrote its own `cause`, so a discard or sacrifice that Rest in Peace or
  Leyline of the Void redirects was performed as `Exiled`. **Fixed
  2026-09-24**: a redirect keeps the act. The record still cannot name the
  replacement that redirected it, which madness's trigger needs, and it
  mixes what was done with who did it. → `codebase-state.md` item 176,
  re-scoped to those three facets and the record's whole contract,
  back-stopped before TR-4.
- **References held across a move: a fourth kind.**
  `RegisteredReplacementEffect.targets`, which item 90's rider reads. →
  main item 10, sharpened.
- **The linked-ability records an entry makes**: an "as it enters" choice, and
  what the entry's own zone change chose. Both exist only at the entry. →
  `backlog.md` §2.2, which gains the constraints.
- **The object a move made** (pass 2). The `ZoneChange` record lacks the epoch
  the move stamped, so a binding reads it at dispatch, and "them" cannot
  read it at all. → `codebase-state.md` item 177.
- **A departed permanent's cost decisions** (pass 2). §3.11's frame kept
  `cast` only. → item 169, sharpened; `triggers-architecture.md` §3.11,
  amended.
- **The intervening "if" and a newcomer, read after a rider** (pass 2).
  → item 175, sharpened.
- **CR 603.2h's gate keyed without its controller** (pass 2). →
  `triggers-architecture.md` §3.5, §6.4, §7, amended.
- **What a copy of a spell gets** (pass 3). `spell-copies`'s planned `StackEntry` clone
  would keep `cast_from`, `mana_spent` and `controller`. →
  `copy-effects-architecture.md` §4.4, amended.
- **Storm's count, read at resolution** (pass 3). →
  `triggers-architecture.md` §3.10, amended.
- **The objects that paid** (pass 3). The list belongs with what a copy
  keeps, and holds identities rather than a count. → item 30, sharpened.
- **Last known information off the battlefield** (pass 4). §6.1's
  `kept_lki` is written only for what leaves the battlefield, so a
  revealed card that leaves a hand, or a spell countered before its copy
  trigger resolves, has none. A spell's frame also lacks the decisions CR
  707.10 copies. →
  item 169, sharpened; `triggers-architecture.md` §6.1 and §3.11 and
  `copy-effects-architecture.md` §4.4, amended.
- **The object a resolution's "for as long as" watches** (pass 4). The row's
  `source` is the resolving stack object, so item 17's fix, keyed on it, never
  finds the permanent. → item 17, sharpened.
- **A proposed turn does not say it is an extra one** (pass 4), which four
  "would begin an extra turn" replacements read. → `triggers-architecture.md`
  §3.9, amended.
- **The player a payment chose** (pass 4): gift's opponent, which a copy of
  the spell keeps. → item 30, sharpened.

### 5.5 The concept census's findings (2026-10-24, §4c)

Each is a concept held twice for one key, or a holder keyed more narrowly
than the CR keys it. None answers wrongly today: each pair is written from
one value, and the narrow keys are read inside their window.

- **A record restates a fact its own frame holds**: the owner on three
  zone-change records, the controller on `SpellCountered` and the "from" on
  `ControlChanged`. → item 319, `trigger-matcher-merges`.
- **Records name an object by its id**, where the CR keys it by existence,
  and a zone change keeps no key for the existence that left. → item 320,
  `trigger-matcher-merges`.
- **Which record ended an existence**, held by each keeper that reads it,
  which exists for the narrow key. → item 321, after item 320.
- **A source's owner, copied by each keeper**: `DelayedTrigger.owner`,
  `UntilReturn.owner`. → item 247's T12, `trigger-matcher-merges`.
- **An attachment held from both ends**, and **a block held from both
  ends**: both ends are read and stay, and nothing checks that they agree.
  → items 322 and 323, `layers-combat-and-counters`.
- **The last control sweep's view held twice**, and **"controlled since"
  equal to the entry turn by construction**. → items 324 and 325,
  `durations-and-control`.
- **A player's most recent turn held twice**, and **a spell's cost decisions
  as two fields on its stack entry and one type everywhere else**. → items
  326 and 327, `one-fact-one-type`.
- **The objects that paid for a cost have no holder**, which the brief's
  candidate confirmed: a concept keyed and unowned. → item 30, re-slotted to
  `resolution-recipients-and-amounts`.

Cleared, of the candidates #285's review named: **survivor frames** are one
concept, an object as it was just before an event, owned by the record or
the snapshot the moment belongs to, with two hand-overs (a batch's capture,
the control sweep's frame) that hold the value before its owner exists; and
**`ObjectInformation::Characteristics`** now names its moment, built at the
census (`FrameContext`).

---

## 6. Confirmations, not instruments

The queries stay. They stopped being the method and became the check.

```bash
python plans/specdb.py orphaned    # shipped-phase behavior no test and no doc owns
python plans/specdb.py owed        # atoms ticketed NEW a shipped phase left with no test
python plans/specdb.py audit --dark --families   # darkness; in-scope surface is 0
```

- **`owed` is a report** since 2026-11-06, and a phase reads its rules' atoms as
  it starts (`engineering-practices.md#the-spec-database`).
- **`orphaned` triages by cluster, never by atom**, and it **pre-sorts the read
  that used to be its whole cost.** Separating "a missing `// COVERS:` on code
  that exists" from "genuinely unbuilt" is the expensive half, and a *source*
  citation is the proxy: code citing a rule has encoded some assumption about
  it. Today, of 406 orphaned atoms across 66 sections — **74 cited in `src/`**
  and **332 cited nowhere**, the latter being the backlog's upper bound.
  `--bucket cited|unbuilt` lists one; sections rank by the unbuilt count,
  because a section that is mostly cited is not mostly work.

  **A pre-sort, never a verdict**, erring in both directions: a comment can cite
  a rule the code contradicts — `check_cast_legality` cites CR 117.1a and still
  hardcodes `Zone::Hand` — and behavior can exist uncited. Calibrated on the
  hardest available case, CR 613 under the shipped layer phases: it withheld
  613.6 (cited by two card files) and flagged 613.8c, the dependency algorithm,
  which is unbuilt and is critical-path item 7. Confirm a cluster before acting
  on its bucket.

  **How weak the `cited` half is, measured.** Of the 18 whose citation sits in
  `mtgsim/tests/`, exactly **three** turned out to be real: the rest cite a rule
  in an assertion message or an explanatory comment while testing something
  else. `test_a_fizzling_spell_moves_through_the_chokepoint` discusses CR 608.3a
  to explain what it is *not* doing. So `cited` splits again — **18 sit in
  `tests/`** (a possible annotation) and **54 only in `src/`** (behavior with no
  test at all, which needs a test *written*, not annotated). Neither half
  reduces the 332.

  *Measured before D3a's re-file, which moved four cited atoms; the split reads
  15/55 today. `backlog.md` §5 carries the live figure — this one is the record
  of the run that produced the finding.*

  **This doc is excluded from its own ownership set**, and the reason is a bug
  it caused: writing §5.1 made `orphaned` treat CR 117.1a, 601.2f and 17 others
  as *owned*, because the third filter reads any plan-doc mention as a design
  claiming the rule. An instrument must not satisfy its own filter — the query
  was deflating by the act of being documented. `audit` still counts this file,
  since for *darkness* a mention really is somebody looking.

  **`backlog.md` is excluded too, for a different reason**, and it is the more
  important of the two because that file's job is to name every rule this query
  finds. Its citations are genuine claims, not examples — but it is `orphaned`'s
  *output*, so leaving it in makes the query converge to zero by being written.
  A gate any prose can satisfy is not a gate; contrast `owed`, which needs a
  test. The burn-down still happens and is driven by the right thing: a mechanic
  graduating to an architecture doc. **Design claims the rule; listing it does
  not.** → `backlog.md` §1, which also measures the trap — section-level prose
  claims nothing, and of the 332 only 2 atoms cite more than one rule.
- **`audit --dark` is retired as an instrument.** Its in-scope surface is 0 and
  the remaining darkness is a *depth* gap, overwhelmingly CR 702 keyword
  subrules. That is corpus authoring — writing atoms for rules that carry a
  verdict but have none — it belongs beside the phases that need it, and **it is
  not scheduled here.** Recording that is what stops a type sweep sliding into
  it. (Older drafts and PR #69 call this **"Pass B"**, against a **"Pass A"**
  fact sweep. Both names are retired with the A/B split; the activity is not.)

Citations in both queries match per **rule**, never per section: `plans/*.md`
say "CR 702" constantly, and a section-level test hands every keyword ability
to five documents at once — which is how an ownership query silently turns back
into a darkness one.

---

## 7. Documents this owes

- **Settled.** §5.1 is `codebase-state.md` Deferred Migrations item 30 — its
  back-stop is **CV**, not RC (`77bda5e`). §5.3's three are `backlog.md` §2.
- **Settled 2026-09-24: the re-sweep.** Pass 4 (§4a) closed it, and
  `check_type_surface.py` holds §4's promise from here on (§4b).
- **Settled 2026-10-24: the concept census.** §4c is its register and §5.5
  its findings, and `check_type_surface.py`'s second half keeps the register
  true.
- **Open — the second vocabulary, now three rules.** `DUPLICATE` (305.9) was
  the fourth and is **settled**: `1f2c8da` restated it as `ALREADY-IMPLEMENTED`
  with the duplication explained in prose, which is the worked example for the
  rest. Left: `PARTIALLY DEFERRED` (108.5) and `ALREADY-HANDLED-BY-DESIGN`
  (732.1, 732.2). Either normalise them the same way or admit a ninth verdict.

  **108.5 is the one with a concrete defect**, not just an off-vocabulary label:
  the legacy fallback's `([A-Z][A-Z-]+)` stops at the space, so `rule_mentions`
  holds the verdict `PARTIALLY` — a truncation that is in no vocabulary at all
  and reads as a word rather than a disposition. Not urgent: the fallback keeps
  all three rules *visible*, so none is dark, and `audit` never gates on the
  label's value.
- **Open — ~100 rules whose only verdict is a session's summary table.** A
  summary table is *derived*, and six rules already disagree with their own body
  verdict (305.3, 310.4, 400.12, 402.3, 700.4, 701.12d). Teaching the parser to
  read tables would make `audit` depend on a restatement that is out of date in
  six places. **The body is the record; the table is a view** — so this is
  corpus work, and the disagreements resolve in the body's favour.
