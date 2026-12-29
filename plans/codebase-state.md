# Codebase State — CR Coverage Map

Ground-truth snapshot of CR coverage. Single source of truth — if another planning doc contradicts this, this wins. Last grounded-in-code audit: 2026-08-25.

---

## TL;DR

- **v1 is two use cases** (owner, 2026-08-24): peer-to-peer human games through a GUI, specifically **4-player Commander**, and **highly parallel AI games** over the CLI. Two-player Standard is a checkpoint, not the target. Ordering lives in `CLAUDE.md` → "Critical path to v1"; the consequence for this file is that CR 800/802 and CR 903 below are path items, not deferrals, and that new systems get written N-player-shaped. `plans/state-of-play.md` is the generated board; this list is the prose beside it, rewritten in place at the post-RE audit (2026-09-15) and at the item 6 audit's close-out (2026-10-22).
- **Size, tests and pools:** `state-of-play.md` counts them, generated. `fuzz_games` plays batches over two pools (`performance`, a fixed list; `stress`, every registered card) at any seat count (`--players`), exits 1 on a panic or an unpaid resolution, and CI checks three runs at one seed line for line. The readings are `fuzz-record.md`'s, newest first.
- **Well-covered:** CR 1 (game basics), CR 3 (card types), CR 4 (zones), CR 5 (turn structure — every turn, phase and step is a proposed event since RE-1, and the turn's sequence is data since RE-10), CR 603 (triggered abilities, below), CR 7 (keyword abilities + SBAs).
- **Partially covered:** CR 6 casting — the pipeline, X, alternative and additional costs, and **cost determination as its own pipeline** (`cost-architecture.md`, CM-0–CM-4, 2026-09-07/08: CR 601.2f's step, the spell's own cost abilities, sacrifice as a cost, the mana window and a payer split into two decorators); mode choice, distribution and target uniqueness pending; activation restrictions are one value (`ActivationRestriction::OnlyAsSorcery`, LH-2), the rest `permission-architecture.md`'s since 2026-10-05. CR 1 mulligan is a stub. Equip ✅ (LH-2); Bestow not started.
- **Triggered abilities (CR 603) — ✅ complete, TR-1 to TR-7, 2026-09-18 → 2026-10-22; critical-path item 6 closed with TR-7, and its audit opened the same day.** Detection is the performed-event stream: a batch's records are matched at its close against the settled board, each CR 603.10 look-back class reading a frame the batch kept, and placement drains a queue on `GameState` in APNAP order with CR 603.3b's two tiers. Delayed, "until" and reflexive triggers, state triggers, CR 603.2d's multiplier and one history log kept the whole game are built on that path. `triggers-architecture.md` is authoritative and its §18 is the track in hindsight; the CR 603 row below carries the "not yet" list.
- **Not started:** CR 802's defending player and CR 800.4f–h's choices by a departed player ("Before Commander" item 4); the information model (`backlog.md` §2.9).
- **Replacement effects (CR 614–616) — ✅ complete, Phases RA–RE, 2026-08-25 → 2026-09-15, twenty-four PRs; critical-path item 5 closed with RE-9 and was audited 2026-09-15.** Every observable mutation is a `GameAction` proposal through one chokepoint; `apply_replacements` runs CR 616.1's loop between proposal and mutation; entering is one event through the CR 614.12 look-ahead frame, and what a permanent enters with and as is one shape since RG (2026-09-28, `replacement-architecture.md` §3.5); damage carries CR 120.3's results, CR 615.7's shields and CR 614.9's redirection; skips, draw, life, tokens, counters, the game's end and a player leaving it, discard, scry, mana and extra phases are all events. The CR 614–616 row below carries the "not yet" list; `replacement-architecture.md` §14 is the phase in hindsight.
- **"Can't" effects (CR 101.2/614.17/613.11) — the spine is live (RS-0, RS-1, 2026-08-31).** `plans/cant-effects-architecture.md` is authoritative; `RestrictionDef` / `Restriction`, the third `DurationRegistry` customer, and `engine::restriction::is_prohibited` — one predicate over *effective* ability lists, checked ahead of the replacement pipeline. Still ahead: `cant-be-targeted` and `cant-cast-play-or-activate` (targeting; casting and activating), `combat-restrictions` and `combat-requirements` (combat), `cant-pay-costs` (costs).
- **Copy effects (CR 707/712/708/729 + Layer 1) — the capture is live (CV-1, 2026-09-02), a permanent can enter as a copy (CV-2a, 2026-09-28), and an entry copy makes CR 707.9's exceptions (CV-2b, 2026-09-29).** `plans/copy-effects-architecture.md` is authoritative; `CopiableValues`, `EffectModification::CopyFrom` from `EffectPrimitive::Copy`, and the two gate legs a copied ability lights; `Rewrite::EnterAsCopy`, CR 616.1c's producer, with the copy held in `PermanentState::entered_as` (RG) and loyalty a copiable value; `CopyException`, one arm per sub-rule of CR 707.9, made on the captured values (707.9a–d) and on the entry (707.9e–f, `engine/replacement/entry_copy.rs`), with Spark Double (§4.1a). A copy may last until the end of the game (CV-1b, 2026-10-06), since a move now ends every reference to the object that moved (CR 400.7, main item 10), with Cryptoplasm. Still ahead: `token-copies`–`merging-and-meld`, at the places `roadmap-v2.md`'s "From triggers to v0.5" gives them; `merging-and-meld` after v0.5, its shape designed before the decks by `card-and-object-model`.
- **Layers (CR 613) — the system is complete except Layer 3 and Layer 1b (Phases LA–LK, 2026-05 → 2026-09-14).** `Layer` with all nine sublayer variants, `EffectiveCharacteristics`, a `ContinuousEffect` registry over the shared `DurationRegistry`, and `compute_characteristics` inside **one board-wide pass per board** (LI-1) with **the CR 613.8 dependency algorithm** (LI-2) and conditional statics (LI-3); attachment as a layers input and CR 613.7e's timestamp split (LH-1/LH-2); the zone-reaching `ObjectSet` (LJ) and **CR 113.6, which abilities function in which zone** (LK — the registration leg; RF, 2026-09-16 — the replacement sweep's zone leg, `replacement-architecture.md` §9; TR-1 review theme C, 2026-09-22 — the trigger dispatcher's, per ability rather than per object; the restriction sweep still visits the battlefield alone, main item 146). `oracle/characteristics.rs` wrappers all route through it. Layer 3 (text) is an enum variant; Layer 1b (face-down) waits on `face-down-and-morph`. CR 305.7/305.6 ✅ (`engine/layers/land_types.rs`).
- **Commander (CR 903) — the zone rules are in, the format is not.** Command zone ✅; commander damage ✅; **903.9a (CR 704.6d) and 903.9b ✅ (RB)**; games of three or more seats run, a lost player leaves (RE-6, RE-7: CR 104, 800.4a–e) and the rotation is N-player (RE-1's `turn_rotation`). Still missing: the tax (`cost-architecture.md` §3.8 — ~40 lines against the cost pipeline, waiting on designation), `GameConfig::commander()`, and a designation hook — nothing outside tests sets `is_commander`, so neither 903.9 half is reachable in a real game yet.
- **What is next on the spine:** `pausing-at-a-decision`'s design (`card-layer-cleanup` landed 2026-11-01, PRs #301–#305), then the rest of the route to v0.5, Tarkir: Dragonstorm Commander's five decks at one table ("From triggers to v0.5": `CLAUDE.md`'s critical path; `roadmap-v2.md` §3a has each step's why). The item 6 audit closed 2026-10-30; its record is the heading "Was critical-path item 6 done, and what sits before `information-model-design`? — audited 2026-10-30" below.
- **Before starting any of those systems:** see **[Deferred Migrations](#deferred-migrations)** for the debt owed by forward-looking scaffolding, which the board counts. Two items are reachable and wrong today (59 and 211), each slotted, none unstated. Each target system (Commander, Phase 8's breadth) has a subsection to read before its first ticket.
- **The architecture docs own their subsystems**, each with its type shapes, phase codes and findings; `CLAUDE.md`'s authority table lists them and `plans/engine-map.md` follows one event through all of them. A subsequent session executes from those, never from this summary.
---

## Spec database

`plans/specdb.py` joins the atomic-test corpus (`plans/atomic-tests/sessions/*.md`, ~1,753 entries) against the Rust test suite and answers "what is actually covered" as a query instead of a judgment call.

```
python plans/specdb.py build     # rebuild plans/atomic-tests/spec.sqlite
python plans/specdb.py stats     # coverage by phase
python plans/specdb.py next --phase "Phase 5-Layers" --rule 613
python plans/specdb.py show ATOM-305.7-002
python plans/specdb.py orphans   # COVERS ids that match no atom
python plans/specdb.py gaps --chapter 6   # CR rules the corpus never examined
```

The CR itself is in the database as ground truth: `MTG-Rules/versions/tmnt.txt`
(3,120 rules, effective 2026-02-27) is the baseline the engine targets. `gaps`
reports CR rules no session ever mentioned — 155 total, of which 65 are
out-of-scope variants and ~90 are card-breadth or genuinely unexamined. **CR 6
has zero blind spots.** Known real gaps: CR 115.7b–f (changing targets),
115.9 (targeting-aware objects), 508.7b–d (reselecting attack targets).

A test declares coverage with a comment directly above `#[test]`:

```rust
// COVERS: ATOM-305.7-001, ATOM-305.7-004
#[test]
fn test_blood_moon_makes_nonbasic_lands_mountains() { ... }
```

The database is **derived** and gitignored — never hand-edit it. The two authored inputs are the session files (spec) and the `COVERS:` annotations (status). If a number looks wrong, fix one of those and rebuild.

---

## Chapter-by-chapter map

Legend: ✅ done (with test coverage) · 🟡 partial · ⚠️ stub or sketch · ❌ not started

### CR 1 — Game Concepts

| Section | Rule topic | Status | Where |
|---|---|---|---|
| 100 | Formats / deck legality (size, copy limits) | 🟡 config present, enforcement not wired | `state/game_config.rs` |
| 103.4 | Starting life | ✅ | `state/game_config.rs` |
| 103.5 | Mulligan (London) | ⚠️ **stubbed** — "players always keep their first hand"; `backlog.md` §2.32 | `state/game.rs`, `Game::setup` |
| 103.5 | Starting hand size | ✅ | `state/game_config.rs`, `state/game.rs:98-104` |
| 103.8 | The starting player's first draw step | ✅ 103.8a and 103.8c, from the seat count at `Game::new`; 103.8b (Two-Headed Giant) waits for teams, item 196 | `state/game.rs`, `starting_player_skips_first_draw` |
| 107 | Mana values, X costs, hybrid/Phyrexian symbols (enum) | 🟡 a spell's X: offered at its least legal X, announced from the values the board pays, read in closed form (MA-2, `mana-architecture.md` §3.7); an activated ability's X never asked, hybrid/Phyrexian payment `NotImplemented`, and mana value with X on the stack (202.3e), all `hybrid-and-phyrexian-payment`'s | `types/mana.rs`, `oracle/x_values.rs`, `can_pay` returns false for hybrid |
| 108 | Tokens and cards | ✅ `is_token`, `is_copy` flags | `objects/object.rs` |
| 109 | Objects, characteristics | ✅ data model | `objects/card_data.rs`, `objects/object.rs` |
| 110 | Permanents | ✅ `PermanentState` + attachment | `state/battlefield.rs` |
| 111 | Tokens — cease-to-exist; 111.8's "can't move" | ✅ SBA 704.5d; 111.8 since TR-3b | `engine/sba.rs:332+`; `engine/actions.rs` (`moves_a_token_not_on_the_battlefield`) |
| 117 | Timing + priority | ✅ priority rounds, mana-ability window (601.2g / 602.1b), bounded retry + pass fallback | `engine/priority.rs`, `engine/put_on_stack.rs` |
| 118 | Costs (types only) | ✅ alternative/additional cost enums; X + kicker + flashback + evoke scaffolding | `types/costs.rs` |
| 118.8–118.9 | Alternative / additional cost resolution | 🟡 determine_total_cost (`engine/cost_determination`) + rollback done (T18a); wiring per-cost-type semantics pending (T18b/c/d) | `engine/put_on_stack.rs`, `engine/costs.rs` |
| 119 | Life changes | ✅ with source attribution | `events/event.rs`, `engine/actions.rs` |
| 120 | Damage — combat damage routing, infect/wither/lifelink | 🟡 combat damage ✅, lifelink ✅, first/double strike ✅, trample ✅, deathtouch ✅. **CR 120.3's results are a list, decomposed off the target's effective types (RD-1, 2026-09-08)**: 120.3a proposes a contained `LoseLife { cause: Damage }` in the damage's batch, 120.3c proposes `RemoveCounters { Loyalty }` — so a planeswalker can die (CR 704.5i fires 4× in 400 stress games) — 120.3e is gated on the target being a creature, and 120.3f was already lifelink's. **The event carries `unpreventable` from RD-4 (2026-09-09)** — CR 615.12's per-event shape, set by the effect that proposes the damage and carried through a CR 614.9 redirect, because "the same damage" is what a redirect moves. **120.3b/d/g/h ❌** — poison, wither's counters, toxic, a battle's defense counters; each is one more arm on the same `DamageResults`, and each has an owner (`backlog.md` §2.6 and §2.23; Deferred Migrations items 86 and 87) | `engine/actions.rs` (`DamageResults`), `engine/combat/keywords.rs`, `engine/combat/resolution.rs` |
| 121 | Drawing | ✅ basic | `engine/actions.rs` |
| 122 | Counters | ✅ 22 counter kinds in one `CounterKind` (12 evergreen keyword, +1/+1, -1/-1, loyalty, charge, growth, shield, stun, finality, poison, energy); a permanent's in `PermanentState.counters` with CR 613.7c timestamps, a player's in `PlayerState.counters` (RE-5, 2026-09-13); both put on through `GameAction::AddCounters { subject: CounterSubject, by }`, and CR 122.6's entry counters watched through the entry's mods | `types/counters.rs`, `state/battlefield.rs`, `state/player.rs`, `engine/replacement/gather.rs` |
| 123 | Mana (pool, persistence, restrictions) | ✅ full `ManaPool` with restricted sidecar, persistence, grants, context-aware spending (T12b landed) | `types/mana.rs` (1370 lines) |

### CR 2 — Parts of a Card

| Section | Rule topic | Status | Where |
|---|---|---|---|
| 201–205 | Name/mana cost/color/color indicator/type line | ✅ data model | `objects/card_data.rs` |
| 205.4d | Supertypes (legendary) | ✅ enforced by legend rule SBA | `engine/sba.rs` (704.5j) |
| 206 | Expansion/rarity | not modeled — not needed for engine |
| 207 | Text box / rules text | 🟡 stored as `String`; not parsed into structured abilities (no NLP, hand-coded card defs) | `objects/card_data.rs` |
| 208 | P/T (`i32`) | ✅ signed, correct per E8 | `objects/card_data.rs` |
| 209 | Loyalty (for PW) | ✅ CR 306.5b's "enters with" loyalty, an ability the walk gives every planeswalker's frame (`add_intrinsic_entry_abilities`), gathered and ordered by CR 616.1, + 0-loyalty SBA, and CR 120.3c takes counters off from RD-1 on, so the SBA is reachable from a game (Loyalty Probe) | `engine/sba.rs` (704.5i), `engine/layers/intrinsic.rs`, `engine/actions.rs` |

### CR 3 — Card Types

| Section | Rule topic | Status | Where |
|---|---|---|---|
| 301 | Artifacts (incl. 301.5 Equipment — attachment + can't-attach-to-non-creature) | ✅ attachment tracking, `GameState::attach` / `detach` the one writer, **Equip ✅ (LH-2, 2026-09-05)** — 301.5b's "control matters when it resolves" is CR 608.2b's re-check; 301.5c's creature-Equipment clause and 702.6c qualities are card breadth | `state/game_state.rs`, `engine/resolve.rs`, `cards/authoring/abilities.rs` |
| 302 | Creatures + summoning sickness | ✅ turn-based tracking (T09) | `oracle/characteristics.rs` `has_summoning_sickness` |
| 303 | Enchantments / Auras — an Aura spell targets its enchant ability (303.4a), enters attached (303.4 / 608.3c), fizzles against a gone target (608.3b), "enchanted creature" reaches the host (303.4m, LH-1 2026-09-04), control on resolve (303.4e); non-stack ETB host choice (303.4f/g, TR-3b 2026-10-08: `engine/returns.rs`); an Aura enchanting a player ❌ (item 227) | 🟡 | `engine/targeting.rs` `spell_recipient`, `engine/stack.rs` Aura branch, `state/game_state.rs` `attach`/`detach`, `objects/card_data.rs` `enchant_filter` |
| 304 | Instants | ✅ basic cast path | `engine/put_on_stack.rs` |
| 305 | Lands | ✅ basic lands + mana abilities | `cards/sets/1993/08_05_lea.rs` |
| 306 | Planeswalkers | ✅ loyalty ETB, 0-loyalty SBA; loyalty-ability costs ❌ (T19 pending) | `engine/sba.rs` |
| 307 | Sorceries | ✅ basic cast path + sorcery-speed enforcement | `engine/put_on_stack.rs`, `oracle/legality.rs` |
| 308 | Kindred (formerly Tribal) | ✅ data model only |
| 309 | Dungeons | ❌ |
| 310 | Battles | 🟡 enum exists; battle-specific mechanics ❌ |
| (Sagas) | Saga enchantments (subtype of 303 + chapter mechanics in CR 7xx) | ❌ |

### CR 4 — Zones

| Section | Rule topic | Status | Where |
|---|---|---|---|
| 400–405 | Zones + move_object + cleanup_zone_state (with attachment cleanup) | ✅ | `engine/zones.rs` (450 lines) |
| 406 | Library | ✅ |
| 407 | Graveyard | ✅ |
| 408 | Stack | ✅ with rollback | `engine/stack.rs`, `engine/put_on_stack.rs` |

### CR 5 — Turn Structure

✅ Complete (Phase 1/2 work). `engine/turns.rs`, `engine/combat/steps.rs`, cleanup step with SBA re-loop (T16). 514.3a re-loop in `state/game.rs` `perform_cleanup_actions`.

### CR 6 — Spells, Abilities, and Effects (**THE BIG ONE**)

| Section | Rule topic | Status | Where |
|---|---|---|---|
| 601.2a | Announce spell / move to stack | ✅ | `engine/put_on_stack.rs` (780 lines) |
| 601.2b | Choose modes / X / alt+additional costs | 🟡 X **chosen and paid** ✅ (X-dependent *resolution* amounts ❌ — `engine/resolve.rs:786-804` returns `Err` for a resolving `X`/`TargetPower`/`CountOf` amount; loud, and unreachable with no such card registered), alt ✅, additional ✅ (T18a); **mode choice ❌** (T18b pending — `Question::ChooseModes` not added yet) | `engine/put_on_stack.rs` |
| 601.2c | Choose targets + target uniqueness | ✅ multi-target with `TargetCount::Exactly(n)` / `UpTo(n)` min/max enforcement; `validate_targets` called post-selection; **uniqueness rules (115.3/4) ❌** (T18b) | `engine/put_on_stack.rs:130–152`, `decision/ask/` |
| 601.2d | Distribution (damage/counters among targets) | ✅ `divided-among-targets`: announced after every instance's targets, on a cast, an activation and a trigger alike; damage, counters and a damage shield read each target's share. The untargeted half (CR 608.2d) ✅ `choose-as-an-effect-resolves`: chosen and divided as the effect applies, at least one each | `engine/put_on_stack.rs` (`announce_targets`), `engine/resolve.rs` (`resolve_divided`, `recipients_for`) |
| 601.2e | Post-proposal legality | ⚠️ **explicit no-op** with a comment: *"Currently a no-op (the pre-proposal check is sufficient for the cards we support). Future: validate that chosen targets are still legal after all proposal choices are made"* | `engine/put_on_stack.rs:175–182` |
| 601.2f | Determine total cost | ✅ | `engine/cost_determination/total.rs` `determine_total_cost` — the whole step since CM-1 (2026-09-07) |
| 601.2g | Mana ability activation window | ✅ (SPECIAL-2) | `engine/priority.rs` `run_mana_ability_window` |
| 601.2h | Pay costs (with rollback on failure) | ✅ for `Cost::SacrificeSelf`, `Cost::TapSelf`, `Cost::PayLife`, `Cost::Mana`; **`Cost::Sacrifice(filter, count)` = `NotImplemented`** (T18c) | `engine/costs.rs` |
| 601.2i | Spell becomes cast | ✅ | `engine/put_on_stack.rs` |
| 602 | Activated abilities (activate_ability + rollback) | ✅ structural; **activation restrictions** (sorcery-speed PW, graveyard-activated abilities) ❌ (T19) | `engine/actions.rs` activate_ability |
| **603** | **Triggered abilities** | ✅ **Phases TR-1 to TR-7 complete (2026-09-18 → 2026-10-22); critical-path item 6 closed with TR-7, and its audit opened the same day.** Detection is the performed-event stream: a batch's records are matched at its close against the settled board (CR 603.2, 603.6a; TR-1), with the look-back frames CR 603.10's classes read (TR-1, TR-2b, TR-4a–d) and the dispatcher audited with its shortcuts off (TR-1b). Each player's and each turn's facts are one history log kept the whole game (TR-2a, TR-5h); "may" and CR 118.12's answer (TR-2b); delayed, "until" and reflexive triggers (CR 603.7, 610.3, 603.12; TR-3a–c); the binding's roles, attacks, blocks, targeting, activation, counters, prevention and excess damage (TR-5a–f); CR 603.2d's multiplier (TR-5g); state triggers and the rule-owned arm (CR 603.8; TR-6); placement in APNAP order with CR 603.3b's two tiers, its queue on `GameState` (TR-1). **Not yet:** modes on a triggered ability (CR 603.3c, `backlog.md` §2.7); "unless [a player] pays" (CR 118.12a; `modes-plus-choice-kinds` — ward, Rhystic Study); linked abilities (CR 603.11, 607; `backlog.md` §2.2, `linked-abilities`); ability copies (CR 707.10b, `spell-copies`); the monarch's and the initiative's triggers (CR 724, 725; Phase 9); loop detection past TR-6's counted stops (CR 731; `loop-detection`); dredge (`backlog.md` §2.49); `triggers-architecture.md` §13's deferred atoms, each with its owner. §18 there is the track in hindsight. | `engine/triggers/`, `engine/returns.rs`, `state/history_log.rs` |
| 604 | Static abilities | 🟡 keyword statics via `has_keyword`; continuous-effect statics (P/T, color, type) register via `GameState::register_static_effects` ✅; other non-keyword statics ❌ | `state/game_state.rs` |
| 605 | Mana abilities | ✅ detection + window + enumeration | `oracle/mana_helpers.rs`, `engine/priority.rs` |
| 606 | Loyalty abilities | ❌ (T19 pending) |
| 607 | Linked abilities | ❌ (T20 pending) |
| 608 | Resolution of spells and abilities — fizzle, Target vs Choose split | ✅ via T15b refactor (`TargetSpec` → `EffectRecipient`) | `engine/resolve.rs`, `engine/stack.rs` |
| 609–611 | Effects (one-shot, continuous) | ✅ one-shot via `Effect`/`EffectPrimitive`; continuous via the layer registry with duration-based expiry; 610.3's "until" returns (`engine/returns.rs`, TR-3b); a resolution's "for as long as" row ends as its source leaves (611.2b, TR-3b) | `state/continuous_effects.rs` |
| 612 | Text-changing effects | ❌ |
| **613** | **Continuous effects — layer system** | 🟡 **core landed; layers 7b/7c/7d, 5, and 4 live.** `Layer` enum + `EffectiveCharacteristics` + `ContinuousEffect` registry + `compute_characteristics` all exist and are exercised by the Phase LB/LC/LD tests. **Missing:** Layer 3 (text), Layer 1b (face-down, `face-down-and-morph`). **Landed since this row was written:** the board-wide pass (LI-1) with the CR 613.8 dependency algorithm (LI-2) and conditional statics (LI-3), all 2026-09-06, `engine/layers/board.rs`; the zone-reaching `ObjectSet` (LJ) and CR 113.6's registration leg (LK), 2026-09-14. Layers 2 and 6 live since 2026-08-23; CR 305.7/305.6 land semantics landed in Phase LD Part B. | `engine/layers/{types,board,compute,cda,land_types}.rs`, `state/continuous_effects.rs`, `oracle/characteristics.rs` |
| **614–616** | **Replacement + prevention + interaction** | ✅ **Phases RA–RE complete (2026-08-25 → 2026-09-15, twenty-four PRs); critical-path item 5 closed with RE-9 and was audited 2026-09-15.** Every observable mutation is a `GameAction` proposal through `execute_actions`, carrying its cause (`ZoneChangeCause` at RA; a `ZoneChangeAct` and an `EventCause` since RH), the CR 603.10a LKI frame, a `BatchId` and its resolution (RA); `apply_replacements` runs CR 616.1a–g between proposal and mutation, with CR 614.4/5/6/7a/17, 616.2, CR 615.5 riders and CR 101.4 APNAP (RB); the CR 614.12 look-ahead frame (RC-4), entering as one event (RC-4b), CR 614.13's auxiliary moves (RC-5); damage with CR 120.3's results, CR 615.7's shields decided per `(batch, subject)`, CR 609.7's sources, CR 614.9's redirection and CR 615.12's unpreventable damage (RD-1–4); skips and the turn queue, draw with its lineage, life, tokens, counters on permanents and players, the game's end and a player leaving it, the discard and scry producers, mana, extra phases and the turn plan (RE-1–10). `Rewrite` is the closed algebra `replacement-architecture.md` §3.2b claims. **Not yet:** CR 614.15 self-replacement (bucket, no producer — §11 item 3); CR 614.1e turned face up (`face-down-and-morph`); CR 614.12b (main item 134); CR 614.12c and 614.14 (`backlog.md` §2.2); CR 614.9's *partial* redirection (`backlog.md` §2.25); CR 615.13's trigger arm (critical-path item 6; the record came with #260); dice (`backlog.md` §2.31) and search (`backlog.md` §2.5, with its producer) as events; CR 121.2c's draw order (main item 122); a substitution keeping the replaced event's `cause` (main item 131); CR 731 (`backlog.md` §2.28). §14 there is the phase in hindsight. |

### CR 7 — Additional Rules

| Section | Rule topic | Status | Where |
|---|---|---|---|
| 701.3 | Attach | ✅ `EffectPrimitive::Attach` → `GameAction::Attach` → `GameState::attach` (LH-2, 2026-09-05): 701.3b's same-host no-op and "doesn't move", 701.3c's new timestamp; Aura ETB attach ✅ (T15b) still calls the writer directly from `stack.rs` |
| 701.8 | Destroy (destroy keyword action, respects indestructible) | ✅ (T16) | `engine/resolve.rs` EffectPrimitive::Destroy |
| 701.21 | Sacrifice | 🟡 `Cost::SacrificeSelf` ✅; `Cost::Sacrifice(filter, count)` = `NotImplemented` (T18c) | `engine/costs.rs` |
| 702.2 | Deathtouch | ✅ (combat lethal-damage check, T09 fuzz run confirmed) | `engine/combat/keywords.rs` |
| 702.6 | **Equip** (activated ability "Equip {cost}") | ✅ (LH-2, 2026-09-05) `authoring::equip`: `EffectPrimitive::Attach` behind `Target(Permanent(creature ∧ you control), Exactly(1))`, `ActivationRestriction::OnlyAsSorcery`; 702.6c/d/e variants are card breadth |
| 702.10c | Untap symbol {Q} — summoning-sickness check | ✅ (T10) | `engine/costs.rs` |
| 702.12 | Indestructible | ✅ (T16) | `engine/sba.rs`, `engine/resolve.rs` |
| 702.15 | Flash | ✅ flash casting window honored |
| 702.19 | Trample (co-assigned lethal damage) | ✅ with per-blocker maxes (SPECIAL-1c) | `engine/combat/keywords.rs` `assign_trample_damage` |
| 702.27 | Haste | ✅ |
| 702.11 | First/double strike | ✅ (damage steps split) |
| 702.16 | Lifelink (per-source LifeChanged) | ✅ (T11) |
| 702.14 | Landwalk, 702.7 Flying, 702.9 Reach, 702.23 Vigilance, 702.18 Menace, 702.24 Shroud, 702.11 Hexproof | ✅ blocker-legality pre-filter (SPECIAL-8) covers flying/reach. Others validate in combat. |
| 702.103 | **Bestow** | ❌ |
| 702.X | Numerous keyword abilities (Bestow, Overload, Awaken, Emerge, etc.) | ❌ (these are the ~45 `NEW-*` atomic-tests) |
| 703 | Turn-based actions | ✅ |
| **704.5a–w** | **State-based actions** | ✅ 704.5a (life ≤0), 704.5b (empty library draw), 704.5c (poison ≥10), 704.5d (tokens in non-BF zones), 704.5f (0 toughness), 704.5g (lethal damage with indestructible + deathtouch), 704.5h (deathtouch), 704.5i (PW 0 loyalty), 704.5j (legend rule), 704.5m (Aura illegal host), 704.5n (Equipment/Fort on illegal permanent), 704.5p 🟡 (the "attached to an illegal object" half; the *creature* clause is a TODO at `engine/sba.rs:323` — the sweep exempts every Aura/Equipment/Fortification without asking whether it is also a creature, and 704.5p's first sentence unattaches a creature regardless of what else it is. The illegal-host half fires — 15 per 200 stress games since LH-2 (2026-09-06; 7 on Bonesplitter, 8 on Cobbled Wings), Mirrorform copying a non-creature onto the equipped creature; the creature clause stays unreachable: no enchantment animator), 704.5q (+1/+1 / -1/-1 annihilation). 704.5s (Saga), 704.5t (dungeon), 704.5v/w/x (battle) ❌. Commander damage ✅. | `engine/sba.rs` (1015 lines) |
| 705 | Flipping coins, rolling dice | ❌ |

### CR 8 — Multiplayer Rules

**Commander is in scope. This section is a real gap, not an out-of-scope deferral.**

| Section | Rule topic | Status | Where |
|---|---|---|---|
| 800 | General multiplayer rules (active player turn order, multiple opponents) | 🟢 **800.4 is built** (RE-6, RE-7): the turn rotation and the priority loop pass over a departed seat (800.4j/k), their objects leave the game and what they controlled is exiled (800.4a, 800.4c), the four refusals hold (800.4b/d/e) and 800.4m expires at the turn that would have begun. 800.1's seat count is the gate — `GameState::is_multiplayer`. **Left: CR 800.4f–i**, the choices and the last known information a departed player owes, which are "Before Commander" item 4's | `engine/leaving.rs`, `engine/turns.rs`, `engine/priority.rs` |
| 801 | Limited range of influence | n/a for Commander (uses range = all) |
| 802 | Attack Multiple Players option | ❌ combat assumes single defender |
| 806 | **Free-for-All** — the default Commander game structure | 🟡 the rotation and the elimination are built (800.4, above) and measured at four seats by `fuzz_games --players 4`; what is missing is the *format* — `GameConfig::commander()` and the designation step, "Before Commander" items 2 and 3 |
| 810 | Two-Headed Giant | ❌ |
| others | Grand Melee, Team vs Team, Emperor, Alternating Teams | ❌ |

**Known multiplayer-shaped gaps in existing 2-player code** — under the v1 redefinition this list is the design checklist for CR 800, not a backlog. The cheap way to buy multiplayer is to write CR 614 and CR 603 N-player-shaped as they land (CR 616.1's affected-player ordering and CR 603's APNAP queue both take a player set in the CR); retrofitting is the expensive path. CR 800.4 elimination is the piece most likely to be underestimated — a leaving player's permanents, stack objects, and effects each need specific resolution:
- `engine/combat/validation.rs` assumes attacks go at "the defender" (single opponent). **Half closed 2026-09-12 (RE-6):** CR 506.2 filters the attack-target list to the active player's opponents, so a departed seat is not offered; CR 802's *choice* of defending player is still the harness's.
- ~~Priority passes loop player0 → player1 → back; no general N-player priority-pass loop.~~ ✅ **closed 2026-09-12 (RE-6)** — the loop rotates through `next_player_in_game` and 800.4j passes over a departed seat.
- Targeting prompts don't enumerate 3+ players as target candidates in most paths (SPECIAL-8 blocker pre-filter doesn't need to, but spell targeting does).
- ~~No player-elimination SBA (rule 800.4a)~~ ✅ **closed 2026-09-13 (RE-7)**, and it is **not** a state-based action — CR 800.4a says so in as many words. It runs inside the `PlayerLoses` performer (`engine/leaving.rs`), which is what the old bullet's "treated as though they don't exist" was reaching for.

### CR 9 — Casual Variants

**Commander (CR 903) — in scope, partially modeled.**

| Rule | Topic | Status | Where |
|---|---|---|---|
| 400.7 / 406 | **Command zone as a Zone variant** | ✅ `Zone::Command`, `GameState.command: Vec<ObjectId>`, wired into `move_object` / `remove_from_zone_collection` | `types/zones.rs:10`, `state/game_state.rs:70`, `engine/zones.rs:208–216,255–259` |
| 903.3 | **Starting life = 40** | ❌ no `GameConfig::commander()` constructor; `game_config.rs` header comment promises one via a future `Format` trait |
| 903.5a | **Mulligan (London, same as standard)** | ⚠️ mulligan itself is stubbed (`Game::setup`; `backlog.md` §2.32) regardless of format |
| 903.5b | Deck construction (100 cards singleton + color identity) | 🟡 `DeckLimits { min_deck_size: 99, max_copies: 1 }` fields exist but no commander-config factory wires them; **color identity enforcement not implemented** |
| 903.7 | **Commander designation + command zone start** | 🟡 `GameObject.is_commander: bool` flag exists (2026-04-18); no deck-construction / setup hook yet flips it, and no "commander starts in command zone" routing. **This is now the gate on 903.9** — both halves of the zone redirection work and neither is reachable in a real game, because nothing outside tests sets the flag |
| 903.8 | **Commander tax (+{2} per prior cast from command zone)** | ❌ no cast counter, no cost modification |
| 903.9a | **Commander in graveyard or exile → command zone** | ✅ 2026-08-26 (Phase RB item 8). A *state-based action* (**CR 704.6d**), not a replacement effect — the 2026-08-24 correction, now in code. "Since the last time state-based actions were checked" is answered by `GameObject.zone_change_epoch`, with the window read at the **top** of the check: a commander CR 704.5g kills moves *during* a check, so an end-of-check boundary would never offer it | `engine/sba.rs` |
| 903.9b | **Commander to hand or library → command zone instead** | ✅ 2026-08-26 (Phase RB item 9). Synthesized per event as a *game rule*, not card text, and the rules' only `exempt_from_614_5` effect. Its chooser is CR 616.1's "or its owner if it has no controller" for a card in a graveyard, library or hand; on the battlefield a stolen commander has a controller, and CR 903.9b still says its owner chooses (item 372). **It is also what exposed the hang in §4.1's loop** — exempt *and* optional means a decline is re-offered forever unless declines are tracked separately | `engine/replacement/gather.rs` |
| 903.10a / 704.6c | **Commander damage loss (≥21 combat damage from one commander)** | ✅ SBA (T16); `commander_damage_taken: HashMap<ObjectId, u32>` on `PlayerState` (T02). The loss itself is the state-based action at **CR 704.6c**; 903.10a is the Commander-variant rule it implements | `state/player.rs`, `engine/sba.rs` |
| 903.10a | Attacking with commander + accumulating commander damage | ✅ (2026-04-18) `GameObject.is_commander` flag + `execute_action(DealDamage)` accumulates per-source `commander_damage_taken` when `is_combat && target == Player && source.is_commander`. 5 unit tests cover basic accumulation, 21-damage threshold, non-combat exclusion, non-commander exclusion, and per-source isolation. Still requires a Commander-format setup hook to actually flip the flag at deck construction — no gameplay wiring yet sets `is_commander = true` outside tests. |
| 903.11 | Cards from outside the game (wishes) | ❌ Phase 9 — `atomic-tests/sessions/session-10.md` defers it, with the Companion cross-ref |
| 702.124 | Partner, incl. partner with, choose a Background, Doctor's companion | ❌ (`EnchantmentType::Background` exists as a data-type, no mechanics). CR 702.124a collects all five partner abilities under one keyword — they were 903.12/903.13 in an older CR |

**Other variants in CR 9 (Brawl, Planechase, Archenemy, Vanguard, etc.) — ❌ not started.**

---

## Deferred Migrations

**Purpose:** track technical debt incurred by forward-looking scaffolding. Each entry is a migration owed to a future system before that system can safely land. These don't show up as test failures today because the dependent system doesn't exist yet — which is exactly why they're easy to forget. Any time a new forward-looking stub is added, it should be recorded here.

**How to use this section:** before opening the first ticket of a listed target system, re-read that system's subsection and treat the items as prerequisites to schedule before or alongside the system's core work.

**Every open item names its home on a `**Slotted:**` line (gated 2026-10-09).**
The line names a phase code or `roadmap-v2.md` §3a row still to come (Phases 9
and 10 by name, which have no rows yet); or "none — a record". An item is
slotted in the commit that files it, a phase reads its list at its first ticket
(`python plans/check_state_of_play.py --slotted <code>`), and `--check` fails on
an open item with no home, on one slotted only to phases that have landed, and
on a number used twice in one run. A mechanical fix takes a phase or a row as
much as a design does (`engineering-practices.md#gaps-a-phase-finds`): the slot
"with the first registered card that …" was retired at #294's review (the
owner, 2026-10-26), since a gap with printed customers takes a route row.

**What does not belong here (adopted 2026-09-12, RE-6's review).** A wrong
answer sized under about thirty lines, with a fixture that can prove it, is
**fixed in the PR that found it**, not recorded. This list is what a *later
system* has to carry — a facility that does not exist yet, an arm with no
customer, a wrong answer whose fix is a phase — and an entry longer than its
fix is the sign it should have been a commit. RE-6's first cut recorded six
entries and four were that shape (`replacement-architecture.md` §11 item 67).
**The backlog of small fixes as of 2026-09-12**, read off every open item's
own `**Sized:**` line, for a miscellaneous PR: items 12 (an explicit `None`
toughness arm, 10 lines), 49 (`is_prohibited`'s entering-permanent leg, 20),
84 (two dead helpers, 20), 103 (a `debug_assert!` on the swallowed filter
`Err`, 10), 117 (land drops reset at turn begin, 10), 118 (the repeated
cleanup step announced, 10), 32 (`DeckLimits` validated, 40) and "Before card
breadth" item 1 (CR 208.3's no-P/T gate, 10) — about 130 lines of engine and
their fixtures, no new arm among them; plus two perf items that want the A/B
beside them, 22 (the counter fast path's set, 15) and 50 (one enumeration per
CDA, 30), and one harness diagnostic, 104 (an activation counter, 20). The
other small-sized items are each one card or one system away and stay.

**Every open item is a wrong answer or a missing facility; reachability is
the axis the rows split on** (2026-09-13, RE-4's review). "Unreachable" says
no fuzz game can produce the wrong answer today, never that the answer is
right — an item that wrote "unreachable rather than wrong" meant "wrong, and
unreachable", and the phrase is retired.

**And an item is not closed by an empty Scryfall query** (2026-09-14, RE-5's
review). A facility the CR states is owed whether or not a card prints it —
a card can be printed next set, and custom card creation is a post-v1 goal.
The reachability line says "no printed producer", never "nothing owed", and
a fixture test is the customer until a card is.
`engineering-practices.md#gaps-a-phase-finds`; item 43 is the one that was closed that way and reopened.

**Item ids are section-scoped, not unique (decided 2026-09-03).** Four runs
share the numbers 1–65: the main run, which spans every dated "Found by …"
subsection, and one run each inside "Before Layers", "Before card breadth",
"Before Triggered abilities" and "Before Commander". Cite an item with its
section — "'Before card breadth' item 4", "main item 46" — and never bare;
`CLAUDE.md`'s critical path is a third namespace ("critical-path item 7") and
each architecture doc's §11-style findings a fourth
("`replacement-architecture.md` §11 item 5"). Renumbering into one space was
considered and not done here: it would rewrite ~30 item headings and the 477
"item N" citations counted across `plans/`, `CLAUDE.md` and `mtgsim/` for a diff
that would bury this triage, and it would still leave the critical-path
collision. The durable fix is a prefix (`DM-46`, `CP-7`, `RA§11-5`) swept
through every citation as its own mechanical PR; it is step 5 in the audit's
order below.

**Not done 2026-09-14, and this is where the next person should look.** It was
put to `refactor/object-set-rename` as a rider — same kind of sweep, same "its
own PR" argument — and declined, but the reason is not "later": it is that the
two sweeps are not the same shape. A type rename has a compiler and a
byte-identity check behind it; a citation prefix has neither, because the
citations are prose. Re-derived 2026-09-14 against the live tree (`plans/`,
`CLAUDE.md`, `mtgsim/src`, `mtgsim/tests`, archive excluded): 104 bare
"item 6"/"item 6's" against 62 already qualified, 166 in all. Deciding which
namespace each bare one meant is a *reading* of every site, not a
substitution — a `sed` that guesses wrong makes a citation confidently point
at the wrong item, which is worse than one that is merely ambiguous. So it is
owed as a PR with a human-checked table, not as a mechanical pass, and it
should be sized that way when it is taken.

**Closed items are evicted to `plans/archive/codebase-state-closed.md`
(2026-09-09).** An item leaves when its dated verdict says `closed` and leaves a
three-line stub behind — the heading, the verdict's closing sentence, and a
pointer — so every "item N" citation still resolves at its own number and
nothing is renumbered. The archive is a record of finished work, keyed by the
same section-scoped ids. **The eviction is the closing PR's job**, the same way
the verdict is: close it, stub it, append the body.

### Deferred Migrations, measured (2026-09-03) — and triaged the same day

**Asked on review after RC-5 added 13 items in one PR**, the largest single
addition this section has taken. Measured first, then triaged (steps 1 and 2
of the order below) in `docs/deferred-migrations-triage`. The live counts are
on `plans/state-of-play.md`, which derives them and is checked in CI; these are
the dated snapshots on either side of the triage. The parser changed between
the two columns and the change is itself a finding: the old one counted any
column-0 `N.` line, so it took this block's own four-step list and two lists in
prose for items, and it could not see the lettered sub-items (`7a`–`7h`,
`16b`–`16e`) at all. It now counts `Na.` too, the prose lists use the `)`
delimiter, and it reads the dated `**Reachability (YYYY-MM-DD):**` verdict every
open item now carries.

| | before, old parser | before, this parser | **after** |
|---|---:|---:|---:|
| Deferred Migrations, lines | 2,896 of 3,111 (93%) | — | **3,726 of 3,941 (94%)** |
| numbered items | 108 | 119 | **112** |
| closed / struck, still in the file | 20 | 23 | 21 |
| open — unreachable, and says why | 23 | 23 | 55 |
| open — reachable, **wrong today** | — | — | **5** |
| open — reachable, not wrong (perf, a name, a harness) | — | — | 9 |
| open — nothing to build; a record for a later phase | — | — | 22 |
| **open — reachability not stated** | **65** | **73** | **0** |
| open items carrying `**Sized:**` | 21 | 20 of 96 | **91 of 91** |

**What the triage found.** Every open item now names the card, stub or code
path that decides its reachability, dated, and carries a size — a range, a
pointer to where it is already sized, or "unknown until X", which is itself a
size. The verdicts that were not what the entry said:

- **Five items are reachable and wrong today — four distinct wrong answers,
  each a bug report filed as a deferral.** The CR 704.5d token sweep emits
  `TokenCeasedToExist` in `HashMap` order when two tokens leave in one sweep
  (main item 6; the `stress` pool reaches it through Kalitas's Zombies). Sutured
  Ghoul dies as a 0/0 after exiling a real creature — counted: 6 of 27 entries
  in 40 `--require` games, once per seven games (main item 59; waits on CR 607).
  Master Biomancer's Mutant type is missing, unobservably (main item 60). And
  **Humility before Citanul Hierophants leaves the Hierophants' mana grant on
  every creature Humility just stripped** ("Before Layers" items 7b and 8, one
  board): both cards are in `PERFORMANCE_POOL`, a creature under Humility taps
  for mana, and it is the CR 613.8 dependency case the entry had filed as three
  things away — pinned by
  `test_humility_before_hierophants_does_not_yet_retire_the_grant` so the
  board-wide pass has to flip it.
- **One "unreachable" claim had gone stale — 7b's — of the 23 the old parser
  counted**, and one had gone stale the other way: the CV-1 review's C6 called
  main item 10 a live wrong answer through Giant Growth, and it is not, because
  nothing returns an object. So the rate is about one stale verdict in twenty
  over the seventeen PRs since the oldest of them (RA-3, 2026-08-25). That is
  cheap enough to make a rule of: **re-derive the verdicts that name a thing a
  phase built** — a card, a stub, a primitive — **at that phase's close, and run
  the whole pass every 15–20 PRs.** The dates on the verdicts are what make the
  second half checkable.
- **One item was closed and never struck** — main item 5, CR 601.2a's
  announcement, closed by RC-4b under item 51's number. One was stale rather
  than wrong: "Before Commander" item 3 still said only CR 903.9b was missing,
  and both halves of command-zone redirection landed with RB.
- **`plans/handoffs/cv-1-review.md`'s six open items are absorbed** as main
  items 66–68 plus three dispositions, and both that file and the triage's own
  handoff are deleted, as their contract says.
- **Two stale local branches were deleted** — `replacement/rc-2-enter-battlefield`
  and `phase-ld-part-b`, one docs commit each, both already in `main` by
  another route (item 44's text; the CR 613.7a wording in
  `layers-architecture.md`).

**The order, re-recorded.** (1) reachability and (2) size are done above.
~~**(3) Collapse the 21 closed items to one line each**, pointing at the
commit~~ — **done 2026-09-09, at 37 items rather than 21**, and as an eviction
to `plans/archive/codebase-state-closed.md` rather than a deletion: the text is
the reasoning, and `git log` holding it is not the same as a reader finding it.
**(4) Splitting the file — asked and answered by (3) rather than taken.** The
objection stands exactly as written: this file wins over every other doc, and a
*Deferred Migrations* that lives elsewhere is one more doc to forget. But that
objection is about the **open** items, and nothing open moved — the live section
is still the whole of the live ledger, and only finished work left. So (4) is
closed as "no", not deferred. **(5) The id prefix sweep** — the namespace decision is in the section header: ids stay
section-scoped, cited with their section, and the durable fix is a prefix
(`DM-46`, `CP-7`) swept through the 477 "item N" citations across `plans/`,
`CLAUDE.md` and `mtgsim/` as its own mechanical PR.

**Should the next phase wait for any of it?** No. What gated correctness was
(1) and (2), and the four wrong answers above are the phase-independent output:
the token order is a five-line fix with a test, the Ghoul is CR 607's, the
Mutant type is a phase of its own, and Humility + Hierophants is critical-path
item 7's, already scheduled before Phase 8 breadth.

### Before Replacement effects (CR 614–616)

**The phase has an architecture doc as of 2026-08-24: `plans/replacement-architecture.md`.** It is authoritative for the type shapes, the CR 616.1 pipeline, the ETB look-ahead frame, and the RA–RE sequencing; item 3 below *is* its Phase RA. This section stays the status ledger.

**RA ships as three PRs (sized 2026-08-25, `replacement-architecture.md` §9).** RA-1 = the `ActionContext` sweep + `ZoneChangeCause`; RA-2 = the six routing tickets; RA-3 = batch form, LKI/cause/batch-id payloads, the three bypass closures, and the death-event demotion. Ticket numbers below are stable and cited by §9.

**Status 2026-09-02: Phase CV-1 ✅ — the copy spine (CR 707, layer 1a).**
`copy-effects-architecture.md` §7a carries the five findings and the
measurement; this is the state ledger. What landed:

- **`layers::copy`** — `CopiableValues`, and `copiable_values(game, id)` as the
  engine's one capture point. CR 613.2c makes copiable values the *output* of
  layer 1, so the capture is `compute_to_ceiling` at `END_OF_LAYER_1`: an
  existing entry point at a ceiling the existing array already indexes, with a
  `debug_assert` pinning the constant to `LAYER_ORDER` so `face-down-and-morph`'s sublayer split
  is a test failure rather than a silent read one sublayer early. Deliberately
  **not** `EffectiveCharacteristics` reused — that type carries `controller`,
  and `compute.rs`'s `any_control_changing` fast path proves itself on the claim
  that Layer 2 is the only channel that writes one.
- **`EffectModification::CopyFrom(Box<CopiableValues>)`**, applied at
  `LAYER_ORDER[0]`, replacing every characteristic channel at once. Layer 1 had
  been a slot the walk always visited and nothing ever occupied.
- **`EffectPrimitive::Copy(CopyRoles, Duration)`.** `CopyRoles` has two arms because
  the two cards bind the atom's target to opposite roles: Cytoshape targets what
  *becomes* a copy and chooses its donor; Mirrorweave targets the donor. The
  `{ from, to }` product was rejected — two of its four combinations are
  unreachable states.
- **`Question::ChooseObjectToCopy`**, its own decision site rather than
  `ChooseWithoutTargeting`, which a choice at resolution asks. There the chosen object
  is what the primitive acts on; here it is the opposite, and a DP heuristic
  keyed on the recipient kind would read the donor as the victim. Item 40 holds
  by construction: one prompt, and the chosen id is a local that never spans a
  second decision. Asked only with two or more candidates (CR 102.2's shape), so
  no existing scripted test gained a prompt.
- **Both legs of item 16**, and there were three ETB scans rather than the two
  that item recorded — see it, above.
- **Three cards.** Cytoshape (`PERFORMANCE_POOL` 62 → 63); **Mirrorform**,
  added in review as the card that turned the donor exclusion from structure
  into a field — it prints Mirrorweave's shape without the word "other", so its
  affected set includes the target, and `CopyRoles::OthersCopyRecipient` could
  not express it (`plans/handoffs/cv-1-review.md` A1); and Mirrorweave, which
  is the crate's **first registered card with a simplified hybrid cost** —
  audited, not assumed: of the 70 registered cards, checked against Scryfall,
  Mirrorweave is the only one whose printed cost carries a hybrid or Phyrexian
  symbol. **`inside_out` is a fixture and has never been registered**, which is
  the whole of the 2026-08-24 precedent: it prints `{1}{U/R}`, the crate spells
  it `{1}{U}`, and it stayed out of `registry.rs` rather than misrepresent the
  card. Mirrorweave is registered as `{2}{W}{U}` — a strict *subset* of the real
  card's legal payments — because `ManaSymbol::Hybrid` exists and no payment
  path handles it, so a verbatim cost would make the card *silently uncastable*.
  The precedent was right there and is wrong here for a reason about the pool
  rather than the card: Inside Out's engine path (Layer 7d) had a registered
  substitute in Merfolk Thaumaturgist, and Mirrorweave and Mirrorform are the
  only consumers of `CopyRoles::FilteredCopyRecipient`. **The first real hybrid payment path should delete
  the approximation and this paragraph together.**
- **The CR 613.2 sublayer inversion, fixed in the last two places it lived** —
  `compute.rs`'s `LAYER_ORDER` doc and `layers-architecture.md` §7 with its
  `Layer` code block and its algorithm sketch. 1a is copy, 1b is face-down.
- **A trace page**, `plans/traces/cv-1-a-copy-is-a-snapshot.html`: a Cytoshape
  resolution from the choice to the row, the row read back, the copied anthem and
  its leg-2 row, and CR 707.4's re-copy tearing that row down through the
  existence check rather than through a removal path.

**The measurement says the engine is exactly free.** Three binaries, interleaved,
200 games / seed 12345 / `--threads 1`, medians of five: **B (CV-1's engine,
pool unchanged) matches A (`main` at 103acf1) to the digit on every counter** —
100,496 walks, 136,402 frames, 1.36 frames/walk, 567 gathers — and their event
streams are **40/40 byte-identical**. What moved is the pool: `Frames/walk`
1.36 → 1.37 — **and that is game content, not a mechanism.** The first draft
of this entry attributed it to Citanul Hierophants being copiable, which was a
guess stated as a fact and does not survive arithmetic: Cytoshape resolves **16
times in 200 games** (counted, `--dump-events`), each row lives for the rest of
one turn, so copy rows exist during ~16 of ~6,160 turns and could account for at
most ~0.2 of the 0.7 percentage points even if every one had copied a static
ability. C also plays *different games* — a 63-card pool, not 62 — and its
walk count moved —0.5% and its turns +0.3% in the same run. The ratio shift is
inside that. **The mechanism that would raise `Frames/walk` is real** (a copied
static ability is an `EffectOrigin::StaticAbility` row and pays what a printed
anthem pays); this sample cannot see it. **The timing column separates
nothing** and the phase says so: run-to-run spread for one binary at 200 games
was —4% to +6% here, and B read *faster* than A while playing identical games.
`layers-architecture.md` §12's 5.2—8.0→ figure is the CR 604.2 check
*without its gate*, and a copy row never pays it — `EffectOrigin::Resolution`
short-circuits before any frame is computed. The phase was sized expecting its
risk in the copy row; the copy row is the cheap half.

**`--dump-events` is a weak instrument for this track**, which is worth knowing
before CV-2. Registering a row is not an observable action, so the event stream
sees a Cytoshape reach the graveyard and nothing else, in both arms. Every
divergence found (2 on `performance` A vs C, 7 on `stress` A vs B) is the first
differing *draw*, i.e. the pool changed size. **Reachability, counted:**
Cytoshape resolved once in 40 `performance` games, Mirrorweave twice in 40
`stress` games — thin, and named as thin. Determinism holds: three
`--threads 1` runs per pool, byte-identical outside `=== Timing ===`, 0 errors,
0 panics, 0 turn-limit hits.

**What CV-1 did not build**, deliberately: `Duration::Indefinite` (CV-1b, blocked
on item 10); the ETB path, CR 708 and CR 729, untouched; `is_copy`, still with no
writer; and `CopiableValues.back_face`, which
`copy-effects-architecture.md` §3.2 specifies and which was **omitted** — a
field no producer writes and no reader reads is a Deferred Migrations line bought
for nothing, and `double-faced-cards` adds it in the commit that populates it.

**Status 2026-09-02: Phase RC-4 ✅ — CR 614.12's look-ahead frame.** `replacement-architecture.md` §9's RC-4 subsection carries the six findings; this is the state ledger. What landed:

- **`layers::compute_as_entering`** — the frame. A `Lookahead` (`engine/layers/lookahead.rs`: the object, its proposed controller, the pending `EnterMods`, and the rows its own static abilities would generate) threaded through `FrameCache`, read by the two accessors every concrete-state read in `compute.rs` now goes through — `entity` for the battlefield-entity facts and `rows_in_layer` for the registry slice. Both answer for the would-be permanent when the object being computed is the entering one and off the real board for everything else, which is how §5b's asymmetry falls out of the structure. A read-side overlay, **no `GameState` clone anywhere** (§11 item 5). It lives on the stack: item 40's test is "drop it and re-derive", and the frame is a pure function of `GameState` and the proposal, so it is bookkeeping.
- **`replacement::EntryFrame`** — the frame per pipeline iteration (CR 614.12 clause 1), computed only when a filter-scoped `affected_objects` asks. `gather::set_affects` and `restriction::is_prohibited` both read it, for an `EnterBattlefield` — which since RC-4b is also the zone change onto the battlefield, so the frame has one basis.
- **CR 614.17d** in its two printed shapes. "Can't enter the battlefield" watches the zone change, because a refused entry would strand the card in the battlefield zone with no permanent (`propose_entry` is still loud about that); "can't have counters put on it" is asked as the `AddCounters` it is (CR 122.6) at the moment an `EnterWith` would add them (`replacement::strip_prohibited_counters`), refusing the counters while the entry goes on — Melira's ruling. `cant-effects-architecture.md` §5.3.
- **CR 616.1b** — `Rewrite::EnterUnderControlOf(PlayerRef)`, its class derived from the rewrite so a card cannot file it under `Other`. "An opponent of your choice" with several opponents is a prompt to the effect's controller (`Question::ChooseEnteringController`), made before the permanent enters — CR 614.12a's timing, claimed partially.
- **`AmountExpr::CountOf`** — its first static-context evaluator, over `battlefield_ids_ordered` at the current `layer_index`, memoized within the walk. The entering object is invisible to it because it is not on that list: §5a's Thassa boundary, structural.
- **§11 item 19** — CR 616.1 no longer prompts when every member of the bucket is an `EnterWith` whose applicability no `EnterMods` field can move; item 47 below has the three expiry conditions and the debug-build check. Containment Priest landed first, so the multi-candidate branch is still reached by a registered board.
- **`GameAction::EnterBattlefield` carries the zone change that brought the object** (`None` for a token), because CR 601's "was it cast" is unrecoverable a moment later; `EventPattern::EnterBattlefield { cast }` projects it.
- **Three cards.** Containment Priest and Dryad Arbor (stress pool), Keldon Warlord (`PERFORMANCE_POOL` 61 → 62). Wall of Stone gains the Wall subtype it always printed. Two fixes rode along: CR 205.1a in `land_types::apply_set_subtypes` — Blood Moon made Dryad Arbor a Mountain with no creature type; shown failing first, own commit — and the pool's color check reading color indicators (CR 204.1).
- **`targeting::object_matches_filter` takes one layer walk per filter** instead of one per leaf, and only when a leaf reads a characteristic; the entry path matches against the frame through `object_matches_filter_in_frame`.

**The measurement, three binaries.** Interleaved in one sitting, 50 games / seed 12345 / `--threads 1`, medians of seven rounds: `main` at 1045b70 (A), RC-4's engine with the pools exactly as `main` had them (B — the three cards unregistered, Keldon Warlord out of `PERFORMANCE_POOL`), and RC-4 shipped (C).

| | A: main | B: engine, pools unchanged | C: shipped |
|---|---|---|---|
| performance walks | 108,632 | 108,709 | 93,854 |
| performance frames/walk | 1.25 | 1.25 | **1.45** |
| performance ms/game | 99.1 | 102.2 (+3.2%) | 122.2 |
| performance ms / 1,000 walks | 0.912 | 0.940 (+3.1%) | 1.302 |
| stress walks | 98,843 | 98,889 | 85,738 |
| stress frames/walk | 1.20 | 1.20 | **1.31** |
| stress ms/game | 76.6 | 77.9 (+1.6%) | 80.9 |
| stress ms / 1,000 walks | 0.775 | 0.787 (+1.6%) | 0.944 |

**The frame is close to free; the count is the quadratic it was said to be.** B against A is the overlay's cost with nothing new on the board. Walks and frames are within 0.1% and 0.6%, and those deltas are game content rather than per-walk cost — the suppressed prompts shift the random agent's stream (below), so B plays slightly different games. On time B read slower at 50 games — +3.2% / +1.6%, slower in 5 of 7 `performance` rounds and 4 of 7 `stress` rounds — which §11 item 5 says to treat as the indirection leaking into the hot walk. Re-run at **200 games, three interleaved rounds**, it reversed on `performance` (B 84.1 ms against A's 86.0, **−2.2%**; per 1,000 walks 0.799 against 0.811) and held at **+1.1%** on `stress` (72.1 against 71.3; per 1,000 walks 0.769 against 0.761). Both are inside the run-to-run spread, so the 50-game number was noise, and inspection of the hot walk finds only what the overlay has to add to every frame — one `Option` check on the look-ahead at the seed, the zone gate and the row iterator, and CR 122.1a's two counts read once per frame rather than only at layer 7c. No leak found by measurement or by reading. What moved in C is **`Frames/walk`** — 1.25 → 1.45 on `performance`, 1.20 → 1.31 on `stress` — and that is Keldon Warlord: a walk of the Warlord asks every permanent's frame at layer 7a's ceiling, memoized within that walk, so it costs 1 + N frames where an ordinary walk costs about 1.25. Per 1,000 walks C is +38% over B on `performance`, which is the pool (the Warlord entered 18 times in 40 games) and not the engine: the walk that got expensive is the one `layers-architecture.md` §12 says gets expensive, and critical-path item 7's cross-call memoization is the lever, exactly as before this phase. Games also got shorter (31.7 → 28.7 turns on `performance`; a 4-mana */* that is usually 3/3 or 4/4 ends games), so `Layer walks` per game fell while each walk cost more.

**Event streams: every divergence is a suppressed prompt.** 40 games / seed 12345, `--dump-events`, canonicalized — both ObjectId spellings, per game — and diffed A against B, with the first divergence per game attributed rather than the whole stream (a behaviour change cascades: `RandomDecisionProvider` draws once per prompt, so one skipped prompt moves every later choice). **33 of 40 `performance` games and 32 of 40 `stress` games are byte-identical**, and every one of the 15 that diverge has, ahead of its first differing event, a CR 616.1 prompt RC-4 no longer asks: a Chainbreaker or Idyllic Beachfront entering under one Root Maze (11 games), or a land entering under two or three Root Mazes (4 games — two of one player's, or one of each player's, both apply to any entering land). No identical game contains a suppressed prompt. A against C differs from the first deck, which is the pool and not evidence of anything.

**Determinism holds.** 200 games / seed 12345 per pool, three `--threads 1` runs each, byte-identical outside `=== Timing ===`; `--threads 8` differs from `--threads 1` only by the header line that names the thread count, with the results and engine-work blocks identical. 0 errors, 0 panics, 0 turn-limit hits on both pools. The known `TokenCeasedToExist` reordering (item 6) did not appear.

**Reachability, counted rather than assumed** (40 `stress` games, C): Containment Priest entered 13 times, Dryad Arbor 7, Keldon Warlord 18, and the Priest exiled a Dryad Arbor twice — the non-commuting bucket, prompting in a fuzz game.

**What RC-4 did not build.** CR 614.13/13a/13b, the batch-scoped frame and a dynamic `EnterWith` amount are **RC-5** (`replacement-architecture.md` §9, sized before code); CR 616.1c is CV-2's. Grist and the Theros gods stay blocked on item 7f, not on the frame. Tests 823 → 853 (25 integration, 5 unit for the overlay, 1 unit for CR 205.1a; one RC-3 prompt test folded into its neighbour). `specdb owed` unchanged; ATOM-616.1b-001 claimed in full, ATOM-614.12a-001 and ATOM-614.17d-001 partially with the reason on the test.

**Status 2026-09-02: Phase RC-3 ✅ — CR 614.12's membership rule, both directions.** `replacement-architecture.md` §9's RC-3 subsection carries the findings; this is the state ledger. What landed:

- **`compute.rs::effect_applies_to` gates on the battlefield *zone*, not on `game.battlefield` membership.** `move_object` writes `obj.zone` before the `EnterBattlefield` performer builds the `PermanentState` — RC-2's one-`emit`-wide window — so an entering permanent is in the zone with no entry, and the stricter question kept CR 614.12 clause (3)'s "continuous effects that already exist and would apply to the object" away from every entry. Hidden zones are untouched: a card in hand still has `zone == Hand`, so nothing new reaches a library or a graveyard.
- **`gather`'s source 1a admits `ObjectSet::ThisObjectOnly` only** (`SelfScope::EnteringSelf`). CR 614.12's parenthesis — "if they affect only that permanent (as opposed to a general subset of permanents that includes it)" — is a membership rule, so it is here rather than in RC-4's overlay. Without it an entering Orb of Dreams finds its own "Permanents enter tapped" through `set_affects`, which matches a `Filter` against any object in any zone, and taps itself.
- **RC-2's two known-wrong answers are now right.** The first is the one RC-3 named: a tapland under Blood Moon enters **untapped** (CR 305.7 strips the ability first), reachable in a fuzz game from cards already in the pool. The second was *not* Humility + Chainbreaker — that pair is a further consequence of the same line, real and tested, but RC-2 never listed it. RC-2's second was `default_enter_mods` and a filter-scoped Layer 4 effect, and RC-3's ledger misstated which direction changed (corrected 2026-09-02, RC-4): `default_enter_mods` reads *printed* loyalty and gates on the *effective* type, so "a planeswalker made one by a Layer 4 effect" has `loyalty: None` and enters with no counters either way. What the line changed is the inverse — a planeswalker whose type a filter-scoped effect **removes** now enters with **no** loyalty counters, because CR 306.5b gives the ability to "a planeswalker" and on that battlefield it is not one. `phase_rc4_integration_test::test_a_planeswalker_whose_type_a_filter_effect_removes_enters_with_no_loyalty` is the test; RC-4 routed the read through `compute_as_entering` so it is the CR 614.12 frame that answers, not `has_type` on a printed card.
- **`base_controller` grew a `resolving` leg.** `resolve_top_of_stack` takes the `StackEntry` before it resolves anything, so the battlefield and stack probes both miss for the whole resolution and the owner fallback answered — right for a land drop, wrong for a spell cast by a non-owner (CR 110.2b). RC-3 owns it because RC-3 is what makes `ObjectFilter::ByController` askable of an entering permanent. **It fixes a wrong answer no registered card can produce**: `check_cast_legality` refuses "another player's spell", so the test builds the owner/controller disagreement after an ordinary cast. Confirmed rather than argued — event streams at 40 games are **40/40 identical on both pools** with and without the leg. The trap it removes belongs to whoever relaxes that check — the Commander track and Phase RE both want to.
- **One card: Root Maze** (`{G}`, "Artifacts and lands enter tapped"), `PERFORMANCE_POOL` 60 → 61, plus `ObjectFilter::Or`. **Not for RC-3's own claim** — that one needed no new card and the argument is in the card's doc comment: Blood Moon and Humility were already in the pool, both are filter-scoped layer effects, and RC-2 had already put two permanents that enter modified in beside them, so the gate change widens a path the pool walks rather than opening one. Root Maze is for the gap RC-2 left by mistake (see the correction under RC-2 above): **CR 616.1's multi-candidate branch, reachable since RB merged and registered by nobody**, which is the identical failure RB shipped with Kalitas.

**The measurement, and it says the gate is free.** Interleaved A/B in one sitting against a same-day `main`, 50 games / seed 12345 / `--threads 1`, with a third binary carrying the gate change and *not* Root Maze so the engine and the pool could be separated (RC-2's lesson, applied):

| | main | RC-3, card unregistered | RC-3 shipped |
|---|---|---|---|
| performance walks | 99,877 | 100,556 (+0.7%) | 108,632 |
| performance frames/walk | 1.24 | 1.24 | 1.25 |
| stress walks | 93,245 | 98,099 (+5.2%) | 98,843 |
| stress frames/walk | 1.16 | 1.17 | 1.20 |
| ms/game, performance (median of 7) | 80.6 | 81.2 | 92.3 |
| ms/game, stress (median of 7) | 63.3 | 68.1 | 72.4 |

**`Frames/walk` was the number to watch and it did not move.** The fear was that admitting non-battlefield objects to filter matching would make `object_matches_filter` request other objects' frames, at the 5.2×–8.0× the ungated CR 604.2 existence check measures (`layers-architecture.md` §12). It does not, because the gate admits objects in the battlefield *zone* — outside a one-`emit`-wide window per entry, the same set as before. Normalised, ms per 1,000 layer walks moves **0.807 → 0.808 on `performance` (+0.1%) and 0.679 → 0.694 on `stress` (+2.2%)**, seven interleaved runs each. So the gate costs essentially nothing per walk; the `stress` walk count rises 5.2% because the games get *longer* (29.6 → 30.6 turns), which is the behaviour change paying for itself, not the predicate. The shipped column is not comparable to either, because the pool changed — §3.1.

**Event-stream check, and the shape of the answer is the point.** 40 games / seed 12345, `--dump-events`, canonicalized and diffed against a same-day `main` with Root Maze unregistered. **36 of 40 `performance` games and 34 of 40 `stress` games are byte-identical**; every one of the 10 that diverge has a Humility or a Blood Moon on the battlefield before the divergence and a permanent that enters modified entering under it. Unlike RC-1's pure deletion, a real behaviour change cascades — the whole-stream diff is meaningless after the first divergence — so the checkable claim is the **first** divergence per game, and all ten are Chainbreaker not dying to CR 704.5f, Adaptive Shimmerer hitting for 3 less (its three +1/+1 counters), or an Idyllic Beachfront that never needed untapping.

**Determinism holds.** `--games 200 --seed 12345 --threads 1`, three runs per pool, byte-identical outside `=== Timing ===`. `--threads 1` vs `--threads 8` produce identical engine-work counters on both pools, which is the check §82's stored fixtures made real. 0 errors, 0 panics, 0 turn-limit hits. The `stress` pool's known `TokenCeasedToExist` reordering (Deferred Migrations item 6) did **not** appear in two same-binary `--dump-events` runs at 40 games — it is a `HashMap`-order flake, so absence is not a fix and item 6 stands.

**One methodology note worth keeping.** A raw `diff` of two `--dump-events` files always fails: `ObjectId` is a per-process v4 UUID, so every line carrying one differs between runs of the *same* binary. Both the 8-hex short form and the full UUID form appear in the dump, and canonicalizing only the short form leaves four games per pool looking falsely divergent. Canonicalize both, per game, before concluding anything.

**What RC-3 did not build.** No `compute_as_entering`, no accessor pair, no `GameState` clone — all RC-4's, per `replacement-architecture.md` §11 item 5. RC-3 removed a gate; RC-4 builds the frame. **ATOM-614.12-001 stays unclaimed in full** and is a type-surface gap rather than a behaviour one: its board is Yixlid Jailer ("cards in graveyards lose all abilities") and `ObjectFilter` has no zone leaf, so the scenario is inexpressible. The engine's answer is right for the right reason — `move_object` has already left the graveyard when `gather` asks — but nothing can demonstrate it, so the Blood Moon test claims it partially and the atom waits for a zone-scoped filter.

**Status 2026-09-01: Phase RC-2 ✅ — entering the battlefield is a proposed event.** `replacement-architecture.md` §9's RC-2 subsection carries the eight findings; this is the state ledger. What landed:

- **`GameAction::EnterBattlefield { object, controller, mods }`**, proposed by `perform_action`'s `ZoneChange` arm the statement after it emits, and performed by `place_on_battlefield`. `EventPattern::EnterBattlefield`, `Rewrite::EnterWith(EnterMods)`, and `EnterMods { tapped, counters }` with a `merge` that is CR 616.1f's accumulation — status is `|=`, counters are `+` per kind.
- **`init_zone_state` is deleted.** It created the `PermanentState` from inside `move_object`, below the chokepoint. CR 110.2b's default controller — `GameState::resolving`'s only reader since RC-1 — is now `GameState::default_enter_controller`, read at the proposal. The field still has exactly one reader.
- **`init_etb_counters` is deleted.** CR 306.5b's loyalty is `GameState::default_enter_mods`, which *seeds the proposal* — so Phase RE's counter doublers will replace it with no further work. It is the first thing in the engine to be modelled as "what the rules say this permanent enters with" rather than as a direct write.
- **One emitter.** `GameEvent::PermanentEnteredBattlefield` was emitted by `stack.rs` for a resolving permanent spell and by `resolve.rs` for a token, and **not at all for a land drop** — the most frequent entry in the game. The performer emits it now, once, with the *effective* controller (CR 400.7a's Layer 2 row has already moved a stolen permanent spell by then).
- **`gather` grew source 1a and a gate leg**: the entering permanent itself, read off its effective ability list, ahead of the fast-path gate. Without it every "this permanent enters tapped" is dead text, because `replacement_ability_sources` is written by `register_static_effects` *inside* the performer. `chooser_for_event` reads CR 616.1's chooser off the proposal, because an entering permanent has no controller for `controller_or_owner` to find.
- **Two cards, one per half of `EnterMods`**: Idyllic Beachfront (CR 110.5b) and Chainbreaker (CR 122.6a). `PERFORMANCE_POOL` 57 → 59; `engineering-practices.md#cards-and-pools`'s table re-recorded. A third, **Adaptive Shimmerer**, is registered into the stress pool alone: a 0/0 is the only board state that dies if CR 122.6a's counters arrive after the entry is observable, and until it existed that claim rested on a fixture the registered pool could not build (`engineering-practices.md#how-many-cards-a-mechanic-owes`).
- **Event-stream check**: at 40 games / seed 12345, canonicalized and diffed against a same-day `main` binary with the new cards unregistered, **the only difference is one added `ETB` line per land drop** — 708 on `performance`, 699 on `stress`, zero deletions, zero reorderings.

**One performance finding, and it is about the measurement rather than the code.** RC-2 is the first phase to put static replacement sources into `PERFORMANCE_POOL`, so `gather`'s board-level fast path — "is anything here a replacement source" — is true from the first tapland onward and the sweep walked *every* permanent with a full `compute_characteristics` per proposed action. The exit-criterion A/B ran with the new cards unregistered and so measured the gate closed. A **per-permanent** gate (the same predicate one object at a time, exact by the same argument, byte-identical event streams) is worth **10.3% of total game time on `performance` and 9.2% on `stress`**. The lesson generalizes past this phase: *an A/B that neutralises a PR's card additions measures the engine and not the game*, and both numbers are worth having.

**Two known-wrong answers it leaves, both RC-3's one line** (`compute.rs`'s `game.battlefield.contains_key` gate in `effect_applies_to`): no filter-scoped `ContinuousEffect` reaches an entering permanent, so Blood Moon does not strip an entering tapland's "enters tapped" (the real ruling says it does), and `default_enter_mods` would miss a planeswalker made one by a filter-scoped Layer 4 effect. `tests/phase_rc_integration_test.rs::test_blood_moon_does_not_yet_strip_an_entering_taplands_ability` asserts the wrong answer on purpose so RC-3 has to flip it.

**And one claim it got wrong, corrected 2026-09-02 before RC-3's line was written.** RC-2 recorded in four places — this block, `phase_rc_cards.rs` twice, and `replacement-architecture.md` §9 finding 7 — that *no* `ObjectSet::Filter` effect reaches an entering permanent, and concluded that CR 616.1's multi-candidate branch was unreachable until RC-3. **Both halves are false and neither was ever true.** `ObjectSet` is matched by two different functions on two different paths: `compute.rs::effect_applies_to` (`:629`) gates `ContinuousEffect` on battlefield membership, while `gather::set_affects` → `GameState::object_matches_filter` matches `ReplacementDef.affected_objects` and `RestrictionDef.affected_objects` with **no gate**. Probed on `main`: a Root-Maze-shaped `ReplacementDef` (`Filter { ByType(Land) }`, `EnterWith(tapped)`) already taps an entering Forest, and with Idyllic Beachfront entering under it the pipeline produces two candidates and `ask_choose_replacement_effect_to_apply` fires. So the branch has been reachable since RB, one registered card away, and Root Maze / Kismet / Loxodon Gatekeeper / Frozen Aether were never blocked on RC-3. **The generalizable error is naming a mechanism by its type rather than by its call path** — "an `ObjectSet::Filter` effect" reads like one thing and is two — and it cost the project the same unreachable-branch gap twice, after RB shipped Kalitas alone.

**Status 2026-08-26: Phase RB ✅ — the CR 616.1 pipeline is live and three consumers use it.** All nine of `replacement-architecture.md` §9's RB items shipped. What landed:

- **`apply_replacements`** — §4.1's loop, inside `execute_actions` upstream of `perform_action`. CR 616.1a–f, CR 614.5's applied set keyed on effect *instance*, CR 616.2's re-gather, CR 614.6's dropped event, CR 614.17/17c's blocked path, §4.1a's rider timing. `ActionContext.dp` has its first reader.
- **`execute_actions` is three phases, and the split is CR 704.3**: decide for every batch member against one board, then perform, then run riders. That is where §4.3's CR 101.4 APNAP ordering lives — choices in APNAP order of chooser, performance in batch order, riders last (CR 615.5). It returns `Result<Vec<GameAction>, String>` again, and the SBA sweep is the customer that earned it back.
- **New event vocabulary**: `GameAction::Destroy { source: DestructionSource }` (the outer event; its performer proposes the inner `ZoneChange`), `AddCounters`, `RemoveCounters`. `CounterKind::{Shield, Stun, Finality}`; `GameEvent::CountersChanged`.
- **Indestructible is a CR 614.17 "can't"**, checked ahead of the pipeline in `engine::replacement::is_blocked` (RB's name; RS-1 replaced it with `engine::restriction::is_prohibited`), not filtered at the two call sites that each held their own copy of it.
- **Three consumers**: counters (CR 122.1c/d/h, no card text, 164 cards), regeneration (CR 701.19a/b/c, `EffectPrimitive::Regenerate` + the rider CR 701.19a spells out), and Kalitas, Traitor of Ghet — the only RB card, chosen for difficulty.
- **Commander's two halves**: CR 704.6d as a state-based action and CR 903.9b as the rules' only `exempt_from_614_5` replacement. Since 2026-08-30 (`rb-review.md` H4) 704.6d's accepted moves join the SBA batch instead of being performed one at a time as they are offered — 704.3's "single event" is all of 704, not just 704.5, and each offer being its own event let a later owner decide against a board an earlier owner's move had changed.
- Eight primitives: four stubs given implementations (`Tap`, `AddCounters`, `RemoveCounters`, `CreateTokens`) and four new (`Regenerate`, `CantBeRegenerated`, `RemoveFromCombat`, `RemoveAllDamage`).

**Five findings where the plan and the tree disagreed, all recorded in `replacement-architecture.md` §9:** `Uses::CounterBacked` does not survive the CR text; CR 122.1c's replacement half is restricted to destruction *by an effect*; `EventPattern` ships six arms and `Rewrite` two, because an arm the pipeline cannot apply is a card that silently does nothing; `ObjectSet` and `ZoneChangeCause` had to move into `types/` to keep the crate's layering; and §4.1's loop **hangs** on a declined `exempt_from_614_5` optional without a second set.

**The blast-radius watch held.** §11 item 7 predicted that every existing test would start traversing the pipeline; **zero new `DecisionProvider` prompts** appeared, §4.1's two-candidate rule was never relaxed, and `fuzz_games --games 50 --seed 12345` is identical to the pre-RB baseline on every line. Perf: 13.01 → 13.04 ms/game at `--games 200`, medians of three interleaved runs in one worktree.

**Still owed by the replacement track**, and none of it blocks RC:

- **CR 614.15 self-replacement has a bucket and no producer.** `ResolutionContext` still has three fields (§11 item 3). Consequence worth knowing: CR 614.17c's blocked-event path always drops the event, because the only class that could survive it has nothing in it.
- **§3.3 source 2 — static abilities functioning in other zones — is still unsized.** §11 item 4 asked RB to count the cards and it did not. The *shape* question is now answerable, though: `gather`'s sweep is written, so it is a zone parameter on one loop plus a timestamp on `GameObject` (item 9's, already owed), not a separate registry.
- **CR 704.7's same-result collapse** is still per-object inside the SBA sweep and does not reach player loss; it needs `GameAction::PlayerLoses` (item 6, RE).
- **`specdb owed` is unchanged at 38** and cannot be the gate for RB, because RB is part of Phase 6 and Phase 6 also covers triggered abilities — adding it to `SHIPPED_PHASES` would arm a gate against work that has not started. The honest measure is the CR 614/615/616/122.1/701.8/701.19 slice of Phase 6: **14 atoms fully covered, 3 partial, 49 uncovered**, and all but a handful of the 49 are RC's (614.12/13, 616.1b/c), RD's (615.\*, 614.9) or RE's (614.10/11/16, 704.7). **614.7a left that list on 2026-08-30**: it was parked as RD's because it reads like prevention, but it is a proposal-side rule about an event that never happens, and moving the check off `perform_action` (`rb-review.md` H1) made ATOM-614.7a-001 partially covered. The RB-shaped remainder is ATOM-614.17a-001, ATOM-614.17b-001, ATOM-614.17c-001, ATOM-616.1a-001 and the four `BOUNDARY-DEF-614.1*` markers.

---

**Status 2026-08-25: RA-1 ✅ (PR #58 + two follow-up commits), RA-2 ✅, RA-3 ✅. Phase RA is complete.** What landed:

- `ActionContext { dp, resolution }` threaded through every mutation chokepoint. `dp` is still unread — RB is where `apply_replacements` consults it. `resolution` is read: RA-3 stamps it onto every emitted event.
- `ZoneChangeCause` on `GameAction::ZoneChange`, **11** production movers labelled. Not 10, and not 9: §11's derivation counted `change_zone` callers and missed both `resolve.rs`'s direct `execute_action(ZoneChange)` for `EffectPrimitive::Destroy` **and** `play_land`, which wrote straight to `move_object` (see the RA-3 findings below).
- **Cast rollbacks left the chokepoint.** Four `cast_spell` failure paths had been routing CR 601.2 rewinds through `change_zone` since the Phase 6 migration. A rewind is not a zone change and no replacement may see one — under RB, CR 903.9b would have redirected a commander whose cast merely failed. Now `rollback_cast_to_hand`, tagged `// ALLOW(write, cast-rollback):`.
- New events: `CardDrawn` (CR 121.5), `Tapped`/`Untapped` (transition-only per CR 603.2e), `AbilityActivated`/`AbilityResolved` (durable `(source, ability)` identity per CR 603.7h).
- `StackEntry.cast_from: Option<Zone>` and `StackEntry.ability_ref: Option<AbilityRef>`, with complementary invariants against `is_spell`.
- `perform_action`'s `Tap`/`Untap` arms are loud; `EffectPrimitive::Untap` gained the CR 608.2b guard that makes them safe.
- The untap sweep moved to `battlefield_ids_ordered` — routing it made its order observable.
- **`execute_actions`, the batch form (CR 704.3 / 510.2 / 502.1).** `execute_action` is `execute_actions(vec![action])`; the batch opens a `BatchId` that every event it emits carries, and a *nested* call joins the enclosing batch rather than opening its own (CR 120.3f makes lifelink's gain a *result of* the damage, and CR 120.4c/d process the results and then let the one damage event occur). Three callers batch: combat damage, the untap step, and the SBA sweep.
- **The SBA sweep is one event.** It used to gather 704.5f's victims, move them, and only then ask 704.5g's question. Now every condition is read against one game state and the moves are performed as a single batch, deduped per object — CR 704.7's same-result collapse, with the first condition in CR order naming the cause. `StateBasedActionPerformed` collapsed with it: one emission per check, where it had been one per action and none at all for the two creature-death sweeps.
- **`perform_action`'s `ZoneChange` arm is the only production emitter of `GameEvent::ZoneChange`.** `move_object` performs and says nothing. That is not tidiness: the arm is the only place that knows the `cause`, and the only place that can capture the CR 603.10a LKI frame *before* the object stops being a permanent. The frame is a `compute_characteristics` call taken ahead of the mutation — no overlay and no `GameState` clone; the entering-object hypothetical that needs one is RC-4's problem.
- **The three `// REPLACEMENT-BYPASS:` sites are closed** (item 2 below). `GameState::resolving` names the popped-but-not-yet-anywhere state instead of routing around it, which lets `remove_from_zone_collection(Stack)` treat a missing entry as expected for exactly that object and lets `init_zone_state` read CR 110.2b's controller. `init_zone_state_with_controller` is gone.
- **The type-specific death events are deleted, not demoted** (revised 2026-08-26 in review — a doc-comment policy was weak enforcement for something the type system can enforce). `CreatureDied`, `PlaneswalkerDied`, `LegendRuleSacrificed`, `AuraDied`, `SpellResolved` and `PermanentLeftBattlefield` are all gone. `words/display.rs` builds its line from the `ZoneChange`'s `cause` and `lki`; `fuzz_games` counts deaths the same way. Three reasons, and the third is measured: they partition one event by type and permanent types are not a partition (a Gideon is both); they name a subset without naming its boundary, which ATOM-603.6c-001 needs; and **the redundancy was hiding a bug** — `CreatureDied` was emitted only by the SBA sweep, so a creature killed by a spell never counted, and `fuzz_games` undercounted at 5.3 where the zone changes say **6.2**. That is the one fuzz number RA-3 moves, and it moves because it was wrong.
- **RA-2's exit criterion holds and is grep-provable:** the only production writes to `life_total` or `entry.tapped` are `perform_action`'s own arms. RA-3 adds the same for `GameEvent::ZoneChange` emission.

**Three findings from RA-3, where the plan and the tree disagreed:**

1) **`play_land` was a fourth, undocumented chokepoint bypass** — and the most frequent zone change in the game (18.1 per fuzz game). It wrote straight to `move_object`, which is why `ZoneChangeCause::PlayedAsLand` had zero call sites and nobody noticed. `play_land` now takes an `ActionContext` and proposes like everything else.
2) **`rollback_cast_to_hand`'s doc comment was aspirational.** It claimed a CR 601.2 rewind is unobservable, but `move_object` emitted a `ZoneChange` for it anyway. Moving emission into `perform_action` made the claim true.
3) **`GameEvent::PermanentLeftBattlefield` had no emitter anywhere.** Dead since it was written. Deleted rather than wired up — see above.

**Still owed, and newly recorded (see the numbered items below):** the CR 601.2a forward-announcement gap (item 5), and the SBA mutations that are not zone changes and have no `GameAction` variant to propose through (item 6).

The replacement pipeline is designed to sit inside `execute_action` at `engine/actions.rs:86-89`. Every mutating action must flow through there for replacements to observe them. Status:

1. **Zone-change migration — ✅ done (2026-04-18).** — archived.
    **Reachability (2026-09-03):** closed — struck 2026-04-18; predates the PR
    record.
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Replacement
    effects (CR 614–616)" item 1.

2. **Open-coded zone bookkeeping — ✅ CLOSED 2026-08-25 (RA-3 ticket 7).** —
    archived.
    **Reachability (2026-09-03):** closed — RA-3, PR #60 (825c602).
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Replacement
    effects (CR 614–616)" item 2.

3. **Event-stream refit — ✅ CLOSED 2026-08-25 (Phase RA, three PRs).** —
    archived.
    **Reachability (2026-09-03):** closed — Phase RA, PRs #58, #59, #60.
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Replacement
    effects (CR 614–616)" item 3.

4. **~~Unresolved architecture fork~~ — ✅ RESOLVED 2026-08-24 (owner decision):
    trigger detection is the performed-action event stream; the delta log is
    rejected.** — archived.
    **Reachability (2026-09-03):** closed — owner decision 2026-08-24, PR #54
    (ccd6ac1).
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Replacement
    effects (CR 614–616)" item 4.

5. **CR 601.2a announces a move that CR 601.2 may un-happen (recorded
    2026-08-25, RA-3).** — ✅ closed, archived.
    **Reachability (2026-09-03):** closed — by RC-4b (PR #87, 6541d0b), and
    nobody struck it: `put_on_stack.rs` moves the card with the silent `ALLOW(write, cast-rollback)`
    mover in both directions and `announce_zone_change` records the 601.2a move
    at 601.2i beside `SpellCast` (`cast.rs:269`), so a rewound cast leaves no
    forward event. …
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Replacement
    effects (CR 614–616)" item 5.

6. **~~State-based actions that mutate outside the chokepoint.~~ — ✅ CLOSED
    2026-10-17 (PR #258, TR-5b).** — archived.
    CR 704.5q's annihilation, the last half, is two `RemoveCounters` members
    of the CR 704.3 batch, and the collapse keys on the subject and the result.
    **Reachability (2026-10-17):** closed — PR #258.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 6".

7. **The early stack pop — ✅ DELETED 2026-09-01 (phase RC-1).** — archived.
    **Reachability (2026-09-03):** closed — RC-1, PR #80 (093e12a).
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Replacement
    effects (CR 614–616)" item 7.

8. **~~CR 608.3b is unimplemented: a permanent spell with an illegal target
   does not fizzle.~~ — ✅ CLOSED 2026-10-09 (PR #238).** — archived.
   Closed by LH-1 (2026-09-04): `engine/stack.rs` re-checks an Aura spell's
   target as it resolves (CR 608.3b).
   **Reachability (2026-10-09):** closed — PR #238.
   Full entry: `plans/archive/codebase-state-closed.md`, "Item 8".

### Found by a judge-corpus pass (2026-08-26)

Five card interactions were put to the engine by the owner. Two moved
`replacement-architecture.md` §5 (see §5b/§5c there); three are general and land
here. None is blocking RB.

9. **CR 110.2b: a permanent spell's default controller is its *caster* — ✅ FIXED
   2026-08-26 (found and fixed the same day).** `stack.rs` hands
   `get_effective_controller(spell)` to `place_on_battlefield`, so
   `PermanentState.controller` — which `compute.rs::base_controller` treats as
   the *default*, the value Layer 2 modifies — becomes the player who stole the
   spell. CR 110.2b says the opposite: "the first player controls the permanent
   that spell becomes, **but the permanent's controller by default is the player
   who put that spell onto the stack**." CR 400.7a is what keeps the thief in
   control — the steal's Layer 2 row continues to apply to the permanent — so the
   *effective* answer is right today and the base is wrong underneath it.

   **Where it bites: CR 800.4c**, which the rule's own parenthetical points at.
   When the thief leaves a multiplayer game and the control effect ends, the
   permanent should revert to the caster or be exiled; with the base wrong it
   stays with a player who is gone. That is 4-player Commander, i.e. v1.
   `tests/phase_lg_integration_test.rs::test_gaining_control_of_a_permanent_spell_moves_the_permanent`
   currently asserts the wrong value and its comment argues for it.

   **The fix.** `resolve_top_of_stack` now reads two controllers instead of one:
   `effective_controller` (who follows the spell's instructions, CR 608.2c, and
   controls the permanent) and `default_controller = entry.controller` (CR
   110.2b's "player who put that spell onto the stack"). `ResolvingObject` carries
   the second, `init_zone_state` writes it, and the steal's Layer 2 row layers the
   thief back on top per CR 400.7a.

   `tests/phase_lg_integration_test.rs::test_gaining_control_of_a_permanent_spell_moves_the_permanent`
   is the distinguishing observation and now asserts **both** halves — base 0,
   effective 1. It previously asserted base 1, which is the wrong branch of an
   underdetermined pair: `get_effective_controller` answers 1 whether the permanent
   entered under P0 with a row on top or under P1 with the row double-counting, so
   an effective-only assertion lets either model pass. It also now carries
   `COVERS-PARTIAL: ATOM-400.7a-001` for that rule's *controller* clause; the
   atom's own scenario is the characteristics clause (Deathlace recoloring a
   creature spell) and stays open.

   Still owed from this item: carrying the caster onto the *permanent*, which
   customer 3 below needs at ETB-trigger time and which is RC's to place.

   **Three unrelated customers for one fact — record it (updated 2026-08-26).**

   1. **CR 110.2b itself**, above: the default controller *is* the caster, so the
      rule cannot be implemented without the fact.
   2. **Uphill Battle** ("Creatures played by your opponents enter tapped") — a
      CR 614 replacement whose predicate is who *cast* the spell, not who
      controls it. Weak on its own: `o:"played by"` is **1 card in all of
      Magic**, `o:"cast by"` is 2. The "played by" `ObjectFilter` leaf stays
      deferred on that count; the fact underneath it does not.
   3. **Bringer of the Last Gift** and its whole template — "When this creature
      enters, **if you cast it**, …". That is a CR 603.4 intervening-if whose
      "you" is the *ability's* controller, so a copy of the trigger controlled by
      someone who did not cast the permanent fails the check and does nothing.
      **`o:"if you cast it"` is 82 cards.**

   Note what RA already supplies for customer 3, and what it does not. "Was it
   cast at all, or put onto the battlefield by an effect" is answered by RA-3's
   `ZoneChangeCause` on the entering zone change — a resolved permanent spell
   arrives with `Resolved`, an effect putting one onto the battlefield will
   arrive with its own cause. What is missing is only *by whom*, which is the
   `entry.controller` value this item is already about.

   **The rule this settles, and it is worth stating generally: count cards to
   decide when to build a *feature*; never to decide whether to record a *fact*.**
   A feature — a filter leaf, a `Rewrite` arm — is a normal diff whenever it is
   added, so §8c's two-customers guard applies and deferring is free. A fact —
   who cast this, is this the same object, what were its characteristics an
   instant ago — is unrecoverable if it is not captured at the moment it exists,
   and adding it later means re-threading every system built in between. Phase RA
   was, in its entirety, a facts phase; that is what "the event spine" meant.

   **Landed 2026-09-19 (TR-1):** `PermanentState.cast: Option<CastFacts { by, from }>`
   — CR 400.7d's two facts, written once by `place_on_battlefield` off
   `ResolvingObject.cast_from` (carried beside `default_controller` for the
   same reason), `None` for a land drop, a token or an effect's entry.
   `TriggerEvent::EntersBattlefield { was_cast }` reads it;
   `a_permanent_remembers_whether_it_was_cast` is the test. "If you cast it"
   as an intervening "if" is a `Condition` leaf for the first card that
   prints it.

   **The struct is CR 400.7d's home** (the TR-1 review, 2026-09-22): in
   `tmnt.txt` that is the rule letting a permanent's ability read the spell
   it was, "including what costs were paid to cast that spell or what mana
   was spent". It is built at one site (`game_state.rs:1240`) off the
   resolving object, and a fact joins it when a card reads one. X, kicked
   (an additional cost) and the alternative cost are each one constructor
   site plus the carry off the `StackEntry`, which holds all three already;
   mana spent is recorded nowhere yet, so that one needs its capture at
   payment first. **2026-09-23 (item 30):** the mana spent by type joined it,
   carried on `ResolvingObject.cast`, which replaced `cast_from`. Kicked and
   the alternative cost did **not** join it: CR 707.10 copies them to a copy
   of the spell, which isn't cast, so they are `PermanentState.cost_choices`
   beside it (the owner's review, Archangel of Wrath's ruling).

   **Reachability (2026-09-19):** closed — TR-1; the rule itself closed 2026-08-26.

10. **~~CR 400.7 is unimplemented: an object keeps its identity across zones~~ —
    ✅ CLOSED 2026-10-06 (PR #230).** — archived. A move ends every
    reference made to the object before it. Registry rows that name it are
    pruned at `move_object`, with CR 400.7a and 400.7c's exceptions for a
    permanent spell. A target carries the epoch it was announced at, which
    CR 608.2b compares (`TargetRef`). The applied set keys an object by
    `ObjectRef`, and a permanent leaving the battlefield is removed from
    combat (CR 506.4). The rule's twelve exceptions, with who owns each, are
    `copy-effects-architecture.md` §5.3's table.
    **Reachability (2026-10-06):** closed — PR #230.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 10".

11. **`AbilityType::Mana` is a printed tag; CR 605.1 defines mana abilities
    dynamically (found 2026-08-26, via Toph + Caged Sun).** `engine/mana.rs` and
    `engine/priority.rs` dispatch on the tag a card author wrote. The rule does
    not care what the author thought:

    - **CR 605.1a** — an *activated* ability is a mana ability if it doesn't
      require a target, could add mana, and isn't a loyalty ability, "regardless
      of what other effects they may generate". An ability that adds mana and
      also draws a card is a mana ability. A mis-tagged one is dispatched to the
      stack and gets priority it should never have. **A Layer 6 `GrantAbility`
      carries its author's tag onto a new object**, which is the same failure
      with no card author in the loop.
    - **CR 605.1b** — a *triggered* ability is a mana ability if it triggers from
      a mana ability's activation or resolution (or from mana being added) and
      could add mana. Triggered mana abilities **resolve immediately and never
      use the stack**, and that is not optional polish: CR 601.2g's mana window
      during casting depends on it. Entirely unmodelled. Caged Sun's "Whenever a
      land's ability causes you to add one or more mana of the chosen color, add
      an additional one" is exactly this, and Toph, the First Metalbender
      ("Nontoken artifacts you control are lands in addition to their other
      types") makes Caged Sun a land, so Caged Sun's own ability becomes a land's
      ability and the loop question the CR is imprecise about becomes reachable.
      Do not build a loop guard for it — CR 731 detection is out of scope
      (`replacement-architecture.md` §12) and the ambiguity is the rules', not
      ours. Do model 605.1 properly, so that when the case arrives the engine is
      wrong for the same reason a judge would be, not for a modelling shortcut.

    **What is already right:** `engine/layers/land_types.rs` grants the intrinsic
    `{T}: Add` on a *basic land subtype* (CR 305.6), not on `CardType::Land`, so
    Toph's reminder text — "(They don't gain the ability to {T} for mana.)" — is
    honored without doing anything. It has no test naming Toph; it should.

    **Landed in part 2026-09-19 (TR-1):** CR 605.1b's half.
    `engine::triggers::is_mana_ability(def)` derives a *triggered* mana
    ability from the def — no instance of "target", every arm `ManaAdded`, a
    `ProduceMana` in the effect — and the dispatcher resolves it at once
    (CR 605.4a), inside the CR 601.2g window when the mana was made there;
    Wild Growth is the card and `wild_growth_adds_its_mana_at_once_without_the_stack`
    the test. CR 605.5a is the same derivation refusing: a target or another
    event queues it like any trigger.
    **Updated 2026-10-18 (TR-5c's review):** the triggering record decides
    CR 605.1b's second criterion, `is_mana_ability(def, record)`, so
    "whenever you activate an ability" is a mana ability only on a mana
    ability's activation; `could_be_a_mana_ability(def)` is the def's half.

    **Reachability (2026-09-19):** unreachable — the *activated* half: every
    registered activated ability's tag agrees with CR 605.1a (Sol Ring, the
    lands and Citanul's granted body are `Mana` with no target; Merfolk
    Thaumaturgist and Chainbreaker are `Activated` and add no mana), and the
    one Layer 6 grant in the pool carries a mana body.

    **Sized:** derive `is_mana_ability` for an activated def at the three
    dispatch sites (`mana.rs`, `priority.rs`, `activatable_abilities`)
    instead of reading the tag, ~60–100 lines plus the Toph-named test.
    **Slotted:** `any-color-plus-painlands-plus-signets`, whose riders bring mana abilities with other effects: CR
    605.1a derived for an activated def at the three dispatch sites, with
    Toph's test.

12. **`EffectiveCharacteristics.toughness: Option<i32>` is load-bearing, and
    `unwrap_or(0)` in the SBA sweep is doing rules work (found 2026-08-26, via
    Taskmaster + The Seriema).** Taskmaster, Mercenary Mimic copying a stationed
    Spacecraft dies immediately, and the chain is three rules deep: CR 721.2b
    makes a station symbol's `[P/T]` part of a *static ability* ("as long as this
    permanent has N or more charge counters… is a creature with base power and
    toughness [P/T]"), CR 721.2c gives station cards no P/T off the battlefield,
    and CR 707.2 excludes counters from copiable values. So the copy has the
    station ability, zero charge counters, and **no power or toughness at all** —
    and 704.5f puts it into the graveyard. `get_effective_toughness(...)
    .unwrap_or(0) <= 0` produces exactly that. The 2026-08-26 review audit
    classified that `unwrap_or(0)` as "0 is a real value here"; it is more than
    that, and the `Option` must never be flattened to an `i32` with a default at
    the type level. Unreachable until Layer 1 (copy) and Station land; recorded so
    neither phase quietly removes it.

    **Reachability (2026-10-23):** unreachable — Station has not landed
    (`station` appears nowhere in `src/`), and no registered creature has
    `toughness == None` (Sutured Ghoul is registered at a printed 0/0, item
    59, and Keldon Warlord's CDA fills its box).

    **Sized:** the two `unwrap_or(0)` reads (`sba.rs:242`, `:254`)
    become an explicit `None` arm whose answer CR 721.2c decides, ~10 lines plus
    a test; lands with the first Station card (Phase 8).
    **Slotted:** `layers-combat-and-counters`, beside
    "Before card breadth" 1's noncreature P/T (CR 208.3): both are the
    `Option` a permanent's power and toughness are, and the station cards'
    rulings, fetched there, decide the `None` arm (the owner, at #293's
    review, 2026-10-25: a filed gap with printed customers takes a route row).

### Found by the "can't" design pass (2026-08-27)

Three facts recorded by `plans/cant-effects-architecture.md`, which is now the
authority for CR 101.2 / 614.17 / 613.11. The design is written; none of it is
built, and none of it blocks RC-1 through RC-3.

13. **~~Ticket L15 is superseded and was never built.~~ — ✅ CLOSED 2026-10-09
    (PR #238).** — archived.
    A record held where it belongs: `cant-effects-architecture.md`'s header
    (L15 superseded, never built) and `backlog.md` §2.15 (`lands_per_turn`).
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 13".

14. **A duration CR 608.2c does not give it — the scope is too *broad*.** — ✅
    closed by `several-choosers-at-one-step` (2026-11-18, #334). "Destroy
    …. It can't be regenerated" is a mark on its destroy
    (`EffectPrimitive::Destroy { cant_be_regenerated }`, written
    `.cant_be_regenerated()`), carried on the proposed event, where the
    regeneration shields are passed over for that destruction and no other
    (the owner: "it's definitely that destruction only"). No duration is
    involved, so the resolution-scoped `Duration` this item asked for is
    not built. Plague Spores moved onto the mark and Harsh Mercy is written
    with it; a registry test holds every card printing the clause to a
    marked destroy. "Can't be regenerated this turn" stays the lasting
    restriction. Its board failed first: a Bear that lives through Plague
    Spores on a shield counter regenerates from the next destroy that turn.
    As filed:
    ⚠️ **RELOCATED, NOT FIXED, by RS-1 (2026-08-31).** `turns.rs`'s
    `cant_be_regenerated.clear()` and the `GameState` `HashSet` are both gone;
    the restriction is now a `RestrictionRegistry` row whose duration is a
    `EffectPrimitive::Restrict` argument the *card* writes. **The scope is still
    `Duration::UntilEndOfTurn` and still wrong** — what changed is that it is
    now authored and greppable instead of an engine assumption, so correcting it
    is a one-argument change at each card rather than an engine change. The fix
    remains a resolution-scoped `Duration` variant, and RS-1 did not add one:
    §7's "must not become one 5,000-line PR" won, and the variant needs a hook
    at the end of a resolution that `resolve_effect`'s recursion (Sequence,
    riders) makes a design question rather than a line. **The next phase that
    touches `EffectPrimitive::Restrict` owns it.** Original finding follows.

    The CR 514.2 cleanup used to clear
    `GameState::cant_be_regenerated` under a comment asserting that "can't be
    regenerated" is a this-turn fact, with no rule cited. The governing rule is
    **CR 608.2c**, which names this exact card text as an example of later text
    modifying the meaning of earlier text: "Destroy target creature. It can't be
    regenerated" is one instruction, so the restriction is scoped to *that
    destruction* and is not a continuous effect at all. (CR 611.2's "until end
    of game" was an earlier misreading of this and is wrong — 611.2 never
    engages.) Reachable divergence: Wrath of God destroys a creature carrying a
    CR 122.1c shield counter, the shield replaces the destruction, the creature
    survives, and the engine withholds every regeneration shield from it until
    cleanup where the CR allows one immediately. Fixed by a resolution-scoped
    `Duration` variant, which does not exist yet — `Duration` today has no way
    to say "for the event this resolution is about to perform".

    **The general rule is the part worth keeping** (`cant-effects-architecture.md`
    §9 finding 1): CR 608.2c instructs the reader to "apply the rules of English
    to the text", so a restriction's scope **cannot be derived by the engine**
    and must be authored per card. Two cards with identical restriction text can
    have different scopes because of the sentence before them.

    **Reachability (2026-11-18):** closed — PR #334.

15. **Four `FlagKeyword` variants are constructible and enforced nowhere.**
    `Hexproof`, `Shroud`, `Menace` and `Intimidate`. The only `FlagKeyword::`
    references to them in `src/` outside the enum definition are `words/display.rs`
    (two of the four) and `layers/land_types.rs`'s hexproof insertion. A card
    carrying one can be registered today and will quietly do nothing.
    `engine/targeting.rs:39` still carries the `T22` TODO that would fix two of
    them; `Menace` and `Intimidate` are `T21b`'s. All four are Tier 1a/1d in
    `cant-effects-architecture.md` §2.3 and land in `cant-be-targeted` / `combat-restrictions`.

    **Reachability (2026-09-03):** unreachable — no registered card sets any of
    the four flags (Sigarda's hexproof is deliberately left off,
    `phase_rs_cards.rs:81`).

    **Sized:** hexproof and shroud are ~40 lines at
    `targeting.rs:302` plus `enumerate_legal_selections`, `cant-be-targeted` (Tier 1a/1d; the
    same change as "Before card breadth" item 7); menace and intimidate are ~60
    lines in combat validation, `combat-restrictions`.
    **Slotted:** `cant-be-targeted` for hexproof and shroud at targeting and enumeration;
    `combat-restrictions` for menace and intimidate in combat validation.

16. **Two ETB-time scans read *printed* abilities, and a Layer 1 copy defeats
    both (found 2026-08-29, writing `copy-effects-architecture.md` §4.7).**
    `place_on_battlefield` runs exactly two ability scans, and both take
    `card_data.abilities`:

    - `register_static_effects` (`state/game_state.rs:737`), whose doc says it
      "Reads printed abilities on purpose" — correctly, to avoid circularity
      inside `place_on_battlefield`. Consequence: **a copy of a permanent with a
      static continuous ability registers no row for it.** A Clone of Glorious
      Anthem would pump nothing.
    - the `replacement_ability_sources` insert (`game_state.rs:760`), which is
      `rb-review.md` I9: a copied replacement ability is invisible to `gather`'s
      fast-path gate (`gather.rs:143`) and silently never applies.

    **→ Both fixed, CV-1, 2026-09-02** — and there were **three** scans, not
    two. `restriction::is_prohibited`'s gate (`restriction/predicate.rs:87`) is a
    third instance of the same shape, built by RS-1 after this item was written,
    under a comment that already named CV-1 as the owner of its third leg. What
    shipped: `RegistryScopeSummary::any_copied_replacement` and
    `any_copied_restriction`, each recomputed from the rows on every mutation and
    each scanning the *captured ability bodies* rather than counting copy rows, so
    a copy of a vanilla creature turns neither on; and
    `GameState::register_copied_static_effects`, beside `register_static_effects`
    rather than changing its read, since that read is correct for the case it was
    written for. Removing the derived rows needed no path: they are
    `EffectOrigin::StaticAbility`, so CR 604.2 stops applying them as soon as the
    copy expires or a CR 707.4 re-copy supersedes it, and matching their
    `Duration` to the copy row's retires them in one CR 514.2 sweep. Recorded
    here because the general rule outlives the instance and Phase 6 will meet it
    next: **a fast-path gate must be derived from the same place its sweep
    reads.** `gather` reads the *effective* ability list; the gate reads two
    *sources* of ability. Layer 1 and Layer 3 are the two routes to that list
    that do not exist yet, and each needs a leg on every such gate. Triggered-
    ability registration (critical-path item 6) will want the same scan.

    `game_state.rs:249`'s "between them the gate is sound" is now scoped to
    "sound only until Layer 1 or Layer 3 exists", with the §4.7 pointer
    (2026-08-30, `rb-review.md` I9). **Layer 3 is the only route left**, on both
    gates; the comments at `gather.rs` and `predicate.rs` say so.

    **Reachability (2026-09-03):** unreachable (the Layer 3 residual; both scans
    closed with CV-1, PR #89, 650a263) — nothing produces a Layer 3 effect, so
    the gates' missing leg has no route to it.

    **Sized:** one leg on each gate (`gather.rs`, `predicate.rs`),
    ~20 lines each, in the PR that gives Layer 3 a producer.
    **Slotted:** `text-changing-effects`, whose Layer 3 build gives each gate (`gather.rs`,
    `predicate.rs`) its Layer 3 leg.

### Found by CV-1 (2026-09-02)

16b. **~~A re-copy inside one turn leaves its superseded derived rows in the
    registry~~ — ✅ CLOSED 2026-10-06 (PR #230).** — archived. Each copy row
    tags the abilities it copies (`AbilityId::copied_by`), so a derived row
    applies only while its own copy shows, and a copy that lasts retires the
    earlier copies it hides with their rows (`retire_earlier_copies_of`).
    **Reachability (2026-10-06):** closed — PR #230.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 16b".

### Found by CV-1's reachability mode (2026-09-02)

16c. ~~**Spells resolve without being paid for, and `cast_spell` is one missing
    `rollback_cast_to_hand` away from correct**~~ — ✅ closed, archived.
    **Reachability (2026-09-03):** closed — PR #90 (6dedaf8), and the clamp in
    PR #94 (0ed6836).
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by CV-1's
    reachability mode (2026-09-02)" item 16c.

### Found by the CV-1 review (2026-09-02; absorbed 2026-09-03)

Six items sat in `plans/handoffs/cv-1-review.md` under "open, with an owner"
after CV-1 shipped, in a file whose contract says it is deleted when the work
lands. Absorbed here and the file deleted; the corrections (A1–A6) and answers
(B1–B5) it also held landed with PR #89 and are in the commit record. Three need
no item: **C2** (ATOM-702.131b-002, Ascend mid-resolution) found the mechanism
already right — nothing memoizes across a resolution — and its two missing
features have owners, the city's blessing designation at Phase 8 and conditional
statics at "Before Layers" item 7f (closed 2026-09-06); **C4** (reachability is thin) is done —
`--require` shipped with CV-1, Everywhere landed as PR #91, and the defect it
found is 16c; **C6** (promote CR 400.7?) was answered by PR #93 — main item 10
is CV-1b's first commit, not a critical-path row — and its claim that Giant
Growth already makes item 10 a live wrong answer is corrected under item 10: no
registered card returns an object.

66. **`--dump-events` cannot see a characteristic change, and one flag would
    (`rulings-for-every-card`).** The event stream records performed game actions, which is CR 603.2's
    question and the right scope; a copy row is not one. A phase whose whole
    output is a characteristic change therefore has no differential instrument —
    CV-1 A/B'd on event streams and could only see the pool change size. Not a
    delta log and not a reopening of the 2026-08-24 fork: a **`--dump-state`**
    flag hashes every permanent's `EffectiveCharacteristics` in
    `battlefield_ids_ordered` order at each priority boundary and emits one line
    per boundary, recomputed from state, so it cannot drift.

    **Reachability (2026-09-03):** nothing owed to correctness — tooling. Its
    second customer is main item 10, whose failure is a state error no event
    diff sees.

    **Sized:** ~60 lines in `fuzz_games`, behind a flag, nothing on
    `GameState`; owner CV-1b. CV-2 held it until its design review
    (2026-09-28): neither of CV-2's A/B arms needs a state diff, since the
    engine arm reads `IDENTICAL` and the shipped arm is a pool change, and
    main item 10's state error, which CV-1b fixes, is its other customer.
    **Slotted:** `token-copies`, the next copy phase: its output is a characteristic
    change no event diff sees, so `--dump-state` lands with it. CV-1b, named
    before, landed without it.

67. **~~`CopiableValues::apply_to` deep-clones a `Vec<AbilityDef>` into every
    frame of every copied object (C5)~~ ✅ CLOSED 2026-09-16 (A4f, PR #157) —
    the ability list is behind an `Arc`.** `CardData.abilities`,
    `EffectiveCharacteristics.abilities` and `CopiableValues.abilities` are
    `Arc<Vec<AbilityDef>>`, `get_effective_abilities` returns the memoized
    frame's own `Arc`, and the seven writers copy on write, so a frame no
    layer writes shares the card's allocation. Callgrind at four seats on
    `stress`, both arms on the same pool: the `to_vec` row (21.2% of `main`)
    is gone and the game fell 31.4% in instructions, 30.6% in native CPU
    (`layers-architecture.md` §12, the 2026-09-16 re-read).
    → `plans/archive/codebase-state-closed.md`.

    **Reachability (2026-09-16):** closed — landed, answer-preserving; the
    A/B read `IDENTICAL` on every counter, both pools, two seats and four.

68. **A `Question` is named for the question, never for the card (C3).** Asked
    whether the vocabulary should be swept and designed ahead; no — appending a
    variant is O(1) (`ChooseObjectToCopy` cost 14 lines across two files, both DPs
    have catch-alls, nothing is serialized), and a vocabulary derived from a
    word search over the corpus would be partitioned by English, which is the
    clause-is-the-wrong-unit mistake again. The one defect a late variant can
    carry that is expensive to fix is its name: `ChooseObjectToCopy`, not
    `Cytoshape`; `ChooseEnteringController`, not `CR616_1b`. A DP heuristic
    keyed on the variant must be right for every card that ever produces it —
    and *reusing* a variant that fits mechanically and lies semantically
    (`ChooseWithoutTargeting` for Cytoshape) is the mistake, not adding one.

    **Reachability (2026-09-03):** nothing owed — a naming rule, recorded;
    review enforces it.

    **Sized:** none.
    **Slotted:** none — a record of the rule that a `Question` names the
    question, never the card, which review applies beside
    `engineering-practices.md#names`.

69. **~~Every performance number this project owns is two-player, and v1's
    profile is four~~ ✅ CLOSED 2026-09-15 (the post-RE audit, pass 3) —
    measured.** `fuzz_games --players N` landed with RE-7 (2026-09-13) and
    every `fuzz-record.md` block since carries two- and four-seat columns; the
    Commander-scale board this item still owed — four 100-card decks at 40
    life — is measured in items 138 (decisions and cost) and 143 (the clone):
    83-turn games holding ~30 permanents at a priority prompt, 1.7–1.8× the
    CPU of a 60-card game, most of it length rather than board.
    → `plans/archive/codebase-state-closed.md`.

    **Reachability (2026-09-15):** closed — measured; the levers this item
    said to re-measure first are re-ranked against that board in item 138.

### Found by the Everywhere pool change (2026-09-03)

16d. **An any-color mana base turned the random agent's uniform tap into a
    five-sided die, and the agent now taps for the pip it owes (2026-09-03,
    `pool/everywhere-land`).** With fourteen Everywheres in every deck, a
    uniform pick among (land, ability) pairs paid `{1}{G}{U}` from three taps
    about one time in five; a failed payment rewinds with the lands still
    tapped (CR 732.1's "may not reverse" branch, `backlog.md` §2.18); land
    taps per spell cast went 3.86 → 7.66 (40-game `performance` dumps) and
    spells per game 27.9 → 22.6 with them. `RandomDecisionProvider` now
    prefers a source that makes a type an unpaid pip accepts, least flexible
    source first, declines when a pip is owed that nothing offered can make,
    and caps each type in the generic split at its pool amount less the pips
    of that type the same payment pays — policy, not payment law: the prompt
    still offers every legal option and the engine still validates the
    answer. Taps per cast read **3.18**, spells per game 25.0 / 24.8, and
    walks per game fall below `main` on `performance`, because every wasted
    tap was a window iteration that walked the whole board.
    `fuzz-record.md` has the three sittings.

    **What this entry first claimed, and why it was wrong.** The first draft
    read "`--require Cytoshape` resolves 212 times against 390 with seeding,
    and the halving is the agent". Most of it was copies: a deck seeded to
    G/U drew its 36 nonlands from 21 cards and held 2.7 Cytoshapes, the whole
    pool gives 1.7, and a throwaway build forcing exactly one copy per deck
    read 149 / 141 / 133 for seeded / unseeded / unseeded with the agent
    fixed. The seeding was worth about 5% per copy and the agent's fix none
    of it — a forced card's count is bounded by drawing the copy and choosing
    it among everything else castable, not by paying. `--require` now prints
    `copies/deck` beside every count so the next reader cannot make the same
    comparison.

    **Still owed in §2.18:** the CR 732.1 reversal prompt. The engine-side
    split clamp landed 2026-09-03 and took this entry's DP-side clamp with it
    — the prompt's maxima are now what they were computing, so the agent takes
    them at face value and the games are byte-identical (16c's closing entry).
    The tap preference above is untouched: choosing *which land to tap* is
    policy, and only the split was payment law.

    **Reachability (2026-09-03):** nothing owed here — a record of a harness
    change; the CR 732.1 reversal prompt it leaves is `backlog.md` §2.18's,
    sized there as small.

    **Sized:** none here.
    **Slotted:** none — a record of the random agent's tap preference and the
    `--require` copies-per-deck lesson; the CR 732.1 prompt it leaves is item
    163's, at `ironworks-loop`.

16e. **96% of layer walks repeat an object nothing has touched, so item 7's
    memoization half is split out as 7a and moved ahead of triggers
    (2026-09-03, owner's call, on the Everywhere PR).** — ✅ closed, archived.
    **Reachability (2026-09-03):** closed — critical-path item 7a, PR #92
    (cbd7e59).
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by the
    Everywhere pool change (2026-09-03)" item 16e.

### Found by the #62 pre-merge pass (2026-08-30)

17. **~~Nothing expires a registry row with a source-scoped duration.~~ — ✅
    CLOSED 2026-10-25 (PR #293, `durations-and-control`).** — archived.
    A resolution's "for as long as" row ends as its object leaves in all three
    registries; one whose watched object has left, become a new object (CR
    400.7) or changed hands registers nothing (CR 611.2b);
    `Duration::WhileYouControlThisObject` is the control leg, ended by the control
    sweep and not begun again; and debug builds check after every outermost
    batch that no such row outlives its object.
    **Reachability (2026-10-25):** closed — PR #293.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 17".

### Found by the theme C+E pass (2026-08-30)

18. **Combat already has a CR 506.4 implementation, and it arrived in a
    replacement PR (`rb-review.md` E2).** `GameState::remove_from_combat` is
    combat code that RB needed for CR 701.19a's regeneration rider — it untaps
    and removes the regenerating creature from combat — and it does the job
    properly in both directions: an attacker leaving combat also stops being
    *blocked by* its blockers, and a blocker leaving stops appearing in the
    attackers' `blocked_by` lists, with CR 509.1h's "remains blocked even if all
    the creatures blocking it are removed" deliberately preserved. **Recorded so the
    combat phase uses it rather than writing a second one**; a one-line
    `entry.attacking = None` is the version that looks right and is not. No
    action owed before then. (It is also the sizing lesson: a phase split on
    subsystem lines would have kept it out, which is
    `engineering-practices.md#sizing-a-phase`'s rule and why RB ran to +5,475.)

    **Reachability (2026-09-03):** nothing owed — a pointer for the combat
    phase.

    **Sized:** none.
    **Slotted:** none — a record that `GameState::remove_from_combat` is CR
    506.4's implementation, for `combat-restrictions`'s and TR-5a's combat work to reuse.

19. **~~`zone_change_epoch` has one consumer and two counters behind it.~~ — ✅
    CLOSED 2026-10-09 (PR #238).** — archived.
    Answered by CV-1b's item 10 (CR 400.7): `ObjectRef` pairs an id with the
    epoch, the field's second rule.
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 19".

20. **~~The CR 514.2 cleanup damage wipe has no enforcement point.~~ — ✅
    CLOSED 2026-10-25 (PR #293, `durations-and-control`).** — archived.
    `Restriction::RuleDoesNotApply`, keyed by `RuleAction`, lets a card switch
    off a rule's own action: the cleanup wipe asks it of each damaged
    permanent, and the state-based check of every member it gathers, ahead of
    CR 704.7's collapse.
    **Reachability (2026-10-25):** closed — PR #293.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 20".

### Found by the theme H pass (2026-08-30)

21. **~~CR 903.9b's "its owner's hand or library" needs no check.~~ — ✅ CLOSED
    2026-10-09 (PR #238).** — archived.
    A record the code holds: `engine/replacement/gather.rs` says why the
    destination needs no check (CR 400.3).
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 21".

### Found by the theme D+F+H pass (2026-08-30)

22. **~~`gather`'s counter fast path is a full battlefield scan, and it stays one
    until CR 704.5q joins the chokepoint (`rb-review.md` D2).~~ — ✅ CLOSED
    2026-10-30 (PR #300, `audit/readiness-close`), with item 356.** — archived.
    `GameState::replacement_counter_holders` is kept by the counters' only
    writers, all in `state/`: `PermanentState.counters` is private to
    `state/` and a `Counters` has no method that changes it, so a counter
    write elsewhere does not compile, and a debug build checks the index
    against a scan at every gather.
    **Reachability (2026-10-30):** closed — PR #300.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 22".

23. **Counters cannot exist on an object that is not on the battlefield, and
    three separate rules want them to (`rb-review.md` F1).** The map lives on
    `PermanentState` and `perform_action`'s `AddCounters` arm errors for
    anything else. CR 122.1a and 122.1b are both written for "a card in a zone
    other than the battlefield"; **71 suspend cards** (CR 702.62) put time
    counters on a card in exile; and CR 122.2's exception — "counters remain on
    this as it moves to any zone other than a player's hand or library" — is
    printed on two cards, Skullbriar, the Walking Grave and Me, the Immortal.
    **Sized:** move `counters: HashMap<CounterKind, CounterStack>` from
    `PermanentState` to `GameObject`. 12 direct `.counters` sites outside
    `src/cards`, plus the `add_counters` / `remove_counters` / `counter_count`
    accessors — contained. The part that needs thought is
    `CounterStack.timestamp`: CR 613.7c timestamps a counter as it is put on,
    and a timestamp only means something where the layer system reads it, so
    the off-battlefield case needs an answer rather than a copy of the
    on-battlefield one. Skullbriar then costs a predicate at `move_object`'s
    clear point. **Trigger:** the first suspend card, or the first CR 122.1b
    keyword counter on a card outside the battlefield. Not Skullbriar alone —
    two cards do not earn the move. → `replacement-architecture.md` §11 item 10.

    **Reachability (2026-10-23):** unreachable — no registered card puts a
    counter on a card outside the battlefield (suspend, off-battlefield
    keyword counters and Skullbriar are unregistered), and `counters` is still
    `PermanentState`'s.
    **Slotted:** `layers-combat-and-counters`, beside "Before card breadth" 3's
    named counters, so the counter store is decided once (`route-review`,
    2026-10-29): moving `counters` onto `GameObject` is a design, not a card's
    mechanical fix: what CR 613.7c's `CounterStack.timestamp` means off the
    battlefield, and the clone cost of a map on every object in every zone. Its
    first customer, suspend, casts from exile, which `casting-from-other-zones`
    builds.

24. **~~`ReplacementDef.then` is rich enough; the `Effect` tree is not
    (`rb-review.md` F4).~~ — ✅ CLOSED 2026-09-26 (TR-2b).** — archived.
    `Effect::Optional { chooser, effect }` asks, and CR 118.12's answer rides
    the resolver's walk for `Condition::CostAnswer` to read, so "if you do" and
    "if you don't" are two conditionals over one answer. `then` is untouched.
    **Reachability (2026-09-26):** closed — TR-2b, `bc59f71`.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 24".

25. **Phase 1 runs each batch member's CR 616.1f loop to completion, so
    CR 101.4d's restart cannot happen (`rb-review.md` F6).**
    `execute_batch_inner` decides members in APNAP order, one whole loop at a
    time. CR 101.4d's case — a later player's choice forcing an earlier player
    to choose again — needs the members *interleaved*, one 616.1 choice each in
    turn. Not the same as the Notion-Thief-vs-Notion-Thief case, which **is**
    handled: `chooser_for` is recomputed every iteration, so a rewrite that
    changes who chooses is picked up. **Sized:** turning phase 1 inside out —
    a per-member loop state machine driven by an outer APNAP round-robin,
    which is a rewrite of `apply_replacements`'s signature rather than a patch
    to it. Unreachable until two members of one batch can affect each other's
    choosers, which needs a `Retarget` rewrite (Phase RD) at minimum. Revisit
    with RD, not before.

    **Reachability (2026-09-08, re-derived at RD-1's close):** still
    unreachable — `Rewrite::Retarget` is RD-4's and does not exist. RD-1 added
    `Rewrite::Amount`, which rewrites the amount and never the subject, so it
    cannot move a chooser either. Revisit at RD-4, not before.

    **Reachability (2026-09-09, re-derived at RD-2's close):** still
    unreachable. RD-2 changed the loop's *unit* — phase 1 now runs one whole
    CR 616.1f loop per subject group rather than per member, still in APNAP
    order of chooser — and not the order choosers are asked in; nothing in a
    group's loop can move another group's chooser, because no rewrite changes a
    subject. One thing to carry to RD-4: the group form makes 101.4d's restart
    *more* tractable, not less — the outer round-robin is already over
    self-contained groups, so interleaving is a change to that loop rather than
    to `apply_replacements`. Revisit at RD-4.

    **Reachability (2026-09-09, re-derived at RD-4's close):
    reachable at last, and still not reached.** `Rewrite::Retarget` is the
    rewrite every previous re-derivation said did not exist, and it *does*
    change a member's subject — so it can change who CR 616.1 asks. The board:
    an opponent's Pariah enchanting a creature **you** control moves damage
    aimed at them onto an object you control, and your own group may already
    have run to completion. That is CR 101.4d exactly.

    **No card in either pool builds it**, and the reason is structural rather
    than lucky: both printed redirects here are `PlayerSet::You`-scoped, so the
    crossing needs an Aura played on an opponent's creature, which a random
    agent does only by accident. The sizing is unchanged — phase 1 turned
    inside out, a per-member state machine under an outer APNAP round-robin.
    **Revisit at Phase 6**, where triggers make the other half of CR 101.4 live
    anyway; not at RD, which is finished.
    Item 370's split reads the batch's later groups but not the group it split
    from, so a CR 615.7 count spanning two subjects after a redirect allocates
    one at a time. And a redirect onto a subject a later group also affects gives that
    subject two loops, so a shield counter pays twice where CR 122.1c's ruling
    pays once: Pariah's host with a shield counter, taking other damage at the
    same time. Both predate the split. The round-robin takes them too.
    **Slotted:** `multiplayer-rules`, CR 800 at four seats, where a redirect onto another seat's
    permanent stops being an accident: phase 1 becomes an APNAP round-robin
    over its groups (CR 101.4d).

26. **~~Batch phase 2 does not re-check member legality, and CR 608.2b says
    it should.~~ — ✅ CLOSED 2026-10-26 (PR #294, met at the producers).** —
    archived.
    No producer puts two members on one object in one batch: one instance of
    "target" cannot repeat an object (CR 115.3), `AllOf` drops a repeat, two
    instructions are two batches, and the state-based check orders its
    members. Retired at #294's review (the owner); `replacement-architecture.md`
    §3.2b's growth contract asks a new `Rewrite` arm for the answer, and the
    across-instruction case is item 334.
    **Reachability (2026-10-26):** closed — PR #294.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 26".

### Found by a rider read-through (2026-08-30)

Three items in the seam between `ReplacementDef.then` and `engine::resolve`.
None is reachable today and none is a defect in what RB shipped; each is a place
where the *next* phase will find a channel missing rather than wrong. §4.1a
settled *when* a rider runs — these are about *what it can reach*, which that
section never asked.

27. **~~A rider cannot name the affected player.~~ — ✅ CLOSED 2026-10-09 (PR
    #238).** — archived.
    Closed by RD-1 (2026-09-08): `Rider.subject` is an `EventSubject`, resolved
    as a player or an object.
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 27".

28. **~~A rider reaches exactly one object — its subject — because `resolve_primitive` ignores the `EffectRecipient` for everything that affects an object.~~ — ✅ CLOSED 2026-11-14 (`choose-as-an-effect-resolves`).** — archived.
    `recipients_for` is the one route from a recipient to what its verb acts
    on, `EffectRecipient::Choose` asked there as the effect applies; no printed
    rider acts on a set, and a rider's subject is its one instance.
    **Reachability (2026-11-14):** closed — `choose-as-an-effect-resolves`.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 28".

29. **~~`apply_replacements`'s `inherited` applied-set is empty at its only
    call.~~ — ✅ CLOSED 2026-10-09 (PR #238).** — archived.
    Closed by RE-2 (2026-09-11): a performer's nested proposal inherits the
    applied set.
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 29".

30. **Nothing records what was spent to pay a cost, and five rules want it
    (found 2026-08-31 by the type-surface audit; `cr-coverage-audit.md` §5.1).**
    `StackEntry.chosen_alternative_cost` and `additional_costs_paid` hold the
    cost *definitions* — which alternative was chosen, which additional costs
    were paid — and both are written at cast and read by no production code.
    Neither says **which mana** or **which objects** were spent, and payment
    destroys both: the mana leaves the pool, and a sacrificed permanent is in a
    graveyard by the time the spell resolves.

    **A fact rather than a feature, because separate future phases each encode
    its absence — but not the phase a first draft of this entry named.** The
    corpus scheduled the readers years ago and named this dependency while
    doing it: ATOM-702.44a-001 (sunburst, CR 702.44) is ticketed *"DEFERRED —
    Phase 8. Requires mana-color-spent tracking."* **RC does not read this.**
    The order is **CV** (CR 707.10, atoms under D5) → **item 6** (CR 700.14's
    "expend N", mana spent to cast spells this turn) → **Phase 8** (sunburst).
    CR 400.7d is the general form — "an ability of a permanent can reference …
    what costs were paid to cast that spell or what mana was spent to pay those
    costs" — and CR 107.4h's snow `{S}` is a fourth reader.

    **CR 707.10 splits the fact in half, and that half is the design
    constraint.** A copy of a spell inherits the *objects* used to pay the
    original's costs — the Fling case the CR names — but **not** the mana,
    "because mana isn't an object" (the Dawnglow Infusion example). Both halves
    are already atoms: ATOM-707.10-002 and ATOM-707.10-003. A copy spine that
    treats cost-payment provenance as one undifferentiated blob gets one of the
    two wrong. `ManaPool.last_spent_grants` is a partial, transient version of
    the mana half already — grants from atoms spent in the *last*
    `pay_with_plan` call, drained after one read.

    **Sized: the `x_value` rail.** A cast-time value carried from `StackEntry`
    to `PermanentState` on resolution is a shape this codebase already has,
    so this rides it rather than re-threading anything — and the rail survives
    RC-2's ETB rewrite either way, which is why RC is not the gate. The part
    that needs thought is what a spent *object* is once it has left: Fling
    reads the sacrificed creature's power out of a graveyard, which is LKI, and
    LKI formalization belongs to item 6. **Trigger: capture is independent of
    every scheduled phase and cheap whenever; the design constraint lands at
    CV.** Recording it early is the cheap half — the mana atoms exist at
    payment time and nowhere afterward.
    → `cr-coverage-audit.md` §5.1.

    **Scheduled 2026-09-23 (the trigger rulings pass): its own PR, ahead of
    TR-2.** `trigger-survey.md` table three counts the intervening "if"s that
    read CR 400.7d's facts: 58 trigger cards read the mana spent to cast the
    permanent, 107 whether it was kicked or bargained, 13 an alternative
    cost — and Vibrance's recheck reads it after the permanent may be gone
    (`triggers-architecture.md` §3.11 and §6.1, amended). Sized ~200 with
    tests: the atoms a payment spends, recorded at CR 601.2h onto
    `StackEntry` and carried to `CastFacts` by `place_on_battlefield` beside
    the additional and alternative costs `StackEntry` already holds; a copy
    of the spell carries none of the mana (ATOM-707.10-003).
    `Condition::SpellWasKicked` is declared today and its one evaluator
    asserts; it becomes the carried fact's first reader. What a reader needs
    of a mana source that is gone (a sacrificed Treasure, a snow permanent)
    is that PR's first question.

    **Landed 2026-09-23 for the mana, by type, and the costs.** `ManaPool::pay`
    returns what it removed, `pay_costs` hands it up, and `cast_spell` writes
    `StackEntry.mana_spent` once CR 601.2h's payment succeeds. Resolution
    carries it on `ResolvingObject.cast` and `place_on_battlefield` writes it
    onto `CastFacts`. **The costs are carried separately**, as
    `CostChoices`, because the three facts copy three ways under CR 707.10: a
    copy of a spell isn't cast (no `CastFacts`), gets none of the mana, and
    keeps the additional and alternative costs, so the token a copy of a
    kicked spell becomes is kicked. `Condition::SpellWasKicked` reads the
    choices off the permanent or the resolving spell, so its assert is gone;
    no leaf reads the mana, and none is added before a registered card does.
    **`StackEntry.cast_from`'s invariant, `cast_from.is_some() == is_spell`,
    ends at `spell-copies`** for the same reason, and its doc now says so. ATOM-400.7d-001 is covered
    by `a_kicked_permanent_remembers_what_paid_for_it`, through `cast_spell`.
    The first question's answer: **the source is not a field, it is the
    pool** — the simple pool drops it at `pool.add` — so it moved to item 33,
    which now owns mana provenance with a slot.

    **What stays open here is the objects.** A copy inherits them
    (ATOM-707.10-002, Fling) and a sacrificed one is read from its LKI, which
    is TR-4's frame; the design constraint still lands at CV.

    **The open half, checked against its readers (the type-surface re-sweep,
    2026-09-24, `cr-coverage-audit.md` §4a pass 3).** `PaymentPlan.sacrifices`
    holds the objects a payment sacrifices at CR 601.2h, and it is dropped
    when the cast completes. That is the only moment the fact exists. Three
    constraints for whoever records it:
    - **It goes on the side a copy keeps.** CR 707.10 says a copy "uses the
      objects used to pay the costs of the original spell". So the list sits
      beside `CostChoices`, not in `CastFacts`, the same split #181 made for
      kicked.
    - **It is a list of identities, not a count.** Fling and Rite of
      Consumption read one object's power, from its last known information
      once it has left. 34 cards read back an object sacrificed as an
      additional cost: `o:"as an additional cost to cast this spell,
      sacrifice" (o:"sacrificed creature" or o:"sacrificed permanent" or
      o:"sacrificed artifact")`. Venerated Loxodon's "each creature that
      convoked it" reads objects that never moved (6 cards, `o:"convoked"`).
      So each entry is an `ObjectRef` taken after the payment.
    - **The last known information of the moved ones is TR-4's frame,** as
      above.

    **A payment can choose a player too (the type-surface re-sweep,
    2026-09-24, `cr-coverage-audit.md` §4a pass 4).** Gift's additional cost is
    "you may choose an opponent" (CR 702.174a), and Into the Flood Maw's ruling
    (2024-07-26) says the opponent "is chosen as part of that additional cost".
    The same card's rulings decide the side: a copy of the spell has the gift
    promised to the same opponent, and a permanent that enters as a copy of one
    does not. That is CR 707.10's side, as above. But `CostChoices.additional`
    holds the `AdditionalCost` definitions that were paid, and nothing a
    payment chose. So the list above holds players as well as objects, one
    entry per payment that chose. 25 cards (`kw:gift`), 21 of them reading "if
    the gift was promised". Behold (CR 701.4) is the object half's newest
    population: `o:"behold"` is 24 cards, and Dragon's Fire's ruling
    (2021-07-23) reads the chosen Dragon's power as the spell resolves, or its
    power the last time it was on the battlefield if it has left. About 10–15
    lines on top of the size below.

    **Reachability (2026-09-24, pass 4):** unreachable — no gift or behold card
    is registered, and `AdditionalCost` has no gift arm.

    **Reachability (2026-09-24):** unreachable — no registered card reads an
    object spent on a cost, and convoke, delve and improvise are not built.

    **Sized:** ~40–60 lines, and ~10–15 for the players a payment chose. The
    list goes on `StackEntry` beside the cost decisions and is carried to
    `ResolvingObject` and the permanent the same way; the frames come from
    TR-4.

    **Reachability (2026-09-23):** unreachable — no registered card reads a
    cast cost or the mana spent; the fixtures in `phase_tr1_integration_test.rs`
    are the customer.

    **Reachability (2026-09-03):** unreachable — nothing reads it: no sunburst,
    no spell copy (`spell-copies`) and no CR 700.14 card is registered.

    **Landed 2026-11-06 for the sacrifice, at `orders-the-cr-hands-a-player`**,
    whose Omnath board reads Momentous Fall's "the sacrificed creature's power":
    `CostChoices.paid_with`, `PaymentAct::Sacrificed`, `ObjectAntecedent::PaidWith` and
    `AmountExpr::ValueOf`, in the shape #295's decisions 2 and 3 settled, on a
    spell or an activated ability. A mana ability has no stack entry to hold it
    (Phyrexian Altar's shape reads nothing back), and `ValueOf` reads no other
    word yet. What stays open is that fold, the other `PaymentAct` arms with their
    costs, a payment's players, and CR 707.10's copy reading the list.

    **Slotted:** `resolution-recipients-and-amounts`
    (re-slotted 2026-10-24 by the concept census, which found the concept
    keyed and unowned, `cr-coverage-audit.md#4c-concepts-and-their-owners`):
    the payment's chosen objects and players beside `CostChoices`, with
    "the sacrificed creature's power" (Fling; CR 601.2h, 608.2h) as one more
    object word for item 269's `AmountExpr::ValueOf` and its fixture as the
    consumer. `spell-copies` reads the same list through CR 707.10. The slot
    it replaces, "`spell-copies` or the first Fling-shaped card", waited on a
    card.

31. **~~`StackEntry.chosen_modes` is dead scaffolding — no writer, no
    reader~~ — ✅ CLOSED 2026-11-07 (`modes-chosen-and-resolved`).** — archived.
    A `ModeIndex` per chosen mode, written as the modes are announced and read
    by the resolution and CR 608.2b's re-check.
    **Reachability (2026-11-07):** closed — `modes-chosen-and-resolved`.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 31".

32. **`DeckLimits` is configured and never consulted (found 2026-08-31 by the
    D3b slice-2 triage).** `GameConfig` carries `min_deck_size`,
    `max_deck_size`, `max_copies` and `sideboard_size`, and both `standard()`
    and `limited()` set them correctly — 60/4/15 and 40/none/none. **Nothing
    in the tree reads them.** One validation function against a
    `scenario::Decklist`, the names and sections a player brings
    (`setup-architecture.md#7d-the-decklist`), closes it; until then a
    malformed decklist starts a game.

    Third instance of the same shape in one triage, after item 31 and
    `color_indicator`: **configuration or a field that looks like progress in a
    grep and has no consumer.** Worth naming as a class — it is what a
    type-surface audit finds easily and a test suite never does.
    → `backlog.md` §2.13.

    **Reachability (2026-09-03):** reachable — not wrong in play. Every fuzz
    deck starts unvalidated, and `random_deck` draws its 36 nonlands with
    replacement from ~60 names, so a few percent of decks exceed `max_copies`;
    CR 100.2a is deck construction, and no rule of play reads it.

    **Sized:** one `validate(&Decklist, &DeckLimits)` over a
    `scenario::Decklist`, ~40 lines plus tests (`backlog.md` §2.13: tiny),
    called as `game-formats` builds each seat's `Deck` from its decklist, and a 4-of
    cap in `random_deck` if the harness is to be held to it; lands with the
    `GameConfig::commander()` constructor, whose 100-card singleton limit is the
    first one a fuzz deck would actually break.
    **Slotted:** `game-formats`, whose `GameConfig::commander()` brings the first limit a
    fuzz deck breaks; `validate` is called from `Game::new`.

33. **The CR 106.6 subsystem has no production consumer on the payment side
    (found 2026-08-31 by a card-population probe — `o:"this mana"`, 227 cards —
    during the roadmap review).** T12b built non-fungible mana whole:
    `ManaRestriction` (Cavern of Souls' chosen-type variant included),
    `ManaGrant`, `ManaPersistence`, the `special` sidecar, `SpendContext` and
    `pay_with_plan`, unit-tested in `types/mana.rs`. Production never touches
    it: `pay_single_cost`'s Mana arm routes `ManaPool::pay` /
    `pay_specific_only`, which read the simple pool only; nothing builds a
    `SpendContext`; `drain_spent_grants` has no caller; and every
    `EffectPrimitive::ProduceMana` site passes `special: vec![]`.

    **Safely dormant, verified at both ends**: no restricted atom can enter a
    real game's pool, and one could not be spent — not misspent — if it did.
    The emptying half *is* wired (`empty_with_reason` at step transitions),
    minus the blanket-persistence `TODO(T12c)` the detector section below
    already tracks.

    Fourth instance of the item-31/32 class, and much the largest — a whole
    unit-tested subsystem that looks finished in a grep. The wiring is
    ticketed in the ledger: **T12c**, restricted mana in the casting pipeline;
    **T12d**, the cards and the grants (Cavern of Souls, Boseiju). Grant
    delivery to the cast spell rides item 30's `StackEntry` rail, which landed
    without it (2026-09-23). **Trigger: `roadmap-v2.md` §3a row `mana-provenance`, before
    the payment rows since #312 (2026-11-05) — see "mana provenance" below.**
    → `plans/cards-unlocked-ledger.md` T12 rows; `roadmap-v2.md` §4;
    `cr-coverage-audit.md` §4's `ManaPool` row.

    **Reachability (2026-09-03):** unreachable — dormant at both ends,
    re-verified: no production caller of `SpendContext`, `pay_with_plan` or
    `drain_spent_grants` outside `types/mana.rs`, and every `ProduceMana` still
    passes `special: vec![]`.

    **Sized:** T12c — `pay_single_cost`'s Mana arm builds a
    `SpendContext` and routes `pay_with_plan`, ~150–250 lines; T12d is the two
    cards; both land inside `mana-provenance` below.

    **Scheduled 2026-09-23 (item 30's capture PR): this item owns mana
    provenance, and it has a slot.** Item 30 landed the mana spent by type,
    because that is all `ManaPool::pay` knows. Three families want a unit's
    source, and it is one facility — each unit keeps its source and that
    source's facts as it produced the mana — so they land together:
    - restricted mana and its grants, T12c/T12d (the 227 above);
    - CR 107.4h's `{S}`, which cannot even be *paid* without it (43 cards,
      `o:"{S}"`);
    - CR 400.7d's source readers, "mana from a Treasure" and "if {S} was
      spent" (12 of `trigger-survey.md` table three's 58; 15 of the 102
      `o:"was spent to cast"`).

    **The cost is the question the engine asks, not the field.** Once two
    `{G}` can differ, which one pays is the player's choice under CR 601.2h —
    Treasure mana spent for Hired Hexblade, snow mana kept for an `{S}` — so
    the generic split and the colored pips grow a source axis, and that is a
    fixture migration. **A design pass the owner reviews comes first.**
    `ManaSpent`'s body becomes the per-unit record and keeps its accessors.
    **Slot:** `roadmap-v2.md` §3a `mana-provenance` and `CLAUDE.md`'s critical path, a hard
    back-stop before Phase 8. **Sized:** T12c's ~150–250 plus the source axis
    and the migration — a phase, not a PR; the design pass sizes it.

    **The existence check's seam (2026-10-05):** `mana-architecture.md` §3.6.
    An inventory entry carries its restriction and the check takes the
    cost's purpose; `{S}` is a type bit. The per-unit record, its payment
    and the source axis stay this item's pass, after MA-1.
    **Slotted:** `snow-mana`, which builds the per-unit record, the pool and
    the spent record under `{S}` and removes the dormant types; then
    `restricted-mana-plus-spend-riders`, which makes restricted mana
    spendable and builds its riders (T12c's routing and T12d's cards).
    **Designed and decided 2026-11-13** (the owner, three review rounds on
    #323): `mana-architecture.md#11-mana-provenance-what-a-unit-of-mana-keeps`.
    One list of counted units replaces the two-track pool, a payment asks
    only where units differ, and a restriction reads the payment's cause.
    **Noted at TR-4a (2026-10-14):** `Lki` carries no `cast`
    (`triggers-architecture.md` §3.11), since no condition leaf reads mana
    spent. The first such leaf adds it to the `Lki` beside itself, so an
    intervening "if" rechecked after the permanent left reads it: Vibrance,
    evoked, its sacrifice ordered first.

### Found by the RS-0 refactor (2026-08-31)

34. **~~§9 finding 7's abort condition did not trigger.~~ — ✅ CLOSED 2026-10-09
    (PR #238).** — archived.
    A record held by `cant-effects-architecture.md` §9 finding 7, "What
    happened (2026-08-31)".
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 34".

### Found by the fuzz-tail pass (2026-08-31)

35. **CR 616.1's multi-candidate branch had never been reachable in a fuzz game
    — ✅ CLOSED 2026-08-31, two cards later.** Measured: exactly one registered card
    produces a replacement effect — Kalitas, in `phase_rb_cards.rs`. It is
    Legendary and CR 704.5j is enforced (`sba.rs:287`), so no player controls
    two; and two opposing copies each apply only to the *other* player's
    creatures, so any single death still has exactly one candidate. CR 616.1
    engages only among "two or more", so the ordering choice, the applied set
    *across instances*, and the APNAP ordering among simultaneous choosers are
    all structurally unreachable *from the pool*. RB's status line confirms it
    from the other side: "zero new `DecisionProvider` prompts appeared."

    **The atom was not uncovered, which is the sharp part.** `ATOM-616.1-001`
    had a passing test throughout, built on `graveyard_probe` — a fixture
    defined in `phase_rb_integration_test.rs` and registered in no pool. A
    bespoke fixture can cover an atom while the registered pool cannot build the
    same scenario, so **`specdb` coverage and fuzz reachability are different
    measurements and neither implies the other.** →
    `engineering-practices.md#how-many-cards-a-mechanic-owes`, which generalizes both halves into a rule.

    **Sized as two cards and zero engine change; the second half of that was
    wrong.** Both are non-legendary enchantments whose battlefield-side
    replacement is the shape Kalitas already proves — `EventPattern::ZoneChange` + `ObjectSet::Filter` +
    `Rewrite::Instead(ZoneChangeTo { Exile })`. Text verified on Scryfall
    2026-08-31:

    - **Rest in Peace** `{1}{W}` — "If a card or token would be put into a
      graveyard from anywhere, exile it instead." Global, so it competes with
      both of the others. Its ETB "exile all graveyards" is a triggered ability
      and is deferred, the way Blood Moon shipped while Aura casting did not.
    - **Leyline of the Void** `{2}{B}{B}` — "If a card would be put into an
      opponent's graveyard from anywhere, exile it instead." Opponent-scoped, so
      the pair disagrees about *which player chooses* — which is the half of
      CR 616.1 a same-scope pair would not exercise. Its opening-hand clause is a
      static ability functioning in another zone and is deferred on the same
      terms as `replacement-architecture.md` §3.3's source 2.

    With Kalitas that is **three** sources that can apply to one event (an
    opponent's nontoken creature dying), reaching CR 616.1 at both two and three
    candidates. Non-legendary, so even one card in a deck reaches ≥2. Cost
    anchor: `phase_rb_cards.rs` is 195 lines for one card including its doc
    block, so this is a small PR, not a phase.

    **What shipped, 2026-08-31.** Both cards, registered, plus five integration
    tests. CR 616.1 now prompts with two *printed* cards, and the choice is
    observable rather than notional: both effects exile, but Kalitas carries a
    CR 615.5 rider, so picking it makes a Zombie and picking Rest in Peace does
    not. Whichever applies first, the other stops matching.

    **The sizing was wrong about "zero engine change", and the reason is worth
    keeping.** Leyline says "an opponent's **graveyard**", and CR 400.3 sends a
    card to its *owner's* graveyard — so the clause is about ownership, not
    control, and `ObjectFilter` had only `ByController`. The two answers
    diverge whenever control has moved, which the registered pool can already
    reach: Act of Treason steals a creature, it dies, and it goes to the
    graveyard of the player who owns it. Shipping it as `ByController` would
    have been a *different card*, not a narrower one. `ObjectFilter::ByOwner`
    is new — one variant and two match arms (`compute.rs`, `targeting.rs`), with
    ownership read off the `GameObject` for the reason `Token` gives.

    **"From anywhere" shipped literal, after a correction in review.** Both cards
    were first written `from: Battlefield`, on the argument that
    `ObjectSet::Filter` carries an `ObjectFilter` and a card on the stack is
    not a permanent. **That argument was wrong about these two cards.** Rest in
    Peace's filter is `All`, which reads nothing; Leyline's is `Not(Token)` and
    `ByOwner`, which read `GameObject.is_token` and `GameObject.owner` — present
    in every zone and not characteristics the layer system computes. So neither
    needs the object to be a permanent, and `from: None` costs nothing.

    It is reachable and load-bearing rather than theoretical: stack→graveyard
    happens on every resolved instant or sorcery (CR 608.2n) and every fizzle
    (CR 608.3), and hand→graveyard on the CR 514.1 cleanup discard. Milling is
    the third and `EffectPrimitive::Mill` is unimplemented, so the library case is out
    of reach rather than out of scope. The narrowed version shipped a card that
    did not do what it says — a resolving Lightning Bolt went to the graveyard.

    **Kalitas stays `from: Battlefield`, and that is a different call**: CR 700.4
    *defines* "dies" as "put into a graveyard from the battlefield", so the
    clause is its text rather than a limit. What the filter language still cannot
    do is describe a card by a **characteristic** off the battlefield — "if a red
    card would be put into a graveyard" needs the hidden-zone work — and no card
    here asks it to.

    **The general lesson.** "Wait for a card that needs it" was the right
    instinct and the wrong diagnosis: the trigger was not a missing card, it was
    a missing *event* already in the tree. Before deferring a widening, check
    which events can reach it — not only which cards.

    **color is not derived from mana cost, and that is now guarded rather than
    fixed** (raised in review 2026-08-31). CR 202.2 makes a card's colors the
    colors of its mana cost, and `CardDataBuilder::color()` restates it by hand
    at **52** call sites. Measured: **0 of 58** registered cards disagree, so
    there is no bug today — only redundancy and drift risk.

    Deriving it is one small PR and *not* a deletion: CR 202.2e's color
    indicator is printed data no mana cost implies (Dryad Arbor is a green land
    with no mana cost, Ancestral Vision is blue with none), so the builder needs
    an override, and CR 702.114a's devoid is a **CDA** that belongs in Layer 5
    rather than in `CardData`. The minimal shape computes `colors` inside
    `build()`, so no reader changes.

    **Deadline: before Phase 8 breadth**, when 52 sites become 500+. The error
    class that will actually bite is **hybrid** — a `{W/U}` card is *both*
    colors (CR 202.2d) and that is what a human writing `.color()` gets wrong.
    The registry has no hybrid card yet. Until then
    `card_pool_lowering_test::test_every_registered_cards_color_matches_its_mana_cost`
    is the guard that makes deferring safe, and it was verified to fail on an
    injected miscolor rather than merely to pass.

    **Two findings from writing them.** A Rest in Peace that is itself dying
    still has its static ability at the instant the event is proposed, so it
    applies to its own death — correct rules, and it cost a test fixture that
    had two applicable effects where it wanted one. And `PlayerRef::Owner`
    resolves differently at the two filter sites: `compute.rs` reads it as the
    *source's* owner (a `FilterPlayers` has the source), `targeting.rs` as the
    tested object's (its signature has only `you`). Pre-existing — `ByController`
    already diverges the same way — and not fixed here, because no card reads
    either spelling and changing it would move `ByController` too.

    **Layer 2 has the same shape of gap and is genuinely blocked.** One producer
    (`SetController`, Act of Treason). A second *shape* would be a static or
    ETB control effect, and every candidate is an Aura (blocked by item 8's
    `enchant_filter` gap) or a triggered ability (CR 603, not started), or wants
    a `WhileSourceTapped` duration that does not exist. Recorded so it is not
    re-derived: **Layer 2's second card is owed by Auras or triggers, not by
    card-writing effort.**

    **Reachability (2026-09-03):** unreachable (three residuals, (b) closed
    2026-10-14 by PR #250; the branch
    itself closed 2026-08-31, PR #77, ac6e071) — (a) color derivation: 0 of 76
    registered cards disagree, guarded in CI by
    `test_every_registered_cards_color_matches_its_mana_cost`; (b) closed:
    a predicate's `PlayerRef::Owner` is the source's owner in the one filter
    table (`layers-architecture.md` §3.4); (c) Layer 2's second
    card is owed by Auras or triggers.

    **Sized:** (a) one small PR computing `colors` inside `build()`
    with a color-indicator override, before Phase 8; (b) done; (c) none — a
    card.
    **Slotted:** `breadth-features`, whose `backlog.md` §2.10 derives colors in `build()`; (c)
    there too, with an Aura that gains control (Control Magic).

### Found by the RS-1 spine (2026-08-31)

36. **RS-1 is net-*adding*, and `cant-effects-architecture.md` §7 never said
    otherwise — the "net-deleting" reading was a paraphrase drift.** Counted
    before building, because the sizing row was going to be built on:

    | | lines |
    |---|---|
    | The five folded-in mechanisms, together | **73** |
    | §7's own new-code anchors (`replacement_effects.rs` 259 + `gather`'s sweep/gate ~120) | **~379** |
    | What actually shipped in `src/` | **+1,104 / −86 = net +1,018** |

    §7's risk cell reads "it *deletes* two bespoke mechanisms and adds no new
    call site", which is a claim about **mechanisms** and is true: the
    `GameState::cant_be_regenerated` `HashSet`, its hand-rolled `turns.rs` clear,
    and `is_blocked`'s hardcoded indestructible arm are all gone, and no
    enforcement site was added — `pipeline.rs` and `gather.rs` ask a different
    function at the same two places they already asked one. **A phase that
    introduces a type surface, a registry, a sweep, a predicate, a primitive and
    a candidate filter cannot come out negative on lines**, and the doc's own
    anchors already predicted +300. The remaining ~640 over that estimate is
    §4.9's candidate filter (which needed `EffectPrimitive::Sacrifice` to have any
    prompt to suppress), two cards, and this project's doc-comment density.

    **The rule worth keeping: size a phase in mechanisms *or* in lines, and say
    which.** "Net-deleting" is unfalsifiable when the unit is left implicit, and
    it survived two document revisions unchallenged because of it.

    **Reachability (2026-09-03):** nothing owed — a sizing lesson.

    **Sized:** none.
    **Slotted:** none — a record of RS-1's line count against
    `cant-effects-architecture.md` §7's row, which cites it: size in mechanisms
    or in lines, and say which.

37. **`EffectPrimitive::Sacrifice` had to ship for RS-1's headline to be observable,
    and that was not in the plan.** §4.9 makes "Sigarda produces no prompt" a
    rules requirement (CR 608.2d), and `EffectPrimitive::Sacrifice` was a stub — so
    "no prompt" and "no code path" were the same board and no test could tell
    them apart. It shipped narrow: `EffectPrimitive::Sacrifice(ObjectOrPlayerFilter)` plus
    `resolve.rs::sacrifice_one_of_choice`, which is Diabolic Edict and nothing
    else.

    **Two filters, because they are two questions.** The `EffectRecipient` names
    who sacrifices (CR 115.1's target — Diabolic Edict's "*target player*"); the
    primitive's own filter names what is sacrificed (CR 701.21a's "its controller
    moves **it**"). A first draft read both off the recipient and would have made
    every edict either sacrifice a player or target a creature.

    **The choosing player is the target, not the caster**, which is why this is
    §4.9's "resolution-time selection path" and not a cast-time one. `cant-cast-play-or-activate` and
    `cant-be-targeted` own the cast-time and targeting sites and RS-1 did not touch them.

    **Reachability (2026-09-03):** nothing owed — `cant-cast-play-or-activate` owns the cast-time and
    targeting sites.

    **Sized:** none.
    **Slotted:** none — a record of why `EffectPrimitive::Sacrifice` carries two
    filters, read by `cant-cast-play-or-activate` and `cant-be-targeted` when they take the cast-time and targeting sites.

38. **~~The keyword-derived restriction sweep is asked only of the event's
    subject.~~ — ✅ CLOSED 2026-10-09 (PR #238).** — archived.
    A record the code holds: `engine/restriction/predicate.rs`'s `debug_assert`
    says why, beside `cant-effects-architecture.md` §3.5.
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 38".

39. **Perf did not move, measured interleaved in one sitting.** Six alternating
    200-game runs at `--seed 12345` on the frozen `PERFORMANCE_POOL`, first pair
    discarded as warm-up: **main 207.1 ms CPU/game, RS-1 205.0** — a 1.0%
    *improvement*, i.e. indistinguishable from zero. Both binaries built from
    the same toolchain minutes apart, main from a throwaway `git worktree`.

    **RB's recorded 13.04 ms/game was not used and could not have been.** This
    machine now produces ~14.6 ms/game on *unmodified main*, which is the same
    machine drift commit `a926627` documented. A stored baseline from another
    day would have reported a 12% regression that does not exist.

    **What this did *not* measure — and the policy change that came out of it.**
    `PERFORMANCE_POOL` contained no restriction source, so every `is_prohibited`
    call in the A/B returned on the gate's **closed** path. That is the case
    that matters for "did RS-1 slow down every board that existed before it",
    and the answer is no. The **open** path — a board that *does* have a
    restriction source, where each proposed action costs a
    `battlefield_ids_ordered` sweep of `get_effective_abilities` — was
    unmeasured, and could not be measured by an A/B against `main`, because
    `main` cannot play the cards that open it.

    **So the pool stopped being frozen** (owner call, 2026-09-01). The freeze
    existed to keep stored numbers comparable, and `CLAUDE.md` already forbids
    comparing a stored *timing* number — an interleaved A/B uses one pool in
    both arms by construction, so stability across months bought it nothing.
    What the freeze cost instead was representativeness: left alone, the pool
    measures a shrinking fraction of the engine, and "flat on the performance
    pool" decays into "flat on the parts that existed in 2026-08". That is the
    same argument the two-pool split already won one level down, where a card
    was kept *out of the registry* to protect a number.

    Sigarda and Diabolic Edict were added, 55 → 57, and
    `engineering-practices.md#cards-and-pools`'s table was re-recorded — with `ms/game`
    **removed** from it, since a stored timing figure was never comparable
    across days and someone will always compare a number that is present. Its
    seed-deterministic rows stay, because those are fixtures rather than
    benchmarks and an addition genuinely does invalidate them.

    **And the open path finally has a number: ~1%.** Interleaved 55-pool vs
    57-pool at `--seed 12345`, **same engine binary source**, four rounds after
    a discarded warm-up pair: **187.6 vs 189.6 ms CPU/game**. That is a *card*
    cost rather than an engine one — both arms run identical code, and what
    differs is how often a board has a restriction source at all. It is inside
    the ~2% within-sitting spread §3.2 measures, so the honest statement is
    "the gate holds up on boards that open it", not "it costs 1%".

    Worth noticing on its own: this sitting read 187–193 ms where the sitting
    two hours earlier read 203–210 on the same tree. Third independent
    confirmation, after `a926627` and the RS-1 A/B, that a stored ms figure is
    a measurement of the machine.

    **Reachability (2026-09-03):** nothing owed — a measurement record.

    **Sized:** none.
    **Slotted:** none — a record of RS-1's interleaved A/B and the open path's
    ~1% card cost; ending the pool freeze is `engineering-practices.md#cards-and-pools`'s.

### Found by the fork-and-search question (2026-09-01)

40. **The decision-site invariant, and the two things that break it today.**

    > **No decision site may hold state that changes the game's *outcome* and is
    > not in `GameState`.**

    **Why this shape and not "everything in `GameState`".** The absolutist form
    was the framing this arrived in, and it is too strong: it condemns state
    whose loss costs nothing. The test that separates them is *drop it and
    re-derive* — if the game reaches the same outcome, the state is bookkeeping
    and may live on the stack.

    **What the invariant protects.** Forking. To search, a harness clones
    `GameState` at a decision point, plays forward, and comes back to try the
    other option. `GameState` already derives `Clone`; a fork is sound exactly
    when the clone is a complete description of the game at that instant. It is
    also what makes a pending decision *serializable*, which is the same
    property a self-hosted server needs to survive a dropped connection — so
    this is not AI-only spend.

    **Measured, not assumed. What is on the stack at a decision point:**

    | Site | Stack-resident | Outcome-bearing? |
    |---|---|---|
    | `priority.rs` priority loop | the last rejection, `rejections` | **No, since item 193 (2026-10-02).** `all_candidates` left the stack with item 139, so the list is enumerated per prompt, and the blacklist left the engine with item 193, so nothing filters it: a fork offers what the original did. The last rejection rides on the re-ask's prompt, and only an agent that reads it can answer differently, which is that agent's state, cloned with it |
    | `put_on_stack.rs::run_mana_ability_window` | the `failed` set | **No** — same shape; the mana pool itself is on `GameState` |
    | `put_on_stack.rs` 601.2b–d | the in-flight `StackEntry`, pre-push | **Yes** — see below |
    | `apply_replacements` | `applied` / `declined` / `exempt_applied` | **Yes** — see below |

    `priority_player` is already a `GameState` field, which is the fact that
    makes the first row cheap.

    **Violator 1 — the CR 614.5 sets (`engine/replacement/pipeline.rs`).** `applied`,
    `declined` and `exempt_applied` live in `apply_replacements`' frame and are
    consulted across the `ask_choose_replacement_effect_to_apply` / `ask_yes_or_no`
    (`Question::ApplyOptionalReplacement`) prompts. Fork at a CR 616.1 prompt and the branches disagree about which
    effects have already applied — so a *different replacement* applies, which
    is a different game. Worse than a wrong answer in one respect: the `declined`
    set is what stops the loop re-offering a declined optional forever, so a
    resumed frame that lost it **hangs**. TR-5f added a prompt to the same
    decide loop, after the pipeline: CR 508.4's choice of what a creature put
    onto the battlefield attacking attacks (`decide_entry_attacks`,
    `ChooseWhatEnteringCreatureAttacks`). It holds the batch's members the way this one
    does, so a resumable batch answers both (the item 6 audit, 2026-10-22).

    **Violator 2 — `put_on_stack.rs`, the CR 601.2 announcement window.** Between the
    card leaving hand and the `StackEntry` being pushed, the proposal (modes,
    targets, X, chosen costs) is a local. The `rollback_cast_to_hand` call
    sites are the evidence: a rewind is possible precisely because the state is
    not yet committed anywhere a clone would see. This one is a *fact* on the
    triage split — the announcement is CR 601.2's own sequence, and a later
    phase cannot reconstruct what a player chose at 601.2b.

    **Neither is a bug today**, and that is the point of recording them: nothing
    forks. They are the debt a fork-based harness inherits, and the cost grows
    per phase — RS-1 added one decision site (`sacrifice_of_choice`), `cant-be-targeted` and `cant-cast-play-or-activate` add
    six by its own sizing row. **The invariant is cheap as a review rule and
    expensive as a migration**, which is why it is written down before there is
    a customer.

    **Reachability (2026-09-03):** unreachable — nothing forks: no harness
    clones `GameState` at a decision point (`tests/` has no such test). RC-5's
    `GameState::entry_selection` (item 55) is the in-tree precedent for the
    fix's shape.

    **Sized:** violator 1 — a `PendingReplacement { applied,
    declined, exempt_applied }` on `GameState`, saved and restored by
    `execute_batch_inner` the way `entry_selection` is, ~80–120 lines; violator
    2 — a `PendingCast` holding the 601.2b–d proposal that the rewind sites
    and the push read, ~200–300 lines; both land with the first fork-based
    harness, the AI track, not before.

    **CV-2a (2026-09-28):** violator 1's sizing omits the group's members. A
    fork at a CR 616.1 prompt after an application also needs the rewritten
    events, so `PendingReplacement` holds them beside the three sets, and an
    entry copy's captured values are the largest thing they carry (an `Arc`,
    so the fork shares them).

    **RD-2 (2026-09-09):** violator 1's three sets are now per subject group
    rather than per member — the same frame, the same debt. One more piece of
    decision state arrived and *did* go on `GameState`: CR 615.7's allocation
    answers (`prevention_allocations`), because they are read across the
    prompts of groups decided later, which is exactly the fork-at-a-prompt
    test. Item 55's `entry_selection` was the first instance of the fix's
    shape; this is the second, and the table above gained no third violator
    then. **It has one now (2026-09-15, the post-RE audit's pass 3):** the
    priority loop's `all_candidates` and `blacklist`, found by running item
    41's test as a probe — item 139.

    **A4h (2026-09-16):** the row is honest now and one of its two halves is
    closed. `all_candidates` is gone from the frame; `blacklist` is not, and
    the fork test is what turned "wrong" into a number — with the enumeration
    fixed and the blacklist left alone, 52 of 15,646 branches still failed to
    replay, every one of them offered a list the original had filtered. The
    third thing the pass found was not decision state at all but an
    enumeration gap (item 150), and it is the reason the count is 0 rather
    than 52: the actions the blacklist still holds are ones no fresh
    enumeration offers back. **That is a property of today's pools, not of the
    design** — one card whose activation fails for a reason the oracle cannot
    read puts the count back above zero, and item 140's `blacklist` on
    `GameState` is what makes it structural.

    **Item 193 (2026-10-02):** the blacklist is gone and the engine filters
    nothing, so a fork is offered what the original was.

    **The triggers midpoint audit (2026-10-08):** three more sites, in the
    trigger code and not in the table: CR 603.3d's targets at placement, CR
    603.7b's choice of cause, and CR 303.4f's host for a returning Aura. Item
    233.
    **`pausing-at-a-decision`'s design (#306, 2026-11-01) supersedes the
    migration.** A paused game keeps its own call stack, so neither violator
    needs to move: a fork copies the game at the last anchor (a priority
    prompt asked for the first time in its window) and replays the answers
    since, which rebuilds
    the CR 614.5 sets and the CR 601.2 announcement as play built them
    (`setup-architecture.md#7e-pausing-at-a-decision`, decision 3, (b), taken).
    The invariant narrows to: no decision site holds state off `GameState`
    past the next anchor. The build closes this item, with its fork
    test at every decision.
    **Slotted:** `pausing-at-a-decision`, whose build after v0.5, with the AI
    harness, closes it as superseded.

41. **A fork at a *priority boundary* is probably sound today, and one test
    would settle it.** Every entry in the table above is unwound at a priority
    pass: the two non-outcome-bearing sets are loop locals that do not survive
    the iteration, and neither cast nor `apply_replacements` is on the stack.
    That matters more than it sounds, because the priority boundary is where
    essentially all the strategic signal in Magic lives — what to cast, what to
    attack with. Search over *those* with a fast policy answering the micro
    choices inside a rollout is how strong engines in adjacent games are built,
    and it needs no resumable engine at all.

    **The test, ~150 lines:** clone `GameState` at every priority pass, run both
    copies to completion under a scripted `DecisionProvider`, assert identical
    event logs. If it passes, forkability exists today and item 40 is purely
    forward-looking. If it fails, the failures *are* the enumerated list of what
    is on the stack that should not be — useful either way, which is what makes
    it worth a day before any refactor is priced.

    **One thing that test will surface, and it should be a decision rather than
    a discovery:** `RandomDecisionProvider` owns its `StdRng`, outside
    `GameState` (deliberately — `CLAUDE.md` names it as one of two opt-outs).
    For search that is arguably correct, since determinization *wants* to
    re-randomize the unseen library per branch. For "replay this game exactly"
    it is wrong. The two forks share nothing and diverge, and which of those is
    intended has never been written down.

    **Measured 2026-09-15 (the post-RE audit's pass 3), and promoted to a
    requirement.** The test was run as a throwaway probe in the shape above —
    record every provider answer; clone `GameState` at the first prompt of a
    priority round; replay the recorded answers from that prompt on; compare
    the rendered logs with ids masked — over 20 games at two seats
    (`performance`), 20 at four (`stress`) and 10 at Commander scale (four
    100-card decks, 40 life): **779 forks, 741 identical continuations, and
    every one of the 38 divergences is item 139's retry list** — a prompt
    mismatch at the fork itself, none silent. So nothing else on the stack
    at a round start is outcome-bearing, which is what this item predicted,
    and the one thing that is was not in item 40's table. Two things the
    probe could not fork: a prompt mid-round (item 140) and the cleanup
    step's CR 514.3a re-loop. **The requirement:** a fork at any priority
    prompt, resumed with the same answers, replays the original event
    stream identically; the test lands in item 139's PR, asserting every
    round-start fork, and gains the mid-round forks when item 140 lands.
    **The RNG question, decided rather than discovered:** a fork carries
    both streams — `GameState.rng` in the clone, and the provider's `StdRng`
    by cloning the provider (`RandomDecisionProvider` needs
    `#[derive(Clone)]`; `RefCell<StdRng>` is `Clone`) — so replay-exact is
    the default and the test's premise; a search that wants determinization
    reseeds the *branch's provider* explicitly, never the state's `rng`;
    and re-randomizing an unseen library is `backlog.md` §2.9's per-viewer
    question, since a clone carries every library in its shuffled order and a
    search over it is omniscient until that query exists.

    **Met for round starts 2026-09-16 (A4h), and the test is in the tree.**
    `tests/priority_fork_test.rs` clones `GameState` and the provider at every
    priority prompt where `priority_player == active_player` — the round start
    and the active player's own re-asks, which is what the state can tell apart
    — resumes through `Game::resume_turn_at_priority`, and requires the two
    rendered logs to be equal **verbatim, ids included**: A4g made ids
    process-stable, so the probe's mask is gone and the assertion is stronger
    than the probe's was. Three boards, one seed each, about six seconds in
    debug; the 64-seed sweep behind them is an `#[ignore]`d test, 192 games in
    about two seconds in release. What it took was **two** fixes, not one —
    item 139's fresh enumeration and item 150's target check — and the sweep
    reads 119 failing branches on `main`, 38 with item 139's fix alone, 92 with
    item 150's alone, **0 of 13,530 with both**. The RNG decision above is what
    the test implements: both streams cloned, and the guard on it is a fourth
    test that reseeds the branch's provider and requires a *different* game.

    **What is still owed** is item 140's half — a prompt anywhere else in a
    round, and CR 514.3a's cleanup re-loop. The blacklist, the one thing on
    the frame that could decide a prompt, left the engine with item 193
    (2026-10-02). The entry
    point item 140 extends rather than replaces is in the tree
    (`Game::resume_turn_at_priority`); what it adds is a round that can start
    at a seat other than the active player.

    **Extended 2026-10-30 over item 6's state (the item 6 audit's readiness,
    PR #300, `3ad11939`).** A branch's log can match while its state does not,
    so each branch's end state is now compared with the original's whole
    (`test_support::debug_without_bookkeeping`): every field but the ones a faithful
    replay may differ in that are no part of the game, the diagnostics, the
    layer memo a resumed branch fills again, and the instruments' handles,
    the event recorder's naming its branch. A
    fourth gate forks while a delayed trigger or a return waits, which none of
    the three boards ever did (seed 38 on `stress` at four seats, seed 52 on
    `performance` at two). Broken on purpose two ways (a draw from the state's
    stream at resume; the waiting returns cleared at resume), it fails 78 and
    13 branches whose logs all match; the sweep reads 0 of 13,174 diverging.

    **Reachability (2026-09-16):** closed for round starts — asserted every
    run; reachable for the rest, item 140.

    **Sized:** ~~the test, ~250 lines beside `tests/determinism_test.rs`~~ —
    **built 2026-09-16** (A4h), 440 lines: a fork recorder that doubles as the
    branch's prompt watcher, three boards, the reseed guard and the sweep. No
    id mask, and no replaying provider — cloning the random one is the replay.

42. **~~`EventLog` is on `GameState` and grows monotonically.~~ — ✅ CLOSED
    2026-09-25 (the bounded-state PR).** — archived. `GameState.events` is an
    `EventWindow`, flushed when the outermost dispatch returns; a trigger
    binding copies the records it matched; the whole stream is a recorder's,
    attached by whatever reads it.
    **Reachability (2026-09-25):** closed — the bounded-state PR.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 42".

43. **~~CR 122.6a names a player and `EnterMods` does not carry one~~ ✅ CLOSED
    2026-09-14 (RE-5's review, theme A) — built.** `EntryCounters.by` and
    `EntryCountersTemplate.by`, the merge keyed on `(kind, putter)`, the entry
    door reading each row's putter ahead of the entry's controller, and a
    `by: Option<PlayerRef>` on `EffectPrimitive::AddCounters` and `GetCounters` for
    Bold Plagiarist's shape on a proposal. RE-5 had closed it on 2026-09-13
    on an empty Scryfall query, which the review's rule rejects — the CR is
    the customer, a printed card is the test (`engineering-practices.md#gaps-a-phase-finds`;
    `replacement-architecture.md` §11 item 83).
    → `plans/archive/codebase-state-closed.md`.

    **Reachability (2026-09-14):** closed — built; no printed producer names
    a putter at an entry, and the fixture tests do.

44. **`is_prohibited`'s battlefield sweep has the gate defect `gather` just had,
    and it measures flat — which is the finding (recorded 2026-09-01, RC-2
    review).** `engine/restriction/predicate.rs` gates its sweep only on
    `has_static_source`, "is *anything* on this board a static restriction
    source", and then walks `get_effective_abilities` for every permanent. It is
    structurally identical to the sweep in `replacement::gather` whose
    per-permanent gate was worth **10.3%** of total game time — and
    `is_prohibited` is called more often, on every iteration of the CR 616.1 loop
    for every proposed action.

    **Measured anyway, because structure is not exposure: −1.0% on
    `performance` and −1.6% on `stress`**, four interleaved rounds each at 200
    games, both inside the run-to-run spread. Event streams byte-identical. The
    reason is the card, not the code: `restriction_ability_sources` is non-empty
    only while a printed restriction is on the battlefield, and the only one in
    the pool is **Sigarda at {2}{G}{W}{W}** — gold and five mana, so she is in
    one deck in sixteen and lands late when she lands at all. `gather`'s gate
    opened on turn two of most games because RC-2 put a *tapland* in the pool.
    (**The "one deck in sixteen" half is history from 2026-09-03 on**: the
    `Everywhere` land removed `random_deck`'s color filter, so every deck now
    draws uniformly from every nonland. Sigarda's five mana is the whole of the
    argument since then. Corrected 2026-09-08 by the RD-1 review, which found
    the same stale claim repeated in two card files.)

    **So this is deferred rather than done, and the trigger is a card, not a
    date.** The fix is five lines and exactly `gather`'s — skip the permanent
    unless `restriction_ability_sources.contains(&id)` or the registry summary
    reports a Layer 6 grant, which is the same predicate one object at a time,
    exact by the same argument and inheriting the same Layer 1 hole (item 16).
    **Do it with the first cheap or colorless restriction card**, which `cant-cast-play-or-activate` and
    the combat phases will both want; until then it is a 10%-shaped cliff nobody is standing
    on. The general lesson is worth more than the item: **a sweep for this defect
    shape would have "fixed" this instance and reported a win it did not earn.**

    **Reachability (2026-09-03):** reachable — not wrong; perf only, measured
    flat because Sigarda is still the only restriction source and lands late.

    **Sized:** five lines at `predicate.rs:107` — `gather`'s
    per-permanent gate — with the first cheap or colorless restriction card,
    `cant-cast-play-or-activate`.
    **Slotted:** `cant-cast-play-or-activate`, whose first cheap or colorless restriction card opens
    the sweep: `gather`'s per-permanent gate at `predicate.rs`.
    **Updated 2026-10-30 (item 356):** `gather` now files its printed sources
    by the kind of action they watch (`GameActionKindMask`) and asks only
    those filed under the proposal's kind. A "can't" event restriction
    (`Restriction::Event`) reads the same patterns through the same
    `pattern_watches`, so `restriction_ability_sources` could be filed the same
    way, beside the five-line gate; the size stays with this slot.

45. **Engine cost is now a fixture, and it found two determinism violations the
    old rule could not see (added 2026-09-01).** `state/diagnostics.rs` counts
    layer walks, computed frames, replacement gathers and restriction queries per
    game; `fuzz_games` prints them and `fuzz-record.md` stores them
    beside turns-per-game. Overhead A/B'd below the noise floor.

    **Two sites had to be ordered before the numbers held still**, and both were
    correct under CLAUDE.md's determinism rule as written — `combat/steps.rs`'s
    first-strike scan and `targeting.rs`'s `has_any_legal_choice`, each an `any`
    over `battlefield`'s `HashMap` with a layer query inside. `any` over a set is
    order-independent, so the *answer* never varied and neither site ever
    appeared in `determinism_test` or a `--dump-events` diff; what varied was how
    many walks the short circuit took to get there (~14 per 50 games). The rule
    now reads "a choice, log **or count**".

    **The number itself points at work already scheduled.** ~109,000 layer walks
    per game against **669** gathers: the CR 614 pipeline is low single digits of
    engine cost even sweeping the whole board, and the bulk is ordinary oracle
    traffic with no memo between calls. That is `CLAUDE.md` critical-path item
    7's cross-call memoization, which already has a hard back-stop before Phase
    8 — so the instrument's first finding is that **no new performance work is
    warranted**, which is exactly what an instrument is for.

    Two follow-ups it makes cheap rather than urgent: attributing the walks to
    call sites (a profiler's job, deliberately not built here), and deciding
    whether a `GameState` clone for search should inherit the counts or reset
    them — today it inherits, so a branch's cost is a subtraction.

    **Reachability (2026-09-03):** nothing owed — two open decisions (walk
    attribution; whether a clone inherits the counts), neither with a customer.

    **Sized:** none until a profiler question needs one.
    **Slotted:** Phase 10, whose profiler attributes the layer walks and whose
    fork harness decides whether a clone inherits `Diagnostics`' counts.

### Found by the look-ahead frame (2026-09-02, RC-4)

46. **~~The frame is per entry, not per batch, and §5b says it should be per
    batch.~~ ✅ CLOSED 2026-09-13 (RE-4).** The frame half was RC-4b's; the
    producer is `GameAction::CreateTokens`, whose performer proposes every
    token's entry as one batch — Raise the Alarm in the pool is the first
    plural entry a measured game builds. → `plans/archive/codebase-state-closed.md`.

    **Reachability (2026-09-13):** closed — RE-4.

### Found by the RC-4 review's nesting audit (2026-09-02)

51. **~~A rewound cast leaves its CR 601.2a move in the log.~~ — ✅ CLOSED
    2026-09-02 (RC-4b).** — archived.
    **Reachability (2026-09-03):** closed — RC-4b, PR #87 (6541d0b).
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by the RC-4
    review's nesting audit (2026-09-02)" item 51.

### Found by RC-4b — entering is one event (2026-09-02)

52. **~~A token whose entry is exiled instead records `from: Battlefield`.~~
    ✅ CLOSED 2026-09-13 (RE-4).** The substitute is `GameAction::CreateTokenIn`
    — an appearance, announced as `TokenCreated { Exile }` — and the token has
    no `ZoneChange` at all; Hallowed Moonlight is registered and reaches it.
    → `plans/archive/codebase-state-closed.md`.

    **Reachability (2026-09-13):** closed — RE-4.

### Found by RC-5 — applying an entry can move the board (2026-09-03)

**Shipped:** CR 614.13/13a/13b as `Rewrite::EnterAfterMoving`, and
`EnterMods.counters` given an amount the board decides. `+2,239 / −121` across
18 files. **Trace page:**
[`plans/traces/rc-5-applying-an-entry-can-move-the-board.html`](traces/rc-5-applying-an-entry-can-move-the-board.html)
— four boards, every read labelled board / frame / scope / player.
`replacement-architecture.md` §9 has the design, the findings and the
measurement; what follows is what a later phase has to know.

53. **`apply_rewrite` takes `&mut GameState`, and exactly one arm needs it.**
    CR 614.13 is the rules' own statement that applying an entry replacement may
    change the board, so a `Rewrite` is no longer a pure function of the event.
    Every other arm still is. The moves are decided through
    `decide_just_before_entry` and performed by the batch right before its
    entries (since #294), never written directly — and the loop's termination argument is untouched,
    because `apply_auxiliary_move` cannot create a replacement effect and the
    applied set still bounds the iterations.

    **Will the next arm need it? Asked on review, and the answer is mostly no.**
    RD's `Amount` (614.5 doublers, 615.7 partial prevention) is arithmetic on
    the event. RD's `Retarget` (614.9) re-checks its destination against the
    board, which is a read. CV-2's copy-on-enter (616.1c) *chooses* a donor,
    which is a prompt — `&GameState` plus `ctx.dp`, as
    `EnterUnderControlOf(Opponent)` already is. **The one that will is piece 4**,
    CR 614.12a's choice-carrying mods: "as this enters, choose a color" has to
    record the choice somewhere a linked ability can read it, and that write is
    on the object. So the count stands at one arm today and two when linked
    abilities land — which is the argument for leaving the signature `&mut`
    rather than threading a narrower capability that would be widened twice.

    **Answered by RE-3 (2026-09-12), and "mostly no" held.**
    `AmountRewrite::LifeFloor` is the second arm to consult the board — Ali from
    Cairo's clamp is against the affected player's life total *now* — and it is
    a **read**, one `get_player` in `apply_rewrite`'s `LoseLife` leg. So the
    count of arms needing `&mut` still stands at one, and the prediction's list
    of reasons an arm might want the board (arithmetic, a re-check, a prompt) is
    now four for four. Piece 4 remains the one that will write.

    **Reachability (2026-09-12):** nothing owed — a signature decision,
    recorded, and re-checked against a new arm.

    **Sized:** none.
    **Slotted:** none — a record of why `apply_rewrite` keeps `&mut GameState`,
    re-checked when `chosen-color-plus-could-produce`'s entry choice writes on the object.

54. **~~`execute_actions_new_batch` is §4.2's one exception.~~ — ✅ CLOSED
    2026-10-09 (PR #238).** — archived.
    A record held by `replacement-architecture.md` §4.2 and `CLAUDE.md`'s
    chokepoint section.
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 54".

55. **~~`GameState::entry_selection` is batch-scoped state.~~ — ✅ CLOSED
    2026-10-09 (PR #238).** — archived.
    Done, and recorded as item 40's precedent, where item 40 carries it.
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 55".

56. **CR 614.13b is redundant until two effects' zones chain, and that is worth
    knowing before the next rule like it.** A sacrificed creature stops matching
    the next battlefield filter on its own, so the CR's own example — one
    Runeclaw Bear, devour 3 and devour 5 — gives the right answer with the rule
    deleted. It bites when one effect *writes into* the zone the next one reads:
    devour into a graveyard, then Sutured Ghoul's exile. **Found by the mutation
    pass, not by the design**, and the lesson generalizes: `§10`'s
    "mutation-check every assertion" can report a weak *board* rather than a
    weak assertion.

    **Reachability (2026-09-03):** nothing owed — a lesson about boards.

    **Sized:** none.
    **Slotted:** none — a record that a mutation pass can flag a weak board,
    not only a weak assertion: CR 614.13b bites only when two effects' zones
    chain.

57. **`AmountExpr::ThisObjectsPower` has exactly one evaluator, and the other two
    refuse it.** — ✅ closed, archived.
    **Reachability (2026-09-07):** closed — CM-2, and the answer is that there
    is no third evaluator. …
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by RC-5 —
    applying an entry can move the board (2026-09-03)" item 57.

58. **~~Item 47's predicate has a fourth expiry condition, and RC-5 fired it.~~
    — ✅ CLOSED 2026-10-09 (PR #238).** — archived.
    A record held by RC-5's landed record and `replacement-architecture.md`'s
    feeds table.
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 58".

59. **Sutured Ghoul's power and toughness are missing, not wrong.** Its `*/*`
    box is a CDA (CR 208.2) whose text reads "the exiled cards", which CR 614.14
    links to the exiling ability — CR 607, whose live home is `backlog.md` §2.2
    (the `T##` labels are the archived plan's vocabulary, not a queue), the same block Painter's
    Servant sits behind. The card is registered at its printed box's value
    without the CDA, **0/0**, which is also the right answer when nothing is
    exiled; a Ghoul that exiles something should live and dies to CR 704.5f
    instead. In the default registry, so `--pool stress` plays it; out of
    `PERFORMANCE_POOL`. **Closes with `backlog.md` §2.2**, and it is the second card in the
    pool whose printed P/T box the engine cannot fill (Keldon Warlord's is
    filled).

    **Reachability (2026-10-22):** reachable — wrong today, and counted
    (`--pool stress --require "Sutured Ghoul"`, 40 games, seed 12345,
    `--dump-events`): 16 entries in 11 games; 8 exiled at least one creature
    card first (RC-5's auxiliary graveyard→exile moves, performed); 15 died at
    once to CR 704.5f as a 0/0; **7 did both**, in 5 games, and CR 208.2 with
    CR 604.3 make its power and toughness the exiled cards' totals, so each of
    those seven should have lived. Registered without the CDA on purpose and
    recorded as such, so this is a known wrong answer rather than a discovery —
    but it is the first item on this list that a fuzz game fails today, in
    about one game in eight, and it stays that way until CR 607 (`backlog.md`
    §2.2).

    **Sized:** `backlog.md` §2.2 sizes linked abilities at one
    phase — per-pair state that survives a zone change; the Ghoul's CDA is then
    ~30 lines reading its linked exile set. Until then the choice is the pool's:
    keep the loud 0/0 (it dies at once, which the log shows) or take the Ghoul
    out of the default registry.

    **Scheduled (2026-09-15, post-RE audit):** owner `backlog.md` §2.2,
    unchanged, and the loud 0/0 stays in the stress pool on purpose — taking
    the Ghoul out is a pool move for a wrong answer the §2.2 phase fixes
    whole.
    **Slotted:** `linked-abilities`, whose per-pair exile record Sutured
    Ghoul's `*/*` CDA reads (`route-review`, 2026-10-29); it was
    `breadth-features`' `backlog.md` §2.2.

60. **~~Master Biomancer's Mutant clause is unimplemented, and it is not one
    field.~~ — ✅ CLOSED 2026-09-28 (RG).** — archived. The Mutant is a
    `CharacteristicChange` the creature enters as, kept in
    `PermanentState::entered_as` and applied at layer 4 at its timestamp
    (`replacement-architecture.md` §3.5). It is no ability's effect, so a
    Mutant that loses every ability, Biomancer's included, stays one.
    **Reachability (2026-09-28):** closed — RG.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 60".

61. **~~Every auxiliary move of one entry event should be one batch, and RC-5 ships one per application.~~ — ✅ CLOSED 2026-10-26 (PR #294, `batch-legality-and-entry-choices`).** —
    archived.
    Devour's moves are decided as its replacement applies, under a batch id the
    batch's first opens, and ride on their entry (`BatchMember::just_before_entry`);
    phase 2 performs every entry's moves as that one event, right before the
    entries (Wood Elemental's, Overlaid Terrain's and Shimatsu's rulings), and
    devour counts what will be performed. An entry replaced after devour chose
    sacrifices nothing (CR 614.6).
    **Reachability (2026-10-26):** closed — PR #294.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 61".

62. **~~`AuxiliaryMove` has no chooser field, so "you" is the effect's controller — and the two printed shapes disagree.~~ — ✅ CLOSED 2026-10-26 (PR #294, `batch-legality-and-entry-choices`).** —
    archived.
    No field was needed: a granted devour is the entering creature's own
    ability, found on its CR 614.12 frame by the gather's entering leg, which
    hands it the controller the creature enters under. `grants_devour` is now a
    real Layer 6 grant, and a test has another player's enchantment grant it.
    **Reachability (2026-10-26):** closed — PR #294.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 62".

63. **~~`per_chosen` is a constant per object, and Thromok the Insatiable's is not.~~ — ✅ CLOSED 2026-10-26 (PR #294, `batch-legality-and-entry-choices`).** —
    archived.
    `AuxiliaryMove.per_chosen` carries a `PerChosen`: `Fixed(n)` for devour N,
    `Count` for "devour X, where X is the number of creatures devoured this
    way", so three creatures give nine counters (Thromok's ruling).
    **Reachability (2026-10-26):** closed — PR #294.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 63".

64. **~~`PermanentFilter` filters objects in zones where nothing is a
    permanent, and the name now lies.~~ ✅ Renamed to `ObjectFilter` 2026-09-07
    (CM-0, `cost-architecture.md` §3.2).** — archived.
    **Reachability (2026-09-07):** closed — renamed.
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by RC-5 —
    applying an entry can move the board (2026-09-03)" item 64.

65. **~~`order_invariant_entry_bucket` was named after its implementation.~~ —
    ✅ CLOSED 2026-10-09 (PR #238).** — archived.
    Closed by RD-2 (2026-09-09): the names are `ordering_cannot_change_outcome`
    and `must_choose_among`.
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 65".

### Found by CM-1 — cost modification (2026-09-07)

**Shipped:** CR 601.2f whole — assembly and modification — as
`engine/cost_determination/`, the cost effects discovered off
effective ability lists behind a three-leg gate; `Effect::CostModification`,
`Condition::ThisObjectUntapped`, `Question::OrderCostReductions`; the castability
preview reading the locked cost; Thalia (pooled), Goblin Electromancer,
Trinisphere. `plans/cost-architecture.md` has the design, the sizing of
CM-2–4 and `hybrid-and-phyrexian-payment`, and the Krark-Clan Ironworks loop as the casting pipeline's
integration test; what follows is what a later phase has to know.

**Measured** (`plans/fuzz_ab.py`, 2026-09-07, three arms — `main`, the CM-1
engine with its three cards registered but not pooled, and CM-1 pooled): the
unpooled arm reproduces `main` byte for byte on `performance` outside the
timing block, so every counter the pooled arm moves is Thalia's doing and not
the engine's; CPU/game 15.67 → 15.70 ms (+0.2%), deterministic in all three
arms. Thalia forced into every `performance` deck resolves in 66% of 200
games; with Humility forced beside her, both are on the board in 52%.
`fuzz-record.md` has the re-recorded table.

70. **`run_mana_ability_window` closes the moment the pool covers the cost, and
    CR 605.3a has no such clause.** — ✅ closed, archived.
    **Reachability (2026-09-08):** closed — CM-4.
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by CM-1 — cost
    modification (2026-09-07)" item 70.

71. **The window's opening condition is right by accident.** — ✅ closed,
    archived.
    **Reachability (2026-09-08):** closed — CM-4.
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by CM-1 — cost
    modification (2026-09-07)" item 71.

72. **CR 732.1's reversal of mana abilities is the player's option, and the
    engine never offers it.** "Each player may also reverse any legal mana
    abilities that player activated while making the illegal play"; the
    rewind keeps them every time, which is *a* legal answer and not the
    player's. The Mind Stone puzzle (`cost-architecture.md` §3.11) is the
    board where it is observable; the one question left for a judge there
    is where the surviving trigger goes after the rewind, not whether the
    reversal is offered. Widens `backlog.md` §2.18's reversal entry, which
    already named the prompt.

    **Reachability (2026-09-07):** reachable — not wrong; a forced choice.

    **Sized:** a `Question` at the two rewind sites and the mana undone
    silently, ~60 lines. **Placed 2026-09-08 (CM-4): with the trigger phase,
    critical-path item 6, and not with the payer.** Two reasons, and the first
    is this phase's own criterion. Which mana abilities to reverse is a
    strategic choice — the answers leave different permanents and different
    events, not different mana — so it fails `ui::AutoPayer`'s test for what a
    payer may answer and the payer is the wrong home for it. And the board
    where the reversal is observable is the Mind Stone puzzle, whose remaining
    question is where the surviving Scrap Trawler trigger lands; shipping the
    prompt before that is shipping it against a board the engine cannot
    finish.
    **Two options, and only two — decided 2026-09-18 (A4k, `backlog.md` §2.22
    row 9) and re-derived at its review.** *Reverse all* is a no-log clone
    taken at the window's first activation (item 42's measurement: 4–6 µs)
    and restored at the rewind with `events` truncated to its length — CR
    732.1's "no abilities trigger and no effects apply" by construction, the
    RNG rewound with it, the retry loop's locals and `Diagnostics` kept live.
    *Reverse some* is not a facility the chokepoint has: performed events with
    replacements applied have no per-event undo, and Arena offers undo-all
    only. Re-sized on that: ~40 lines, the clone, the restore and the
    truncation, in place of the ~60 below. **Answered by a middleware? Only
    under the same toggle as auto-yield.** On a human's seat it is a
    prompt-skipping automation — reverse all when the solver made the taps —
    inside the tap solver's decorator (main item 162); on a bot's seat a
    plain policy, `fuzz_games` keeping the taps as today's stream does; never
    silently on a human's. The placement here does not move.
    **The invariant it must keep:** a taken reversal undoes the ability's
    cost and its mana together — one without the other is infinite colorless
    mana from Ironworks and Mind Stone alone (`cost-architecture.md` §3.11).
    **Slotted:** `ironworks-loop`, the Krark-Clan Ironworks loop (moved off TR-7 on
    2026-10-13), whose board is the Mind Stone puzzle's: CR 732.1's
    reverse-all offer, `backlog.md` §2.22 row 9.

73. **~~A conditional replacement or restriction static is inert.~~ — ✅
    closed 2026-09-12 (RE-6).** `register_static_effects` records a source
    through the `Effect::Conditional` wrapper for both kinds, and both sweeps
    — `replacement::gather`'s static leg and `is_prohibited`'s — peel it and
    ask `settled_holds` at the proposal, the evaluator CR 613.11's cost effects
    already use. Laboratory Maniac is the first such card on the replacement
    side; the restriction side is a fixture
    (`a_conditional_static_cant_is_honoured_while_its_condition_holds`).
    *Original entry:* a conditional one was never inserted as a source, and
    the sweeps matched only the bare body.

74. **The generic split and the mana window read only the first `Cost::Mana` —
    closed by CM-1's merge.** — ✅ closed, archived.
    **Reachability (2026-09-07):** closed — CM-1.
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by CM-1 — cost
    modification (2026-09-07)" item 74.

### Found by CM-2 — the spell's own cost abilities (2026-09-07)

**Shipped:** CR 113.6d and 702.41a — a spell's own cost ability as CR 601.2f's
second gather source (`CostSubject::Itself`), `CostChange::ReduceGeneric` with
`engine::layers::compute::settled_amount` behind it, `CardDataBuilder::
affinity_for`, and the `keyword` → `flag_keyword` rename that made room for it;
Myr Enforcer (pooled) and Frogmite. Three of `cost-architecture.md`'s claims
were corrected in place by the building, and §3.7's argument survived intact.
Main item 57 closes here.

**Measured** (`plans/fuzz_ab.py`, 2026-09-07, three arms — `main`, CM-2's
engine with both cards registered but not pooled, and CM-2 pooled): the middle
arm is `IDENTICAL` to `main` on `performance` outside the timing block, so
every counter the pooled arm moves is the pool's. CPU/game 16.63 → 16.50 ms
for the middle arm (−0.8%, inside the sitting's spread); deterministic in all
three arms, and three shell runs at one seed match on both pools. Myr Enforcer
forced into every `performance` deck: cast 167, resolved 166, in 56% of 200
games, 1.74 copies per deck. `fuzz-record.md` has the re-recorded table.

75. **A registry row cannot reach an object off the battlefield, so a granted
    or copied cost ability on a spell is unreachable.** `compute_non_member`
    applies CDAs and no rows at all, so a card in hand or a spell on the stack
    has exactly its printed ability list. Two consequences, and the first is
    load-bearing: source 2's printed gate leg is *exact* rather than an
    over-approximation, which is why reading `card_data.abilities` there is a
    gate and not an answer. The second is a gap — CR 113.6e's second sentence
    ("an object's ability that grants it another ability that restricts or
    modifies how that particular object can be played or cast functions only
    on the stack") has nothing to grant with, and neither has CR 707.10's copy
    of a spell.

    **Reachability (2026-09-07):** unreachable — no route exists to put a row
    on a non-member, and no registered card asks for one.

    **Re-derived (2026-09-14, LJ) — the route now exists, and the heading of
    this item is what went stale.** "A registry row cannot reach an object off
    the battlefield" is no longer true: a `Filter` row naming
    `ZoneSet::STACK` reaches a spell, and one naming `HAND` reaches a card in
    hand. The literal *reachability* sentence survives on a technicality — an
    object a row reaches is a **member**, so nothing puts a row on a
    non-member — and that technicality is the whole change, because
    `compute_non_member` is now the walk of an object **no row names** rather
    than of any object off the battlefield.

    What this costs the item's two consequences:

    - **The load-bearing one is still true, and is now true for a different
      reason.** Source 2's printed gate leg reads `card_data.abilities` for a
      spell, and that was *exact by construction* while no row could reach the
      stack. It is now exact only because no registered row names it. The
      backstop was already built and already OR'd into the gate —
      `any_granted_cost_modification` and `any_copied_cost_modification` — so
      the answer does not change today; what changed is that the gate rests on
      a flag rather than on a structural impossibility, which is a thing to
      know before writing the first stack-reaching cost ability.
    - **The gap half narrowed.** CR 113.6e's second sentence still has nothing
      to grant *with*, but no longer nothing to grant *to*: the zone half is
      built and it is CR 113.6 itself that is missing, which is roadmap row A5 (its third PR, LK).

    **Reachability (2026-09-14):** unreachable — still no registered card puts
    a cost ability on an object off the battlefield, and the two summary flags
    catch it when one does.

    **Re-derived (2026-10-22, the item 6 audit), for LL (2026-09-25).** A hand
    or library card that a row reaches is now left out of the pass
    (`board::left_out_zones`) and stays a member only if a guard keeps its zone
    in, a `Fixed` row names it, or it joins as a source. `compute_non_member`
    walks a left-out card and applies each reaching row as the pass noted it
    (`PassMembership::LeftOut`), so a row does reach a non-member, and "applies
    CDAs and no rows at all" holds only for `PassMembership::NonMember`. A
    spell a stack-reaching row names is still a member. The load-bearing
    consequence is unchanged: source 2's printed leg still rests on the two
    summary flags.

    **Re-derived (2026-09-14, LK) — the gap half now has an owner and a
    name.** CR 113.6e's second sentence still has nothing to grant *with*, and
    LK is the row that was going to change that and did not: §13d decision 4
    defers 113.6e, because its first sentence needs "any zone from which it
    could be played" and `check_cast_legality` still hard-codes `Zone::Hand`
    (`backlog.md` §2.3). So this item's second consequence is no longer waiting
    on an unbuilt facility — it is waiting on §2.3, which is a different
    queue. The load-bearing first consequence is untouched: source 2's printed
    gate leg still rests on a flag rather than on an impossibility, which is
    what LJ's re-derivation established and LK did nothing to move.

    **And the deleted method is worth naming here**, because this item cites
    it: `CostSubject::applies_from_battlefield` was CR 113.6d in a method and
    LK removed it. The zone answer is `engine::zone_function`'s now, derived
    from `applies_to_its_own_object`, which survives because it is the
    *identity* question rather than the zone one.

    **Reachability (2026-09-14, re-derived):** unreachable — unchanged, and now
    blocked on a named row rather than on a missing facility.

    **Sized:** none here; when a route exists, the gather's two summary flags
    (`any_granted_cost_modification`, `any_copied_cost_modification`) are
    already OR'd into source 2's gate and are what catches it, so the cost of
    forgetting is bounded to whatever builds the route. LJ built half the
    route and neither flag needed touching, which is that sentence holding.
    **Slotted:** `permission-design`, which took `backlog.md` §2.3 and designs CR
    113.6e's permissions; the gate's two summary flags catch a stack-reaching
    cost ability.

76. **`Effect::as_…` says what an ability *is*, never where it applies from,
    and all three cost gates are about where.** — ✅ closed, archived.
    **Reachability (2026-09-07):** closed — CM-2. …
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by CM-2 — the
    spell's own cost abilities (2026-09-07)" item 76.

77. **The ordered battlefield sweeps cost ~5% of runtime, and it is the
    deriving, not the sorting.** — ✅ closed, archived.
    **Reachability (2026-11-14):** closed — #328. …
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by CM-2 — the
    spell's own cost abilities (2026-09-07)" item 77.

### Found by CM-3 — lock-in's payment side (2026-09-07)

**Shipped:** CR 601.2h's payment as decide-then-perform — `plan_payment` takes
every choice against one board and `pay_costs` performs it asking nobody
(`engine::costs`); `payment_order_rank`, the engine's pick of CR 601.2h's "in
any order"; `Cost::Sacrifice(ObjectFilter, n)` paid through the chokepoint as
one `execute_actions` batch with `Question::ChooseSacrificeForCost`;
`AdditionalCost::Mandatory` and `is_optional` (CR 118.8b/118.8c), with 601.2b
announcing the optional costs alone; and `castable_spells` refusing a spell
whose mandatory additional cost cannot be paid. Altar's Reap (pooled),
Thunderscape Familiar, Krark-Clan Ironworks, Foundry Inspector and Mind Stone.

**CR 732.1 is answered by construction, and this is where that is recorded.**
The rule's first sentence — "any payments already made are canceled" — has an
empty set to act on, and the reason is a property rather than a rewind:

- The order is chosen so nothing that can fail is paid after something that
  cannot be taken back. `Cost::Mana` is the only cost whose payment can fail
  on a player's choice and it is rank 0; rank-1 costs read state no rank-0
  payment changes; a rank-2 cost's own payment cannot fail, because
  `plan_payment` enumerated its candidates and `try_validate_pick_n` bounds the
  answer. A `debug_assert!` on `pay_costs`'s failure path enforces it.
- The Mind Stone puzzle (`cost-architecture.md` §3.11) reaches the check and
  not the payment: with the ability's own source sacrificed inside its 601.2g window,
  `can_pay_costs` refuses the `Cost::TapSelf` before any cost is paid, and
  `rollback_ability_activation` has nothing to cancel. The Ironworks
  activation stands with its mana and its cost, which is what both readings of
  the open judge question agree on.
- **No second chokepoint exemption.** `// ALLOW(write, cast-rollback):` stays the only one.
  Un-sacrificing would mean retracting an emitted, already-replaced
  `ZoneChange` from the stream the trigger phase reads, and restoring a
  `PermanentState` the move destroyed — a system, not an arm. `CLAUDE.md`'s
  chokepoint section is unchanged by this phase.

**Measured** (`plans/fuzz_ab.py`, 2026-09-07, three arms — `main`, CM-3's
engine with all five cards registered and the old pool, and CM-3 pooled): the
middle arm is `IDENTICAL` to `main` on `performance` at 200 games, so the
engine change moves no counter and changes no seeded stream. `cost-
architecture.md` §6's claim that CM-3 "opens no new path a pooled card would
measure" was right about the engine and wrong about the pool: `Cost::Sacrifice`
is a path the 72 could not reach, so `PERFORMANCE_POOL` grows to 73 — carrying
**Bone Splinters**, +11.9% CPU/game, rather than Altar's Reap at +20.2% for the
same paths. An inert 73rd card costs +14.0%, so the tax is the pool slot and
not the mechanic (`fuzz-record.md` §3.1a).
Zero errors, zero panics, zero `Uncast resolved` in all three arms on both
pools. `fuzz-record.md` has the re-recorded table.

**A fix that came with it:** a mana ability whose cost has a generic component
now gets a real allocation prompt. `activate_mana_ability` passed an empty map,
so such an ability would have failed at payment; no registered mana ability has
one, so nothing was wrong in practice and nothing moved.

78. **`can_pay_costs` checks each cost against the same board, so two
    object-moving costs in one list can both pass and only one be payable.**
    "Sacrifice a creature" twice with one creature answers yes twice. The
    first is paid, the second fails, and the mana ahead of them is gone —
    which is the one board on which CR 732.1's cancellation would be needed
    after all, reached by a cost list rather than by anything a player did.

    **Reachability (2026-09-07):** unreachable — no registered card prints
    two object-moving costs in one list, and none of the five CM-3 added
    does. `payment_order_rank` does not help here: both costs are rank 2, and
    the failure is in the pre-check rather than in the order.

    **One payment's half landed 2026-11-06, at `orders-the-cr-hands-a-player`:**
    two parts that chose one object are refused as the plan is made, ahead of any
    move (`settle_payment_order`), so the first is never paid and CR 732.1's
    cancellation stays unreachable. What stays open is the offer: such a payment
    is still offered and rewound, where a pre-check would never offer it.

    **Sized:** the honest fix is a set-cover pre-check — filters can overlap
    without being equal ("an artifact" and "a creature" over one artifact
    creature), so summing counts per filter is wrong. ~80 lines and a
    matching `plan_payment` change, with the first card that prints two.
    **Slotted:** `remaining-costs`, the cost actions, whose per-action resource check (CR
    118.3) is where a set-cover pre-check over two object-moving costs is
    designed.
    **Owed by the same row to the payment order:** `part_of`'s discard and
    exile arms name no object, since the plan does not choose those cards yet.
    When it does, each arm takes them, as a sacrifice's does, or two such parts
    are ordered as though they used nothing.

79. **~~CR 601.2h's payment order is the player's and the engine takes it.~~ — ✅ CLOSED
    2026-11-06 (`orders-the-cr-hands-a-player`).** — archived. Asked where the orders'
    outcomes differ and only among orders that complete (`engine::payment_order`), on
    Omnath's board from hand.
    **Reachability (2026-11-06):** closed — `orders-the-cr-hands-a-player`.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 79".

80. **CR 601.2h's second payment group is not modelled, and nothing was
    scheduled to model it.** "First, they pay all costs that don't involve
    random elements or moving objects from the library to a public zone, in
    any order. **Then they pay all remaining costs in any order.**"
    `payment_order_rank` implements the first group's ordering and the second
    group is empty for every `Cost` arm — none is random and none moves a
    library card — so there is nothing to put in it and an arm the pipeline
    cannot apply would be worse than a missing one. What was missing is an
    *owner* for the day that changes; this item is it.

    **Reachability (2026-10-23):** unreachable — no `Cost` arm is random or
    moves a library card; mill as a cost (`ATOM-701.17b-002`) is the first
    that will.

    **Sized:** a rank above `RANK_MOVES_AN_OBJECT` and a second sort key,
    ~15 lines, with whichever arm first qualifies. **The thing to notice when
    it lands:** a group-2 cost is by definition one whose payment cannot be
    predicted, so it is the first cost that can fail *after* a group-1
    sacrifice — item 79's constraint and §3.12's argument both meet it there.
    **Slotted:** `remaining-costs`, the cost route's row for the costs CR
    601.2h orders: the second payment group's rank, with a mill cost's fixture
    (Deranged Assistant's shape) (the owner, at #293's review, 2026-10-25: a
    filed gap with printed customers takes a route row).

81. **~~A keyworded additional cost can be mandatory, and `AdditionalCost`'s shape says otherwise.~~ — ✅ CLOSED 2026-11-07 (`mode-rules-and-costs`).** — archived.
    A mode's own cost (CR 700.2h) is a `Mandatory` additional cost assembled
    from the chosen modes, spree's among them: the variant behaves as it says.
    **Reachability (2026-11-07):** closed — `mode-rules-and-costs`.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 81".

82. **CR 704.5p's first sentence is not implemented: an Equipment that becomes
    a creature stays attached.** — ✅ closed, archived.
    **Reachability (2026-09-08):** closed — fixed the same day. …
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by CM-3 —
    lock-in's payment side (2026-09-07)" item 82.

### Found by CM-4 — the mana window and the payer (2026-09-08)

**Shipped:** CR 601.2g's opening condition and CR 605.3a's closing condition,
both explicit; `autopilot::ManaWindowStop` and `ui::AutoPayer`, two `DecisionProvider`
decorators that clients compose; `--no-auto-pay` on both binaries. Items 70 and
71 close here and item 72 is placed. No new card — §3.11's step 3 builds out of
CM-3's registered five — so `PERFORMANCE_POOL` does not move and
`engineering-practices.md#cards-and-pools`'s table is not re-recorded.

**Why two decorators and not one payer with a scope.** The first design gave
`ui::AutoPayer<D>` a `PayerScope` enum so each client could take a subset of
the payment prompts. A scope enum is a closed, hand-rolled enumeration of the
subsets of something that already composes: the second automation — priority
passing, auto-block, an auto-tapper with lookahead — grows it an arm per subset
and makes the payer know about automations that are not its business. Clients
compose a stack instead, and the asymmetry lives in each binary's wiring.
**The stack invariant, written down before the third decorator arrives: one
decorator per `Question`.** Disjoint kinds mean composition commutes and
stack order carries no meaning.

**What a payer may answer, as a criterion rather than a list.** **A prompt
belongs to a payer when it has exactly one legal answer**, so being asked
cannot change anything. `OrderCostReductions` always qualifies (§3.4's theorem:
every order gives the identical total); `ChooseManaTypesToPayGeneric` only when the
caps admit one allocation; `ChooseSacrificeForCost` never.

The criterion shipped weaker and the owner's review corrected it the same day.
It read "every legal answer leaves the same game state except for mana",
justified by mana emptying at end of step (CR 500.4) — which ignores that
*within* the step the residue is playable resource. The board that settles it:
a `{2}{U}` three-drop cast off three blue sources, where which mana pays the
generic decides whether `{U}{U}` is still up for Counterspell, though the spell
being paid for never asked about blue. **The general shape, and it is the same
one item 83 has:** a local test on one payment cannot see a decision whose
consequences are a turn wide. The strict form survives because when there is
one answer there is nothing to see.

**Measured** (`plans/fuzz_ab.py` plus a fourth binary, 2026-09-08, 200 games
at seed 12345 on both pools). Zero errors, zero panics, zero `Uncast resolved`
and zero turn-limit hits everywhere; three shell runs at one seed identical
outside the timing lines on both pools.

| Arm | vs `main` |
|---|---|
| the engine changes alone, decorator dropped | game-identical: `stress` byte-identical, `performance` differs by **2 memo hits** and no game-state counter |
| as shipped (engine + `ManaWindowStop`) | **1 game of 200 differs on `performance`, 8 of 200 on `stress`** |
| `--no-auto-pay` | differs everywhere by design — the agent taps out on every cast |

**So `cost-architecture.md` §6's prediction was half right, and in the opposite
half from CM-3's.** CM-3 predicted "no new path a pooled card would measure"
and was wrong about the *pool*; CM-4 made the same prediction and is wrong
about the *engine* — the counters moved, and not for the reason the phase was
about. The divergence is item 83 and it is entirely the decorator's, which the
fourth binary is what proved: with the decorator dropped, both engine changes
together move no game.

**The cost of offering the window, which is real and is the phase's price.**
The engine no longer returns before enumerating, so every window that opens
pays one extra `enumerate_activatable_mana_abilities`, one `Question` and
one options `Vec`. At 50 games that is memo hits 55,610 → 56,039 on
`performance` (+0.8%) and 57,618 → 58,163 on `stress` (+0.9%), with **layer
walks unchanged at 371** — the extra enumeration hits the memo rather than
walking, which is the good half. CPU/game median 13.42 → 13.53 ms (+0.8%),
inside the ~2.4% run-to-run spread but consistent in direction with the memo
count. There is no cheaper necessary condition for "is there a mana ability to
offer" than the enumeration itself, and the only way to skip it is to not
offer, which is item 70. Its owner was item 77, which #328 closed by deleting
the derived order.

83. **A source can tap itself for mana inside its own 601.2g window, and then
    its own `Cost::TapSelf` cannot be paid.** CR 605.3a lets a player activate any
    mana ability while paying, including one on the very permanent whose
    ability is being activated. `{3}, {T}: …` on a permanent that also has a
    mana ability is the board: tap it for mana in the window, and CR 601.2h
    cannot pay the `{T}`. The activation rewinds correctly under CR 732.1 with
    nothing paid (§3.12's ordering property), so the *outcome* is right in
    every arm.

    **What CM-4 changed is what happens before the rewind.** The engine's old
    stop was `can_pay_costs` over the whole cost list, so once the mana was
    covered and the `Cost::TapSelf` was not, the window kept enumerating and asking
    — and `RandomDecisionProvider`'s `AnyWillDo` arm tapped land after land
    until it ran out of sources or hit `WINDOW_ACTIVATION_CAP`, all of it spent
    on a payment that could never complete. `autopilot::ManaWindowStop` declines as
    soon as the mana component is covered, so the rewind happens having burned
    nothing extra. **That is the whole of CM-4's counter movement**, and it is
    strictly the better answer: no number of mana abilities can make a
    `Cost::TapSelf` payable.

    Traced with a debug build over 200 games at seed 12345: **Chainbreaker**
    once on `performance` (`{3}, {T}`, its mana ability granted by a Layer 6
    effect — the divergence needs a *granted* one there, since no pooled card
    prints both) and **Mind Stone** eleven times across eight `stress` games
    (`{1}, {T}, Sacrifice this artifact`, whose `{T}: Add {C}` is printed).
    `phase_cm_integration_test`'s CR 605.3a tests place the Forest before Mind
    Stone for exactly this reason, with a comment saying so.

    **Reachability (2026-09-08):** reachable — not wrong. Both arms reach the
    same board; only the mana wasted before the rewind differs. It is the mana
    twin of `cost-architecture.md` §3.11's Mind Stone puzzle, reached through
    a mana ability rather than through Krark-Clan Ironworks.

    **Sized:** nothing to build in the engine. An agent that wanted to avoid it
    would exclude the activation's own source from `mana_window_preference`,
    which is `RandomDecisionProvider`'s policy and its own measurement — ~15
    lines, and it would move every counter again, so it wants its own phase and
    its own A/B rather than a ride on this one.
    **Slotted:** none — a record of CM-4's one counter movement: a source
    tapped for mana before its own `{T}` rewinds; an agent-side fix wants its
    own A/B.

84. **Five free helpers in `decision/provider.rs` had no callers; three are deleted
    and two are recorded.** `auto_allocate_generic` (which also iterated a
    `HashMap` to allocate, so its first caller would have been a determinism
    leak, and which re-subtracted the pips `ask_choose_mana_types_to_pay_generic`
    already clamps — 16c/16d's bug), `queue_tap_and_cast` and
    `is_action_still_valid` (the old stateful RandomDP's pre-tap design) went
    with CM-4, since the payer is the caller each was waiting for and each
    would have been a trap for it. `default_damage_assignment` and
    `default_trample_assignment` are also callerless.

    **Reachability (2026-09-08):** unreachable for the two left — dead code,
    not wrong code. They belong to combat and a combat phase should decide
    whether a DP still wants a default damage assignment offered to it.

    **Sized:** ~~two deletions or two callers, ~20 lines either way~~ —
    **decided 2026-09-18 (A4k): two callers.** The helpers are the body of
    `backlog.md` §2.22 row 5, a `CombatDefaults<D>` decorator answering the
    two division prompts for a human under the full-control toggle, ~60 lines
    after main item 161. Before they become a body they owe one CR read: the
    trample helper's deathtouch branch treats a blocker with damage already
    marked as needing nothing, and CR 702.2c says any *nonzero* amount is
    lethal, so such a blocker still needs one.

    **And the design question the deletions answered**, recorded because it
    will be asked again when the enumeration cost is noticed: reviving
    `queue_tap_and_cast` — pre-tapping at priority so the window opens already
    covered — costs *more*, not less. `legality.rs` runs `castable_spells`
    (which previews every hand card's locked total since CM-1/CM-2) and
    `activatable_abilities` on every priority round, so three taps become three
    heavy rounds in place of three narrow mana-only sweeps. And it is wrong
    independently of cost: pre-tapping commits mana before CR 601.2f locks the
    total, so an agent that does it can never activate a mana ability *inside*
    the window — no Ironworks sacrifice mid-cast, no overpay play.
    **Slotted:** `mana-payment-solver`, a person's seat, which composes the seat's decorators:
    `backlog.md` §2.22 row 5's combat defaults, beside row 7's tap solver.

    **The helpers deleted (2026-10-14, A6m's first PR, #249), at the owner's
    brief:** they were two of the four copies of lethal damage, which is one
    function now, `combat::keywords::lethal_damage_owed`, read from CR 702.19b
    and 702.2c, and it answers the CR read above. Row 5's decorator writes its
    default division on it, passing the assignments made so far that step.

85. **Nothing bounds CR 601.2g's window against a `DecisionProvider` that
    never stops.** CM-4 removed the engine's stop (item 70) because the CR has
    none: a real Krark-Clan Ironworks loop activates as many mana abilities as
    the player likes, so any engine-side cap would be a rule Magic does not
    have. Termination is now entirely the client's, and every shipped client
    answers it — `autopilot::ManaWindowStop` declines once the component is covered,
    `RandomDecisionProvider::WINDOW_ACTIVATION_CAP` bounds the fuzz agent even
    without a stop, a human self-polices. A buggy or hostile provider has
    nothing: a filter ability (`{1}`: add one mana of any color) cycles forever
    and changes the pool every round, so even a no-progress check cannot see it.

    **Reachability (2026-09-08):** unreachable — every `DecisionProvider` in
    v1's two use cases is in-process code this repo owns. It becomes reachable
    the day a provider is a network seat, which is Phase 9's multiplayer or
    Phase 10's harness, whichever puts an untrusted party behind the trait.

    **Sized:** not an engine change, and that is the finding. The defense is a
    budget at the session layer — actions or wall-clock per player per priority
    window — because only the session layer can tell a legitimate 200-activation
    combo from a loop, and `run_mana_ability_window` cannot. Whoever adds the
    network seat owns it.
    **Slotted:** Phase 10, whose AI API or network seat first puts an untrusted
    party behind `DecisionProvider`: a per-seat action budget at the session
    layer.

### Found by RD-1 — the damage event's two subjects and its results (2026-09-08)

**Shipped:** `ReplacementDef.affected_players: PlayerSet`; `Rewrite::Amount`
with `Multiplier`, `Halve` and `PreventHalf`, and `Rounding`; `Rider` carrying
an `EventSubject` and the replaced event's amount, with
`AmountExpr::ReplacedAmount` and `Multiply`; `GameAction::LoseLife.cause`;
`EffectPrimitive::Mill`; and CR 120.3's results decomposed off the target's effective
types. Five cards registered — Furnace of Rath (pooled), Ghosts of the
Innocent, Gisela, Blade of Goldnight, Angel of Suffering, and the Loyalty Probe
fixture. Item 27 closes here; items 86 and 87 are placed.

**Why 120.3e got a type gate nobody asked for.** Reworded 2026-09-08 after
review found it too compressed to follow.

*Before*, `perform_action`'s damage arm was a two-way `match` on the target and
each arm did one thing: an object had `damage_marked += amount` written on it,
a player had `life_total -= amount`. Two branches, mutually exclusive, and the
object branch asked nothing about what kind of object it was.

*After*, it asks the target which of CR 120.3's results it has. Three
consequences, and only the first was designed:

1) **A creature planeswalker gets two results.** CR 120.3 says damage "has
   **one or more** of the following results". Damage to a permanent that is
   both marks damage (120.3e) *and* removes loyalty (120.3c). Under a two-way
   `match` that needs a special case, because the arms are alternatives; under
   a struct of independent flags it is what the code already does.
2) **A non-creature, non-planeswalker permanent takes no result at all.** This
   is the part nobody asked for. Once each result names the type it belongs to,
   the old unconditional `damage_marked` on *any* battlefield object has no
   rule behind it — CR 120.3e is written about a creature — so it was
   bookkeeping the CR does not have, invisible while the arm was shaped as
   "object or player".
3) It is unreachable from the registered pool, because
   `ObjectOrPlayerFilter::Any` offers only creatures, planeswalkers and players, and
   combat cannot attack anything else. It is pinned by a test anyway
   (`damage_to_a_noncreature_nonplaneswalker_marks_nothing`), because the
   wither, infect and toxic arms land in this same struct and will be written
   by someone reading it.

86. **CR 120.3b, 120.3d and 120.3g are absent — poison from infect and toxic,
    and wither's and infect's −1/−1 counters.** RD-1's `DamageResults` is the
    seam: each is one more flag on that struct and one more block in
    `perform_action`'s `DealDamage` arm, read off the *source's* keywords
    rather than the target's types. The poison half proposes counters on a
    **player**, which `PermanentState`'s counter map cannot hold —
    `PlayerState.poison_counters` exists as a bare `u32` and no proposal
    reaches it, so CR 122.1's chokepoint has no player-side arm.

    **Reachability (2026-10-23):** unreachable — no card in the crate has
    infect, wither or toxic, and the three keyword flags do not exist; the
    counter on a player they propose does, since RE-5.

    **Sized:** ~80 lines of code and ~100 of tests: RE-5 built the
    player-side counter this item waited on (`backlog.md` §2.16), so each
    keyword is a flag, a result and a block in `perform_action`'s
    `DealDamage` arm; `backlog.md` §2.6 names the three.
    **Slotted:** `layers-combat-and-counters` builds it (the
    card-homed triage, 2026-10-23): infect, wither and toxic as keyword flags,
    and CR 120.3b, 120.3d and 120.3g as `DamageResults` flags proposing
    `GameAction::AddCounters`, a player's through `CounterSubject::Player`,
    with a fixture per keyword.

87. **CR 120.3h is absent — a battle's defense counters — and so is CR 310.**
    Damage dealt to a battle removes that many defense counters, which is the
    fourth missing result and the only one blocked on a *card type* rather than
    on a keyword. `CardType` has no `Battle` arm and nothing in the engine
    knows CR 310 exists.

    **Reachability (2026-10-23):** unreachable — `CardType::Battle` and
    `AttackTarget::Battle` exist and nothing chooses a protector; no
    registered card is a battle.

    **Sized:** unknown until CR 310 is scoped; `backlog.md` §2.23 owns it and
    was filed 2026-09-08 because no doc owned CR 310 at all. The 120.3h result
    itself is one flag on `DamageResults` and one block, the same shape as
    120.3c; everything else about battles is the size.
    **Slotted:** `breadth-features`, after v0.5, since no Tarkir: Dragonstorm
    Commander card is a battle (`route-review`, 2026-10-29): CR 310 is a
    design, the protector a second control-like relation `ObjectFilter` has no
    leaf for, a battle attacked with its protector as the defending player (CR
    506.2, 508.5), and the 120.3h result one flag inside it (`backlog.md`
    §2.23).

### Found by the RD-1 review (2026-09-08)

Fourteen review notes on the RD-1 branch. Most were answered in place; three
changed behavior or left a standing record, and one is a doc-hygiene finding
worth more than the comments it corrects.

88. **A mill of N was N batches, and it should have been one (fixed in the
    same review).** — ✅ closed, archived.
    **Reachability (2026-09-15):** closed — fixed in the RD-1 review that
    found it (2026-09-08), pinned by `a_mill_is_one_batch_of_many_moves`; the
    verdict had said "it was unreachable …", which the board read as unstated
    until the post-RE audit. → `plans/archive/codebase-state-closed.md`.

89. **~~A comment can state a measured fact and go stale without any code
    changing.~~ — ✅ CLOSED 2026-10-09 (PR #238).** — archived.
    A record held by `engineering-practices.md#comments`, which carries the finding
    and the audit it set.
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 89".

### Found by RD-2 — CR 615.7 prevention shields, and the loop's unit (2026-09-09)

**Shipped:** `EffectPrimitive::CreateReplacement(def, Duration)`, filling its rows
from a target, a filter recipient (CR 615.11) or as authored;
`Uses::NextDamage`, `AmountRewrite::{PreventUpTo, PreventRemaining}`,
`ReplacementDef::is_prevention()`; `Rider.prevented` and
`AmountExpr::DamagePrevented`; `apply_replacements` in its group form —
decisions per `(batch, subject)`, rewrites per member — with `consume_use`
after `apply_rewrite`; `Question::AllocatePreventionAmountAmongIncomingDamageSources`, `next_damage_shares`
and `GameState::prevention_allocations`; the all-multiplier suppression.
Four cards — Mending Hands (pooled), Samite Healer, Safe Passage, Samite
Censer-Bearer. Items 25, 40, 47 and 65 are updated above; `replacement-
architecture.md` §11 items 22, 24, 29 and 30 close. Trace page:
`plans/traces/rd-2-a-decision-is-per-subject.html`.

90. **A resolution-created row keeps its targets, and no rider reads them
    yet.** `RegisteredReplacementEffect.targets` is written by
    `EffectPrimitive::CreateReplacement` because the targets are unrecoverable a
    moment later and Divine Deflection's rider — "deals that much damage to
    any target", chosen at cast — needs them beside the event's subject
    (this item is the record; the handoff that first carried it is gone).
    Threading them onto `ReplacementInstance`
    and `Rider`, and giving `ReplacementDef::then` a recipient leaf that says
    "the thing this effect targeted at resolution", is that card's PR, whose
    `AmountExpr::X` landed with MA-2.

    **The three rulings that pin the shape, carried here so they survive the
    handoff file** (Divine Deflection, verified on Scryfall 2026-09-08; the
    handoff is deleted when Phase RD lands and this item outlives it):

    > Divine Deflection's only target is the permanent or player it may deal
    > damage to. You choose that target as you cast Divine Deflection, not at
    > the time it prevents damage.

    — so a rider's `ResolutionContext` cannot be built from the event's subject
    alone: the damage goes where the *cast* pointed, while the prevented amount
    and the affected player come from the event. The damage is Divine
    Deflection's own and is not combat damage even when the prevented damage
    was, which is what makes this a rider and never a `Retarget`.

    > If Divine Deflection can't deal damage to the targeted permanent or
    > player … it will still prevent damage. It just won't deal any damage
    > itself.

    — the prevention is unconditional (CR 615.12) and the rider's own action
    drops, so the check belongs where the rider resolves and must **not** be
    `Destroy`-style loudness from `perform_action`, which would fail the batch.

    > Whether the targeted permanent or player is still a legal target is not
    > checked after Divine Deflection resolves.

    — so it is an *existence and type* check, not CR 608.2b's legality
    re-check. A rider that asked `validate_selection` would get shroud wrong.

    **Reachability (2026-10-23):** unreachable — no `then` can name a
    resolution target, and no registered rider wants one.

    **Sized:** ~80–120 — a field on the instance and the rider, one
    `EffectRecipient` arm, `resolve_rider` building a context that carries
    both, and the no-op check.
    **Slotted:** `resolution-recipients-and-amounts` builds it (the card-homed triage, 2026-10-23):
    the row's targets threaded onto `ReplacementInstance` and `Rider`, a
    `then` recipient for what the effect targeted, and the rider's
    existence-and-type check (the three rulings above), with a fixture
    prevention shield whose rider deals the prevented amount to a target
    chosen at cast. Item 106's `ToFixed` rides it.

91. ~~**`AmountRewrite::PreventUpTo` has a performer and no printed
    producer.**~~ — ✅ closed, archived.
    **Reachability (2026-09-09):** closed — both printed producers are
    registered and Guardian Seraph is pooled, so the arm is reachable from a
    measured game (145 cast / 145 resolved in 102 of 200 forced `stress`
    games).
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by RD-2 — CR
    615.7 prevention shields, and the loop's unit (2026-09-09)" item 91.

92. **A CR 615.7 count spanning subjects with two choosers is refused, not
    answered: a record.** `next_damage_shares` asserts one chooser across every
    bucket and errors otherwise. CR 615.7 states a shield on one permanent or
    player, whose player or controller chooses which damage it prevents, and
    states no count shared across subjects. Each of the 5 printed divided
    preventions announces each target's share, so `divided-among-targets`
    gives each target a shield of its own share, which has one chooser (the
    fixture is Remedy's shape). The refusal stays the answer to the shape the
    CR does not state.

    **Reachability (2026-11-03):** nothing owed — a record: every printed count
    across subjects shares a chooser, and the error names the def.
    **Slotted:** none — a record of why the refusal stands.

93. **~~A later group's doubling moves the member, not the allocation.~~ — ✅
    CLOSED 2026-10-09 (PR #238).** — archived.
    A decision RD-2 shipped and recorded: `next_damage_shares` keeps the first
    allocation (`replacement-architecture-landed.md`).
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 93".

94. **Kitsune Palliator's "each creature and each player" has no recipient.**
    `EffectRecipient::FilteredPermanents` makes Samite Censer-Bearer's
    per-creature rows; an each-player recipient does not exist, and
    CR 615.11's per-player rows would be the same arm in `CreateReplacement`
    over the player list. One customer, so it waits.

    **Reachability (2026-10-23):** unreachable —
    `EffectRecipient::EachOf(Players)` exists (item 122's) and
    `CreateReplacement` refuses it by name; Kitsune Palliator is unregistered.

    **Sized:** ~30 — an each-player `EffectRecipient` arm (or a `PlayerSet`
    beside the filter) and one more branch in the primitive.

    **Reachability (2026-09-24, TR-2a):** still unreachable.
    `EffectRecipient::EachOf(Players)` exists now (item 122's), and
    `CreateReplacement` refuses it by name. What is left is the per-player
    rows, ~15 lines, with Kitsune Palliator.
    **Slotted:** `resolution-recipients-and-amounts` builds it (the card-homed triage, 2026-10-23):
    per-player rows in `CreateReplacement` over
    `EffectRecipient::EachOf(Players)`, ~15 lines, with a fixture shield
    for "each creature and each player", a row per player as CR 615.11's are
    per creature.

95. **~~The row an `EffectPrimitive::Regenerate` makes still names the ephemeral
    ability object; a `CreateReplacement` row names the permanent.~~ — ✅
    CLOSED 2026-10-08 (PR #234, TR-3b, with item 223's row half).** —
    archived. The shield's row names the permanent whose ability made it,
    which is what CR 616.1's prompt offers.
    **Reachability (2026-10-08):** closed — PR #234.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 95".

### Found by the RD-2 review (2026-09-09)

Fourteen comments on PR #120, captured in `plans/handoffs/rd-2-review.md`,
triaged, and absorbed here — the file is deleted in the review commit, as its
contract says. Eight were answered in place (a doc comment, a rename, a
restructure); three changed the **corpus** rather than the code, which is the
half worth recording; two are deferred with a home and a size (`backlog.md`
§2.24, "Before card breadth" item 11); and one closed item 65 while proving a
claim in it false, which is item 97.

96. **~~Two atoms moved in opposite directions, and the pair is the
    finding.~~ — ✅ CLOSED 2026-10-22 (PR #272, the item 6 audit's
    close-out).** — archived.
    `BOUNDARY-DEF-615.1a-001` is covered whole: its out-of-set member, a
    trigger on damage dealt, is on a board beside Mending Hands.
    **Reachability (2026-10-22):** closed — PR #272.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 96".

97. **A stale claim written the same day it was found, and only a reader caught
    it.** — ✅ closed, archived.
    **Reachability (2026-09-09):** closed — the claim is corrected in place and
    item 65 records what it got wrong.
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by the RD-2
    review (2026-09-09)" item 97.

98. **`next_damage_shares` re-checked its own guard, and the second check read
    as a mystery.** — ✅ closed, archived.
    **Reachability (2026-09-09):** closed.
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by the RD-2
    review (2026-09-09)" item 98.

### Found by RD-3 — sources (2026-09-09)

Five items from building CR 609.7's source predicate and the eight cards that
write it. Item 91 is closed here; item 47's condition (d) is re-derived because
this PR added the fields it names.

99. **`ObjectOrPlayerFilter::DamageSource` reaches three of CR 609.7a's four source
    categories; the fourth, a face-up object in the command zone, waits for
    that zone.** `oracle::legality::damage_sources` is the one enumeration:
    a permanent, a spell on the stack (one resolving now among them), and an
    object referred to by a stack object, a waiting replacement or prevention
    effect, or a waiting delayed trigger, each existence once (TR-3c, PR
    #239, which closed the item's first half and its resolving-object gap).
    `GameState::command` is never populated, so the fourth leg has nothing to
    enumerate. `ATOM-609.7a-001` stays `COVERS-PARTIAL` on it: the atom's
    third board is an emblem.
    **Reachability (2026-10-09):** unreachable — nothing puts an object in
    the command zone.
    **Sized:** one leg in `damage_sources` once the command zone is
    populated, ~10 lines and a test.
    **Slotted:** `game-formats`, the Commander PR that fills the command zone; re-slotted
    2026-10-09, since "the Commander PR" named no route code.

100. **~~`EffectPrimitive::DealDamage` proposes one batch, and that is now a
     property.~~ — ✅ CLOSED 2026-10-09 (PR #238).** — archived.
     Done: every multi-object primitive proposes one batch with its CR cited,
     `EffectPrimitive::Untap` (RE-10) among them.
     **Reachability (2026-10-09):** closed — PR #238.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 100".

101. **`EffectRecipient::FilteredPermanents` now has two readers with the same
    semantics, and its doc said it had none.** — ✅ closed, archived.
    **Reachability (2026-09-09):** closed — two readers, both tested.
    Full entry: `plans/archive/codebase-state-closed.md`, "Found by RD-3 —
    sources (2026-09-09)" item 101.

102. **~~Item 47's condition (d) re-derived at RD-3.~~ — ✅ CLOSED 2026-10-09
     (PR #238).** — archived.
     A record held by RD-3's landed record and closed item 47.
     **Reachability (2026-10-09):** closed — PR #238.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 102".

### Found by the RD-3 review (2026-09-09)

Seven comments on PR #121. Two found a doc claim that was simply wrong — the
`combat` field's "nothing printed asks for `Some(false)`" (nine cards do) and
§3.2a's Torbran paraphrase, which named the object half of the target predicate
and dropped the player half. Both are corrected in place. Three are answered
where they were asked (`replacement-architecture.md` §11 item 34, §3.2a's
battle paragraph, `backlog.md` §2.23). The three below are the ones that become
entries — one of them replacing a claim this review proved wrong — and the list
audit is at the end.

103. **~~`object_matches_filter`'s `Err` is swallowed wherever a filter is
     asked about an object.~~ — ✅ CLOSED 2026-10-09 (PR #239, TR-3c).** —
     archived.
     Done: every site that reads a filter's `Err` as no goes through
     `targeting::matched`, which keeps the release answer and asserts in a
     debug build; a frame answers for a source the store has lost (the leaves
     that need the object read it only then).
     **Reachability (2026-10-09):** closed — PR #239.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 103".

104. **The expensive shape is a cheap *repeatable activation*, and the
     registry rows it makes are a fifth of the cost. The first version of this
     item blamed the rows; a control built at the RD-3 review says otherwise.**

     Circle of Protection: Red's `{1}` makes a `Uses::Once` row per activation.
     Forced into every `stress` deck at 200 games it is activated **12,660
     times in 129 games** — about 98 per game it reaches the battlefield,
     roughly 3 per turn of the game and ~5 per turn it is in play. The
     temptation is to read the cost as "rows accumulate and every damage event
     gathers them all", and that is not what is happening.

     **The isolating control is a card with the activation and no row:**
     "Activation Probe", `{1}: <empty effect>` — a throwaway fixture, built,
     measured and deleted, never registered on a branch that lands. Its effect
     is `Effect::Sequence(vec![])` rather than a life gain, because the first
     draft gained 1 life and stretched games from 30 to 44 turns, which is a
     confound rather than a measurement.

     All four forced the same way, 200 `stress` games at seed 12345, **on one
     throwaway build carrying the probe** — so these four rows compare to each
     other and not to the shipped table:

     | forced | Avg turns | Layer walks | Memo hits | Repl. gathers | CPU/game |
     |---|---:|---:|---:|---:|---:|
     | Dark Sphere — one activation, one row | 29.3 | 463 | 66,066 | 508 | 20.1 ms |
     | Guardian Seraph — static, no activation, no row | 29.9 | 463 | 68,802 | 528 | 20.7 ms |
     | **Activation Probe — repeatable, no row, no effect** | 30.2 | **518** | **89,850** | 540 | **26.6 ms** |
     | **Circle of Protection: Red — repeatable **and** a row each** | 31.1 | **533** | **95,351** | 564 | **28.3 ms** |

     **The attribution, and it is roughly 80/20.** Repeatable activation alone
     costs +55 walks (+12%), +21,048 memo hits (+31%) and +5.9 ms (+29%) over
     the static control. The rows on top of it cost +15 walks (+3%), +5,501
     memo hits (+6%) and +1.7 ms (+6%). The mechanism is unremarkable once
     named: an activation is a priority action, an object on the stack, and two
     more priority rounds before it resolves, and every priority round
     enumerates candidate actions — so the game does *more of everything it
     already does*. Queries rose 31% while walks rose 12%, which is the layer
     memo doing its job rather than a pathology.

     **So: no, this does not argue for coalescing the rows** (asked at review —
     run-length encoding, or one row with a count). It would target the 20%,
     and it is rules-wrong besides. Each row is its own CR 614.5 identity;
     `Uses::Once` × N is not `Uses::NextDamage(N)` (CR 615.8 is "the next
     instance regardless of amount", 615.7 counts damage points, and merging
     would change the answer); the rows almost never agree anyway, because each
     activation chooses its own CR 609.7a source; and CR 616.1 offers the
     player *instances*, so merging changes what is offered. The lever that
     would matter is on the other 80% — indexing watchers by event kind so a
     gather consults only the bucket that can match, which `replacement-
     architecture.md` §8c already budgets and no phase has needed yet.

     **Asked at review: should the fuzz harness cap repeated activations of one
     ability? No.** (1) It would make every counter a function of a policy
     knob, which is what `engineering-practices.md#cards-and-pools` keeps out of the table —
     every historical row would become incomparable. (2) The random agent is
     not biased toward the ability: `candidate_priority_actions` lists it
     **once** however many times it could be paid for, so what the numbers show
     is leftover `{1}` having nothing else to buy. The probe confirms it — an
     ability that does *nothing* is activated just as freely, so this is
     general agent behaviour and not a fact about the Circle. (3) The observed
     rate is already ~3–5 per turn, the range a 3–5 cap would impose.

     **Reachability (2026-09-09):** reachable — not wrong; a cost observation
     on `--pool stress`, and the pooled table is unaffected today.

     **Sized:** none for the harness. A per-ability activation counter in the
     report is the wanted diagnostic (~20 lines) and is what would have
     answered §9's Circle prediction without a `--dump-events` grep. The §8c
     index is its own piece of work and has no consumer yet.
     **Slotted:** Phase 10's profile-driven performance: the per-ability
     activation counter in the fuzz report, and `replacement-architecture.md`
     §8c's watcher index.

105. **~~The pool has never contained an ability that can be activated more
     than once.~~ — ✅ CLOSED 2026-10-09 (PR #238).** — archived.
     A rule held by `engineering-practices.md#cards-and-pools`: the first phase whose engine
     path is an activated ability pools one.
     **Reachability (2026-10-09):** closed — PR #238.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 105".

### Found by RD-4 — redirection and unpreventable damage (2026-09-09)

106. **`RetargetSpec::ToFixed(ObjectOrPlayerId)` is the one arm §9 designed that
     RD-4 did not build, and it is a *feature* on the triage rather than a
     fact.** §9's RD-4 section names four arms; three shipped. A "fixed"
     destination is Harm's Way's "any target" and Divine Deflection's — both
     chosen **at cast**, which is the reason it is absent rather than an
     oversight: a card file cannot author a target it has not chosen, so the
     only thing that could fill the arm is
     `RegisteredReplacementEffect.targets` threaded onto the instance, which is
     item 90's work. Building the arm now would put an unreachable variant in a
     closed algebra, which §3.2's growth contract forbids for exactly the
     reason it would be dead.

     **Reachability (2026-10-23):** unreachable — no registered card, and no
     registrable one, can author a `ToFixed`.

     **Sized:** one enum arm, one match arm in `apply_rewrite`, and the
     resolution-side fill, which is item 90's — so it is item 90 plus ~20
     lines, and it lands with the first card that needs it. Not stubbed: the
     arm does not exist, so no card can silently do nothing.
     **Slotted:** `resolution-recipients-and-amounts` builds it (the card-homed triage, 2026-10-23):
     on item 90's targets, `RetargetSpec::ToFixed` and its fill, with a
     fixture that redirects damage to a target chosen at cast, CR 614.9's
     destination re-check applying.

107. **~~CR 614.9's re-check is an existence-and-type check.~~ — ✅ CLOSED
     2026-10-09 (PR #238).** — archived.
     A decision built and recorded: `redirection_is_legal` checks both ends
     (RD-4).
     **Reachability (2026-10-09):** closed — PR #238.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 107".

108. **~~A player who has left the game keeps their permanents, and CR 800.4a
     says they should not~~ — ✅ CLOSED 2026-09-13 (RE-7).** CR 800.4a's four
     clauses run inside the `PlayerLoses` performer, where the rule puts them,
     and the four-player run's "Departed-owned permanents" row is 0.0.
     Full entry: `plans/archive/codebase-state-closed.md`, "Found by RD-4 —
     redirection and unpreventable damage (2026-09-09)" item 108.

109. **~~The `NotThisObject` fix stopped one site short of the sites that have a
     source, and the biggest one is `EffectPrimitive`'s filter recipient.~~ — ✅
     CLOSED 2026-10-23 (found fixed at the item 6 audit's card-homed triage:
     PR #239, TR-3c, and PR #250, A6m).** — archived.
     Done: a resolution's filters are asked with its effect's source
     (`matches_for_effect`, item 229), and CR 614.13's auxiliary move asks its
     filter with the source of the resolution it belongs to.
     **Reachability (2026-10-23):** closed — PRs #239 and #250.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 109".

### Found by RE's sizing (2026-09-11)

No code. Four facts about the tree the census found while counting RE's sites
(`replacement-architecture.md` §9, Phase RE, "The census"), each owed to a
named RE PR.

111. **~~Mana production is a direct write with no event.~~ — ✅ closed
     2026-09-15 (RE-9).** — archived.
     **Reachability (2026-09-15):** closed — `GameAction::ProduceMana` is the one
     event, `perform_action`'s arm the one writer, and `GameEvent::ManaAdded` is
     emitted; `--dump-events` has mana lines from here on.
     Full entry: `plans/archive/codebase-state-closed.md`, main item 111.

112. **~~`has_drawn_from_empty_library` is set and never cleared.~~ — ✅ closed
     2026-09-12 (RE-6).** The check reads every player's flag into the batch
     and clears it, beside `last_sba_check_epoch`, because CR 704.5b's window
     is the same sentence as 704.6d's — "since the last time state-based
     actions were checked". **At the check and not in the performer**, which
     the sizing left open: a replaced loss (Exquisite Archangel) and a refused
     one (Platinum Angel) both perform nothing, and a flag cleared by the
     performer would have re-proposed the same loss at every later check. The
     Archangel's ruling is the test
     (`a_replaced_empty_library_loss_is_not_proposed_again_until_the_next_draw`).
     *Original entry:* `zones.rs:135` set it, `sba.rs:130` read it, no site
     cleared it; unobservable only because the one reader ended the game.

113. **~~A player who has lost stays in the priority rotation.~~ — ✅ CLOSED
     2026-10-09 (PR #238).** — archived.
     Closed by RE-1 (the turn half) and RE-6 (the priority half, CR 800.4j).
     **Reachability (2026-10-09):** closed — PR #238.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 113".

114. **~~`Restriction::Event` has no player set.~~ — ✅ CLOSED 2026-10-09 (PR
     #238).** — archived.
     Closed by RE-3 (2026-09-12): `Restriction::Event` carries
     `affected_players: PlayerSet`.
     **Reachability (2026-10-09):** closed — PR #238.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 114".

115. **`turn_rotation` is a second cursor beside `active_player`, and
     nothing enforces that they agree.** RE-1 added it because CR 500.7
     inserts an extra turn *after* a turn, so the natural rotation has to
     resume from the player whose natural turn it was; `active_player` is
     whose turn it is *now*, and an extra turn moves one without the other.
     Any code that writes `active_player` directly and then crosses a turn
     boundary gets that player's turn twice — which three test fixtures did,
     and `test_support::set_active_player` is the answer for fixtures. **No
     production writer exists outside `begin_turn`**, which is why this is a
     recorded hazard rather than a bug.

     **Reachability (2026-09-11):** unreachable in production — `begin_turn`
     is the only production writer of `active_player` and `next_turn_taker`
     the only writer of `turn_rotation`. Reachable from any new fixture.

     **Sized:** the honest fix is to make `active_player` private behind
     `begin_turn` and `turn_rotation` private behind `next_turn_taker`, ~15
     call sites in tests; a `debug_assert` in `advance_turn` that the two
     agree is wrong, because an extra turn is exactly when they do not. Do it
     when a second production writer wants to exist, not before.
     **Slotted:** none — a record of the two-cursor hazard: `begin_turn` and
     `next_turn_taker` are the only production writers, and a second writer
     makes both private.

116. **~~Extra phases and steps — CR 500.8, 500.9, 500.10.~~ — ✅ CLOSED
     2026-10-09 (PR #238).** — archived.
     A pointer whose two targets hold the content: `backlog.md` §2.17 and
     RE-10's phase half.
     **Reachability (2026-10-09):** closed — PR #238.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 116".

117. **An untap-step skip would not reset land drops.** `process_untap_step`
     calls `reset_lands_played` where CR 502 puts the untap step's turn-based
     actions, and RE-1 made the untap step skippable: eight printed cards say
     "skip your untap step", and under one of them a player's
     `lands_played_this_turn` never returns to zero, so they play no land for
     the rest of the game. "Until your next turn" moved to `on_turn_begin` for
     exactly this reason (CR 611.2b says the turn); the land drop did not,
     because no rule calls it a turn-start action and RE-1 registered no
     untap-step skip to make it reachable.

     **Reachability (2026-10-23):** unreachable — no registered card skips the
     untap step, and `process_untap_step` still resets the land drop.

     **Sized:** one line moved into `on_turn_begin` plus the CR citation that
     justifies it, ~10 lines; the care is that CR 305.2 counts land plays per
     *turn* and no rule places the reset, so the move needs an argument rather
     than a hunch.
     **Slotted:** `layers-combat-and-counters` builds it (the
     card-homed triage, 2026-10-23): the land-drop reset moves to
     `on_turn_begin`, since CR 305.2's one land is per turn, with a fixture
     "skip your untap step" and a land played in the turn that skipped it.

118. **CR 514.3a's repeated cleanup step announces nothing.** — ✅ closed,
     archived.
     **Reachability (2026-09-15):** closed — fixed at the post-RE audit's
     close-out: `Game::run_turn`'s 514.3a loop proposes the second occurrence
     through `begin_step` ahead of the cleanup actions, so a refused one runs
     none; `state_based_actions_at_cleanup_begin_a_second_cleanup_step`
     failed against the pre-fix tree and pins it; the A/B at two and four
     seats was identical on every row. → `plans/archive/codebase-state-closed.md`.

119. **CR 103.6's "begin the game with this on the battlefield" has no
     implementation, and RE-1 made the seam explicit.** Leyline of the Void is
     registered with the clause recorded as dead text
     (`phase_rb_cards::leyline_of_the_void`), and `PermanentState`'s
     `control_since_turn = 0` is already documented as the pregame sentinel for
     it. The insertion point is now a named place: `Game::setup`, between
     CR 103.4's opening hands and `GameState::start_first_turn`. Gemstone
     Caverns' ruling gives the ordering — *"the starting player takes all such
     actions first in any order, followed by each other player in turn order.
     Then the first turn begins"* — and Gemstone Caverns is the harder shape,
     because it is conditional on not being the starting player and has a cost
     (exile a card from your hand).

     **Reachability (2026-10-23):** unreachable — no pregame step exists, and
     the registered Leyline of the Void carries its second clause only (LK's
     §13d decision 5); since LK the clause's zone question is answered.

     **Re-derived (2026-09-14, LK) — the prerequisite is in and this is now
     ordinary unbuilt work.** LK landed CR 113.6, and the hand-zone lookup this
     item was waiting for exists: an ability may state
     `Effect::FunctionsIn(ZoneSet::HAND, ..)` and `zone_function::functions_in`
     answers for it. **The clause deliberately did not ride** (§13d decision
     5): what is missing is not a zone question but CR 103.6's *moment* — a
     step between `Game::setup`'s opening hands and `start_first_turn`, a
     `DecisionProvider` question, and Gemstone Caverns' ordering ruling. An
     ability that functions and then has nothing to happen is the unapplyable
     arm `CLAUDE.md` bans, so the registered Leyline keeps its second clause
     only and that is a correct card rather than a stub.

     **Reachability (2026-09-14):** unreachable — still no pre-game step, and
     no longer blocked on 6a.

     **Sized:** ~60 lines in `Game::setup` plus a `DecisionProvider` question
     per eligible card per player. **Unblocked as of LK.** The care is the
     ordering ruling above and CR 103.6's interaction with mulligans, which are
     themselves stubbed.
     **Slotted:** `game-formats` (`route-review`, 2026-10-29): CR 103.6's step
     is designed beside CR 103.5's mulligans, in `setup-architecture.md`, which
     names both as its neighbors: a pregame step between `Game::setup`'s
     opening hands and `start_first_turn`, its `DecisionProvider` question and
     Gemstone Caverns' ordering ruling. Leyline of the Void gets its first
     clause there.

120. **~~`AbilityDef` has no named constructors.~~ — ✅ CLOSED 2026-10-09 (PR
     #238).** — archived.
     Merged into "Before card breadth" item 10, which `card-layer-cleanup` builds.
     **Reachability (2026-10-09):** closed — PR #238.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 120".

121. **~~Eon Hub's two trigger-shaped rulings have no test and cannot have one
     until item 6.~~ — ✅ CLOSED 2026-09-19 (TR-1).** — archived.
     `under_eon_hub_an_upkeep_trigger_never_triggers` and
     `under_eon_hub_an_untap_trigger_goes_on_the_stack_at_the_draw_step`
     in `tests/phase_tr1_integration_test.rs`, each carrying its `// RULING:`
     line; Verdant Force is the upkeep trigger and a fixture the untap one.
     **Reachability (2026-09-19):** closed — TR-1.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 121".

### Found by RE-2 — draw (2026-09-11)

**Shipped:** `GameAction::{DrawCards, DrawCard}` as CR 121.2a's instruction and
CR 121.1's draw, with `DrawCause` (gone since A6r, item 254), the two `EventPattern` arms,
`GameActionTemplate::DrawCards { n, player }` in both its legs, and the outer
performer's decomposition handing each inner the applied set its own CR 616.1
loop accumulated — `execute_actions_inheriting` beside `execute_actions`, and
`apply_replacements` returning the group's applied set beside the members'
decided events. `GameState::draw_cards` deleted. Four cards — Thought
Reflection (pooled), Teferi's Ageless Insight, Alms Collector, Notion Thief.
Item 29 closes; `replacement-architecture.md` §11 items 18 and 42 close and
items 50–56 open, of which 53 is the one worth reading. CR 121.6c went to
`backlog.md` §2.26 rather than to this section: nothing was scaffolded for it,
so it is a mechanic the surface cannot express and not debt. Trace page:
[`plans/traces/re-2-a-draw-carries-its-lineage.html`](traces/re-2-a-draw-carries-its-lineage.html).

122. **~~CR 121.2c's two-player draw order is unexpressible, and RE-2 shipped its
     first customer.~~ — ✅ CLOSED 2026-09-24 (TR-2a).** — archived.
     `EffectRecipient::EachOf(Players)` resolves to the seats in the game
     in APNAP order, and Alms Collector's rider draws the
     active player's card first (`triggers-architecture.md` §6.6).
     **Reachability (2026-09-24):** closed — TR-2a, `0e5f34a`.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 122".

### Was critical-path item 6 done, and what sits before `information-model-design`? — audited 2026-10-30

Critical-path item 6's close audit, A6e, the second run of
`spine-phase-audit.md`. Planned as `plans/handoffs/item-6-audit.md` (PR
#270), run between 2026-10-22 and 2026-10-30, and closed by PR #300, which
deleted it; its last text is `git show 7a2c8ae5:plans/handoffs/item-6-audit.md`.
Pointers, not prose; `spine-phase-audit.md`'s "The runs" names what the next
run adds.

**Yes, with a "not yet" list, and the list is the CR 603 row's.** What sits
before `information-model-design` is the route `route-review` set (#298),
`roadmap-v2.md`'s "From triggers to v0.5": `card-layer-cleanup`,
`pausing-at-a-decision`'s design, `modes-plus-choice-kinds`,
`linked-abilities` and `resolution-recipients-and-amounts`.

- **Discovery (#271):** a read-only workflow wrote the work-lists for passes
  1, 2, 3 and 5.
- **Pass 1, the close-out (#272):** items 297–299 filed, 53 verdicts
  re-dated, items 96, 197 and 217 fixed, `owed` clean; the TL;DR, the CR 603
  row and `triggers-architecture.md#18-the-track-in-hindsight--written-2026-10-22-at-the-item-6-audit`.
- **Pass 2, the eviction (#273):** `triggers-architecture.md` 4,736 → 3,853
  lines, to `plans/archive/triggers-architecture-landed.md`.
- **Pass 3, hygiene (#274), and the cleanup it scheduled (#283–#291, #296;
  #297 closed unmerged):** items 301–315 filed; the cleanup's plan and its
  eight themed PRs, each item's **Slotted:** line naming its PR.
- **The card-homed triage (#280):** 51 items dispositioned, 31 builds into
  the cleanup.
- **Pass 5, the docs audit, A6h (#275–#279):** every architecture doc read
  against the tree; `plans/elisions.md` (item 185).
- **Pass 5c, names for the phases ahead (#282):**
  `engineering-practices.md#naming-a-phase`.
- **Pass 4, readiness (#299, #300):** the ratchet at item 6's close, worse
  per decision than #225's tree with the reason written (item 352); floors 2
  and 3; the token board, failing floor 1 from 50 a seat (item 354); items
  352–357 filed, and 22, 352 and 356 closed by #300 (item 138 has the
  post-fix reading: 15,180 loaded, the gather 7.5% of instructions from
  17.2%); item 41's fork test over item 6's state; item 142 reconciled; k
  0.100 (`fuzz_games --observe`).
- **Pass 6, scheduling:** taken by `route-review` (#298).

### Is the trigger code ready for TR-4–TR-7? — audited 2026-10-08

Critical-path item 6's midpoint audit, A6k, the first under
`engineering-practices.md#the-spine-phase-audit`'s midpoint rule: 81 PRs after the last comment
sweep, with about eight engine PRs before item 6's close. Planned as
`plans/handoffs/triggers-midpoint-audit.md` (PR #235) and closed by PR #237,
which deleted it; its last text is that PR's parent. Pointers, not prose.

- **Hygiene (PRs #235, #236):** §2.1's third record. The wide tier and the
  second record's per-file count reproduce exactly; its tree total does not.
  596 comment lines out, a 1,729-line diff over 41 files, and the stale claims
  it corrected. One `TODO`, owned. Clippy's five allows re-counted, four
  moved; `Cargo.toml` dates them. `similar_functions.py` read 1,146
  functions, 26 near-copy pairs and 7 same-shape pairs, each engine pair
  dispositioned in item 215's dated paragraph, with the board-query greps.
- **The shape review (PR #235):** the twelve ordered lists, of which only
  `until_returns` carries no id (item 234); the facts read live at the
  window's close (item 175's dated paragraph, item 235, `triggers-architecture.md`
  §6.1's five leaves); matching outside the matcher, each kept with its reason
  but the wildcards (item 231); a decision site's state off `GameState`
  (item 233, its rule `triggers-architecture.md` §5.6 by PR #236).
- **Per-event cost:** `main` at 0.6490 M instructions per decision on the
  Commander board (`close_out.py`'s, 106 pooled cards). The dispatcher's 4.6%
  inclusive is almost all the first layer read after a batch, which a probe
  found the next reader would pay: 1,062 of 1,101 such walks read again at
  the same epoch. The sorts are item 138's lever 6, 19.8% (its dated
  paragraph).
- **Fixed (PR #237):** items 231, 232, 235 and 236. `close_out.py` against
  `main`: gameplay `IDENTICAL` on both pools at two seats and four, every
  dispatch agreed, 0.6488 M → 0.6494 M instructions per decision (+0.08%).
- **Left, each in its slot:** item 233's three fixes, with item 40's
  violators at the first fork-based harness; item 234, the TR-3b dev GUI
  PR's engine half.

### Was critical-path item 5 done, and what sits before item 6? — audited 2026-09-15

Asked by the owner the day RE-9 merged (PR #140) and critical-path item 5
closed with it: twenty-four replacement PRs had landed between 2026-08-25 and
2026-09-15, interleaved with CM-0–CM-4, LH, LI, LJ, LK, CV-1 and RS-1, and the
next spine item was a doc nobody had sized. Planned as
`plans/handoffs/post-re-audit.md` (PR #141), run as five passes on
2026-09-15, and closed by the pass that deleted the handoff — this heading is
its record, pointers not prose. The handoff's last text is `git show
341ebf9:plans/handoffs/post-re-audit.md`; the practice it became is
`spine-phase-audit.md`, which names each pass's instrument and is
where the next run, at item 6's close, starts.

**Yes, with a "not yet" list, and the list is the CR 614–616 row's.** The
close-out read "done" off five places and collected it in one; nothing it
found was a wrong pipeline, and three things it found were wrong claims —
the TL;DR's line and test counts, `replacement-architecture.md` §13's "✅
through RB", and `owed` scoped to three older phases at every RE close.

- **Pass 1, the close-out (PR #142):** the board's classifier — "reachable
  but not wrong today" had been read as wrong, RD-1's prose list counted as
  three items, three verdicts worded so the board could not read them; the
  Phase 6 `owed` triage, `backlog.md` §3.3's second block, 21 `NEW` → 0 and
  Phase 6 in `SHIPPED_PHASES`; item 118 fixed, shown to fail first, A/B
  `IDENTICAL`; `replacement-architecture.md` §8a's four kinds dispositioned,
  §11 items 3, 4 and 14, §12 re-read, §13 current, §14 written; this file's
  "Found by the post-RE audit (2026-09-15)" — item 134 — and items 59, 60,
  122 and 131 scheduled, 88 and 118 closed, 116 and 121 re-worded.
- **Pass 1b, the eviction (PR #151):** `replacement-architecture.md` 6,725 →
  3,401 lines, `plans/archive/replacement-architecture-landed.md` 4,933 →
  8,647; every heading byte-identical, every §11 item still at its own
  number.
- **Pass 2, hygiene and CI (PRs #143, #144 re-landed by #145, then
  #146–#149):** clippy counted at 114 sites and adopted at `-D warnings`
  with five lints allowed; `check_glossary.py` in CI; the toolchain floor
  measured at 1.88 (`rust-version`) with the pin kept at 1.98; `cargo fmt
  --check` costed and left to the owner; `engineering-practices.md#the-comment-sweep`'s
  two recorded applications, 17,278 → 15,806 comment lines; twelve `TODO`s
  re-owned, `backlog.md` §2.32 filed for one.
- **Pass 3, readiness (PR #153):** items 138–143 below — the target as a
  ratchet with its first reading, the retry re-prompt's stale list, the
  round-resume entry point, the serialization boundary and the payload rule,
  the panic surface with `plans/panic_surface.py`, the clone at Commander
  scale; `engineering-practices.md#the-floors`'s per-PR budget; `layers-architecture.md`
  §12's callgrind subsection and the levers ranked by it; `backlog.md`
  §2.22's ask table; item 41 promoted to a requirement and its RNG question
  decided; item 69 closed.
- **Pass 4, scheduling (PR #154):** `roadmap-v2.md` §3a's A table, the one
  path-to-triggers table, extended in proposed order by the between-phases
  rows (the `A4x` family) with what each owes the doc, and the B rows with
  their atoms; §3b explains it; `engineering-practices.md#the-spine-phase-audit`; the codebase map and the Rust notes
  homed at `roadmap-v2.md` row `rust-notes`; this heading, and the handoff deleted.

**The board at the close** (`state-of-play.md`, 2026-09-15): 193 items, three
reachable and wrong today — 59, 60 and 122, each with an owner — and none
with reachability unstated. The ratchet's first reading is item 138's table:
10,000 decisions per core-second on the 60-card `performance` board at four
seats and 7,950 at Commander scale, this machine, that day; the instruction
count that travels is `layers-architecture.md` §12's.

**What the audit changed in the rules, each where it lives:** §2.1's tighter
grep tier and its history-word block list; §3.1's 2.5-point budget and the
ratchet; §9 itself; clippy and the glossary gate in CI; `SHIPPED_PHASES`
gaining Phase 6; the board reading "not wrong today" as its own row. Nothing
changed in `CLAUDE.md`, by its own rule.

**What it left open, each with an owner and a size:** the engine items pass 3
sized — item 138's two levers and two counters, 139 with item 41's test, 140,
141's two methods, 42's summaries and window — ordered in `roadmap-v2.md`
§3b; the two after-the-passes artifacts at row `rust-notes`, neither started; the
three wrong-today items.

**Found on the PR's review (2026-09-16):** the UUID review, item 144 below —
both `Uuid` ids replaced by process-stable ones, decided by the owner, sized,
and `roadmap-v2.md` A4g's row.

**Next:** at critical-path item 6's close, per `engineering-practices.md#the-spine-phase-audit`,
its first duty the ratchet's second reading against item 138's first.

### Deferred Migrations — is the list still working? Audited 2026-09-09

Asked at the RD-3 review, on passing 100 numbered entries and having gained a
dedicated `backlog.md` since the last check. Measured rather than felt.

**What is working.** Every entry added since the 2026-09-03 triage carries a
dated `**Reachability:**` verdict and an explicit `**Sized:**`, and
`check_state_of_play.py` derives the board from them rather than from prose —
153 items, 111 of 115 open ones sized, and only **3** without a stated
reachability, all of them pre-triage. The classification is doing its job: the
two bolded rows on `state-of-play.md` ("reachable, wrong today" = 2) are the
ones a reader acts on, and they have stayed small.

**What is not.** Two things, and neither is about classification.

1) **Nothing is ever evicted.** 37 items are closed and still carry their full
   text — some at 10 KB — so roughly **a third of the section is finished
   work**, and the section is now 5,169 of `codebase-state.md`'s 5,384 lines
   (96% of the file). The value of a closed item is its *reason*, which is one
   paragraph; the rest is the record of a fix that `git log` already holds.
2) **`backlog.md` arrived and nothing moved into it.** Its §1 draws the line —
   a *mechanic the type surface cannot express* is backlog, an *implementation
   debt in code that exists* is here — and several entries here are on the
   wrong side of it by that test.

**Done in this PR, on the owner's call.** 37 verdict-closed items evicted to
`plans/archive/codebase-state-closed.md`, each leaving a three-line stub at its
own number. **85,092 bytes out, 11,500 back in stubs**; the section goes
5,382 → 4,816 lines and the file 5,597 → 5,031.

Four things are worth keeping from doing it rather than proposing it:

1) **The dated verdict is the only safe selector, and the `✅` in a heading is
   not.** "Before Layers" item 8 reads "CR 613.8 dependency … ✅ done" and the
   2026-09-03 triage lists it among the five items that were *reachable and
   wrong*; LI-2 closed it three days later, and only the verdict says so. A
   sweep driven by headings would have archived a live bug on 2026-09-04.
2) **Two closed items still carry a `**Sized:**` that reads as owed** — main
   item 5's "one function, `cast_spell`, plus wherever the deferred event is
   flushed" and "Before Triggered abilities" item 4's "~300–500 additions".
   Both are pre-closure residue, hand-checked against their verdicts before
   moving. The rule that falls out: **a closure should strike the size, not
   just add a verdict.**
3) **The ids being section-scoped is what made this cheap.** Stubs stay at
   their own numbers inside their own sections, so none of the 477 "item N"
   citations moved and step (5)'s prefix sweep is neither helped nor hurt.
4) **The line projection above was wrong** — "under 3,500 lines" assumed the
   removed items were wrapped prose, and the oldest of them are single very
   long lines. The section is 96% → 95% of the file, because the section *is*
   the file; the win is 566 lines and 73 KB of finished work a reader no longer
   scrolls past, not a change in that ratio.

The audit's own conclusion stands and is now half-acted-on: the triage works,
and the eviction exists as of today — as a step every closing PR takes, per the
section header.

### Was the critical path complete? — audited 2026-08-27

Asked by the owner after the "can't" model turned out to be a whole subsystem
nobody had scheduled. The useful form of the question is not "are we confident"
but **"what shape of thing did we miss, and does anything else have that
shape?"** Both halves are answerable.

**The signature of the miss, in three parts.** "Can't" effects have no CR
section of their own — they are CR 101.2, 613.11, 614.17, 508.1c, 509.1b,
601.3, 602.5, 115.6 and 701.19c, one or two subrules each. The planning docs
mirror CR *sections* (`layers-architecture.md` = 613, `replacement-architecture.md`
= 614–616), so a mechanic spread across nine of them has no natural home and
lands in nobody's doc. Meanwhile **the corpus knew**: `ATOM-614.17a/b/c/d`,
`ATOM-601.3-001`, `ATOM-509.1b-002` all existed. What failed was the *query* —
`specdb owed` filters to `ticket LIKE 'NEW%'`, and those atoms carry `L15` and
`T21b`, so they sat in `owed --all`'s 550 and never in the default 38.

> **The detector:** a CR section with many uncovered atoms that **no
> architecture doc mentions**, or whose atoms are tagged to a phase the plan
> does not schedule. Run it as `owed --all` grouped by rule prefix, cross-checked
> against which of `layers-`/`replacement-`/`cant-effects-`/`copy-effects-architecture.md`
> mentions that section. **Two refinements from the 2026-08-29 run:** `owed --all`
> is not enough on its own — 26 of the copy cluster's atoms carry ticket `D5` and
> the rest are tagged `Phase 9`, so the grouping has to be by *rule prefix*, never
> by ticket. And a headline Scryfall count is a hypothesis: check what it
> includes before it becomes a scoping argument.

**Run against the tree today it finds one more, and it is the same shape.**

| | "Can't" effects | **Copy effects (CR 707 + 712 + 708 + 729 + Layer 1)** |
|---|---|---|
| Spread across | 9 CR subrules | CR 707 (copying), 712 (DFC/meld), 708 (face-down), 729 (merging), 613.2 (Layer 1) |
| Owning doc | none, until 2026-08-27 | none, until **2026-08-29** — `plans/copy-effects-architecture.md` |
| Corpus atoms, uncovered | ~21 | **101**, all uncovered (707: 30, 712: 36, 729: 19, 708: 10, 613.2: 3, 710: 3) |
| Corpus's own phase tag | Phase 6 / 5-Pre | **CR 707: 23 atoms tagged "Phase 6"** — i.e. the corpus files copy effects *with replacement effects*, and RC–RE does not schedule them |
| A shipped enum already waiting for it | `ReplacementClass::SelfReplacement` | **`ReplacementClass::CopyOnEnter` and `BackFaceUp`** — two of RB's five buckets, with no producer |
| On `CLAUDE.md`'s critical path | no (now item 5b) | no — **now item 5c**, the copy phases |
| Card population | 1,857 printed + keywords | **517 double-faced** (396 transform + 100 modal + 21 meld), 752 cards printing "copy", 304 face-down producers, 34 mutate |

**Three cells of the original table were wrong, and they are corrected above.**
Recorded rather than silently edited, because the detector's *method* is the
thing this section is arguing for and its failure modes are worth knowing.

1) **"706"** is Rolling a Die in `tmnt.txt`. The intended section is **708,
   Face-Down Spells and Permanents** — CR 613.2b's Layer 1b, 10 uncovered atoms.
2) **"2,890 double-faced cards"** is `is:dfc`, and **2,243 of those are
   `layout:art_series`** — art cards with a signature on the back, not playable
   Magic and with no copiable values to model. With `double_faced_token` (80) and
   `reversible_card` (71) also removed, the rules-relevant population is **517**.
   The conclusion survives; the scoping argument does not survive a 5.6×
   overstatement, which is the difference between "schedule it" and "schedule it
   first". `copy-census.py --decompose` prints the breakdown.
3) **CR 729, Merging with Permanents, was missing** and CR 613.2a names it in the
   same breath as CR 707: layer 1a is "copy effects (see rule 707) *and changes
   … determined by merging an object with a permanent (see rule 729)*". 19
   uncovered atoms; 34 mutate cards. **In v1 and scheduled** — phase `merging-and-meld`, with a
   back-stop before Phase 8 card breadth, because a multi-component permanent is
   a *fact*: every phase built meanwhile writes code against the
   single-component assumption.

**A headline Scryfall count is a hypothesis, not a measurement.** That is the
one lesson to carry to the next detector run: `is:dfc` answers a question about
card *faces*, not about rules the engine must implement, and nothing in the
number says so.

`Layer1Copy` is documented in `engine/layers/types.rs` as "still a stub: the
variant exists, nothing produces an effect in it", and CR 616.1c's bucket ships
in `ReplacementClass` for the same reason CR 614.15's does. **This is not a
finding that anything is broken** — it is a finding that a system with **1,628
cards** behind it had no doc and no critical-path slot, exactly as "can't" did
on 2026-08-26. (752 printing a copy clause, 901 carrying a face or state that is
one, overlapping by 25 — measured, not summed by hand.)

**✅ Closed 2026-08-29 by `plans/copy-effects-architecture.md`** (`CLAUDE.md`
item 5c). The seam question is answered by CR 613.2c rather than chosen: copiable
values are the *output* of layer 1, so CR 707 owns the payload and Layer 1a owns
its application, and the payload is a snapshot (CR 707.2b/2c) stored in one
`EffectModification::CopyFrom` row. Three consequences worth carrying here:

- **RC-4 cannot produce a `CopyOnEnter`** and should not try — it keeps CR
  616.1b (Layer 2 is shipped) and gives 616.1c up to phase CV-2. That makes RC-4
  smaller, not later, and it is why the doc landed before RC-4 rather than after.
- **Copy work is *not* blocked on critical-path item 7**, provided a copy row
  stores values rather than an `ObjectId`. A reference-carrying row would be
  dependent under CR 613.8a(b) *and* would break `layers-architecture.md` §5.2's
  strictly-descending termination argument, since two permanents copying each
  other is a legal board.
- **`register_static_effects` has the same hole `gather`'s gate has** (item 16
  below), found while writing the doc.

**Why late discovery has been cheap so far, and what would make it expensive.**
Both misses are **features** on this file's own fact/feature triage, not facts.
Nothing had to be unbuilt: RB's `is_blocked` was correct-but-narrow and the
restriction model extends it. The expensive kind is a missing *fact*, and the
evidence that those have had deliberate attention is Sigarda — "spells and
abilities your opponents control can't cause you to sacrifice permanents" needs
to know **who caused an event**, and it costs one `Option<SourceFilter>` field
only because Phase RA threaded provenance through `ActionContext` first. Had it
not, that one card would have been a re-thread through every system built since.
**Keep auditing for facts; let features be found late.**

**What this does not claim.** The corpus is ~1,760 atoms and the critical path is
seven items; the plan will always be coarser than the rules, and a third
`can't`-shaped gap is likely rather than unlikely. The claim is narrower and
checkable: the detector above is cheap, it has found two, and running it at the
start of each phase is a better instrument than confidence.

**Update 2026-08-31 — it has now found six, and the method has its own
document.** Asked whether the critical path covers everything in the CR, a run
of the detector turned up three in one sitting: **cost modification** (~903
cards; `replacement-architecture.md` §9 already called it homeless and "not
small", and `apply_cost_modifications` is a passthrough stub with a test
asserting so), **casting from a zone other than hand** (~764 cards;
`check_cast_legality` hard-codes `Zone::Hand`; **CR 607 linked abilities was
bundled in here and is a separate mechanic** — no CR 601 atom concerns a non-hand
zone, see `backlog.md` §2.2/§2.3), and **voting** (CR
701.38 — zero atoms in a 1,753-atom corpus, though ~~never examined~~ DEFERRED
in session 7A since 2026-04-07; zero *atoms* is the half that was true).

`plans/cr-coverage-audit.md` owns the method. **It changed on 2026-08-31, and
the reason belongs here, because this section is where the detector lives.**
The first plan swept the frozen CR for *dark* rules — ones nobody had examined
— and came back with **zero facts** across 199 families. Measured afterward,
five of the six gaps carry 20+ atoms each: they were examined in 2026-04 and
then **orphaned**, so a darkness filter removes them before the sweep starts.
Only voting was dark.

**Darkness is not ownership**, and the corpus fails at both, in opposite
directions — `audit --dark` catches voting and misses the other five;
`orphaned` catches the five and misses voting, which has no atom to orphan.
Neither query is the instrument. What all six *do* share is that **a type or a
function could not express what the CR requires**, which is this section's own
fact/feature triage — and facts live in types, not in rules. The audit is now a
**type-surface** sweep: for each fact-bearing type, what can the CR require
here that this type cannot represent? It found one fact, Deferred Migrations
item 30 (cost-payment provenance), and it is calibrated against the six above
before it is trusted.

The lesson the failed pass paid for applies to this section's own tooling: **a
number nobody can reproduce by hand is a number nobody has checked.** `audit`
had been counting *unread* verdicts as unexamined rules for as long as it
existed, because `parse_rule_mentions` read one of the three shapes the corpus
writes a verdict in.

### Fuzz-pool coverage — audited 2026-08-26

**The pool is thin exactly where the engine is thin, and card selection cannot
outrun that.** Audited before Phase RB, because RA-3 wrote SBA-batch code whose
branches the harness never reaches. 55 registered cards; every one targets
`TargetCount::Exactly(1)`.

State-based actions and paths with **zero** `fuzz_games` coverage, each with its
actual blocker — none of them is a card-selection problem:

| Never exercised | Blocked by |
|---|---|
| 704.5m/n Aura SBAs; 608.3c Aura ETB attach | `engine/put_on_stack.rs` never reads `enchant_filter` (0 references). A cast Aura reaches `resolve_popped` with no targets and the Aura branch errors. **Registering an Aura today would produce fuzz errors**, not coverage. Sibling of item 8 |
| 704.5d token cease-to-exist | `EffectPrimitive::CreateTokens` is a stub |
| 704.5q counter annihilation | `EffectPrimitive::AddCounters` / `RemoveCounters` are stubs |
| 704.5p Equipment detach | ✅ LH-2 (2026-09-06) — 15 per 200 stress games |
| 704.5i planeswalker zero loyalty | loyalty abilities need the special-action path, and CR 120.3c (damage → loyalty) is unimplemented, so a planeswalker can never die |
| Mass removal; multi-member `Destroy` batches | `EffectRecipient::FilteredPermanents` is read only by `register_static_effects` — it is a *static-ability* recipient. At resolution `ctx.targets` is empty, so `EffectPrimitive::Destroy` over a filter destroys nothing. Wrath of God cannot be written. The CR 608.2f batch added 2026-08-26 is correct and reachable only from a multi-target spell, of which the pool has none |

**One gap was card-fixable and was closed: indestructible.** `FlagKeyword::Indestructible`
is read in two places — SBA 704.5g and `EffectPrimitive::Destroy` — and no card in any
card file carried it, so neither branch was ever taken. **Darksteel Myr** ({3}
Artifact Creature — Myr, 0/1, Indestructible) is registered as of 2026-08-26 and
the SBA branch now fires ~15,000 times per 50-game run. Chosen over other
indestructible creatures for three reasons: RB item 4 *moves* that check to the
CR 614.17 "can't" path and coverage before a move is worth more than after;
Humility strips the keyword, so the pool now carries a Layer 6 effect that
changes an SBA outcome on every run; and it is the registry's second artifact,
which gives March of the Machines a second subject.

**Baseline moved once, deliberately, before RB** (`--games 50 --seed 12345`):
P0 28 (56.0%) / P1 22 (44.0%), spells 20.8, lands 17.9, combat 11.4, creatures
died 5.6, damage events 24.4, total damage 53.6, life changes 18.0. Creature
deaths fell (6.2 → 5.6) and combats rose (9.7 → 11.4), which is what an
unkillable 0/1 blocker does.

**The rule this establishes:** when a mechanic has no fuzz coverage, name the
blocker before reaching for a card. If the blocker is a stubbed primitive or a
missing subsystem, adding a card buys errors rather than coverage.

**Superseded in part 2026-08-29 (RB review, theme G3): there are now two pools.**
The audit above was run against one pool that had to be both the panic hunter and
the A/B baseline, which is why Kalitas was written and left out of the registry —
"it would move the baseline". That is an argument for splitting, not for keeping
cards out. `cards/registry.rs` now builds `default_registry()` (every registered
card, `fuzz_games --pool stress`) and `performance_pool()` (`PERFORMANCE_POOL`,
the default, and what every baseline in this file was measured on — *frozen*
until 2026-09-01, and since then growing one card per new engine path). The paragraph above stays exactly true of the performance pool. Kalitas is
registered into the stress pool only; 50 stress games at seed 12345 give P0 30 /
P1 20, turns 26.8, spells 19.5, lands 17.2, combat 10.7, creatures died 5.2,
damage events 25.0, total damage 54.2, life changes 17.7, zero panics and 202
Zombie tokens. Rules: `plans/engineering-practices.md#cards-and-pools`; both baselines:
`plans/fuzz-record.md`.

### Fuzz-pool coverage — re-audited 2026-09-01

**Two of the six paths the audit above calls unreachable had already closed, and
nobody had re-measured.** That audit is prose, and prose does not expire loudly:
it was written when `EffectPrimitive::CreateTokens` was a stub and before combat could
produce a batch. The instrument this time is 200 stress games at seed 12345 with
`--dump-events`, counting each path's own event signature in the log, so every
row below is a number someone else can reproduce.

| SBA / path | Signature counted in the dump | Occurrences | Blocker today |
|---|---|---|---|
| 704.5d token cease-to-exist | `TokenCeasedToExist` | **43**, across 23 of 200 games | **none** — RB's Kalitas closed it |
| multi-member `Destroy` batch | ≥2 `[DestroyedBySba]` between two `StateBasedActionPerformed` | **155 batches**, largest 6 members | **none** — ordinary combat produces them |
| 704.5q counter annihilation | `CountersAnnihilated` | **0** → **10** | **none** — a real card gap, closed below |
| 704.5m/n Aura | `[AuraSba]` | **0** | *two* items deep — see below |
| 704.5p Equipment detach | `EquipmentDetached` on an Equipment subject | **0** → **15** (LH-2, 2026-09-06: 7 Bonesplitter, 8 Cobbled Wings) | **none** — Equip landed; Mirrorform copying a non-creature onto the equipped creature fires it. Count the subject: 5 more lines that sitting were the CR 704.5n catch-all on Mirrorform'd Holy Strengths |
| 704.5i planeswalker death | `[ZeroLoyalty]` | **0** | loyalty abilities have no `AbilityType`, and CR 120.3c is unimplemented |

**The two closed rows are the finding, not the two cards.** The old audit's
entry for multi-member `Destroy` was written about *mass removal from a spell* —
Wrath of God, still unwritable, `EffectRecipient::FilteredPermanents` still a
static-ability recipient. But the CR 608.2f batch it worried about is reached
155 times per 200 games from the **SBA sweep**, because two creatures trading in
combat is one `execute_actions` call with two `GameAction::Destroy` members. A
gap named by its cause outlived the cause.

**CR 704.5q closed with one card.** The rule is defined over one permanent
holding two counter kinds, and `chainbreaker` (RC-2, colorless, in every deck)
was already the -1/-1 half; nothing anywhere produced a +1/+1 counter.
`cards/phase_sba_cards.rs::battlegrowth` — `{G}` Instant, "Put a +1/+1 counter
on target creature", the only one of Scryfall's 72 cards with that clause whose
oracle text is *just* that sentence — is the other half. It is also the first
thing in the crate to propose a `GameAction::AddCounters`: Chainbreaker's
counters arrive through `EnterMods` and `GameState::add_counters`, a direct
write inside the entry performer, so `perform_action`'s arm and `gather`'s
`EventSubject::Object` leg for it had no production reach at all. `CountersChanged`
goes **0 → 82** per 200 games with it, which is what says the arm is live rather
than merely correct. New engine path, so it takes the deliberate
`PERFORMANCE_POOL` addition §3 asks for.

**The Aura row is the one worth reading, because item 8 is only half of it.**
Item 8 (CR 608.3b) is real and still owed, and this pass sized it: three
functions compute a spell's recipient from its effect and *none* of them can see
an Aura's `enchant_filter` — `oracle/mana_helpers.rs::spell_recipient` (the
CR 601.2c castability pre-check), the inline block in `engine/put_on_stack.rs`
(CR 601.2c target selection), and `engine/stack.rs::extract_recipient` (the
CR 608.2b fizzle). They are three copies of the same fourteen lines, so the fix
is one shared helper that takes the object rather than a fourth copy.

**But fixing it still would not make an Aura registerable, which is the new
finding.** No `ObjectSet` can name the permanent an Aura is attached to:
`static_object_set` has exactly two productive arms, `FilteredPermanents` →
`Filter` and `NoneNamed` → `ThisObjectOnly`, and `register_static_effects` runs
inside `place_on_battlefield` — *before* `resolve_taken` attaches the Aura, so
even `Fixed` has nothing to capture. `Duration::WhileEnchanted` exists and has
no consumer. Every faithful Aura's text is about its host, so the Aura half
needs a layers change on top of item 8 and is a phase, not a card drop. Auras
were left out of this PR on that basis, and the phase is now written up and scheduled: **Phase LH**, `layers-architecture.md` §13a, before critical-path item 7. **The `ObjectSet` half is small** -- one arm in `effect_applies_to`, resolved during the walk exactly as `ByController` is, so registration running before the attach is not the problem it first looked like. The cost is CR 613.7e instead; see "Before card breadth" item 4.

**`attach_aura_on_etb` (`engine/resolve.rs`) is dead code**, found the same way:
zero production callers, reached only by its own three unit tests. It implements
CR 303.4g's *choose a host on entry*, which is the right shape for an Aura put
onto the battlefield without being cast — a path no card can take yet. Left in
place rather than deleted, and recorded here so the next reader does not mistake
it for the live path (`engine/stack.rs`'s Aura branch is). **Deleted with LH-1
(2026-09-04):** it was the second attach writer, which is what item 8 is about,
and whatever first returns an Aura to the battlefield brings CR 303.4f/g back
with its consumer.

**Also registered: `adaptive_shimmerer`.** Its own doc comment said "this one
grows the stress pool" and `registry.rs` never registered it, so the claim was
false from the day RC-2 landed — the same silent gap as an unregistered card,
one level down. Registering it makes the doc true and adds a colorless 0/0 that
lives only on its counters, which is the sharpest board CR 704.5f has.

**Gate, both pools, 2026-09-01:** 200 stress games at seed 12345 `--threads 1` —
0 errors, 0 panics, 0 turn-limit hits. Determinism re-checked three runs at one
seed on both pools, byte-identical outside `=== Timing ===`. Fixtures re-recorded
in `plans/fuzz-record.md`; **both columns moved, because both pools gained
Battlegrowth**, so nothing in that table is comparable across this commit.

**The Aura row closed 2026-09-04 (LH-1, `layers-architecture.md` §13a).** Same
instrument, same 200 stress games at seed 12345: `[AuraSba]` **0 → 23**, and
60 under `--require "Holy Strength"`. Both blockers the row named are gone —
`ObjectSet::Host` reaches the host, and `targeting::spell_recipient`
reads the enchant ability — but only one of the two paths they blocked is
*reached*: CR 704.5m/n fires because hosts die in combat, while the CR 608.3b
fizzle, covered by `tests/phase_lh_integration_test.rs`, went **0** in the same
200 games with and without `--require`. The random agent never answers an Aura
by killing its target; the closest it came was three Counterspells. That is a
statement about the agent, recorded here so the next reader does not count the
fizzle as fuzz-covered. The Equipment row closed with LH-2 (2026-09-06): 15 per 200 stress games on Equipment subjects (7 Bonesplitter, 8 Cobbled Wings), beside 5 catch-all detaches of Mirrorform'd Holy Strengths; the two Equipment re-equip 269 and 322 times in the same 200 games.

### Phasing (CR 702.26) — sized 2026-08-26, not started

Recorded because it reads as a large unknown and is not one. **CR 110.5 settles
the shape:** "A permanent's status is its physical state. There are four status
categories, each of which has two possible values: tapped/untapped,
flipped/unflipped, face up/face down, and **phased in/phased out**."

`PermanentState` already carries all four — `tapped`, `flipped`, `face_down`,
`phased_out`. The state is modelled; the behavior is not. Three consequences
worth having written down before someone re-derives them anxiously:

- **Phasing is not a zone change.** CR 110.5d: only permanents have status, and a
  phased-out permanent is still on the battlefield. So the whole RA event spine
  is untouched — no zone-change record, no LKI frame, no batch. CR 603.10b gives
  phase-out triggers their own look-back, which is the same shape as 603.10a's.
- **"Treated as though it doesn't exist" is an enumeration boundary**, and this
  engine has exactly one: the battlefield table's walk, in id order, which
  `CLAUDE.md` already makes a hard invariant for determinism. That is the
  same boundary `replacement-architecture.md` §5a draws for the look-ahead frame
  — visible to applicability, invisible to enumeration — so the two want the same
  predicate, not two.
- **The turn-based action is CR 502.1**, phasing in and out *before* untapping,
  which `process_untap_step` already owns and which RA-3 already batched.

Size: 20 rules under 702.26; 13 cards with the phasing keyword, 47 touching it at
all. One status field (exists), one predicate at two enumeration functions, one
turn-based action, and the CR 603.10b look-back. It is a Phase 8-class mechanic
by card count and a small one by shape, and it does not interact with the
replacement pipeline beyond the boundary §5a already needs.

### Before Layers (CR 613) — now DURING Layers

The layer system's designated single-point change site is `oracle/characteristics.rs`. Status as of 2026-08-19, after Phases LA–LD:

1. **Pre-layer P/T shim — ✅ done.** — archived.
    **Reachability (2026-09-03):** closed.
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 1.

2. **Direct `CardData` reads — ✅ done (2026-08-19).** — archived.
    **Reachability (2026-09-03):** closed — 2026-08-19.
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 2.

3. **~~Cost modification pipeline stub — ❌ still a passthrough.~~ ✅ CM-1
    (2026-09-07, `plans/cost-architecture.md`).** — archived.
    **Reachability (2026-09-07):** closed — CM-1. …
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 3.

4. **Mana-pool persistence stub — ❌ still stubbed.** `engine/turns.rs`'s `on_phase_end` and `on_step_end` still pass `BlanketPersistenceSet::none()`; since 2026-09-15 the comment there points here rather than at the archived `T12c`. The registry it needs now exists.

   **Reachability (2026-09-03):** unreachable — `BlanketPersistenceSet::none()`
   in `on_phase_end` and `on_step_end`; no registered card grants mana persistence.

   **Sized:** read the persistence set off the continuous-effects
   registry (a `ManaPersistence` row kind) at the two sites, ~40–60 lines, with
   T12c.
   **Slotted:** `mana-kept-and-lost` (the owner, at #323's review,
   2026-11-13; a route row since #293's review, 2026-10-25, as a filed gap
   with printed customers). **Yurlok of Scorch Thrash rides with it** (the
   owner, at #316's review, 2026-11-07): "A player losing unspent mana causes
   that player to lose that much life", as life lost at the moment the mana
   is (its 2020-11-10 ruling: no stack, one loss however many Yurloks). The
   only printed card that says it (Scryfall, `o:"losing unspent mana"`).
   **Designed and decided 2026-11-13**:
   `mana-architecture.md#decision-5-mana-kept-past-a-steps-end-and-mana-lost`.
   Losing mana becomes a proposal, and mana an effect keeps is not proposed.
   The sizing above was a kept set read at a direct write, which holds 7 of
   the 19 printed cards that keep mana by a static ability or an effect, or
   replace, follow or cause its loss. The design counts 12 cards by
   `o:"lose unspent"`, where 31 was carried, and 67 by clause, 50 of them
   mana kept by its own text. Main item 403's second half is this same build.

5. **Timestamps — ✅ live.** — archived.
    **Reachability (2026-09-03):** closed — timestamps are live; the 613.8 half
    is item 8 below.
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 5.

6. **Direct `card_data.abilities` reads — ✅ done (2026-08-20, Phase LD Part
    B).** — archived.
    **Reachability (2026-09-03):** closed — 2026-08-20.
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 6.

7. **Static-ability effect existence — ✅ strip half done (2026-08-21); grant half open.**

   `register_static_effects` still runs once at ETB off printed abilities, and still cannot use the layer system there (it runs inside the entry performer, `place_on_battlefield` then and `perform_entry` since RH-1, before the object's own effect is registered). That turned out not to be the thing to fix. **Registry membership is not effect existence.** The CR resolves existence *inside the layer walk* — `compute_characteristics` gathers the effects that apply at each layer and does not gather one whose generating ability is gone. Each effect applies at most once and the pending set only shrinks, so it terminates structurally; there is no fixpoint and nothing to cap.

   - **Stripped ability — fixed.** `ContinuousEffect.origin` (`EffectOrigin::StaticAbility { ability }` vs `Resolution`) makes existence askable, and `compute.rs::static_ability_still_exists` re-asks it at every layer against the source's frame *as of the end of the previous layer*. Blood Moon stripping a land now retires the effect that land registered at ETB. Gated on `RegistryScopeSummary::any_ability_changing` so it costs nothing on boards where no registered effect can change an ability set — `fuzz_games` at 200 games / seed 12345, measured back to back against `main` on the same machine: 27.59 → 28.62 ms/game, inside the documented ±3% run-to-run band. (Measure it that way — readings drift several ms across sessions, enough to invent a regression that isn't there.)
   - **Granted ability — ✅ half done (2026-08-23, Layer 6 phase); filter half open.** `GrantAbility(Box<AbilityDef>)` exists, and when a *resolution* grants a static-bodied ability, `resolve::register_granted_static_effects` registers the effects that ability generates then and there. Their `origin` is `StaticAbility { ability: <granted id> }`, so existence needs nothing new: the CR 604.2 check already re-asks at every layer whether the grantee still has the ability, and retires the derived effect when a later Layer 6 strip takes it away (`test_stripping_a_granted_ability_retires_the_effect_it_generated`).

     Eager registration works because a resolution's affected set is locked to its targets (CR 613.7b), so the grantee set is known at grant time. **What stays open is the case where it is not:** a *static* ability that grants a static ability over a filter — "enchanted creature has 'creatures you control get +1/+1'" — has a grantee set that changes with the board. That still needs the original plan here: the gather step in `apply_effects` unions the registry with effects derived from each permanent's frame-as-of-previous-layer, same loop, same frame cache, same CR 613.6 started-applying set.

   **Reachability (2026-10-23):** unreachable (the grant-over-a-filter half;
   the strip half and the resolution-grant half are closed) — no registered
   static ability grants a static-bodied ability over a filter: the registered
   `GrantAbility`s are a mana ability's and, since TR-7, a self-granted
   persist.

   **Sized:** the gather step unions the registry with rows derived
   from each permanent's frame-as-of-previous-layer, same loop and frame cache,
   ~150–250 lines in `apply_effects`, plus CR 613.7a's timestamp for a grantee
   set that moves with the board; lands with the first such card — an
   Aura-granted static after LH, or an Archetype-class lord.
   **Slotted:** `text-changing-effects`, the other design in the layer walk
   (`route-review`, 2026-10-29): the gather that unions the registry with rows
   derived from each frame, and CR 613.7a's timestamp for a grantee set that
   moves with the board, are a design inside the layer walk, and
   `engineering-practices.md#gaps-a-phase-finds` (2026-10-20) puts a design on
   the route, not in a card's registration. Rune of Might is a printed customer
   (`plans/references/card-census/README.md`'s authoring check). Item 7g, merged here,
   is the same per-pass derivation.

7a. **Frame cache is live.** — ✅ closed, archived.
    **Reachability (2026-09-03):** closed — and the cross-call half is
    critical-path item 7a, PR #92.
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 7a.

7b. **CR 613.7a clause 2 — ✅ implemented (2026-08-23).** — archived.
    **Reachability (2026-09-06):** closed — LI-1, for the layer 6 case. …
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 7b.

7c. **CR 613.6 "existence persists once started" — implemented, untested.** — ✅
    closed, archived.
    **Reachability (2026-09-06):** closed — LI-2, tested. …
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 7c.

7d. **`ContinuousEffect { id: 0 }` as "unassigned" — ✅ done (2026-10-31, `card-instruction-words`).** —
    archived.
    **Reachability (2026-10-31):** closed — 2026-10-31.
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 7d.

7f. **Conditional static abilities — ✅ done (2026-09-06, LI-3).** `Effect::Conditional` lowers to its inner atom's rows, registered unconditionally, and the condition stays on the ability where CR 604.2's existence check already looks: `board::static_ability_still_exists` evaluates it against the pass's *live* board at the row's layer, so a condition reading types sees layer 4 applied. No field on `ContinuousEffect` and no second registry (`layers-architecture.md` §13b decision 5). `engine/layers/condition.rs` is the evaluator; `Condition` gained one leaf, `HostMatches(ObjectFilter)`, for "as long as enchanted permanent is …". **Kird Ape** is the consumer and is in `PERFORMANCE_POOL`. The historical note below is the reason the answer had to be an existence check rather than a gate, and it is kept.

    **Dog Umbra, the worked example this item carried, is still two systems away** — "As long as another player controls enchanted creature, it can't attack or block. Otherwise, this Aura has umbra armor." The condition and the `Host` recipient both exist now (this item and LH-1); what is left is `Effect::Restriction` under a conditional, which lowers to no rows on purpose (CR 101.2 reads the effective ability list instead, so the *condition* has to be read there rather than here — `cant-cast-play-or-activate`'s), and umbra armor, a replacement effect. (Umbra armor is CR 702.89a; 702.89b renamed the older "totem armor" wording in Oracle, so use umbra armor.)

    **What the arm does *not* do, and why that is the right reading.** The condition is not consulted at registration: a card whose condition is false as it enters still registers its rows, and they apply to nothing until it becomes true. Consulting it at ETB would need a re-registration hook on every board change a condition can read, which is the reconciliation `CLAUDE.md` warns about — existence is decided in the layer walk or it is decided in an oscillating loop outside it.

    Historical note, because it cost a round trip: an `EffectModification::can_change_abilities()` gate briefly skipped the CR 604.2 existence check when nothing in the registry could change an ability set. It was worth 5-8x, and it was **removed** — it was valid only while no static ability is conditional, and it would have failed globally rather than arm by arm once they are. A rules engine has nothing to trade for a silently wrong answer. **The expiry fired on 2026-09-06**, when this item closed and Kird Ape entered the pool. The gate's premise was "if no registered modification can *change an ability set*, no ability can have gone away, so skip the check". Existence now has a second conjunct — the condition holds — whose truth is a function of the board (which permanents are where, who controls what), not of what the registry writes. Kird Ape alone on a battlefield registers nothing that touches abilities, so the gate would fire, the check would be skipped, and the Ape would keep +1/+2 with no Forest in play: a wrong answer on a pooled card, silently. **A repaired gate is possible and is not worth having** — add "and no registered row's generating ability is `Effect::Conditional`" and the premise holds again, computable at registration time. It would simply never fire on the boards that matter, since `PERFORMANCE_POOL` now contains a conditional card; and it would still be a shortcut whose validity is a property of the card pool, which is what §12's item 3 rules out on principle rather than on measurement. The measurements are `layers-architecture.md` **§12** (a whole section, not an item — the 2026-08-21 table, whose third column is the walk with the gate removed, 5.2x at N=10 rising to 8.0x at N=80), and the answer-preserving alternatives are that section's "The ordering that follows" list, whose item 3 is this shortcut's own post-mortem.

    **Built as sized**, and the size was right: ~340 lines for the evaluator
    with its tests, ~90 in the existence check and the channel table, ~25 in the
    lowering. The attachment-host `ObjectSet` LH brought is what
    `HostMatches` reads through.
7e. **Derivation silently drops non-`Fixed` amounts — ✅ done (2026-08-22).** —
    archived.
    **Reachability (2026-09-03):** closed — 2026-08-22.
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 7e.

7g. **~~A static ability that grants a static ability registers no continuous
    effect.~~ — ✅ CLOSED 2026-10-09 (PR #238).** — archived.
    Merged into "Before Layers" item 7, whose open half is the same change.
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "'Before Layers' item 7g".

7h. **Two epoch bumps the 7a memo is owed (recorded 2026-09-03).** — ✅ closed,
    archived.
    **Reachability (2026-09-05):** closed — LH-2. …
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 7h.

8. **CR 613.8 dependency — two known-wrong cases, both Blood Moon — ✅ done
    (2026-09-06, LI-1 + LI-2).** — archived.
    **Reachability (2026-09-06):** closed — LI-2. …
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 8.

12. **The card → registry lowering is loud — ✅ done (2026-08-23).** — archived.
    **Reachability (2026-09-03):** closed — 2026-08-23. …
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 12.

9. **Abilities granted to cards outside the battlefield — ✅ done (the
    zone-reaching half 2026-09-14, LJ, `layers-architecture.md` §13c; the
    CR 613.7d half 2026-09-14, LK, §13d).** — archived.
    **Reachability (2026-09-14):** closed — both halves. LK put CR 613.7's
    timestamp on `GameObject`, so an object has one in every zone it enters
    (613.7d) and `static_effect_timestamp` reads it there; Wonder is the card
    that needed it and is registered and pooled. **Nothing of this item stays
    owed.** What LK *added* rather than closed is `PermanentState::timestamp`
    as a measured copy for the ordered sweeps — #328 deleted it with the
    sweeps' sort (item 77), and §13d decision 2 has the +16.5% that put it back.
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 9.

10. **The `Layer` enum is missing a sublayer split — doc/code drift.** (The CDA half of this item is ✅ done, 2026-08-22; see below.)

    **Layer 1a / 1b — and this entry had the two backwards until 2026-08-29.** `tmnt.txt` says **613.2a Layer 1a: Copiable effects** (copy effects, CR 707, and merging, CR 729) and **613.2b Layer 1b: Face-down**, i.e. copy *then* face-down. The enum has a single `Layer1Copy`. Not reachable today — nothing produces a layer 1 effect. `LAYER_ORDER` in `engine/layers/compute.rs` mirrors the enum, so splitting it later just lengthens that array; the frame-cache ceiling is an index into it, computed at runtime.

    **Both remaining sites corrected 2026-09-02 (CV-1): `compute.rs`'s `LAYER_ORDER` doc and `layers-architecture.md` §7 with its `Layer` code block.** `Layer1Copy` still collapses the two, and now has a producer in 1a; `face-down-and-morph` splits it, and `layers::copy::END_OF_LAYER_1` is the one integer the split moves — pinned by a `debug_assert` that fires the moment `LAYER_ORDER[1]` stops being `Layer2Control`. The three sites had shared one wrong derivation: *"a Clone copying a face-down creature copies the 2/2 colorless characteristics, not the printed card (CR 707.2)"* is a **correct conclusion from a wrong premise**. The 2/2 does not come from face-down applying first; it is CR 708.2's own "Any listed characteristics are the copiable values of that object's characteristics", with CR 708.10 covering the copy-of-a-face-down case directly. Where it bites is exactly one integer: `copy-effects-architecture.md` §4.6 captures copiable values at the end of layer 1, and a reader who believes 1b is copy takes the ceiling one sublayer too early — a bug that appears only on boards with a face-down creature being copied.

    **~~Keywords are abilities, and we model some of them as markers.~~ ✅ resolved (2026-08-23, Layer 6 phase).** The old entry framed this as "`EffectPrimitive::GrantKeyword(Equip)` would set a flag and grant no ability", which understated it. CR 702 has 189 keyword abilities and they do not want one representation. The axis is **does the engine branch on the keyword, or execute it**, crossed with whether it takes a parameter: ① branch/no-param is a flag (flying, trample, vigilance); ② branch/param is a set of *values* (protection from [quality], [type]walk); ③ execute/no-param is a plain `AbilityDef` (storm, prowess, **devoid** — already modelled this way in `phase_le_cards`); ④ execute/param is an `AbilityDef` with args (equip [cost], ward [cost], cycling [cost]).

    `KeywordAbility` was renamed **`FlagKeyword`** and narrowed to quadrant ① — 16 variants, every one consumed by combat, SBA, casting or damage. `Enchant`, `Equip`, `Landwalk`, `Protection` and `Ward` were removed; none had a single construction anywhere in the crate, and there was no exhaustive `match` over the type, so it cost nothing. The full quadrant map lives in the type's doc comment, which is where the next person will need it.

    Why it mattered *here* rather than at Phase 8: the printed case is the common one. `equip {3}` on every Sword and `equip {1}` on Skullclamp can't put the cost in a fieldless variant, and CR 702.6d lets a permanent hold several equip abilities, which a `HashSet` of one variant structurally cannot express. Enchant was worse than unmodelled — it duplicated `CardData::enchant_filter`, which already works and is what the Aura targeting path reads. And leaving `Protection` in place would have made `GrantKeyword(Protection)` look like the way to write "target creature gains protection from the color of your choice" — common Magic, and inexpressible.

    Where the removed five go when their mechanics land: Equip → `AbilityType::Activated` with its cost; Protection and Landwalk → quadrant-② frame fields (`protections: HashSet<Quality>`, `landwalk`); Ward → `AbilityType::Triggered`, so it waits on CR 603; Enchant → nothing to build.

    **Residue, all small and all recorded rather than built:** quadrant ② has no frame representation (build it with the first card that needs one); naming an ability by its keyword wants a separate complete-CR-702 `KeywordName` enum, a different type doing a different job, wanted by UI display and keyword-matters cards; and `FlagKeyword::Hexproof` is CR 702.11's fieldless base form, while "hexproof from [quality]" (702.11d) is quadrant ② and unmodelled.

    **~~Keyword counters carry no timestamp.~~ ✅ fixed (2026-08-23), in the same PR that introduced it.** CR 122.1b keyword counters are layer 6 effects and CR 613.7c timestamps every counter, so they have to interleave with the layer's registry rows rather than follow them — Humility with a later timestamp than a flying counter really does strip that flying.

    `PermanentState::counters` is now `HashMap<CounterKind, CounterStack>`, carrying a count and a timestamp. CR 613.7c's second sentence — "each counter of that kind receives a new timestamp identical to that of the new counter" — is what makes one timestamp *per kind* exact rather than a simplification, and it is applied on every add. `GameState::add_counters(id, kind, n)` is the entry point; `PermanentState::add_counters` still takes an explicit timestamp because it cannot allocate one.

    The sizing that made this look expensive was wrong and worth recording as a lesson: "17 `add_counters` call sites" counted 16 tests as if they were cost. There was **one** production caller (planeswalker loyalty at ETB) and **one** direct `.counters` reader outside `battlefield.rs`. Count production call sites, not grep hits.

    Layer 7c still applies its +1/+1 and -1/-1 counters after the registry slice rather than merging. That is now justified rather than approximated: every layer 7c effect is an addition, so the layer is order-independent. If a non-commutative 7c effect ever exists, it needs the same merge layer 6 has.

    **CDAs — ✅ done (2026-08-22),** and not the way §6 designed. `Layer::Layer7aCdaPT` is in the enum and in `LAYER_ORDER` (now 10 entries). Tarmogoyf and Culling Drone (Devoid) are in `cards/phase_le_cards.rs`.

    §6 planned `ContinuousEffect.is_cda` plus CDA-first partitioning of each layer's registry slice. **The registry holds no CDAs at all.** CR 604.3a(3) — a CDA "does not directly affect the characteristics of any other objects" — is a criterion, not an observation, so every CDA applies to exactly the object that has it. There is nothing for an `ObjectSet` to select. `engine/layers/cda.rs` applies them off the object's own effective ability list at Layers 4, 5 and 7a, ahead of that layer's registry slice, and `ContinuousEffectRegistry::add` asserts nothing registers into 7a. CR 613.3's ordering, CR 604.2's existence check, and CR 613.8a(c)'s first clause all fall out of that rather than being built.

    **This unblocked item 9 rather than depending on it.** The old claim here — "CR 604.3 makes CDAs function in all zones, which ties it to item 9 as well" — was wrong. Item 9 is about *filter-based* effects reaching other zones; a CDA has no filter, and `compute_characteristics` reads `game.objects`, so a Tarmogoyf in a graveyard has a power and toughness with none of item 9's work. `get_effective_power`/`get_effective_toughness` dropped their battlefield gate accordingly.

    **Provenance (CR 604.3a(2)) is not on the flag.** `AbilityDef.is_characteristic_defining` carries only the four criteria that are properties of the ability's text. Whether the ability was *printed on the object it affects* depends on how it got there, and the same `AbilityDef` can arrive by several routes — so it is maintained by whoever writes the ability onto the object. Copy (Layer 1) and text-changing (Layer 3) effects hand the def over whole, which is exactly what 604.3a(2) wants. **A future Layer 6 `GrantAbility` must clear the flag on the def it grants:** a granted ability is never a CDA however its text reads. That is the one debt this design leaves, and it belongs to the Layer 6 phase.

    Still open: **CDA↔CDA dependency** (613.8a(c)'s second clause) — see item 8.

    **Reachability (2026-09-03):** unreachable (the residuals) — `Layer1Copy` is
    still one variant and nothing produces a face-down permanent; quadrant ②
    keywords have no frame representation and no registered card; "hexproof
    from" is unmodelled.

    **Sized:** the 1a/1b split is `face-down-and-morph`'s, ~30 lines
    (`END_OF_LAYER_1` moves and its `debug_assert` fires until it does);
    quadrant ② with its first card.
    **Slotted:** `face-down-and-morph`, which splits `Layer1Copy` into 1a and 1b (CR 613.2a–b);
    quadrant ② keywords and "hexproof from" arrive with their first cards.

11. **Filter `PlayerRef` resolution — ✅ done (2026-08-23), ahead of Layer 2.**
    — archived.
    **Reachability (2026-09-03):** closed — 2026-08-23. …
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 11.

13. **Layer 2 — control-changing effects (CR 613.1b) — ✅ done (2026-08-23);
    the residual ✅ CLOSED 2026-10-25 (PR #293, `durations-and-control`).** —
    archived.
    `EffectPrimitive::GainControl { to, duration }` names who gains control; "an
    opponent" an instruction does not target is chosen as it applies, through
    `player_the_instruction_names`, asked only above two players
    (`Question::ChooseOpponent`; CR 608.2d, the Akroan Horse ruling).
    **Reachability (2026-10-25):** closed — PR #293.
    Full entry: `plans/archive/codebase-state-closed.md`, ""Before Layers" item 13".

14. **The targeting-side `ObjectFilter` could not resolve a `PlayerRef` — ✅
    done (2026-08-23).** — archived.
    **Reachability (2026-09-03):** closed — 2026-08-23.
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 14.

15. **The corpus named a card that does not exist.** — ✅ closed, archived.
    **Reachability (2026-09-03):** closed — a record; the corpus was corrected.
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Layers (CR
    613) — now DURING Layers" item 15.

16. **One `EffectGroup` per static ability, so one locked set and one
    CR 613.8 application — a static whose atoms have different recipients
    would share them.** `Board::started` (CR 613.6) and `board::Kind::Effect`
    (CR 613.8's unit of ordering, LI-2) both key on
    `EffectGroup::StaticAbility(source, ability, clause)`, so an ability
    authored as one `Sequence` over two filters — "creatures you control get
    +1/+1 and creatures you don't control get -1/-1" as one `AbilityDef` — is
    one effect, one bundle and one locked set, and its second atom would apply
    to the first's set. The CR reads such text as two effects. The clause
    joined the key with item 359 (2026-11-01), which split a member under its
    own "as long as" into an effect of its own; two members under one clause
    still share it.

    **Reachability (2026-10-23):** unreachable — no registered static ability
    has atoms with different recipients (item 184's read of all 215,
    2026-10-22); Humility, March of the Machines and Opalescence each have one
    recipient across their atoms. Authoring the shape as two `AbilityDef`s
    gives the CR's answer today, and the loud lowering (item 12) does not
    catch this one because both atoms lower fine.

    **Sized:** `RowClause` gains a recipient's place, or a field beside it
    (~30 lines: `ContinuousEffect::group` and the lowering, which every
    route already reads its clause from), or the lowering splits a
    multi-recipient `Sequence` into one group per recipient; with the first
    card that needs it.
    **Slotted:** `layers-combat-and-counters` builds it (the
    card-homed triage, 2026-10-23): beside item 184,
    `EffectGroup::StaticAbility` keyed by the atom too, so one static ability
    over two recipient sets is two effects with two locked sets (CR 613.6),
    with a fixture "creatures you control get +1/+1 and creatures you don't
    control get −1/−1" written as one ability.

### ~~Test-support duplication — cross-cutting~~ ✅ done (2026-08-22)

**`tests/common/` could not reach unit tests, and the helpers had forked.** This was
structural, not laziness: integration tests link the crate as an external dependency, so
they cannot see `#[cfg(test)]` items, and unit tests inside `src/` cannot see
`tests/common/`. Nothing shared could live in either place.

Fixed with `pub mod test_support` in the library (`src/test_support/`), behind a
`test-support` cargo feature the crate enables for itself via a dev-dependency on itself.
`cargo test` and `cargo build --all-targets` turn it on; a plain `cargo build`/`--release`
does not build dev-dependencies at all, so the module is excluded from release artifacts —
verified by grepping the release rlib. Cargo resolves the self-dependency to a *single*
compilation of the crate, so it costs no extra build time. `tests/common/mod.rs` is
deleted; its callers import from `mtgsim::test_support`.

**The count was worse than this entry recorded.** It named three copies of
`registered`/`make_effect` and warned about a fourth. There were eighteen: `layers::compute`'s
test module alone carried 15 inline `ContinuousEffect` literals of exactly that shape,
because each test wrote the struct out rather than reaching for a helper it could not see.
The same held for card factories — the Forest builder appeared four times, Lightning Bolt
twice, Pacifism twice, `set_attacking` three times.

**Four things are deliberately NOT unified. Each looks like leftover duplication and will
invite a "cleanup" that quietly changes what a test runs against:**

- `put_on_battlefield` (routes through `place_on_battlefield`, so ETB counters and
  static-effect registration fire) vs `place_bare` (inserts a `PermanentState` directly,
  firing neither). The combat tests need the second; collapsing them would put rows in the
  continuous-effects registry those tests do not expect.
- `put_on_battlefield` backdates entry to turn 0 (not summoning-sick) vs
  `put_on_battlefield_this_turn`, which does not. `GameState::new` starts at `turn_number:
  1`, so `layers::cda`'s two-argument version really was the second one, not a shorter
  spelling of the first.
- `continuous_effect_on` (`ObjectSet::Fixed(vec![id])`) vs the `ThisObjectOnly` row
  `state::continuous_effects`' tests build inline (its one caller; the helper
  `registered_source_only` was folded in, #342). These agree in `effect_applies_to` when
  the source is the only member, so they are interchangeable *today* — but they are
  different variants, and those tests were written against `ThisObjectOnly`.
- `setup_game_with_creature` in `engine/actions.rs` vs `engine/resolve.rs` — same name,
  different bodies (the first uses `place_on_battlefield`, the second inserts with
  timestamp 0 / turn 1).

Likewise `combat/validation.rs::place_creature_with_keywords` keeps its own body despite
the shared name: it takes keywords before P/T and builds a creature with no color and no
mana cost. Where a local signature differed from the shared one, the local name survives as
a one-line wrapper, so no test body changed anywhere in the migration.

The argument for doing this before the next phase was right, and the CDA merge demonstrated
it mid-refactor: `AbilityDef` gained `is_characteristic_defining` and broke the same inline
Lightning Bolt literal in two files at once.

### Before card breadth (Phase 8)

**Standing constraint until the CR 613.8 cluster lands (2026-08-24): author no
dependency-ordering-sensitive cards.** Ordering inside a layer is timestamp-only, and
item 8 lists the two known-wrong boards. Under the new v1 this is a real limit on the
ledger rather than a formality — Phase 8 is where a Commander-viable pool arrives, and
that pool is dense in interacting statics, which is why 613.8 is back-stopped to land
first.

1. **CR 208.3 — a noncreature permanent has no P/T.** "A noncreature permanent has no power or toughness, even if it's a card with a power and toughness printed on it (such as a Vehicle)." `get_effective_power`/`get_effective_toughness` return the printed numbers for an unanimated Vehicle. Pre-existing and unreachable today — no Vehicle is implemented — but visible now that those accessors are no longer gated on the battlefield (CDA phase, 2026-08-22). Fix belongs with the first Vehicle: gate on `chars.types.contains(Creature)` for battlefield objects only, since CR 208.3's *other* half deliberately keeps P/T on a card outside the battlefield.

   **Reachability (2026-10-23):** unreachable — no Vehicle is registered, and
   no registered effect removes the creature type from a permanent with
   printed P/T (no registered card removes a card type, item 206's read).

   **Sized:** a battlefield-only type gate in
   `get_effective_power`/`get_effective_toughness`, ~10 lines plus a test, with
   the first Vehicle.
   **Slotted:** `layers-combat-and-counters` builds it (the
card-homed triage, 2026-10-23): a battlefield-only creature-type gate in
`get_effective_power`/`get_effective_toughness` (CR 208.3; off the battlefield
a card keeps its printed P/T), with a fixture creature that loses the creature
type.

2. **~~"Any player may activate this ability" is unmodeled (CR 602.1a).~~ — ✅
   CLOSED 2026-10-09 (PR #238).** — archived.
   Graduated 2026-10-05 to `permission-architecture.md` §3, which permission's builds build.
   **Reachability (2026-10-09):** closed — PR #238.
   Full entry: `plans/archive/codebase-state-closed.md`, "'Before card breadth' item 2".

3. **Named counters have no representation — `CounterKind` is a closed enum.** CR 122.1 lets a counter be named anything, and "counters with the same name or description are interchangeable" makes the *name* the identity. Most named counters have no rules meaning at all: the card counts its own counters and nothing in the engine cares what they are called.

   **Breadth, measured 2026-08-23:** a ~1000-card Scryfall sample of `o:/counters? on/` yields **115 distinct counter-name words** — charge, time, oil, quest, age, storage, lore, doom, plan, flood, bounty, egg, energy, scream, page, delay, gold, fuse, mire, ice, verse, luck, ki, collection, spore, slumber, book, burden, filibuster, and on. One sample, not the whole set. A variant per name is not viable.

   **The split is the same one `FlagKeyword` uses.** CR 122 enumerates every counter the rules branch on, and it is a short closed list: 122.1a +X/+Y, 122.1b keyword, 122.1c shield, 122.1d stun, 122.1e loyalty, 122.1f poison, 122.1g defense, 122.1h finality, 122.1i rad, plus 122.3's +1/+1 ÷ -1/-1 annihilation. Those stay variants because engine code is keyed on them. Everything else is a name and a count.

   **`CounterKind::Charge` is already on the wrong side of that line** — no CR entry, the single most common vanilla counter in Magic, a variant only because one card needed it. It moves with this work.

   **Shape:** `CounterKind::Named(...)` carrying a `&'static str`. The constraint is that `CounterKind` is `Copy` and a `HashMap` key with five by-value signatures, so `String` and `Arc<str>` are both out — they would ripple through all of them. `&'static str` is correct permanently: every card is a `CardDataBuilder` call compiled into the binary, there is no serde, no file I/O and no deserialization anywhere in `src/`, and Scryfall is a research tool for contributors, never a runtime dependency.

   The one open question is whether to wrap it in a `CounterName` newtype with `const` values per name. The argument for it is typo discipline, not future-proofing: with 100+ hand-authored names spread across `src/cards/*.rs`, `"charge"` misspelled once silently creates a second, unrelated counter kind that no test would catch. Decide when the first named counter lands.

   Nothing is lost to a catchall: CR 122.4 ("can't have more than N counters of a certain kind") and CR 122.7 ("when the Nth [kind] counter is put on") are both generic over *kind* and never need to know what a counter means.

   **Build it with the first card that needs a named counter, not before** — there is no consumer today, `CounterKind::keyword_granted()` already returns `None` for anything unrecognized, and a representation with nothing to test against is what item 9 warns about.

   **And CR 122.1a's other kinds (2026-10-22, the item 6 audit's pass 3).** A +X/+Y counter other than +1/+1 and -1/-1 (+2/+2, +1/+0, +0/+1) is a variant on the rules side of the split above, and two catch-alls drop one silently today: the Layer 7c arm in `engine/layers/board.rs`, whose `TODO` points here, and `add_counter_kind` in `engine/replacement/pipeline.rs`, which says what a counter feeds. A new kind gets its arm in both.

   **Reachability (2026-10-23):** unreachable — no registered card puts a
   +X/+Y counter other than +1/+1 or −1/−1. The named counters answer right:
   `Charge`, which no card uses, and since TR-5b `Growth` (Simic Ascendancy)
   are variants, which is the drift this item records.

   **Sized:** `CounterKind::Named(&'static str)` and moving
   `Charge` across the line, ~80 lines, with the first card that needs a named
   counter.
   **Slotted:** `layers-combat-and-counters` builds it (the
card-homed triage, 2026-10-23): `CounterKind::Named` with `Charge` and
`Growth` moved across the line, and CR 122.1a's other +X/+Y kinds given their
arms at the two catch-alls above, with a fixture that puts a named counter and
one that puts a +1/+0 counter. The newtype question is decided there.

4. **~~CR 613.7e and 613.7m: timestamps on attachment, and received at once.~~ — ✅ CLOSED
   2026-11-06 (`orders-the-cr-hands-a-player`).** — archived. 613.7e landed at LH-2; 613.7m
   deals a batch's stamps in APNAP order, each player's in the order of their choice where
   a timestamp is read (`engine::simultaneous_timestamps`).
   **Reachability (2026-11-06):** closed — `orders-the-cr-hands-a-player`.
   Full entry: `plans/archive/codebase-state-closed.md`, "'Before card breadth' item 4".

5. **Layer 7c is not order-independent in Magic, and 19 cards say so (recorded 2026-08-24).** `compute.rs` applies ±1/±1 counters after the 7c registry slice without a timestamp merge. That is correct while every 7c modification is an addition — but CR 701.10a makes "double [a creature's] power" a 7c continuous effect whose addend depends on what already applied, so two doublings, or a doubling and a pump, are order-dependent by timestamp. Scryfall: **19 cards** match the doubling shape (Bulk Up, Epic Fight, Exponential Growth, Unnatural Growth…), before looser wordings. Inexpressible today — `AmountExpr` has no affected-power leaf — so nothing is wrong now. The first doubling card needs that leaf **and** the timestamp merge Layer 6's keyword counters already use. The comment at the code site was corrected 2026-08-24; it used to claim order-independence as a property of the layer.

   **Reachability (2026-10-23):** unreachable — `AmountExpr` has no leaf
   reading the affected creature's power, and none of the 19 doubling cards is
   registered.

   **Sized:** the leaf plus a 7c timestamp merge in the shape Layer
   6's keyword counters use, ~100–150 lines, with the first doubling card.
   **Slotted:** `layers-combat-and-counters` builds it (the
card-homed triage, 2026-10-23): the affected-power leaf and a 7c timestamp
merge in the shape Layer 6's keyword counters use (CR 701.10a's doubling is a
7c effect whose addend reads what applied before it), with a fixture doubling
beside a pump, in both timestamp orders.

6. **Multi-attacker block damage is a silent stub.** `engine/combat/resolution.rs`'s multi-block arm: a blocker blocking 2+ attackers assigns *all* its damage to the first living attacker — no `DecisionProvider` choice, no error, CR 510.1d ignored (the comment there has pointed here since 2026-09-15). Unreachable (nothing in the pool grants "can block an additional creature"), and the plumbing to fix it already exists: `GameState.blocker_damage_divisions` is populated from `choose_blocker_damage_division`. Reachable with the first "blocks an additional creature" card. This is the silent-wrong-*choice* cousin of the silent-inertness class the loud-lowering work covered.

   **Reachability (2026-10-23):** unreachable — nothing registered populates
   `blocking_limits`, so `max_blocks_for` answers 1 outside a unit test.

   **Sized:** ~150–250 lines of code and ~100 of tests, with the first "can
   block an additional creature" card (re-read 2026-11-04): no
   `choose_blocker_damage_division` exists and nothing writes
   `blocker_damage_divisions`, so the prompt and its writer are new, and that
   arm then reads them instead of the first living attacker. A staged
   Two-Headed Dragon block puts all 4 on the first attacker unasked.
   `lethal_damage_owed` also counts only earlier creatures,
   so a first trampler putting 0 on a blocker it shares with a second putting
   4 is refused, which CR 510.1e's check of the total allows.
   **Slotted:** `layers-combat-and-counters` builds it (the
card-homed triage, 2026-10-23): the multi-block arm reads
`blocker_damage_divisions` (CR 510.1d), and the same board tells CR 509.3a's
once per blocker from 509.3b's once per creature blocked, with a fixture "can
block an additional creature" static. Its check, in debug builds: a blocker's
damage is divided only among the attackers it blocks.
   **Widened by TR-5c (2026-10-18):** the same board is the first that tells
   CR 509.3a's "whenever this creature blocks", once per blocking creature,
   from 509.3b's "blocks a creature", once per creature it blocks. TR-5c's
   tests stage no creature blocking two, since nothing lets one, so that
   PR tests both readings on it (Brave the Sands, Hundred-Handed One).

7. **~~Hexproof and shroud are unenforced in spell targeting.~~ — ✅ CLOSED
   2026-10-09 (PR #238).** — archived.
   Merged into main item 15, which `cant-be-targeted` takes with menace and intimidate.
   **Reachability (2026-10-09):** closed — PR #238.
   Full entry: `plans/archive/codebase-state-closed.md`, "'Before card breadth' item 7".

8. **~~A token created in exile instead logs `from: Battlefield` — RC-4b's cheap token answer, item 52.~~ ✅ CLOSED 2026-09-13 (RE-4).** The line Dour Port-Mage and Aang would have read no longer exists: a token exiled instead is `TokenCreated { Exile }` with no zone change, asserted absent in `phase_re4_integration_test`. → `plans/archive/codebase-state-closed.md`, main item 52.

   **Reachability (2026-09-13):** closed — RE-4.

9. **~~`can_pay_costs` checks each `Cost::Mana` against the whole pool.~~ — ✅
   CLOSED 2026-10-09 (PR #238).** — archived.
   Done: `determine_total_cost` merges every `Cost::Mana` into one mana
   component before the check and the payment.
   **Reachability (2026-10-09):** closed — PR #238.
   Full entry: `plans/archive/codebase-state-closed.md`, "'Before card breadth' item 9".

10. **~~Card files have no shared helper module, so every phase re-writes the
    same `AbilityDef` literal.~~ — ✅ CLOSED 2026-11-01 (PRs #301–#305,
    `card-layer-cleanup`).** — archived. Every ability is a word in
    `cards/authoring/abilities.rs` and every instruction a verb on a
    recipient (#301, #302); every printing sits in its first printing's set
    file, every fixture in `cards::fixtures` and the named token in
    `cards::tokens`, and each deck is a decklist (#303); the creature types
    and the fixtures' names are settled (#304); and the tests' scripted
    answers name what they chose (#305, main item 209).
    **Reachability (2026-11-01):** closed — PR #305.
    Full entry: `plans/archive/codebase-state-closed.md`, "'Before card breadth' item 10".

### Before card breadth (Phase 8) — added by the RD-2 review (2026-09-09)

11. **~~The codebase has enough invented vocabulary to need a glossary, and
    nothing defines the words in one place~~ — ✅ CLOSED 2026-09-11 (the
    glossary pass).** — archived.
    **Reachability (2026-09-11):** closed — `plans/glossary.md` and
    `plans/check_glossary.py`, PR #123.
    Full entry: `plans/archive/codebase-state-closed.md`, "Before card breadth
    (Phase 8) — added by the RD-2 review" item 11.

### Before Triggered abilities (CR 603)

The dispatcher landed with TR-1 (2026-09-19): detection in `engine::triggers::dispatch`, placement in `place_pending_triggers` behind `perform_sba_and_triggers`. What is left here is what the later TR phases carry:

1. **~~Trigger dispatcher stub.~~ — ✅ CLOSED 2026-09-19 (TR-1).** — archived.
   The stub is `place_pending_triggers`, drained inside `perform_sba_and_triggers` in APNAP order over the seat list with CR 603.3b's two tiers; detection is `engine::triggers::dispatch`, at the close of the outermost batch and at an unbatched emission.
   **Reachability (2026-09-19):** closed — TR-1.
   Full entry: `plans/archive/codebase-state-closed.md`, "Before Triggered
   abilities (CR 603)" item 1.

2. **~~Event shape audit.~~ — ✅ CLOSED 2026-09-18 (A6 step 1, the trigger
   survey).** — archived. Run as `plans/references/trigger-survey.md`, with
   `plans/references/trigger-survey.py` regenerating every count until TR-6's
   close deleted it: each event
   CR 603.1b–603.12a names against the corpus and the printed population, and
   the printed distribution against the performed event that would carry it.
   The three bullets held — per-permanent granularity with the batch as the
   one-or-more boundary, post-action timing with CR 603.2g's prevented events
   never reaching the stream, and context — except where a performer drops a
   field the proposal had, which is item 10's shape; the nine gaps are items
   10–18 below, and sixteen corner cases are kept as the doc's questions.
   **Reachability (2026-09-18):** closed — A6 step 1, the survey.
   Full entry: `plans/archive/codebase-state-closed.md`, "Before Triggered
   abilities (CR 603)" item 2.

4. **~~The entry hop: Containment Priest's substitute leaves a permanent's
    worth of zone changes in the log for a card the CR says never entered~~ — ✅
    CLOSED 2026-09-02 (RC-4b).** — archived.
    **Reachability (2026-09-03):** closed — RC-4b, PR #87 (6541d0b).
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Triggered
    abilities (CR 603)" item 4.

5. **~~Tier 2 of the trace plan — a `TraceSink` on `GameState`, owed before the
   dispatcher~~ — ✅ CLOSED 2026-09-18 (A4c, PR #170).** — archived. Built as
   `mtgsim/src/state/trace.rs`: five emit points behind one branch each, a
   handle whose `Clone` is the fork marker, JSON lines with no `serde`, and
   `plans/trace_spine.py` rendering a spine and never a page's argument. The
   dispatcher's own emit point is item 9 below.
   **Reachability (2026-09-18):** closed — A4c, PR #170.
   Full entry: `plans/archive/codebase-state-closed.md`, "Before Triggered
   abilities (CR 603)" item 5.

3. **~~LKI formalization.~~ — ✅ CLOSED 2026-09-19 (TR-1).** — archived.
   The reader is `engine::triggers::binding` — `bound_object`, `bound_player` and `bound_amount` over the record through the matched arm's projections, CR 603.6's "unable to be found" and CR 400.7 as one epoch comparison. The frame's *status* half is TR-4's `LastKnownInformation`; the two `sba.rs` probes were existence checks, not frames, and stay.
   **Reachability (2026-09-19):** closed — TR-1.
   Full entry: `plans/archive/codebase-state-closed.md`, "Before Triggered
   abilities (CR 603)" item 3.

6. **~~CR 603.6c's *phased-in* qualifier has no implementation, and the matcher will need it.~~ — ✅ CLOSED 2026-10-23 (PR #284, `history-and-frame-records`).** — archived.
   `zone_change_looks_back_at` frames no phased-out permanent (CR 702.26b), and the
   matcher's `LeftTheGame` arm reads only a framed departure, so a
   phased-out permanent leaving with its owner triggers nothing.
   **Reachability (2026-10-23):** closed — PR #284.
   Full entry: `plans/archive/codebase-state-closed.md`, "'Before Triggered abilities' item 6".

8. **~~"Whenever you create one or more tokens" has one key.~~ — ✅ CLOSED
   2026-10-09 (PR #238).** — archived.
   A record held by `triggers-architecture.md` §3.3's `TokenCreated` row (CR
   111.13).
   **Reachability (2026-10-09):** closed — PR #238.
   Full entry: `plans/archive/codebase-state-closed.md`, "'Before Triggered abilities' item 8".

7. **~~CR 800.4d's second sentence has no site until the dispatcher exists.~~ — ✅ CLOSED 2026-09-19 (TR-1).** — archived.
   One `in_game` read at the head of `place_pending_triggers`, with a `pending` trace record per refusal. The four-player fixture is a Blood Artist whose controller loses in the state-based check that kills another creature — its frame sees the death, the trigger queues under the departed player, placement refuses it (`a_trigger_a_departed_player_would_control_is_not_put_on_the_stack`); ATOM-800.4d-001 is `COVERS` there. Astral Slide's delayed shape is TR-3's.
   **Reachability (2026-09-19):** closed — TR-1.
   Full entry: `plans/archive/codebase-state-closed.md`, "Before Triggered
   abilities (CR 603)" item 7.

9. **~~The dispatcher is the trace sink's sixth emit point, and it does not
   exist yet (A4c, 2026-09-18).~~ — ✅ CLOSED 2026-09-19 (TR-1).** — archived.
   `trace_records::trigger` per matcher decision — the record, the identity with its instance, the zone, matched or the predicate that refused it, and whether it resolved as a mana ability — and `trace_records::pending` per placement or refusal, with the targets; `plans/traces/viewer.html` renders both kinds.
   **Reachability (2026-09-19):** closed — TR-1.
   Full entry: `plans/archive/codebase-state-closed.md`, "Before Triggered
   abilities (CR 603)" item 9.

10. **~~Three performers drop a proposal field the record needs (the trigger
    survey, 2026-09-18).~~ — ✅ CLOSED 2026-09-19 (TR-1).** — archived.
   `StepBegin.player`, `PhaseBegin.player`, `DamageDealt.is_combat` and `LifeChanged.cause: Option<LifeLossCause>` (`None` for a gain) off the three performers, every literal site patched, and the engine arm read `IDENTICAL` on every counter as the item predicted (`fuzz-record.md`, TR-1).
   **Reachability (2026-09-19):** closed — TR-1.
   Full entry: `plans/archive/codebase-state-closed.md`, "Before Triggered
   abilities (CR 603)" item 10.

11. **~~`AttackersDeclared` carries no defender.~~ — ✅ CLOSED 2026-10-18 (PR #261, TR-5c).** — archived.
    The attackers half shipped in TR-5e; the blockers half is one
    `BlockersDeclared` per declaration step, written when nobody blocks, with
    the unblocked attackers (CR 509.1h, 509.3g).
    **Reachability (2026-10-18):** closed — PR #261.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 11".

12. **~~No event announces a target being chosen.~~ — ✅ CLOSED 2026-10-18 (PR #261, TR-5c).** — archived.
    `TriggerEvent::BecomesTarget` reads #231's `Targeted`, one window per
    spell or ability, with valiant's first time each turn off the turn's
    targeting rows.
    **Reachability (2026-10-18):** closed — PR #261.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 12".

13. **~~No event announces a control change.~~ — ✅ CLOSED 2026-10-15 (PR #254, TR-4d).** — archived.
    A sweep announces each change (`announce_control_changes`), looking
    back off the frame it kept (CR 603.10d).
    **Reachability (2026-10-15):** closed — PR #254.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 13, a change of control".

14. **~~The LKI frame carries characteristics and no status.~~ — ✅ CLOSED
    2026-10-14 (PR #251, TR-4a).** — archived.
    `Lki` is one body behind one `Arc`: the existence, its frame, its owner,
    its cost decisions and, as a permanent, its tapped status, counters and
    attachments both ways (`triggers-architecture.md` §3.11).
    **Reachability (2026-10-14):** closed — PR #251.
    Full entry: `plans/archive/codebase-state-closed.md`, "'Before Triggered abilities' item 14".

15. **~~The frame is captured only for a battlefield departure (the trigger
    survey, 2026-09-18).~~ — ✅ CLOSED 2026-10-15 (PR #253, TR-4c).** — archived.
    A move in any of CR 603.10a's three classes carries its frame
    (`zone_change_looks_back`): a card leaving a graveyard and a visible
    object put into a hand or library. Leaving the game counts only from the
    battlefield (CR 603.6c; Erebos's Titan's third ruling).
    **Reachability (2026-10-15):** closed — PR #253.
    Full entry: `plans/archive/codebase-state-closed.md`, "'Before Triggered abilities' item 15".

16. **~~No event for a prevention effect applying (the trigger survey,
    2026-09-18).~~ — ✅ CLOSED 2026-10-19 (PR #263, TR-5d).** — archived.
    `TriggerEvent::DamageIsPrevented` reads `DamagePrevented` at its batch's
    close, one trigger each time a prevention effect is applied to one
    recipient's damage (CR 615.13). Selfless Squire is registered and pooled.
    **Reachability (2026-10-19):** closed — PR #263.
    Full entry: `plans/archive/codebase-state-closed.md`, "'Before Triggered abilities' item 16".

### Before Commander (CR 903)

1. **Commander damage increment — ✅ done (2026-04-18).** — archived.
    **Reachability (2026-09-03):** closed — 2026-04-18.
    Full entry: `plans/archive/codebase-state-closed.md`, "Before Commander (CR
    903)" item 1.

2. **Commander setup hook.** Nothing yet flips `is_commander = true` at deck construction or game setup. Needs a `GameConfig::commander()` constructor + a designation step (a `scenario::Decklist`'s commander section, `setup-architecture.md#7d-the-decklist`). No tests exercise this yet — the flag is only set via direct field mutation in unit tests.

   **Reachability (2026-09-03):** unreachable — nothing sets `is_commander`
   outside two unit tests (`actions.rs:1256`, `:1339`); CR 903.9a/b and 704.6d
   are live and have no commander to act on.

   **Sized:** `GameConfig::commander()`, the designation read off a
   `scenario::Decklist`'s commander section, and the flag set as each `Deck`
   is built, ~80–120 lines with tests; the
   first PR of the Commander interleave.
   **Slotted:** `game-formats`, `GameConfig::commander()` reading a
   `scenario::Decklist`'s commander section, which the decklist parses and
   holds (`setup-architecture.md` §7d), and setting `is_commander` as it
   builds each `Deck` (CR 903.3, 903.7); item 3, merged here, is the same
   constructor.

3. **~~`GameConfig::commander()` constructor.~~ — ✅ CLOSED 2026-10-09 (PR
   #238).** — archived.
   Merged into "Before Commander" item 2, which `game-formats` builds.
   **Reachability (2026-10-09):** closed — PR #238.
   Full entry: `plans/archive/codebase-state-closed.md`, "'Before Commander' item 3".

4. **Multiplayer priority rotation** (CR 800) — blocking for 3+ player Commander; not blocking for 2-player Commander.

   **Reachability (2026-09-03):** unreachable — `fuzz_games` plays two players
   (`fuzz_games.rs:827`). Part of this already exists untested at N>2:
   `Game::new` takes N decklists, and the priority loop, turn rotation and
   `apnap_index` are all modulo `num_players` (`priority.rs:187`, `turns.rs:30`,
   `game_state.rs:531`). What is missing is CR 800.4 — a player leaving, their
   objects and effects, and the 800.4c revert main item 9 is about — and CR
   802's choice of defending player.

   **Sized:** ~300–500 lines (800.4a–k; a defending-player choice
   on `AttackTarget`), plus a `--players 4` fuzz mode (~50 lines) so it is
   reachable at all; Commander interleave. **RE-6 carries the fuzz mode and
   800.4j/k, and RE-7 carries 800.4a–e and 800.4m (2026-09-11, re-cut on
   review; `replacement-architecture.md` §9 RE decision 5); CR 802's defending
   player and 800.4f–h's choices stay here.**

   **✅ The fuzz mode and 800.4j/k landed 2026-09-12 (RE-6).** `fuzz_games
   --players N` — one random deck per seat off the one stream, a
   two-player run byte identical to before, two rows only a wider table
   can move, and a "wins by effect" outcome key — and the four-player table
   is recorded in `fuzz-record.md` as RE-7's baseline. The mode
   was ~90 harness lines rather than ~50, because "a flag" was the optimistic
   reading: the deck loop, the copies count and the outcome key all had two
   players in them.

   **✅ CR 800.4a–e, 800.4c and 800.4m landed 2026-09-13 (RE-7)**, in
   `engine/leaving.rs` and at the four refusal sites, with CR 800.1's seat
   count as their gate (`GameState::is_multiplayer`). Item 108 closed with
   them. **What is left of this item, and it is the whole residual:** CR 802's
   choice of defending player, and CR 800.4f–i — a cost a departed player would
   pay (800.4f), a choice they would make (800.4g/h) and the last known
   information about them (800.4i). Each is a *choice-delegation* facility
   rather than an object sweep, which is why RE-7 did not absorb them: 800.4g's
   "the controller of the object chooses another player" has no shape in
   `DecisionProvider` and no printed customer in the pool, and 800.4i wants the
   LKI system this engine only has for zone changes.

   **Reachability (2026-09-13):** CR 802 is reachable in every four-player
   game — the defending player is chosen by the harness rather than by the
   attacking player, which is a missing prompt and not a wrong answer.
   800.4f–i are unreachable: the pool prints no cost or choice a player who is
   not the object's controller makes, so a departed seat is never asked for
   one.

   **That reason no longer holds (noted 2026-11-18, at
   `several-choosers-at-one-step`'s design review; not re-run).** A player
   who is not the controller now pays as an effect resolves (ward's "that
   player", Mana Leak's "its controller") and chooses ("target opponent
   chooses a number"), and nothing checks that such a player is still in the
   game: `resolve_player_ref` hands an `Effect::Optional` its player
   unchecked, and a choose step whose chooser is gone chooses nothing, where
   CR 800.4g has the object's controller name another player.
   `handoffs/values-chosen-at-resolution.md`'s second row, decision 11,
   walks the three rules. The verdict is re-read on a board at this item's
   intake.

   **Sized:** CR 802's defending-player choice ~60 lines at
   `candidate_priority_actions`' attack-target list plus a `Question`;
   800.4f–h ~120 with the delegation rule and a fixture each; 800.4i waits on
   the LKI facility and is not sized here.
   **Slotted:** `multiplayer-rules`, CR 802's defending-player choice at four seats and CR
   800.4f–i's choices a departed player would make.

### Cross-cutting — keep this section honest

**~~The existence check is CR 604.2, not CR 613.7a (2026-09-06, LI-1 review).~~ — ✅ swept 2026-09-06.** `static_ability_still_exists` and every comment and doc line around it had called the "does the source still have the ability" question "CR 613.7a" since 2026-08-21. 613.7a is the timestamp rule; the question is CR 604.2 — "these effects are active as long as the permanent with the ability remains on the battlefield and has the ability" — and 611.3b says the same.

**57 lines re-cited** — 30 in the crate, 27 in these docs. 55 now read CR 604.2. **Two read CR 611.3a instead**, and they were a different wrong claim wearing the same number: `tests/filter_controller_test.rs` and item 16's note justified re-filtering an `ObjectSet::Filter` on every walk as "correct per CR 613.7a", which is 611.3a — "a continuous effect generated by a static ability isn't 'locked in'; it applies at any given moment to whatever its text indicates".

**The ~40 sites that stayed are the timestamp ones, and that is the whole point of the sweep.** Clause 2's `max` (`static_effect_timestamp`), the third sentence's re-stamp (`retime_static_rows`), the 613.7a/613.7b origin split on `EffectOrigin`, Rune of Flight as 613.7a's worked example, and the corpus id `ATOM-613.7a-001` all still cite 613.7a because they are all about *when* an effect applies relative to another, not *whether* it exists. `static_ability_still_exists` keeps its name: the function is named for the question, not the rule.

**~~`BattlefieldEntity` is misnamed (2026-09-06, LI-1 review).~~ — ✅ renamed to `PermanentState` 2026-09-06.** It holds what a permanent has that its card does not — controller, the CR 613.7 timestamp, CR 110.5's status (tapped, flipped, face-down, phased out), counters, attachments, damage — and the old name read as a second kind of object beside `GameObject`. 93 sites in 31 files, plus the `make_entity` helper in the struct's own test module.

**Three things kept their names, and each for a reason a rename should not override.** `GameState.battlefield` is the map, not the value. `state/battlefield.rs` is the module, and it holds `CounterStack`, `AttackingInfo`, `BlockingInfo` and `AttackTarget` besides — naming a five-type module after one of its types trades one wrong name for another. And `board.rs`/`lookahead.rs`'s `entity` accessors and `Board.entities` field are left alone on purpose: **LI-2 rewrites `apply_layer` and should start from this tree**, so this PR touches `board.rs` for the rename and the citation and nothing else.

**The docs the rename did not follow, and why.** `plans/archive/*` is superseded by CLAUDE.md's authority table, and `design_doc.md` / `plans/roadmap.md` are listed there as historical — all three record what was true when written. `plans/atomic-tests/**` keeps the old name too: `sessions/` is the authored spec corpus, and the index markdowns beside it are generated, so a prose edit there is a corpus edit plus a `specdb build` rather than a rename.

**Zero behaviour**, and checked as one: `fuzz_ab.py` byte-identical on both pools, three-run determinism on both, `specdb owed` unchanged.

**~~Summoning sickness ended one turn early (CR 302.6).~~ — ✅ fixed 2026-08-24.** `has_summoning_sickness` compared `control_since_turn >= game.turn_number`, which asks "was control gained during the turn now being played" — the same answer as the CR only on the controller's own turn. A creature you cast on your turn went unsick as soon as the turn passed, one full turn early, and at four players three turns early. Reachable in the current pool: Citanul Hierophants grants "{T}: Add {G}", and instant-speed mana activation on an opponent's turn is an ordinary play.

The comparison now runs against `GameState.last_turn_began[controller]` — a per-player record of when that player's most recent turn began, written only by the new `GameState::begin_turn`, because it cannot be derived from `turn_number` at more than two players or once extra turns exist. Two boundaries are carried by the "no turn yet" arm: the CR 103.6 pregame sentinel (`control_since_turn = 0`) stays unsick, and a permanent that arrives before its controller's first turn is sick until that turn begins. Five tests in `tests/phase_lg_integration_test.rs`, three of which fail against the pre-fix tree; `tests/determinism_test.rs` and the three-runs-one-seed fuzz check are unaffected.

The stale doc comment was the audit's fourth overclaim of the sprint: it justified the old comparison as "the same answer as the CR's wording whenever turns alternate", and the divergent window *is* the alternating case.

**Follow-up, 2026-08-24: `has_summoning_sickness` answered the wrong question for noncreatures.** It reported `true` for any permanent whose controller gained it this turn, creature or not, and every caller happened to gate on `is_creature` first — so nothing was wrong, but the predicate's name asked a question CR 302.6 only poses about creatures, and the next caller to forget the gate would have been told a fresh Sol Ring cannot tap for mana. The type check now lives inside, read off the frame the function already computes so the two halves cannot disagree; the four `engine/costs.rs` sites and `words/display.rs` dropped their own `is_creature` call, which was a second full layer walk each. `oracle::legality::can_attack` gained the check instead of losing it — it had been relying on sickness to keep noncreatures out of the attacker list (CR 508.1a), and would otherwise have started reporting that an untapped mana rock can attack.

Surfaced by writing the March-of-the-Machines animation tests, whose interaction is the interesting one: a Sol Ring taps for mana the turn it lands, and stops the moment March animates it, because CR 302.6 asks how long its *controller* has had it and not how long it has been a creature. Both Scryfall rulings say so verbatim and are quoted in `tests/phase_ld_integration_test.rs`. Haste (CR 702.10c) buys the ability back.

**~~The corpus had two parsers over two tiers.~~ — fixed 2026-08-24.** `extract-phase-index.py` generated the markdown indexes from `summaries/` (frozen 2026-08-19) while `specdb.py` built the database from `sessions/` (the authored tier, corrected twice since). The channel was not merely stale: the two disagreed by 27 entries and on the size of three phases — the Phase 7 index claimed 202 entries against the database's 133 — so a session grounding its scope in an index was reading a different corpus than one querying the database.

`specdb.py build` now writes `global-test-index.md` and `phase-index-*.md` from the same parse that builds the sqlite, `normalize_phase` moved in-house, and the extraction script is **deleted** — it lived at `plans/atomic-tests/extract-phase-index.py` and is recoverable with `git log --diff-filter=D -- plans/atomic-tests/extract-phase-index.py`. It was briefly moved to `plans/archive/` instead, which was wrong: that directory holds superseded *documents*, which are read, and this was a *script*, which can be run — and running it regenerates the indexes from `summaries/` and puts the drift straight back. A comment saying "do not run" is not a guard. `summaries/` carries a README saying it generates nothing.

Two bugs fell out of the same parse, both silent:

- **Entry ids swallowed their titles.** Sessions write a COMP heading as `COMP-702-001: Deathtouch + First Strike`, and 21 entries were stored with the title inside the id — which is why `specdb show COMP-7A-005` answered "no such atom", and why the ids never lined up with the indexes. Ids are bare now; the title becomes the summary when there is no `Rule` line to derive one from.
- **The `COVERS` scanner looked 8 lines ahead for the test name.** Annotations here carry their reasoning — the block above `test_tarmogoyf_pt_is_layer_7a_and_an_ability_strip_removes_it` runs twelve lines — so two atoms were recorded as covered by a test with no name. It now walks past comments and attributes to the `fn`, however far that is.

**`specdb suspicious` — the check `orphans` could not do (2026-08-24).** `orphans` catches a `COVERS` id that does not exist. Nothing caught one that exists and is *wrong*, which is the failure this project actually fears: a blank reads as work remaining, a false link reads as done. The new command compares the vocabulary of the atom's board/action/expected against the annotated test's source and flags links that share almost nothing. It is a smell detector — a hit means read it, and silence is not a proof.

It found a real over-claim on its first run over the existing 76 links. `ATOM-613.4d-004` ("modifier added *after* a switch applies to the unswitched side, then re-switches") was claimed as a full `COVERS` by `test_layer_ordering_7b_7c_7d_cast_in_layer_order` — the one arrangement that cannot demonstrate it, because casting in layer order means nothing is ever added after the switch. The atom's mechanism is exercised by the *reverse-order* test next to it, and only partially, since the atom's board is a 1/3 under two modifiers and the test is a 2/2 under one. Moved and downgraded; full coverage went 35 → 34, which is the number becoming true rather than getting worse.

**Spec-database annotation backfill — owed before the next phase.** `specdb stats` reads 0% on five finished phases because only the Phase 5-Layers tests were ever annotated (69 `COVERS` lines in the whole suite); it is measuring the annotation boundary, not coverage. A 2026-08-24 sample of ten Phase 5-Pre / ALREADY-IMPL atoms found no case where a 0% phase concealed a gap the chapter map claims is done — every real gap in the sample was already an honest ❌/🟡 here. The backfill is mechanical, roughly a day, mostly `// COVERS:` lines over existing sba/mana/cast/zone tests, and `plans/atomic-tests/phase-5-pre-audit.md` already reconciled the shipped 5-Pre tickets against the code with file:line citations — consume it rather than redo it. Use `COVERS-PARTIAL` honestly; a false link is worse than a blank. Reason to spend the day: Phase 6 has 124 atoms and Phase 7 has 133, and a tool that reads 0% on finished work has no credibility left for the phases that need it. **Still owed on 2026-09-03:** `specdb stats` reads Phase 5-Pre 2.6% full, ALREADY-IMPL 2.0%, Phase 7 0.0%; unchanged in kind since this was written.

**`fuzz_games::random_deck` land population — ✅ partly fixed (2026-08-23); artifacts still missing.**

Land slots used to be filled entirely from a color→basic table, so no deck could contain a nonbasic land. Blood Moon was in the card pool and inert, and CR 305.7 — the land-type carve-out in `engine/layers/land_types.rs`, the most intricate code in Layer 4 — had **zero** random-play coverage.

Fixed by registering the ten original dual lands (`cards/dual_lands.rs`) and giving `random_deck` a `NONBASIC_LANDS_PER_DECK` constant, currently 5. A land qualifies if it produces **at least one** of the deck's colors — deliberately not a subset test, because under a subset rule every dual is off by one color for a two-color deck and a mono-color deck gets none at all. An unusable second color on a land costs nothing in a fuzz deck.

Still crude, and knowingly so: a flat constant over a static pool is not a mana-base model. Replace it with a real picker when card breadth (Phase 8) gives it something to choose between.

**Inverted 2026-09-03 (`pool/everywhere-land`).** Every land in the registry made one or two colors, which is why a deck rolled one or two colors and filtered its nonlands to them, and why `--require` had to seed those colors from the required card's — a forced `{1}{G}{U}` in a deck that rolled red was included and never cast. Real "add one mana of any color" is not expressible (`backlog.md` §2.19), so the land was **Everywhere**, the five-type token, and since `creature-types-plus-fixture-names` (2026-11-01) is **Five-Color Land Fixture** (`cards::fixtures::five_color_land_fixture`), the same shape on a card a deck can hold: it fills every land slot not taken by one basic of each type (`BASIC_LANDS_PER_DECK`, the contrast CR 305.7 needs) or by the `NONBASIC_LANDS_PER_DECK` draws. With that mana base the color roll and the nonland filter had nothing left to do and are gone: 36 nonlands come from the whole pool. What it bought and what it cost are under "Found by the Everywhere pool change" below; the short form is that `--require` now measures a card against a random board (200 of 200 games with a non-G/U permanent, from 0), and prints copies per deck beside the count because the first comparison across the two mana bases was counting copies — 16d has the correction.

**~~Still open — no artifact exists anywhere in `CardRegistry`~~ — ✅ fixed 2026-08-24, together with the Layer 7d hole.** March of the Machines was registered and inert for the same reason Blood Moon had been: nothing in the crate outside the `phase_l*` fixtures was an artifact, so Layer 7b had zero random-play coverage. Layer 7d had none either — no registered card switched P/T, and the one fixture that does (`phase5_pre_cards::inside_out`) simplifies a hybrid cost the engine cannot express, so it cannot be registered without misrepresenting the card.

Two real cards, authored verbatim: **Sol Ring** (`cards/artifacts.rs`) and **Merfolk Thaumaturgist** (`cards/utility_creatures.rs`). Sol Ring is colorless, so `random_deck` puts it in every deck rather than only the ones sharing its colors, and its mana value of 1 means it animates into a 1/1 that survives its own SBA check rather than a 0/0 that dies. Measured over 60 games at seed 7: a Sol Ring reached the battlefield in 53, a March in 23, **both in the same game in 20**, and Layer 7d resolved **98 times** (temporary probe, reverted). Both were zero before.

The Thaumaturgist is also the registry's **first `AbilityType::Activated` ability** — every other registered ability is a spell, a mana ability or a static — so `put_on_stack.rs::activate_ability`'s stack path, its target selection and its rollback arms now get random-play exposure too.

**Perf: the code costs nothing, the pool costs ~9%.** Four binaries built side by side and run **interleaved**, 200 games / seed 12345, median of five, `--release`:

| Binary | ms/game | ms/turn | vs main | turns/game |
|---|---|---|---|---|
| `main` | 79.56 | 2.6257 | — | 30.3 |
| this branch, **both cards unregistered** | 79.26 | 2.6158 | **−0.4%** | 30.3 |
| this branch as shipped | 86.64 | 2.8880 | +10.0% | 30.0 |

The second row is the only equal-work comparison in the table, and it is exact: with the two `registry.register` lines removed the binary plays games **byte-identical** to `main`, so −0.4% is the whole cost of the summoning-sickness type gate, the two dropped `is_creature` calls in `costs.rs`/`display.rs`, and the one added in `can_attack`. Inside noise, and it nets slightly favorable because a tap-cost check now does one layer walk where it did two.

Every other row plays *different games* — a new card changes deck composition and therefore every random choice downstream — so those percentages measure the pool, not shared code. Attribution, second interleaved batch against its own baseline (medians of five; note the baseline itself moved 2.6257 → 2.5297 ms/turn between batches, which is exactly the session drift that makes interleaving mandatory):

| Pool | ms/game | ms/turn | vs main |
|---|---|---|---|
| `main` | 76.65 | 2.5297 | — |
| + Sol Ring only | 74.16 | 2.6391 | +4.3% |
| + Merfolk Thaumaturgist only | 80.39 | 2.6977 | +6.6% |
| + both | 83.13 | 2.7710 | +9.5% |

Sol Ring is the interesting row: it makes each turn 4.3% more expensive and each *game* 3% cheaper, because acceleration ends games sooner (28.1 turns vs 30.3). ms/turn is the honest statistic for exactly this reason.

**Accepted.** The extra work is layers 7b and 7d actually running, which is what the cards were registered to cause — March of the Machines was free before because it applied to nothing. If fuzz throughput ever binds on this, the knob is deck composition (Sol Ring is colorless, so it is in *every* deck) rather than the engine, and the thread-parallel harness on the audit's list would dwarf it either way.

**Also recorded, from `cards/dual_lands.rs`:** CR 305.6 makes a land's mana abilities *intrinsic to its basic land types* — the parenthesised reminder text on a printed dual is not rules text. We model them as two explicit printed `AbilityType::Mana` abilities, because base characteristics are read straight from `CardData` and nothing derives abilities from printed subtypes. The two models agree everywhere currently observable (305.7 clears `chars.abilities` wholesale before granting the new intrinsic; Humility removes mana abilities from an animated land either way). Revisit if an effect ever needs to tell an intrinsic ability from a printed one: Layer 3's word swap is the first, and main item 195 owes the derivation.

**~~`fuzz_games --seed N` does not reproduce a run, and the perf protocol assumed it did.~~ — ✅ fixed 2026-08-23 (`fuzz/deterministic-seeding`).** `--seed N` now replays a run exactly: three consecutive 200-game runs at seed 12345 produce byte-identical output, and game *k* of a batch reproduces standalone from the per-game seed the harness prints, which is what makes "reproduce the panic from the seed" work.

The original entry named `HashMap` iteration order as the cause. That was real but second: **the seed never reached the AI or the shuffle at all.** `autopilot/random.rs` called `rand::rng()` — an OS-seeded `ThreadRng` — fresh in each of the four `DecisionProvider` methods, and `state/game.rs::shuffle_library` did the same, so `--seed N` controlled deck *composition* and nothing else. `cards/registry.rs::card_names()` was a third: it returned `HashMap` keys, so the seeded deck builder drew from a differently-ordered list each process and built a different deck from the same seed. Three separate leaks, each sufficient on its own; the recorded measurement (25.9 / 27.6 / 28.0 avg turns) was the sum.

What landed:

- **Randomness is owned, not ambient.** `GameState.rng: StdRng` (seeded to `DEFAULT_RNG_SEED` — a fixed value, so an unseeded game is still reproducible) with `reseed`, and `GameState::shuffle_library` as the one shuffle entry point. `RandomDecisionProvider` holds its own `StdRng`; `::new()` is entropy-seeded, `::seeded(u64)` is not. `fuzz_games` derives three independent streams per game from `master_seed + game_num`.
- **`GameState::battlefield_ordered` / `battlefield_ids_ordered`** — every sweep whose order is observable now goes through them: `oracle/{legality,mana_helpers,board}.rs`, all of `engine/sba.rs` (including the legend-rule grouping, now a `BTreeMap`), `engine/combat/{steps,resolution}.rs`, `words/display.rs`. Sorting by `ObjectId` would *not* have worked — ids are v4 UUIDs, so the key is itself random per run. The deterministic key is `PermanentState::timestamp`, which `place_on_battlefield` allocates once from a monotonic counter and never reassigns, and which is CR 613.7's order anyway. Order-irrelevant sweeps (untap-all, clear-all-damage) still iterate the map directly.
- `tests/determinism_test.rs` holds the regression. Both halves were shown failing against the pre-fix tree.

**Cost: none measurable.** 200 games / seed 12345, median of five, ms/turn: 1.124 → 1.131 (+0.7%), inside run-to-run noise — the per-sweep `Vec` + sort is nothing next to the `compute_characteristics` walk it wraps. A `BTreeMap` swap was considered and not needed. Wall-clock spread over those five runs collapsed from 5.64–6.43 s to 6.20–6.29 s, because the runs now do identical work.

**`fuzz_games` runs its games on a worker pool — ✅ 2026-08-24.** Games were already independent (every input is a pure function of `master_seed + game_num`), so this was a worker pool and nothing else: a shared atomic index, per-worker result vectors, and a sort back into game order before anything is printed or aggregated. `GameState`, `Game`, `RandomDecisionProvider` and `CardRegistry` were already `Send`, so no type changed. **Output is byte-identical at any `--threads` value** — that is the acceptance test, and `--threads 1` is kept as the serial reference. The formatted event-log snapshot is now built only when `--dump-events` asks for it; the serial harness formatted one per game and dropped it.

**Which mode to use, and why the obvious answer is wrong.** 200 games / seed 12345, ten runs each:

| Mode | wall/run | speedup | run-to-run CV |
|---|---|---|---|
| `--threads 1` | 17.8s | 1.0× | **2.4%** |
| `--threads 8` | 3.5s | 5.0× | **6.1%** |
| `--threads 16` | 2.7s | 6.7× | 4.8% (n=5) |

- **Coverage — hunting panics and errors — wants threads.** 6.7×, and a pass/fail sweep has no precision requirement. This is where the harness's wall-clock time actually goes.
- **Benchmarking wants `--threads 1`.** Threading inflates the CV from 2.4% to 6.1%, and matching a serial median-of-five's standard error would take ~32 threaded runs — *more* wall time than the five serial runs, not less. Contention noise is not a fixed offset that cancels in an A/B. (An n=5 sample said 8 threads was *tighter* than serial; ten runs said otherwise. Five samples is enough for a median, not for a variance.)

**Do not cut the game count to save time.** Measured the same way: N=200 has a 2.1% run-to-run spread, N=100 has 4.3% and N=50 has 4.2% — halving the batch doubles the noise and buys 9 seconds, and the ±3% band stops being achievable at all. Absolute ms/turn is also not comparable across N (2.41 / 2.47 / 2.68 at 50 / 100 / 200), because a longer batch contains more of the long games whose boards are expensive. If a benchmark is taking too long, the lever is the *matrix* — fewer variants and rounds, and only benchmarking changes that touch the layer walk or a per-permanent sweep — not N.

**A data point for the parallel-AI use case — and a correction.** The first version of this note said the engine "is contending for memory bandwidth, not cores." That was an inference from two data points, and a finer sweep does not support stating it as fact. Measured on a Ryzen 7 7700X (**8 physical cores, 16 logical**; ~15% background load from other applications at the time), 100 games / seed 12345, median of three:

| workers | wall | speedup | efficiency | CPU/game | inflation |
|---|---|---|---|---|---|
| 1 | 7.47s | 1.00× | 100% | 74.5ms | 1.00× |
| 2 | 4.15s | 1.80× | 90% | 82.4ms | 1.11× |
| 4 | 2.16s | 3.46× | 86% | 85.2ms | 1.14× |
| 6 | 1.67s | 4.47× | 75% | 94.7ms | 1.27× |
| 8 | 1.42s | 5.26× | 66% | 102.7ms | 1.38× |
| 12 | 1.24s | 6.02× | 50% | 123.9ms | 1.66× |
| 16 | 1.12s | 6.67× | 42% | 146.6ms | 1.97× |

What the *shape* says, as opposed to what one endpoint suggested:

- **Per-game cost inflates from two workers onward** (1.11× at 2, where core contention cannot be the explanation) and climbs smoothly. That is a shared-resource signature, not a core-count one.
- **It steepens past 8**, which is where logical processors stop being physical ones. "16 cores" is 8 cores plus SMT, and SMT siblings share execution units.
- **Four candidate causes are not separated here:** all-core boost-clock reduction, shared L3 / memory bandwidth, allocator contention (the layer walk allocates a `HashSet`/`Vec` per object per call, and this is Windows' system allocator), and the background load of whatever else the machine is running. The cheap discriminator for the allocator is a `mimalloc`/`jemalloc` swap and a re-run of this table; it would cost the project its third dependency, so it is a decision rather than a task.

**What to design against:** ~6.7× is the ceiling on this machine, **8 workers buys 79% of it**, and past the physical core count each doubling of workers returns ~25%. Default to physical cores or a little under, not logical, and treat worker count as a tuning knob rather than a constant. Determinism is unaffected by any of it — outcomes are identical at every worker count, verified.

**The perf protocol is trustworthy again.** "200 games / seed 12345, back to back, ±3% band" now compares equal work, so avg-turns is a *check* rather than a variable: if two runs at the same seed report different turn counts, something reintroduced process state into a decision, and the perf reading is meaningless until it is found. Median-of-five ms/turn remains the better statistic, but for machine noise now, not for divergence.

123. **~~`EffectPrimitive::SetLifeTotal` does not exist, and three registered cards'
     rulings wait on it.~~ — ✅ closed 2026-09-12 (RE-6).** One arm that
     proposes the difference as a `GainLife` or a `LoseLife` and never writes
     the total, so the three rulings are three tests:
     `rhox_faithmender_makes_becomes_ten_from_three_seventeen`,
     `setting_a_life_total_higher_under_a_cant_gain_does_nothing` (Skullcrack's
     fourth, and Alhammarret's Archive's first is Rhox's board on a second
     card), with `ATOM-119.5-001`/`-002` claimed beside them.
     `AmountExpr::StartingLifeTotal` came with it, because Exquisite Archangel
     says "your starting life total" and v1's is 40. *Original entry:* CR 119.5
     had no producer, and Rhox Faithmender's, Alhammarret's Archive's and
     Skullcrack's rulings all named it.

124. **Three types carry an object set called `affected` — ✅ CLOSED
    2026-09-14 (`refactor/object-set-rename`).** — archived.
    **Reachability (2026-09-14):** closed — `refactor/object-set-rename`,
    PR #136; both fields are `affected_objects` and the type is `ObjectSet`.
    Full entry: `plans/archive/codebase-state-closed.md`, "Cross-cutting —
    keep this section honest" item 124.

### Found by LK — CR 113.6 (2026-09-14)

237. **Quadrant ① keyword abilities are frame characteristics, so CR 113.6
    never sees them — a card in a graveyard still reports its printed
    flying.** (Numbered 133 until 2026-10-09, when the number was found twice.)
    `seed_frame` seeds `flag_keywords` off the card in every zone,
    and `engine::zone_function` takes an `AbilityDef`; a `FlagKeyword` is not
    one (`plans/glossary.md`, “quadrant”, and `types::keywords`' own doc). So the
    default arm of CR 113.6 — "abilities of all other objects usually function
    only while that object is on the battlefield" — applies to every static
    ability on a card and to none of its keywords.

    **Found by writing Wonder**, whose plan claimed the card would exercise
    both arms of the predicate at once: flying on the battlefield, the grant
    from the graveyard. Half of that was wrong, and the card's doc comment and
    `layers-architecture.md` §13d record the correction.

    **Reachability (2026-10-22):** unreachable — nothing reads a
    non-battlefield object's keyword flags for a rules decision. Combat,
    SBA and the damage path all read the battlefield; `has_keyword` is public
    and will answer for a graveyard card, but no engine caller asks it about
    one. It becomes wrong with the first rule that does. CR 113.6k's trigger
    conditions landed with item 6 and read no keyword, so CR 702.35's madness
    (functions in hand, permission's) is the one named candidate left.

    **Sized:** the honest fix is not a zone gate on `seed_frame` — that would
    strip a CDA-granted keyword too. It is to give the frame's keyword set the
    same treatment the ability list has: seeded from the card, then filtered by
    CR 113.6 at the one place a *rules* reader asks. ~60–80 lines and a decision
    about where that place is, which is why it waits for a reader rather than
    being guessed at now.
    **Slotted:** `permission-design`, whose permission checks are the first rules readers of a
    card off the battlefield (flash, madness), where CR 113.6 filters the
    keyword set.

238. **~~`cleanup_zone_state`'s battlefield branch removes a source's rows
    whatever their origin.~~ — ✅ CLOSED 2026-10-09 (PR #238).** — archived.
    Done by TR-3b's item 223: the battlefield branch removes only the rows that
    end with their source (CR 611.2a, 611.2b, 611.3b).
    **Reachability (2026-10-09):** closed — PR #238.
    Full entry: `plans/archive/codebase-state-closed.md`, "Item 238".

### Found by the LJ review (2026-09-14)

239. **A crate-wide `.clone()` audit, owed at the end of replacement effects.**
    (Numbered 132 until 2026-10-09, when the number was found twice.)
    LJ's review found a `player.graveyard.clone()` inside
    `engine::layers::condition`'s `CardInYourGraveyard` arm that was never needed —
    both borrows are immutable and it compiles without. It had been added
    defensively rather than because the compiler asked, and it sat on a genuinely
    hot path: CR 604.2's existence check runs per application, per layer, per
    pass. **One unnecessary allocation found by eye is evidence of a class**, and
    the owner's call at the review was to schedule the sweep rather than widen
    this PR.

    **Sized against the tree (2026-10-22):** 387 `.clone()` sites in `src/`,
    from 192 on 2026-09-14. 176 are in `engine/`, of which **43 are in
    `engine/layers/`** — the per-layer-per-object path, and the ones worth
    reading first — 29 in `engine/replacement/` and 31 in `engine/triggers/`.
    20 are in `src/cards/`, which is card construction and cold by definition.
    The audit is a read of the 43 first, then the 29, and it
    is a *reading* pass with a fuzz A/B behind it, not a mechanical sweep: an
    `Arc::clone` is a refcount bump and belongs where it is, a `Vec` clone in a
    predicate is the shape this found, and telling them apart is the work.

    Scheduled for the end of replacement effects and moved to item 6's close.
    Not urgent: nothing here is *wrong*, which is why it is scheduled rather
    than fixed.

    **Reachability (2026-10-22):** reachable — not wrong; a performance question
    on paths a measured game runs thousands of times a turn.
    **Slotted:** `names-and-hygiene-sweeps`, the cleanup before release in
    Phase 10 (`route-review`, 2026-10-29), which reads the `.clone()` sites in
    `engine/layers/` and `engine/replacement/` first, with a fuzz A/B behind
    it.

### Found by RE-6 — the game's end (2026-09-12)

**Shipped:** `GameAction::{PlayerLoses, PlayerWins}` with their two
`EventPattern` arms and `GameActionTemplate::PlayerWins`; the four
state-based loss loops as CR 704.3 batch members, deduped per player by
`subject_of`; CR 704.5b's window closed at the check; `GameResult` on
`GameState`, written by the `PlayerWins` performer and by the batch's
settlement (CR 104.2a/104.4a per batch, never per member); CR 104.1 at the
chokepoint, the state-based check and the priority loop; CR 104.4b's draw as
a cap on the state-based loop; CR 800.4j at the priority rotation and the
three turn-based actions a departed active player has nobody to perform;
CR 800.4a at the target rule and the attack-target list;
`EffectPrimitive::{LoseGame, WinGame, SetLifeTotal}`, `EffectPrimitive::Exile` for the
effect's own source and for a targeted card wherever it is,
`AmountExpr::StartingLifeTotal`, `Condition::YourLibraryEmpty` and the CR 604.2
leg in both static sweeps through `settled_holds`; `fuzz_games --players N`.
Four cards — Laboratory Maniac (pooled), Exquisite Archangel, Stunning
Reversal, Platinum Angel. Items 6 (the loss half), 73, 112, 113 (the
priority half) and 123 close; 108 is re-dated and measured; 122 is re-owned;
"Before Commander" item 4's fuzz mode is built. `replacement-architecture.md`
§11 items 61–67. **One line here, not six**: the review of this PR's first cut
found four small wrong answers recorded as debt with fixes shorter than their
entries, and they were fixed instead (§11 item 67 and the rule at the foot of
this section); a fifth was CR 104.3f, which is a catch-all and not a
migration.

125. **Exquisite Archangel dying in the check that would lose you the game
     takes the graveyard outcome, and the rider structure cannot offer the
     ruling's choice.** The card's first ruling: *"its effect applies ... You
     choose whether Exquisite Archangel is moved to exile or to your
     graveyard."* The loss and the death are two members of one batch decided
     against one board, so the replacement applies; but the card's "instead
     exile this creature and your life total becomes ..." is *two* events
     about two subjects, and a rewrite produces one (§3.2d), so the Archangel
     is encoded as `Prevent` plus a rider — and riders resolve after the batch
     performs (CR 615.5, §4.1a). The death has happened by then, the card in
     the graveyard is a new object (CR 400.7), and the rider's `Exile` finds
     nothing. Lich's Mirror's fifteenth ruling is the same board with a
     shuffle.

     **Reachability (2026-10-23):** reachable — not wrong; a forced choice, in
     `stress`: the Archangel is registered, and one combat with it blocking a
     5-power attacker while another attacker is lethal to you is the board.
     The engine takes the graveyard, one of the ruling's two outcomes, and
     never offers exile
     (`exquisite_archangel_replaces_the_loss_while_dying_in_the_same_check`).

     **Sized: it is `backlog.md` §2.25's facility, not a patch.** A
     replacement whose result is more than one event — the exile and the life
     total, simultaneous with the rest of the batch — needs a rewrite to yield
     *members* inserted into the batch in phase 1, which is exactly the
     one-event-becoming-two that RD-5 gated closed for Harm's Way (≈30
     mechanical sites in `apply_replacements`' return shape and
     `execute_batch_inner`'s phase-2 write, plus whatever the split itself
     needs); on top of it, two members moving one object to two zones must
     turn the CR 704.7 same-subject *collapse* into a *prompt* (~40 lines and
     a `Question`). §2.25 now records the Archangel as its second customer,
     which is what §8c's "two customers before a leaf" asks for before that
     facility is built. Until then the engine's answer is the graveyard and
     this line is the record that the choice is missing.
     **Slotted:** `partial-damage-redirection`, a row after v0.5
     (`route-review`, 2026-10-29): `backlog.md` §2.25's facility, a replacement
     whose result is more than one event, inserted as members in phase 1, with
     CR 704.7's collapse of two members moving one object turned into a prompt,
     is a design with two customers (Harm's Way, Exquisite Archangel's ruling);
     `replacement-architecture.md` §9's RD-5 section holds its shape and the
     gate that closed.

### Found by RE-4 — tokens (2026-09-13)

**Shipped:** `GameAction::CreateTokens { defs, controller }` and
`EventPattern::CreateTokens { kind }` — a `TokenKind` matched against each
def, since the tokens are not objects when the pattern is asked; `Rewrite::
Amount(Multiplier)` over the `Vec`, repeating in place the defs the kind
matched; `GameActionTemplate::CreateTokens { def, count, mode }`, the
kind-changing substitution over a creation (`Replace`: Divine Visitation's
"that many Angels instead", one in each matched def's place and keeping how
the effect said it enters; `Append`: Chatterfang's "those tokens plus that
many Squirrels", Xorn's "plus an additional Treasure"); a performer that
creates the objects and proposes every entry as one contained batch,
un-creating a dropped member (CR 111.5); `GameAction::CreateTokenIn {
object, zone }` as the substitute for a token's entry, with
`GameState::put_token_into` and `GameEvent::TokenCreated` (two callers of one
emitter — the entry performer's token arm and `CreateTokenIn`'s); `TokenDefinition`
with `abilities`, `supertypes`, `rules_text`, `enchant_filter`,
`enters_tapped`, an `Option` name (CR 111.4's default) and `Option` power and
toughness (CR 208.3), lowered by `TokenDefinition::card_data`; Parallel Lives, Raise
the Alarm (both pooled), Hordeling Outburst, Hallowed Moonlight, Divine
Visitation, Bard, King of Dale. Items 46 and 52 and "Before card breadth"
item 8 closed. **The review's rule** (`engineering-practices.md#gaps-a-phase-finds`): an arm
the PR's own type opens, with a printed customer and sized under about eighty
lines, ships in that PR — which is why the kind, the template and
`enters_tapped` are above rather than below this line. **Left absent, each
with its customer named:**

126. **A kind-changing substitution from a *draw* to a creation has no leg.**
     Hullbreacher — "if an opponent would draw a card except the first one
     they draw in each of their draw steps, instead you create a Treasure
     token" — is `Instead(CreateTokens { .. })` applied to a `DrawCard`,
     which `substitute` refuses today (its `CreateTokens` leg pairs the
     template with a creation only). One leg, ~15 lines, `template_amount`
     already knowing a draw has no "that many"; the customer also needs a
     Treasure def, which is `backlog.md` §2.19's.

     **Reachability (2026-09-13):** unreachable — no registered def pairs
     the template with a draw.

     **Sized:** ~15 lines in `substitute`, with Hullbreacher, after §2.19.
     **Slotted:** `any-color-plus-painlands-plus-signets`, which gives a
     Treasure its any-color mana: the draw-to-creation leg in `substitute`,
     with Hullbreacher's shape (the owner, at #293's review, 2026-10-25: a
     filed gap with printed customers takes a route row).

127. **A creation template with a *choice* of def has no shape.** Jinnie Fay,
     Jetmir's Second — "you may instead create that many 2/2 green Cat
     creature tokens with haste or that many 3/1 green Dog creature tokens
     with vigilance" — is optional (the pipeline has that) and offers two
     defs, chosen as the replacement applies. `GameActionTemplate::CreateTokens`
     carries one def; the choice is a `Question` asked in `apply_rewrite`
     the way CR 614.13's auxiliary move is, and the modal template is the
     field that holds the alternatives.

     **Reachability (2026-10-23):** unreachable — the only printed customer is
     unregistered.

     **Sized:** ~40 lines and a `Question`, with Jinnie Fay.
     **Slotted:** `token-copies`, the route's token row: the modal creation
     template and its `Question`, asked in `apply_rewrite`, with Jinnie
     Fay's shape (the owner, at #293's review, 2026-10-25: a filed gap with
     printed customers takes a route row).

128. **~~"Create … tapped and attacking" has the first half and not the second.~~ — ✅ CLOSED 2026-10-17 (PR #257, TR-5f).** — archived.
     "Tapped and attacking" is the creating effect's word, on `TokenDefinition` and
     `ReturnToBattlefield`, read into the one entry, which asks the
     defender and writes the attack (CR 508.4, 506.3).
     **Reachability (2026-10-17):** closed — PR #257.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 128".

What is *not* a ledger line, and where each waits: Xorn's and Chatterfang's
Treasure and Hullbreacher's are `backlog.md` §2.19's (a Treasure def needs
any-color mana); Academy Manufactor's "one of each" is §2.27's library;
Ojer Taq's back face is `double-faced-cards`'s; Chatterfang's variable sacrifice cost is
`cost-architecture.md`'s.
### Found by RE-5 — counters, on permanents and players (2026-09-13)

**Shipped:** `CounterSubject { Object, Player }` on `GameAction::AddCounters`
and `RemoveCounters` and on `GameEvent::CountersChanged`; `AddCounters::by`,
the player putting them on — the resolving effect's controller, and at an
entry CR 122.6a's default; `EventPattern::AddCounters { counter, by:
Option<PlayerSet> }` and `RemoveCounters { counter }` — one arm per variant,
split at the review from a shared `CounterChange { adding }` — the first
watching an `AddCounters` and, CR 122.6's second door, an `EnterBattlefield`
whose mods carry a matching kind with one or more, asking "one or more" as
the rule does; `EntryCounters { counter, n, by }` rows on `EnterMods`, merged
on `(kind, putter)`, and `by: Option<PlayerRef>` on the two counter
primitives (the review's theme A); `Rewrite::Amount`'s two counter
legs (a proposal's count; each matched kind in an entry's mods, a kind at
zero leaving them); `PlayerState.counters: BTreeMap<CounterKind, u32>` in
place of `poison_counters`, `CounterKind::{Poison, Energy}`, CR 704.5c
reading the map; `EffectPrimitive::GetCounters`; the multiplier shape's entry
clause (item 47's condition (c), §11 item 84). Doubling Season, Hardened
Scales (pooled), Vorinclex, Monstrous Raider, Winding Constrictor, Live Fast,
Primal Vigor. Item 43 closed and evicted; `backlog.md` §2.16 graduated.
**Left absent, with its customer named:**

129. **A cost that puts counters has no fact on the event that says so.**
     Doubling Season's ruling — loyalty paid as a cost "isn't doubled …
     because those counters are put on as a cost, not as an effect" — and
     CR 614.16's own "the effect of a resolving spell or ability" both
     exclude a cost's counters from the counter doublers. `Cost::AddCounters`
     is unimplemented today (`engine/costs.rs` returns `Err` for validation
     and payment), so no proposal a cost makes exists to be wrongly matched.
     When it does, the payment's `AddCounters` needs a cause the pattern's
     `AddCounters` arm refuses — `LifeLossCause::Cost`'s shape — and
     `pattern_watches` one clause. Measured by the `rules-hunter` hunt
     (2026-11-04): `AddCounters` proposed under `ActionContext::paying_cost`
     beside Doubling Season takes Gideon Jura's +2 from 12 to 16, so the cost's
     first proposal will be wrong until that clause exists.

     **Reachability (2026-09-13):** unreachable — no cost puts counters;
     `backlog.md` §2.11's loyalty abilities are the producer.

     **Sized:** a `CounterCause { Effect, Cost }` on `AddCounters`, written
     by every producer, one clause in `pattern_watches`, ~20 lines, with
     §2.11's first loyalty ability.

What is *not* a ledger line, and where each waits: CR 122.6a's named putter
was closed on an empty Scryfall query and built at the review (§11 item
83); Doubling Season's battles are
`backlog.md` §2.23's; paying {E} is a cost, `cost-architecture.md`'s `hybrid-and-phyrexian-payment`
slot with its first card; proliferate (CR 701.34a) is `backlog.md` §2.5's
and reads the map this phase built; the additive commutation shapes were
§2.29's and are built — the review's theme B made the predicate the
commutation table that entry designed (§11 item 85).
     **Slotted:** `remaining-costs`, whose `Cost::AddCounters` arm is the first cost that
     puts counters; its proposal carries a cost cause the doublers refuse (CR
     614.16).

### Found by RE-8 — the producers: discard and scry (2026-09-14)

**Shipped:** `EffectPrimitive::Discard(AmountExpr, DiscardChooser)` with CR 701.9b's
default and "at random" choosers, moving N cards as **one batch of N members**
(`EffectPrimitive::Mill`'s argument, and CR 603.2c's unit); `GameState::
random_cards_from`, the first "at random" that is not a shuffle, drawn from the
game's own `rng`; `GameAction::Scry { player, n }` with `EventPattern::Scry`,
`GameEvent::Scried` and a performer that reorders the library in the arm and
proposes nothing (CR 701.22 moves no card between zones); CR 701.22b as
`never_happens`' fourth arm, where RE-2's `DrawCards { n: 0 }` still has none;
`Question::{Discard, Scry, ScryOrder}` — `Discard` widened from
`DiscardToHandSize`, one kind for CR 514.1's turn-based action and a
resolution's instruction alike, with `source` the only difference;
`ReplacementDef::by: Option<SourceFilter>`, CR 101.2's "by" asked of a
replacement effect, with `SourceFilter::matches` moved onto the type so a
"can't" and a replacement ask one question with one evaluator, and
`pipeline::cause_of` naming the expression that answers it from a proposal's
context; `GameActionTemplate::DrawCards.n` as a `TemplateAmount`, and
`substitute`'s third draw leg turning a scry into a draw. Mind Rot, Hymn to
Tourach, Nephalia Academy (pooled: Mind Rot and Opt), Opt, Eligeth, Crossroads
Augur. `backlog.md` §2.5's RE-8 line struck; `--require` made repeatable.

**And CR 514.1's cleanup discard was reshaped rather than recorded**, on this
section's own thirty-line rule: the rule is one turn-based action over "enough
cards" and the engine asked one card at a time in a `while` loop, so a hand of
ten made three batches where a CR 603.2c trigger should see one
(`replacement-architecture.md` §11 item 88). **Left absent, with its customer
named:**

130. **A discard redirected into a hidden zone has undefined characteristics,
     and nothing models it.** CR 701.9c: a card discarded but put "into a
     hidden zone instead of into its owner's graveyard **without being
     revealed**" has every characteristic undefined, and a cost that named one
     of those characteristics becomes an illegal payment (CR 732). Nephalia
     Academy produces the board — hand to library, both hidden — and its "you
     may reveal that card" is the clause that avoids the rule, which the
     engine does not model at all: `Zone::is_public` exists with **zero
     callers** and no query takes a viewing player (`backlog.md` §2.9).

     **Reachability (2026-09-14):** unreachable — the rule's consequence is
     about a *cost*, and `Cost::Discard` returns `Err` at both its validation
     and its payment arms (`engine/costs.rs`), so nothing reads a
     characteristic of a card discarded this way. `ATOM-701.9c-001` is the
     corpus's board and is uncovered, filed Phase 8.

     **Sized:** a `revealed: bool` on the discard's zone change or, better,
     §2.9's per-viewer query answering it; plus the validation half of
     `Cost::Discard`. ~60 lines, and it arrives with §2.9 rather than before —
     a flag written by one card is the shape §2.9 exists to replace.
     **Slotted:** `information-model`, the information model's build, whose per-viewer query
     answers CR 701.9c's "without being revealed"; reachable once `remaining-costs` checks
     `Cost::Discard`.

131. **~~A same-zone substitute leaves no record, so the act it replaced is
     written nowhere.~~ — ✅ CLOSED 2026-10-15 (PR #254, TR-4d).** — archived.
     A replaced move that lands back in its own zone is announced as
     `GameEvent::SameZoneMove`, which only an arm naming an act reads.
     **Reachability (2026-10-15):** closed — PR #254.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 131".

What is *not* a ledger line, and where each waits: the to-battlefield entry
substitution and the five cards that print it are CR 113.6's, critical-path
item 6a (§11 item 87); `fuzz_games`' `resolved` counter read a cause where the
log's own signal for "this spell resolved" had been erased, which RE-8's
measurement caught and RE-8 fixed by reading `EventStamp::resolution` instead
(§11 item 91) — a harness bug, so no line here; CR 701.9b's third chooser — "another player chooses",
Coercion — is `backlog.md` §2.5's with its first card, and wants §2.9's reveal
beside it; CR 701.22c's simultaneous scry in APNAP order has no producer, no
effect making more than one player scry, and the corpus already defers it;
`Cost::Discard` itself is `backlog.md` §2.5's unimplemented half and was not
made reachable by this phase.
     **Re-sized 2026-10-12 (A6p):** RH did not close the third instance, and
     its slot named RH. A record of its own kind for a performed same-zone
     substitute, keeping the act and the applied set and read by act words
     only, since a `ZoneChange` with `from == to` would need an exclusion at
     about 19 readers of `from` and `to` (`triggers-architecture.md` §3.12a,
     decision 3): ~50–80 lines of code and ~60–90 of tests. **Settled 2026-10-13:**
     the cards are still milled. Jess Dunks (WotC rules manager) answered
     Zellix, Sanity Flayer under Leyline of the Void and under Wheel of Sun and
     Moon: "The cards are still milled. You will get Horrors in both of your
     examples" (https://x.com/Dunkatog/status/1532895908328636416, 2022-06-03,
     brought by the owner's judge Discord). So the wrinkle's mill of three
     reads 3. Zellix's "creature cards" reads what the card is, so the record
     carries the card as it was milled; finding it afterward is item 258's.
     26 cards read a mill: `(o:"when " or o:"whenever ") (o:"mills one or
     more" or o:"cards milled" or o:"milled this way") game:paper -is:funny`.
     **Slotted:** TR-4d, the records' missing facts, with a fixture milling
     three with Darksteel Colossus among them (CR 701.17c).

### Found by RE-9 — mana (2026-09-15)

**Shipped:** `GameAction::ProduceMana { player, source, mana, special,
tapped_for_mana }` — CR 106.6a's "the amount of mana produced by a spell or
ability", CR 106.12b's "the mana production event" — proposed by
`resolve_mana_effect` (a mana ability, now with a source and a context) and
`EffectPrimitive::ProduceMana` (a spell) and performed by one `perform_action` arm,
the only `mana_pool.add` and `add_special` outside tests; `GameEvent::ManaAdded`
emitted for the first time since the log was written, its `HashMap` a `Vec`
in proposal order (`replacement-architecture.md` §11 item 96) and
`tapped_for_mana` on it for CR 106.12a's triggers; `tapped_for_mana` read off
the activation cost, which is CR 106.12's definition (item 93);
`EventPattern::ProduceMana { tapped_for_mana, source }`; `Rewrite::Amount
(Multiplier)` scaling every plain unit and repeating every restricted atom,
CR 106.6a's "all mana produced" (item 95); `GameActionTemplate::ProduceMana
{ mana_type, amount }`, CR 106.12b's "specific type", retyping in place under
`ReplacedAmount` and refusing a mixed production under `Fixed`; the
`Mana productions` diagnostic row, and `fuzz_ab.py`'s compare taught to drop
a row the baseline never prints. Mana Reflection (pooled), Nyxbloom Ancient,
Deep Water; at review, Pale Moon (§11 item 98's census re-run) and Doubling
Cube — the corpus's own integration test for CR 106.6, whose dynamic amount
is `AmountExpr::UnspentMana` and the first a mana ability has carried, so
`resolve_mana_effect` evaluates through `evaluate_amount` against a
targetless resolution context rather than reading `Fixed` alone; item 111
closed. **The last of RE's ten PRs.**

**Left absent, with its customer named:**

132. **~~`GameState.counters` is the engine's diagnostics, and the two
     fields one struct over with the same name are CR 122's counters~~
     ✅ CLOSED 2026-09-18 (A4m, PR #165) — the type is `Diagnostics` and the
     field is `game.diagnostics`.** The owner's name rather than this
     entry's proposed `EngineMeters`: the module is already
     `state::diagnostics`, so the type stops fighting its path. **The sizing
     was low** — 120 lines across 21 files against this entry's 81 and row
     A4m's 72 (`plans/archive/roadmap-v2-landed.md`), because neither
     count included an argument site or a test
     file.
     → `plans/archive/codebase-state-closed.md`. **No `fuzz-record.md`
     block, because nothing moved:** both pools read `IDENTICAL` at two
     seats and at four, which is the whole claim a rename makes.

     **Reachability (2026-09-18):** closed — landed; every printed row label
     the recorded tables are keyed on is untouched.

133. **`EventPattern::ProduceMana` has a field for one of CR 106.12b's three
     axes.** The rule: a replacement applying "if a permanent 'is tapped for
     mana' or tapped for mana **of a specific type and/or amount**". The arm
     asks which permanent and nothing else; each of the other two has a
     printed card, and so does the *chosen* permanent the `source` filter
     cannot name (`replacement-architecture.md` §11 item 98, the review's
     census re-run).

     - **Type** — False Dawn ("would add *colored* mana"; its second
       sentence is a spend-as-any-color payment rule `ManaPool` lacks) and
       Quarum Trench Gnomes ("instead of *white* mana"). `mana_type:
       Option<ManaType>`, one `pattern_watches` clause, `reads_the_amount`
       still `false` — a type is not a count. ~15 lines.
     - **Amount** — Damping Sphere, "if a land is tapped for **two or more**
       mana, it produces {C} instead of any other type and amount".
       `at_least: Option<u64>`, Alms Collector's field, and **it reads the
       amount**: `reads_the_amount` becomes `at_least.is_some()`, so a
       doubler beside it keeps CR 616.1's question — Damping Sphere's first
       ruling is that board ("choose one to apply. After that, determine if
       any others are applicable"): a one-mana land under Sphere and
       Reflection is {C} with no choice (the Sphere is not applicable until
       the doubling makes it so), a two-mana land is 1 or 2 by the order.
       ~20 lines plus the ordering test; `engineering-practices.md#the-standing-review-question`'s
       question is owed at the `reads_the_amount` arm. Damping Sphere's
       second ability counts spells cast this turn per player, which nothing
       tracks, so its first line is a fixture until then.
     - **Chosen permanent** — Quarum Trench Gnomes, "{T}: If *target* Plains
       is tapped for mana, it produces colorless mana instead of white mana.
       (This effect lasts indefinitely.)" `source` becomes a `SourcePattern
       { object, filter }` as `DealDamage`'s is (~20 lines, the three defs
       wrapped), plus a `PatternFill` arm that writes the target into the
       row (Circle of Protection's `ChosenDamageSource` shape, ~20 lines)
       and an indefinite `Duration` for a row an activated ability makes.

     **Reachability (2026-10-23):** unreachable — no registered def names a
     type, an amount or a chosen permanent, and the pattern has no field to
     name any with. Pale Moon, the review's other find, needed none of the
     three and is registered.

     **Sized:** ~15 + ~20 + ~40 lines, each with its card: False Dawn after
     `backlog.md` §2.19's payment rule, Damping Sphere after a
     spells-cast-this-turn count (a `PlayerState` field the cast path
     increments and the turn resets, ~20 lines, CM's), the Gnomes after the
     fill arm. The amount field is the one that changes a proof and is owed
     the standing question when it lands.
     **Slotted:** `mana-ability-costs`, at the card-homed triage (2026-10-23): CR 106.12b's
     type and amount, and the chosen permanent, are replacements the exact
     check must read (`mana-architecture.md` §3.4), and the amount is the axis
     that makes their order matter (Damping Sphere beside Mana Reflection, its
     first ruling), which `mana-ability-costs`'s fold of replacement effects by state answers;
     each axis with its fixture there, and `engineering-practices.md#the-standing-review-question`'s
     question at `reads_the_amount`.

240. **Three of the six printed type-changers want three facilities RE-9 did
     not build.**
     (Numbered 134 until 2026-10-09, when the number was found twice.)
     Hall of Gemstone ("that player chooses a color … lands
     tapped for mana produce mana of the chosen color") needs a chosen color
     stored on the permanent by an upkeep trigger — item 6's, plus a
     `ChosenColor` read in the template. Naked Singularity ("Plains produce
     {R}, Islands produce {G}, …") needs a template whose type is a function
     of the tapped permanent's subtypes rather than a constant. Harvest Mage
     ("one mana of a color of your choice") needs a choice *inside* the
     substitution, which `pipeline::substitute` is a pure function on purpose
     — RC-5's "an application that prompts" shape, on a different arm, and
     the one of the three that changes the pipeline's contract.

     **Reachability (2026-10-23):** unreachable — none is registered, and each
     of the three needs its facility before its def can be written.

     **Sized:** Hall of Gemstone ~40 lines after item 6; Naked Singularity a
     `TemplateManaType::BySubtype(Vec<(LandType, ManaType)>)` beside the
     constant, ~40 lines; Harvest Mage is `substitute` gaining a `ctx` and a
     prompt, ~80 lines and a design question about which prompts a
     substitution may ask. Contamination and Infernal Darkness need none of
     this. Contamination is registered whole since `pay-as-an-effect-resolves`
     built its "sacrifice this unless you sacrifice a creature"; Infernal
     Darkness's line is a fixture in `tests/phase_re9_integration_test.rs`,
     its cumulative upkeep `breadth-features`'.
     **Slotted:** `chosen-color-plus-could-produce` and `any-color-plus-painlands-plus-signets`, at the card-homed triage (2026-10-23): Hall
     of Gemstone's chosen color is `chosen-color-plus-could-produce`'s (`backlog.md` §2.2's record on the
     permanent); Harvest Mage's "one mana of a color of your choice" inside a
     substitution is `any-color-plus-painlands-plus-signets`'s choice at resolution, where which prompts
     `pipeline::substitute` may ask is designed. Naked Singularity's subtype
     map stays with its card, whose text decides the template's shape.

135. **A mixed mana production under a fixed retype is refused, not
     decided.** `GameActionTemplate::ProduceMana { amount: Fixed(n) }` on a
     production carrying both restricted and unrestricted units returns `Err`
     from `substitute`, because no rule says which restriction the `n` new
     units carry: CR 106.6a is about an ability's restrictions applying to all
     of its mana, and every printed mana ability produces mana that is
     uniformly restricted or uniformly free. Loud, over a silently dropped
     restriction; `a_mixed_production_under_a_fixed_retype_is_refused` asserts
     the refusal.

     **Reachability (2026-10-23):** unreachable — no registered ability mixes
     restricted and unrestricted mana, and no printed one does (Scryfall,
     2026-09-15).

     **Sized:** one arm in the `Fixed` leg, ~10 lines, the day a card brings
     the ruling that decides it. Recorded rather than guessed because a wrong
     answer here is a restriction that vanishes from a pool with nothing
     pointing at it.
     **Slotted:** `breadth-features`, with its first card, whose ruling
     decides the `Fixed` leg's arm.
     **Decided 2026-11-13** (the owner, at #323's review): the refusal stays.
     `mana-architecture.md#decision-7-item-135-a-mixed-production-under-a-fixed-amount`
     found that the per-unit record does not decide it and that no printed
     ability makes the mix (Scryfall, three phrasings, 0 each). The reading
     is ill-defined without such a card, which is likely why none is printed,
     so the route row that held this item until then no longer does.

136. **The chokepoint's fixed cost per event is the whole of what a proposal
     with nothing watching it costs, and the one lever §8 pre-approved cannot
     touch it.** RE-9's review probe: the engine arm with `gather` returning
     early for `ProduceMana` — what the event-kind bitmask would compute on a
     board with no mana watcher — reads +0.1% at two seats and −0.6% at four
     against the engine arm, rounds overlapping both times, where RE-1's
     same probe returned half of its cost. A production's sweep is three
     memo reads; what the +1.2% buys is `execute_batch_inner`'s per-batch
     work for a single member with no candidate: the `groups`, `decided`,
     `applied_to` and `riders` `Vec`s, the cloned `HashSet` per member,
     `apnap_batch_order`, the entry-selection and allocation saves,
     `is_prohibited`, the frame, and the emit — about 2 µs a proposal, 81
     proposals a game, on the commonest proposal after phases and steps. The
     same probe put a mana replacement *applying* on every tap, board held
     fixed, at **+2.7%** and **+2.2%** (`replacement-architecture.md`, the
     RE-9 archive's "Measured again at review").

     **Reachability (2026-09-15):** reachable, and not wrong — a cost. Every
     answer is right; the price is paid on every land tap of every game.

     **Sized:** an answer-preserving fast path, §8's own criterion: a batch
     of one member whose `gather` returns nothing, whose `is_prohibited` says
     no and whose action is not an entry performs directly, allocating none
     of the above, with the emit and the batch id unchanged so CR 603.2c
     sees the same event. ~40 lines in `execute_batch_inner`, a debug
     assertion that the fast path and the loop agree, and the A/B that says
     what it returns — measured before it is kept, like RE-1's gate. Not
     this PR's: RE's exit criteria name lever 2 as the pre-approved
     optimization, this is a different lever, and §8's ordering is measure
     first. The number to beat is +1.2% at two seats and +0.7% at four; the
     number that says whether it matters is a v1 CPU budget the plan has
     never set, and this item is where to write it when it is. **Set
     2026-09-15 as a ratchet (the post-RE audit's pass 3, item 138):** a PR
     may cost 2.5 points of CPU per decision on `performance`, and each
     spine close may not read worse per decision than the last; this
     lever's 1.2% is half of one PR's budget, which ranks it last of the
     levers item 138 lists.
     **Slotted:** Phase 10's profile-driven performance, where a v1 CPU budget
     would rank this fast path; item 138 ranks it last of the levers.

137. **~~`ResolutionContext` carries CR 615.5's two rider numbers as two
     `Option<u64>` fields that every non-rider resolution sets to `None`.~~ —
     ✅ CLOSED 2026-10-24 (PR #288, `resolution-context-rider`).** — archived.
     One field, `replaced_event: Option<ReplacedEvent>`, written by
     `resolve_rider` and read by `AmountExpr::ReplacedAmount` and
     `DamagePrevented`, the prevented amount on its damage arm alone; the 101
     literals swept, 37 of them to `ResolutionContext::untargeted`.
     **Reachability (2026-10-24):** closed — PR #288.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 137".

What is *not* a ledger line, and where each waits: CR 605.1b's triggered mana
abilities — Wild Growth's "whenever enchanted land is tapped for mana, its
controller adds an additional {G}", eight cards — are critical-path item 6's,
and what they will propose is already fixed by the definition: a second
`ProduceMana` with `tapped_for_mana: false`, which is Mana Reflection's second
ruling ("that triggered mana ability won't be affected") before a trigger
exists; Virtue of Strength, the third multiplier, is an Adventure card and
waits for the second face (`backlog.md`'s Adventure entry when it is written);
`backlog.md` §2.19's any-color mana rewrites `resolve_mana_effect` next and is
ordered after this PR as `replacement-architecture.md` §9 said; and the
`--dump-events` A/B recipe that counted `Tapped:` land lines because the log
had no mana lines now has `ManaAdded:` lines to count, which is a note for
whoever next masks a dump and not a migration.

### Found by the post-RE audit (2026-09-15)

**The close-out of critical-path item 5** — pass 1 of
the post-RE audit ("Was critical-path item 5 done, and what sits before item 6? — audited 2026-09-15" above), the day after RE-9 merged. It read the
done-checklist off the tree and gave every entry a disposition where the
entry lives: `replacement-architecture.md` §8a (the four missing event
kinds), §11 items 3, 4 and 14, §12 (re-read), §13 (brought current), §14 (the
phase in hindsight, new); `backlog.md` §3.3 (the Phase 6 `owed` triage, 50
atoms, and `SHIPPED_PHASES` armed), §2.30 and §2.31 (two mechanics with no
surface); this file's items 59, 60, 122 and 131 (scheduled), 88 and 118
(closed, one of them fixed here), 116 and 121 (re-worded so the board reads
them); and the board's classifier, which had read "not wrong today" as
"wrong today". One migration was found that no doc owned:

134. **~~CR 614.12b — the combined costs of several entry choices, across permanents entering simultaneously.~~ — ✅ CLOSED 2026-10-26 (PR #294, `batch-legality-and-entry-choices`).** —
     archived.
     `EnterModsTemplate.unless_paid` carries an entry choice's cost: a shockland's
     "you may pay 2 life. If you don't, it enters tapped" is
     `tapped_unless_paid(Cost::PayLife(2))`. The payment is offered through
     `Question::PayCostAsObjectEnters` only when it is payable beside every cost the
     batch's entries chose already, and paid as a loss of life right before the
     entries. Two such tokens at once for a player at 3 life: one is paid for.
     **Reachability (2026-10-26):** closed — PR #294.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 134".

### Found by the post-RE audit, pass 3 — parallel-play readiness (2026-09-15)

**Is the engine on track for the AI-harness use case?** Pass 3 of
the post-RE audit (its record: "Was critical-path item 5 done, and what sits before item 6? — audited 2026-09-15" above) measured rather than argued: a throwaway
counting provider around `fuzz_games`' own decks and streams (draw for draw,
so the games are the fixture tables'), a clone timer with a counting
allocator, and item 41's fork test run as a probe — record every answer,
clone at a round start, replay, compare. Nothing here is engine code; the
probe was thrown away, `plans/panic_surface.py` was kept. The answer is
yes with one number to set (138), one thing on the stack that should not be
(139), one entry point missing (140), and the serialization question closed
(141); the ask classification is `backlog.md` §2.22's table, and the
Commander-scale board closes item 69.

138. **The throughput target, proposed, with the instrument that reads it and
     the levers ranked against it.** The metric is the handoff's (§4, §6
     decision 3): decisions per core-second at four seats, random providers,
     `--threads 1`. **A decision is a `DecisionProvider` prompt with two or
     more options.** The engine already asks no inner question with fewer
     (`CLAUDE.md`'s rule), so the only forced prompts are priority prompts
     whose list is `[Pass]` — 91.5% of all priority prompts at four seats. A
     prompt count would measure the pass loop; a decision count measures
     what an agent is handed.

     **Measured 2026-09-15**, 200 games at 60 cards and 100 at Commander scale
     (four 100-card decks, 40 life), seed 12345, one thread:

     | | prompts / game | decisions / game (priority + inner) | CPU / game | per core-second | µs / decision |
     |---|---:|---:|---:|---:|---:|
     | `performance`, 2 seats | 872 | 282 (103 + 179) | 17.2 ms | 16,400 | 61 |
     | `stress`, 2 seats | 1,062 | 446 (167 + 279) | 25.0 ms | 17,900 | 56 |
     | **`performance`, 4 seats** | 2,544 | **513** (188 + 325) | **51.2 ms** | **10,000** | 100 |
     | `stress`, 4 seats | 3,024 | 833 (314 + 519) | 75.8 ms | 11,000 | 91 |
     | `performance`, 4 seats, Commander scale | 3,469 | 692 (248 + 445) | 87.1 ms | 7,950 | 126 |
     | `stress`, 4 seats, Commander scale | 4,278 | 1,253 (476 + 777) | 136.6 ms | 9,170 | 109 |

     The CPU column is this machine on this day (RE-9's 44.83 ms game reads
     51–52 ms here) and drifts like every timing number; every other column
     is a pure function of the seed. Between prompts the engine spends 23–40
     µs; between decisions, 56–126 µs.

     **The target — proposed as 20,000 decisions per core-second, set by
     the owner on review (2026-09-15) as a ratchet instead.** The objection
     that decided it: today's pool has few abilities per permanent and no
     triggers, so 100 µs a decision is a floor of what Commander will cost,
     and a number about a board that does not exist yet cannot be watched —
     but neither can "as little as possible", which never says when a
     regression matters. Three rules make minimization watchable:
     1) **a per-PR budget** — a phase's `performance` A/B at four seats may
     cost at most 2.5 points of CPU per game at identical counters, CPU per
     decision once the counters below land, or the PR says why (RE-9's gate,
     `replacement-architecture.md` §11 item 54, now the rule in
     `engineering-practices.md#the-budget`); 2) **a dated reading at each spine
     close** — the recurring audit's readiness pass records decisions per
     core-second on both boards beside the previous close's, and it may not
     read worse per decision without a written reason; **the first reading
     is this table's: 10,000 on the 60-card `performance` board and 7,950
     at Commander scale, 2026-09-15, this machine**; 3) **the use-case
     check**, the only form that is about the harness rather than the
     machine — the engine is fast enough when the policy network, not the
     engine, bounds the loop, which is cores per GPU for a stated policy
     size, re-derived when the board changes; at today's rate a policy
     batching a thousand games per GPU-millisecond needs about a hundred
     cores per GPU (§4's arithmetic).

     **Three floors under the ratchet (adopted 2026-09-25).** The ratchet
     says a change may not make the engine worse without a reason; the
     floors, from the owner's report (`plans/references/ai-performance-floors.md`),
     say where worse stops being acceptable at all. Their definitions and
     instruments are `engineering-practices.md#the-floors`'s:
     1. at least 10,000 decisions per loaded physical core-second at
        Commander scale, counted where they reach the agent under the
        default bot stack (`backlog.md` §2.22). It holds today (15,600 on
        one thread) and is expected to bind with the triggers phase; a
        decorator that answers more of a seat's prompts is another
        operating point, not a re-base (`engineering-practices.md#the-floors`);
     2. a full-state clone of at most 10 µs;
     3. at most 128 KB per state.
     Floors 2 and 3 hold since the bounded-state PR closed items 42 and 179
     (2026-09-25; `fuzz-record.md`, its block), checked in CI by
     `tests/clone_bound_test.rs`.

     **The instrument, built 2026-09-16 (A4e, PR #155).** Two cells on
     `Diagnostics`, `decisions` and `priority_decisions`, recorded in
     `decision::ask`'s four `*_at_decision_boundary` functions rather than in the 24 bodies: each
     helper runs exactly once per prompt with the candidate list *and* the
     bounds in scope, so what counts is decided once per primitive instead of
     once per caller, at four sites instead of twenty-four. Two
     `=== Engine Work ===` rows, their `ROWS` entries in `plans/fuzz_ab.py`,
     and `µs / decision` beside `ms / 1,000 walks` in its timing table. No
     A/B: both pools at two and four seats read `IDENTICAL` to `main` on
     every other row, which is the proof a `Cell` increment changed no game.
     The rows are new, so no re-record — the fixture tables gain them at the
     next re-record. The reading that watches the target is
     `CPU/game ÷ decisions` in a sitting, never a stored millisecond
     (`engineering-practices.md#cards-and-pools`).

     **The definition the table above was measured with is not the one it
     states, and the instrument ships the stated one.** "The engine already
     asks no inner question with fewer" is false in this tree, so the probe's
     count — every prompt but a priority prompt offering only `Pass` — counted
     forced prompts as decisions. Measured at `performance`, four seats, 200
     games: `choose_generic_mana_allocation` is forced 4,738 times of 8,255
     (one bucket can take what is left), `select_recipients` 1,319 of 6,084
     (one legal recipient with `min == max == 1`), a trample split 11 of 34.
     **Thirty forced inner prompts a game, and nothing else** — item 145. The
     cell counts a prompt with **two or more legal answers**, per primitive:
     `pick_n` unless the count is fixed at none of the options or at all of
     them, `pick_number` when `max > min`, `allocate` when something is left
     over every bucket's minimum and two or more buckets can take it,
     `choose_ordering` at two items. That keeps the take-it-or-decline prompts
     a *candidate* count would drop — a mana window with one untapped source,
     13 a game — and drops the 30.

     **The instrument reproduces the census before anything else moved.** On
     the counters-only arm — the commit before item 145's fix, A/B `IDENTICAL`
     to `main` on every other row — `priority_decisions` reads 103 / 167 / 188 /
     314, which is the table above exactly, and the prompt counts reproduce
     `backlog.md` §2.22's. So the instrument sits on the census's prompt sites
     and the only thing that differs is the rule: 266 / 407 / 483 / 764 against
     the table's 282 / 446 / 513 / 833, the forced prompts and nothing else.

     **The six boards as shipped** (seed 12345, one thread, 200 games at 60
     cards and 100 at Commander scale, item 145's guard in). Every row moved
     from the paragraph above because the guard removes prompts and a prompt is
     an RNG draw, so these are different games — not a different engine cost:

     | | decisions / game (priority + inner) | CPU / game | per core-second | µs / decision |
     |---|---:|---:|---:|---:|
     | `performance`, 2 seats | 236 (96 + 140) | 14.9 ms | 15,800 | 63 |
     | `stress`, 2 seats | 376 (161 + 215) | 24.3 ms | 15,500 | 65 |
     | **`performance`, 4 seats** | **464** (188 + 276) | **52.8 ms** | **8,790** | 114 |
     | `stress`, 4 seats | 759 (322 + 437) | 77.5 ms | 9,800 | 102 |
     | `performance`, 4 seats, Commander scale | 692 (268 + 424) | 107.8 ms | 6,420 | 156 |
     | `stress`, 4 seats, Commander scale | 1,163 (487 + 676) | 161.6 ms | 7,200 | 139 |

     **So the ratchet's first reading is 8,790 decisions per core-second on the
     60-card `performance` board at four seats and 6,420 at Commander scale,
     2026-09-16, this machine.** The 2026-09-15 rows keep their date and their
     numbers; what they may no longer be read as is a decision count.

     **And the first thing the ratchet taught, on its first reading:** a change
     that moves the RNG stream re-bases it. Item 145's guard makes the engine do
     strictly less — 30 fewer prompts a game — and the reading *fell* 4%, because
     the games that follow a moved stream are different games. A reading is
     comparable across a change that leaves the stream alone and across nothing
     else; the arm that proves this one is the counters-only arm above, and the
     rule this makes concrete is `engineering-practices.md#cards-and-pools`'s, "never A/B any
     number across a pool change", one level up.

     **What the count is mostly made of, and why it will fall.**
     `activate_mana_ability` is 194 of the 325 inner prompts a game at four
     seats — 60% of them, none forced under any rule — because CR 601.2g
     re-enters the window once per tap. `backlog.md` §2.18's tap solver, or an
     auto-payer answering the window, deletes most of them: the decision count
     drops sharply the day one lands, with the engine no slower and `CPU /
     decision` up by construction. **Read a fall in `Decisions` as a
     middleware landing until that is ruled out**, and read the two rows
     together — `priority_decisions` is the half no middleware may remove.

     **The Commander-scale board is a run now, not a source patch.**
     `--deck-size` and `--life` landed with the cells, so
     `--deck-size 100 --life 40 --players 4` is that board and
     `plans/fuzz_ab.py` passes both through. It had to be built because the
     two Commander rows above **could not be reproduced**: the probe's deck
     recipe is written down nowhere, and two plausible ones bracket them —
     76 nonlands of 100 reads 249 priority decisions on `performance` against
     the recorded 248 but 384 on `stress` against 476; 60 of 100 reads 472 and
     83.7 turns (item 69's "83-turn games") but 271 on `performance`. The flag
     scales the 36-of-60 nonland ratio, so **60 is the identity** — every
     recorded table's deck, card for card, RNG draw for RNG draw — and 100 is
     60 nonlands and 40 lands. The rows above are that board's, and they are
     the ones a later reading can be compared against.

     **The profile, taken** — after the review, callgrind under WSL over 200
     four-seat `stress` games (`layers-architecture.md` §12, "Measured at
     four seats on `stress`, 2026-09-15"): 865 M instructions a game, the
     counters identical to the native run's, and the engine's own logic a
     minor share — the instructions go to cloning, hashing and allocating
     the ability tree. The ranking below is that profile's.

     **The levers, sized and ranked by instruction share** — the profile's
     inclusive figures, which overlap, so they do not add:

     1. **The ability list behind an `Arc`** — 22.5% of all instructions
        clone `Vec<AbilityDef>`: 6.6% seeding a frame from `CardData` on a
        walk (item 67), and ~15% `get_effective_abilities` copying the list
        *out of a memo hit* for `activatable_abilities`,
        `available_mana_sources`, `is_prohibited` and `gather`.
        `CardData.abilities` and `EffectiveCharacteristics.abilities` as
        `Arc<Vec<AbilityDef>>`, the wrapper returning the `Arc`,
        `Arc::make_mut` in the Layer 4 and 6 arms — item 67's shape,
        ~100–150 lines plus 13 call sites, answer-preserving — and most of
        the 24% spent in `malloc` and `free` goes with it. **Rank 1.**
        **Landed 2026-09-16 (A4f, PR #157):** the `to_vec` row is gone and
        the game fell 31.4% in instructions on the same pool, 30.6% in
        native CPU at four seats; `hash_one` did not move by an instruction
        and is now 32.6%, so lever 2 is next. → `layers-architecture.md`
        §12, the 2026-09-16 re-read.
     2. **Process-stable ids in place of the v4 `Uuid` keys** — 22.1% hashes
        16-byte keys with SipHash for every memo, object and battlefield
        lookup (13.5 M `is_creature` lookups in 200 games alone). First
        sized as a `BuildHasher` over the v4 keys, ~30 lines plus a sweep of
        the map declarations; **decided by the owner on 2026-09-16 (item 144)
        as the larger change instead**: `ObjectId` a `u64` from the state's
        counter, `AbilityId` derived from the card, the hasher a one-line mix
        riding inside it, the `uuid` dependency gone — which also halves
        every id and retires the log masks. The one cost, and the fix that
        rides with it: iteration order becomes process-stable, so the CI
        determinism step seeds the hasher per run. **Rank 2.**
        **Landed 2026-09-16 (A4g, PR #158):** built as item 144 decided, in
        two arms — the type swap alone took the game from 622.4 M to 568.8 M
        instructions (−8.6%; SipHash over eight bytes instead of sixteen),
        the hasher on top to 380.7 M (**−38.8%** on A4f's column, −37.3% in
        native CPU per decision at four seats, −34.0% at two). The
        `hash_one` row is gone, `sip.rs` is down from 14.1% to 5.0% and what
        is left of it is the frame's `HashSet<CardType>` and
        `HashSet<Subtype>`; the memo probe fell 72%. The hasher arm is
        identical to the swap arm on every counter under a different seed
        per round; the swap moves six games in 800 against `main` through
        one board — item 149, a per-definition-id consequence, not an order
        leak. → `layers-architecture.md` §12, the second 2026-09-16 re-read;
        `fuzz-record.md`, the A4g block.
     3. **The SBA sweep's per-permanent questions** — `is_creature` 65,000
        times a game, 14.7% inclusive, one per permanent per check; one
        frame read per permanent (§12's `has_subtype` finding, now sized),
        ~40 lines. **Rank 3**, and mostly lever 2 in another place.
     4. **The candidate list per priority prompt** — 27.2% inclusive for
        2,462 prompts a game, 91.5% of them `[Pass]`; the enumeration is
        levers 1 and 2 at work, so its residual is measured after they
        land. A "nothing to do" pre-check or an epoch-keyed cached list is
        the shape, ~30 lines. Item 139 makes the list right; this makes it
        cheap. **Rank 4, re-measure first.**

        **Re-measured 2026-09-16 (A4h), which was this lever's own
        precondition, and two instruments agree.** Callgrind on the
        post-lever tree reads `candidate_priority_actions` at 14.62 G,
        **19.2%** (`layers-architecture.md` §12, the three-arm table);
        A4h's cost arm — one extra enumeration per priority window, wall
        clock — reads **+21.3%** of CPU a game. **Levers 1 and 2 worked on
        it and its share did not move**: 24.71 G → 14.62 G absolute (−41%),
        19.9% → 19.2% of a total that fell with it. So per-call work is not
        the lever left here — the next win **reduces calls or exits them
        early**, which is this row's own "91.5% of them `[Pass]`": the
        dominant cost is proving there is nothing to do.

        **Of the two shapes above the pre-check is the one the data picks,
        and the cache is wrong for the path A4h added.** A re-ask happens
        precisely *because* the board changed (CR 732.1's taps, item 139),
        so a list cached against a board epoch misses on exactly that prompt
        and helps only the pass case. What is cacheable is narrower: the
        **ability inventory** — which permanents a player controls that have
        an activated or mana ability at all — changes on a zone change or a
        Layer 6 grant, while **payability** changes on every tap, and
        `activatable_abilities` and `available_mana_sources` recompute both
        together per prompt today.

        **It may outrank 6 and 7, and that is the owner's call.** §12's rows
        are inclusive and overlap: both `activatable_abilities` and
        `available_mana_sources` iterate `battlefield_ordered()` (lever 6,
        16.8%, which §12 calls the largest single lever left) and allocate a
        `Vec` per call (lever 7, 18.2%). Cutting enumerations cuts the sorts
        and the allocations with them; caching the sort leaves the
        enumeration paying for everything else.
     5. **The mana window** — 15.0%: CR 601.2g's loop re-enumerates every
        mana ability per prompt, 394 times a game at ~220,000 instructions
        each. Levers 1 and 2 shrink it; `backlog.md` §2.18's solver removes
        it, one enumeration per cast. **Rank 5.**
     6. **The timestamp sort** — `battlefield_ordered` and
        `battlefield_ids_ordered` sort on every call, 5.1%; an order cached
        per epoch, ~30 lines, 42 call sites untouched. **Rank 6.**
     7. **Worker-thread scaling, and the allocator** — a worker is one of
        `fuzz_games --threads N`'s OS threads, each playing whole games one
        after another, and the harness multiplies everything. Measured the
        same day, 200 games, `performance` at four seats: 52.2 ms of CPU a
        game at one worker, 68.3 at eight (+31%), 99.1 at sixteen (+90%);
        wall-clock 52.9 → 8.79 → 6.46 ms a game, **6.0× on eight physical
        cores and 8.2× on sixteen threads**; `stress` reads +29% / +82% and
        6.1× / 7.7×; every counter identical across worker counts. The
        inflation is what a global allocator or less allocation could
        recover — up to a quarter of a full box's throughput at eight
        workers, a third at sixteen — and lever 1 removes most of the
        allocation before any allocator is chosen. Sized: a
        `#[global_allocator]` line and one dependency — the supply-chain
        cost the owner raised on 2026-09-15 is the whole price — measured
        with these three runs, after lever 1. **Rank 7 on one core, rank 1
        for a batch.** One doctrine line falls out now: `--threads` defaults
        to sixteen here and eight is the efficient count.
     8. **Item 42, the event-log window**: nothing for straight-line
        throughput; **rank 1 for the fork use case**, where the log is
        fifteen-twentieths of a clone (item 143).
     9. **Item 136's fast path**: +1.2% at two seats, +0.7% at four — half of
        one PR's budget; `gather`'s 14.3% is levers 1 and 2 per permanent,
        not the batch's fixed cost. Rank last.
     10. **Harness-side, not engine**: skipping forced prompts saves the
        provider round trip (~0.5 µs × 2,000 in-process, ~2%; out of process
        it is the difference between shipping 2,544 views and 513). A forced
        prompt consumes no RNG draw (`RandomDecisionProvider::pick_n`
        shuffles a one-element list), so the skip is stream-neutral and an
        engine-side version would be A/B-identical by construction.

     **Reachability (2026-10-29):** reachable — not wrong; a ratchet whose
     instrument exists, read by the harness at item 6's close (below). What
     stays owed is the *target* half: a reading at each spine close, beside
     the last.

     **Sized:** ~~the instrument, ~80 lines across `state/diagnostics.rs`,
     `decision/ask.rs`, `bin/fuzz_games.rs` and `plans/fuzz_ab.py`~~ — **built
     2026-09-16** (A4e), and wider than the size by the two harness flags the
     Commander board turned out to need; the next reading is the next spine
     close's.

     **Lever 6, re-read (the triggers midpoint audit, 2026-10-08).** On
     `close_out.py`'s board at `0ac5c98`, `battlefield_ordered` and
     `battlefield_ids_ordered` are 1.45 G of 7.33 G instructions inclusive
     (19.8%), the state-based check's calls 10.5% of the total, the
     replacement gather's 3.7% and `activatable_abilities_with`'s 2.9%. The
     16.8% of `layers-architecture.md` §12 was a 200-game board, so the two do
     not compare, but the sorts are still the largest single row, and the
     largest cost on a per-event path that grows with the board: the trigger
     dispatcher's own scans read 0.06% (`battlefield_readers`) and below.

     **Read at item 6's close (2026-10-29, the audit's readiness pass;
     `fuzz-record.md`, its block of that date).** The tree item 6 left
     (`98b7538e`), five rounds interleaved with #225's merge (`6b6d61e`,
     floor 1's last reading), seed 12345, 200 games, four seats, one thread;
     MTG Arena held about 1.5 cores throughout:

     | | decisions / game | CPU / game | per core-second | µs / decision | #225's tree, same sitting |
     |---|---:|---:|---:|---:|---|
     | `performance`, 4 seats | 359 | 17.6 ms | 20,350 | 49 | 23,830, 42 µs |
     | `stress`, 4 seats | 442 | 21.3 ms | 20,780 | 48 | 25,450, 39 µs |
     | **`performance`, Commander scale** | **480** | **31.1 ms** | **15,450** | 65 | 17,100, 58 µs |
     | `stress`, Commander scale | 713 | 39.7 ms | 17,950 | 56 | 18,780, 53 µs |

     **2.3 and 2.4 times the first reading** on `performance` (8,790 and
     6,420), and **worse per decision than #225's tree on every board**:
     +17% and +11% on `performance`, +22% and +5% on `stress`. The reason, on
     the Commander board: CL-1's table iterator reports no length, so the
     ordered lists regrow on every call (item 352), 7.2 points of CPU by a
     throwaway arm's sitting. The rest is the games: 21 cards joined
     `performance` after #225 (103 → 124), so these games run 69 turns where
     #225's ran 83. Callgrind over the 200 games reads 0.6734 M → 0.6906 M
     instructions a decision (+2.6%), the regrowth +62,000 and trigger
     dispatch +41,000 among the rows that moved, and the CPU rose about 8%
     more than the instructions did. `decision::ask`'s count stays the ratchet's;
     the agent is handed 9% fewer at Commander scale, the windows
     `ManaWindowStop` answers, and that count is floor 1's
     (`engineering-practices.md#the-floors`).

     **The census**, this item's counters read where they reach the agent:
     `fuzz_games --census` counts every prompt inside `ManaWindowStop` and
     changes no game. Every prompt that reaches the random agent is a
     decision, since `decision::ask` answers a one-answer prompt itself and only a
     seat that stops at every priority point is shown a `Pass`-only one. At Commander scale on `performance`, 437 of 480 a game:
     priority 167, mana windows 162, attacks 43, targets 23, blocks 21, the
     rest under 4 each. The mana window is still 37% of what an agent is
     handed (lever 5).

     **The contention read** (lever 7): CPU a game at 8 and 16 workers
     against one, and the wall-clock speed-up:

     | | 8 workers | 16 workers | #225's tree, 8 / 16 |
     |---|---|---|---|
     | `performance`, 4 seats | +42%, 5.37× | +122%, 6.71× | +41%, 5.55× / +129%, 6.62× |
     | `performance`, Commander scale | +36%, 5.76× | +112%, 7.08× | +33%, 5.94× / +114%, 6.83× |

     The 2026-09-15 reading of the first row was +31% and +90%, 6.0× and
     8.2×. Both trees read alike here, so the triggers track did not change
     how the engine scales; the gap to 2026-09-15 is this sitting's
     background load and games a third the size. Rank 1 for a batch still.

     **The levers, re-ranked by instruction share**: callgrind over the
     200-game Commander board at item 6's close (66.3 G instructions, 0.6906
     M a decision), inclusive, so they overlap. Largest first, each by the
     label it has above, or by its item if it is new:

     - **The layer walk**, 32.2%: `pass_into_memo` 27.9%, the frames
       dropped 3.6% (3.8 M through `Arc::drop_slow`). What the layer memo
       left; no lever above names it.
     - **Lever 3, the state-based check**, 28.4%, 7.7% of it item 352's
       regrowth and the rest the per-permanent questions.
     - **Lever 4, the priority candidates**, 19.4%: the pre-check.
     - **Lever 9, the replacement gather's sweep**, 17.2%, and 30.5% on the
       token board (item 354): last on 2026-09-15, first wherever the
       permanents grow. Its walk over permanents that cannot answer is item
       356, measured at −5.0% CPU here.
     - **Item 352, the ordered lists' regrowth**, 9.4% of the two lists'
       12.4% and 8.2%, measured at −6.3% instructions for about 25 lines:
       **first by return per line**. **Lever 6**, their sort, is the rest.
     - **Lever 5, the mana window**: `activatable_abilities_with` 10.9%, the
       window itself 7.6%.
     - **Trigger dispatch**, 8.8%: item 6's own cost, new on the list.
     - **The history**, 4.8% advancing it and 4.2% drafting its rows.
     - **CR 614.12's look-ahead**, 4.7%, and 13.7% on the token board.
     - **Item 353, the rejected targets' strings**, 4.1%.

     Lever 7, the allocator, is not an instruction row; lever 8's log
     window is built (item 42); `random_deck`'s 2.9% is the harness's.

     **Re-read 2026-10-30 after items 352 and 356 (PR #300)**, on an idle
     machine, five rounds interleaved with #299's merge (`b5028f30`), the
     Commander board, 437 decisions a game at the agent:

     | | µs / decision | one thread, by CPU · by the wall | 16-thread speed-up | loaded |
     |---|---:|---:|---:|---:|
     | `b5028f30` | 62.8 | 15,920 · 15,200 | 7.01× | 13,330 |
     | PR #300 | 54.6 | 18,320 · 17,410 | 6.97× | **15,180** |
     | token board, 50 a seat, `b5028f30` | 126.3 | — · 7,510 | 7.49× | 7,030 |
     | token board, 50 a seat, PR #300 | 109.0 | — · 8,640 | 7.26× | 7,840 |

     The token board at 1,000 games, three rounds, where 200 left the 16-thread
     run start-up-bound. #299's 11,900 was read with MTG Arena holding 1.5
     cores; `b5028f30`'s 13,330 here is that tree on an idle machine. The
     budget's board reads 0.7516 M → 0.6392 M instructions a decision
     (−14.95%). **The levers re-ranked**, inclusive on that board: the
     state-based check 29.6%; the priority candidates 22.0%, under them
     `activatable_abilities_with` 11.2%; `battlefield_ordered` 10.9%, its sort
     6.8% of it (lever 6) and the regrowth gone; **the replacement gather
     7.5%, from 17.2%**; `finish_grow` 5.9%, from 13.5%. The token board
     still fails floor 1 at 50 a seat (item 354).
     **Slotted:** Phase 10, profile-driven performance: the levers above
     not yet pulled; each spine close's readiness pass reads the ratchet
     again (`spine-phase-audit.md`).

139. **~~A retry re-prompt offers a list computed before the rejected action
     changed the board~~ ✅ CLOSED 2026-09-16 (A4h) — the enumeration moved
     inside the retry loop, so every priority prompt is built from the board it
     is asked about.** `run_priority_round` had built `all_candidates` once per
     priority window and re-offered it minus the `blacklist`; a rejected cast
     whose mana abilities stayed activated (CR 732.1, item 72) left the re-ask
     offering casts no enumeration of that board would. The blacklist filter
     stays — a fresh list can still hold the action that just failed — and the
     retry budget is taken from the first enumeration rather than re-derived,
     because a budget re-derived from a list the blacklist keeps shortening
     shrinks as it is spent. Item 41's test is what closes it, and it found a
     second mechanism of the same shape on the way (item 150).
     → `plans/archive/codebase-state-closed.md`; `fuzz-record.md`, the A4h block.

     **Reachability (2026-09-16):** closed — landed; 0 of 13,530 forked
     branches fail to replay across the test's 192-game sweep, against 119 on
     `main`.

140. **A prompt mid-round cannot be resumed: `consecutive_passes` and
     `current_priority` are loop locals, and `run_priority_round` starts
     every round at the active player.** So of a four-seat game's priority
     prompts only the round starts can be forked today — 972 of 2,799 on
     `stress`, 1,172 of 3,367 at Commander scale — and the 1,827 / 2,195
     mid-round prompts, each a seat's own decision point, cannot. Neither
     local is outcome-bearing by item 40's test: `priority_player` is already
     on `GameState`, and the passes so far are the turn-order distance from
     the round's first player to it (a player is asked at most once per
     round, in order). What is missing is an entry point, not state. The
     cleanup step's CR 514.3a re-loop is the other unforkable place — its
     priority loop is nested in `Game::run_turn`'s cleanup branch — at 0.05
     prompts a game.

     **Reachability (2026-09-15):** unreachable — nothing forks; the probe was
     a throwaway.

     **Sized:** deriving the pass count from the start seat item 365 builds,
     ~15 lines; a `Game` entry that finishes the
     current step from its priority loop rather than re-running the step's
     turn-based actions (the probe did it by hand: `run_priority_loop`,
     `advance_turn`, then `run_turn`), ~30 lines. The `blacklist` it once
     sized left the engine with item 193 (2026-10-02). Lands with the first
     fork-based harness, after item 139.

     **A4h (2026-09-16) left it two things.** `Game::resume_turn_at_priority`
     exists — `run_turn`'s step drainer takes a `resuming` flag, so a caller
     re-enters at a step's priority round without re-running CR 703.4's
     turn-based actions — and what this item adds is the *other* half of the
     probe's hand-rolled resume: a round that starts at a seat other than the
     active player. And the `blacklist` is no longer "probably": with the
     enumeration fixed and the blacklist left on the frame, 52 of 15,646
     forked branches still failed to replay, each one offered an action the
     original had filtered. It reads 0 today only because item 150 took the
     last action the oracle was offering back — so the first card whose
     activation fails for a reason `activatable_abilities` cannot read turns
     `tests/priority_fork_test.rs` red, and that is the signal this item is
     due rather than a regression in the card. **Item 193 (2026-10-02)** took
     the filter out of the engine, and the same signal now reads through the
     agent: a fork resumes the window without the re-ask's rejection, so the
     random agent can take again what the original skipped, where the board
     offers it again.

     **The harness boundary, which this item is half of (2026-09-25).** A
     research API wants `step(action) -> observation`, while this engine *asks*
     from inside rule resolution, down the `DecisionProvider` call stack. A
     harness bridges that inversion in two ways, and it needs both:
     - **Suspend the live stack at the prompt** (a thread or a coroutine per
       game). This works at every prompt, including the 424 inner asks of a
       Commander game's 692 decisions, and it is what self-play steps with. A
       suspended stack cannot be cloned, so it does not fork.
     - **Resume from `GameState` alone.** Item 40's invariant makes the state
       sufficient, and A4h's `resume_turn_at_priority` and this item add the
       entry points. This forks, which search needs, but only at priority
       prompts: round starts today, mid-round with this item, never at an
       inner ask.

     **The suspension mechanism decides the binding's cost.** A throwaway
     std-only probe (not committed) had each game's thread block on a channel
     at every prompt, with one policy thread answering:

     | host | one game, per round trip | 16 / 256 / 1,024 games, per decision |
     |---|---|---|
     | Windows 11, native | 0.63 µs | 1.1 / 1.3 / 1.7 µs |
     | Linux under WSL 2, a VM | 40.7 µs | 12.4 / 12.7 / 13.2 µs |

     Against 64 µs of engine CPU per Commander decision (floor 1's one-thread
     15,600), that is 1–3% on one host and 20–65% on the other. A thread's
     wake-up rides the host's scheduler, and virtualized hosts make it
     expensive; most cloud GPU nodes are VMs too. The alternatives:
     - **Stackful coroutines.** Each game runs on its own small stack, and the
       batch loop resumes it on the same worker thread with no kernel
       involved. Switches are tens of nanoseconds and do not depend on the
       host. The cost is one small dependency or a little platform assembly,
       plus `unsafe` code at the switch.
     - **`async`** would change the signature of every function between a
       prompt and the turn loop.
     - **A replay per step** re-simulates too much.
     - **An explicit state machine** would be a rewrite of the rules code.

     **The rest of the binding's cost is standard engineering**, and item 141's
     payload rule (ids and small enums, never an engine AST) already enables
     the hard part. The fixes:
     - an in-process native module, with no pipe per prompt;
     - observations and legal-action masks written into preallocated arrays,
       not JSON;
     - one call stepping N games, with the interpreter lock released;
     - forced prompts answered in-process by the middleware stack
       (`backlog.md` §2.22).

     EnvPool's 15× and item 141's 30–130 ms of RPC against a 51 ms game
     measure a naive binding, not this engine.

     **Proposed, not adopted: a binding floor** beside
     `engineering-practices.md#the-floors`'s three. A batched random policy, driven
     from Python, reaches at least 90% of the engine's own decisions per
     core-second, on bare metal and on a stock Linux VM. The benchmark ships
     with the binding, so a researcher can run it on their own hardware. The
     number is the owner's to set. The mechanism is chosen by a spike before
     Phase 10's design: real games through a channel-backed provider, against
     a coroutine prototype.
     **`pausing-at-a-decision`'s design (#306, 2026-11-01) builds it**: a
     round started at any seat with its passes derived is decision 3's (b),
     taken, so every priority prompt asked for the first time in its window is
     an anchor, a place a fork resumes from (`setup-architecture.md#7e-pausing-at-a-decision`).
     **The spike ran on 2026-11-26, and the mechanism is the stackful
     coroutine, `corosensei`** (the owner, 2026-11-28; that section's decision
     2, as amended): the same games as a direct run, no cost a question the
     probe could see, and a thread at 33 to 45 µs a question on a cloud
     machine. The binding floor is still proposed, not adopted.
     The design's probe found the agents' default stack asks 0–2 mid-round
     priority prompts a game, since the engine passes for a seat that can only
     pass; a person's seat, or an instant-speed agent's, asks mostly those.
     **Slotted:** `pausing-at-a-decision`, whose build after v0.5, with the AI
     harness, builds the round's entry point and CR 514.3a's re-loop.

141. **The `DecisionProvider` boundary, serialized: which fields, which
     crate, what it costs — and the `&GameState` parameter stays.** The wire
     surface is `Question` (25 variants) with the `Reask` handed beside it,
     `DecisionOption` (12 variants) and `PriorityAction` (4), plus the four
     methods' scalars; its transitive closure over the crate's own types is
     **36 types, 788 definition lines**, and the `EffectRecipient` the
     question asking for targets carried then is what drags most of it in — `ObjectOrPlayerFilter` →
     `ObjectFilter` → `Subtype` → `CreatureType` (303 lines),
     `PlaneswalkerType`, `PlanarType` — while ids are `Uuid` (`uuid`'s
     `serde` feature) and `usize`. The crate: `serde` with `derive` and
     `serde_json` or a binary codec; `serde` appears nowhere in the tree
     today. **What it costs on the straight-line path: nothing** — a derive
     generates code the in-process path never calls, and the compile-time
     price is the proc-macro crate once. **What it costs per prompt out of
     process is more than the engine**: 2,544 prompts a four-seat game ×
     (microseconds to encode a 100–500-byte prompt plus tens of microseconds
     of round trip) is 30–130 ms against a 51 ms game — which is why §4's
     batched boundary, forced-prompt suppression (item 138's lever 7) and an
     in-process binding are the harness's shape and per-prompt RPC is not.
     **The `&GameState` parameter.** §4 said the provider sees only a
     question; the trait hands every method the state, and two
     in-crate providers read it — `RandomDecisionProvider` for its tap
     preference and its X value, the CLI for display — while the decorators
     forward it. Out of process a provider cannot be handed it, so it is
     exactly the observation hook: the adapter at the boundary builds the
     observation from it through `backlog.md` §2.9's per-viewer query (§4
     consequence 3). Keeping it costs nothing, a reference; removing it is
     nine impls times four methods for no gain until that query exists.
     **Decided: keep.** One watch item rides with it — `roadmap-v2.md` §9's
     trait shape (a new method serializes too). The other was `backlog.md`
     §2.21's rule that every `Question` carries its subject, and it is
     enforced since A4j (2026-09-18): `referenced_object()` matches without a
     wildcard and `tests/question_referenced_object_test.rs` walks games, so a
     wire format has nothing left to enforce there.

     **The payload rule (the owner's review of PR #153, 2026-09-15).** A
     `Question` payload names things by id and by CR vocabulary — an
     `ObjectId`, a `PlayerId`, an `AbilityId`, a number, a `Zone`, a
     `CounterKind`, a `ManaCost` — and never embeds an engine AST: not an
     `EffectRecipient`, an `ObjectFilter`, an `Effect` or a `Cost` tree.
     Arms are cheap (item 68: appending a variant is O(1)); payload depth is
     what costs, because everything in a payload must be serialized,
     versioned and understood by every client, and an AST value drags its
     whole vocabulary with it. The closure was 36 types only because the
     question asking for targets carried an `EffectRecipient` (it holds
     `source` alone since it became `ChooseTargets` and
     `ChooseWithoutTargeting`, and the closure is not re-measured), which pulls in
     `ObjectOrPlayerFilter`, `ObjectFilter` and every subtype enum,
     `CreatureType`'s 303 lines included, and `DecisionOption::AlternativeCost`
     and `AdditionalCost` carry `Cost` trees the same way. What a client
     needs is not the filter but what the engine already computed from it:
     the options *are* the legality, the subject id says which card is
     asking, and a rendering says why — `referenced_object()` and `describe()` on
     `Question`, `backlog.md` §2.21's shape, with the CR rule number as
     the stable handle. **Context is not dropped; it moves from
     engine-private structure to engine-rendered facts.** A GUI opens its
     dialog on the variant, highlights the subject, makes the options
     clickable and reads the text; an agent encodes the variant, the subject
     id, the option ids and the bounds, and learns the semantics from which
     ids get offered, as it learns a card from its id. Anything a client
     wants *structured* about the rule is an oracle query, never a prompt
     field. The events are untouched: a visual effect keys on the performed
     stream — `ZoneChange` with its catchall-free `ZoneChangeAct` and its
     stamp's `EventCause`, `PlayerLost`, `Tapped`, `ManaAdded` — whose own closure is enum- and
     id-shaped by construction, and whose per-viewer projection is
     `backlog.md` §2.9's. The shape: keep the structured payload in-process
     (the decorators read `ManaCost`), add the two rendering methods so the
     engine owns the text, and have the boundary adapter send ids plus that
     rendering; the wire closure then shrinks from 36 types to the ids and a
     handful of enums, and §2.21's gate becomes a mechanical check on the
     two methods.

     **Reachability (2026-09-15):** unreachable — nothing serializes.

     **Shipped 2026-09-18 (A4j), amended in its review:** `referenced_object()`
     matched exhaustively over the 25 variants,
     `tests/question_referenced_object_test.rs` walking games plus one fixture per
     variant. Three payloads gained their id and `ChooseLegendToKeep` did not —
     CR 704.5j names no member, `backlog.md` §2.21 has the finding.
     **`describe()` was built and taken out** (the owner, 2026-09-18): a
     rule number riding on a decision is superfluous when the variant is
     the handle, and an engine-rendered line is not the context — the
     variant, its typed fields, the options and the bounds are, and only a
     text client consumes English. So the shape above is amended: the
     boundary adapter sends the variant, the subject id, the option ids
     and the bounds, and each client renders; `ui/cli.rs`'s `prompt_line`
     is that client's, exhaustive. The structured payload stays
     in-process. **Sized:** what remains is `#[derive(Serialize,
     Deserialize)]` on the ids and the vocabulary enums in the wire type,
     ~30 lines, with the harness's adapter (Phase 10); nothing before.
     **Slotted:** Phase 10, the harness's boundary adapter, which derives
     `Serialize` on the ids and vocabulary enums of the wire type.

142. **The panic surface, separated into engine and test — the separator is
     `plans/panic_surface.py`.** "341 `.unwrap()` in non-card `src/`"
     (handoff §2) counted the unit tests: `src` holds 59 `#[cfg(test)] mod
     tests` tails, 14,071 of its 60,631 lines. Split at the column-0 marker
     (plus one indented test-only fn in `costs.rs`), 2026-09-15:

     | | engine (44,342 lines) | harness (`src/bin`, 1,642) | unit-test tails (14,071) | `tests/` (32,907) |
     |---|---:|---:|---:|---:|
     | `panic!` | 7 | 0 | 10 | 12 |
     | `unreachable!` | 6 | 0 | 0 | 0 |
     | `.unwrap()` | 8 | 8 | 375 | 785 |
     | `.expect(` | 16 | 6 | 8 | 196 |
     | `assert!`, `assert_eq!`, `assert_ne!` | 23 | 0 | 1,596 | 2,794 |
     | `debug_assert*` (off in release) | 51 | 0 | 0 | 0 |

     **The engine's release-active surface is 60 sites, of four kinds.** 27
     are the provider contract — `decision/ask`'s four `*_at_decision_boundary` functions
     (13 asserts) and its eight "two or more candidates" caller assertions,
     plus `ScriptedDecisionProvider`'s expectation checks (5 `panic!`, 2
     asserts) — which a misbehaving provider trips and the engine cannot; 2
     are construction-time guards (`performance_pool` on a renamed card, a
     dual land's basic type); the 6 `unreachable!` and the 24 `unwrap` /
     `expect` each sit one line after the check that makes them so
     (`self.battlefield.get(&id).unwrap()` under a membership test,
     `stack.last()` under a non-empty check, the plan cursor under
     `phase_began`), and one `unwrap` is `autopilot/random.rs`'s own. None is a
     card-reachable panic by inspection, and 800 fuzz games on both pools at
     two and four seats reached none; `fuzz_games` already catches a panic
     per game (`catch_unwind`), so a training batch loses a game and not a
     batch, and `Game::run_turn`'s `Err` covers the engine's own refusals.
     The engine's real invariant surface is the 51 `debug_assert`s, and a
     debug fuzz run is the only thing that exercises them.

     **Re-read 2026-10-30 at item 6's close (PR #300).** A scout read 79,898
     lines and 76 sites against this baseline's 44,342 and 60 without
     checking that both counted alike. They did: the script, unchanged since
     `c53e4b81`, reproduces both at their trees, so the gap is growth plus a
     blind spot both runs shared, a site inside `#[cfg(debug_assertions)]`
     code or a `const` item counted as a release panic. With debug-only code
     in its own column (`514fc27a`): **60 sites in 44,314 engine lines on
     2026-09-15, and 71 in 81,519 now**, the surface up 18% where the engine
     grew 84%. Today's 71: 27 the provider contract, 33 guarded invariants
     (each one line after the check that makes it so), 4 lock poisoning, 2
     construction guards, 2 audit-only, 2 a table's `Index`, 1 a caller's
     contract. None is card-reachable by inspection, and the audited
     4,000-game smoke at seed 777 reached none.

     **Reachability (2026-10-30):** nothing owed — a record and its
     instrument; re-run the script at each spine close, and a surface that
     grows faster than the engine is the finding.

     **Sized:** none.
     **Slotted:** none — a record, re-read by `plans/panic_surface.py` at
     each spine close (`spine-phase-audit.md`).

143. **The clone at Commander scale, and memory per fork.** Handoff §4's
     table extended with the same method (2,000 clones a checkpoint, release,
     one thread) plus bytes and allocations per clone from a counting
     allocator; four 100-card decks at 40 life, `stress`, both seeds the
     original table used:

     | seed | turn | objects | on battlefield | events | µs / clone | KB / clone | allocs | µs, no log | KB, no log | allocs, no log |
     |---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
     | 12345 | 1 | 400 | 0 | 59 | 4.1 | 52 | 15 | 3.5 | 46 | 14 |
     | 12345 | 40 | 402 | 41 | 1,379 | 21.4 | 227 | 258 | 5.3 | 69 | 36 |
     | 12345 | 80 | 400 | 64 | 3,070 | 62.9 | 440 | 544 | 6.1 | 92 | 36 |
     | 12345 | 113 (over) | 100 | 16 | 5,040 | 124.6 | 786 | 1,662 | 3.8 | 89 | 22 |
     | 777 | 40 | 400 | 28 | 1,259 | 26.9 | 205 | 224 | 4.8 | 61 | 29 |
     | 777 | 88 (over) | 100 | 19 | 3,523 | 87.8 | 563 | 1,114 | 3.3 | 68 | 20 |

     The 60-card rows re-taken the same way, for the join to §4's table:
     four seats at turn 40, 28.0 µs with the log and 4.5 without (67 KB, 35
     allocations); two seats at turn 30, 34.4 and 3.2 (45 KB). **Reading.**
     The board costs a fork about a microsecond — 400 objects and 64
     permanents clone in 6 µs and 92 KB, against 4.5 µs and 67 KB at 60
     cards — and the game's length costs it a hundred: the log is the whole
     of the growth, 700 of 786 KB and 1,600 of 1,662 allocations at the end
     of a 113-turn game, which is item 42 measured. `GameState` is 1,536
     bytes inline; a no-log clone is 14–37 allocations, most of them the
     per-player zone `Vec`s and the object and battlefield maps. For a batch
     of a thousand straight-line games that is 90 MB of state and up to 800
     MB of log; for a search forking at every decision it is the difference
     between 5 µs and 125 µs a branch.

     **Reachability (2026-09-15):** reachable — not wrong; a cost, item 42's.

     **Sized:** item 42's window; nothing else — the no-log clone is already
     at the floor `Arc<CardData>` sets.

     **Extended at item 6's close (2026-10-29, the audit's readiness pass).**
     A clone holds no log since item 42's window and shares its stores since
     CL-1, so this close's row is the whole clone. Allocations and bytes are
     counted exactly by `clone_bound_test`'s allocator with the hash seed
     pinned; time is the median of five means of 2,000 clone-and-drops under
     the System allocator, three runs. The decisions are every prompt with
     two or more legal answers, by the engine's own predicates (the two clone
     instruments counted options until this pass, and read 10,268 of these
     10,675):

     | board | readings | allocations, worst | KB, worst | µs: median / worst, three runs |
     |---|---:|---:|---:|---|
     | the clone test's 24 Commander games, between turns | 192 | 36 | 6.2 | 1.21–1.25 / 1.70–1.83 |
     | the same games, at every decision | 10,675 | 39 | 6.6 | the 20 heaviest by bytes: 1.65–1.73 / 1.87–1.97 |
     | the token board, 25 / 50 / 100 Goblins a seat, 20 `performance` games each | 4,951 / 3,416 / 3,736 | 33 / 32 / 29 | 6.1 / 5.8 / 6.1 | at most 2.00 / 1.84 / 1.76 |
     | `clone_fixture_test`'s four boards | 4 | 14 | 8.7 | 0.55–0.62 at 200 permanents to 4.43–5.57 at 8,000 stacked triggers |

     **Reading.** The clone no longer grows with the turn count, the board or
     the tokens, only with the ids the game has minted (item 355): 400
     Goblins cost a clone less than the pooled board does, since the
     permanents sit in shared chunks and the games are shorter. Against this
     table's 2026-09-15 columns without the log, a clone between turns is 1.8
     µs where it was 3.3–6.1, at the same 14–36 allocations; the log's
     1,662 went with item 42. The instruments are in the tree since this
     pass: `clone_bound_test` and `clone_fixture_test` count every row in
     CI, the token board included, and their ignored tests time them
     (`spine-phase-audit.md`'s readiness pass).

What is *not* a ledger line: the 24 asks classified for the fork model are
`backlog.md` §2.22's table, beside the middleware census that will consume
them; item 69 is closed by the Commander-scale measurement and evicted; item
40's table row and item 41's status are corrected in place; and the
profile's recipe is `layers-architecture.md` §12's instrument paragraph and
`spine-phase-audit.md`'s readiness pass, not here, because it is a
procedure and not a migration.
     **Slotted:** none — a record of the Commander-scale clone table, which
     `spine-phase-audit.md`'s readiness pass extends at each close; item 6's
     row is above.

### Found by the post-RE audit's pass 4 review — the UUID review (2026-09-16)

**Asked by the owner on PR #154's review: how does `Uuid` get used, why are
v4 and v5 in one engine, and why do ids carry an outsized share of the
profile?** Read off the tree at 6e016d0. The answer is one item, and the
owner decided it the same day.

144. **~~`ObjectId` and `AbilityId` are v4 UUIDs, and the decision (the owner,
     2026-09-16) is to replace both with process-stable ids~~ ✅ CLOSED
     2026-09-16 (A4g, PR #158) — both are `u64` newtypes, the `uuid` crate is
     gone, and the id-keyed maps hash with a seeded one-line mix.** An
     `ObjectId` is stamped in `add_object` from the state's counter, beside
     CR 613.7d's timestamp; a printed `AbilityId` is derived in
     `CardDataBuilder::build` from the card name and the def's ordinal in one
     walk of the card, nested defs included, and the intrinsic site derives
     its own from the object and the land type over the integer. Both open
     questions decided: a granted ability keeps the id its def carries (the
     CR 113.10b test needs "printed + granted the same def = two instances of
     one ability"), and the two ids are newtypes. Callgrind at four seats on
     `stress`: 622.4 M → 380.7 M instructions a game (−38.8%), the `hash_one`
     row gone and `sip.rs` down to the frame's type sets; −37.3% native CPU
     per decision at four seats, −34.0% at two. The hasher is seeded per
     process from `MTGSIM_HASH_SEED`, CI's three runs use three seeds, and
     `fuzz_ab.py` seeds each round. The swap is not `IDENTICAL` to `main` on
     every board: six games in 800 diverge through one board — two Citanul
     Hierophants under one controller, whose two grants now share an id —
     which is item 149, the consequence of the per-definition id this item
     chose, and not the order leak the two-arm design was built to catch (the
     hasher arm is identical to the swap arm on every counter).
     → `plans/archive/codebase-state-closed.md`;
     `layers-architecture.md` §12, the second 2026-09-16 re-read;
     `fuzz-record.md`, the A4g block.

     **Reachability (2026-09-16):** closed — landed; the one answer-visible
     difference is item 149's, recorded with its games and its mechanism.

### Found by A4e — the decision counters (PR #155, 2026-09-16)

145. **~~Three asks still prompt when the answer is forced~~ ✅ FIXED
     2026-09-16 (PR #155, the same one), and CR 102.2 says a forced choice is
     not made.** Found by building item 138's counter,
     which had to decide per primitive what "two or more" means and so
     counted what the engine asks with one legal answer. At `performance`,
     four seats, 200 games: `choose_generic_mana_allocation` 4,738 forced
     prompts of 8,255 — the pool holds one type that can take what the pips
     leave, so the split is arithmetic, not a choice; `ask_choose_targets`
     and `ask_choose_without_targeting`, one function then,
     1,319 of 6,084 — one legal recipient and `min == max == 1`;
     `ask_assign_trample_damage` 11 of 34. **Thirty a game**, and
     the measurement found no fourth.

     **The shape of the fix is already in the file.** `ask_discard` returns
     the hand unasked when the count takes all of it, `order_scry_group`
     returns below two cards, and five asks assert two or more candidates and
     leave the single case to the caller. These three want the same guard,
     either at the caller or at the top of the ask — about 30 lines.

     **Why it was not deferred** (the owner, on PR #155's review): with
     `decisions` the numerator of a throughput metric, a prompt that produces no
     decision is CPU and a round trip spent against the ratchet itself — so
     "reachable, not wrong" was the wrong classification, and the fix rode in
     the PR that built the instrument rather than waiting behind it.

     **What shipped.** `decision::ask::who_answers_allocation` answers a split with one
     legal allocation — nothing left over the minimums, nothing spare under the
     maxima, or one bucket free — and the four `allocate` sites take its answer
     instead of prompting; `ask_choose_targets` returns a fixed count that
     takes none of the legal recipients or all of them, in `legal_selections`
     order for `ask_discard`'s stated reason. `allocate_at_decision_boundary` counts a
     decision off the same predicate, so the count cannot drift from what the
     callers skip.

     **It moves the RNG stream, and that is most of its cost.** Item 138's
     lever 10 is right about `pick_n` — a one-option shuffle draws nothing — but
     not about `allocate`: `RandomDecisionProvider::allocate` walks the remainder
     bucket by bucket drawing as it goes, so a forced allocation consumes draws
     and skipping it changes every later game. The consequences, all measured:
     the A/B is a three-arm sitting (`main`, counters-only, the fix) where the
     counters arm is `IDENTICAL` and the fix differs by construction; **40
     scripted tests across 8 files** encoded prompts that no longer happen and
     were migrated with it; and one four-seat `stress` game reaches the 200-turn
     cap where none did before — at `--max-turns 600` the longest is 234 turns
     and nothing hits the cap, so it is a long game and not a hang, RE-9's
     finding in another place.

     **What the migration is worth reading for.** Three of those tests used the
     *prompt count* as their instrument — `phase_rs`'s edict controls, "one
     choice of two, not two choices of one" — and a forced board now reads zero
     either way, so each got one more creature and the claim became provable
     again rather than vacuous. Two more were `should_panic` tests about the
     generic split's clamp (`codebase-state.md` 16c's reproducer): one is now
     the statement that the only payable split is *taken* and never offered, and
     the other needed a third mana so that a choice still exists for the clamp
     to refuse. **A fixture that scripts an answer is a record of what the engine
     asks**, which is why 40 of them moved and why none was deleted.

     **One middleware lost one job to it — the smallest of three.**
     `auto_payer::split_is_forced` is the same predicate `who_answers_allocation`
     applies one layer down, so `AutoPayer::allocate`'s forced branch is not
     reached from a game. It keeps `OrderCostReductions`, and it keeps the
     thing §3.4 built it for: never taking a split while the pool has surplus,
     which is what leaves `{U}{U}` up for Counterspell. Whether the dead branch
     retired was the census's — **retired 2026-09-18 (A4k, `backlog.md` §2.22
     row 2)**: the branch, `split_is_forced` and the bucket walk are gone with
     six tests, one test in (a forced split reaches the wrapped provider), and
     `AutoPayer` answers `OrderCostReductions` alone — for now: the census's
     review moved that answer into the engine too, as an elision (item 165),
     and the module goes with it; `cost-architecture.md` §3.4's note records
     both. The line
     worth keeping: **a prompt with one legal answer belongs to the engine, not
     to a middleware** — a decorator can only spare a round trip the engine had
     already decided to spend.

     **Reachability (2026-09-16):** closed — fixed.

     **Sized:** ~~~30 lines plus the A/B and the re-read~~ — built: ~60 lines of
     engine, ~340 of test migration, one `fuzz-record.md` block.

### Found by RF — the gather's zone leg (2026-09-16)

146. **The restriction sweep visits the battlefield alone — the gather's zone
     leg has no twin in `engine::restriction::predicate`.**
     `is_prohibited` sweeps `battlefield_ids_ordered` gated on
     `restriction_ability_sources`, which `register_static_effects` fills only
     for `Zone::Battlefield`, so a "can't" printed on a card off the
     battlefield is invisible to it. `layers-architecture.md` §13d decision 4
     named the card: **Abrupt Decay**'s "This spell can't be countered"
     (CR 113.6g), whose *zone* answer is already free from
     `functioning_zones`'s default arm — an instant's abilities function on
     the stack — and whose gate leg is not built. RF built the replacement
     half deliberately alone (`replacement-architecture.md` §9, Phase RF
     decision 2): the two sweeps read different ability bodies, and the
     summary's restriction legs stayed bools for that reason.

     **Reachability (2026-09-16):** unreachable — no registered card prints
     a restriction that functions off the battlefield. `cant-cast-play-or-activate`
     (`cant-effects-architecture.md`), where casting and countering
     restrictions land, is the natural home.

     **Sized:** RF's shape exactly — a `zone_restriction_ability_sources` set
     filled at the same three doors and retired at `cleanup_zone_state`, a leg
     in `is_prohibited` after the battlefield loop reading the effective list
     with `functions_in`, and `set_affects` already asks the zone; ~80 lines
     plus Abrupt Decay and a counter-it test. One difference from the
     gather's leg to keep: a spell on the stack asks its *own* "can't be
     countered", so the restriction leg must not skip a stack source the way
     the gather's skips the entering object — being countered is not
     entering.
     **Slotted:** `cant-cast-play-or-activate`, where casting and countering restrictions land, with a
     zone leg for `is_prohibited` and Abrupt Decay as its card.

147. **`hollow_hands` owes the tests that show a strip in hand turning off
     what functions there, and none of that exists yet.** The fixture
     ("Cards in hands lose all abilities", `phase_rf_cards.rs`) proves today
     that the gather's zone leg reads the effective list — a Colossus in hand
     under it is discarded like any card. What it will *also* have to turn
     off is every ability that functions from a hand: cycling and channel
     (CR 113.6j, activated from hand — `layers-architecture.md` §13d decision
     4's 113.6j row), and the evoke and madness families once `backlog.md`
     §2.3 lets a card be cast from anywhere but a hand's ordinary door.
     Raised at RF's review (2026-09-16).

     **Reachability (2026-10-23):** nothing owed by the engine — no
     hand-functioning ability exists to be stripped. A record for the build
     that lands the first.

     **Sized:** one test per keyword, ~30 lines each, in that keyword's own
     phase file, with this fixture as the negative: the ability is usable
     without Hollow Hands and not with it.
     **Slotted:** `permission-design`, at the card-homed triage (2026-10-23): an ability that
     functions from a hand (cycling, channel, CR 113.6j) is
     `permission-architecture.md`'s, so the build `permission-design` sizes for it adds the
     `hollow_hands` negative beside its first test.

148. **Exile is the one zone the Colossus family's tests do not move
     *from*, and the reason is a missing card.** The clause functions in
     exile (`ZoneSet::ALL`; `create_in_zone` and `arrive_in_zone` register
     there, and `test_the_candidate_set_follows_the_card_from_zone_to_zone`
     asserts the map holds an exiled Colossus), but no registered card moves
     a card from exile into a graveyard. Since RH-1 the move needs no new
     vocabulary: its act is `ZoneChangeAct::Put` and its cause
     `EventCause::Effect`. What the card brings is an `EffectPrimitive` that puts an
     object into its owner's graveyard, which none does today. Pull from
     Eternity — "put target face-up exiled card into its owner's graveyard"
     — is the card. Raised at RF's review (2026-09-16).

     **Reachability (2026-10-23):** unreachable — no registered card moves a
     card from exile to a graveyard.

     **Sized:** the card, its `EffectPrimitive` arm, and one test: a Colossus in exile under
     Pull from Eternity is shuffled into its owner's library instead. Phase 8.
     **Re-sized (2026-10-25, #293's intake):**
     "target face-up exiled card" is a target outside the battlefield and
     the stack, which no `ObjectOrPlayerFilter` arm selects and no registered card
     asks for; its surface is ~260–400 lines for exile alone, in targeting,
     castability and the target prompt. 15 printed cards target an exiled
     card and 1,286 a card in a graveyard (Scryfall, 2026-10-25), so the
     surface is built for both zones at once.
     **Slotted:** `ironworks-loop`, which builds graveyard targets (Scrap
     Trawler, Myr Retriever): the `EffectPrimitive` that puts an object into its
     owner's graveyard (`ZoneChangeAct::Put`, `EventCause::Effect`), with
     Pull from Eternity and the Colossus test, one in exile shuffled into its
     owner's library instead (the owner, at #293's review, 2026-10-25).

### Found by A4g — process-stable ids (PR #158, 2026-09-16)

149. **~~Two instances of one ability on one object are indistinguishable by
     id, and the mana window lists them once.~~ — ✅ CLOSED 2026-09-19 (TR-1).** — archived.
     `AbilityRef` gained `zone_change_epoch` and `instance` — the ordinal
     among same-id defs in effective-list order — as `triggers-architecture.md`
     §3.6 decided; `activate_ability` and the dispatcher both fill them. The
     `(ObjectId, AbilityId)` sites stayed a pair: they are the mana window's
     keys, and §3.6 says why a mana ability's two instances need no telling
     apart (`archive/triggers-architecture-landed.md`, TR-1 note 8).
     **Amended 2026-09-22 (the TR-1 review, theme E):** the ordinal is gone.
     A granted instance's `AbilityId` carries the granting row's `EffectId`
     (§3.6's provenance amendment), so the identity is `{ source, ability }`
     and each grant's instance keeps its id for as long as the grant lasts;
     the window dedupes on `AbilityId::definition()`, and so lists what it
     listed, and `LoseAbility` removes by definition.
     **Reachability (2026-09-19):** closed — TR-1.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 149".

### Found by A4h — item 41's fork test (2026-09-16)

150. **~~`activatable_abilities` never checked whether the ability had a legal
     target~~ ✅ CLOSED 2026-09-16 (A4h, the same PR) — it does now, the way
     `castable_spells` always has.** The enumeration checked costs and CR
     602.5d's timing and stopped, so an Equipment's equip ability was offered
     on a creatureless board, rejected by `activate_ability`'s CR 601.2c check,
     blacklisted — and the next enumeration offered it right back. CR 602.2b
     routes an activation through 601.2b–i, so 601.2c applies to an ability
     exactly as it does to a spell; an empty legal-choice set is provably
     illegal from a static read, which is what the oracle may filter on
     (`dp-middleware-and-candidate-enumeration.md` §2). `UpTo` is left in the
     list, because choosing zero targets is legal.

     **How it was found, and why it is recorded rather than folded into 139.**
     It is not a rules bug either — the games played were legal, the engine
     rejected what it could not do. It is the *second* way the offered list
     stopped being a function of the board, and item 139's fix could not reach
     it: with the enumeration fresh and this gap open, 52 of 15,646 forked
     branches still failed to replay. The blacklist was deciding the prompt,
     which is item 40's violation with a different owner. Two cards in the
     pools reach it, Bonesplitter and Cobbled Wings, and both are Equipment;
     the cost of leaving it was a re-ask loop that could only end at the retry
     budget, which is the diagnostic `engine/priority.rs` has printed since it
     was written.

     **Reachability (2026-09-16):** closed — landed; and the reason the fork
     test reads 0, which item 140 inherits.

     **The budget it spent:** the target check runs after the cost check for a
     reason — before it, the shipped arm read +7.2% µs/decision at two seats
     and +5.7% after, because `has_any_legal_choice` walks the battlefield and
     most abilities are unaffordable anyway. `fuzz-record.md`, the A4h block.

### Found by A4b — the rulings ledger (2026-09-17)

151. **The rulings gate is scoped, so 308 of the ledger's 330 rulings are
     outside it by construction.** `plans/check_rulings.py --check` fails on a
     ruling that no test names and no disposition answers — but only for a card
     that carries a `read` stamp, or whose `first_seen` is later than the
     ledger's `created`. Everything else is the backlog, which is 308 rulings
     over 93 cards today, 103 of them on 38 `PERFORMANCE_POOL` cards.

     **Why it is scoped rather than armed.** A gate that failed on all 330 the
     day it landed is a gate nobody could pass, so it would have been turned
     off or worked around within a PR or two; `specdb owed` has the same shape
     for the same reason (`engineering-practices.md#the-spec-database`). The forward half
     needs no scoping and has none: a card registered from here on is in scope
     the moment `--fetch` sees it, which is what makes `engineering-practices.md#rulings` a rule rather than
     a habit.

     **Reachability (2026-09-17):** reachable but not wrong today — nothing in
     the engine is wrong because of this; what it means is that **the pool
     carries 103 unread claims about its own behaviour**, each one written by
     the people who adjudicate the game, and item 82 is the standing evidence
     that reading them finds live bugs. The debt is unread rulings, not
     unimplemented rules.

     **And the scope rule froze it.** A card registered from here on has a
     `first_seen` later than the ledger's `created`, so it is in scope from
     the moment `--fetch` sees it and its rulings are answered in the pull
     request that registers it. **Nothing new joins the backlog** — the 308 is
     exactly the rulings on the 93 cards that predate the ledger, and it only
     shrinks, apart from drift adding one to a card nobody has read yet. That
     weakens the urgency `engineering-practices.md#the-ledger-and-its-gate` was written with
     ("the last point at which the retroactive half is a sitting rather than a
     project, since the registry only grows"): the registry still only grows,
     but the backlog no longer grows with it.

     **Sized:** a sitting per tranche, not a phase. A4b's own head — three
     pooled cards, 22 rulings — came to ten new tests, five annotations on
     tests that already existed and nine dispositions. At 22 rulings a sitting
     the remaining **pooled 103 is about five** and the whole 308 is about
     fourteen, so the off-pool 205 is two thirds of the work on cards no
     measurement walks. **Scheduled by the owner 2026-09-17** (row A4b's
     record, `plans/archive/roadmap-v2-landed.md`): the pooled 103 takes a
     slot between phases whenever one is
     free, no deadline, and the off-pool 205 is not scheduled at all. Between
     phases rather than inside one because a bug this finds in a pooled card
     is an engine fix that moves the random agent's stream and owes its own
     A/B — the argument §3.4a used for A4b's own slot, and the reason the
     off-pool half can wait indefinitely: a card no measurement walks cannot
     make a measurement wrong. `python plans/check_rulings.py --queue` is the
     list; it is deliberately not copied into this file, because a list that
     is both generated and transcribed goes stale in the transcription.
     **Slotted:** `rulings-for-every-card`, every registered card's rulings each linked to a passing
     test, which reads the pooled 103 and the off-pool 205 unread rulings.

### Found by A4i — several instances of "target" (2026-09-17)

Trace page: `plans/traces/a4i-a-target-belongs-to-an-instance.html` — three
boards read by read, written at the review because two of its questions (why a
resolution needs CR 601.2c's instance cursor, and how "another target" stacks)
are ones the diff cannot answer.

**The review's nine themes, and where each went.** The handoff file was deleted
with A4n (2026-09-18) under its own eviction contract, so this is the index.
**A** (names), **D** (the n−1 coverage boundary), **F** (`check_string_literals.py`)
and **G** (the trace page above) closed inside A4i's own PR — cc1b4d9, c731e55,
22a7d6f. **B** is items 157 and 158, with item 154 amended. **C** landed three of
four items (3ea4cb5; `fuzz-record.md`'s A4i block) and **withdrew the fourth after
building it** — `targeting.rs`'s `FilterIdentity` carries why, because that is
where someone would try it again. **E** is `backlog.md` §2.33. **H** and **I.2**
are row A4n, whose record in `plans/archive/roadmap-v2-landed.md` carries the
measurement and the three riders —
closed 2026-09-18, with the third rider split out as row A4q.
**I.1** is items 159 and 160, closed by A4o and A4p. **I.3** amended item 155 in
place.

152. **~~Skullcrack's three damage never landed when the card was cast.~~**
     **Fixed by the instance walk, 2026-09-17.** *"Players can't gain life this
     turn. Damage can't be prevented this turn. Skullcrack deals 3 damage to
     target player or planeswalker."* Three atoms, the first two
     `EffectRecipient::Controller`, and the pre-A4i rule took a `Sequence`'s
     **first** atom's recipient as the whole spell's — so the spell announced
     no target, `chosen_targets` stayed empty, and the damage atom read an
     empty list. Cast from hand, Skullcrack did its two restrictions and
     nothing else.

     **Reachability (2026-09-18):** closed — fixed 2026-09-17 and covered by
     `phase_a4i_integration_test.rs`. Dated here because the strike-through
     alone sat too far into the item for `check_state_of_play.py` to read, so
     the board counted a closed item as a claim with no verdict.

     **How it survived RE-3 and three phases after it.** Every Skullcrack test
     stages a `ResolutionContext` with the target written in by hand, which
     proves the resolution reads a target and says nothing about whether
     CR 601.2c ever asked for one. A fixture that writes the answer cannot
     check the question. The regression
     (`skullcrack_cast_from_hand_deals_its_three_damage`) casts from hand for
     exactly that reason, and was shown to fail at `main` (aafb79a) first.

     **How it was found:** A4i's A/B. `performance` came out `IDENTICAL` and
     `stress` did not, on the same 161-card pool — so a registered, unpooled
     card was playing differently. The probe that named it compared the old
     first-atom derivation against `effect_instances` for every registered
     card; Skullcrack was the only pre-A4i card where they disagreed.

     **Reachability (2026-09-17):** was reachable and wrong; closed. The class
     is not: any card whose targeting atom is not the first in its sequence had
     the same defect, and the probe says Skullcrack was the only one registered.

153. **~~`effect_instances` walks `Instruction` and `Sequence` and nothing else, so a
     modal spell would announce the targets of modes nobody chose.~~ — ✅
     CLOSED 2026-11-07 (`modes-chosen-and-resolved`).** — archived. Each `Mode`
     keeps its own instance list, read off its effect as the mode is made, and
     the announcement reads the chosen modes' after the effect's own.
     **Reachability (2026-11-07):** closed — `modes-chosen-and-resolved`.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 153".

154. **~~`ObjectFilter::OtherThanInstance` is only asked of a `Permanent` filter, so "another target" over `ObjectOrPlayerFilter::Any` or `Player` is not expressible.~~ — ✅ CLOSED 2026-11-07 (`mode-rules-and-costs`).** — archived.
     "Another target" is `ObjectOrPlayerFilter::Another` over any filter (Arc
     Trail), and "each mode must target a different player" a rule of the
     modal node (Vindictive Lich).
     **Reachability (2026-11-07):** closed — `mode-rules-and-costs`.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 154".

155. **`every_instance_has_a_choice` feeds instances forward greedily, which
     is exact for the shapes that print and not in general.** An "another
     target" chain reuses one filter, so counting the candidates that pass it
     and subtracting the ones already taken is the answer a bipartite matching
     would give. A card whose instances carried *different* filters **and**
     excluded each other could be told it cannot be cast when a different
     assignment would work.

     **Reachability (2026-10-23):** unreachable — no registered card prints a
     later "another target" clause narrower than the one it excludes, and the
     failure is conservative (a cast refused, never an illegal one allowed).
     The fix is Hopcroft–Karp over at most a handful of instances, small but a
     different kind of code from what is there.

     **Sharpened at the audit (2026-09-17): the condition is monotone widening,
     not one filter.** Greedy is exact as long as no later clause is *narrower*
     than an earlier clause it excludes. The shape that fails is "target
     creature" followed by "another target creature you control" on a board
     where the caster's only creature is first in timestamp order: greedy takes
     it for the first clause and finds nothing for the second, when swapping
     would work. `o:/target creature[^.]*another target creature you control/`
     returns one card, Combine Guildmage, and it reuses one filter — so the
     reachability line above stands. This is the sentence a card author checks
     a new "another target" card against.
     **Slotted:** `resolution-recipients-and-amounts` builds it (the card-homed triage, 2026-10-23):
     castability asks for an assignment of every instance at once (CR 601.2c),
     so a later clause narrower than one it excludes is not refused, with a
     fixture "target creature" then "another target creature you control" on
     the board above.
     **A second greedy site (2026-11-07):** "each mode must target a
     different player" (`oracle::modes::players_can_differ`) gives each
     mode's player targets the first free players in printed order; two modes
     with different player filters, each able to take the other's player,
     are the same shape, and the same assignment answers both.

156. **~~The rulings gate has a same-day blind spot.~~ — ✅ CLOSED 2026-10-09
     (PR #238).** — archived.
     Spent: reachable once, on the ledger's creation day, and `created` never
     moves (`plans/check_rulings.py`).
     **Reachability (2026-10-09):** closed — PR #238.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 156".

157. **CR 601.2c's "must be chosen as a target" is unimplemented, and it is the
     third hat of the CR's only combinatorial-optimum rule.**

     > If any effects say that an object or player must be chosen as a target,
     > the player chooses targets so that they obey the **maximum possible
     > number** of such effects without violating any rules or effects that say
     > that an object or player can't be chosen as a target.

     **The whole CR has three sites for that phrase**, surveyed 2026-09-17:
     **508.1d** (attack requirements), **509.1c** (block requirements) and
     **601.2c** (targeting requirements). There is no fourth. The first two are
     `combat-requirements`'s, already sized as the NP-hard one with a bounded-exact search and a
     cap (`cant-effects-architecture.md` §4.2); this is the third and it is
     unowned.

     **It is much the smallest of the three.** Combat searches every creature a
     player controls crossed with attack/block assignments; targeting searches
     one spell's instances — one to four on every printed card — crossed with
     each instance's legal candidates. Same algorithm, and `combat-requirements`'s cap covers it.

     **Not to be confused with "as many as possible"** (CR 101.3, 701.17b,
     701.23d, the 601.2h discard example), which is a *clamp* rather than an
     optimization and is already implemented — `EffectPrimitive::Mill`,
     `sacrifice_of_choice`'s `count.min(candidates.len())`. Nothing in that
     family needs a search.

     **Reachability (2026-09-17): unreachable, and no printed card produces
     one.** `o:"must be chosen"` and `o:"chosen as a target"` return nothing;
     `o:/target.{0,20}if able/` returns four and all four are *combat*
     requirements (Dulcet Sirens, Hunt Down, Ravener, Rimehorn Aurochs), which
     are 508.1d/509.1c's. So this is a CR-stated facility with no printed
     producer, which by the RE-5 rule (`engineering-practices.md#gaps-a-phase-finds`) is owed
     with a fixture test and this line, never "nothing owed".

     **Sized:** small, and it belongs with `combat-requirements` rather than alone — the search,
     the cap and the "requirements versus restrictions" split are the same code.
     What is A4i-specific is that the announcement loop has to hand the solver
     all the instances at once instead of deciding them one at a time, which is
     ~40 lines at the `announce_targets` seam. Until then the greedy loop is
     exact, because the set of requirements is empty.
     **Slotted:** `combat-requirements`, whose bounded-exact requirement search and cap answer
     CR 601.2c's targeting requirements beside 508.1d and 509.1c.

158. **"Different from that one" has three axes and the engine expresses one.**
     A4i's `ObjectFilter::OtherThanInstance` is distinctness *across instances of
     one object* — Incremental Growth's "another target creature". Two more
     populations want the same idea on different axes and neither is reachable:

     - **Across modes of one object**, 8 cards: *"Each mode must target a
       different player"* — Balor, Chaos Balor, Casey & Raph, Donnie & April,
       Mikey & Mona and kin. This is item 154's gap (the exclusion is an
       `ObjectFilter` leaf and `ObjectOrPlayerFilter::Player` carries none) plus modal
       spells (`backlog.md` §2.7). **Item 154 said this gap had no named
       customer; it has these eight.**
     - **Across separate stack objects**, 13 cards: *"Each copy targets a
       different one of those creatures"* — Precursor Golem, Zada, Ink-Treader
       Nephilim, Mirrorwing Dragon, Radiate, Agrus Kos, Beamsplitter Mage,
       Exterminator Magmarch, Feather, Frontline Heroism, Ivy, Radiant Performer,
       Zevlor. The constraint is written by the card as the copies are created,
       not by CR 601.2c as one spell is announced, so it is
       `copy-effects-architecture.md`'s and not this one's.

     **Reachability (2026-11-07):** unreachable for the copy axis — nothing
     copies a spell. The across-instances axis is `ObjectOrPlayerFilter::Another`
     and the across-modes axis `ModeRules::each_mode_targets_a_different_player`
     since `mode-rules-and-costs` (item 154, Vindictive Lich registered), so one
     axis of three is left.

     **Sized:** the copy axis is CV's and is sized there.
     **Slotted:** `spell-copies`, whose CR 707.10d/e per-target copies carry the copy
     axis; the modal axis closed with item 154 (2026-11-07).

159. **~~`ObjectOrPlayerFilter::Spell` accepts an activated ability on the stack,
     and `EffectPrimitive::CounterSpell` then puts the ephemeral ability object into
     a graveyard as a card~~ ✅ CLOSED 2026-09-18 (A4o, PR #163) — the filter
     asks `is_spell_on_stack`, at all three sites.** CR 112.1's "a spell is a
     card on the stack", asked of the `StackEntry` rather than of stack
     membership, by the validator, the count arm and the enumeration arm; the
     sibling `DamageSource` arms, which already carried three inline copies of
     the same predicate, call the one function now. **It was live in the
     measured games:** `main` countered 26 ability objects into graveyards
     across the four A/B arms — Chainbreaker, Bonesplitter, Merfolk
     Thaumaturgist, Samite Healer, Mind Stone, Words of Worship, Deep Water,
     Circle of Protection: Red, Aggravated Assault — and the fixed arm none.
     **A6 inherits the fix and should keep the shape it rests on:** a
     triggered ability on the stack will be the same ephemeral object with
     `is_spell: false`, so "counter target spell" cannot name one as long as
     that stays true, and the complement filter Stifle's class wants
     (`EffectPrimitive::CounterAbility`, built, no registered card) negates exactly
     this predicate.
     → `plans/archive/codebase-state-closed.md`;
     `fuzz-record.md`, the A4o block.

     **Reachability (2026-09-18):** closed — landed; the stream moved, and
     every diverging game in all four A/B arms is one where this filter's
     answer changed.

160. **~~The `Player` and `Any` selection arms count and offer seats that
     have left the game~~ ✅ CLOSED 2026-09-18 (A4p, PR #164) — the player
     iterator and both count arms ask `in_game`, and `validate_any_target`
     asks it too.** CR 800.4a, at the three sites the item named: the
     enumeration's `players()` closure, which feeds the `Player` and `Any`
     arms alike; `has_legal_choices`' two arms, which now count seats rather
     than the vector; and the "any target" validator, which had no CR 800.4a
     check at all while its `Player` sibling had one — so that sibling's
     comment, "not offered at CR 601.2c", is true now rather than aspirational.
     **It was live in the measured games:** at four seats `main` resolved 11
     Lightning Bolts against a player who had left, over 11 games of the 400
     the A/B dumped, and the fixed arm none.
     → `plans/archive/codebase-state-closed.md`;
     `fuzz-record.md`, the A4p block.

     **Reachability (2026-09-18):** closed — landed; the stream moved at four
     seats on both pools and at neither pool at two, and every diverging game
     is one where the offer list changed.

### Found by A4k — the middleware census (2026-09-18)

**The census is `backlog.md` §2.22**, rewritten this day: three rules, nine
rows sized and sequenced, five things named as not rows. What is recorded here
is the debt — one line per middleware the census names and defers, so the
target system's prerequisites are where this section's readers look for them.
Items 72 (CR 732.1's reversal), 84 (the two combat helpers) and 145 (the
payer's dead branch) are updated in place; the one code change, the payer's
forced branch retired, is recorded on item 145. **Amended the same day at the
owner's review of PR #169**, and the items below carry the amended shape: an
answer that cannot change the game is the engine's to elide, so the payer's
remaining prompt moves into the engine (item 165) and no decorator is
"answer-preserving"; full control is a switch above the stack, not a handle in
each decorator (item 161); the solver's preference is the client's in the
client's own shape, and the solver owns both payment prompts (item 162); the
reversal is two options, keep or reverse all, by a clone (items 72, 163). One
thing the census read on the way and did not fix, because the ticket touched
no engine file but the payer: `decision/ask.rs`'s module doc, `who_answers_allocation`'s
doc and item 145 cite "CR 102.2" for "a forced choice is not made", and in
`tmnt.txt` 102.2 is the two-player-opponent rule — the CR states the general
form nowhere, and the anchors the tree actually rests on are CR 616.1's "two
or more" and 601.2f's "if multiple". A comment fix, next time a hand is in
the file.

161. **~~Full control and auto-yield — sized, sequenced, not built.~~ — ✅
     CLOSED 2026-09-30 (A6j).** — archived. `autopilot::full_control` and
     `autopilot::auto_yield`, stacked on a person's seat; under full control
     the seat also stops at every priority point.
     **Reachability (2026-09-30):** closed — A6j.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 161".

162. **The tap solver's two halves — the matching and its two customers.**
     §2.18's oracle half is a bipartite matching from the pips
     `remaining_cost_after_pool` still owes to the mana abilities
     `available_mana_sources` offers, in `oracle/`; the decorator picks in CR
     601.2g's window while the component is uncovered, disjoint from
     `ManaWindowStop`'s predicate, **and answers `ChooseManaTypesToPayGeneric` when
     the pool has surplus**, since one preference decides both. The second
     customer is `castable_spells`' affordability, exact on the registered
     cards since MA-1 (#225): `oracle::mana_supply`'s Hall's-condition check
     (`ManaSupply::covers`, through `mana_payable`) replaced
     `find_mana_sources`' greedy overapproximation, whose over-offers were the
     CR 732.1 rewinds A4h made the retry loop state-dependent for (item 139)
     and the enumeration lever 4 priced at 19.2% (item 138). **The Arena
     problem is the preference, not the matching, and the preference is the
     client's in the client's own shape**: the framework owes possibility —
     any client-side intent maps onto the matching's (source, type) edges, so
     a per-type spend-or-keep setting a GUI might draw does — and sets no
     default from an example; a seat that supplies none gets the random
     agent's measured least-flexible-first policy.

     **Reachability (2026-10-05):** reachable — not wrong in any game: the
     offer is exact since MA-1 (#225). "Actions reversed" fell from 22.4 a
     game to 0.0 on `close_out.py`'s board; with Krark-Clan Ironworks and
     Doubling Cube pooled it reads 2.3, and each of the 64 reversals read in
     traces is a payment the random agent did not make, none an offer no
     payment covers (item 214). What is left is the solver, a person's seat's
     convenience (`mana-payment-solver`), and what the check does not read yet, item 213,
     unreachable on the registered cards.

     **Sized:** the matching ~150–250 lines with tests, its own oracle PR any
     time — **and that number is the plain bipartite case**, the one row with
     algorithmic legwork (§2.22, rows 6 and 7): amounts as capacities, since
     `available_mana_sources` drops them today and the check refuses hybrid
     (`find_mana_sources` did too, before MA-1), so a flow rather than a matching; mana-spending filter
     chains out of scope and left to the window; a property test that every
     covering set is one `ManaPool::pay` accepts (16c's class); re-derive
     against a written algorithm before scheduling. The affordability customer landed in MA-1 (#225), its rewinds
     read on `fuzz_games`' "Actions reversed"; the decorator ~60 lines after item 161,
     human under the toggle, a harness flag off by default, read in its A/B as
     `Decisions` falling with the engine no faster. §2.22 rows 6 and 7.

     **Found by the dev GUI's spike (2026-09-30): why the offer is loose, and
     what the matching must not repeat.** `available_mana_sources` lists a
     source per mana ability (`oracle/mana_helpers.rs:102–124`), so one
     untapped Everywhere is five sources though its five abilities share one
     `{T}`, and `find_mana_sources`' greedy count pays `{3}{G}` from it. At
     seed 33, one Everywhere in play offered every spell in the hand and one
     was affordable; the performance pool deals Everywheres into every deck,
     so a human sees it most turns. A matching from pips to *abilities*
     overcounts the same way: its other side has to be one capacity per cost
     the abilities share (a permanent's tap), each ability an edge into it.
     Removing a permanent's other sources after the greedy takes one is not
     the fix: greedy then under-offers ({W}{U} from a W/U dual and a W-only
     land), which hides a castable spell — worse for a human than a rewind.

     **The owner's direction (2026-09-30, at #202's review).**
     - **Slotted:** it waits for the payment alphabet (`hybrid-and-phyrexian-payment`,
       `cost-architecture.md`) and for item 33's mana-provenance design, and
       is designed in one session with them at item 33's slot, before Phase
       8. No payment path pays hybrid, mono-hybrid or Phyrexian mana yet,
       which is why Mirrorweave is registered as `{2}{W}{U}`; `{S}` and
       restricted mana need each unit's source.
     - **The preference, by default: keep as many spells castable as
       possible.** That covers what colors cannot say: Counterspell needs
       two blue, a dual land keeps two colors, and Cavern of Souls' mana
       casts only one creature type. A five-color wheel the player toggles
       is the override. The order: toggled colors first, then the most
       spells castable, then the least flexible land tapped first. This is
       the default the entry's first paragraph left to each client, now set
       for a person's seat; least-flexible-first stays, as the last tiebreak.
     - **Its cost.** Comparing payments by what stays castable runs once
       per payment, on a person's seat; the check at every priority point
       only asks whether any payment exists. Performance is the session's
       first measurement.

     **Found by SU-7 (2026-10-05): the affordability check errs both ways,
     and the owner pulled its design forward.** SU-7's click script met the
     over-offer on the review board itself: one Everywhere offers Grizzly
     Bears' {1}{G} on `main.scenario`. The same greedy count also
     under-offers, which `legality.rs`'s header calls a bug: Sol Ring's
     {C}{C} counts once, and nothing it reads knows RE-9's replacements on
     mana (Mana Reflection doubles, Nyxbloom Ancient triples, Pale Moon and
     Deep Water change the type) or TR-1's triggered mana ability (Wild
     Growth's extra {G}). Doubling Cube's and Krark-Clan Ironworks' mana
     costs mana or a sacrifice, which no matching decides. **Slotted (the
     owner, 2026-10-05, at SU-7):** a design doc is the next PR after SU-7,
     reviewed before any build. It surveys every payment family the CR and
     the cards have (convoke, delve, improvise, hybrid, Phyrexian, snow,
     restricted mana, filters, sources fed by sacrifices, mana replacements,
     triggered mana), says which fit which algorithm, and prices each on the
     priority question, where the candidate list is 18.6% of a close-out
     run's instructions and the source scan 13% (SU-6's engine arm). The
     owner asked whether convoke and delve retrofit easily; that is the
     survey's to show, not this entry's to assume. SU-7's checks call
     `find_mana_sources` from one place each (`can_cast`,
     `can_afford_ability_costs`), so the new check lands there.

     **What item 212's census settles for this design (2026-10-05).** The
     counts and queries are in `plans/references/cast-census.md` §12.
     - **Production this design now owns** (the owner, at the census's
       review). One mana of any color: 380 Commander-legal cards print it,
       and 347 more make a Treasure (`backlog.md` §2.19). Painland riders:
       129 mana abilities `resolve_mana_effect` cannot resolve. "The chosen
       color": 32, reading `backlog.md` §2.2's as-enters record, which has no
       owner, so this design builds the record's mana half or names its slot.
       "Could produce" (CR 106.7): 14. This design sets their build slots,
       before C.
     - **What the check misreads.** It counts one mana for several (156
       abilities) and each listed type as a source of its own (381). It
       skips a variable amount (60) and the doubled pool (1). It skips a
       source whose cost is mana unless the pool already holds that cost
       (175). It counts a sacrifice as free, the sacrificed source included
       (143), and restricted mana as unrestricted (153). Triggered mana (19
       cards) and its replacements (10) go unread.
     - **X is never offered.** `ManaPool::can_pay` and `find_mana_sources`
       refuse `{X}`, so the 527 cards with X in their mana cost are
       `ManaShort` at every priority question. No registered card has one.
     - **This design owns two more things:** payment by permanents or cards
       (convoke 104, improvise 23, delve 28, assist 16, offering 6, waterbend
       28), and the why of `ManaAbilityWindow`, `ChooseXValue` and
       `ChooseManaTypesToPayGeneric` (`setup-architecture.md` §7c).

     The design prices each family on the priority question. The census
     counted them and measured nothing.

     **Designed (2026-10-05): `plans/mana-architecture.md`, #224, a draft
     for review.** One inventory a priority point, taken at the first card
     or ability that reaches the mana check, read by Hall's condition over
     pip types: exact where each mana's type is its own choice, about 100
     instructions a cost, and the shapes where it is not enumerated below a
     cap. Measured on `close_out.py`'s board: 30.3K instructions a decision
     against today's 45.6K, because the inventory is taken 17,906 times
     where today's scan runs 39,617. The build is MA-1 to `mana-payment-solver` (§6): MA-1
     is this item's offer, with the rewind counter first, and `mana-payment-solver` its
     solver. The six decisions the design was briefed with, and the route,
     are its §7; the owner took every recommendation at #224's review
     (2026-10-05).

     **The offer customer landed (2026-10-05): MA-1, #225.**
     `oracle::mana_supply` takes the inventory once a priority point and
     answers by Hall's condition; `find_mana_sources` is gone, and CR
     601.2g's window offers what the check counts, Doubling Cube included,
     reading its options once a window. Four things the design did not have,
     each in `mana-architecture.md`'s MA-1 stub: retypes are read (§3.4's
     claim that ignoring one only over-offers was wrong: a Forest under Deep
     Water makes {U}); the Cube is a transform of the demand rather than an
     enumeration; what Ironworks sacrifices after the Cube's doubling pays
     undoubled; and the random agent's window view reads each ability's
     production on the board, without which it declined windows a payment
     covered (Wild Growth's {G}). The solver customer is `mana-payment-solver`'s. Trace page:
     `plans/traces/ma-1-a-payment-is-a-matching-not-a-count.html`.

163. **~~CR 603.3b's ordering prompt, classified before it exists — and the
     reversal's shape settled beside it.~~ — ✅ CLOSED 2026-10-22 (PR #269,
     TR-7).** — archived.
     Both halves of the ordering are built: the engine declines to ask when
     every order leaves the same game (TR-1, TR-2b), and `autopilot::AutoOrderTriggers`
     answers the rest in the order offered on a person's seat, under full
     control's toggle (TR-7). CR 732.1's reversal is item 72's, slotted to `ironworks-loop`.
     **Reachability (2026-10-22):** closed — PR #269.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 163".

164. **~~The `[Pass]`-only priority prompt is still asked of the provider.~~
     — ✅ CLOSED 2026-09-30 (A6j).** — archived. `run_priority_round` takes
     `Pass` when the list is `[Pass]` alone, unless the seat's `ClientPreferences`
     says it stops at every priority point, as a person in full control does;
     the dev GUI's one-answer shortcut went with it.
     **Reachability (2026-09-30):** closed — A6j.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 164".

165. **~~CR 601.2f's ordering prompt is answered by a decorator where the engine
     should not ask.~~ — ✅ CLOSED 2026-11-06 (`orders-the-cr-hands-a-player`).** — archived.
     The guard is `reduction_order_can_change_total`, `ui/auto_payer.rs` is gone,
     and a person's stack is `ManaWindowStop` alone.
     **Reachability (2026-11-06):** closed — `orders-the-cr-hands-a-player`.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 165".

- Every new forward-looking stub, TODO, or half-wired abstraction gets a line here at commit time — unless its fix is under about thirty lines with a fixture, in which case it is fixed instead; the rule is at the head of this section, "What does not belong here".
- When a migration is completed, strike the line (keep it visible in history for a few revisions, then remove).
- Migrations that are substantial enough to warrant ticketing get a link from here to their ticket; tiny migrations are just done inline.


### Found by A4c — the trace sink (2026-09-18)

**The sink is `mtgsim/src/state/trace.rs`; the record is its module doc and
`tests/trace_sink_test.rs`; what the row did not predict is in row A4c's
record, `plans/archive/roadmap-v2-landed.md`.** One thing is owed, by decision 6:

166. **The two-version trace diff — the artifact item 5 called higher-value,
     shaped for and not built.** One board through two engine builds, compared
     record by record: what `plans/fuzz_ab.py` does for counters and a human
     cannot do by hand. Out of A4c because nothing it would compare exists
     twice yet; the format is ready for it — one record per line,
     process-stable ids (A4g), `seq` and `branch` as the join keys, and a
     `game` header carrying the seed and the build's commit (`stamp_commit.rs`, so a
     binary copied aside for a sitting says what it was built from). What the
     format does not settle is the alignment: once one arm writes a record the
     other does not (a `layer_walk` the memo answered on one side), `seq`
     drifts, and the diff has to pair `batch` records by their proposals the
     way `diff` pairs lines — which is the whole of the tool.

     **Reachability (2026-09-18):** nothing owed to correctness — tooling.

     **Sized:** ~150 lines of Python beside `plans/trace_spine.py`, aligning on
     `batch` records and reporting the first `pipeline` or `decision` that
     differs; its first customer is the next stream-moving PR's A/B, which
     today attributes a divergence by hand (`fuzz-record.md`, A4h's block).
     **Slotted:** `mana-payment-solver`, whose offer at the priority question (item 211) moves
     the random agent's stream: the first A/B this diff would attribute, built
     in that PR.

### Found by TR-1 — the trigger spine (2026-09-19)

**Shipped:** `types/triggers.rs`, `engine/triggers/{dispatch,placement,binding}.rs`,
the five cards, fifty tests, and the record in `fuzz-record.md`. What follows
is what the building left behind, one item each; `archive/triggers-architecture-landed.md`
has the notes that are not items.

**The matcher was reviewed and rebuilt (2026-09-22, the TR-1 review, theme
C).** Four things, and only one of them changed an answer. **F1**: the
dispatcher applied CR 113.6 per *object* — `register_static_effects` files
only the ability ids that function in the object's zone, and `find_trigger_matches`
read the map's keys and then asked the whole effective list, so a card in a
graveyard for its "from anywhere" half was also asked its battlefield-only
half. `functions_in` is now asked per def, on every leg, as
`replacement::gather` has always asked it. Unreachable on the pools; wrong
the day Dread is registered (its damage trigger would fire from the
graveyard), and the day CR 113.6m is derived for Ichorid, whose end-step
sacrifice would then be asked from the graveyard its upkeep return works in.
Review round 1 took it one level down: tmnt's 113.6k lets one ability's
conditions function in different zones, so `match_def` asks each condition
too (`condition_functions_in`). **#16**: the records x
candidates x abilities loop is two loops over a pre-pass that answers CR
113.6, the instance ordinal and the identity once per def. **§11's lever**:
`trigger_sources` is an `IdMap<ObjectId, EventKindMask>` and the gate asks
whether any source reads a kind this window carries, which took candidate
visits per game from 297 to 30 on the shipped pool and from 10,131 to 707
on a board with eight copies each of the three, and the sources are
selected before they are ordered; `TriggerEvent::reads` is
written from the mask's table rather than beside it, because two tables
that had to agree is what that lever would otherwise have shipped with.
**#38**: `fuzz_games` gained `--copies N` so a mechanic-heavy board is
re-takable without a throwaway build, and the pooled-cards game asserts CR
117.5 at every priority prompt on a deck that can actually cast the three.

**The review's five themes, and where each went.** The handoff file was
deleted with theme E (2026-09-22) under its own eviction contract, so this is
the index. **A** (names, shapes and comments, and F2) is in the code,
`plans/glossary.md` and F2's two comments (PR #174); its three keeps sit in
the TR-1 archive beside theme D's. **B** (the authoring surface) is
`cards::authoring`, whose module carries CR 700.4's `dies` for a land (PR
#175). **C** (the matcher) is the paragraph above and `fuzz-record.md`'s
theme C block (PR #176). **D** (the docs and three decisions) is item 167's
restatement, `engineering-practices.md#sizing-a-phase`'s band sentence,
`triggers-architecture.md` §3.3, §4.8 and §12, main item 9's `CastFacts`
paragraph, item 173, and four keeps in the TR-1 archive (PR #177). **E** is
§3.6's provenance ids as built, item 167 closed by §4.3's snapshot, item 149
amended, and `fuzz-record.md`'s theme E block (PR #178).

167. **~~A look-back arm on a *surviving* permanent reads its post-event
     ability list.~~ — ✅ CLOSED 2026-09-22 (the TR-1 review, theme E).** — archived.
     A batch whose decided members depart an ability list's source keeps
     each look-back reader's frame from before it, and the close asks
     look-back arms of that frame (`triggers-architecture.md` §4.3). Bridge
     from Below's graveyard half waits for item 173.
     **Reachability (2026-09-22):** closed — the TR-1 review, theme E.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 167".

168. **~~A frame candidate's identity carries the post-move epoch, or 0 for
     an object that left the game.~~ — ✅ CLOSED 2026-10-14 (PR #251, TR-4a).** — archived.
     A candidate carries the existence whose list it is, and an entry
     naming the one that left keeps its `Lki` from the start.
     **Reachability (2026-10-14):** closed — PR #251.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 168".

169. **~~The intervening "if" reads CR 109.5's "you" off the source's frame and
     answers false for a source that has left.~~ — ✅ CLOSED 2026-09-26 (TR-2b).** — archived.
     The asker names "you": the candidate's controller at dispatch, the locked
     controller at the recheck, the resolution's in an effect's own "if". The
     `departed` frames carry an object's last known information from any zone
     to each entry naming it. Its cost decisions and a stack object's entry
     are §3.11's fields, TR-4a's row.
     **Reachability (2026-09-26):** closed — TR-2b, `c4d508a`.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 169".

170. **`OrderTriggers` offers the entries' sources, so two entries of one
     source are indistinguishable to a human client.** `ask_order_triggers`
     builds `DecisionOption::Object(source)` per entry in trigger order; the
     engine's answer is a permutation either way, and the elision keeps the
     identical-binding case from being asked at all.

     **Reachability (2026-10-22):** reachable — not wrong: a presentation, and
     the CLI prints the same name twice. Hellrider's attackers reach it in a
     registered game (`phase_tr5e_integration_test`,
     `hellrider_deals_each_attackers_damage_to_what_it_attacks`).

     **Sized:** a `DecisionOption::TriggerToOrder { seq, source }` variant and its
     arms, ~20 lines, when a client wants it (Phase 10).
     **Slotted:** Phase 10, when a client needs two triggers of one source told
     apart, with a `DecisionOption::TriggerToOrder { seq, source }` variant.

171. **~~Two `TriggerEvent` arms shipped early and narrow.~~ — ✅ CLOSED
     2026-10-09 (PR #238).** — archived.
     A record held by `triggers-architecture.md`'s arm table: `LosesLife`'s
     cause waits for CR 727, and `Attacks`' five shapes are TR-5's.
     **Reachability (2026-10-09):** closed — PR #238.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 171".

172. **~~The three bound-fact leaves are `TriggeringObject`, `TriggerEventPlayer`
     and `TriggerEventAmount`; `TriggerEventPower` waits.~~ — ✅ CLOSED 2026-09-24 (TR-2a).** — archived.
     `AmountExpr::TriggerEventPower` and `TriggerEventToughness` read the record's
     frame when the matched event was the departure, and the live object
     otherwise (CR 608.2h). Paladin of Atonement reads its toughness.
     **Reachability (2026-09-24):** closed — TR-2a, `ff01e29`.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 172".

173. **~~A triggered ability's CR 113.6b zone statement is never read, so
     Bridge from Below would do nothing anywhere.~~ — ✅ CLOSED 2026-10-15
     (PR #253, TR-4c).** — archived.
     An intervening "if" that states its zones is where the ability and each of
     its conditions work (`zone_function::intervening_if_zones`). Bridge from
     Below registered and pooled.
     **Reachability (2026-10-15):** closed — PR #253.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 173".

174. **~~A departing permanent's CR 603.10a frame is captured when that member
     moves, so it depends on batch order.~~ — ✅ CLOSED 2026-09-22 (TR-1b).** — archived.
     Each decided departure is framed before its batch performs, before any
     member moves, and the move reads that frame; a destruction's nested move reads
     the outer batch's (`triggers-architecture.md` §4.3).
     **Reachability (2026-09-22):** closed — TR-1b's first commit.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 174".

### Found by TR-1b — the dispatch audit (2026-09-22)

**Shipped:** item 174's fix, `engine/triggers/audit.rs` and its switch
(`enable_dispatch_audit`, `fuzz_games --audit`, `fuzz_ab.py`'s audited counter
runs), the dispatcher's rows, and `plans/profile/`'s callgrind scripts
(`triggers-architecture.md` §4.10; §12's TR-1b stub; `fuzz-record.md`, the
TR-1b block). The audit is the dispatcher's own matching loop run again over
a candidate set with no shortcut in it, and every audited sitting read zero
disagreements. Building it found an ability matched through a survivor's two
lists triggering once per list where CR 603.2c allows one per event, fixed in
the shared loop (`one_ability_triggers_once_per_death_across_a_survivors_two_lists`),
and the reading below, which the audit makes and the dispatcher does not.

175. **~~A window's LKI and newcomers answer records that are not theirs.~~
     — ✅ CLOSED 2026-10-12 (PR #245, RH-3).** — archived.
     Done: a batch that queued riders is dispatched before they run, and
     the riders' records are a batch of their own, dispatched after
     (`execute_riders`, decision 5). All six readers are boards in
     `phase_rh3_integration_test.rs`, each shown failing first.
     **Reachability (2026-10-12):** closed — PR #245.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 175".

### Found by the type-surface re-sweep, pass 1: replacement (2026-09-24)

`cr-coverage-audit.md` §4a read the replacement area's one-moment facts against
§2's two checks. That yielded one new item. Main item 10 also gains a fourth
kind of reference, and `backlog.md` §2.2 gains constraints on the
linked-ability records an entry makes.

176. **~~A zone change's record mixes what was done with who did it, and drops
     which replacement redirected it.~~ — ✅ CLOSED 2026-10-12 (PR #245, RH-3;
     its act and cause halves in #243, RH-1).** — archived.
     Done: the record keeps CR 614.5's set in the order it applied
     (`applied`), each entry with its cause and whether it redirected, and a
     destination word asks the last redirect's cause (`redirected_by`).
     **Reachability (2026-10-12):** closed — PR #245.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 176".

### Found by the type-surface re-sweep, pass 2: triggers (2026-09-24)

`cr-coverage-audit.md` §4a, pass 2, read the trigger records' one-moment facts
against §2's two checks. One new item came out of it. Items 169 and 175 are
sharpened. `triggers-architecture.md` is amended in §3.5, §6.4 and §7 (CR
603.2h's gate is keyed by the controller too) and in §3.11 (the last-known frame
keeps the cost decisions).

177. **~~A zone-change record does not say which object the move made, so a
     binding takes its subject's identity at dispatch.~~ — ✅ CLOSED 2026-10-12
     (PR #245, RH-3).** — archived.
     Done: the record carries `new_epoch`, and the binding's subject, "them",
     a delayed trigger's reference (then `Effect::Remember`) and CR 610.3's returns read each record's new object.
     **Reachability (2026-10-12):** closed — PR #245.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 177".

### Found by TR-2a — the histories, the gates, and each player (2026-09-24)

**Shipped:** the histories, the three turn-scoped sets, `LosesLife` and
`CastsSpell`, `ThisObject`, the each-player recipient and the two
`Triggering*` leaves (`triggers-architecture.md` §12's TR-2a stub;
`fuzz-record.md`, the TR-2a block). Items 122 and 172 closed; 171 half
closed; 169 is TR-2b's. Two fixes rode in, each with a test that fails on the
tree before it: lifelink gains once per source per batch (CR 702.15e), and a
Layer 4 row is an ability-list source (CR 305.7; §4.10).

178. **~~`EffectPrimitive::Attach` finds its Equipment by id, so an Equipment that
     left and came back would be attached (CR 400.7).~~ — ✅ CLOSED 2026-10-14
     (PR #252, TR-4b).** — archived.
     `EffectPrimitive::Attach` finds its source through `this_object`, by identity.
     **Reachability (2026-10-14):** closed — PR #252.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 178".

179. **~~TR-2a's `PlayerHistory` grows with the turn count.~~ — ✅ CLOSED
     2026-09-25 (the bounded-state PR).** — archived. Two rows, a running
     total and a per-player snapshot taken as the turn after each of that
     player's own turns begins: O(seats²), never the turn count.
     **Reachability (2026-09-25):** closed — the bounded-state PR.
     **The bound restated (2026-10-19, PR #262, TR-5h; the owner):** what a
     clone copies of the history is still the table's size, one pointer for
     the whole log. What a game holds now grows with its events, read at each
     close-out: 2.7–4.6 KB a turn, 378 KB in the largest of 23 games
     (`triggers-architecture.md` §3.10).
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 179".

### Found by the bounded-state PR's review (2026-09-25)

180. **~~Every registry row's payload is copied on every fork.~~ — ✅ CLOSED
     2026-09-25 (the shared-registry-rows PR).** — archived. Each row behind an
     `Arc`, written through `Arc::make_mut` on the rows a pick names, and each
     zone replacement source's list shared: 12350's turn 100 reads 34, not 68.
     **Reachability (2026-09-25):** closed — the shared-registry-rows PR.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 180".

181. **~~A continuous effect that reaches the hand or the library makes every
     layer pass walk every card there.~~ — ✅ CLOSED 2026-09-25 (LL,
     `layers/hidden-walks`).** — archived. A pass leaves libraries and hands
     out, and a card there is walked when something asks, replaying what the
     pass decided about each row reaching it: floor 1 holds on the fixture
     boards, 11,907–15,435 decisions per second on one thread against
     4,640–6,810.
     **Reachability (2026-09-25):** closed — LL (`layers-architecture.md` §13e).
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 181".

### Found by item 181's measurement (2026-09-25)

182. **~~A card in a hand is timed by its printed flash, and a row can reach
     it now.~~ — ✅ CLOSED 2026-09-25 (LL).** — archived. Both cast-timing
     reads ask `oracle::characteristics::is_instant_or_has_flash`, gated on
     `no_row_reaches`, so Teferi's clause changes games.
     **Reachability (2026-09-25):** closed — LL.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 182".

### Found by LL (2026-09-25)

183. **~~A state's maps keep their high-water capacity, so one deep stack holds
     floor 3 over its bound for the rest of the game.~~ — ✅ CLOSED 2026-10-21 (PR
     #267, CL-1).** — archived.
     A clone shares the board and the stack between forks in chunks of 32
     (`clone-architecture.md`, CL-1), so a deep stack, a waiting batch or a
     token board no longer grows a clone, and `FitOnClone` is gone
     (decision 4). An 8,000-trigger stack clones at 14 allocations and
     8.7 KB, from 32,014 and 10 MB.
     **Reachability (2026-10-21):** closed — PR #267.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 183".

184. **CR 613.6's lock carries one row's set to another row of the same
     effect in the same layer.** `row_affected` answers `Locked` for every row
     of a group after its first fresh one, in any layer, but CR 613.6 locks a
     set across layers ("If an effect should be applied in different
     layers..."). A static ability whose atoms have different recipients in
     one layer applies its first row's set to the rest:
     - Encroaching Mycosynth's "nonland permanents you control" and
       "nonland permanent cards you own that aren't on the battlefield" are
       both layer 4, so its second half would reach nothing;
     - a throwaway fixture of that shape made a battlefield creature an
       artifact and a creature card in hand not.

     The replay mirrors the pass here (a locked row applies to a hidden card
     only if the card matched where its effect started), so the debug audit
     agrees with it.

     **Reachability (2026-10-23):** unreachable. No registered card's static
     ability has atoms with different recipients (all 215 read on 2026-10-22,
     the 7 whose registration spans lines being replacement and prevention
     abilities); Encroaching Mycosynth and the six "creature cards you own"
     cards of item 181 print the shape.

     **Sized:** ~30 lines and a test: within the layer an effect starts in,
     each row evaluates its own filter and the lock records their union; later
     layers apply the union. With the first registered card of the shape, or
     before it.
     **Slotted:** `layers-combat-and-counters` builds it (the
     card-homed triage, 2026-10-23): beside "Before Layers" item 16, within
     the layer an effect starts in each row evaluates its own filter and the
     lock records their union (CR 613.6), with the throwaway fixture's shape
     kept as a test: two layer-4 rows over a battlefield creature and a
     creature card in hand.

### Found by the CV-2 design review (2026-09-28)

185. **~~The engine's elisions are argued one site at a time, and nothing
     inventories them or checks them together.~~ — ✅ CLOSED 2026-10-22 (PR #278).** — archived.
     `plans/elisions.md` is the inventory: forced prompts, elisions and
     skipped work, each with its claim, its premise and what checks it. Every
     forced prompt is decided in `decision/ask.rs`, and each forced prompt and
     elision taken is recorded in the game's log (`events::unasked`); each
     gate, the control sweep and the castability fold has an audit under
     `--audit`, and the trigger elisions' premise a debug check.
     **Reachability (2026-10-22):** closed — PR #278.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 185".

### Found by CV-2a's review (2026-09-28)

186. **~~CR 306.5b's loyalty is seeded into the entry rather than gathered, so
     the order the CR gives it is lost.~~ — ✅ CLOSED 2026-09-28 (RG).** —
     archived. The walk gives every planeswalker's frame the ability at the
     end of layer 4, so CR 616.1 orders it and Layer 6 removes it; the seed
     and CV-2a's counter rebuild went (`replacement-architecture.md` §3.5).
     **Reachability (2026-09-28):** closed — RG.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 186".

### Found by RG — the entry state (2026-09-28)

187. **~~A tap or an untap bumps no layer epoch, and a layer row can read the tapped status.~~ — ✅ CLOSED 2026-10-17 (PR #257, TR-5f's review).** — archived.
     A `GatedWalkInput`: the walk notes the read, and the write moves the
     layer epoch only when a frame valid now read it.
     **Reachability (2026-10-17):** closed — PR #257.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 187".

### Found by RG's review (2026-09-29)

188. **Two roads to one state: code that builds one state, or performs one
     change, in two places that can drift apart.** RG gave the entering
     permanent one constructor, `PermanentState::entering`, for the performer
     and the CR 614.12 look-ahead, and the owner asked where else the shape
     is. A read-only survey at the review named ten candidates. Two are
     confirmed by reading:
     - **CR 514.3a's repeated cleanup step skipped half of CR 514.2.** Fixed
       the day after the review (branch `turns/repeated-cleanup`). The first
       cleanup step ran `on_step_begin(Cleanup)` (`engine/turns.rs`): damage
       removal, the "until end of turn" expiry in all three registries, and
       CR 800.4c's check. The repeated one, in `Game::run_turn`, called
       `begin_step` alone, then a hand-written `perform_cleanup_actions` that
       removed damage and discarded. So an "until end of turn" effect created
       in the CR 514.3a priority window lasted into the next turn. Now
       `begin_step` runs the step's turn-based actions whenever the step
       begins (CR 703.4), and the repeated discard is the first's, with CR
       800.4j's gate the copy lacked. What the fix leaves: both occurrences
       run CR 514.2 before CR 514.1's discard, the reverse of the CR's order.
       It shows only through an effect that a discard reads and cleanup ends,
       such as an "until end of turn" maximum hand size or a "this turn"
       discard trigger. Confirmed 2026-11-04 as item 369.
     - **`EffectPrimitive::ChangeType` was lowered in two places.** Fixed at the
       review: `resolve.rs` calls `TypeChange::modifications`.

     Eight more are candidates, each to be confirmed:
     - static-ability rows built in four places (`register_static_effects`,
       `would_be_rows`, `register_copied_static_effects`,
       `register_granted_static_effects`), only the first gated on CR 113.6's
       zone, while `would_be_rows` predicts row ids by counting what it emits;
     - "is this ability a restriction?" answered three ways, one of which does
       not look inside a `Conditional`;
     - the mana sources listed (`available_mana_sources`) narrower than what
       `resolve_mana_effect` activates;
     - cast timing written twice (`passes_timing_check`,
       `check_cast_legality`), and land-play timing twice (`playable_lands`,
       `play_land`);
     - `ColorChange` lowered in three places;
     - attack legality written twice (`legal_attackers`,
       `validate_attackers`);
     - a stack ability's removal written by hand at six sites;
     - `AmountExpr::ThisObjectsPower` answered two ways for an object with no
       power: none in `settled_amount`, zero in `evaluate_enter_template`.

     **Reachability (2026-10-22):** nothing owed until a candidate is confirmed.
     The one confirmed wrong answer, the cleanup half, was reachable with
     registered instants (Giant Growth, Cytoshape) and is fixed. A probe had
     counted 8 repeated cleanup steps in four 200-game runs, and none left an
     effect behind.

     **Three confirmed and fixed by SU-7 (2026-10-05).** Cast timing, land-play
     timing and attack legality each have one check now, which the
     enumeration and the enforcement both ask: `can_begin_to_cast`,
     `can_play_land` and `can_attack`, with `can_begin_to_activate` for
     activation's half of the same pair. One answer had drifted: the cast
     never refused a land (CR 305.9), and only the enumeration did, so a
     `CastSpell` naming a land went through `cast_spell` as a spell (a test
     fails on the tree before the fix). **Two more candidates, seen on the
     way:** `pay_single_cost` re-checks {T}, {Q} and life in words of its
     own beside `check_cost_resource`; and `legal_blockers` repeats the
     blocker's half of `can_block`.

     **Sized:** the candidates are unsized until each is confirmed.
     **Slotted:** `layers-combat-and-counters` (`route-review`, 2026-10-29),
     since most of its open candidates are layer and combat code; that keeps it
     before card breadth, where the owner placed it (2026-10-22, at #274's
     merge: confirming a candidate is a read and a merge, which is cleanup, so
     it left A6h's docs audit).

### Found by building CV-2b (2026-09-29)

189. **~~When a second copy replaces a first in one entry, the first copy's
     extra counters are removed at their original count~~ — ✅ CLOSED
     2026-10-06 (PR #230).** — archived. The `Amount` rewrite's entry
     leg scales a copy's share of each row it scales, so a later copy takes
     back what a doubler made of the exception too.
     **Reachability (2026-10-06):** closed — PR #230.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 189".

### Found by the CV-2b review (2026-09-29)

190. **A CDA cannot define one side of power and toughness.** CR 604.3a(1)
     lists power and toughness separately, and 73 printed faces define one
     side only: 66 power (Adeline, Resplendent Cathar, Crackling Drake,
     Archpriest of Iona) and 7 toughness (Daxos, Blessed by the Sun, Aven
     Trailblazer), beside 155 that define both (Scryfall, `(pow=* or tou=*)
     game:paper -is:funny`, counted by the printed `*` on each face). The
     only primitive a CDA can carry, `EffectPrimitive::SetPowerToughness`, sets
     both, so such a card is written with its printed other side, which layer
     7a then re-sets. `cda::CdaCharacteristic` keys the two as one for the
     same reason (CV-2b's CR 707.9d drop).

     **Reachability (2026-10-23):** unreachable. No registered card has a
     one-sided P/T CDA. Written with its printed other side, one gives the
     same numbers on every printed board: nothing below layer 7a changes
     toughness without replacing the ability list (a copy, face-down), and an
     effect that removes the CDA leaves the printed value, which is the one it
     re-set. It would show only under an effect or a copy exception that sets
     one side while the CDA survives, and none is printed: every printed P/T
     exception sets both (Quicksilver Gargantuan's "it's 7/7"), as
     `CharacteristicChange::PowerToughness` does. A fixture can stage one.

     **Sized:** ~60–100 lines: a CDA that names the side it defines (one-sided
     amounts on the primitive and on `EffectModification::SetPowerToughness`,
     27 and 13 sites, or a one-sided primitive for CDAs alone), the key split
     into `Power` and `Toughness`, and a test with a one-sided copy exception.
     **Slotted:** `layers-combat-and-counters` builds it (the
     card-homed triage, 2026-10-23): a CDA that names the side it defines (CR
     604.3a(1)), `cda::CdaCharacteristic`'s key split into `Power` and
     `Toughness`, and a fixture one-sided copy exception beside a one-sided
     CDA; which of the two shapes above is its first decision.

### Found by the A6g spike, the dev GUI (2026-09-30)

191. **~~`words/display.rs` names an object by its printed card, keeps its own
     keyword list, and orders the mana pool by hash.~~ — ✅ CLOSED 2026-09-30
     (A6g's display PR).** — archived. The dev GUI's hover text names a copy
     through the layers and prints every keyword flag, and the board printer,
     which nothing called, is deleted. The log names each object as it was
     when its event happened, off one record the trace reads too.
     **Reachability (2026-09-30):** closed — A6g's display PR.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 191".

192. **~~A priority window's blacklist and retry budget are agent guards, and
     they bind a human seat too.~~ — ✅ CLOSED 2026-09-30 (A6j).** — archived.
     `ClientPreferences::person` exempts a person's seat from both: a canceled action
     is offered again and nothing is charged. The dev GUI's seats say they are
     a person's. Since item 193 (2026-10-02) no seat is
     filtered or charged, and `person` is gone.
     **Reachability (2026-09-30):** closed — A6j.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 192".

### Found by A6j's review (2026-09-30)

193. **~~A priority window's blacklist is a bot's policy living in the engine,
     and a replay pays for it.~~ — ✅ CLOSED 2026-10-02 (A6g's playable PR).**
     — archived. The priority window offers the board's list as it stands and
     its re-ask names the action CR 732.1 reversed (`Reask::Because`),
     the blocker loop's the rule its declaration broke; the random agent skips
     what its window rejected, `ClientPreferences::person` is gone, and one hang guard,
     `REJECTION_LIMIT`, ends a game at the thousandth rejected answer.
     **Reachability (2026-10-02):** closed — A6g's playable PR.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 193".

### Found by the owner's testing in the dev GUI (2026-09-30)

194. **~~Every client starts a two-player game with the starting player
     drawing, which CR 103.8a forbids.~~ — ✅ CLOSED 2026-10-01 (the
     first-draw PR).** — archived. `Game::new` derives CR 103.8's answer
     from the seat count (`starting_player_skips_first_draw`), and
     `GameConfig::first_player_draws` is an override only `test()` sets. The
     clients build their games from `GameConfig::unrestricted()`, and the
     skipped draw step no longer begins (CR 500.11).
     **Reachability (2026-10-01):** closed — the first-draw PR.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 194".

### Found by #203's review (2026-09-30)

195. **Layer 3 (CR 612) is unbuilt and has no slot, and about 20
     vintage-legal cards need it.** The owner's call at #203's review: it is
     not deferred indefinitely, as `Layer::Layer3Text` had said since Phase
     LA, and new code is built for it rather than around it. Scryfall,
     `legal:vintage`, 2026-09-30:
     - 13 change words in rules text (CR 612.1–612.2, `o:"change the
       text"`): Mind Bend, Sleight of Mind, Magical Hack, Artificial
       Evolution among them;
     - 2 exchange text boxes (612.5, `o:"text box"`): Exchange of Words,
       Deadpool, Trading Card;
     - 1 takes another object's full text (612.6): Volrath's Shapeshifter;
     - 1 has all names (612.7): Spy Kit;
     - 4 set a name (612.8, `o:" named " o:"loses all"`): Witness
       Protection, Honest Work, The Irencrag, The Curse of Fenric;
     - 1 puts on a name sticker (612.9): A Good Day to Pie.

     What it owes, and where each piece waits:
     - the word swaps (CR 612.2): a swap rewrites the colors, subtypes and
       land types inside `AbilityDef`s and their filters, and the words of
       each ability's `rules_text`, which the window shows since A6g's
       ability names: Sleight of Mind on Circle of Protection: Red would
       otherwise still say "red". The field is `AbilityText.words`, a `&'static
       str`, which a rewritten text cannot be, so it becomes an owned or shared
       string with this. The swap over a structured ability is the design's
       main question. It rewrites the ability and its words together, in the
       object's own copy of its list: the layer walk copies a list on its first
       write (`Arc::make_mut`, as a Layer 6 grant does), so the printed card is
       untouched;
     - the stack (the owner, 2026-10-01): CR 608.2b re-checks a target
       against the spell as an effect changed it ("an effect may have
       changed the text of the spell"), so Glamerdye making a Doom Blade
       "nongreen" fizzles it against a green target. The stack entry keeps
       the effect and each target's filter as they were at cast, so
       resolution and the re-check read the spell's abilities as Layer 3
       leaves them; `card_data::spell_effect` builds a spell's effect from
       any ability list, the effective one included;
     - the renames (612.5–612.9): each is an `EffectModification` variant
       that answers `writes_name` true, so the event record's names read it
       with no further change (#203). Spy Kit's "all names", and CR 201.2a's
       object with several names, need a name that can be a set;
     - CR 305.6's mana abilities derived from a land's basic land types on
       every frame, as Layer 4 already derives them for a type an effect
       gives (`engine/layers/land_types.rs`). A land whose card prints a
       basic land type writes its ability out instead (`mana_ability_single`:
       the five basics, the ten duals, Everywhere, Five-Color Land Fixture and
       the rest), which no board tells apart until a word swap changes a
       printed land type: Magical Hack making an Underground Sea's "Swamp" a
       "Mountain" must take its {B} and give it {R}, and the written-out
       ability would stay {B}. Each such land then drops its written
       abilities; ability ids become the synthesized ones, and a dual's
       options follow `LandType` order, which moves both pools' streams;
     - the two gates' Layer 3 legs (`gather.rs`, `predicate.rs`, ~20 lines
       each), in "Two ETB-time scans read *printed* abilities" above;
     - the atoms waiting on it: `backlog.md`'s audit rows for CR 612 and
       201.2a, `ATOM-400.7a-002` and `COMP-613-LAYERS-FULL-STACK-001`.

     **Reachability (2026-10-22):** unreachable — nothing produces a Layer 3
     effect, and no registered card is one of the 20.

     **Sized:** by its design, written first in `layers-architecture.md`. The
     word swaps over a structured ability are the unknown; the renames, the
     gate legs and the record's names are each small.
     **Slotted:** `text-changing-effects`, its own line item (`roadmap-v2.md` §C; the owner,
     2026-09-30, since the card pool is small): its design beside
     `card-and-object-model`'s (#312), its build after v0.5.

### Found by the first-draw PR (2026-10-01)

196. **CR 103.8b's answer has nothing to read: no game has teams.** "In a
     Two-Headed Giant game, the team who plays first skips the draw step of
     their first turn." `starting_player_skips_first_draw` (`state/game.rs`)
     answers CR 103.8a and 103.8c from the seat count the game begins with
     (`GameState::is_multiplayer`, CR 800.1), so every four-seat game's
     starting player draws on turn 1: 103.8c's answer, and the wrong one
     for a Two-Headed Giant game. The team's answer plugs in at that
     function's input. Once `GameState` knows a game's variant and its
     teams, the function reads them and answers true for the starting
     team, whose players all draw in the team's one draw step (CR 805.4b),
     so skipping it skips both. Its callers, `Game::new` and SU-1's loader
     (`setup-architecture.md` §5.1), do not change.

     **Reachability (2026-10-22):** unreachable — no game has teams, and
     every game of three or more seats is a free-for-all, CR 103.8c's case.

     **Sized:** ~5–10 lines once teams exist: the function's arm, and a
     four-seat Two-Headed Giant game whose starting team draws nothing on
     turn 1. **Slotted:** Phase 9 (`roadmap-v2.md` §D), in the PR that
     models teams for CR 805's shared team turns, which CR 810.2 makes
     Two-Headed Giant use.

### Found by SU-1, the scenario loader (2026-10-01)

197. **~~Nothing on the entry path checks CR 304.4 and 307.4: "instants can't
     enter the battlefield", and sorceries likewise, "it remains in its
     previous zone instead".~~ — ✅ CLOSED 2026-10-22 (PR #272, the item 6
     audit's close-out).** — archived.
     `entry_proposal`, where every road onto the battlefield is proposed,
     refuses an instant or a sorcery, so the card stays where it was and a
     token copy of one is never created (CR 111.5).
     **Reachability (2026-10-22):** closed — PR #272.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 197".

198. **~~A creature's deathtouch damage outlives the state-based-action check
     that read it.~~ — ✅ CLOSED 2026-10-01 (SU-2's PR).** — archived. Each
     check reads CR 704.5h's marks at its top and clears them, as it reads
     and clears CR 704.5b's draw from an empty library.
     **Reachability (2026-10-01):** closed — SU-2's PR.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 198".

### Found by A6g's review practices (2026-10-01)

199. **~~A life change bumps no layer epoch, and a layer condition can read a life total.~~ — ✅ CLOSED 2026-10-17 (PR #257, TR-5f's review).** — archived.
     A `GatedWalkInput`: the walk notes the read, and the write moves the
     layer epoch only when a frame valid now read it.
     **Reachability (2026-10-17):** closed — PR #257.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 199".

200. **~~The dev GUI's start is read once, and a decision log it cannot open
     reads as an engine panic.~~ — ✅ CLOSED 2026-10-04 (SU-5's PR).** —
     archived. A scenario launched with no `--seed` plays at its file's seed,
     read as each game starts, and its log is named for that seed; a log
     the session cannot make is refused in the window, saying where and why.
     **Reachability (2026-10-04):** closed — SU-5's PR.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 200".

201. **~~A click or a key can answer a prompt the person never saw.~~ — ✅
     CLOSED 2026-10-02 (A6g's playable PR).** — archived. For 0.3 seconds
     after a prompt arrives, egui's double-click window, the window drops any
     input that could answer it and shows nothing live; a held key's repeat
     never answers; and each prompt's widgets take an id from its number, so
     keyboard focus dies with its prompt.
     **Reachability (2026-10-02):** closed — A6g's playable PR.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 201".

202. **~~The dev GUI owns two surfaces the engine should: keyword names and
     the question each prompt asks.~~ — ✅ CLOSED 2026-10-01 (A6g's
     ability-names PR).** — archived. `words::display` words a prompt's
     question, each option's label and each keyword's name, and both
     clients read them; the dev GUI derives no name from `Debug`.
     **Reachability (2026-10-01):** closed — A6g's ability-names PR.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 202".

### Found by A6g's ability names (2026-10-01)

203. **Additional and alternative costs are not abilities on the effective
     list, though CR 113.2b makes each an ability of its card.** The cast
     reads `CardData::alternative_costs` and `additional_costs` off the
     printed card (`put_on_stack.rs`), so no effect can take one away:
     Yixlid Jailer's "cards in graveyards lose all abilities" must turn off
     flashback (the owner, 2026-10-01), and a card in a hand that loses its
     abilities keeps its kicker. Nor does a cost carry its text:
     `words::display::option_label` prints a cost keyword with its mana
     ("Kicker {2}", CR 702.33a's form) and the keyword alone once a part of
     the cost is not mana, such as escape's exile.

     **Reachability (2026-10-22):** unreachable — no registered card can be
     cast from a graveyard yet (`backlog.md` §2.3), and no registered card
     takes the abilities of cards in a hand. Altar's Reap's mandatory
     sacrifice is never an option (CR 601.2b).

     **Sized:** a design first, in `cost-architecture.md`: each cost becomes
     a static ability on the effective list, as the CR words them (flashback
     is two static abilities, CR 702.34a; kicker one, 702.33a), carrying its
     paragraph as its `rules_text` and read at cast off the effective list
     as a cost modification is (CR 601.2f), so Layer 6 removes it like any
     ability and the option's label is its text. Then ~150–300 lines.
     **Slotted:** `permission-design`, the permission design, which designs flashback's
     graveyard cast (`backlog.md` §2.3, graduated to `permission-architecture.md`), the first cast from
     a zone where an effect strips abilities; CR 113.2b's costs as abilities
     are designed beside it, and `casting-from-other-zones` builds them.

204. **~~Two test cards carry real cards' names: Cerulean Wisps and
     Moonlace.~~ — ✅ CLOSED 2026-11-01 (PR #304,
     `creature-types-plus-fixture-names`).** — archived. The ten, by the
     owner's rule: Cerulean Wisps (now untapping its target), Bull Rush and
     Zhalfirin Shapecraft written whole, their rulings read, and registered;
     Moonlace, Inside Out and the four `*_spell` stand-ins fixtures named
     "… Fixture", Moonlace Fixture still registered and pooled; and the
     fixture named Underground Sea deleted, its tests on Alpha's printing.
     **Reachability (2026-11-01):** closed — PR #304.

### Found by A6g's playable review (2026-10-02)

205. **Nothing writes "every creature type" yet.** `Subtypes` carries CR
     702.73a's "every creature type" as one mark (`types/card_types.rs`), so
     a membership test on a changeling is a flag, not a scan of the hundreds
     of creature types CR 205.3m lists, and its type line keeps what it
     prints. No Layer 4 arm sets the mark: changeling's characteristic-
     defining ability (CR 702.73a), Mirror Entity's "gain all creature
     types" and Maskwood Nexus's "are every creature type" each need their
     writer.

     **Reachability (2026-10-23):** unreachable — no registered card is every
     creature type; the mark's one engine reader with a test is
     `ManaRestriction::OnlyForCreatureType` (`types/mana.rs`, the changeling
     fixture), and the log's type line reads it too (`words/display.rs`).

     **Sized:** ~30–60 lines with the first such card: the CDA in
     `engine/layers/cda.rs`, or an `EffectModification` arm, each calling
     `Subtypes::insert_every_creature_type`.
     **Slotted:** `layers-combat-and-counters` builds it (the
     card-homed triage, 2026-10-23): changeling's CDA in
     `engine/layers/cda.rs` (CR 702.73a) and a Layer 4 `EffectModification`
     arm for "gains all creature types", each calling
     `Subtypes::insert_every_creature_type`, with a fixture changeling and a
     fixture effect of Mirror Entity's shape.

206. **CR 205.1a's correlated subtypes stay when their card type goes.** An
     effect that removes a card type, or sets card types without it, leaves
     that type's subtypes behind: Dryad Arbor made a noncreature would still
     be a Dryad (ATOM-205.1a-004). `EffectModification::RemoveType` and
     `SetTypes` change the types alone (`engine/layers/compute.rs`). The rule
     also bounds item 205's mark: an object that stops being a creature, and
     is not a kindred, stops being every creature type.

     **Reachability (2026-10-23):** unreachable — no registered card removes
     or sets a card type; every registered type change adds one.

     **Sized:** ~30–50 lines and the atom's fixture: after Layer 4's type
     arms, a subtype stays only while a type it belongs to remains (creature
     types with creature or kindred, CR 205.3m). The rule keeps them removed
     "for the entire time the object's card type is removed", so whether a
     later effect that gives the type back gives the subtypes back is read
     against the rulings before it is built.
     **Slotted:** `layers-combat-and-counters` builds it (the
     card-homed triage, 2026-10-23): after Layer 4's type arms a subtype stays
     only while a type it belongs to remains (CR 205.1a, 205.3m), with
     ATOM-205.1a-004's fixture, the registered Dryad Arbor made noncreature by
     a fixture effect; whether a type given back gives its subtypes back is
     read against the rulings first, as above.

207. **~~Fourteen registered creatures lack the creature types they print.~~
     — ✅ CLOSED 2026-11-01 (PR #304, `creature-types-plus-fixture-names`).**
     — archived. Each of the fourteen prints its type line in its printed
     order, and `warmaster_sees_thornweald_archer_as_an_elf` shows Elvish
     Warmaster triggering on the Archer and pumping it. The census's
     fifteenth, Everywhere, left the registry in the same PR.
     **Reachability (2026-11-01):** closed — PR #304.

### Found at SU-3's merge (2026-10-03)

208. **The engine crate is named `mtgsim`, and the project MTG-Ichor.** The
     owner's question at #215's merge: whether the crate takes the project's
     name. What a rename touches, counted at `fb1767a`:
     - **the crate**: 1,597 `mtgsim::` uses in 87 Rust files, 1,487 of them
       in 74 engine test files, 49 in the engine's two binaries and a doc
       test, and 61 in ten dev GUI files; both `Cargo.toml` files (the
       package, the engine's dev-dependency on itself for `test-support`, the
       dev GUI's two dependency lines and its `[profile.dev.package.mtgsim]`)
       and both lockfiles; `check_egui_only_draws.py`'s engine pattern
       (`\bmtgsim\b`); and two environment names that follow the crate's by
       habit, not by any rule: `MTGSIM_COMMIT`, which `stamp_commit.rs`
       stamps and `state::trace` reads, and `MTGSIM_HASH_SEED`, which
       `types::ids` reads and CI, `CLAUDE.md`, two scripts, two tests and
       seven docs name;
     - **the directory too**, if it moves with the crate: 20 tracked scripts
       (nine of the ten `check_*.py`, `close_out.py`, `fuzz_ab.py`,
       `panic_surface.py`, `specdb.py`, `trace_spine.py`, five census
       scripts in `plans/references/` and `prof_arm.sh`), CI's two lines,
       `CLAUDE.md`'s five, `.gitignore`, the template scenario, seven trace
       pages, and 75 lines of docs, 60 of them outside `plans/archive/`.

     **A Cargo workspace is the same kind of change**, so the two are decided
     together. A root `Cargo.toml` over `mtgsim/` and `devgui/` gives one
     lockfile and one target directory where there are two of each, and
     moves every profile setting to the root: the dev GUI's opt-level-1
     engine (`setup-architecture.md` §7b's decision 5) would then reach
     `cargo test` in the engine too, unless a profile of its own carries it.

     **Reachability (2026-10-22):** reachable — not wrong in any game: a
     name, which a contributor reads first.

     **Sized:** the crate alone is one mechanical commit, a sweep anchored on
     `mtgsim::` and on the manifests' and the gate's names, the lockfiles
     regenerated: about 2,600 `mtgsim::` lines in the engine's `src` and
     `tests` and about 110 in the dev GUI's (2026-10-22), past the band and no
     logic. The
     directory adds about two dozen scripts, CI's four lines, the trace pages
     and 17 Rust lines that name `../mtgsim/`, ~150 lines with the docs, and a
     workspace ~20–40 of manifests and CI. **Slotted:** decided with the
     workspace no earlier than Phase 8's breadth (`roadmap-v2.md` §C), and by
     v1's release at the latest (§E), the owner at #216's review (2026-10-03).

### Found by SU-4's design review (2026-10-03)

209. **~~Scripted test answers are positions in the option list.~~ — ✅
     CLOSED 2026-11-01 (PR #305, `scripted-answers-by-identity`).** —
     archived. Every scripted pick, split and order names what it chose
     (`expect_picks`, `expect_allocation`, `expect_order`), compared by the
     function `index_of_logged_text` stands on, and the position forms are gone. A
     name that reads like another offered option is refused; such options
     keep their place among themselves, as the log's `(2 of 2)` does (item
     360), and `expect_yes` says yes to a "you may" whose one option the asking
     call creates. `picking(n)`, a policy, is item 361.
     **Reachability (2026-11-01):** closed — PR #305.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 209".

### Found by the why panel's design (2026-10-05)

210. **~~A debug build's trace carries records a release build's does not.~~
     — ✅ CLOSED 2026-10-06 (SU-8).** — archived. The debug-only order check's
     call in `apply_replacements` runs inside `unobserved` (`engine::audit`,
     since #278), so a debug build's trace and counters are a release
     build's. `phase_su8_integration_test` pins the look-ahead walks a release
     build writes, and failed on the tree before the fix.
     **Reachability (2026-10-06):** closed — SU-8.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 210".

### Found by SU-7, why an option is not offered (2026-10-05)

211. **The priority question never offers a mana ability.** CR 605.3a: "A
     player may activate an activated mana ability whenever they have
     priority". `activatable_abilities` keeps `AbilityType::Mana` out, so the
     engine offers one only in a cost's mana window (CR 601.2g). The why says
     so in the words of `CannotActivate::ManaAbility`. A player who wants to
     sacrifice an artifact to Krark-Clan Ironworks in response to its
     removal, which 605.3a allows, cannot, since no cost is being paid.

     **Reachability (2026-10-22):** reachable — wrong today: a play CR 605.3a
     allows and the window never offers, with Krark-Clan Ironworks
     registered. Over 20 `stress` games at seed 2026 (`--require "Krark-Clan
     Ironworks" --trace`), none of the 165 priority questions to its
     controller offered it, and all 226 mana windows did; the item's own
     board, a sacrifice in response to its removal, was not staged.

     **Sized:** offering them is a few lines in `can_begin_to_activate`, but
     it changes what the engine asks. Every priority point with an untapped
     land stops being a lone `Pass`, which `backlog.md` §2.22's rule 1
     answers for the seat, so the window and the random agent are asked far
     more: a fixture migration (item 209), and the agent's stream moves.
     **Slotted:** `mana-payment-solver`, a person's seat, which builds the shape decided below
     (C): one "add mana" entry offered at a priority question to a seat that
     asks for it. Item 162's design doc, slotted before, was
     `mana-architecture.md`, which put it there.
     **Designed (2026-10-05):** `mana-architecture.md` §3.11 prices four
     shapes on `close_out.py`'s board. Offered at every priority point, the
     abilities turn 1,749 forced points a game into decisions; the doc
     recommends one "add mana" entry offered to a seat that asks for it
     (`ClientPreferences`, A6j's mechanism), built in `mana-payment-solver`. **Decided (the owner,
     2026-10-05, at #224's review):** shape C, in `mana-payment-solver`.

212. **~~How cards are cast, activated and paid for has no census, and SU-7
     found three families with no owner.~~ — ✅ CLOSED 2026-10-05 (the
     census, #223).** — archived. `plans/references/cast-census.md` and its script
     count 127 families by status. The 77 found unowned each have an owner or
     an exclusion: `permission-architecture.md`, `cost-architecture.md` `remaining-costs`,
     item 162's design, SU-8, C, and one excluded. The census's §11 gives
     SU-7's four findings their v1 shapes, and its §12 says what it settles
     for item 162.
     **Reachability (2026-10-05):** closed — the census.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 212".

### Found by MA-1, the exact mana check (2026-10-05)

213. **What the inventory reads one way or not at all.** `oracle::mana_supply`
     (MA-1, #225) is exact for the pool, a permanent's {T} and its own
     sacrifice, Krark-Clan Ironworks' outlets, Doubling Cube's doubling, and
     every production a registered replacement effect or triggered mana
     ability changes. The shapes no registered card has are each read one
     way, named here with the way it errs and its owner:
     - **Not read, so under-offered:** a mana ability fed by mana in any shape
       but the Cube's (Signets, filters: `any-color-plus-painlands-plus-signets`), by life, counters or {Q}; a
       triggered mana ability whose amount is "that much" or whose type is
       "any type that land produced" (`any-color-plus-painlands-plus-signets`, `chosen-color-plus-could-produce`); a watcher that functions
       off the battlefield (no printed producer); two pool multipliers of
       different shapes, tried in timestamp order only; the pool's restricted
       units, which a pool multiplier copies free (item 33). The first card
       that adds mana "of any type that land produced" (Mana Flare) also
       plays Contamination's second ruling's second sentence: under
       Contamination it adds {B}, and still one (the card's doc names it).
     - **Not read, and not yet activatable:** a mana ability that functions
       from a hand, Elvish Spirit Guide's "Exile this card from your hand:
       Add {G}." `ManaSupply::read` takes permanents only, and
       `activatable_abilities` offers none from a hand until
       `permission-design` (item 147). When that lands, the inventory needs
       the same leg, or castability, X's range and a resolution's payment
       (`can_pay_as_it_resolves`, PR #324) all under-count, and Mana Leak
       would counter a spell unasked whose controller holds three of them.
     - **Read loosely, so over-offered:** a permanent that sacrifices itself
       for mana and is also what the cost's own sacrifice must take
       (Treasure, `any-color-plus-painlands-plus-signets`); two outlets of different abilities sharing fodder,
       each counted with all of it; a watcher limited to one use or once a
       turn, applied to every tap; a check past 4,096 leaves or six effects on
       one production, which leans yes by design (`mana-architecture.md`
       §3.3).
     **Widened by A6m's second PR (2026-10-14):** the inventory asks the
     dispatcher's `ManaAdded` test (`mana_added_arm_matches`) and not what the
     dispatcher asks around it, so two more shapes are read loosely, beside the
     limits above: a trigger condition that does not function where its source
     is (CR 113.6), and a source no player can see (CR 603.2f). The watchers
     are battlefield abilities, and no registered mana trigger has either
     shape. Asking them in the prediction would change what the random agent
     is offered, so they ride with the limits, to `mana-ability-costs`.
     **Two more shapes (2026-10-22, the item 6 audit's pass 3, rows 14 and
     10):** the inventory's prediction, `mana_trigger_adds`
     (`oracle/mana_supply.rs`), passes no referents for an intervening "if"
     and never predicts an `ActivatesAbility` arm, two under-offers; and it
     reads a `{T}` source that left before its event as it is now
     (`mana_added_arm_matches`' prediction passes `lki: None`), where the
     activation reads it as it last existed. Wild Growth has neither shape,
     and no registered `{T}` mana ability moves its own source. ~40–80 lines
     with `mana-ability-costs`.
     **Reachability (2026-10-22):** unreachable — no registered card has one
     of these shapes; the two MA-1 pools, Ironworks and the Cube, are read
     exactly, together and apart.
     **Sized:** with `mana-ability-costs` (`mana-architecture.md` §6, the owner, 2026-10-06),
     which reads every cost per `Cost` arm; the converters and Treasure stay
     `any-color-plus-painlands-plus-signets`'s, about 60 lines of the inventory.
     **Slotted:** `mana-ability-costs`, the check widened, which reads every cost per `Cost`
     arm; the converters and Treasure are `any-color-plus-painlands-plus-signets`'s.

214. **~~The random agent does not pay through Doubling Cube.~~ — ✅ CLOSED 2026-10-18 (PR #259, MA-2).** — archived.
     The agent holds a pool multiplier back until nothing else is offered,
     taps toward it when its doubling is the only source of a pip still owed,
     and pays its input with mana the cost does not need for a pip.
     **Reachability (2026-10-18):** closed — PR #259.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 214".

215. **What MA-1's review left for a hygiene pass.** Three cleanups the
     owner's review of #225 found, each changing no answer:
     - **The inventory a priority point shares is a bare
       `&OnceCell<ManaSupply>`** in five signatures, four of them `_with`
       functions each with a one-line twin that hands it an empty cell
       (`mana_helpers.rs`; `can_activate`'s is the fourth). The recommended
       shape is the checks as methods on one value holding the cell,
       `PlayerChecks::new(game, p).can_cast(card)`, which removes the four
       pairs; about 30 call sites, most in tests. `oracle::x_values` builds a
       cell of its own for `mana_payable`.
     - **The watcher memo's debug audit restores every counter by hand**
       (`Diagnostics::rewind_to`), as the frame memo's restores four
       (`rewind_layer_work`). Auditing a clone of the game instead, in debug
       builds only, removes both, provided the trace sink does not follow the
       clone.
     - **Helpers built more than once.** The permanents a player controls
       are still built inline in `legality.rs` (`legal_blockers`),
       `engine/costs.rs`, `engine/turns.rs` and `words/why.rs`, beside
       `oracle::board::permanents_controlled_by`. The first run of
       `plans/similar_functions.py` lists about eight engine candidates:
       `static_replacement` in three card files, `intrinsic_mana_ability`
       beside `mana_ability_single`, `ManaPool::can_pay` beside
       `can_pay_with_context`, and two pairs of prompt wrappers in
       `decision/ask.rs`.
     **Reachability (2026-10-22):** reachable — not wrong: each is the shape
     of code that answers correctly.
     **Sized:** about 150–250 lines in all. Slot: the hygiene pass of item
     6's close audit (`roadmap-v2.md` A6e), which asks the third question at
     every spine close since this review (`engineering-practices.md#the-spine-phase-audit`).

     **Re-read by the triggers midpoint audit (2026-10-08).**
     `similar_functions.py` reads 1,146 functions, 26 near-copy pairs and 7
     of one shape. The permanents a player controls are built inline at
     five sites, one more than counted above: `sacrifice_candidates`
     (`engine/costs.rs`), the untap step (`engine/turns.rs`),
     `ChoiceScope::ChoosersPermanents` (`engine/resolve.rs`, since
     2026-09-26; gone 2026-12-28, when the edict folded into the choose
     step's picker), `legal_blockers` and the why panel's blockers. The
     opponents are built twice: `replacement::pipeline`'s private
     `opponents_of`, and inline in `engine/resolve.rs`'s single-opponent
     recipient; `SetController(Opponent)` in `layers/compute.rs` counts seats
     on purpose, being CR 102.2's two-player answer that asserts above two.
     Untapped lands have no copies: the `!entry.tapped` reads are tap-cost
     checks. The `can_pay` pair stays here; the filter pair is item 229's,
     and the frame-capture pair item 236's.

     **Moved by A6l (2026-10-10).** The third cleanup is the duplicate
     inventory's now: the permanents, `legal_blockers` and the opponents are
     item 242's, the `can_pay` pair item 243's, the two `decision/ask.rs` wrappers
     item 246's, and `static_replacement` and `intrinsic_mana_ability` `card-layer-cleanup`'s
     ("Before card breadth" item 10). The first two stay here.
     **The card half landed in `card-layer-cleanup`'s first PR (2026-10-31):**
     `static_replacement` is one word in `cards/authoring/abilities.rs`, and
     CR 305.6's ability is `AbilityDef::tap_for`, which `mana_ability_single`
     and `intrinsic_mana_ability` both call.
     **Slotted:** `names-and-hygiene-sweeps`, the cleanup before release in
     Phase 10 (`route-review`, 2026-10-29), which takes the first two cleanups.

### Found by SU-8, what happened, from the trace (2026-10-06)

216. **~~The review pictures are drawn by a test no CI step runs.~~ — ✅
     CLOSED 2026-10-06 (the dev GUI audit, #228).** — archived. The dev GUI's
     CI job plays each board to its picture's frame and compares none, so a
     review board that stops reaching its picture's question fails the job;
     its first run drew all 21 in 18 s through Mesa's software Vulkan driver,
     and since 2026-10-23 it draws none (`SKIP_SNAPSHOTS`).
     **Reachability (2026-10-06):** closed — the dev GUI audit, #228.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 216".

### Found by the feedback-loop census (2026-10-06)

217. **~~`amount_reads` ends in a wildcard, where `condition_reads` lists
     every arm.~~ — ✅ CLOSED 2026-10-22 (PR #272, the item 6 audit's
     close-out).** — archived.
     Every `AmountExpr` arm is listed, so a new leaf is a compile error in
     the CR 613.8a pre-check, and `History` reads its source's "you".
     **Reachability (2026-10-22):** closed — PR #272.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 217".

### Found by CV-1b (2026-10-06)

219. **A target inside an `Effect::Conditional` a kicker or a mode gates is
     never announced.** `Effect::target_instances` (`for_each_target_instance`) walks into
     `Optional` since CV-1b, and into a sequence, a remembered effect and a
     reflexive trigger's. CR 601.2c announces a target that a cost or a mode
     requires only when that cost was paid or mode chosen (a kicker's), and
     any other target always. The second half landed with
     `pay-as-an-effect-resolves`, which Mana Leak's "if they don't, counter
     target spell" needed: the walk enters a `Conditional` unless
     `Condition::names_a_casting_choice`, and a false one steps the cursor
     past its targets. A target under `SpellWasKicked` or `ModeChosen` is
     still not walked.
     **Reachability (2026-11-13):** unreachable — no registered card has a
     target under a kicker's or a mode's condition.
     **Sized:** ~20–40 lines: the walk asks whether the cost or mode was
     chosen, which the instance list, stored on the def, cannot know.
     **Slotted:** `remaining-costs`, the cost actions (`cost-architecture.md`), which
     announces what each cost requires at CR 601.2b, and with it the first
     target a cost can make conditional (`backlog.md` §4's CR 601 cluster).

220. **"Except it has this ability" on an activated ability whose source
     lost it in response is refused.** `with_this_ability` finds the def on
     the source's effective list, or else in a trigger's binding. An
     activated ability's stack entry carries its effect but not its costs,
     so there is nothing to rebuild the def from, and the copy errs rather
     than gaining an ability with no cost.
     **Reachability (2026-10-22):** unreachable — no registered activated
     ability has "this ability"; Dimir Doppelganger and Lazav are
     unregistered.
     **Sized:** ~20 lines, the activated def carried on the stack entry.
     **Slotted:** `ironworks-loop`, beside its graveyard targets, with Dimir
     Doppelganger's activated "this ability" copy as the fixture (the Ironworks
     loop, moved off TR-7 on 2026-10-13).

222. **~~A copy row that carries a triggered ability opens the dispatcher's
     gate for the whole battlefield.~~ — ✅ CLOSED 2026-10-07 (PR #232).** —
     archived. A row naming its objects files the record kinds its
     triggered abilities read, and the dispatcher reads the objects off the
     rows only for a window carrying one of those kinds. On `performance`,
     `Candidate visits` 797.4 → 44.8 a game at two seats and 2,090.8 → 140.3
     at four, every gameplay row `IDENTICAL` and the audit agreeing;
     instructions per decision −1.21%.
     **Reachability (2026-10-07):** closed — PR #232.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 222".

### Found at #231's review (2026-10-07)

223. **~~A resolving ability's effects are attributed to its stack object,
     not to the object that has the ability.~~ — ✅ CLOSED 2026-10-08 (PR
     #234, TR-3b).** — archived. The event half landed in #233, and the row
     half in TR-3b: the ten sites that write a resolution's registry row
     read `ResolutionContext::effect_source`, and the battlefield sweep ends
     only the rows that end with their source (CR 611.3b, 611.2b).
     **Reachability (2026-10-08):** closed — PR #234.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 223".

### Found by TR-3c — the reflexive trigger (2026-10-09)

241. **~~A reflexive trigger's event is its arm's kind over the whole
     resolution, not "that action".~~ — ✅ CLOSED 2026-10-10 (PR #239, at its
     review).** — archived.
     Done: a reflexive trigger reads the records of "that action", the last
     instruction before it that took one (`ResolutionWalk::last_action`).
     **Reachability (2026-10-10):** closed — PR #239.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 241".


### Found by TR-3b — the returns and "until" (2026-10-08)

227. **An Aura that enchants a player has no host to enter attached to.**
     `PermanentState::attached_to` and `GameAction::Attach`'s host name an
     object. So an "Enchant player" Aura can neither resolve onto the
     player it targets (`engine/stack.rs`'s Aura branch errs on a player
     target) nor choose a player as CR 303.4f's host (`engine/returns.rs`
     refuses it loudly). 47 printed, 46 legal in Commander
     (`o:"enchant player" t:aura`, Scryfall 2026-10-08): the Curses.
     **Reachability (2026-10-23):** unreachable — no registered Aura enchants
     a player.
     **Sized:** an attachment that can name a player, and its readers (CR
     704.5m, `ObjectSet::Host`, the why panel, and TR-4b's: an entry's
     `EnterMods.attached_to` and the attachment records), ~150 lines with the
     first Curse.
     **Slotted:** `card-and-object-model`, which designs an attachment that can
     name a player and builds it before the decks for Curse of Opulence
     (`route-review`, 2026-10-29): the host's type on
     `PermanentState::attached_to` and `GameAction::Attach` and every reader of
     it (CR 704.5m, `ObjectSet::Host`, the why panel, TR-4b's attachment
     records). #234's slot with the first Curse predates the rule that puts a
     design on the route.

228. **~~An Aura that enters attached is attached by a direct write, and
     announces nothing.~~ — ✅ CLOSED 2026-10-14 (PR #252, TR-4b).** —
     archived. The host rides on the entry (`EnterMods.attached_to`), and the
     entry's performer attaches it and announces `Attached`.
     **Reachability (2026-10-14):** closed — PR #252.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 228".

229. **~~"Another" at resolution is refused, and the refusal reads as no
     candidate.~~ — ✅ CLOSED 2026-10-09 (PR #239, TR-3c).** — archived.
     Done: `matches_for_effect` asks a resolution's filters with its effect's
     source.
     **Reachability (2026-10-09):** closed — PR #239.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 229".

230. **CR 610.3a/b is answered only for a leaving.** An "until" whose event
     is anything else cannot say whether the event happened after the spell
     was cast or the ability triggered, since only a leaving's history is
     kept (the object's departure, by identity). So
     `GameState::until_has_happened` (`engine/returns.rs`) refuses that
     resolution loudly rather than guess. Palace Jailer's "until an opponent
     becomes the monarch" is the printed customer.
     **Reachability (2026-10-22):** unreachable — Banishing Light is the
     only registered "until", and it waits for a leaving.
     **Sized:** the event's records since the trigger's stamp, read by the
     same matcher, ~40 lines with the monarch's designation record. One more
     leg with it: an event recorded outside a batch is dispatched by
     `dispatch_unbatched`, and a cast's record reaches it with no provider
     (`put_on_stack.rs`), so a return due on one would be dropped;
     `return_until` asserts against it in debug builds. The leg is giving a
     cast's record its caster's provider, as the declaration of attackers
     has one (`combat/steps.rs`).
     **Slotted:** Phase 9, with the monarch (CR 724), where §13 already
     defers the designation atoms on §3.8's arm.

### Found by #233 — an ability's source (2026-10-08)

225. **~~A chosen-source shield is dropped when its source leaves, though the
     source can still deal damage.~~ — ✅ CLOSED 2026-10-09 (PR #239, TR-3c).**
     — archived.
     Done: the shield names its source by identity and no move ends it; damage
     says which existence dealt it.
     **Reachability (2026-10-09):** closed — PR #239.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 225".

226. **~~Cobbled Wings costs {1}; it prints {2}.~~ — ✅ CLOSED 2026-10-08
     (PR #234, TR-3b).** — archived. It costs {2}, with a test on its cost.
     **Reachability (2026-10-08):** closed — PR #234.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 226".

### Found by TR-3a — the delayed-trigger registry (2026-10-07)

224. **~~CR 603.7b's choice has no provider at an unbatched record.~~ — ✅
     CLOSED 2026-10-08 (PR #232, at its review).** — archived.
     `AttackersDeclared` dispatches with the declare-attackers step's
     provider (`emit_event_with_provider`), and a `Once` delayed trigger over
     `Attacks` with two attackers asks its controller which attack causes
     it.
     **Reachability (2026-10-08):** closed — PR #232.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 224".

### Found by the triggers midpoint audit (2026-10-08)

`roadmap-v2.md` A6k, under `spine-phase-audit.md`'s midpoint rule:
§9's hygiene pass, and a shape review of the trigger code TR-3c–TR-7 extend
(`engine/triggers/`, `engine/returns.rs`, `events/event.rs`,
`types/triggers.rs`), asking which lists hand a position across a call,
which facts the rules fix at a moment are recomputed later, where matching
is done outside the one matcher, and what a per-event path scans. Items 40,
138, 175, 215 and 229 gained a dated paragraph each, and
`triggers-architecture.md` §6.1's count of the leaves that read a departed
source live is corrected in place.

231. **~~`TriggerEvent`'s projections and the matcher end in a wildcard, so a
     new arm compiles with no "that object" and never matches; and
     `occurrences_of` has never had a caller.~~ — ✅ CLOSED 2026-10-08 (PR #237).** — archived.
     Each projection and the matcher end in an arm naming every variant, so a
     new one does not compile until each says what it is; `occurrences_of`
     deleted.
     **Reachability (2026-10-08):** closed — PR #237.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 231".

232. **~~`bound_reads` files `EffectPrimitive::ExileUntil` as reading nothing, and it
     reads its source.~~ — ✅ CLOSED 2026-10-08 (PR #237).** — archived.
     The arm reads `SOURCE`, so an ordering that decides whose leaving returns
     a card is asked.
     **Reachability (2026-10-08):** closed — PR #237.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 232".

233. **Three prompts in the trigger code hold what they have decided off
     `GameState`.** Item 40's invariant, at three sites its table does not
     list, all TR-1–TR-3b's:
     - **CR 603.3d's targets** (`place_one`, `placement.rs`). The entry is off
       `pending_triggers`, and its object on the stack with no `StackEntry`,
       when `announce_targets` asks. A fork there resumes with the trigger
       gone and a stack object nothing describes. The drain's doc says a
       clone at the *ordering* prompt resumes, which holds; the target
       prompt inside it does not. This is the trigger's half of item 40's
       violator 2, CR 601.2's announcement.
     - **CR 603.7b's choice** (`queue_delayed`, `delayed.rs`). A `Once` entry
       is removed from `delayed_triggers` before its controller is asked
       which event caused it, and the window's other matches, the
       `AbilityTriggered` records still to be emitted for CR 603.3b's second
       tier and the returns `take_returns_due` took off `until_returns` are
       locals of `dispatch_inner`.
     - **CR 303.4f's host** (`return_until`, `returns.rs`). The due returns
       are off `until_returns`, and the batch is a local, when the player
       chooses what a returning Aura enchants.
     A fork at any of them resumes a different game: a delayed trigger that
     never triggers, a return never made, a trigger lost.
     **Reachability (2026-10-22):** unreachable — nothing resumes a fork
     mid-round. Since CL-1, `clone_bound_test` and `fork_copies_test` clone
     at every decision of two or more options, and only a fork taken at a
     priority round's start is played on (item 41's test); the rest of a
     round is item 140's.
     **Sized:** ~100–150 lines: the entry being announced kept on `GameState`
     until its `StackEntry` is set (violator 2's `PendingCast`, for a
     trigger), the `Once` entry removed after its answer, and the due
     returns taken off the list after they move. What makes it a question
     now is what TR-4–TR-7 add: each brings prompts to these paths (CR
     603.3c's modes at placement, CR 603.5's "may"), and a prompt that keeps
     what it has decided on `GameState`, the drain's shape, needs no
     migration later.
     **`pausing-at-a-decision`'s design (#306, 2026-11-01) supersedes it**, as
     it does item 40's violators: a paused game keeps these three sites' state
     on its stack, and a fork rebuilds it by replay from the last priority
     prompt. The rule for new prompts the owner set on 2026-10-08 is withdrawn
     for decision 3's (`setup-architecture.md#7e-pausing-at-a-decision`).
     **Slotted:** `pausing-at-a-decision`, whose build after v0.5, with the AI
     harness, closes it as superseded.

234. **~~CR 610.3's waiting returns carry no id and announce nothing.~~ — ✅
     CLOSED 2026-10-09 (PR #238).** — archived.
     `UntilReturnId` on the return and its Waiting row; `UntilReturnMade`
     names it in the log.
     **Reachability (2026-10-09):** closed — PR #238.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 234".

235. **~~A delayed trigger's and an until return's "its owner" is the
     controller once the store has lost the source.~~ — ✅ CLOSED 2026-10-08 (PR #237).** — archived.
     Both entries carry the owner, read as each is made (`owner_now_or`).
     **Reachability (2026-10-08):** closed — PR #237.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 235".

236. **~~The dispatcher's frame capture is written twice, twice.~~ — ✅ CLOSED 2026-10-08 (PR #237).** — archived.
     One list of who names what (`for_each_naming_entry`), read by the capture
     and the hand-over, and one `capture_frame`.
     **Reachability (2026-10-08):** closed — PR #237.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 236".

### Found by A6l — the duplicate inventory (2026-10-10)

`roadmap-v2.md` A6l: `plans/similar_functions.py` widened to key each engine
function by its inputs, its reads and its tests, and its first report over
`main` read entry by entry in `plans/references/duplicate-inventory.md`, with
a blind calibration and a second opinion. Of 140 entries, 69 are merges. The
ones on the last-known-information and zone-change surface are items 176 and
177's inputs (a dated paragraph each); the rest are below. Item 215's
"helpers built more than once" moves to items 242–244 and `card-layer-cleanup`.

242. **~~The board's queries are built inline beside their helpers, or with no
     helper.~~ — ✅ CLOSED 2026-10-14 (PR #249).** — archived.
     Done: one helper each, beside `in_game` for a player's question and in
     `oracle/board.rs` for an object's. Four answers moved, on boards no
     registered card reaches: lethal damage, the resolving spell, a creature
     that is also a battle, a departed attack target. Whether a `PlayerRef`
     names a player went to item 245.
     **Reachability (2026-10-14):** closed — PR #249.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 242".

243. **~~The mana code restates a cost's demand five times, and
     `oracle/mana_supply.rs` restates the paths it predicts.~~ — ✅ CLOSED 2026-10-14 (PR #250).** — archived.
     Done: one `ManaCost::demand` for the seven tallies (the entry counted
     five), and the inventory asking the engine's predicates, one each. No
     answer moved; `colored_count` is gone.
     **Reachability (2026-10-14):** closed — PR #250.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 243".

244. **~~A resolution's affected set is skipped by seven primitives, and a
     restriction behind "as long as" has no leg at the prohibition gate's
     granted and copied routes.~~ — ✅ CLOSED 2026-10-14 (PR #249).** — archived.
     Done: ten primitives take `affected_permanents`, `Regenerate` and
     `GainControl` among them; a filtered "can't" is read live (CR 611.2c's
     second sentence); one peel sees through "as long as"; resolution's other
     copies are one helper each.
     **Reachability (2026-10-14):** closed — PR #249.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 244".

245. **~~Two `ObjectFilter` leaf tables answer differently where one refuses a
     leaf.~~ — ✅ CLOSED 2026-10-14 (PR #250).** — archived.
     Done: one table over each asker's `FilterReferents`
     (`layers-architecture.md` §3.4) and one `PlayerRef` predicate, every
     entry answering yes or no. Six answers moved, on boards no registered
     card reaches: a powerless object under `Not` (CR 208.3), `PowerLE` of
     one as the rules' no, Kleene's `Or`, `Owner` as the source's owner,
     `NotThisObject` where an asker now passes its source, and an entry copy's
     condition with no answer.
     **Reachability (2026-10-14):** closed — PR #250.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 245".

246. **~~The scenario format and the dev GUI compute seven facts twice.~~ — ✅
     CLOSED 2026-10-14 (PR #250).** — archived.
     Done: one helper each, in `mtgsim::scenario` and `ui`, which the editor
     and the snapshot call. Folded into A6m's second PR (the owner,
     2026-10-14): with no dev GUI notes there was no dev GUI PR to ride in.
     **Reachability (2026-10-14):** closed — PR #250.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 246".

247. **~~The trigger code applies a trigger's tail, queues it and folds its
     records in two places each.~~ — ✅ CLOSED 2026-10-25 (PR #289,
     `trigger-matcher-merges`).** — archived. Every T-entry merged or kept with
     its reason (#289's body): T1's tail, T2's queue, T3's fold, T4's
     `CreatedAt`, T6's candidate constructors, T7's tables with a pairing
     test over all 30 arms, T8's `extra_turn_current_or_queued`, T9's three, T12's
     `owner_of` with its two hand-overs kept, T14 re-read, T15's
     `named_objects`, T16's peel, T19's `mana_part`, T20's `object_roles`, T21's
     `has_first_or_double_strike`; the work-list's merge rows with them.
     **Reachability (2026-10-25):** closed — PR #289.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 247".

### Found by items 176 and 177's design (2026-10-10)

`replacement-architecture.md` §2b designed the zone-change record's whole
contract (`roadmap-v2.md` A6o). Asking when each fact is taken found one board
that is wrong today.

248. **~~A destruction's move is decided after the event has begun, so a
     replacement whose source died earlier in the same event is gone.~~ — ✅
     CLOSED 2026-10-12 (PR #244, RH-2).** — archived.
     Done: each surviving destruction's move is decided in phase 1, right
     after its group, against the board no member has changed
     (`GameState::decide_destruction_moves`), and performed right after its
     destruction in phase 2 (`BatchMember::inner_move`).
     **Reachability (2026-10-12):** closed — PR #244.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 248".

### Found by RH-1 — the act and the cause (2026-10-11)

249. **~~A trigger condition about this object leaving a zone other than the
     battlefield is never asked.~~ — ✅ CLOSED 2026-10-15 (PR #253, TR-4c).** —
     archived. Not the look-back the item proposed: a move outside CR 603.10a's
     classes is asked after the event, where it left the object (CR 603.10,
     702.29c; Yixlid Jailer's second ruling). Guerrilla Tactics registered.
     **Reachability (2026-10-15):** closed — PR #253.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 249".

### Found by RH-3 — the record's new object, its applied replacements and its moment (2026-10-12)

250. **~~"Them" over a record that is not a zone change is refused.~~ — ✅ CLOSED 2026-10-16 (PR #255, TR-5a).** — archived.
     "Them" reads the object that played the part its instruction names in
     each occurrence, over any record: damage, an attack, an entry.
     **Reachability (2026-10-16):** closed — PR #255.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 250".

### Found by the records' contract (2026-10-12, A6p)

`triggers-architecture.md` §3.12a asked five questions of every `GameEvent`
kind, of the binding and of `Lki`, after two blind calibration runs re-found
items 175–177. Calibration run 1 found items 251 and 252 in today's tree, and
TR-4's re-count found items 259 and 260. The sweep found the rest, re-slotted
item 131, and split TR-4 and TR-5 in four each. Counts are Scryfall's
`total_cards` with `game:paper -is:funny`, run 2026-10-12.

251. **~~"From anywhere" arms read the battlefield frame.~~ — ✅ CLOSED
     2026-10-14 (PR #251, TR-4a).** — archived.
     A `ZoneChange` arm reads the record's frame only when it looks back,
     at the dispatch and in the binding's readers. Compost registered.
     **Reachability (2026-10-14):** closed — PR #251.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 251".

252. **~~A surviving attachment's host is read after the event detached
     it.~~ — ✅ CLOSED 2026-10-14 (PR #251, TR-4a).** — archived.
     A look-back `Host` asks the departing host's frame what was attached
     to it. Demonic Vigor registered; ATOM-603.6e-002 covered.
     **Reachability (2026-10-14):** closed — PR #251.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 252".

253. **~~The countered records carry no frame.~~ — ✅ CLOSED 2026-10-15 (PR #254, TR-4d).** — archived.
     `SpellCountered` carries the spell as it was on the stack, entry included,
     and `TriggerEvent::IsCountered` reads it.
     **Reachability (2026-10-15):** closed — PR #254.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 253".

254. **~~A draw's place among its player's draws is read through a proxy, and
     a trigger cannot ask for it.~~ — ✅ CLOSED 2026-10-13 (PR #248, A6r).** — archived.
     Done: the history counts each card of a draw instruction as its draw
     ends, and the draw step's draws beside the turn rows; one `DrawFilter`
     is asked by `EventPattern::DrawCard` and `TriggerEvent::DrawsCard`.
     `DrawCause` went.
     **Reachability (2026-10-13):** closed — PR #248.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 254".

255. **~~A record names two objects, and the binding keeps one.~~ — ✅ CLOSED 2026-10-16 (PR #255, TR-5a).** — archived.
     Each occurrence keeps every object it is about, by the part it played, and
     each instruction names the one it reads (CR 608.2c). TR-5c gives the
     blocks' and the targeting's records their participants in the same way.
     **Reachability (2026-10-16):** closed — PR #255.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 255".

256. **"Copy that ability" has no stack object to copy.** `AbilityActivated`
     names the ability by identity, which two activations of one ability
     share. A placed trigger's stack entry keeps no `TriggerId`, so
     `AbilityTriggered.seq` finds nothing on the stack (CR 707.10).
     `TriggerBinding.triggered_by` is never written. 15 cards: `(o:"when " or
     o:"whenever ") o:"copy that ability"`, Illusionist's Bracers and Aboleth
     Spawn among them.
     **Reachability (2026-10-22):** unreachable — nothing copies an ability.
     **Sized:** ~30 lines of code and ~60 of tests: the stack object on
     `AbilityActivated`, the trigger's number on its stack entry, and
     `triggered_by` written or deleted.
     **Slotted:** `spell-copies`, which builds the copy of an ability that these cards
     read.

257. **Storm's count is planned and waits for `spell-copies`.**
     `triggers-architecture.md` §3.10 takes "each other spell that
     was cast before it this turn" (CR 702.40a) at the storm spell's
     `SpellCast` record, since a spell cast in response is not before it. It
     was left "authored with the first storm card". 33 cards: `kw:storm`.
     **Reachability (2026-10-22):** unreachable — nothing copies a spell.
     **Sized:** ~15 lines of code and ~50 of tests: every player's casts this
     turn on the record as it is dispatched, read by the copy count.
     **Slotted:** `spell-copies`, the first phase that can register a storm card, since
     storm copies spells.

258. **~~CR 400.7j's, 400.7e's and 701.17c's "public zone" is not asked.~~ — ✅ CLOSED 2026-10-15 (PR #254, TR-4d).** — archived.
     An effect finds what it moved in any public zone it went to, and a find
     refuses a hidden one.
     **Reachability (2026-10-15):** closed — PR #254.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 258".

259. **~~A newcomer to a zone is asked look-back arms of the event that brought
     it.~~ — ✅ CLOSED 2026-10-15 (PR #253, TR-4c).** — archived.
     A live candidate the window made answers no look-back arm of the window,
     a window being one event (`match_candidates`).
     **Reachability (2026-10-15):** closed — PR #253.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 259".

260. **~~An Aura's trigger does not find the Aura after its own CR 704.5m
     move.~~ — ✅ CLOSED 2026-10-15 (PR #253, TR-4c).** — archived.
     `TriggerBinding.source_found_in_graveyard`, set at dispatch for an Aura
     that left in the same event and by the CR 704.5m move, which
     `this_object` finds (CR 400.7f). Angelic Destiny registered.
     **Reachability (2026-10-15):** closed — PR #253.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 260".

261. **~~A redirected move's destination credits the replacement, and judges
     credit the resolving spell.~~ — ✅ CLOSED 2026-10-13 (PR #248, A6r).** — archived.
     Done: a `by` filter reads the record's stamp for the destination as for
     the act; `cause_asked_by` and `GameEvent::redirected_by` went.
     **Reachability (2026-10-13):** closed — PR #248.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 261".

### Found by an outside read of the tree (2026-10-13, at #246's review)

The owner commissioned a read of the history, the plans and the trigger code
for habits that cause rework. Two of its findings in the tree are live
violations that no item named. Each was checked against the tree before it was
filed. Its other findings went to the route: `roadmap-v2.md` A6q and `route-review`.

262. **~~An unbatched dispatch swallows its error, so triggers can vanish
     without a word.~~ — ✅ CLOSED 2026-10-13 (PR #248, A6r).** — archived.
     Done: the three emit doors return `Result`, and their 45 callers pass
     it on; a chain driven to the nesting limit fails the move that began it.
     **Reachability (2026-10-13):** closed — PR #248.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 262".

263. **~~CR 104.4b's draw is written outside the chokepoint.~~ — ✅ CLOSED 2026-10-21 (PR #268, TR-6).** — archived.
     Done: the draw is `GameAction::GameEndsInADraw`, performed and announced
     with `GameRule::MandatoryLoop` as its cause, and both of the engine's counts
     propose it: the state-based check that keeps performing, and the dispatch
     that keeps nesting. Loop detection itself is `roadmap-v2.md` `loop-detection`'s.
     **Reachability (2026-10-21):** closed — PR #268.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 263".

### Found by TR-4c — the other two look-back classes (2026-10-15)

264. **An exponential token board never finishes a game.** About twenty
     objects that copy Primal Vigor each apply its doubling once to one
     Saproling (CR 614.5), so Verdant Force's upkeep trigger asks for about
     2^20 tokens, and every new token copies it too. It is the CR's answer and
     nothing per object is wrong; the engine cannot hold the objects. Found
     on 2026-10-15 forcing Bridge from Below into every `stress` deck; pool
     changes since have reshuffled every seed's decks, so that seed no longer
     reaches the board, and no known seed does.
     **Reachability (2026-10-22):** reachable — not wrong today: the CR's
     answer, intractable. Primal Vigor, Verdant Force and the copy cards are
     all registered. A scenario stands in for the seed: Verdant Force and N
     Primal Vigors at a main phase, one game (`fuzz_games --scenario <file>
     --games 1 --max-turns 6`), took 0.2 s at 8 Vigors, 0.8 s at 10, 4.1 s at
     11 and 22.6 s at 12. That is about fivefold per Vigor, so the time grows
     with the square of the tokens or faster, and a `stress` run whose decks
     reach such a board can hang CI's `stress` step.
     **Sized:** the representation is `GameNumber`'s (`backlog.md` §2.28,
     `roadmap.md` D26): a group of identical tokens held as one object with a
     symbolic count, since every effect touches all of them, none of them, or
     a finite few, almost always far fewer than the total (the owner,
     2026-10-15, at #253's review). A design, not a patch; a harness bound
     (~30 lines, a game past an object count ends as a harness outcome beside
     the turn limit) is only a stopgap for the fuzz runs.
     **Slotted:** `loop-detection` (`route-review`, 2026-10-29), whose shortcut
     half owns `backlog.md` §2.28's `GameNumber`. The performance floors were
     read on a token board at the item 6 audit's readiness (2026-10-29,
     `fuzz_games --tokens`): floors 2 and 3 hold, and floor 1 fails from 50
     tokens a seat, which is item 354's.

265. **A card cast from a graveyard carries no frame.** CR 601.2a's move is
     silent (`// ALLOW(write, cast-rollback):`) and announced at 601.2i, so no batch frames
     it, and a card leaving a graveyard by being cast (flashback, escape) would
     reach a "leaves your graveyard" trigger with `lki: None` (CR 603.10a's
     second class; Syr Konrad, the Grim).
     **And the hand-over (2026-10-22, the item 6 audit's pass 3, row 42):**
     a mover's before-move half (the frame, the keepers, the unattach) is
     written for `perform_zone_change` and `leaving.rs`'s two performers, and
     `cast_spell` (`engine/put_on_stack.rs`) has none of it, so a cast from a
     graveyard would hand a waiting trigger no frame where an exile does. A
     cast runs outside a batch, so its frame is `lki_now`'s: ~5 lines and a
     test beside the 15 above.
     **Reachability (2026-10-22):** unreachable — no registered card can be
     cast from a graveyard (`permission-architecture.md`, which `backlog.md`
     §2.3 graduated to).
     **Sized:** ~15 lines: the cast frames the card before its silent move and
     hands the frame to the 601.2i announcement.
     **Slotted:** `permission-design`, whose design sizes casting from a non-hand zone.

266. **~~A card whose one trigger is on itself leaving a zone keeps the zone
     map non-empty wherever it is.~~ — ✅ CLOSED 2026-10-15 (PR #253, TR-4c).** —
     archived. An ability whose every condition is the object itself moving
     waits off the battlefield on `newcomer_trigger_sources`, asked only by the
     window that made the object a newcomer.
     **Reachability (2026-10-15):** closed — PR #253.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 266".

### Found after TR-4d (2026-10-16)

Trace page: `plans/traces/tr-4d-control-is-announced-by-a-sweep.html` — the
control sweep read by read on the three boards its findings came from: a
steal ending at cleanup, the first control row, and Ray of Command's rows
with no batch between them; written at the item 6 audit's pass 5.

267. **~~A permanent whose controller changes stays in combat.~~ — ✅ CLOSED 2026-10-16 (PR #255, TR-5a).** — archived.
     The control sweep removes each changed permanent from combat as part of
     the change (CR 506.4); a blocked attacker stays blocked (CR 509.1h).
     **Reachability (2026-10-16):** closed — PR #255.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 267".

### Found by TR-5a's design (2026-10-16)

268. **"That player" is one projection per arm, and two records give it two
     candidates.** Since TR-5a each instruction names the object participant
     it reads (TR-5a's decision 2, `plans/archive/triggers-architecture-landed.md`; CR 608.2c).
     `EffectRecipient::TriggerEventPlayer` still reads one fixed player per arm
     (`TriggerEvent::player_of`), and a zone change's is its owner. 4 cards
     mean the controller as it left, `(o:"when" or o:"whenever") o:"opponent
     controls dies" o:"that player"`, beside 4 that mean the owner,
     `(o:"when" or o:"whenever") o:"into an opponent's graveyard" o:"that
     player"`. Counters' "that player" (the object's controller or the putter)
     is the other.
     **Reachability (2026-10-23):** unreachable — no registered card's "that
     player" has two candidates.
     **Sized:** ~40 lines of code and ~60 of tests: "that player" names its
     participant as the object readers do, a player the record names or an
     object participant's owner or controller, and the existing
     `TriggerEventPlayer` uses migrate.
     **Re-checked 2026-10-16 (TR-5e's re-count, `triggers-architecture.md`
     §12):** the attack arm's "that player" is this item's too. One
     declaration holds a triggering event for each attacker or each
     defender, each with its own player, and `player_of` reads only the
     record.
     Found the same day, in TR-5e's build: "that player" that finds nobody
     reaches `resolve_player_for_self`, whose default is the controller, so
     "that player loses 2 life" with no player costs the controller 2. TR-5e's
     two new player readers skip the instruction instead; this item's
     participant reader does the same.
     **Re-checked 2026-10-26 (#296's census, item 341):** "that player"'s
     words are arms of `PlayerRef` (`TheEventsPlayer`, `ControllerOf`,
     `OwnerOf`, `ForEachPlayer`), not a `PlayerAntecedent` beside it; the fold
     PR adds the arms the existing spellings need, and this item the rest.
     #295's design note records the change before its player half builds.
     **Slotted:** `resolution-recipients-and-amounts` builds it (the card-homed triage, 2026-10-23):
     "that player" names its participant as the object readers do (CR 608.2c)
     and the existing `TriggerEventPlayer` uses migrate, with fixtures for a
     stolen creature dying under "whenever a creature an opponent controls
     dies, that player …" and an attack trigger's "that player" at three
     seats.

269. **A value of an object is seven `AmountExpr` variants, one per object and
     value.** `ThisObjectsPower`, `ThisObjectsCounters`, `TargetPower`, `TargetToughness`,
     `TriggerEventPower`, `TriggerEventToughness` and `AffectedManaValue` are each
     "a value of some object": which object (the source, a target, a
     triggering event's participant, the object affected) crossed with which
     value (power, toughness, mana value, counters of a kind). A new pairing
     needs a new variant, and printed cards ask for many: 265 say "equal to
     its power" (`o:"equal to its power"`), 51 "its toughness" (`o:"equal to
     its toughness"`) and 174 a mana value (`(o:"its mana value" or o:"that
     card's mana value" or o:"that creature's mana value")`). Found at #255's
     review (the owner, 2026-10-16).
     **Reachability (2026-10-22):** reachable — not wrong today: every
     registered card's pairing has its variant; the cost is the next one.
     **Sized:** ~60 lines of code and ~40 of tests, most of them the card
     files' literals: one `AmountExpr::ValueOf(which object, which value)`,
     the object word shared with `ObjectAntecedent` (`ConditionObject` until
     TR-5e's review) and TR-5e's `AttackedBy`.
     **Slotted:** `resolution-recipients-and-amounts`,
     beside item 299, which reads `ThisObjectsPower` at resolution.

270. **~~"Defending player" for a creature that left combat and stayed on the battlefield names nobody.~~ — ✅ CLOSED 2026-10-17 (PR #257, TR-5f).** — archived.
     Removal from combat is a record, and the combat's history keeps what
     each creature was attacking as it left (CR 508.5's second sentence).
     **Reachability (2026-10-17):** closed — PR #257.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 270".

271. **CR 802.2a's choice where nothing the controller picks settles it.**
     TR-5e's `PlayerRef::AnyDefendingPlayer` is "any defending player",
     which is the choice exactly where the controller's pick settles it: one
     target's filter (Yare, Blaze of Glory, False Orders). Three shapes need
     the choice made and kept: the same player read twice (two targets, or a
     target and then "that player loses 2 life"), every creature that player
     controls, and the player acted on, which `resolve_player_ref` refuses
     loudly with two or more. And "activate only if defending player
     controls …" (Arcum's Sleigh, Kjeldoran Guard) cannot be written at all:
     `ActivationRestriction` has no condition form. Found at TR-5e's review
     (`triggers-architecture.md` §12, decision 10).
     **Reachability (2026-10-22):** unreachable — no registered card names a
     defending player with no creature.
     **Sized:** the kept choice, asked as the stack object is made and kept
     on its entry, ~90 lines of code and ~150 of tests (decision 10's
     costing); the activation's condition is `cant-cast-play-or-activate`'s own check.
     **Slotted:** `cant-cast-play-or-activate`, the read-side choice points, whose cast, activation
     and target checks the choice is asked in.

### Found by TR-5f (2026-10-17)

272. **"For each opponent, create a token … tapped and attacking that player"
     has no player to name.** Six printed cards create one token per opponent,
     each attacking *that* opponent (Adeline, Resplendent Cathar; Ainok Strike
     Leader; Endless Foot Assault; Shredder, Shadow Master; Stampede Surfer;
     Veteran Soldier: `o:"tapped and attacking that"`, 2026-10-17). "Not you"
     (`PlayerSet::Opponents`) names the set and not the pairing: a candidate
     list of every opponent lets the controller send every token at one of
     them, which the card forbids at three seats or more. The pairing is an
     iteration that binds "that player" to each opponent in turn, and
     `Effect::ForEach` is unbuilt: its resolution refuses every instruction
     ("not yet implemented"), and its `Selector` has no players. TR-5f's
     `EntersAttacking::Player` names one player in the instruction's player
     vocabulary, which is what the iteration would bind. The same iteration
     is CR 702.141a's encore (26 cards, `keyword:encore`): "for each
     opponent, create a token that's a copy of this card that attacks that
     opponent this turn if able", where the binding feeds an attack
     requirement (`cant-effects-architecture.md`'s `combat-restrictions`) rather than the
     entry, since the tokens are created before combat. A missing facility,
     not a deferral of TR-5f's: every other way to say the defender is built.
     **Reachability (2026-10-23):** unreachable — no registered card runs an
     instruction once for each player, and `Effect::ForEach` refuses at
     resolution.
     **Sized:** `Effect::ForEach` built, with a players `Selector` that binds
     each player as the instruction's named player, ~60 lines of code and ~80
     of tests.
     **Slotted:** `resolution-recipients-and-amounts` builds it (the card-homed triage, 2026-10-23):
     `Effect::ForEach` over a players `Selector` that binds each player as the
     instruction's named player, with a three-seat fixture "for each opponent,
     create a 1/1 token tapped and attacking that player"; encore's attack
     requirement stays `combat-restrictions`'s.

### Found by MA-2 (2026-10-18)

273. **`ChooseXValue`'s set form has no producer.** `OfferedNumbers::Set` is the
     prompt's shape for legal values of X with a gap (Tamiyo, Compleated Sage's
     −X over cards of mana value 0, 1, 4, 6 and 7), asked by `pick_n` over
     `DecisionOption::Number`. No rule MA-2 builds cuts a gap, so only tests
     build one: the random agent answers only from it, a scripted number and a
     replayed log line answer it by value, and the scenario word `x N` refuses
     a value it leaves out (`mana-architecture.md` §3.7; decision 1 in the
     archive's "MA-2"). The first cut with a gap is the producer, and gives
     each gap its typed reason in the why (`words/why.rs`' `x_refusals`). CR
     606.6's cut on a loyalty −X is an interval, from 0 to the loyalty, which
     the `(min, max)` form holds; the set form comes with a target or choice
     "with mana value X".
     **Reachability (2026-10-23):** unreachable — no registered card cuts the
     values of X.
     **Sized:** each cut with its surface (`mana-architecture.md` §3.7's
     owners): the cut's set built in `oracle::x_values` and its reason's
     line, ~30 lines each beside the surface's own.
     **Slotted:** `ironworks-loop`, at the card-homed triage (2026-10-23), beside item 274:
     a cut "with mana value X" reads a mana value, and `ironworks-loop` builds the first
     filter that does; the first cut with a gap is the producer (Detonate;
     Tamiyo, Compleated Sage once `remaining-costs` gives a loyalty ability its cost).

274. **A cost change that applies by a spell's mana value makes the bound
     on X piecewise.** On the stack a spell's mana value counts X (CR
     202.3e), so a change whose filter reads it applies at some X and not
     others: Krosan Drover, Thryx, Spectacle Mage, The Scarlet Witch and It
     That Heralds the End reduce, Reidane increases (2026-10-17). With one, a
     larger X can cost less (Stonecoil Serpent under Krosan Drover costs
     `{5}` at X = 5 and `{4}` at X = 6), the payable values gain a gap, and
     the least X need not be the cheapest, so the gate's one check at the
     least X under-offers. No `ObjectFilter` arm reads a mana value, so the
     total is one affine piece. `cost_determination::gather`'s `applies_to`
     asserts in debug that no cost change applying to an X spell has a
     filter that reads `MANA_COST` (`engine::layers::board::
     filter_reads_mana_value`), so the first such arm fails a test.
     **Reachability (2026-10-23):** unreachable — no filter can read a mana
     value.
     **Sized:** the thresholds (`X ≥ ceil((m − the rest's mana value) / k)`)
     cutting `ManaComponent` into pieces, one division a piece, and the gate
     testing each piece's first X: ~60 lines of code and ~80 of tests,
     beside CR 202.3e's on-stack mana value (`cost-architecture.md`'s `hybrid-and-phyrexian-payment`
     row) (`mana-architecture.md` §3.7).
     **Slotted:** `ironworks-loop`, the Krark-Clan Ironworks loop, at the card-homed triage
     (2026-10-23): it builds the first `ObjectFilter` arm that reads a mana
     value (Scrap Trawler's "lesser mana value"), the day
     `filter_reads_mana_value`'s assertion can first fire, so the piecewise
     bound is designed with that arm, beside item 273's set form.

275. **~~Delayed triggers from one template and one source still ask their
     order.~~ — ✅ CLOSED 2026-10-19 (PR #263, TR-5d).** — archived.
     `SOURCE` compares the source by identity and the last known information
     each entry kept of it, and `AmountExpr::X` reads a new
     `TriggerBindingReads::X`, so Protean Hydra hit for three asks nothing at
     the end step and delayed draws of X = 2 and X = 5 still ask.
     **Reachability (2026-10-19):** closed — PR #263.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 275".

276. **~~Three dev GUI notes from MA-2's manual testing.~~ — ✅ CLOSED 2026-10-18 (PR #260).** — archived.
     The why panel wraps instead of widening, the payment step greys a source
     waiting on mana, and a prevention is announced as `DamagePrevented`.
     **Reachability (2026-10-18):** closed — PR #260.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 276".

### Found by TR-5c (2026-10-18)

Number 277 was withdrawn in #260 and is not reused.

278. **A creature an effect makes a blocker, or puts onto the battlefield
     blocking, writes no record.** CR 509.3a's "becomes a blocker as the
     result of an effect" and 509.4's creature put onto the battlefield
     blocking (Aetherplasm) each trigger, or do not, by rules the block arm
     reads off its record. CR 509.3c's "becomes blocked by an effect" is
     built (`EffectPrimitive::BecomeBlocked`, `GameEvent::BecameBlocked`, and the
     debug check that a performer's new block has its record; PR #284).
     What is left needs the arm first: "whenever a creature blocks a
     creature" (CR 509.3b, which an entered blocker never triggers) and
     "becomes blocked by a creature" (509.3d, which it does) are one shape,
     `BlockOccurrence::Block` over two filters, so the arm cannot say which
     side it watches.
     **Reachability (2026-10-23):** unreachable — no registered card makes a
     creature a blocker or puts one onto the battlefield blocking.
     **Sized:** the arm's watched side, ~20 lines; the entry's blocking (its
     controller's choice of attacker, CR 509.4a's refusal) and its record,
     ~60; ~80 of tests, ATOM-509.4-001 among them.
     **Slotted:** `layers-combat-and-counters` builds it
     with the combat builds, the arm's watched side decided first (moved
     there on 2026-10-23 by PR #284, which built CR 509.3c's half).

279. **The "this turn" object facts whose mechanics are not built.**
     `ObjectFilter::ThisTurn` and `ThisCombat` ask `ObjectFact`'s facts. TR-5c's
     census found each with its writer; built are the combat's, "entered",
     the damage facts (PR #262, TR-5h), and since PR #284 "died" (CR
     700.4) and the zone-change facts ("milled", "discarded", "put into a
     graveyard", `ObjectFact::PutHere`), each read off the history log's
     rows by the object the move made (CR 400.7), "was cast" (the
     permanent's CR 400.7d facts) and "came under your control" (its
     control's start), with the debug check that each zone change writes its
     row. Left: "crewed" and "saddled" (13 cards), keywords not built, and
     "turned face up" (1).
     **Reachability (2026-10-23):** unreachable — no registered card asks one
     of these facts.
     **Sized:** each ~15 lines and ~30 of tests with its writer.
     **Slotted:** "crewed" and "saddled" with crew and saddle, whose tapping
     cost is `remaining-costs`'s, and "turned face up" with
     `face-down-and-morph`.
     **Shaped at TR-5c's review (the owner, 2026-10-18):** for TR-5d's design,
     one history of what each object did this round, the combat's rows
     generalized (an object, the turn, the combat and a fact), which these
     facts join rather than a struct each. Its rows sit behind one `Arc`, so
     a clone shares them and the clone floors do not move; the first write
     after a fork copies them, about 25 rows of ~48 bytes at four seats over
     the round they are kept, from the close-out's four-seat counters. The
     cost to design is the layer memo's gate: one, `GatedWalkInput::Histories`,
     serves every history today, so once a static's layer row reads one,
     every history write re-walks (no registered static reads one yet). Gate
     it by the rows a read touches, noted inside the lookup that scans them,
     never by the fact a card names: "was blocked" reads the blockers' rows,
     "this combat" the combat count, a filter over two facts both, so no
     reader can leave a dependency out. A write that rewrites every row (the
     turn's retain) trips every key, and the layer memo's audit, which re-walks
     fresh against each hit in a debug build, catches a key the lookups miss.
     **The damage half built (2026-10-19, PR #262, TR-5h):** the history log
     is that one history, kept for the whole game, its gate keyed by kind of
     row; `ObjectFact::WasDealtDamage` and `DealtDamageTo { player, combat }`
     read its damage rows. The zone-change facts, "was cast" and "came
     under your control" built at PR #284 (above).

280. **~~No amount reads a player's turn summary.~~ — ✅ CLOSED 2026-10-19 (PR #262, TR-5h).** — archived.
     `AmountExpr::History(span, count)` reads a `HistoryCount` as a number,
     in a layer and at resolution, narrowed by its `of` like any count.
     **Reachability (2026-10-19):** closed — PR #262.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 280".

281. **`EffectRecipient::AllOf` refuses an instance of "target".** "Exile
     this creature and target creature without flying that's attacking you"
     (Hunting Kavu) groups a target with this object. A target member needs
     its place in the announcement's order (`Effect::target_instances`) and its own
     CR 608.2b fizzle, so `resolve_group_member` refuses it loudly.
     **Reachability (2026-10-23):** unreachable — no registered card joins a
     target.
     **Sized:** the instance walk into `AllOf`, and the member's fizzle,
     ~30 lines of code and ~50 of tests.
     **Slotted:** `resolution-recipients-and-amounts` builds it (the card-homed triage, 2026-10-23):
     the instance walk into `AllOf` and the target member's own fizzle (CR
     608.2b), with a fixture "exile this creature and target creature without
     flying that's attacking you".

282. **~~`AbilityActivated.from` is written as the battlefield by both
     producers.~~ — withdrawn at TR-5c's review (2026-10-18), before it
     landed.** `source_before_paying` reads the source's zone before the
     costs are paid, so the record says where the ability was activated from
     and an activation off the battlefield writes its own zone.

283. **The activation arm cannot ask about a loyalty ability.** "Whenever you
     activate a loyalty ability" is 8 cards (`o:"activate a loyalty ability"
     (o:whenever or o:when)`), and no card has a loyalty ability until `remaining-costs`'s
     cost arms and `permission-architecture.md`'s timing build them.
     `ActivatesAbility` has no field for it, so such a card cannot be
     written, rather than written wrong.
     **Reachability (2026-10-23):** unreachable — no loyalty ability exists.
     **Sized:** a `loyalty: Option<bool>` on the arm and the record, ~15 lines
     and ~30 of tests.
     **Slotted:** `remaining-costs`, at the card-homed triage (2026-10-23): no ability is a
     loyalty ability until `remaining-costs`'s counter arms make its cost, with
     `permission-architecture.md`'s CR 606.3 timing beside them, so the build
     that makes the first writes on the activation's record whether it is one,
     and the arm reads it.

284. **~~Nothing flags an item slotted with its first registered card when the
     card arrives.~~ — ✅ CLOSED 2026-10-26 (PR #294, moot).** — archived.
     The slot it guarded was retired at #294's review (the owner,
     2026-10-26): every open item names a phase or a row, so none waits on a
     card's registration, and `check_state_of_play.py --check` fails one that
     does.
     **Reachability (2026-10-26):** closed — PR #294.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 284".

285. **Nearly 90 engine functions return tuples whose parts only their docs
     name.** 69 pairs, 9 triples and 2 four-tuples outside the card
     definitions and the test modules, counted at TR-5c's review, and eight
     more pairs since by a census of the same method (2026-10-22). Some are
     one thing (a map's entry, `(ManaType, u64)`); others are several answers,
     `scenario::text::player_word_text -> (String, String, bool)`,
     `placement::ability_state -> (bool, u32)`, `GameEvent::lki ->
     Option<(&Lki, Zone, PlayerId)>`. `engineering-practices.md#names`'s rule
     10, adopted at that review (the owner, 2026-10-18), says which is which.
     **Reachability (2026-10-22):** reachable — not wrong: a reader's cost.
     **Sized:** sort the 88 by the rule, then a struct or a split for each
     that fails, mechanical; ~150–300 lines, counted before it runs.
     **Slotted:** `names-and-hygiene-sweeps`, the cleanup before release in
     Phase 10 (`route-review`, 2026-10-29), beside its naming sweep.

### Found by TR-5h (2026-10-19)

Trace page: `plans/traces/tr-5h-every-history-read-is-a-scan-of-one-log.html`
— a span count, the damage facts and the layer memo's gate, each read as a
scan of the history log, and the place in a turn that reads a tally since
#265; written at the item 6 audit's pass 5.

286. **~~A history row keeps a frame, not the store's facts beside it.~~ — ✅ CLOSED 2026-10-23 (PR #284, `history-and-frame-records`).** — archived.
     `Lki` keeps whether its object was a token; a row about an object that
     had left by its event keeps its record's last known information, which
     a history count hands its filter; the `Token` leaf reads it. A debug
     check fails a filter leaf that asks the store about an object whose
     last known information its asker holds.
     **Reachability (2026-10-23):** closed — PR #284.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 286".

287. **The scenario names its casts and counts the rest.** A save writes each
     cast by its card's name (`setup-architecture.md` §5.1), so a count
     narrowed by what its spells were reloads exactly. Draws, deaths, attacks
     and damage are written as counts, and a card that narrows one of those
     on a reloaded board asks rows with no frame, which is loud in a debug
     build. No registered card narrows one; the round-trip test would meet it
     first. Entries are not written at all: "arrived this turn" sets the
     permanent's entry turn, which `ObjectFact::Entered` reads, and no entry
     row, so a count of the turn's entries on a reloaded board would miss it
     (item 306's decision, 2026-10-23).
     **Reachability (2026-10-22):** unreachable — no registered card narrows
     a count of draws, deaths, attacks or damage.
     **Sized:** a word per fact naming its objects, as `cast <card>` does,
     each ~40 lines with its test.
     **Decided by `pausing-at-a-decision`'s design (#306, 2026-11-01), its
     decision 1, B, taken:** no word per narrowed fact. A scenario starts at a
     turn's beginning and the turn is played; a board written from a game is
     that beginning plus the turn's answers, so this turn's rows are played,
     never written. Three words cover the spans before a turn (`attacked last
     turn`, a player's attack last turn, an object's damage over the game), and
     the mid-turn words leave the grammar (`setup-architecture.md#7e-pausing-at-a-decision`).
     **Slotted:** `pausing-at-a-decision`, whose build after v0.5 writes a
     game's board as its turn's beginning and closes this item.

### Found by TR-5d (2026-10-19)

288. **"Prevented this way" cannot name the effect, nor the damage's source.**
     `DamageIsPrevented` reads any prevention effect applied to its
     recipient's damage, which is Selfless Squire's reading (its second
     ruling). Five triggers watch their own effect instead
     (`(o:"is prevented" or o:"are prevented") (o:whenever or o:when)`, 6
     cards less the Squire, 2026-10-19), and their texts (2026-10-20) need
     three things, not one field:
     - **CR 607.2h's linked abilities.** Phyrexian Vindicator's static
       prevention and its "when damage is prevented this way" trigger are
       printed in one paragraph, so the trigger refers only to that static
       ability's actions (Outfitted Jouster's too, a digital card). Linked
       abilities are `linked-abilities`'.
     - **The prevented damage's source.** Judgment of Alexander's "whenever
       damage from a creature is prevented this way ... to that creature" and
       Samite Ministration's "from a black or red source" ask it, and
       `DamagePrevented` carries none, by TR-5d's design, since one
       application can cover several sources. The record would carry each
       source's share.
     - **A delayed trigger that remembers the effect its resolution
       created.** New Way Forward's and Samite Ministration's "this way" is
       the prevention their own spell made, and New Way Forward's "that
       source's controller" is its chosen source (CR 609.7a).
     **Reachability (2026-10-22):** unreachable — no registered card asks
     which effect prevented the damage or what dealt it.
     **Sized:** a design first: the record's per-source shares, the arm's
     `by` naming a linked static ability or a remembered effect, and CR
     607.2h's link; then ~100–150 lines of code and ~150 of tests, with
     Phyrexian Vindicator and Samite Ministration.
     **Slotted:** `linked-abilities` (`route-review`, 2026-10-29), which
     designs CR 607's links; moved from "the first registered card" at TR-5d's
     review (the owner, 2026-10-20), since the record's shape and the link are
     design questions rather than a card's.

289. **~~No amount reads the damage, or its excess, that a resolution
     dealt.~~ — ✅ CLOSED 2026-10-20 (PR #263, TR-5d's review).** — archived.
     `AmountExpr::DamageDealtThisWay` and `ExcessDamageDealtThisWay` sum the
     damage records the resolution performed, which the event window holds
     until it ends (`EventWindow::resolution_records`), from
     `ResolvingObject::began_at`. Goblin Negotiation is registered and
     pooled.
     **Reachability (2026-10-20):** closed — PR #263.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 289".

290. **~~A record's frame for a control change, a kept move or an unattach is
     read at the match and not at resolution.~~ — ✅ CLOSED 2026-10-20 (PR
     #263, TR-5d's review).** — archived.
     At resolution an object still in its zone is read as it is (CR 608.2h),
     so only two gaps were real: a control change's and a kept move's object
     as the ability triggers (CR 603.10d), now read off their frames, and an
     unattach's end that left in the same event, whose frame the record now
     carries.
     **Reachability (2026-10-20):** closed — PR #263.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 290".

291. **~~Three things are each written as several types.~~ — ✅ CLOSED 2026-10-25 (PR #291, `one-fact-one-type`).** — archived.
     `Selector` is an `ObjectSet`, which `AmountExpr::CountOf`,
     `CardTypesAmong` and `Effect::ForEach` take: a hand is `ObjectSet::hand`,
     still counted by its size and reading no card (CR 402.3), and every
     evaluator refuses a set it refused as a selector. An object or a player
     is `ObjectOrPlayerId` by id (`ResolvedTarget`, `DamageTarget` and
     `CounterSubject` merged, and `EventSubject` an `Option` of it, `None` for
     an event about the game) and `ObjectOrPlayer` by reference (`TargetRef`
     merged), both in `types::ids`, the role in the field's name:
     `DamageDealt` and `DamagePrevented` name their `recipient` where they
     said `target`. Row 64's `CountersOn` and `TargetSubject` are one
     `ObjectOrPlayerSubject` with one matcher; `DamageRecipient` and
     `DefenderFilter` keep theirs. What an effect is affecting is one
     `AffectedSet` on `ReplacementDef` and both `Restriction` arms, objects,
     players or both, asked by one `set_affects` of the merged subject. Its
     A/B read every gameplay row identical on both pools at two seats and
     four, so the verdict stood: reachable — not wrong.
     **Reachability (2026-10-25):** closed — PR #291.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 291".

292. **A one-player instruction whose player is gone acts on its controller
     instead.** — ✅ closed. `player_acted_on` answers "you" for a verb
     written on its controller and otherwise the first player the recipient
     found who is still in the game, or no one, and each of the 13 verbs
     does nothing for no one. Vindictive Lich's discard mode, its opponent
     gone, no longer discards its controller's hand (shown failing first),
     and a registry test refuses a player verb written on a recipient that
     can name no player. As filed:
     `resolve_player_for_self` (`engine/resolve.rs`) finds the one
     player for 13 primitives: a draw, a discard, a mill, a gain, a loss, a
     life total set, a scry, a token's controller, an extra turn, a win, a
     loss of the game, counters, and the top cards put into a hand. For
     "target player", "that player" and "defending player" it returns the
     first player its list holds, and `ctx.controller` when the list is
     empty; every recipient it does not name falls to `ctx.controller` too.
     Two boards answer wrong:
     - a spell with a "target player" and another target, whose player
       became illegal while the other did not: the spell resolves and does
       nothing to the illegal target (CR 608.2b), but the controller draws;
     - a "that player" whose binding finds nobody (CR 603.6).
     Found at TR-5d's review beside `DealDamage`'s `Controller` gap (#263),
     which was the same shape.
     **Row 39 (2026-10-22, the item 6 audit's pass 3):** two more of the
     shape. `named_player` (`engine/resolve.rs`) answers `Ok(None)` for a
     `TriggerEventPlayer` on an arm with no player where `resolve_player_for_self`
     answers the controller, who draws; and `EntersAttacking::Player`. Both
     inside the 60–80 lines below.
     **Reachability (2026-11-15):** closed — PR #330, brought forward with
     item 425 (its decision 4). It had been reachable: Vindictive Lich at
     three seats, measured at the design stop.

293. **~~Every state-based check walks every object twice.~~ — ✅ CLOSED 2026-10-21 (PR
     #267, CL-1).** — archived.
     The doors into a zone note what CR 704.5d or 704.6d can match on
     `GameState::arrivals_since_last_sba_check`, which each check reads in place of the two
     walks and clears before it performs (`clone-architecture.md`
     decision 5).
     **Reachability (2026-10-21):** closed — PR #267.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 293".

### Found by TR-6 — state triggers and the draw (2026-10-21)

294. **A copy of a state trigger on the stack would keep the original from
     triggering again.** CR 603.8's "doesn't trigger again until the ability
     has ... left the stack" is read off the queue and the stack by the
     ability's identity (`state_trigger_has_not_left_the_stack`,
     `engine/triggers/state.rs`). A copy of the ability (CR 707.10) carries
     the original's identity, so once the original has left, the copy still
     on the stack would answer for it.
     **Reachability (2026-10-22):** unreachable — nothing copies an ability
     until `spell-copies`.
     **Sized:** ~10 lines: the read skips an entry that is a copy, which `spell-copies`'s
     entry says it is.
     **Slotted:** `spell-copies`, which builds ability copies.

295. **`TriggerOrigin::Rule` has no inherent ability yet.** The arm is
     declared (`triggers-architecture.md` §3.8) over an
     `InherentAbility` with no variant, so no trigger has a rule for its
     origin. The monarch's "at the beginning of the monarch's end step, that
     player draws a card" (CR 724.2) and the initiative's (CR 725.2) are its
     first variants, each with its designation.
     **Reachability (2026-10-22):** unreachable — no designation is built.
     **Sized:** a variant and its condition per designation, inside each
     designation's own build.
     **Slotted:** Phase 9, with the monarch.

296. **~~`Condition` holds both CR 113.6b/c's zone statements and game predicates, so `Not(SourceInZone(Z))` silently states no zone.~~ — ✅ CLOSED 2026-10-25 (PR #291, `one-fact-one-type`).** — archived.
     The `SourceInZone` leaf is gone. Every ability's statement is
     `Effect::FunctionsIn(zones, effect)` at its effect's root, static or
     triggered, found by the peels every reader takes, refused anywhere else
     by the static lowering and the resolver, and checked at the root of every
     registered card by a registry test. A trigger's binding takes it as the
     ability triggers, and the dispatch and the resolution ask it beside the
     intervening "if" (CR 603.4); `functioning_zones` and CR 604.2's existence
     check at every layer read it too. The owner's choice at the build and its
     review, superseding `layers-architecture.md` §13d decision 1b.
     **Reachability (2026-10-25):** closed — PR #291.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 296".

### Found by the item 6 audit, pass 1 — the close-out (2026-10-22)

297. **~~The log names a departed copy by its card where the line above names it as it left.~~ — ✅ CLOSED 2026-10-23 (PR #284, `history-and-frame-records`).** — archived.
     `GameEvent::frame_of` is the frame a record keeps for an object it
     names, which `record_frame` and the log both read, so every name on a
     line with a frame names a departed copy as it left; an ability's
     departed source is named at announcement by the frame its ability
     keeps, and a cause's object as the record's others are. Item 247's T17
     log half went with it.
     **Reachability (2026-10-23):** closed — PR #284.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 297".

298. **A cast that rewinds puts the card in its owner's hand, wherever it was
     cast from.** CR 732.1: "If the action was casting a spell, the spell
     returns to the zone it came from." `rollback_cast_to_hand`
     (`engine/put_on_stack.rs`) moves the card to the hand at each of the six
     sites a cast rewinds, though `cast_spell` captured `cast_from` before
     CR 601.2a's move. Raised by a refuter of `triggers-architecture.md`
     §15.3 in the audit's discovery.
     **Reachability (2026-10-22):** unreachable — `can_begin_to_cast` refuses
     a card outside its caster's hand (`CannotCast::NotInHand`), so every
     rewound cast came from the hand.
     **Sized:** ~10 lines: the rewind takes `cast_from` and its six call sites
     pass it, and a test rewinds a cast from the first zone other than the
     hand.
     **Slotted:** `permission-design`, whose design sizes casting from a zone other than the
     hand, with item 265.

299. **"Equal to its power" is refused at resolution.** `AmountExpr::ThisObjectsPower`
     is answered at an entry (CR 614.12's frame, `replacement/pipeline.rs`)
     and in a cost (`layers/compute.rs`), and `evaluate_amount` returns `Err`
     for it (`engine/resolve.rs`). CR 113.7a's case, "{T}: this creature
     deals damage equal to its power" with its source sacrificed in response,
     reads the last known information TR-2b hands every stack entry that
     names its source, so the arm reads that kept frame, or the source's own
     while it is still on the battlefield. ATOM-113.7a-001 proves only that
     such an ability still resolves. Moved from `triggers-architecture.md`
     §15.15.
     **Reachability (2026-10-23):** unreachable — no registered resolving
     effect names `ThisObjectsPower`; its two card uses are an entry's counters and
     a cost reduction.
     **Sized:** ~20 lines: the arm, and a test whose source is sacrificed
     before its ability resolves.
     **Slotted:** `resolution-recipients-and-amounts` builds it (the card-homed triage, 2026-10-23):
     `AmountExpr::ThisObjectsPower` at resolution reads the source's power while it
     is on the battlefield and its kept last known information once it has
     left (CR 113.7a), with a fixture "{T}: this creature deals damage equal
     to its power to any target" sacrificed in response.

300. **~~Two control changes one resolution writes back to back are announced
     as one.~~ — ✅ CLOSED 2026-10-25 (PR #293, `durations-and-control`).** —
     archived.
     Every continuous effect a resolution writes settles the layers'
     consequences first (the wide form, the owner's choice at #293's review),
     so each change of control is an event as it happens (CR 603.2).
     **Reachability (2026-10-25):** closed — PR #293.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 300".

### Found by the item 6 audit, pass 3 — hygiene and CI (2026-10-22)

The model pass's rows dispositioned "file an item" (`plans/handoffs/item-6-audit.md`,
pass 3's work-list), each re-read on `main` at `e010539e`; the rows' line
numbers were `45d4a130`'s, so each is cited here by its function. Rows 14,
10, 39, 42 and 64 joined items 213, 265, 291 and 292 as dated paragraphs, and
row 57 is item 297.

301. **~~A state trigger's "not left the stack" asks the queue and the stack,
     never the resolving slot.~~ — ✅ CLOSED 2026-10-25 (PR #289,
     `trigger-matcher-merges`).** — archived. The state check walks
     `lki_keepers`' legs, the resolving one included, as CR 400.7f's write-back
     does.
     **Reachability (2026-10-25):** closed — PR #289.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 301".

302. **~~Each caller of `candidates_now` puts the dispatch gate's legs together
     itself, and the dispatch walks the whole zone map.~~ — ✅ CLOSED 2026-10-25
     (PR #289, `trigger-matcher-merges`).** — archived. `TriggerGate`, built by
     `trigger_gate` for the dispatch, the look-back snapshot and the state
     check, with today's legs (`OffBattlefieldLegs`); the zone leg's filter is
     readiness's to price on it.
     **Reachability (2026-10-25):** closed — PR #289.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 302".

303. **~~Which facts carry a place in their player's turn is listed four times, and one way the lists can disagree is silent.~~ — ✅ CLOSED 2026-10-23 (PR #284, `history-and-frame-records`).** — archived.
     `TriggerEvent::placed_fact` is the arm's side, which the registry's
     gate reads; a test checks it against `placed_among` and `PLACED_FACTS`.
     **Reachability (2026-10-23):** closed — PR #284.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 303".

304. **~~`event_roles` declares object roles some of its arms' events never
     carry.~~ — ✅ CLOSED 2026-10-25 (PR #289, `trigger-matcher-merges`).** —
     archived. `event_roles` reads the arm's fields, so an arm that watches a
     player declares no object in its place; an event carrying an undeclared
     part is a debug check in `triggering_events_in`.
     **Reachability (2026-10-25):** closed — PR #289.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 304".

305. **~~An unattach keeps one end's frame when both ends leave in one event.~~ — ✅ CLOSED 2026-10-23 (PR #284, `history-and-frame-records`).** — archived.
     `GameEvent::Unattached` carries `attachment_lki` and `former_host_lki`:
     the leaving end's departure frame, and the other end's when the same
     event takes it, off the frame its batch took (`frame_taken_for`).
     **Reachability (2026-10-23):** closed — PR #284.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 305".

306. **~~Whether an object entered this turn is stored twice, and the two disagree both ways.~~ — ✅ CLOSED 2026-10-23 (PR #284, `history-and-frame-records`).** — archived.
     The permanent's own entry turn is the store, carried by its last known
     information, which `ObjectFact::Entered` reads: CR 614.12's look-ahead
     and the entering batch ask it before the window that writes the row
     closes. The entry rows are the turn's events, for a count of entries,
     and a debug check holds each to its permanent.
     **Reachability (2026-10-23):** closed — PR #284.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 306".

307. **Entering attacking is asked of the event's controller and performed
     for the effective one.** CR 506.3b: a creature put onto the battlefield
     attacking "under the control of any player except an attacking player"
     is never an attacking creature. `decide_entry_attacks`
     (`engine/actions.rs`) prompts off the event's controller, where
     `entering_attack` (`state/game_state.rs`) reads the effective one, and
     `is_defending_player` (`engine/combat/steps.rs`) has no attacking twin.
     Row 40.
     **Reachability (2026-10-22):** unreachable — Hanweir Garrison's tokens
     enter under the attacking player.
     **Sized:** ~8 lines, its two callers and a fixture: an
     `is_attacking_player` beside `is_defending_player`, read at both sites.
     **Slotted:** `resolution-recipients-and-amounts`.

308. **A condition's "you" is read through two different channel lists, and
     a Layer 2 dependency is missed.** CR 109.5's "you" is the source's
     controller. `player_fact_holds` (`engine/layers/condition.rs`) answers it
     and `player_fact_reads` (`engine/layers/board.rs`) declares what the
     answer reads; they disagree on the channels. A conditional static at
     Layer 2 whose "you" another control row moves reads `depends_on` false,
     so CR 613.8a's dependency order is not applied. Row 47.
     **Reachability (2026-10-22):** unreachable — no registered static
     lowers to a Layer 2 row.
     **Sized:** ~5 lines and a Layer 2 fixture.
     **Slotted:** `layers-combat-and-counters`.

309. **~~A template naming a referred object its arm never remembers is made
     empty, and never triggers, with no error.~~ — ✅ CLOSED 2026-10-25 (PR
     #289, `trigger-matcher-merges`).** — archived.
     `TriggerEvent::names_referred_object`, and `readings_its_arms_cannot_give`
     refuses a referred object its arm's subject does not remember.
     **Reachability (2026-10-25):** closed — PR #289.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 309".

310. **~~Two lists of the objects a record names, kept in step by nothing.~~ — ✅ CLOSED 2026-10-23 (PR #284, `history-and-frame-records`).** — archived.
     A sentinel test builds one record of every `GameEvent` variant and
     checks both lists name the same objects, a new variant failing it
     through an exhaustive match.
     **Reachability (2026-10-23):** closed — PR #284.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 310".

311. **~~A `LeftTheGame` binding carries no object.~~ — ✅ CLOSED 2026-10-23 (PR #284, `history-and-frame-records`).** — archived.
     `single_object` names a framed `LeftTheGame`'s existence off its frame,
     so "its power" reads a creature that left the game with its owner.
     **Reachability (2026-10-23):** closed — PR #284.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 311".

312. **~~A card exiled from a hidden zone and returned to the battlefield gets no frame.~~ — ✅ CLOSED 2026-10-23 (PR #284, `history-and-frame-records`).** — archived.
     `zone_change_looks_back_at` is the one rule for which moves carry a frame, and
     an entry asks the keepers as a zone change does, so a card put onto the
     battlefield from exile leaves its frame with a trigger that reads it.
     Rows 61, 62 and 42 merged with it.
     **Reachability (2026-10-23):** closed — PR #284.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 312".

313. **~~A sacrificed source is untapped on its activation record and tapped on its departure frame.~~ — ✅ CLOSED 2026-10-23 (PR #284, `history-and-frame-records`).** — archived.
     The reading: CR 601.2h pays the costs in an order, and a {T} only while
     the permanent is there, so CR 113.7a's last known information is the
     source tapped. `pay_costs` takes the source's frame right before the
     first cost that can move it (`PaidCosts`), which the activation and the
     mana carry.
     **Reachability (2026-10-23):** closed — PR #284.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 313".

314. **~~"The first time each turn" is answered two ways, and a filtered arm refuses a later match.~~ — ✅ CLOSED 2026-10-23 (PR #284, `history-and-frame-records`).** — archived.
     The reading: the printed cards count the kind they name over the whole
     turn (Kalamax, the Stormsire's and Plan for All Outcomes' rulings). A
     filtered cast arm's first time is the first of the caster's spells this
     turn its filter admits, read off the turn's cast rows.
     **Reachability (2026-10-23):** closed — PR #284.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 314".

315. **~~`AbilityTriggers`' "caused by" checks only the record's kind.~~ — ✅
     CLOSED 2026-10-25 (PR #289, `trigger-matcher-merges`).** — archived. The
     cause is matched as the arm it names, through `triggering_events_in`, as a
     multiplier's is.
     **Reachability (2026-10-25):** closed — PR #289.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 315".

### Found by the item 6 audit, pass 5 — the docs audit (2026-10-22)

316. **The cost gather sweeps the battlefield alone — it has no zone leg.**
     `cost_modifications_for` (`engine/cost_determination/gather.rs`) reads
     two sources: the battlefield's cost-effect sources and the spell's own
     abilities (CR 113.6d). `register_static_effects` files a cost ability on
     `cost_modification_ability_sources` only for `Zone::Battlefield`, so a
     cost ability that functions from another zone is invisible to it. CR
     113.6's predicate has answered "which abilities function from where"
     since LK (`engine/zone_function.rs`), and `cost-architecture.md` §3.1
     planned to add the source once it existed. The replacement gather's leg
     is RF's, built, and the restriction sweep's is item 146, slotted at
     `cant-cast-play-or-activate`; this one had no item. The first printed customer is a commander's
     eminence: The Ur-Dragon's "As long as The Ur-Dragon is in the command
     zone or on the battlefield, other Dragon spells you cast cost {1} less
     to cast" (`o:eminence o:"cost" o:"less"`, 2 cards, Scryfall 2026-10-22);
     an emblem's "spells you cast cost {1} less" is the other family.
     **Reachability (2026-10-22):** unreachable — no registered card prints a
     cost ability that functions anywhere but the battlefield and its own
     spell.
     **Sized:** RF's shape, item 146's twin: a zone set filled at
     `register_static_effects`' zone doors and retired at
     `cleanup_zone_state`, a leg in `cost_modifications_for` after the
     battlefield sweep reading the effective list through `functions_in`,
     and the fast-path gate's printed leg widened to it; ~60–80 lines plus a
     command-zone fixture and its test.
     **Slotted:** `game-formats`, the Commander format and designation, whose commanders
     put the command zone on the board (`roadmap-v2.md` §3a, "From triggers
     to Phase 8").

317. **~~CR 603.3b's elision asks the order of one ability's agreeing triggers
     when they target, where no order can change the game.~~ — ✅ CLOSED
     2026-10-25 (PR #289, `trigger-matcher-merges`).** — archived. The instance
     condition goes: one ability's agreeing triggers are not ordered, and each
     is still targeted. Blood Artist's order prompts go: 33 of 400 sampled
     games diverge, each first at a dropped prompt.
     **Reachability (2026-10-25):** closed — PR #289.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 317".

### Found by #284's review (2026-10-24)

318. **~~Last known information is one CR thing kept in many places, with a
     lookup for each.~~ — ✅ CLOSED 2026-10-24 (PR #285,
     `last-known-information-store`).** — archived. One store keyed by
     existence, `GameState.lki_store`, written once by `depart` and read by
     `lki`; records and history rows share its `Lki`; the keepers'
     lists, the hand-over and the two second captures gone; the four view
     types folded into `ObjectInformation` (`triggers-architecture.md` §3.11).
     **Reachability (2026-10-24):** closed — PR #285.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 318".

### Found by the concept census (2026-10-24)

`concept-census-and-register` asked of every field the game holds which CR
concept it holds, the key the CR gives that concept, and which one holder
owns it (`cr-coverage-audit.md#4c-concepts-and-their-owners`). Each item
below is a concept held twice for one key, or keyed more narrowly than the
CR keys it; the census's rule is one holder per key, with a record's values
keyed by its event.

319. **~~A record restates a fact its own frame holds.~~ — ✅ CLOSED 2026-10-25
     (PR #289, `trigger-matcher-merges`).** — archived. Each restated fact is
     read off its record's frame: `SameZoneMove`'s owner, `ControlChanged`'s
     "from", `SpellCountered`'s controller, and a move's owner through
     `DepartedObject`.
     **Reachability (2026-10-25):** closed — PR #289.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 319".

320. **~~Records name an object by its id where the CR keys it by existence.~~
     — ✅ CLOSED 2026-10-25 (PR #289, `trigger-matcher-merges`).** — archived.
     Split in the doc at #289: a move's records (`DepartedObject`) and the three
     always-framed records (their frame) name their existence; the other
     payloads' plain ids are item 328, at `record-existences`.
     **Reachability (2026-10-25):** closed — PR #289.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 320".

321. **~~Which record ended an existence is held by each keeper that reads
     it.~~ — ✅ CLOSED 2026-10-25 (PR #289, `trigger-matcher-merges`).** —
     archived. `DelayedTrigger.source_left_at` and `RememberedObject.left_at`
     gone; a remembered object is the existence a record names, a departure's
     own.
     **Reachability (2026-10-25):** closed — PR #289.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 321".

322. **An attachment is held from both ends, and nothing checks that they
     agree.** `PermanentState.attached_to` and `attached_by`, and an `Lki`'s
     copies of both, are one relation (CR 701.3a), and both ends are read:
     "enchanted creature" from the attachment, "each Aura attached to it" and
     a departure's unattaches from the host. Both stay. `GameState::attach`
     and `detach` are the only writers of either, so the pair is kept in step
     by one place (`engineering-practices.md#one-record-never-two-kept-in-step`);
     what is missing is the check. A trigger on becoming attached reads the
     `Attached` record, which names both ends, not these fields.
     **Reachability (2026-10-24):** reachable — not wrong today: one pair of
     performers writes both ends.
     **Sized:** ~15–25 lines: a debug check, at a batch's close, that each
     end is the other's inverse.
     **Slotted:** `layers-combat-and-counters`, beside merge
     row 41's attachments.

323. **A block is held from both ends, written in two places.**
     `AttackingInfo.blocked_by` and `BlockingInfo.blocking` (CR 509.1) are
     both read, as item 322's ends are, and both stay. They are written by
     the declaration (`engine/combat/steps.rs`) and by each removal from
     combat (`GameState::remove_from_combat`), each writing both ends.
     **Reachability (2026-10-24):** reachable — not wrong today.
     **Sized:** ~15–25 lines: item 322's debug check over the combat's blocks.
     **Slotted:** `layers-combat-and-counters`, beside
     "Before card breadth" 6's multi-block damage, which reads both ends.

324. **~~The last control sweep's view is held twice.~~ — ✅ CLOSED 2026-10-25
     (PR #293, `durations-and-control`).** — archived.
     `PermanentState.announced_control` is one `AnnouncedControl`: the
     controller, or the frame whose controller it is.
     **Reachability (2026-10-25):** closed — PR #293.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 324".

325. **~~`PermanentState.controller_since_turn` is the entry turn by
     construction.~~ — ✅ CLOSED 2026-10-25 (PR #293,
     `durations-and-control`).** — archived.
     The field is gone; CR 302.6's frame seeds from
     `entered_battlefield_turn`.
     **Reachability (2026-10-25):** closed — PR #293.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 325".

326. **~~A player's most recent turn is held twice.~~ — ✅ CLOSED 2026-10-25 (PR #291, `one-fact-one-type`).** — archived.
     `PlayerHistory` keeps a player's most recent turn and the one before it,
     `begin_turn` alone writes them, and `GameState::most_recent_turn_began`
     reads them for CR 302.6; `GameState.last_turn_began` is gone, one
     allocation fewer a clone (the worst decision 40 → 39).
     **Reachability (2026-10-25):** closed — PR #291.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 326".

327. **~~A spell's cost decisions are two fields on its stack entry and one type everywhere else.~~ — ✅ CLOSED 2026-10-25 (PR #291, `one-fact-one-type`).** — archived.
     `StackEntry` holds a `CostChoices` as `ResolvingObject`, `PermanentState`
     and an `Lki` do, and its builder is the field.
     **Reachability (2026-10-25):** closed — PR #291.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 327".

### Found by `trigger-matcher-merges` (2026-10-25)

328. **~~Most record payloads still name an object by its id alone.~~ — ✅
     CLOSED 2026-10-25 (PR #290, `record-existences`).** — archived. Every
     record names each object by the existence the event was about, and a
     trigger remembers that existence; what a creature attacks stays the
     combat's `AttackTarget`, by id.
     **Reachability (2026-10-25):** closed — PR #290.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 328".

329. **A replacement's rider names no ability source, so `ExileUntil`
     refuses its "this".** `resolve_rider` builds the rider's
     `ResolutionContext` with `ability_source: None`, and
     `EffectPrimitive::ExileUntil` takes a context with none for a spell's, so a
     rider that exiles "until this leaves the battlefield" errors ("a spell
     is never on the battlefield to leave it"), where CR 603.7f's reading for
     a delayed trigger makes the static ability's object the source. Found
     building item 247's T4 fixture, which needed such a rider.
     **Reachability (2026-10-25):** unreachable — no registered rider
     exiles, and no printed card was checked.
     **Sized:** ~10–20 lines and a fixture: the rider's context names its
     replacement's source, and the T4 board (a return made inside a rider's
     batch) then shows CR 603.7a's filter failing first.
     **Slotted:** `resolution-recipients-and-amounts`.

### Found by `record-existences` (2026-10-25)

330. **~~A trigger's filter reads an object its own event moved as the card it
     became.~~ — ✅ CLOSED 2026-10-26 (PR #294, `batch-legality-and-entry-choices`).** —
     archived.
     A filter reads the object a record names as the event found it: as it
     is while that existence lasts, and as its last known information once
     the existence has ended (`named_subject_matches`), so counters a
     state-based check removes come off the creature the same check kills.
     **Reachability (2026-10-26):** closed — PR #294.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 330".

### Found by `one-fact-one-type` (2026-10-25)

331. **`Duration::WhileThisObjectOnBattlefield` holds two durations, and a static
     ability's body writes one nothing reads.** `register_static_effects`
     stamps every static ability's row `WhileThisObjectOnBattlefield`, and the
     static lowering drops each atom's own duration (`GrantFlagKeyword(kw,
     _dur)`), so the duration a static body passes says nothing, and
     Wonder's, Pocket Griffin's and Exiled Ancestor's, whose sources function
     off the battlefield, read as false. The variant also means CR 611.2b's
     "for as long as [this] remains on the battlefield" for a resolution's
     effect, which `Duration::ends_with_its_source` reads. A static ability's
     effect lasts as CR 611.3b says: while the object generating it is where
     the ability functions, which CR 604.2's existence check asks at every
     layer. Found at #291's review (the owner, 2026-10-25).
     **Reachability (2026-10-25):** reachable — not wrong: no reader branches
     on a static row's duration as the battlefield's.
     **Sized:** a duration for CR 611.3b's static effect, or none on a static
     body; the registration's stamp; and every static body that writes the
     variant, each read as a static ability's or a resolution's: ~80–120
     lines, most in card files.
     **Slotted:** `layers-combat-and-counters` (`route-review`, 2026-10-29):
     what a static ability's duration means is a layer fact, not a name, so it
     left the audit's `names-and-hygiene-sweeps`.

332. **~~"An opponent" as the player putting an entering object's counters is refused among several opponents, where CR 702.104a makes it a choice.~~ — ✅ CLOSED 2026-10-26 (PR #294, `batch-legality-and-entry-choices`).** —
     archived.
     Tribute is a counters row with `by: Some(PlayerRef::Opponent)` and
     `optional: true`: the entering creature's controller chooses the opponent
     through `Question::ChoosePlayerAsObjectEnters` (`ChosenPlayerRole::MayPutCountersOnEnteringObject`, the
     answer-shape prompt Xantcha's choice folds into), and that opponent is
     offered the counters through `HaveObjectEnterWith`, then puts them (CR 122.6a).
     **Reachability (2026-10-26):** closed — PR #294.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 332".

### Found by `durations-and-control` (2026-10-25)

333. **"An opponent" in a read refuses above two players.** Since #293 an
     instruction that names "an opponent" it does not target asks its
     controller which as it applies (CR 608.2d,
     `player_the_instruction_names`). Two places name one while only
     reading: an amount's "the number of cards in an opponent's hand"
     (`AmountExpr::CountOf` with a hand, through `evaluate_amount`) and the
     enters-attacking filter's player test. Both are `&self` and read
     through `resolve_player_ref`, which refuses with two or more opponents.
     CR 608.2d makes the choice the instruction's, so the answer is the
     instruction choosing its opponent before it reads, and the read taking
     that player. Found at #293's pre-review.
     **Reachability (2026-10-25):** unreachable — no registered card reads
     an amount or an enters-attacking filter over "an opponent" it does not
     target; reachable at four seats with the first that does.
     **Sized:** ~30–50 lines and a three-seat fixture: the instruction names
     its opponent once, through the one asking function, and the two reads
     are handed that player.
     **Slotted:** `multiplayer-rules`, CR 800 at four seats, where "an
     opponent" stops being the only one.

### Found by `batch-legality-and-entry-choices` (2026-10-26)

334. **A target an earlier instruction moved is acted on as the new object
     it became.** `ChosenTargets` holds each target by id
     (`engine/targeting.rs`), and CR 608.2b's check runs once, as the
     resolution begins. An instruction after one that moved a target reads
     the same id. Where the verb acts "from wherever it is", the move's new
     object is acted on: `event_for` (`engine/resolve.rs`) builds `Exile`,
     `ReturnToHand` and `ShuffleIntoLibrary` from the object's zone now. So
     "Destroy target creature. Exile target creature." with one creature
     chosen for both (CR 115.3) exiles the card from the graveyard, though CR
     400.7 makes it a new object that neither instruction targeted. A verb that
     reads the battlefield acts on a returned one the same way: "exile target
     creature, then return it", then a counter on a target chosen as the
     same creature. CR 608.2b's "illegal targets ... won't be affected" covers
     a target that stopped being the object chosen. Found at #294's review
     beside item 26, the batch-level check that no producer reaches; the
     owner wants it fixed before the item 6 audit closes.
     **Reachability (2026-10-26):** unreachable — no registered card's
     instruction exiles, returns or shuffles a target (a scan of
     `src/cards`, 2026-10-26); the cards that use those verbs act on
     themselves or on a triggering object.
     **Sized:** each target held with its existence as chosen, and every
     instruction's read of `ChosenTargets` dropping a target that is no
     longer that existence (CR 400.7, 608.2b): ~60–100 lines over
     `targeting.rs` and the resolver's readers, and two fixtures, the
     destroy-then-exile above and the flicker, shown failing first.
     **Slotted:** `resolution-recipients-and-amounts`,
     beside item 292, its player twin: an instruction acting on a target
     that is gone does nothing.

335. **An "as this enters" effect can do anything an instruction can, and the
     entry replacements are a closed list of payloads.** CR 614.1c makes any
     "As [this permanent] enters, …" a replacement effect, and CR 614.12 and
     614.13 say when its choices are made and which objects may move, never
     what it does. The engine's entry rewrites are a payload per family:
     `EnterWith` (status, counters and edits on the entering object),
     `EnterAfterMoving` (CR 614.13's moves), `EnterAsCopy`,
     `EnterUnderControlOf`, and entering attacking. Printed cards already reach
     past them: Dermotaxi and The Mimeoplasm exile from any graveyard, Ulamog's
     Despoiler moves cards out of exile, Phylactery Lich puts a counter on
     another permanent, and the reveal lands reveal a card. A custom card could
     print "As this enters, each opponent loses 2 life". The count at #294
     (Scryfall, 2026-10-26): 287 cards print "As this … enters," in four answer
     shapes, a value (~175), a player (32), objects (~140) and a yes or no (51).

     The general form mirrors a rider: an entry replacement carrying an
     instruction, performed in the window #294 gave an entry's own side
     effects, right before it enters. Two questions make it a design:
     - **What the entry reads back.** Devour's count, Thromok's X², Sutured
       Ghoul's power and The Mimeoplasm's copy read what the instruction did,
       and the CR 616.1 loop needs that answer while it decides (Corpsejack
       Menace doubles devour's counters in the same loop), while a multi-step
       instruction needs each step performed before the next (CR 608.2c).
     - **What the permanent remembers.** Imprint's exiled card, whether a
       trigger exiles it (Chrome Mox) or a replacement does (Dermotaxi),
       devour's "it devoured" (CR 702.82b), Sutured Ghoul's exiled cards and
       every "as this enters, choose" value are CR 607 links.

     Raised by the owner at #294's review (2026-10-26). The same design says
     whether the entry's objects prompts (`ChooseOtherObjectsToMoveAsObjectEnters`,
     `ChooseObjectToCopy`, `ChooseWhatEnteringCreatureAttacks`) fold into one arm by
     answer shape, as #294 folded the yes-or-no and player ones
     (`replacement-architecture.md` §4.2).
     **Reachability (2026-10-26):** unreachable — every registered entry
     replacement fits one of the payloads.
     **Sized:** a design first: the instruction form, the half the entry
     reads back, and its CR 607 record, decided before `breadth-features`
     builds on the payloads; the build is sized there.
     **Slotted:** `linked-abilities`, beside CR 607's links (`route-review`,
     2026-10-29); the card parser it was also beside is declined for v0.5.

336. **~~CR 616.1's and CR 603.3b's prompts offer each effect as its source,
     so two effects of one source are one option twice.~~ — ✅ CLOSED 2026-11-02
     (PR #307, `options-named-by-what-they-are`).** — archived. A trigger and a
     replacement effect are offered by what each is, and scripts and setup lines
     name an answer as a typed option.

337. **An entry choice's cost is paid only in life.** `EnterModsTemplate`'s
     `unless_paid` carries any `Cost`, and `pays_as_object_enters` refuses every
     arm but `PayLife` as the effect applies, with CR 614.12b's combined
     payability summed for life alone. A mana payment ("as this enters, you
     may pay {2}"), a sacrifice or a discard needs its own combined check,
     the mana one against the pool and the mana abilities a player could
     still activate. Found at #294's pre-review.
     **Reachability (2026-10-26):** unreachable — no registered card has an
     entry choice with a cost.
     **Sized:** each arm's payment and its combined payability: ~40–80
     lines per arm, mana the largest.
     **Slotted:** `remaining-costs`, beside the other costs that route row
     builds.

338. **Nothing remembers whether tribute was paid.** CR 702.104b's "if
     tribute wasn't paid" is true when "the opponent chosen as a result of
     the tribute ability didn't have the creature enter the battlefield with
     +1/+1 counters as specified", and all 11 printed tribute cards read it
     (Fanatic of Xenagos: "When this creature enters, if tribute wasn't paid,
     ..."). Since #294 the entry asks which opponent and whether they put
     the counters, and the entry's record names who put any counters, but no
     record or field says a tribute choice was made, which opponent it named,
     or that they declined, so the trigger's condition has nothing to read.
     The answer is the permanent's own memory of how it entered, the same
     link CR 607 makes for every "as this enters, choose". Found at #294's
     review (the owner, 2026-10-26).
     **Reachability (2026-10-26):** unreachable — no tribute card is
     registered.
     **Sized:** the chosen opponent and the answer kept with the entering
     permanent, and a `Condition` leaf reading them at the trigger and at
     resolution (CR 603.4): ~60–100 lines and a fixture.
     **Slotted:** `linked-abilities`, since a remembered entry choice is one of
     CR 607's links, item 335's design (`route-review`, 2026-10-29).

339. **A life cost passes the payability check when its player can't lose
     life.** CR 119.8 says a player who can't lose life can't pay a cost
     that involves paying life, and CR 614.17b says a cost that includes an
     event that can't happen can't be chosen. `GameState::can_pay_costs`
     asks neither: its `PayLife` arm compares the life total with the amount
     and nothing else, so under Platinum Emperion ("Your life total can't
     change") a spell or ability with "Pay 2 life" passes the check. The
     payment then proposes the life loss, `is_prohibited` drops it, and the
     cost counts as paid with no life lost. The entry check
     `pays_as_object_enters` already asks the prohibition, as its own
     question beside `can_pay_costs`, so the two checks disagree on the same
     cost. Found at #294's review (the owner, 2026-10-26).
     The fix makes one check: `can_pay_costs` asks the restriction for each
     cost through `cant-pay-costs`'s projection of a cost to the event it
     includes, and the entry check calls it with the costs its player has
     already chosen for the entering batch plus the new one. That needs the
     list to carry each cost's source, since each entering permanent pays
     for itself, and life summed across it (CR 119.4).
     **Reachability (2026-10-26):** unreachable — no registered card stops a
     player losing life.
     **Sized:** the `PayLife` arm's restriction question and the entry check
     moved onto `can_pay_costs`: ~40–60 lines and a fixture with a "can't
     lose life" effect, one life cost cast and one offered as a permanent
     enters.
     **Slotted:** `cant-pay-costs`, whose projection of a cost to its event
     asks this question for every arm.

### Found by `vocabulary-census-and-register` (2026-10-26)

The census asked of every arm of the types a card's text is written in which
word it spells, and whether that word is spelled elsewhere
(`cr-coverage-audit.md#4d-words-and-their-spellings`). Items 340–344 are its
folds and 345–347 the gaps the duplicates hid.

340. **~~"This object" and the other object words are spelled once per role.~~ — ✅ CLOSED 2026-10-29 (PR #298, retired).** — archived.
     Retired at `route-review` (the owner, 2026-10-29, its decision 4): one
     spelling per word was its only payoff, and #297, which built it, made the
     call sites longer and the readers more generic. The spellings stay apart
     on purpose, and `cr-coverage-audit.md#4d-words-and-their-spellings`
     records them so.
     **Reachability (2026-10-29):** closed — PR #298.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 340".

341. **~~The player an instruction acts on is spelled apart from `PlayerRef`.~~ — ✅ CLOSED 2026-10-29 (PR #298, retired).** — archived.
     Retired at `route-review` (the owner, 2026-10-29, its decision 4): its
     folds bought one spelling, as item 340's did; its one hazard,
     `NamedPlayers::ReplacedEventsPlayer` naming a player by position, is item 351.
     The spellings stay apart on purpose, and
     `cr-coverage-audit.md#4d-words-and-their-spellings` records them so.
     **Reachability (2026-10-29):** closed — PR #298.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 341".

342. **"An opponent" reads as any opponent in a filter and as one chosen
     opponent in an instruction.** `object_filter.rs` reads
     `PlayerRef::Opponent` as `player != you`; `resolve_player_ref` and
     `SetController` read it as the one opponent, the second asserting at
     three players or more. Each reader is right for its role, and one arm
     with two readings is item 268's shape. A filter's player half takes a
     `PlayerSet` (`ObjectFilter::ByController` and `ByOwner`,
     `SourceFilter::ControlledBy`, and the trigger arms' player halves),
     so "a creature an opponent controls" is `PlayerSet::Opponents` and
     `PlayerRef::Opponent` is only the chosen one. `PlayerSet` gains
     `Player(PlayerRef)` for a filter naming one player (53 cards say
     "creature defending player controls", 223 "that player controls"),
     never holding `PlayerRef::You`, which stays `PlayerSet::You`;
     `AnyDefendingPlayer` becomes `PlayerSet::DefendingPlayers`; and
     `Condition::DefendingPlayer` folds into `Condition::Player`. The trigger
     events' own player fields are filters too, read through `player_ref_is`
     with `PlayerRef::Opponent` as `player != you`: about 20
     `Option<PlayerRef>` fields on `TriggerEvent` ("whenever an opponent casts
     a spell", `GainsLife.player`, `TurnBegins.whose`, `ControlChanges`' two)
     and `ObjectFact::DealtDamageTo.player`. Each becomes a `PlayerSet`, and
     its `None`, "any player", becomes `PlayerSet::Everyone`, which it already
     means (found at #296's pre-review).
     **Reachability (2026-10-26):** reachable — not wrong today: every
     registered card reads "an opponent" in the role its reader expects.
     **Sized:** ~195 sites in the filters and ~120–180 in the trigger events'
     fields, and ~110 lines of readers, ~480–560 carried, a PR of its own now
     that the other folds are retired.
     **Slotted:** `multiplayer-rules`, beside item 345, whose payload this
     `PlayerSet` is (`route-review`, 2026-10-29). Of #297's folds this is the
     one with a hazard behind it, since the one-opponent reading asserts at
     three seats; its version is `e8fd921c`, reachable as GitHub's
     `refs/pull/297/head`.

343. **~~A trigger arm's "a player or a permanent" is three types.~~ — ✅ CLOSED 2026-10-29 (PR #298, retired).** — archived.
     Retired at `route-review` (the owner, 2026-10-29, its decision 4): one
     type for the three bought one spelling, as item 340's did. The spellings
     stay apart on purpose, and
     `cr-coverage-audit.md#4d-words-and-their-spellings` records them so.
     **Reachability (2026-10-29):** closed — PR #298.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 343".

344. **~~Two enums each spell one arm twice.~~ — ✅ CLOSED 2026-10-29 (PR #298, retired).** — archived.
     Retired at `route-review` (the owner, 2026-10-29, its decision 4): each
     pair already means the same thing and is read the same way, so the fold
     bought one spelling, as item 340's did. The spellings stay apart on
     purpose, and `cr-coverage-audit.md#4d-words-and-their-spellings` records
     them so.
     **Reachability (2026-10-29):** closed — PR #298.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 344".

345. **~~"Target opponent" can't be written.~~ — ✅ CLOSED 2026-11-07 (`mode-rules-and-costs`).** — archived.
     `ObjectOrPlayerFilter::Player` takes a `PlayerSet`; "target opponent" is
     `Player(PlayerSet::Opponents)` (Demonic Pact).
     **Reachability (2026-11-07):** closed — `mode-rules-and-costs`.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 345".

346. **"Enchanted player" can't be written.** CR 303.4m's "enchanted [object
     or player]" is whatever the permanent is attached to, a player for a
     Curse: 48 printed cards (`o:"enchanted player" game:paper -is:funny`,
     2026-10-26). An Aura attaches only to an object here, `Host` names an
     object in every role, and no player word names the host. It needs an
     Aura attached to a player (an enchant-player filter, the attachment, CR
     704.5m's check of a player host) and `PlayerRef::EnchantedPlayer`.
     **Reachability (2026-10-26):** unreachable — no registered Aura
     enchants a player.
     **Sized:** ~200–300 lines and fixtures: a Curse cast on an opponent, its
     trigger naming the enchanted player, and its host leaving the game.
     **Slotted:** `card-and-object-model`, with item 227's attachment to a
     player, built before the decks for Curse of Opulence (`route-review`,
     2026-10-29).

347. **Two target families have no `ObjectOrPlayerFilter` arm.** "Target player or
     planeswalker", 130 printed cards (`o:"target player or planeswalker"`),
     and "target activated or triggered ability", 39
     (`o:/target (activated|triggered|activated or triggered) ability/`), both
     `game:paper -is:funny`, 2026-10-26. The first is an `Or` of a player arm
     and a permanent arm, as `ParticipantFilter` will have; the second is a
     stack object that is not a spell. Targets in a graveyard (886) are
     `ironworks-loop`'s already.
     **Reachability (2026-11-04):** reachable — wrong today: Skullcrack targets
     a player or planeswalker, and is written with `target_player()`, so a
     planeswalker is refused.
     **Sized:** ~60–100 lines and a fixture for each.
     **Slotted:** `resolution-recipients-and-amounts`, the targets row
     (`route-review`, 2026-10-29).

348. **`PlayerRef::Owner` is read two ways.** In a filter it is the source's
     owner (`object_filter.rs`, Xantcha's "its owner"). As an instruction's
     player it is the owner of each object the instruction acts on: Homeward
     Path's "each player gains control of all creatures they own", read per
     moved object by `GainControl`'s Layer 2 row (CR 108.3), and the putter
     of an entering object's counters (`named_for_an_entry`). Each reader is
     right for its role, as item 342's two readings of "an opponent" are.
     The per-object reading's antecedent is the object acted on, #295's
     `ObjectAntecedent::Affected`, and the source's reading keeps the arm. Found
     building #297.
     **Reachability (2026-10-27):** unreachable — no registered card names
     the owner of the objects it acts on.
     **Sized:** ~20–30 lines: the arm's two readers and one fixture site.
     **Slotted:** `resolution-recipients-and-amounts`, beside item 268, whose
     `PlayerAntecedent` (its design note's decision 4) migrates
     `PlayerRef::Owner`'s sites and so tells its two readings apart
     (`route-review`, 2026-10-29).

349. **A delayed trigger's intervening "if" can't name the object it
     remembers.** CR 603.7c lets a delayed trigger refer to an object, and
     CR 603.4 checks its "if" as it triggers and again as it resolves.
     Grinning Totem's "At the beginning of your next upkeep, if you haven't
     played it, put it into its owner's graveyard" and Mnemonic Betrayal's
     "if any of those cards remain exiled" name it in the condition; the
     query `o:/at the beginning of (the|your) next [a-z ]+, if /` finds 8
     (`game:paper -is:funny`, 2026-10-27). `ObjectAntecedent` holds `ThisObject`
     and `TriggerEventObject`, so `ConditionReferents::object_for` has no word for a
     remembered object (#297's decision 7).
     **Reachability (2026-10-27):** unreachable — no registered delayed
     trigger has an intervening "if".
     **Sized:** ~40–80 lines: the remembered objects in the condition's
     referents, and a fixture of Grinning Totem's shape. Both printed cards
     also need `casting-from-other-zones`' "you may play that card".
     **Slotted:** `linked-abilities`, since the object a delayed trigger
     remembers (CR 603.7c) is the kind of reference its links hold
     (`route-review`, 2026-10-29).

350. **A resolution cannot sweep a zone other than the battlefield.**
     `EffectRecipient::FilteredObjectsIn` names objects in any zones, but
     `exile` and `return_to_the_battlefield` over `each_in` return `Ok(())` and
     move nothing, since the arm iterates no targets. So Rest in Peace's "When
     this enchantment enters, exile all graveyards", a resolution sweeping every
     graveyard, would resolve and do nothing, with no refusal to show it.
     Rest in Peace is registered with its replacement alone; its trigger was
     deferred when it shipped, 2026-08-31. Found at #297's pre-review.
     **Reachability (2026-10-27):** unreachable — no registered card sweeps
     another zone as it resolves.
     **Sized:** ~40–60 lines: the sweep over the named zones in a fixed
     order, the primitives that read it, and Rest in Peace's trigger with a
     fixture.
     **Slotted:** `resolution-recipients-and-amounts`, beside the recipients it
     builds (`route-review`, 2026-10-29).

### Found by `route-review` (2026-10-29)

351. **`NamedPlayers::ReplacedEventsPlayer` names a player by position.** "You and
     that player" (Alms Collector's rider) reads its player off the first
     instance of the instruction's targets (`players_in`,
     `engine/resolve.rs`), so a rider or an instruction whose first instance
     names no player, or names a different one, picks whoever is at index 0.
     CR 608.2c's "that player" is the participant the text refers to, as item
     268 reads it. The fix names the player by what it is: the event's
     player, and a rider's replaced event's player. Split from item 341 when
     its folds were retired at `route-review`.
     **Reachability (2026-10-29):** reachable — not wrong today: its one
     registered user is Alms Collector's rider ("instead you and that player
     each draw a card"), whose first instance is the player whose draw it
     replaced, so index 0 is that player.
     **Sized:** ~20–40 lines: the arm, its reader in `players_in`, its
     constructor and a fixture rider with two instances.
     **Slotted:** `resolution-recipients-and-amounts`, beside item 268,
     whose `PlayerAntecedent` (its design note's decision 4) already folds
     this arm (`route-review`, 2026-10-29).
     **Renamed (2026-12-03, #337's review round 3):** from `FirstInstance`,
     which said where the player is read rather than who it is. The reader
     still picks instance 0's player, so the item stands.

### Found by the item 6 audit, pass 4 — readiness (2026-10-29)

The ratchet's reading at item 6's close and the three floors, with a token
board (`fuzz-record.md`, the block of this date; items 138 and 143).

352. **~~The battlefield's ordered lists regrow on every call.~~ — ✅ CLOSED
     2026-10-30 (PR #300, `audit/readiness-close`).** — archived.
     `ObjectTable`'s walk counts its length down and reports it, and is an
     `ExactSizeIterator` (`Counted`, `aa48651c`), so every collect from the
     table allocates once. With item 356 the close-out read 0.7516 M →
     0.6392 M instructions a decision on the budget's board (−14.95%), every
     gameplay row identical.
     **Reachability (2026-10-30):** closed — PR #300.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 352".

353. **A target enumeration formats the reason for every candidate it
     rejects.** `enumerate_legal_selections_upto` (`oracle/legality.rs`)
     keeps a candidate when `validate_selection(..).is_ok()`, and each of
     the seven validators below it (`engine/targeting.rs`, with
     `require_on_battlefield`) builds its `Err` with `format!`. So every
     rejected permanent costs a formatted, allocated and dropped `String`:
     1.8 M of them over the 200-game Commander board, **4.1% of all
     instructions** in `format_inner` under `validate_selection`, before the
     allocator's share. The enumeration wants a yes or no, and the reason is
     read only where a cast is refused.
     **Reachability (2026-10-29):** reachable — not wrong; a cost, at every
     prompt that offers targets, growing with the battlefield.
     **Sized:** ~60–100 lines: the validators return a typed reason (the
     object, the rule, what it failed), rendered by `Display` only where a
     caller reports it, and the enumeration asks the same checks for a
     `bool`. One set of checks, not a second predicate kept in step
     (`engineering-practices.md#one-record-never-two-kept-in-step`).
     Answer-preserving.
     **Slotted:** Phase 10, profile-driven performance, beside item 138's
     levers.

354. **A decision's cost grows with the board.** `fuzz_games --tokens N`
     gives each seat N 1/1 Goblins before the first turn. On `performance` at
     Commander scale, 200 games, one thread, a decision reaching the agent
     costs 73 µs with no tokens, 72 at 25 a seat, **141 at 50** and **364 at
     100**: 7,090 and 2,750 decisions per core-second, about 5,700 and 2,000
     loaded, against the floor's 10,000. A turn's CPU climbs from 0.44
     ms at the median to 6.3 ms. Callgrind on the 50-a-seat board reads 1.70
     M instructions a decision against 0.69 M, in three parts, each
     multiplied by events that grow with the permanents:
     - **the replacement gather visiting every permanent**, 30.5%: 19.5% its
       own loop over permanents that cannot answer, 10.0% its ordered list.
       Split out as item 356, with item 352's regrowth (2026-10-29, at
       #299's review);
     - **a board-wide layer pass each time the epoch has moved**: the
       restriction query's keyword check on each event's subject is 13.8%,
       405,000 `has_keyword` calls at about 22,800 instructions each, and
       CR 614.12's look-ahead for each entering token 13.7%;
     - the sorts the layer pass and the other sweeps pay (lever 6).
     Items 352 and 356 measured on this board, each alone: 4.7% and 11.2%
     less CPU. Floors 2 and 3 hold on the same boards: at most 33
     allocations, 6.1 KB and 2.0 µs a clone.
     **Reachability (2026-10-29):** reachable — not wrong; a cost. No seed
     of the pooled boards reaches 50 tokens a seat, and a Commander token
     deck does: the board is the harness's flag, not a fuzz game's.
     **Sized:** what is left after items 352 and 356 is a design, not a
     patch: how much of the board a change to one object invalidates, so a
     query about one object does not pay a pass over all of them (item 138's
     layer-walk row), and the timestamp order kept per epoch (lever 6).
     Either is read off the effective ability lists, so its invalidation is
     the layer memo's epoch; roughly 150–300 lines each.
     **Re-read 2026-10-30 after items 352 and 356 (PR #300):** 109.0 µs a
     decision at 50 a seat and 7,840 loaded, against 126.3 µs and 7,030 for
     #299's merge on the same idle machine (item 138's table). Still under
     the floor; the two parts left are the ones this entry sizes.
     **Read 2026-11-05:** these readings hold bulk token creation, which item
     378 removes, so `board-scale` re-reads them before this entry's design.
     **Re-read 2026-11-05 on `board-scale`'s tree:** on one thread, 58.0 µs a
     decision at 50 a seat and 57.5 at 100, against 63.7 with no tokens, and
     main's 73.9 and 123.3 in the same sitting over the same games. So most of
     what this entry read past a few dozen a seat was making the tokens. These
     are bot games, shorter as the tokens grow (89 turns, 73 and 58), so they say
     what a game costs; what a decision costs by board size is floor 1's ladder.
     **Slotted:** Phase 10, profile-driven performance, with item 138's
     levers re-ranked on both boards (2026-10-29).

355. **A clone grows with every id the game has minted.** CL-1's tables are
     indexed by id and an id is never reused, so each table's vector of chunk
     pointers is as long as the highest id ever minted, 8 bytes per 32 ids,
     whatever is still in the game. `clone_fixture_test`'s churn board reads
     it: 2.6 KB after 4,000 tokens came and went, 3.6 KB after 8,000 and 5.5
     KB after 16,000, with nothing left on the battlefield. Floor 3 is
     "bounded by the board's high-water mark and never by the turn count", so
     this is the floor's one unbounded term. `clone-architecture.md`
     decision 1 names the answer (a second level of chunks, 8 bytes per
     1,024 ids) and defers it "until a fixture needs it"; no item held it.
     **Reachability (2026-10-29):** reachable — not wrong: no pooled game
     comes near the floor. The longest of the clone test's games and the
     token board mint at most 806 ids, so the term is about 0.25 KB a table;
     128 KB is about 500,000 ids, which only an unshortcut loop (CR 732) or
     item 264's exponential board mints.
     **Sized:** ~80–120 lines in `state/shared_stores.rs`: the outer vector
     chunked once more, one load per read; answer-preserving.
     **Slotted:** `loop-detection`: its shortcut is what stops a loop minting
     ids, so its design decides between the shortcut alone and the second
     level beside it, against item 264's board.

356. **~~The replacement gather visits every permanent when only its printed
     sources can answer.~~ — ✅ CLOSED 2026-10-30 (PR #300,
     `audit/readiness-close`).** — archived. The gather finds its candidates
     by the kind of action proposed, the dispatcher's shape: printed sources
     filed under `GameActionKind`s (a def that affects only its own entry
     filed nowhere), the named rows' objects by kind, and the holders of a
     replacement counter (item 22); four decisions in
     `replacement-architecture.md#33-where-replacement-effects-come-from`.
     Every gameplay row identical on both pools at two seats and four, and
     the audited 1,000-game smoke clean.
     **Reachability (2026-10-30):** closed — PR #300.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 356".

357. **~~`ui/` holds three kinds of code under one name.~~ — ✅ CLOSED
     2026-11-17 (`ui-in-three`).** — archived.
     `decision/` holds the question boundary, `autopilot/` what answers for
     a seat and `words/` the words a client shows, by moves alone. Left
     where they were, in plain sight: the boundary reads six of `display`'s
     helpers, six engine files read the words for their own output, and the
     scenario loader reads two of `autopilot`'s files. The replay moved to
     the decision log, beside the format it reads.
     **Reachability (2026-11-17):** closed — `ui-in-three`.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 357".

### Found by `card-layer-cleanup`'s first PR (2026-10-31)

358. **~~The card fingerprints and `AbilityDef`'s written-out `Debug` are the
     cleanup's scaffolding.~~ — ✅ CLOSED 2026-11-01 (PR #303,
     `cards-by-first-printing`).** — archived. The fingerprint test and its
     file went once the move was checked against them, `AbilityDef` derives
     `Debug` again, and the owed spellings landed: the two chains in their
     text's order, `create_replacement` and `cant(what)` for a row complete
     as authored beside `cant_for(recipient, what)`, and
     `TypeChange::adding` for CR 205.1b.
     **Reachability (2026-11-01):** closed — PR #303.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 358".

### Found by `card-layer-cleanup`'s second PR (2026-10-31)

359. **~~A layer change with its own "as long as" inside one ability's list
     is refused.~~ — ✅ CLOSED 2026-11-01 (PR #302,
     `card-instruction-words`, at its review).** — archived. A layer row
     names the CR 604.2 clause it exists under (`RowClause`: the
     ability's, or a member's own at its place in the list), which the
     existence check, the dependency reads and the entering object's feeds
     check ask, and `EffectGroup` is keyed by it, so CR 613.6's lock stays
     inside one clause. Item 16's other half, two recipients under one
     clause, is still one group.
     **Reachability (2026-11-01):** closed — PR #302.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 359".

### Found by `scripted-answers-by-identity` (2026-11-01)

360. **~~CR 616.1's and CR 603.3b's prompts offer each effect as its
     source.~~ — ✅ CLOSED 2026-11-01 (`pausing-at-a-decision`'s design).**
     — archived.
     Merged into main item 336, the same gap filed first, which keeps its triggers, its alike answers and its typed matcher.
     **Reachability (2026-11-01):** closed — merged into item 336.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 360".

361. **~~`RecordingDecisionProvider::picking(n)` answers by position, and 33
     of its uses depend on the order.~~ — ✅ CLOSED 2026-11-02 (PR #307,
     `options-named-by-what-they-are`).** — archived. All 44 tests that failed
     with every list reversed name what they chose, and pass reversed.

362. **What a client is handed of a division and a counter reaches no client
     yet.** — ✅ closed.
     The dev GUI's stack row reads each target's share, and a counter's row
     its words.
     **Reachability (2026-11-05):** closed — PR #312.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 362".

363. **CR 115.7f has no writer to be tested against.** "The original division
     can't be changed" when targets change, and the engine rewrites no target:
     `TargetInstance::from_announcement` is the only writer of one. The share
     sits in the target's slot, so a rewrite of that slot keeps it, which is
     decision 5's reason for A and is unproved until one exists.

     **Reachability (2026-11-03):** unreachable — nothing changes a target or
     chooses new ones.
     **Slotted:** `spell-copies`, CR 707.10c's new targets, the first writer:
     its test copies a divided spell, rewrites a target and reads the share.

### Found by the `rules-hunter` hunt (2026-11-04)

Five `rules-hunter` runs at `c73c1ba4`, every board with a control arm. Each
item states its board, and the probes sit outside the repo.
Each slot is a proposal for the owner's next scheduling. Bootstrapped cards'
slips are the planned card phases', not items.

364. **A life floor reads one loss at a time, never the event's net.** CR
     120.4's own example: a player at 2 life with Worship, two unblocked 5/5s,
     Awe Strike on one. The event is "loses 5, gains 5", the total would not
     fall below 1, so Worship does not apply and the player stays at 2.
     `AmountRewrite::LifeFloor` clamps each `LoseLife` against the total as
     it performs, and the gain comes after: lifelink's at the batch's end
     (`execute_batch_inner`), a prevention's as a rider. Three boards, each
     with Ali from Cairo's controller at 2 life and two 5-power attackers:

     - Both unblocked, Reverse Damage on one: 6, where the rules give 2.
     - One unblocked and one blocked by that player's own 5-power lifelinker:
       6, where the rules give 2.
     - The same with a 4-power lifelinker: 5, where the rules give 1.

     No gate could see it: `session-1.md` files 120.4b–d as `PURE-DEF`, so no
     atom reaches the example, and the rulings gate is per card while the
     example names two unregistered ones.

     **Reachability (2026-11-04):** reachable — wrong today: Ali from Cairo,
     Reverse Damage and any lifelinker are registered.
     **Decided (owner, 2026-11-04):** a prevention's life gain is part of the
     event, as the example writes it, so the floor reads one net with lifelink's
     gain. Every other rider stays after the event. CR 615.5's "immediately
     afterward" and the example disagree only on this case, and 8 cards are in
     it (`o:"gain life equal to the damage prevented" game:paper -is:funny`,
     2026-11-04), against 35 that say "prevented this way".
     **Sized:** ~100–150 lines of code and ~80 of tests.
     **Slotted:** `resolution-recipients-and-amounts`, which also files an atom
     for CR 120.4's example, and amends `CLAUDE.md`'s rider line and
     `replacement-architecture.md`'s timing contract when it lands.

365. **After a non-active player acts, the active player gets priority.** CR
     117.3c gives it back to the player who acted. A cast or an activation
     returns from the round, and every round starts at the active player, so
     P1's Lightning Bolt is followed by P0 at two seats and by P0, P1, P2 at
     three. The comment beside the return cites 117.3c, and the caller's fresh
     round does not honor it. Item 140 records the same mechanism as a limit on
     resuming a fork. The rules outcome is reachable: a non-active player
     cannot hold priority.

     **Reachability (2026-11-04):** reachable — wrong today: any spell or
     ability from a non-active player.
     **Sized:** ~30 lines of code and ~20 of tests, then a fixture migration:
     changing who is asked next moves the decision stream, which has cost about
     40 fixtures and a three-arm A/B before.
     **Slotted:** `multiplayer-rules`, beside CR 800's rotation, which builds
     `run_priority_round`'s start seat. Item 140 then reads it. Two seats reach
     this too; that step is where the migration gets paid once.

366. **One creature can be declared attacking two players.** — ✅ closed.
     A creature attacks one thing: the question takes one target per creature.
     **Reachability (2026-11-05):** closed — PR #310.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 366".

367. **Defending players block in timestamp order.** — ✅ closed.
     Defending players block in APNAP order.
     **Reachability (2026-11-05):** closed — PR #310.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 367".

368. **CR 302.6's clock forgets an interruption.** — ✅ closed.
     The turn control last moved is stored, so a steal that ended leaves the creature sick.
     **Reachability (2026-11-05):** closed — PR #310.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 368".

369. **CR 514.2 runs before CR 514.1's discard.** — ✅ closed.
     The cleanup discard comes before CR 514.2's expiry.
     **Reachability (2026-11-05):** closed — PR #310.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 369".

370. **A redirect leaves one chooser for two subjects.** — ✅ closed.
     After a redirect each affected player chooses for their own event.
     **Reachability (2026-11-05):** closed — PR #310.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 370".

371. **A trigger created during placement joins a later seat's pass.** — ✅ closed.
     A pass places what was waiting as it began.
     **Reachability (2026-11-05):** closed — PR #310.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 371".

372. **CR 903.9b's question goes to the controller.** The rule says "its owner
     may". `commander_zone_replacement` names the owner, and the optional prompt
     asks `chooser_for`'s answer instead, so a stolen commander's zone choice
     goes to the thief. The 903.9b row's "its chooser needs no special case"
     holds only for a card with no controller.

     **Reachability (2026-11-04):** unreachable — nothing outside tests sets
     `is_commander`; a board that sets it by hand asks the thief.
     **Sized:** ~15 lines of code and ~25 of tests.
     **Slotted:** `game-formats`, whose designation makes it live.

373. **Deathtouch asks for marked damage.** `engine/sba.rs` requires
     `damage_marked > 0` for CR 704.5h, and
     `test_sba_deathtouch_zero_damage_no_destroy` pins it. CR 702.2b says "dealt
     damage", and infect and wither mark none (CR 120.3d), so a creature dealt
     infect deathtouch damage would live once item 86 lands.

     **Reachability (2026-11-04):** unreachable — nothing deals damage that
     marks none.
     **Sized:** ~40 lines of code and ~30 of tests: `damage_marked` cannot hold
     the fact, so deathtouch damage needs a record of its own.
     **Slotted:** `layers-combat-and-counters`, with item 86's infect and wither.

### Inputs for two steps with no doc of their own (2026-11-04)

374. **Mass card work wants a checklist per kind of change.** The four skills
     are stages of a PR. A skill for one kind of change, such as adding a keyword
     or a trigger, listing every place it must be registered, pays once many
     cards land together. So does a per-card structural snapshot in a PR's
     diff, which shows a shared helper's change card by card.

     **Reachability (2026-11-04):** nothing owed — an input for a brief.
     **Slotted:** `tarkir-dragonstorm-decks`, at its brief.
375. **Three inputs for the first real AI agent.**
     - Compare two agents by which seeds flipped, on non-mirror matchups, with a
       sign test. A panic counts as a failure, never a draw.
     - A candidate's verdict is reject or score, so one that breaks a rule is
       out, never merely scored low.
     - An LLM seat chooses among the options the engine issued. Its choice is
       revalidated, a failure falls back, and a stale answer is refused by the
       prompt's identity (`setup-architecture.md#7e-pausing-at-a-decision`).

     **Reachability (2026-11-04):** nothing owed — an input for a design.
     **Slotted:** Phase 10, the AI harness.

### Found at #310's review (2026-11-05)

376. **`::default()` says too little at a call site.** — ✅ closed.
     A collection says `new()`, at review, since a call reads as a verb: 52 calls
     over seven collections, the id aliases through `IdCollection`, and rule 9
     takes the spelling as its example.
     **Reachability (2026-11-05):** closed — PR #313.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 376".

377. **Floor 1 reads the bot's games, so it moves when the bot does.** — ✅ closed.
     `fuzz_games --ladder` reads fixed boards from 100 to 51,200 permanents at
     four seats for the ratchet and the growth gate, and Floor 1 stays on whole
     games as a coarse check of adequacy.
     **Reachability (2026-11-05):** closed — PR #313.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 377".

378. **Making tokens walks the whole board three times a token.** — ✅ closed.
     A run of equal tokens asks its questions once, and the event's cost grows
     with its tokens, an anthem's board among them.
     **Reachability (2026-11-05):** closed — PR #313.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 378".

### Found by `board-scale` (2026-11-05)

380. **A board with a static "can't" sweeps the battlefield for every event.** — ✅ closed.
     The sweep asks the permanents that entered with a restriction, or every
     permanent once a row can grant or copy one.
     **Reachability (2026-11-06):** closed — PR #313.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 380".

381. **A run of tokens holding an ability derived on its object walks per token.**
     `shared_entering_frame` keeps such a frame its token's own, since the
     ability's id names the object: a planeswalker's loyalty (CR 306.5b), or a
     land's mana under Blood Moon (CR 305.7). So N such tokens in one event cost
     N passes, as every run did before item 378. Serving the frame with its
     derived ids rewritten for the token asking would reach them.

     **Reachability (2026-11-05):** reachable — not wrong: a cost, and no game moves.
     **Sized:** ~20 lines of code, with a test on each kind of derived ability.
     **Slotted:** Phase 10, profile-driven performance, with item 138's levers.

382. **An entering copy captures its donor with a pass of its own.** Under Essence
     of the Wild each token asks `copiable_values`, a pass over the board to the
     end of layer 1, so a run's cost is tokens times board: one Essence's 1,600
     tokens take 8 ms on an empty board and 0.43 s beside 1,600 others, and 6,400
     beside 6,400 take 16 s. One capture a run at one epoch has one answer, as the
     frame has (`shared_entering_frame`). Beside it, N copies of Essence all
     applying to one entry gather N sources N times: the rules owe N applications
     (CR 616.1f), and 8 tokens onto 400 copies take 0.16 s.

     **Reachability (2026-11-06):** reachable — not wrong: a cost, and no game moves.
     **Sized:** ~30 lines of code for the capture, a slot in the layer memo with its
     gated reads and its audit; the gather's half is a design.
     **Slotted:** Phase 10, profile-driven performance, with item 138's levers.

383. **A granted replacement opens the gather to every permanent.** A `Filter` row
     granting a replacement ability puts the battlefield in
     `unattributed_zones`, so each proposal walks every permanent's effective
     list: tokens in one event read 6 ms at 400 and 1.3 s at 6,400, the sweep item
     380 closed for a restriction's printed leg, on the replacement's granted one.

     **Reachability (2026-11-06):** reachable — not wrong: a cost, and no game moves.
     **Sized:** a design first: which permanents a filter row reaches has to be
     known without resolving the filter per permanent per proposal.
     **Slotted:** Phase 10, profile-driven performance, with item 138's levers.

384. **A counting CDA counts the board for each creature that has it.** A board of
     N creatures with Keldon Warlord's ability pays N counts of N in every pass:
     8 ms a step at 400 and 2.5 s at 6,400. A count of one question at one layer
     has one answer for each member that asks it.

     **Reachability (2026-11-06):** reachable — not wrong: a cost, and no game moves.
     **Sized:** ~40 lines: a per-pass cache keyed on the count's filter and "you".
     **Slotted:** Phase 10, profile-driven performance, with item 138's levers.

385. **A token leaving a graveyard shifts the graveyard.** — ✅ closed.
     A token off the battlefield sits in no list of cards (CR 108.2b), so nothing
     shifts; `zone_ids_ordered` finds it through `tokens_off_the_battlefield`.
     **Reachability (2026-11-06):** closed — PR #313.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 385".

386. **Each trigger resolving pays a pass over the board.** A stack entry is a layer
     walk input, so taking one moves the epoch and the next read walks everything:
     exactly one board walk a trigger. One Soul Warden a seat and 800 tokens is
     3,200 triggers at 322 µs each, about 1 s, of which the four seats' action
     lists and the state-based check are 68 µs. No player is asked anything:
     CR 603.3b's order is elided and "you gain 1 life" has no target. The CR owes
     each one a resolution and a check, and not a pass; a stack object's own frame
     is all that moved. Item 354's design is this question.

     **Reachability (2026-11-06):** reachable — not wrong: a cost, and no game moves.
     **Sized:** with item 354's design, how much of the board a change invalidates.
     **Slotted:** Phase 10, profile-driven performance, with item 138's levers.

387. **Floor 1 could read frozen real positions.** It reads a bot's games, so a bot
     moves it. About 200 decisions sampled from real games and saved as scenarios,
     one decision timed from each, would be real and free of the bot both. The
     limit's re-derivation decides whether that precision is worth having: the
     owner's choice (2026-11-06).

     **Reachability (2026-11-06):** nothing owed — an instrument, for the limit's
     re-derivation.
     **Sized:** ~150 lines and the fixture files. Whether a scenario restores every
     mid-turn position is unchecked, and `pausing-at-a-decision`'s work may decide it.
     **Slotted:** Phase 10, the AI harness, where the limit is re-derived.

388. **A row over "cards in graveyards" reaches a token there.** A zone's lists hold
     cards now, but a layer row reaches by zone, and `ObjectFilter::All` matches a
     token as it matches a card. Cards in graveyards being red colors a white token
     in a graveyard, until the next check ends it (a probe, 2026-11-06), where CR
     108.2b says it is no card. `zone_ids_ordered` keeps such a token in the pass on
     purpose, since it is an object in the zone.

     **Reachability (2026-11-06):** reachable — not wrong: Yixlid Jailer's row takes
     such a token's abilities, and no registered token has one that works there.
     **Sized:** a filter for "is a card" on the rows that say "cards", about 20 lines
     and the audit of which rows do. 19 printed cards say "cards in graveyards".
     **Slotted:** `token-copies`, whose copy of a graveyard ability is the first to show it.

### Found by the card pilot (2026-11-06)

Twenty deck cards written against the tree,
`plans/references/card-census/pilot-2026-11-06.md`. Each of these has a deck card
and no row before it.

389. **An entering permanent's counters cannot be a count of anything.**
     `evaluate_enter_template` reads a fixed number, X and the source's power, and
     refuses every other amount at resolution, so the card compiles and its first
     cast errors. Bone Devourer counts the creatures that died this turn, and
     Towering Titan the toughness of other creatures. CR 614.12 says which board the
     answer is read from and `EntryFrame` holds it, so this is the amount evaluator
     over that frame. Item 335 owns what an entry does, not how much.

     **Reachability (2026-11-06):** unreachable — no registered card writes one.
     **Sized:** ~30–60 lines and a fixture for each card's amount.
     **Slotted:** `tarkir-dragonstorm-decks`.

390. **Two reads Neriv, Crackling Vanguard asks have no arm.** No amount counts
     differently named tokens, and no condition asks whether a commander attacked
     this turn, which reads `game-formats`' designation off the attackers declared.

     **Reachability (2026-11-06):** unreachable — no registered card asks either.
     **Sized:** ~40–80 lines: an `AmountExpr` arm and a `TurnFact`, each with a test.
     **Slotted:** `tarkir-dragonstorm-decks`.

391. **"This creature is dealt damage" has no word.** `TriggerEvent::DamageDealt`'s
     recipient takes a filter, so Hornet Nest writes itself as
     `non(ObjectFilter::NotThisObject)`. A board shows it works, but the card reads as
     nothing it says.

     **Reachability (2026-11-06):** unreachable — no registered card writes it.
     **Sized:** ~15 lines: a word in `cards::authoring::triggers`.
     **Slotted:** `tarkir-dragonstorm-decks`.

### Found by the gap census (2026-11-06)

All 378 unregistered deck cards written against the tree,
`plans/references/card-census/results/gap-census.md`, which lists each item's
cards. Each of these has a deck card and no row before it, and each was tried
once more before it was filed. Every ability nothing wrote was then read, and the
doubtful ones written alone, which is where items 405 and 406 came from. The census
sees a card's blockers only as far as that, so a list here can grow as rows land.

392. **A target can't be a card off the battlefield, or an ability.**
     `ObjectOrPlayerFilter` offers permanents, players, spells and damage sources, so
     "target creature card from your graveyard" cannot be asked (CR 115.1, 601.2c):
     a spell written with the nearest word refuses to cast with a creature only in
     a graveyard. 18 deck cards print it, and no doc named it. "Target activated or
     triggered ability" (Sublime Epiphany) is the same family: `EffectPrimitive::CounterAbility`
     exists and nothing can aim it.

     **Reachability (2026-11-06):** unreachable — no registered card targets either.
     **Sized:** ~400–650 lines: the arms in `validate_selection` and
     `enumerate_legal_selections`, CR 608.2b's check, and the words.
     **Slotted:** `cant-be-targeted`, which rewrites those two functions for CR 115,
     `backlog.md` §2.50's reason.

393. **Targets can't constrain one another.** CR 601.2c checks each instance of
     "target" alone, so nothing says "controlled by different players" (Protector of
     the Wastes), "each mode must target a different player" (Shadrix Silverquill),
     "with total power 10 or less" (Reunion of the House), or a target whose legality
     turns on a kicker (Tear Asunder).

     **Reachability (2026-11-06):** unreachable — no registered card asks one.
     **Sized:** ~240–400 lines over four cards' constraints.
     **Slotted:** `tarkir-dragonstorm-decks`.

394. **A filter reads no mana value, and does not ask whether a permanent is
     tapped.** Narrowed at PR #330, which built the comparison: one filter,
     `ObjectFilter::WithValue { of, is }`, reads power or toughness and
     compares it at least, at most, exactly or strictly less than an amount
     the resolution reads first (the chosen number, Expel the Interlopers;
     mentor's "lesser power" has its arm). What is left: mana value as a
     third `ObjectValue` (Despark, Sun Titan, Tocasia's Welcome; a spell's,
     Hammerhead Tyrant), which arrives with the amounts that read one, and
     "tapped" (Mana Geyser). `backlog.md` §2.43's leaf is the other filter
     the decks ask for. The comparison has "less than" and no "greater
     than": Fell the Mighty's "power greater than target creature's power"
     is written as not "at most" (#330's pre-review, left to the owner).

     **Reachability (2026-11-15):** unreachable — no registered card writes one.
     **Sized:** ~70–110 lines: an `ObjectValue` arm with its reads, and one leaf.
     **Slotted:** `tarkir-dragonstorm-decks`, its cheap gaps at step 9's close.

395. **No condition counts what you control.** `PlayerFact::ControlsPermanent` asks
     for one: "two or more basic lands", "six or more lands" and "three or more
     Dragons" have no arm, on 12 deck cards, 9 of them lands. A condition around an
     entry replacement works, so the lands asking for one are writable.

     **Reachability (2026-11-06):** unreachable — no registered card asks for two.
     **Sized:** ~30–50 lines: a count on the fact.
     **Slotted:** `tarkir-dragonstorm-decks`, its cheap gaps at step 9's close.

396. **Five things no condition can ask.** Whose turn it is (Baldin, Kishla Skimmer,
     Essence Anchor);
     the object a trigger is about ("if that spell's power is 4 or greater", Eshki;
     "if it was attacking", Zurgo, whose mobilize plays); who has the most life
     (dethrone, Scourge of the Throne); who attacked you last turn (Weathered
     Sentinels); and how many attackers are at you (Mangara). "A player with
     the most life or tied for most life" also limits who a choose step may
     choose (The Black Gate), which its `PlayerSet` cannot say (PR #330).

     **Reachability (2026-11-06):** unreachable — no registered card asks one.
     **Sized:** ~155–235 lines: a `Condition` arm each.
     **Slotted:** `tarkir-dragonstorm-decks`: whose turn it is at its cheap gaps, the
     rest at the five decks.

397. **`AmountExpr::CountOf` counts only the battlefield and a hand.** Over a
     graveyard it is refused at resolution, and as a static ability it panics as the
     card lowers ("has no static-context evaluator"), which only a lowering walk or
     the first game with the card shows. Haughty Djinn, Multani, Jarad, Lord of
     Extinction, Consuming Aberration, Crypt of Agadeem and Cephalid Coliseum's
     threshold ask for it.

     **Reachability (2026-11-06):** unreachable — no registered card counts a graveyard.
     **Sized:** ~80–120 lines: both evaluators, and what a count off the battlefield
     depends on for the layer memo.
     **Slotted:** `tarkir-dragonstorm-decks`, its cheap gaps at step 9's close.

398. **Eight amounts have no arm.** A value over a set, greatest or total (Arbor
     Adherent, Towering Titan, Mosswort Bridge, Will of the Abzan, Will of the Temur),
     which `cost-architecture.md` owes to Phase 8; a difference (Jaws of Defeat); your
     opponents (Chittering Witch); a spell's targets (Voracious Bibliophile); colors
     among permanents (Faeburrow Elder); cards put into or leaving a graveyard this
     turn (Welcome the Dead, Essence Anchor); tokens created this turn (Thalisse, Idol
     of Oblivion); and an X/X
     token (Manaform Hellkite), since `TokenDefinition`'s power and toughness are fixed.

     **Reachability (2026-11-06):** unreachable — no registered card writes one.
     **Sized:** ~295–445 lines, the value over a set the largest.
     **Slotted:** `tarkir-dragonstorm-decks`.

399. **Combat damage is always power.** CR 510.1a's "equal to its power" is what
     `assign_combat_damage` reads, so "assigns combat damage equal to its toughness
     rather than its power" has no surface. Felothar, Abzan Armor's commander, prints
     it, as do Baldin, Assault Formation and Walking Bulwark.

     **Reachability (2026-11-06):** unreachable — no registered card prints it.
     **Sized:** ~60–100 lines: a static read at the assignment.
     **Slotted:** `tarkir-dragonstorm-decks`, its cheap gaps at step 9's close.

400. **"For each [object]" is refused at resolution.** `Effect::ForEach`'s arm errors,
     and `resolution-recipients-and-amounts` builds it over players only, its note
     filing objects here. Canopy Gargantuan, Curse of the Swine, Redoubled Stormsinger
     and Kaya, Geist Hunter each read something off the object in hand.

     **Reachability (2026-11-06):** unreachable — no registered card writes it.
     **Sized:** ~120–200 lines, with that note's decide-then-perform.
     **Slotted:** `tarkir-dragonstorm-decks`.

401. **No trigger counts a spell within a turn.** "Your second spell each turn" (Flurry
     on Aligned Heart and Shiko and Narset; Mangara) has no arm, and a history
     condition is the wrong word: as an intervening "if", a third spell in response
     stops it, which the text does not. `TriggerLimit::FirstTimeEachTurn` reads on a
     cast, and `readings_its_arms_cannot_give` refuses it on a zone change (Crawling
     Sensation) and an attack (Scourge of the Throne).

     **Reachability (2026-11-06):** unreachable — no registered card asks either.
     **Sized:** ~70–110 lines: `DrawFilter::NthThisTurn`'s shape on the cast arm, and
     a record's place in its turn.
     **Slotted:** `tarkir-dragonstorm-decks`.

402. **Eight keywords can't be written.** Surveil (CR 701.25) compiles and is refused
     at resolution; monstrosity (701.37, Protector of the Wastes, Stormbreath Dragon),
     proliferate (701.34), connive (701.50), exchange (701.12, Tree of Redemption),
     riot (702.136) and myriad (702.116, four cards, beside `token-copies`) have no
     primitive. Protection (702.16, Stormbreath Dragon) has its targeting half in
     `cant-be-targeted` and its blocking half in `combat-restrictions`, and leaves here
     what those do not hold: the keyword and its quality, and 702.16c–e's attachment
     and damage halves. Mobilize, battle cry and prowess write themselves out and
     play. Flanking, skulk and harmonize are their rows'.

     **Reachability (2026-11-06):** unreachable — no registered card prints one.
     **Sized:** ~640–1,020 lines, each with its card.
     **Slotted:** `tarkir-dragonstorm-decks`: surveil at its cheap gaps, the rest at the
     five decks.

403. **Two rules of a step no effect can change.** CR 502.3's untap reads only the
     active player, and a trigger cannot stand in for Seedborn Muse: nothing resolves
     in an untap step (CR 502.4), so its lands stay tapped through it. CR 500.5 empties
     a mana pool whatever Leyline Tyrant says, a replaced event `backlog.md` §2.5 lists,
     which arrives with its `GameAction` and kind.

     **Reachability (2026-11-06):** unreachable — no registered card prints either.
     **Sized:** ~100–160 lines: a query at the untap, and the emptying's event.
     **Slotted:** `tarkir-dragonstorm-decks` for the untap's query, and
     `mana-kept-and-lost` for the emptying's event (the owner, at #323's
     review, 2026-11-13). The emptying's event is "Before Layers" item 4's
     build too, designed in
     `mana-architecture.md#decision-5-mana-kept-past-a-steps-end-and-mana-lost`.

404. **Five words one card each asks.** "If that spell is countered this way, exile
     it instead" (Transcendent Dragon): a replacement made first does not reach the
     spell, on either zone-change pattern. "When you cycle this card" (Dismantling
     Wave). "Choose an opponent at random" (Territorial Hellkite). "Have all activated
     abilities of all land cards exiled with this creature" (Steward of the Harvest).
     "Whose controller was dealt combat damage by this creature" (Steel Hellkite).
     The sixth, Slaughter the Strong's total and its "sacrifices all other
     creatures", is built and the card registered (#334).

     **Reachability (2026-11-06):** unreachable — no registered card asks one.
     **Sized:** ~330–540 lines, each with its card.
     **Slotted:** `tarkir-dragonstorm-decks`.

405. **No instruction exiles the top of a library.** `Mill` and
     `PutTopCardsIntoHand` name top cards and `EffectPrimitive::Exile` takes a recipient,
     and no recipient is "the top N": `exile` over `each_in` resolves and moves nothing
     (item 350). Atsushi, Gix, Grenzo, Neriv, Parapet Thrasher and Zenith Festival print
     it, each the first half of an impulse draw whose second half is a cast.

     **Reachability (2026-11-06):** unreachable — no registered card exiles a top card.
     **Sized:** ~40–70 lines: the primitive and its zone-change act.
     **Slotted:** `casting-from-other-zones`, whose permission is its other half.

406. **Only an ability's source can deal its damage.** `EffectPrimitive::DealDamage` holds an
     amount and no source, so "it deals" of another object has no word (CR 120.1): the
     entering Dragon on Dragon Tempest, the goaded attacker on Vengeful Ancestor.

     **Reachability (2026-11-06):** unreachable — no registered card asks it.
     **Sized:** ~30–50 lines: a source on the primitive, from an event role.
     **Slotted:** `tarkir-dragonstorm-decks`.

407. **CR 613.7m's "becoming attached simultaneously" has no event to read.** The
     order is built for objects arriving in a zone together. Two Auras or Equipment
     attached to objects at once would each take `attach`'s own stamp in the order
     they performed, with no APNAP and no choice, since no batch holds two `Attach`
     proposals: an entry's attachment rides on its entry, and is dealt with it.

     **Reachability (2026-11-06):** unreachable — no registered card attaches two
     objects at once.
     **Sized:** ~20–30 lines: `object_stamped` reading the attach proposal, with its
     first card.
     **Slotted:** `card-and-object-model`, whose attachment to a player reshapes `attach`.

408. **A mana ability's payment keeps nothing of what it used.** `activate_mana_ability`
     drops `Payment::paid_with`, having no stack entry to hold it, so Soldevi Adnate's
     "Add an amount of {B} equal to the sacrificed creature's mana value" has no word
     to read. A mana ability resolves as it is activated (CR 605.3b), so the list can
     be handed to it directly.

     **Reachability (2026-11-06):** unreachable — no registered mana ability reads a
     cost's object.
     **Sized:** ~15–25 lines, with `ResolutionContext` carrying the list.
     **Slotted:** `mana-ability-costs`, which widens what a mana ability's cost can be.

409. **CR 303.7a's Role rule is no state-based action yet.** "If a permanent has more
     than one Role controlled by the same player attached to it, each of those Roles
     except the one with the most recent timestamp is put into its owner's graveyard."
     It is one of the three readers of a timestamp decision 6 names, and the only one
     with a rule the engine has nowhere. CR 613.7m needs no arm for it: all seven Role
     tokens generate a continuous effect from a static ability (Scryfall, `t:role`,
     2026-11-06), so the row check asks for them already.

     **Reachability (2026-11-06):** unreachable — no registered card makes a Role.
     **Sized:** ~30–40 lines: an arm in the state-based sweep, with a fixture of two
     Roles on one creature in both timestamp orders.
     **Slotted:** Phase 9, with the first card that makes a Role.

410. **`no_registered_cost_asks_its_order` grows with the registry.** It pays every
     registered cost of two or more parts on a board, twice, with the audit paying
     each in every order, so its time is linear in the registered cards with such
     costs. Measured 2026-11-07 at 218 cards: 54 ms in release, about 85 ms in
     debug, run alone.

     **Reachability (2026-11-07):** a lever, not a fault: it binds once the
     registry nears 10,000 cards, about a second in debug.
     **Sized:** move it to run in release only, as the whole-game tests do, or
     sample the registry by a seeded draw; ~10 lines either way.
     **Slotted:** Phase 9, card breadth, once the registry passes 5,000 cards,
     or sooner if `cargo test`'s slowest test is this one.

411. **Nine hand-rolled bit sets, one shape.** Three vocabularies of named flags
     (`engine::layers::board`'s `Channels`, `PaymentChannels`,
     `TriggerBindingReads`) and six sets over an enum (`ZoneSet`, `CardTypes`,
     `EventKindMask`, `GameActionKindMask`, the layer memo's `GatedInputs`, the mana
     supply's `ManaTypes`), each repeating empty, union, `intersects` and
     `contains` at 15 to 60 lines. The owner chose the `bitflags` crate at #316's
     review (2026-11-07): one vocabulary, and a panic prints `POOL | LIFE` where it
     now prints `PaymentChannels(3)`. It is the crate's second dependency: no
     RustSec advisory, no required dependency of its own, one publisher, a release
     every one to three months, pinned by `Cargo.lock` under CI's `--locked`.

     **Reachability (2026-11-07):** no game, log or test moves; panics and `Debug`
     strings read differently.
     **Sized:** about 770 lines name the nine types; the named-flag sets first,
     and an enum set moves only where `bitflags` keeps its `of(kind)` as plain.
     **Slotted:** its own PR, ahead of `fork-test-at-every-decision`, never inside
     an engine PR.

### Found by `modes-chosen-and-resolved` (2026-11-07)

412. **~~A count of X offers every payable X, past the modes it can take.~~ — ✅ CLOSED 2026-11-07 (`mode-rules-and-costs`).** — archived.
     A count of X whose modes are each chosen once offers no X past the
     modes it can take, and the why panel says so.
     **Reachability (2026-11-07):** closed — `mode-rules-and-costs`.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 412".

413. **~~A chosen mode's targets are told apart by count, not held by the mode.~~ — ✅ CLOSED 2026-11-07 (`mode-rules-and-costs`).** — archived.
     `StackEntry.announced` is an `Announcement`: the effect's instances, or
     each `ChosenMode` with its own.
     **Reachability (2026-11-07):** closed — `mode-rules-and-costs`.
     Full entry: `plans/archive/codebase-state-closed.md`, "Item 413".

### Found by `mode-rules-and-costs` (2026-11-07)

414. **The save has no word for the modes an ability chose before.**
     `GameHistory::modes_chosen` is what "choose one that hasn't been chosen
     [this turn]" reads, and `scenario::write` reports a board where an
     ability that still exists has chosen modes as unwritten rather than
     writing it as though it had chosen none, so the round trip skips such a
     board. The word is a card line's: `ability N chose modes 1, 3` (and a
     `this turn:` form for the scope that ends with the turn), read back by
     the builder into the record.
     **Reachability (2026-11-07):** reachable — not wrong today: a game with
     Demonic Pact on the battlefield after its first upkeep is not saved, and
     the dev GUI's save says so.
     **Sized:** ~80–120 lines: the word on `CardWord`, its parse, write and
     build, a round-trip test.
     **Slotted:** `pausing-at-a-decision`'s build, which writes a paused
     game's board, and owns the save's vocabulary.

415. **A player an instance of "target" chose can't be named by a filter or a
     performer, nor declared by a sentence's subject.** Shadrix Silverquill's
     third mode, "Target player puts a +1/+1 counter on each creature they
     control": "they" is the target player, as a filter's controller and as
     who puts the counters (`AddCounters.by`), and "target player" is the
     sentence's subject, which no atom acts on, so `Effect::target_instances` never
     declares it. A `PlayerRef` arm naming the player instance k chose is
     small (six exhaustive matches; `matches_for_effect` would hand the
     filter the resolution's survivors); declaring the instance is the shape
     question: a recipient arm, "each [filter] [target player] controls",
     which declares its player the way an edict's sacrificer is declared
     (`EffectPrimitive::Sacrifice { sacrificed_by }`).
     Splinter & Leo ("each other creature target player controls"),
     Requisition Raid and Rustler Rampage print the same shape, and 223 cards
     say "that player controls" (item 342).
     **Reachability (2026-11-07):** unreachable — no registered card writes
     it; Shadrix's other rules are carried by Divided Envoy, a fixture.
     **Sized:** ~150–250 lines with Shadrix registered.
     **Slotted:** `multiplayer-rules`, beside item 342, whose `PlayerSet::Player`
     holds the arm in a filter.

416. **No mode is chosen at random.** CR 700.2 lets the game choose a modal
     ability's modes at random (Summon: Magus Sisters and four more, by the
     choices census); decision 2 names the chooser "at random from
     `GameState.rng`, which asks nothing", and `ModeChooser` has the
     controller and an opponent.
     **Reachability (2026-11-07):** unreachable — no registered card chooses
     its modes at random, and none in `tdc` does.
     **Sized:** ~30–50 lines: the arm, a draw from the game's generator over
     the listed sets, and a fixture.
     **Slotted:** `breadth-features`, with its first card.

### Found by `mode-picker` (2026-11-09)

417. **A mode's words reach no client yet.** — ✅ closed.
     The picker labeled each row by its place alone ("Mode 3"). Each `Mode`
     now holds its line of the ability's text, cut in `AbilityDef::new`;
     `ChooseModes` carries the words of the node being announced, so a
     grant's or a copy's are its own, and `words::display::mode_label` words a
     row "3. Tap all creatures your opponents control."
     **Reachability (2026-11-12):** closed — PR #320, at the owner's word in
     review.

### Found by the process PR at #320 (2026-11-13)

418. **`EventPattern`'s doc counts two `GameAction` variants with no arm, and
     there are seven.** — ✅ closed. The doc names the seven and why each has
     none, `CreateTokenIn` no longer calls itself "the second exemption", and
     `BecomeBlocked`'s own doc says why it has none.
     **Reachability (2026-11-13):** closed — PR #324.

### Found by `pay-as-an-effect-resolves` (2026-11-13)

419. **A reflexive "when you do" after a payment of mana has no record to
     see.** CR 603.12's trigger matches its event among the records of the
     instruction before it, and spending mana leaves none: `pay_costs`
     writes the pool, and `GameEvent::ManaSpent` is
     `mana-architecture.md`'s decision 4. Leyline Tyrant's "you may pay any
     amount of {R}. When you do, it deals that much damage" is tested on its
     payment alone. A sacrifice or life paid this way has its record, and
     "that much" can read the X the payment chose (CR 107.3f, carried by
     107.3n) or the record's amount.
     **Reachability (2026-11-13):** unreachable — no registered card makes a
     reflexive trigger after a payment of mana; Leyline Tyrant is registered
     by `mana-kept-and-lost`, after the event exists.
     **Slotted:** `restricted-mana-plus-spend-riders`, whose `ManaSpent` the
     trigger matches; the fixture gains its reflexive half there.
     **Sized:** ~20–40 lines: the reflexive half of the fixture and its test.

420. **Two shapes of CR 118.12 are refused, not built.** A payment that is
     not the whole of an `Effect::Optional` errs at resolution: a mandatory
     "pay [cost]", whose "if you don't" asks whether the player started to
     pay, and who may still decline by not activating mana abilities (CR
     118.3c): Pact of Negation's "At the beginning of your next upkeep, pay
     {3}{U}{U}. If you don't, you lose the game." So does "any player" around
     an action that is not a `Cost`: Browbeat's "Any player may have Browbeat
     deal 5 damage to them. If no one does, target player draws three cards."
     And so does an X no one has chosen, in a payment asked of a player who
     does not control the resolving object: CR 107.3f gives that choice to
     the controller, and every printed "unless … pays {X}" has its X in its
     own cost, which the payment reads (CR 107.3a).
     **Reachability (2026-11-13):** unreachable — every registered payment is
     a "may" or an "unless", and no registered card asks any player for
     another action.
     **Slotted:** `breadth-features`, with each shape's first card.
     **Sized:** ~20–40 lines each: the answer of a mandatory payment, the
     walk over players for a non-payment `Optional`, and the controller's X
     chosen before the payer is asked.

421. **A payment of a cost the engine cannot check is never offered.**
     `Cost::Discard`, `ExileFromGraveyard`, `RemoveCounters` and `AddCounters`
     answer `CannotPay::Unchecked`, so "unless they discard a land card"
     (Compulsive Research, the gap census's) and "Ward—Discard a card" would
     always do what follows, the payer never asked.
     **Reachability (2026-11-13):** unreachable — no registered payment asks
     one of the four.
     **Slotted:** `remaining-costs`, which builds the four as costs.
     **Sized:** none here: the payment reads `can_pay_costs` and pays through
     `pay_costs`, so the four work at resolution once they work at a cast.

422. **A payment reads no X its text defines (CR 107.3c, 702.21b).** `ward`
     takes fixed costs; "ward {X}, where X is …" needs a cost whose amount is
     read as the trigger resolves (ATOM-702.21b-001). So does Champions of
     Minas Tirith's "that opponent may pay {X}, where X is the number of
     cards in their hand". Written as a bare {X} today, either is refused
     (item 420's third shape), not chosen by the payer.
     **Reachability (2026-11-14):** unreachable — no registered card has one,
     and `tdc`'s ward is {2}.
     **Slotted:** `breadth-features`, with its first card.
     **Sized:** ~30–50 lines: an amount in a payment's cost, evaluated as it
     is offered.

423. **An amount paid as an effect resolves is paid in mana alone.**
     `Cost::AnyAmountOfMana` holds one `ManaSymbol`, Leyline Tyrant's {R}
     or `Generic` for "any amount of mana"; it was a field beside
     the costs on `EffectPrimitive::Pay` and on the payment's question until #346
     made it a cost among them, and a `ManaCost` until the owner ruled in
     that PR that "any amount of" names one symbol. Only `offer_payment` chooses its amount: one
     among a spell's or an ability's costs to cast or activate, a variable
     cost CR 601.2b would announce, is offered as payable, since any amount
     includes none, then reaches `pay_single_cost` unchosen and is refused.
     "Any amount of life" (Necrodominance,
     Plague of Vermin) and "any amount of {E}" (Harnessed Lightning, Galvanic
     Discharge) pay another unit. On Scryfall (2026-11-13), "may pay any
     amount of" reads 7 cards for energy, 7 for life and 10 for mana, beside
     31 that pay {X} and 14 that pay X life, many of those last as a cost to
     cast. "Pay {1}{W} any number of times" (Intrepid Adversary and its
     cycle, Taste of Paradise, Primitive Justice: 7 cards on Scryfall,
     2026-12-13) is another sentence, a whole cost paid a chosen number of
     times, and nothing writes it.
     **Reachability (2026-11-13):** unreachable — no registered card pays an
     amount at resolution.
     **Slotted:** `breadth-features`, with each unit's first card; energy
     with `remaining-costs`' counters as costs.
     **Sized:** ~30–50 lines: a unit of life or of a counter beside the
     mana symbol, its amounts read off the payer's life or counters. Found
     by the pre-review.

424. **"Each player may pay any amount" is not written.** Join forces
     (Alliance of Arms, Collective Voyage, Minds Aglow, Shared Trauma,
     Mana-Charged Dragon) asks every player in turn, starting with you, and
     reads the total "paid this way"; Liege of the Hollows gives each player
     their own amount. `PlayerRef::AnyPlayer` stops at the first payer and
     the resolution keeps one X, so neither is either shape. Found at the
     owner's review of #324.
     **Reachability (2026-11-14):** unreachable — no registered card has
     either.
     **Slotted:** `breadth-features`, with its first card.
     **Sized:** ~40–70 lines: an `Optional` chooser walking every player,
     and the amounts kept per payer and summed.

### Found by `choose-as-an-effect-resolves` (2026-11-14)

425. **A player chosen as an effect applies is refused.** — ✅ closed. A
     choose step chooses a player (`Choice::Player`, asked as
     `ChoosePlayer` or drawn at random), keeps them, and a verb on "the
     chosen" acts on them while they are in the game. As filed:
     `EffectRecipient::Choose` over `ObjectOrPlayerFilter::Player` or `Any` errs at
     resolution: "choose a player" is decision 7's `ChoosePlayer`, a value with
     its own kind and words, and a player verb finds its player through
     `resolve_player_for_self`, which no choice reaches. The Black Gate's
     "choose a player with the most life or tied for most life" is one, and
     decision 7 counts 38 such cards.
     **Reachability (2026-11-15):** closed — PR #330.

426. **"It" after a choice made as the effect applies has no word.** — ✅
     closed. A choose step keeps what it chose under a name
     (`ChoiceKind`), and a later step reads the name: as what a verb acts
     on, as an amount, or inside a filter. Every choice of objects is a
     choose step, so a chain on "the chosen" never chooses again, and the
     builder's refusal of a chain went with the shape it guarded. As filed:
     a later instruction naming what a `Choose` chose cannot be written:
     `SameTargetInstanceAs` names an instance of "target", which a choice is not,
     and nothing keeps a resolution's picks for a later atom. A chained
     change ("choose a creature you control; it gets +2/+2 and gains
     trample") would choose again, so the registry refuses the chain. 68 of
     the 75 cards in `Choose`'s census family name the chosen object again
     within the clause that follows (a word read, so approximate): Crush
     Underfoot's "it deals damage equal to its power", Season of Weaving's
     "a copy of it", Gideon's Sacrifice's "the chosen permanent", The
     Elderspell's "put two loyalty counters on it", and The Black Gate's
     "that player".
     **Reachability (2026-11-15):** closed — PR #330.

427. **The dev GUI's click tests reached their coverage on some deals only.**
     — ✅ closed. `devgui/tests/random_clicks.rs` asserts that its dealt games
     close the why panel, and the close was drawn as one input among a
     board's items and the panel's links. With Feast of the Victorious Dead
     pooled, seeds 1–3 asked 213 whys and closed the panel none of the times.
     The close now has odds of its own (`CLOSE_ONE_IN`), so reaching it is the
     click policy's, not the deal's: seeds 1–3 pass, and so do 4–6, 7–9 and
     16–18, which failed before. The seeds were not re-picked (the owner, at
     #326's review: a test made to pass by its seeds proves nothing).
     **Reachability (2026-11-14):** closed — #326.

### Found by `value-chosen-as-an-effect-resolves` (2026-11-15)

428. **A chosen value cannot outlive the resolution that chose it.** What a
     choose step keeps is gone when its spell or ability finishes resolving,
     and the registry's tests refuse a kept name in anything that outlasts
     it. So these cannot be written: an effect made with the value it read
     (The Black Gate's "can't attack that player", Conjurer's Ban, Twins of
     Discord, Zombie Boa); a change's own parameter from a choice (Akroma's
     Blessing's protection from the chosen color, Terraformer, Linvala) and
     the ones chosen inline (Mistform Dreamer); a chosen object a lasting
     effect or a later trigger names (Gideon's Sacrifice, Azra Oddsmaker).
     Three kinds are read only that way and have no question yet: a basic
     land type, a keyword, and a card name, with its catalog and Garth
     One-Eye's "a card name that hasn't been chosen". Filed into it at the
     second row's close (2026-12-03): Council Guardian's color vote, read
     by its protection; and Order of Succession's and Aminatou's "left or
     right", a direction around the table.
     **Reachability (2026-11-15):** unreachable — no registered card keeps a
     chosen value past its resolution, and the registry's test refuses one.
     **Sized:** ~1,200–2,000 lines with its tests, about 130 printed cards.
     **Slotted:** `values-kept-past-the-resolution`.

429. **A walk answered by one player for each is refused.** — ✅ closed. A
     walk starts from the player the card names ("starting with you"), in
     turn order from them (CR 701.38a), and one player can answer for each
     player of it ("for each player, choose friend or foe"), each question
     saying whom its answer is for (its `choosing_for_player`). A
     walk can be a vote (CR 701.38). As filed: a walk answered by one
     player for each, or at random for each, was refused by the registry
     until its first card; the second is item 452.
     **Reachability (2026-12-03):** closed — `votes-in-turn-order`.

430. **A chosen player or object is named by a verb, an amount's number and
     a filter, and nowhere else.** A player word does not read one: "the
     creatures that player controls" (a filter's controller) and "you and
     that player" (a group) have no chosen arm. A chosen object is not the
     thing a number is read off or the thing that deals damage (Crush
     Underfoot's "it deals damage equal to its power"), and "its
     controller" of a chosen object is refused. And a kept name is written
     into a filter where a resolution matches each object against it (a
     sweep, a count, a choice's and an edict's candidates); a filter read
     anywhere else in a resolution, a copy's set among them, refuses the
     name, loudly.
     **Reachability (2026-11-15):** unreachable — no registered card writes
     one, and the filter table refuses a name nobody read.
     **Sized:** ~60–110 lines: an arm on the player words and on the
     antecedents, and the fill called at the remaining sites.
     **Slotted:** `resolution-recipients-and-amounts`.

431. **A token copy of a chosen object is not written.** Season of Weaving,
     Calamity, Galloping Inferno: "create a token that's a copy of it"
     after a choice.
     **Reachability (2026-11-15):** unreachable — no registered card makes a
     token copy.
     **Sized:** ~15–30 lines beside the token copy: the chosen object as its
     donor.
     **Slotted:** `token-copies`.

432. **A chosen value is never read over a hidden zone, nor kept secret.**
     62 printed filters read a chosen value over a hand or a library, most
     of them a card name, and The Toymaker's Trap chooses its number in
     secret. Every choice here is announced as it is made. A value drawn
     at random is the other way round: nobody is asked, so no decision is
     logged, and it is not noted as an unasked answer is; a client learns
     the pick from what the next step does. Territorial Hellkite and Ruhan
     of the Fomori read the pick only as an attack requirement (#330's
     pre-review, left to the owner).
     **Reachability (2026-11-15):** unreachable — no registered card has
     either.
     **Sized:** with the model, not counted apart.
     **Slotted:** `information-model`.

433. **A mana ability has nowhere to keep a choice.** What a choose step
     keeps is kept on the stack object resolving, and a mana ability
     resolves none (CR 605.3b), so "add one mana of the chosen color" after
     a choice in the same ability is an error as it resolves.
     **Reachability (2026-11-15):** unreachable — no registered mana ability
     chooses.
     **Sized:** ~30–60 lines: the kept list on the mana ability's own
     resolution.
     **Slotted:** `chosen-color-plus-could-produce`.

434. **`EffectRecipient::Choose` is a label, and still a recipient's arm.**
     No card writes it since every choice of objects became a choose step,
     and no question carries it since a choice that targets nothing (a
     choose step's objects, an edict's pick, an Aura's host) became
     `Question::ChooseWithoutTargeting`, which holds its `source` alone. One
     site still builds it, `pick_objects`' caller in `engine/resolve.rs`, to
     word an error. It stays an `EffectRecipient` variant, refused wherever a
     verb would act on it, until that error is worded another way.
     **The label says who the answer is for**, as `choosing_for_player`
     does on the other choose questions since `votes-in-turn-order`
     (`secret-choices-and-words`' design stop): of the 16 printed cards where
     one player answers for each
     player, ten choose an object, and their question is this one.
     **Reachability (2026-11-15):** not wrong — the registry's tests refuse
     a card that writes it, and a resolution refuses it loudly.
     **Sized:** ~40–70 lines: `is_secret_choice` and `choosing_for_player` on the
     question, as each other choose question holds them, and the arm
     removed from each match; ~10 more for who the answer is for. Two
     shapes err as they resolve until then (`choose_and_keep`): objects
     chosen secretly, and objects chosen for each player.
     **Slotted:** `card-and-object-model`.

435. **An amount or a player word that reads a choice never made is an
     error.** — ✅ closed. Each step's own words give the list of choices it
     reads (`engine/choice_dependencies.rs`, every match exhaustive), asked before
     the step acts: a step reading a choice never made does not happen (CR
     608.2b), an "if you do" after it reads `Cant`, a "may" on it is not
     offered, and an "if" that cannot be read is false. The registry's
     read-after-keep test reads the same list in place of a scan of the
     step's printed form, and refuses a read of one answer after a walk.
     Its boards failed first. As filed: A choose step whose chooser is not there (a target that went
     illegal while the spell still resolves, a player gone) chooses
     nothing, and CR 608.2b's "any part of the effect that requires that
     information won't happen" holds where the engine can tell: a verb on
     "the chosen" acts on nothing, a filter naming the choice describes no
     object, a later choose step chooses nothing. An amount ("you draw that
     many cards") and a player word ("that player may") cannot say "this
     step should not happen" from where they are read, so each errs, as an
     X never chosen does. The exact answer needs each step's list of the
     names it reads, asked before the step acts.
     **Reachability (2026-11-18):** closed — PR #334.

436. **A creature type is chosen from 316 buttons in the dev GUI.** The
     window draws a choice of one as a button an option, which is five for
     a color and 316 for a creature type; nobody has looked at that prompt
     in the window, and its test builds one option.
     **Reachability (2026-11-15):** reachable, not wrong — Kindred
     Dominance's fixture asks it; every type is offered and any can be
     picked.
     **Sized:** ~60–120 lines in the dev GUI: a filter box over a long
     list, plain Rust under a test.
     **Slotted:** `devgui-at-five-seats`.

437. **Two choices of one kind from one source are one question to a
     client.** A choose step's question carries its kind and the object
     resolving, so Bestowed Favors' "choose a player" and its "choose an
     opponent" are both `ChoosePlayer { source }`, told apart by their
     order and their options; Gluntch, the Bestower asks three. A mode's
     question carries its words (#320); a choose step's does not.
     **What lands first, and what does not** (the third stop of
     `handoffs/values-chosen-at-resolution.md`, decision 6, settled C): a
     choose question's own facts, its source and whether the answer is
     secret in `secret-choices-and-words`, and who the answer is for
     (`choosing_for_player`) in `votes-in-turn-order`; both landed. Each question
     holds the three as its own fields.
     The step's words are not in either, and the decision log's line for an
     answer names the player asked and not whom the answer is for: the
     owner left that to this item's slot with the words (#337's review
     round 1, 2026-12-03), about 35–40 lines whenever it lands, since replay
     re-derives it and no game, test or fixture moves. **The owner's two conditions on whatever closes this**: a
     card's rules text is written once, and a step's words are not found
     by cutting that text into sentences ("I worry about effects that span
     multiple sentences, and linked effects").
     **Reachability (2026-11-15):** reachable, not wrong — the fixture
     plays right; an AI client or a log reader has only the order.
     **Sized:** ~40–80 lines for a question's words, by the first count;
     not re-counted, since no shape meets both conditions yet.
     **Slotted:** `information-model`, the row that designs what a client
     is handed.

438. **Divine Reckoning, Gluntch, the Bestower and Prisoner's Dilemma are
     not registered.** The row's design note listed the first two as
     playable and neither is. Divine Reckoning has flashback, and
     `AlternativeCost::Flashback` is an arm no cast reads: nothing casts
     from a graveyard. Gluntch's third player creates Treasure tokens,
     whose "add one mana of any color" and sacrifice cost are unbuilt.
     Prisoner's Dilemma prints "Flashback {5}{R}{R}" too, found at
     `secret-choices-and-words`' design stop; it is the one printed card
     that reads "if each opponent chose". What each proves is on an
     invented card that cites its rulings ("One Apiece" for Divine
     Reckoning #7, in `phase_several_choosers_at_one_step_integration_test`;
     "Three Favors" for Gluntch #1 to #3 and "Prisoner's Dilemma
     Fixture", the card less its flashback, in `cards::fixtures::choices`),
     so the ledger already holds them as cited cards.
     **Reachability (2026-11-18):** unreachable — none is registered.
     **Sized:** a card function each and its rulings section, ~40 lines
     apiece, the cited boards re-pointed at the card.
     **Slotted:** `casting-from-other-zones` for Divine Reckoning and
     Prisoner's Dilemma, and `any-color-plus-painlands-plus-signets` for
     Gluntch.

439. **A total limits a choose step's objects, at most or at least, and
     nothing else.** `ChoiceTotalBound` is read where a choose step picks objects
     (Slaughter the Strong; Destined Confrontation is the other printed
     one). Not written: a total on targets (15 cards, The War in Heaven's
     "up to three target creature cards with total mana value 8 or less"),
     checked as they are announced (CR 601.2c), with how CR 608.2b reads
     it the open question; a total on what is tapped for a cost or put
     from a zone (about 27, Mossbridge Troll, Protean Hulk); a total of
     mana value; and a total that is exactly a number, which no card
     prints (two Scryfall phrasings, 2026-11-18) and the registry
     refuses, since whether any pick adds up to it is a search over
     subsets where the other two are decided by one pick, the lowest
     total there is or the highest.
     **Reachability (2026-11-18):** unreachable — no registered card writes
     any, and the registry's test refuses "exactly".
     **Sized:** ~80–140 lines for targets, the limit read at the
     announcement and `ChooseObjectsWithATotal` asked there; the cost and zone
     ones with their rows.
     **Slotted:** `resolution-recipients-and-amounts`.

440. **Several picks by one answerer are not written.** "An artifact, a
     creature, an enchantment, and a land" (Cataclysm, Tragic Arrogance),
     "a creature they control and a creature they don't control" (CR
     101.4c): a choose step picks by one filter and one count. The edict's
     `Choice` no longer promises the arm; it is a choose step's, where a
     permanent may answer two categories.
     **Reachability (2026-11-18):** unreachable — no registered card asks
     for one.
     **Sized:** ~100–160 lines: a choose step's categories, one question
     apiece or one over all, which its first card decides.
     **Slotted:** `resolution-recipients-and-amounts`.

441. **"Each player sacrifices all …" has two spellings coming.** It is
     written as `EffectPrimitive::Sacrifice { sacrificed_by }` on
     `FilteredPermanents` (`sacrifice_all`; until 2026-12-28 an edict whose
     count was all): each player's own, all of them, nothing chosen.
     `resolution-recipients-and-amounts`
     settled a body done once for each player as
     `Effect::ForEach(Over::Players(..), body)`, decided for each player and
     performed as one event, built first for a token body. A sacrifice
     taught to decide per player there says the same thing, and the two
     should be one. Printed (Scryfall, 2026-11-18): 25 cards say
     "sacrifices all other" or "the rest", and 10 have a player other than
     you "sacrifice all" of something. Two registered cards write
     `sacrifice_all`: Slaughter the Strong and Choice of Damnations. One player
     verb is in the same place: a verb that takes one player, handed the
     several a walk chose, is refused (a draw and a life loss take each).
     **Reachability (2026-11-18):** reachable, not wrong — both cards play
     right; what is owed is one spelling.
     **Sized:** ~30–60 lines once `ForEach` over players takes a sacrifice
     body: the cards re-pointed, or the reason both stay written down.
     **Slotted:** `resolution-recipients-and-amounts`.

442. **A second choice of one kind is kept under a name of its own.** —
     ✅ closed by `secret-choices-and-words`: a record for each choose step
     (`state::kept_choices`), "the chosen" and "chosen this way" as two
     answer scopes (`AnswerScope`), and a step that excludes previous
     choices (`excludes_previous_choices`); the three names and six words
     are gone, and Fortunate Few's second step excludes the first's. A
     choose step replaces what an earlier one kept under its name
     (`keep_as`), so "choose a second player" and Fortunate Few's "then
     each other player chooses" each took a name (`ChoiceKind::SecondPlayer`,
     `ThirdPlayer`, `ObjectsTheOthersChose`), a reader apiece
     (`the_second_chosen_player()`, `one_the_others_chose()`), and a match
     saying which names are players (`is_a_player`). A name should be the
     kind of thing chosen and nothing else, for any number of choices of
     it: an author who meets one effect written as two words expects more
     of them (the owner, #334's review, 2026-12-01).
     **Taken (the owner, 2026-12-01):** a step that chooses *another*
     keeps its answers beside the earlier ones and is offered none of
     them; "chosen this way" reads every answer kept under the name; and
     "the chosen player" reads the one answer of the nearest choose step
     before it. Gluntch is then a player chosen, its instruction, another
     chosen, its instruction, and again; Fortunate Few's two instructions
     feed one set, read with one word.
     **Which step "the chosen player" reads, as the owner corrected it at
     the design stop** (the third stop of
     `handoffs/values-chosen-at-resolution.md`, decision 1, settled D):
     the last record of its kind, whichever step kept it. In text that
     runs straight through that is the nearest choose step before the
     read (CR 608.2c). After a branch that chose again, or two steps with
     no read between, it is still the last record, and nothing checks
     those shapes in this row: the checks an author's mistake would want
     are item 447, slotted after the engine. The kept list's five rules
     and the proof that they give both reads are in "The shapes after item
     442" of that note.
     **Not covered:** naming an earlier pick by its place, and two
     choices of one kind kept together with no repeat forbidden, item 444.
     **Reachability (2026-12-01):** closed — built in
     `secret-choices-and-words`.
     **Sized:** 165–255 of code and 205–310 of tests, re-counted at the
     design stop: the two reads, the kept list as a type with the
     soundness probe ported as its unit test, and no new refusal.
     **Slotted:** `secret-choices-and-words`, ahead of its cards.

443. **A chosen number with no top reaches performers written for small
     ones.** "Choose a number" with no most printed
     (`Choice::Number { most: None }`) is any u64. The two life
     performers take one at their edge (#334); no other performer was read
     for it. `GameAction::DrawCards` loops once a card, so "draw that many"
     would not return, and damage to a planeswalker narrows its amount to a
     `u32` (`engine/actions.rs`). The random agent stops twenty past the
     least, so only a person or a scripted answer names a large one. The
     number is `GameNumber`'s to hold (`backlog.md` §2.28). Until it
     exists, a card that reads an open number into anything but a life
     change, a comparison or a count of picks reads that performer first.
     **Reachability (2026-12-01):** unreachable — Choice of Damnations is
     the one registered card that asks for one, and reads it into a life
     loss and a count of permanents kept.
     **Sized:** with `GameNumber`; if a card arrives first, ~30–50 lines
     for a registry refusal of an open number read by a performer nobody
     checked.
     **Slotted:** `loop-detection`.

444. **An earlier pick named by its place, and two picks of one kind kept
     together where a repeat is allowed.** The kept list keeps a record for
     each choose step in the order run, and reads the last one or all of
     them (item 442). Vision Charm's "each land of the first chosen type
     becomes the second chosen type" names one by its place, which is a
     third read: the n-th record since the last step that did not exclude
     previous choices.
     Illusionary Terrain reads the same two types off its permanent for as
     long as it stays, which is `values-kept-past-the-resolution`'s store.
     Vision Charm's "a land type and a basic land type" may name one type
     twice, and Cultural Exchange's second set of creatures is not
     "another" set: each wants the first half of excluding previous
     choices (kept beside the earlier record) without its second (offered
     none of them), so `excludes_previous_choices` splits into those two
     facts with the first such card.
     Two refusals that row's loops bring are held here too: a read at the
     top of a body done once for each player, which reads its last pass's
     record, and a walk's question that reads an earlier choice of its own
     kind, which reads the walk itself (the walk opens its record first).
     **Reachability (2026-12-01):** unreachable — no registered card names
     a pick by its place, keeps two picks of one kind with a repeat
     allowed, or resolves a loop.
     **Sized:** ~40–70 lines for the read by place with its probe case,
     and ~20–30 for the flag's split, each with its card's board.
     **Slotted:** `resolution-recipients-and-amounts`, and
     `values-kept-past-the-resolution` for Illusionary Terrain.

445. **Excluding previous choices of a number errs as it resolves.** A
     choose step that excludes previous choices (`excludes_previous_choices`)
     leaves out what was chosen before it, which is a line over the
     question's options for a player, objects, a color, the two types and
     a word. A number is asked as a range, and the one printed card that
     excludes earlier numbers chooses "a number that hasn't been chosen"
     across resolutions (The Toymaker's Trap), so a number step that
     excludes previous choices is refused as it resolves.
     **Reachability (2026-12-01):** unreachable — no registered card
     excludes previous choices of a number.
     **Sized:** ~30–50 lines with The Toymaker's Trap's board: the range
     offered less the numbers chosen.
     **Slotted:** `values-kept-past-the-resolution`, with The Toymaker's
     Trap.

446. **A step that excludes previous choices beside a secret answer shows
     the answer.** Its options leave out what was chosen before it, so a
     secret answer not yet revealed is shown by its absence from the next
     player's list. No printed card excludes previous choices beside a
     secret one.
     **Reachability (2026-12-01):** unreachable — no registered card has
     both.
     **Sized:** with the seat's view: a list one seat sees with an option
     left out that another seat sees whole.
     **Slotted:** `information-model`, which decides what a seat's view does
     with such a list.

447. **The authoring checks for choose steps are not built.** The
     registry's walk of what each step keeps refuses a read of a kind
     nothing kept, and a read of one answer after a walk's several. The
     third stop of `handoffs/values-chosen-at-resolution.md` (decision 1,
     settled D: an authoring check comes after the engine) built no more.
     Owed, each a refusal with a board: a single read after a branch that
     chose again, or after two steps with no read between; a walk's
     question that reads its own kind; excluding previous choices with
     nothing of its kind chosen before it, which leaves nothing out;
     excluding them on or beside a secret answer, which shows the answer by
     leaving it out; a secret answer read before its reveal; a card that
     prints "secretly" with no secret choose step (`.secretly()` or
     `.excluding_previous_choices()` written on what is not a choose step
     fails a debug assertion since #336's review, and a release build still
     passes the effect through); a word a later step names that its
     choose step does not offer (`the_word("foee")` matches no answer, so
     nobody is ever a foe), and a step's words not found in its rules text,
     the check the second row's decision on words planned; and the door a
     card from outside the registry comes through, a custom card's.
     **Reachability (2026-12-01):** unreachable — no registered card writes
     any of these shapes, and the engine follows the kept list's third rule
     for each.
     **Sized:** ~100–165 lines with boards, from the design stop's counts
     of each.
     **Slotted:** `rulings-for-every-card`.

448. **A chosen pile is planned as a second name.** — ✅ closed. Re-read
     against the kept list, decision 9's shape stands: a separation step
     and a pile step, two kinds, `ChoiceKind::PileSeparation` and
     `ChoiceKind::Pile`, each named for the thing chosen as item 442's
     rule names every kind. A pile's kind is not `Objects`, so choosing one
     never replaces an earlier choice of objects; its value is, the pile's
     objects (`ChosenValue::Objects`). As filed: the plan kept the
     chosen pile as objects under `ChosenPile`, a role's name, since every
     kind is chosen.
     **Reachability (2026-12-03):** closed — `separate-into-piles`.

449. **"Each card chosen this way" reaches permanents only.** A verb acts
     on what a choose step chose through `EffectRecipient::ChosenThisWay`,
     whose objects are found while each is still the object chosen (CR
     400.7), and the choose steps built pick permanents. Rejoin the Fight
     and Hew the Entwood choose in a graveyard or among revealed cards,
     which no choose step reaches, and `each(…)` walks the battlefield
     only, so the recipient is the word for them.
     **Reachability (2026-12-01):** unreachable — no registered card
     chooses outside the battlefield.
     **Sized:** an authoring word, with a choose step over a graveyard.
     **Slotted:** `information-model`, where the second row's note files a
     choose step outside the battlefield.

### Found by `votes-in-turn-order` (2026-12-03)

450. **Every voter has one vote.** A vote is asked as `Question::Vote`,
     whose `how_many_votes` is 1 at every vote, and a voter picks one option
     (`ask_vote`). A voter's count of votes is a value a permanent gives
     its controller (Brago's Representative's "while voting, you get an
     additional vote", Ballot Broker, The Valeyard), which is
     `player-scoped-values`' effective value query; with several, a voter
     casts them all at their one place in the walk, repeats allowed (CR
     701.38d), asked over the options as one allocation. Ballot Broker's
     is the voter's choice ("you may vote an additional time"), so that
     voter's count is one or two, which one `how_many_votes` number does
     not say. `ask_vote` is the one function that builds the question, and
     it writes the 1 on the line that asks for one pick; a count that
     arrives without that pick becoming the allocation asks for one vote
     of several.
     **Reachability (2026-12-03):** unreachable — no registered card gives
     an additional vote.
     **Sized:** ~70–110 lines with Brago's Representative and
     `ATOM-701.38d-001`'s board (the second row's decision 5, its (b)).
     **Slotted:** `player-scoped-values`.

451. **A vote for a player or a color is refused.** A vote is built for a
     word the card prints and for one object (CR 701.38b), the two its
     first cards print; any other errs as the step resolves, and the
     registry refuses none (authoring checks are item 447's). A player (Círdan the Shipwright, one of two
     printed) and a color (Council Guardian, `ATOM-701.38b-003`) are each
     the vote's question over another option arm.
     **Reachability (2026-12-03):** unreachable — no registered card prints
     either, and the step errs as it resolves.
     **Sized:** ~20–40 lines with a board each: an arm of `cast_vote` per
     kind, as its plain choice is asked.
     **Slotted:** Phase 9, card breadth, with the first such card
     registered.

452. **A walk drawn at random for each player is refused.** — ✅ closed. A
     walk's answers can be drawn from the game's rng for each player
     (`at_random_for_each_player()`), each answer that player's: Whims of
     the Fates draws one of each player's piles by its place among the
     three, the one value a card prints drawn this way and the one on a
     board. A player or objects drawn for each player resolve by the same
     arm, with no card and no board. The registry's refusal is gone. A
     vote drawn at random errs as it resolves (CR 701.38a), as does a
     value no card draws at random (a color, a type, a number, a word, a
     separation). As filed: the registry refused an answer drawn at random
     for each player of a walk.
     **Reachability (2026-12-03):** closed — `separate-into-piles`.

453. **A target as a walk's start is not announced.** `PlayersInTurnOrder::starting_with`
     is a `PlayerRef`, whose `NamedBy` takes any recipient, and the walk of an effect's instances of "target"
     (`Effect::target_instances`) reads a choose step's chooser and not its walk's
     start, so "starting with target opponent, each player votes" is cast
     with no target and errs as it resolves ("names no one player"). Found
     answering the owner's review round 1, which asked whether a vote can
     start from any player. Building it is the instance declared after the
     chooser's and read at the resolution's instance cursor, and one CR
     question: a start whose target has gone illegal. CR 608.2b lets an
     effect "still determine information about illegal targets", so the
     walk may still start from that player's seat, which needs the target as
     announced and not the survivors `ResolutionContext::targets` holds.
     **Reachability (2026-12-03):** unreachable — no printed card names a
     target as a walk's start, and the step errs as it resolves.
     **Sized:** ~30–50 lines with a board, the illegal start settled first.
     **Slotted:** Phase 9, card breadth, with the first card that names one.

### Found by `separate-into-piles` (2026-12-03)

454. **A target inside a filter is not announced.** "Creatures target
     player controls" would be `controlled_by(target_player())`, but the
     walk of an effect's instances of "target" (`Effect::target_instances`)
     reads recipients and choosers, never a filter, so a card writing it
     is cast with no target and errs as it resolves ("names no player").
     Do or Die declares its target on the pile step's chooser and reads it
     back as `that_target(0)`, which a card can do only where a later step
     names "that player". Scryfall finds 108 printed cards naming "target
     player" or "target opponent" inside "[a type] … controls"
     (2026-12-03): "each creature target player controls" (Aggravate),
     "tap all creatures target player controls", "destroy all lands
     target player controls" (Ajani Vengeant), "the number of … target
     opponent controls". Building it is the walk entering a recipient's
     filter, each target in its place among the instances (CR 601.2c);
     item 453 is the same walk's other gap.
     **Reachability (2026-12-03):** unreachable — no registered card names
     a target inside a filter, and the step errs as it resolves.
     **Sized:** ~40–80 lines with a board, a guess.
     **Slotted:** Phase 9, card breadth, with the first such card.

455. **A player's own answer is read by no step acting on that player.**
     The clauses the second row's note filed for step 7 (its "Filed at the
     close-out"): a player's own answer read by a step acting on that
     player (Grave Sifter, Selective Obliteration, Order of Succession's
     "the creature they chose"); each answer with its player, one at a
     time (Expropriate, Elrond, Master of Ceremonies, Seize the Spotlight,
     Mob Verdict, Círdan the Shipwright); a friend's or foe's own action
     (Pir's Whim, Regna's Sanction, Virtus's Maneuver, Khorvath's Fury,
     Zndrsplt's Judgment); "odd or even" read against a mana value
     (Extinction Event, Mutinous Massacre, Thanos, Zimone's Hypothesis);
     and Wheel of Misfortune's "each player who didn't choose the lowest
     number", a group's complement and the lowest number's filter. And
     `PlayerRef::NamedBy`'s fold: Mana Leak's "its controller" is
     `ControllerOf` and ward's "that player" the triggering player, and
     Do or Die's `controlled_by(that_target(0))` is a third use the fold
     keeps.
     **Reachability (2026-12-03):** unreachable — no registered card reads
     one.
     **Sized:** not sized; each clause with its first card, in the row's
     census.
     **Slotted:** `resolution-recipients-and-amounts`.

456. **A pile of cards from a library or exile, and a face-down pile, are
     not written.** A separation is built over permanents. Fact or Fiction
     and 18 other pile cards separate cards revealed from a library or
     exiled, which waits for "the top N cards" as a set beside Selvala's
     Stampede's reveal; and nine of them put a pile face down, one a
     player has not seen (the second row's decision 9).
     **Reachability (2026-12-03):** unreachable — no registered card
     separates off the battlefield.
     **Sized:** not sized; the set of revealed cards is the information
     model's, and the separation's filter takes it once it exists.
     **Slotted:** `information-model`.

457. **A pile read by an attack or block restriction is not written.**
     Fight or Flight and Stand or Fall let only the creatures in the
     chosen pile attack or block that turn; Raging River labels its piles
     "left" and "right" and restricts blocks by a label chosen for each
     attacker; Camouflage's piles are assigned to attackers at random and
     block them. Each reads a pile after the resolution that chose it, so
     each needs item 428's kept value first. The roadmap's tail lists
     Camouflage and Raging River under "dexterity and physical
     arrangement"; their piles are CR 700.3's, which that listing should
     be re-read against when this is taken.
     **Reachability (2026-12-03):** unreachable — no registered card reads
     a pile past its resolution.
     **Sized:** not sized; each with `combat-restrictions`' shapes, after
     item 428.
     **Slotted:** `combat-restrictions`.

### Found by the test helpers' pre-review (2026-12-06)

458. **A spell with no mana cost is cast as if it cost nothing.** CR 118.6
     and 202.1b make no mana cost an unpayable cost: casting the spell is
     legal, paying for it is not, unless an alternative cost applies (CR
     118.6a). The affordability check returns `Ok` when `mana_cost` is
     `None` (`oracle/mana_helpers.rs`), and the cast reads `None` as zero
     (`engine/put_on_stack.rs`), so a cost-less fixture is cast for free.
     Found when rc4's walker tests moved to `vanilla_planeswalker`, which
     had no cost; it now costs {0}, as its doc said. A probe refusing every
     cost-less cast at both reads found 9 more tests, in four files, casting
     four fixtures with no cost; those four now cost {0} too, and under the
     probe the whole suite passes, so no test leans on the gap (2026-12-06).
     **Reachability (2026-12-06):** unreachable — no registered nonland
     card lacks a mana cost; only fixtures do.
     **Sized:** about 50 lines: the two reads, with CR 118.6a's exception
     for a chosen alternative cost; a `CannotCast` reason and the two places
     that word it, one of them the why panel's line; and a test.
     **Slotted:** `remaining-costs`, the nearest home; the owner may move it.

### Found by the name sweep's read of `decision/` (2026-12-13)

459. **A mana ability's X, modes or optional additional cost has no
     question to be asked through.** CR 605.3 activates a mana ability by
     CR 602.2's steps, 601.2b's announcements among them, and CR 605.3b
     keeps it off the stack. `engine/mana.rs` asks none of `ChooseXValue`,
     `ChooseModes` and `ChooseAdditionalCosts`: Kyren Toy's "{T}, Remove X
     charge counters from this artifact" has an X nothing announces. Each
     names one object as `source`, the spell's or ability's object on the
     stack at every site today; a mana ability's question names a permanent
     and has to say which of that permanent's abilities, which one object
     id does not. `ChooseTargets` and `ChooseAlternativeCost` have no such
     case (CR 605.1a, 118.9), and name theirs `for_stack_object`. For
     today's sites a run showed it (2026-12-13): with a
     check in the five ask functions that the object is on the stack, the
     suite and 100 games on each `fuzz_games` pool asked nothing off it,
     and the 8 tests that failed each hand an ask function a card still in
     hand.
     **Reachability (2026-12-13):** unreachable — no ability's X is asked
     at all, and no registered mana ability is modal.
     **Sized:** not sized; with an ability's X.
     **Slotted:** `hybrid-and-phyrexian-payment`.

460. **The question that asks a payment as a permanent enters does not say
     what a no changes.** `Question::PayCostAsObjectEnters` carries the
     cost, and a shockland's "If you don't, it enters tapped" is on the card
     alone. The owner's ruling (2026-12-13, #346): the question gains
     `if_not_paid: Vec<EntersWith>`, what a no has the permanent enter with,
     in the change that registers the first card with such a payment and
     not before. Counters a player is asked about after the no are not in
     the list, since the no does not settle them, and a type the permanent
     would enter as has no case of `EntersWith` to be said with. Built
     outside the tree and run that day: the list is the effect's template
     evaluated without its cost, in `pays_as_object_enters`' caller, and
     `words::display::question` adds "If you don't, it enters tapped." 46
     printed cards end that way, 26 of them paying life (Scryfall,
     2026-12-13). "If you do, it enters with" is another direction, shaped
     with its own cards: of the four printed, two have a result that
     depends on what was paid (Devouring Hellion, The Mimeoplasm), which a
     list fixed before the answer cannot say.
     **Reachability (2026-12-13):** unreachable — no registered card has an
     entry choice with a cost.
     **Sized:** ~50 lines, and three test lines that build the question.
     **Slotted:** `remaining-costs`, with the entry choice's other costs.
