# Fuzz record — the pooled fixture tables, phase by phase

Every `**Re-recorded …**` block the project has written, moved out of
`engineering-practices.md#cards-and-pools` on 2026-09-13. That section had grown to about 2,000 lines
and roughly 1,400 of them were record; the rules the section exists for were the
shorter half of it. The rules stayed there; the numbers came here.

**This is a record, not a plan.** Nothing here schedules work, owns a decision or
grants authority to anything. Each block is what one PR measured, written after
that PR's A/B — evidence about a tree that existed on a date, never a target, a
budget, or a claim about the tree you have now. The rules that govern the
measuring stay in `engineering-practices.md#cards-and-pools`: which pool answers which
question, what a row may hold and what it may not (`ms/game` may not, and why),
and how to read the five bold counter rows. Read those there; read this for what
the numbers were.

**Newest first, and a phase appends at the top.** The run this file was cut from
had stopped being ordered — later phases were appended *below* LI-3 while the
LI/LH tail kept its original newest-first order — so it was re-sorted on the
move, same-date ties in merge order. **A phase that moves a pool re-records both
the `performance` and the `stress` table and adds its block here**; that rule is
`engineering-practices.md#cards-and-pools`'s and stays there, restated here only so the next
person appending knows where the numbers go.

**Three runs were reunited with the entries that own them**, because sorting by
date is only meaningful once each entry is whole. They had drifted into the
middle of RE-7's block: LI-3's three-arm A/B (what LI-3's summary calls "the
three-arm table below", 900 lines further down and inside another entry); the
CR 704.5p fix's fixture re-record, including a table row orphaned from its own
header; and a run of instrument doctrine from the RD-3 review, which is a rule
rather than a measurement and went back to `engineering-practices.md#cards-and-pools`. No
sentence in any of them was changed.

**What the move preserved.** Every `**Re-recorded …**` heading is byte-identical
— architecture docs and `plans/archive/` cite them verbatim and grep for them —
and so is `### 3.1a`, which keeps its old section number for the same reason:
two live docs name it by that number, and breaking them to tidy a label is not
worth it.

## The latest floor readings

The latest reading of each of `engineering-practices.md#the-floors`'s floors,
replaced in place when it is taken again. `check_state_of_play.py` joins these
with the limits on that page and draws both on the board, with each floor's
room; the two tables must name the same floors.

<!-- floor readings: begin -->
| Floor | Reading | Read on | Where |
|---|---|---|---|
| 1. Decisions per loaded physical core-second | 12465 | 2026-11-06 | `board-scale`'s tree, `fuzz_games --census --threads 16` at Commander scale on `performance`, 1,000 games of 574 decisions at the agent: decisions ÷ the wall ÷ 8 physical cores, the median of five runs reading 12,128–12,596 on a rested machine. A coarse check of adequacy, its limit's assumptions spanning 2,800–16,100 (`engineering-practices.md#the-floors`) |
| 2. Allocations per clone | 39 | 2026-10-29 | the same tree: `clone_bound_test` in release at 192 checkpoints and all 10,675 decisions over 24 Commander games, the worst `stress` 777's mana window at turn 41; `clone_fixture_test`'s boards at most 14, the token board at most 33 |
| 2. Microseconds per clone | 5.6 | 2026-10-29 | the median of five means of 2,000 clone-and-drops, the worst of three runs: `clone_fixture_test`'s 8,000 stacked triggers (4.4–5.6). The 192 checkpoints read at most 1.83, the 20 decisions heaviest by bytes 1.97 (`clone-architecture.md` decision 6(d)), the token board 2.00. Read by a probe under the System allocator; the clone tests' ignored tests read the same within that spread |
| 3. Kilobytes per clone | 8.7 | 2026-10-29 | the same readings, the worst `clone_fixture_test`'s 8,000 stacked triggers; at most 6.6 at a decision and 6.1 on the token board |
<!-- floor readings: end -->

### The ladder

The ratchet's fixed boards, which no limit reads. Microseconds a step on one
thread, `fuzz_games --ladder --threads 1`, the median of three runs on
`board-scale`'s tree (2026-11-06). `ns/permanent` is
about flat to 1,600 permanents and about triples by 51,200, which is the board
leaving the cache: instructions over the same rungs read ×4, as the growth gate
shows. A token row is every seat's creation in one event each, and a wipe the
whole board's, so each is the cost of the rung.

| Permanents | Bare creatures | An anthem | Counters | Death triggers | A wipe | Tokens in one event | Tokens, a replacement | Tokens, a "can't" | Tokens, as copies |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 100 | 37.5 | 42.1 | 39.9 | 71.0 | 140 | 270 | 1,040 | 330 | 480 |
| 200 | 71.0 | 86.1 | 79.7 | 130 | 270 | 510 | 1,940 | 610 | 970 |
| 400 | 140 | 170 | 160 | 250 | 550 | 990 | 3,820 | 1,170 | 1,940 |
| 800 | 280 | 330 | 330 | 490 | 1,110 | 1,970 | 7,690 | 2,290 | 3,670 |
| 1,600 | 560 | 680 | 680 | 1,000 | 2,780 | 4,090 | 16,000 | 4,730 | 7,980 |
| 3,200 | 1,730 | 2,160 | 2,290 | 3,240 | 6,700 | 10,400 | 39,000 | 12,400 | 17,800 |
| 6,400 | 5,170 | 5,770 | 6,060 | 8,780 | 15,800 | 24,600 | 95,300 | 32,000 | 39,300 |
| 12,800 | 11,600 | 14,000 | 15,900 | 21,900 | 35,400 | 62,500 | 210,000 | 78,000 | 78,100 |
| 25,600 | 25,600 | 32,000 | 36,400 | 49,200 | 78,700 | 140,000 | 450,000 | 180,000 | 160,000 |
| 51,200 | 55,100 | 69,600 | 81,600 | 110,000 | 180,000 | 300,000 | 1,000,000 | 390,000 | 360,000 |

**What each shape should cost, and why it is here.** A shape earns a row when it
reads a path no other row reads and its cost could outgrow the board. The class
comes first, from what the CR requires; the growth gate
(`engineering-practices.md#the-growth-gate`) holds the reading to it. P is the
permanents on the board, N the tokens or departures in the event.

| Shape | Should cost | Why, and the path it reads |
|---|---|---|
| Bare creatures | P a step | the state-based check and the action list read the board, and a change costs a pass |
| An anthem | P a step, for each row | a row touches each member it reaches |
| Counters | P a step | a counter is an application on one permanent, reading nothing |
| Death triggers | P a decision | the dispatch, the stack, then the check and the lists at each resolution |
| A wipe | N | a batch of departures, each its own work |
| Tokens in one event | N | a batch of arrivals, equal tokens asking once |
| Tokens, a replacement | N | each entry rewritten, and read once a run and proposal |
| Tokens, a "can't" | N | an event asks the sources, not the board |
| Tokens, as copies | N | each a copy, named by what it entered as |

Off the ladder: N triggers resolving are N × P, N resolutions each paying a check
and action lists, five times over today (`codebase-state.md` item 386), and
applying N copies of Essence of the Wild to one entry should be N applications,
where each re-gathers N sources (item 382). A survey of 19 boards on 2026-11-05 found
the rest linear, or quadratic and filed (items 382 to 386).

**The growth gate's reading**, instructions in `ladder_step` at 6,400 permanents
over 1,600, where linear reads ×4 and the limit is ×4.35: counters ×3.94, tokens
under a replacement ×3.96, a wipe ×3.97, an anthem, death triggers and tokens under
a "can't" ×3.98, bare creatures and tokens in one event ×3.99, and tokens as copies
×4.01.

**Why ×4.35.** A cost of `a·n + b·n²` whose quadratic part is the share q of the
lower rung reads 4 + 12q, and its quadratic part passes its linear part at
n = 1,600 × (1 − q) ÷ q. The question the limit answers is how much quadratic cost
the gate lets through, and the board that sets it is the ladder's top, 51,200: the
largest board it reads, past any a real table makes. Keeping the quadratic part under the linear
part all the way there needs q ≤ 1/33, or ×4.36, so ×4.35, where it crosses near
53,300.

| Limit | Quadratic share at 1,600 | Quadratic passes linear at |
|---:|---:|---:|
| ×5 | 8.3% | 17,600 |
| ×4.5 | 4.2% | 36,800 |
| **×4.35** | **2.9%** | **53,300** |
| ×4.1 | 0.8% | 190,400 |

Below the limit, a shape reads ×4.1 only for a term that is no trouble on any board
the ladder holds, and the healthy shapes sit 0.34 under, where repeated reads differ
by 0.01%. Above it, ×5 would admit a term that is the larger cost by 17,600 permanents.
An `n log n` shape reads 4 + 0.75s for a sort of share s, so ×4.35 admits a shape
under about half sort, and refuses a pure sort at ×4.75: none reads one today.

**It was calibrated against every bug it should catch**, each put back in a copy of
the crate on 2026-11-06: `next_ready`'s table, counters ×14.83; the "can't" sweep
×12.72; subject groups searched, a wipe ×10.38; captures searched, a wipe ×8.29;
token definitions searched, copies ×6.04; the reached list searched, an anthem ×5.89;
a token shifting the graveyard, a wipe ×4.82.
The look-ahead unshared, indestructible asked of every event and copy names walking
the board cannot finish a read at all, so each is refused.

**Real decisions, by the rows their seat sees**, a diagnostic, and what a ladder
step leaves out. `fuzz_games --census` at Commander scale on `performance`, 1,000
games. A row is a permanent, a card in another public zone, a card in the deciding
seat's hand or a player. Loaded is the band's 16-thread rate over 8 physical cores.

| Band, rows | Decisions a game | µs a decision, one thread | Loaded |
|---:|---:|---:|---:|
| 32 | 117.5 | 38.9 | 25,280 |
| 64 | 228.4 | 65.7 | 15,102 |
| 96 | 164.7 | 90.2 | 11,065 |
| 128 | 42.1 | 119.3 | 8,400 |
| 160 | 10.4 | 166.8 | 5,810 |
| 192 | 2.9 | 282.4 | 3,429 |

Band 128 is about 60–79 permanents, since graveyards and hands count too. A real
decision is about 2 µs a permanent where a ladder step is 0.4 to 0.7: a game's
decision also pays the priority passes, the steps and the casting between
prompts, and a ladder board holds no hand and no mana.

Each ladder step moves the layer epoch, so it pays a pass over the board. The
throwaway probe of `codebase-state.md` item 377 read a tap, which moves none:
rebuilt on this tree it reads 7.5, 103, 451 and 9,312 µs at 100, 1,600, 6,400
and 51,200 permanents, beside the item's 8, 107, 592 and 11,900.

### The floors' standing history

Each floor's readings since it was adopted (2026-09-25), oldest first, with
what moved it; a new reading is added to its row.

| Floor | Standing |
|---|---|
| 1. ≥ 10,000 decisions per loaded physical core-second, Commander scale | Holds: 15,600 on one thread, an upper bound, since `ui::ask`'s count includes the window prompts `ManaWindowStop` answers. Expected to bind with the triggers phase, not with a middleware. **Holds on a board with a row reaching the hidden zones since LL** (2026-09-25): 14,290–15,756 / 18,092–18,922 (`performance` / `stress`) on one thread with the card out on an idle machine, from 4,600–6,800; 11,907–15,435 in the close-out's sitting, which ran straight after four minutes of builds (`codebase-state.md` item 181, closed; `fuzz-record.md`, LL's block). **Read at item 6's close by the census** (2026-10-29): 11,900 loaded and 14,070 on one thread, counting only what reaches the agent; by `ui::ask`'s count 15,450 on one thread against #225's tree's 17,100 in the same sitting, 7 points of it item 352's regrowth. **Fails on the token board from 50 tokens a seat**: 5,700 loaded at 50 and 2,000 at 100 (`codebase-state.md` item 354). **Re-read after items 352 and 356** (2026-10-30, an idle machine): 15,180 loaded and 18,320 on one thread by CPU, against #299's merge's 13,330 in the same sitting; the token board at 50 a seat 7,840, from 7,030, still failing. **Moved by the bot, not the engine** (#310, 2026-11-05): 11,970 against main's 14,428, instructions per decision unmoved at two seats where the games match. Four-seat games are longer, since the agent's attack count now reads the creatures and not the pairs. **A coarse check from here** (`board-scale`, 2026-11-06), since a counting change, a dropped prompt and #310's bound had each moved it with the engine unchanged: 12,465, with regressions now the budget's and the growth gate's. Read on 128-row decisions it is 8,400, which is no failure of the limit: scaling the limit by rows rests on an assumption nothing measures |
| 2. Full-state clone ≤ 10 µs | **Holds** (item 180's fix, 2026-09-25): ≤ 40 allocations over the clone test's 24 games, ≤ 39 since item 183's half fix, `stress` seeds and the budget's own board, worst at `performance` 12358's turn 50. `performance` 12350 read 68 at turn 100 while every fork copied the registry rows' payloads, and reads 34 with them shared (`codebase-state.md` item 180). Time, from the bounded-state PR on the `stress` seeds: ≤ 8.5 µs over three sittings of five Commander games, against up to 1,479 allocations and 136 µs with the log. Since LL a row reaching the hidden zones reads 7.7–9.3 µs at its worst, against 7.1–7.3 without one (item 181, closed). A clone that rebuilds a spiked map (item 183) reads 7.8 µs at its worst on an idle machine, 6.8 before it. A clone taken during a deep stack is back-stopped before Phase 8 (item 183, `roadmap-v2.md` B10). **Read mid-turn at B10's design** (2026-10-21, `clone-architecture.md` §2): 78 allocations at a 22-trigger ordering, 3 of the clone test's 10,253 decisions over 64, none read by the test; 32,014 allocations and 8.2 ms on an 8,000-trigger wipe. **Shared since CL-1** (2026-10-21): at most 37 allocations over those 10,253 decisions and 34 between turns, 14 on the 8,000-trigger stack. **Read at item 6's close** (2026-10-29), every decision by the engine's predicates: at most 39 allocations over 10,675 decisions and 36 between turns; 1.70–1.83 µs at the worst checkpoint, 1.87–1.97 at the 20 heaviest decisions, 4.4–5.6 on the 8,000-trigger stack; the token board at most 33 and 2.0 µs |
| 3. ≤ 128 KB per state | **Holds** (the same PR): ≤ 107.1 KB at the end of a 168-turn game, the history bounded by the table; ≤ 112.4 KB with a row reaching the hidden zones (item 181). Breached on one fixture board by item 182, `stress` 12351 under Teferi's clause at 150.4 KB after a stack 29 deep, since a clone copied the maps' high-water capacity. **Holds again since that half of item 183 was fixed** (2026-09-26): ≤ 90.7 KB over the clone test's 210 readings, that game at 73.2. A clone during a deep stack is B10's: 10 MB on an 8,000-trigger wipe, 125 KB at 200 permanents, and 101 KB with no objects left after 2,000 tokens came and went, the layer memo's frames (`clone-architecture.md` §2.4, §2.5). **Since CL-1** (2026-10-21): at most 6.7 KB at every decision and 6.0 between turns, 8.7 KB on the 8,000-trigger stack, 1.5 KB after 4,000 tokens came and went, the memo bounded by the store. **Read at item 6's close** (2026-10-29): at most 6.6 KB at a decision and 6.2 between turns, 8.7 on the 8,000-trigger stack, 2.6 after the 4,000 tokens, 6.1 on the token board at up to 400 Goblins |

## How to read the cost rows

A block's behavioral rows say what the engine **did**; its five bold rows say
what it **spent doing it** (`state/diagnostics.rs`). They are fixtures by the
same argument, a pure function of the seed and the pool, verified identical
across three runs and across `--threads 1` and `--threads 8`, so a change to
one means the engine's cost model moved
(`engineering-practices.md#the-cost-rows`).

- **Layer walks** is the headline. Almost every cost question in this engine
  reduces to how many full CR 613 walks a game does. Since the epoch memo
  (item 7a, 2026-09-03) it is the *miss* count: a walk is paid once per object
  per epoch rather than once per question.
- **Memo hits** is the rest of the questions. Walks plus hits is what the
  oracle was asked, and it did not move when the memo landed. A hit share that
  falls means some writer started bumping the epoch more often; one that rises
  means the games got more repetitive, not the engine cheaper.
- **Frames/walk** is what CR 613.7a's existence re-check costs — a walk needing
  no sub-frame is 1.00, and `layers-architecture.md` §5.2's descending ceiling is
  what bounds this number instead of letting it iterate.
- **Dependency checks** is the CR 613.8 loop's slow path (LI-2): the
  hypotheticals a game ran, each a frame clone per member reached. Zero
  means the static channel check settled every pair in every layer; with
  Urborg pooled it reads ~23 per game, nearly all Blood Moon beside Urborg
  and Humility beside a creature static.
- **Replacement gathers** and **restriction queries** are the two sweeps that
  *multiply* into layer walks: one gather can be one walk per permanent. Reading
  them beside the walk count is how you tell "a sweep got greedy" from "the game
  got longer".

## The records, newest first

**The toolchain moves from 1.100.0 to 1.100.1, 2026-12-04** (`process/ci-review-at-340`, at the CI
review after #339's merge). Rust 1.100.1 (2026-11-27) carries one library fix, a regression in
which some types were not seen to implement `Iterator`. No arm ran: the PR changes no engine code,
and `close_out.py` builds every arm of a sitting with the one installed toolchain, so a sitting
compares like with like. **A count read before this date and one read after it compare two
compilers**, as the floors' latest readings above and any callgrind total quoted across PRs do; a
total that moves across the line with no code change is the compiler's. Every
target builds with zero warnings on 1.100.1, clippy finds no new site in either crate, and the
engine's 3,259 tests, the dev GUI's and the five release-only gates pass.

**Re-recorded 2026-12-03 for `separate-into-piles`, a separation and a chosen pile**
(`choices/separate-into-piles`, PR #338, the third of `values-chosen-at-resolution`'s PRs: the
two pile questions, a walk drawn at random for each player, and a filter naming a resolution's
player). Make an Example joins the registry and the performance pool (131 → 132), and Do or Die
and Whims of the Fates the registry, so both §3 columns are new baselines. One `close_out.py`
sitting against **main** `ee3b0d3f` (#337's merge): **engine** `f4f1ad75`, the last code commit
before the cards are registered, and **shipped** `6bda5d07`.

Whims of the Fates' stress distortion was read before it was kept out of the pool, 200 games on
stress at seed 12345 with a copy in every deck: turns 27.0 → 27.5 at two seats and 68.6 → 73.9
at four, errors and panics 0. It sacrifices about a third of every player's permanents alike, so
games run longer, not shorter; it stays out with Do or Die, whose target may be its caster. The
performance seeds of `priority_fork_test` and the sweep still fork; none was re-picked.

**Predictions**, in the handoff's "The third PR as built" before any arm ran: engine vs `main`
`IDENTICAL` on both pools at both seats, instructions within ±1%; shipped performance at the
rows read on the shipped tree (two seats 30.6 turns, 22.9 spells, 7.7 died; four seats 71.6,
53.5, 22.2), stress turns within two of `main`'s at two seats and five at four; errors, panics
and turn-limit games 0; each of the three cast in more than 40% of stress games with a copy
required.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 178,108 / 190,925 | 446,780 / 473,614 |
| gameplay rows, shipped vs `main`, performance / stress | differ (predicted) / differ (predicted) | differ (predicted) / differ (predicted) |
| audit, shipped, dispatches agreed, performance / stress | 191,135 / 177,412 | 455,513 / 474,957 |
| avg turns, `main` → shipped, performance / stress | 28.6 → 30.6 / 28.0 → 27.0 | 70.1 → 71.6 / 67.1 → 68.6 |
| `Memo hits`, `main` → shipped, performance / stress | 50,897 → 56,474 / 62,021 → 52,023 | 245,172 → 251,853 / 262,375 → 247,764 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.5742 M → 0.5741 M, **−0.01%** |
| growth, 1,600 to 6,400 permanents, the nine shapes, linear reads ×4 | | ×3.94 to ×4.02 |

**Every prediction held.** Performance landed on the rows read before the arms to the tenth at
both seats (spells 21.7 → 22.9 and 52.5 → 53.5, died 6.9 → 7.7 and 21.8 → 22.2); stress turns
moved 1.0 and 1.5. The functions past half a point are `EffectiveCharacteristics`' drop and
`ChosenTargets::push` inlined in one arm and not the other. Errors, panics and turn-limit games
0 on every arm, no audit disagreement.

Reachability, shipped, 200 games on stress, each required once a deck. Two seats: Do or Die cast
156 and resolved 154 in 58% of games (1.15 copies a deck), Make an Example 136 (136) in 52%,
Whims of the Fates 113 (110) in 44%. Four seats: 125 (122) in 54% at 2.27 copies, 107 (107) in
49%, 108 (107) in 48%. The copy check names nothing new. 201 s.

§3's rows, shipped, 50 games at seed 12345, performance / stress: turns 32.9 / 26.7, spells cast
24.9 / 20.8, creatures died 8.4 / 5.5, layer walks 372 / 372, memo hits 63,653 / 52,457,
replacement gathers 1,165 / 954, restriction queries 1,181 / 966, decisions 221 / 225.

**Rerun after the pre-review (2026-12-03)**, against **shipped** `6bda5d07`: **reviewed**
`bba2fdab`, a chosen pile kept as `ChosenValue::Objects`, "the other pile", Partition Reliquary
and Bend the Other Pile on the castable list, a pile step erring where it cannot tell which
separation, a separation into fewer than two piles erring, a later pile's question listing the
piles made, two renames and the docs. Predicted in the commit before the arms ran: every row
`IDENTICAL` on both pools at both seats, each audit count shipped's, instructions within ±1%.
Every gameplay row **IDENTICAL**; audit agreed (191,135 / 177,412 at two seats, 455,513 /
474,957 at four); instructions a decision 0.5864 M → 0.5828 M, **−0.61%**, held,
`get_effective_abilities` against `ManaAbilityWindowOffer::read` the pair inlined in one arm and
not the other, as at #337. Growth ×3.94 to ×4.02; the copy check names nothing. 192 s.

The checked fixtures sitting, CI's 50 games at seed 12345 under `release-checked`, which deals
the two new fixtures: errors and panics 0, 25.7 turns a game. With both required in every deck:
Partition Reliquary cast 36 and resolved 36 in 26 of 50 games, Bend the Other Pile 53 and 53 in
37; errors and panics 0.

**Rerun after review round 1 (2026-12-03)**, against **handed over** `5b6ccb64`: **round1**
`a87b5bcc`, the objects a vote or a separation is among read as existences from the start, the
pile ask's dedup as one filter, four renames and docs. Predicted in the commit before the arms
ran: every row `IDENTICAL` on both pools at both seats, each audit count handed over's,
instructions within ±1%. Every gameplay row **IDENTICAL**; audit agreed (191,135 / 177,412 at two
seats, 455,513 / 474,957 at four); instructions a decision 0.5828 M → 0.5828 M, **−0.00%**, held.
Growth ×3.94 to ×4.02; the copy check names nothing. 203 s.

**Second rerun in review round 1 (2026-12-03)**, against **round1** `3d98c089`: **piles**
`e4c48541`, the pile step choosing `how_many` piles a pile at a time, and the fixture Two Piles
Fall on the castable list. Predicted in the commit before the arms ran: every row `IDENTICAL` on
both pools at both seats, each audit count round1's, instructions within ±1%, the fixtures
sitting clean. Every gameplay row **IDENTICAL**; audit agreed (191,135 / 177,412 at two seats,
455,513 / 474,957 at four); instructions a decision 0.5829 M → 0.5829 M, **+0.01%**, held. Growth
×3.94 to ×4.02. The copy check names one composition, `id` + `ids()` across `ask_choose_piles`,
the replacement gather and a `why` reader: the closure naming a pile's ids, a coincidence of
names, not a copy. 171 s. The checked fixtures sitting under `release-checked`: errors and panics
0, 26.8 turns a game. With Two Piles Fall required in every deck: cast 26 and resolved 26 in 23 of
50 games; errors and panics 0.

**Re-recorded 2026-12-03 for `votes-in-turn-order`, the vote, from a named player**
(`choices/votes-in-turn-order`, PR #337, the second of `secret-choices-and-votes`' two: a walk
from a named player, one player answering for each, `choosing_for`, the vote and its readers).
Council's Judgment joins the registry and the performance pool (130 → 131), and Plea for Power,
Lieutenants of the Guard, Truth or Consequences and Druid of Purification the registry, so both
§3 columns are new baselines. One `close_out.py` sitting against **main** `e783c3c9` (#336's
merge): **engine** `bffaa202`, the last code commit before the cards, and **shipped** `6d3763ff`.

Council's Judgment's effect was read before it was pooled, 200 games a sitting on performance,
the tree with it registered against the same tree with it pooled: turns 30.1 → 28.6 and 28.1 →
27.7 at two seats (seeds 12345 and 777), 70.5 → 70.1 and 67.3 → 67.9 at four; creatures died 7.6
→ 6.9 and 22.4 → 21.8 at seed 12345; errors and panics 0. Pooling stopped `priority_fork_test`'s
return seed, and no performance seed of the sweep's 64 forks with a return waiting; seeds 65–512
found 13, and 115 replaced 18.

**Predictions**, in the handoff's "The second PR as built" before any arm ran: engine vs `main`
`IDENTICAL` on both pools at both seats, instructions within ±0.3%; shipped moving performance by
exactly the pooling read (two seats 30.1 → 28.6 turns, 22.5 → 21.7 spells, 7.6 → 6.9 died; four
seats 70.5 → 70.1, 53.0 → 52.5, 22.4 → 21.8) and stress where the five are dealt, its turns
within two of `main`'s; errors, panics and turn-limit games 0; each of the five cast in more than
40% of games with a copy required.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 188,886 / 185,822 | 453,009 / 502,473 |
| gameplay rows, shipped vs `main`, performance / stress | differ (predicted) / differ (predicted) | differ (predicted) / differ (predicted) |
| audit, shipped, dispatches agreed, performance / stress | 178,108 / 190,925 | 446,780 / 473,614 |
| avg turns, `main` → shipped, performance / stress | 30.1 → 28.6 / 27.3 → 28.0 | 70.5 → 70.1 / 70.0 → 67.1 |
| `Memo hits`, `main` → shipped, performance / stress | 56,495 → 50,897 / 59,582 → 62,021 | 248,601 → 245,172 / 288,531 → 262,375 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.5936 M → 0.5895 M, **−0.69%** |
| growth, 1,600 to 6,400 permanents, the nine shapes, linear reads ×4 | | ×3.94 to ×4.02 |

**Two predictions missed.** At four seats stress turns fell 70.0 → 67.1, 2.9 where within two was
predicted (spells cast 55.5 → 53.4, creatures died 17.0 → 16.7). Five cards registered deal
every stress game anew, so the prediction's two turns was a guess with no read behind it; the
move was not read game by game. And instructions fell 0.69% where ±0.3% was predicted, every function past half
a point inlined in one arm and not the other (`run_pass` against `compute_board_recorded`,
`advance_turn` against `run_turn_steps`, `write_affected`), the two `row_affected` and
`get_effective_abilities` falling with their callers'. The performance prediction held to the
tenth at both seats. Errors and panics 0 on every arm, no game at the turn limit, no audit
disagreement.

Reachability, shipped, 200 games on stress, each required once a deck. Two seats: Council's
Judgment cast 137 and resolved 136 in 52% of games (1.16 copies a deck), Plea for Power 119 (119)
in 48%, Lieutenants of the Guard 109 (109) in 45%, Truth or Consequences 125 (125) in 48%, Druid
of Purification 135 (134) in 50%. Four seats: 94 (94) in 44% at 2.31 copies, 106 (106) in 50%,
105 (103) in 48%, 112 (112) in 52%, 116 (115) in 54%.

The copy check names `words::display::question` against `words::why::ranges_over`, which share
their inputs (`GameState`, `DecisionKind`, the player asked): kept, as each is an exhaustive match
over the question kinds answering its own question, the question's words and what it ranges over
with its rule. 242 s.

§3's rows, shipped, 50 games at seed 12345, performance / stress: turns 28.6 / 26.6, spells cast
21.7 / 19.8, creatures died 6.7 / 5.4, layer walks 330 / 376, memo hits 50,460 / 57,632,
replacement gathers 983 / 942, restriction queries 996 / 953, decisions 187 / 245.

**Rerun after the pre-review (2026-12-03)**, against **shipped** `6d3763ff`: **reviewed**
`c4bd4e35`, eleven commits of renames, boards, polish, the registry's two refusals taken out,
Foes Lose Two on the castable list and the most-chosen tally leaving out a player who chose
nothing, none changing what a pooled card does. Predicted in the commit before the arms ran:
every row `IDENTICAL` on both pools at both seats, each audit count shipped's, instructions
within ±0.3%. Every gameplay row **IDENTICAL**; audit agreed (178,108 / 190,925 at two seats,
446,780 / 473,614 at four); instructions a decision 0.5747 M → 0.5711 M, **−0.62%**, missed:
`get_effective_abilities`' inclusive cost moved under `ManaAbilityWindowOffer::read`, which is
in one arm only, beside `controls`, `EffectGroup`'s hash and `EffectiveCharacteristics`' drop,
each in one arm only, with the games and their work counts identical. Both of this PR's sittings
moved 0.6–0.7% on inlining after a change to `resolve.rs`, where #336's two reruns, boards and
renames, moved under 0.1%. Growth ×3.94 to ×4.02; the copy check names nothing new. 162 s.

The checked fixtures sitting, CI's 50 games at seed 12345 under `release-checked`, which deals
Foes Lose Two: errors and panics 0, 26.2 turns a game; with it required in every deck, cast 37
and resolved 37 in 28 of 50 games. The nightly's 100 games on fixtures with `--audit`: errors
and panics 0, 95,064 dispatches answered twice, no disagreement.

**Rerun after review rounds 1 and 2 (2026-12-03)**, against **reviewed** `c4bd4e35`: **round 2**
`63f95570`, round 1's renames and tests, then round 2's one tally of votes (`state::tally`), a vote
excluding previous choices and the `PlayersInTurnOrder` rename. Predicted in the commit before the
arms ran: every row `IDENTICAL` on both pools at both seats, each audit count reviewed's,
instructions within ±1%, the bar widened since both earlier sittings moved 0.6–0.7% on inlining
after a change to `resolve.rs`. Every gameplay row **IDENTICAL**; audit agreed (178,108 / 190,925
at two seats, 446,780 / 473,614 at four); instructions a decision 0.5707 M → 0.5714 M, **+0.13%**,
held, the functions that moved being `EffectiveCharacteristics`' drop and `CardRegistry::create`
inlined in one arm and not the other. Growth ×3.94 to ×4.02; the copy check names nothing new.
The checked fixtures sitting: errors and panics 0, 26.2 turns a game. 242 s.

**Rerun after review round 3 (2026-12-03)**, against **round2** `63f95570`: **round3** `8c62bfbf`,
the vote words taking players in turn order, "gets more votes" reading the tally's
`chosen_more_than_any_other`, the tally's error text and the `ReplacedEventsPlayer` rename.
Predicted in the commit before the arms ran: every row `IDENTICAL` on both pools at both seats,
each audit count round 2's, instructions within ±1%. Every gameplay row **IDENTICAL**; audit
agreed (178,108 / 190,925 at two seats, 446,780 / 473,614 at four); instructions a decision
0.5717 M → 0.5743 M, **+0.45%**, held, `get_effective_abilities` against
`ManaAbilityWindowOffer::read` again the pair inlined in one arm and not the other. Growth ×3.94
to ×4.02; the copy check names nothing new. The checked fixtures sitting: errors and panics 0,
26.2 turns a game. 175 s. A first sitting with "round 2" as a label lost its callgrind reading
when WSL's shell split the label; `close_out.py` now refuses one.

**Re-recorded 2026-12-01 for `secret-choices-and-words`, a second choice of one kind, a secret
choice, and a word** (`choices/secret-choices-and-votes`, PR #336, the first of
`secret-choices-and-votes`' two: item 442's kept list, the secret mark and its reveal, the label,
the word and the readers no vote needs). Menacing Ogre joins the registry and not the performance
pool, so the performance column is unmoved and stress is a new baseline. One `close_out.py`
sitting against **main** `59d6b4ad` (#335's merge): **engine** `3a1b9d13`, the last code commit
before the cards, and **shipped** `79a5e9b1`.

**Predictions**, in the design note's "Gates and predictions" before any arm ran: engine vs `main`
`IDENTICAL`, since the kept list keeps the same records for every registered card but Fortunate
Few, whose questions and options are the same, the label changes what a question carries and not
whether it is asked, and no registered card writes the mark, the word or a selection; shipped moves
only where Menacing Ogre is dealt.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 188,886 / 180,622 | 453,009 / 486,050 |
| gameplay rows, shipped vs `main`, performance / stress | **IDENTICAL** / differ (predicted) | **IDENTICAL** / differ (predicted) |
| audit, shipped, dispatches agreed, performance / stress | 188,886 / 178,304 | 453,009 / 499,688 |
| `Memo hits`, `main` → shipped, stress | 54,201 → 54,966 | 274,513 → 287,817 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.5939 M → 0.5935 M, **−0.06%** |
| growth, 1,600 to 6,400 permanents, the nine shapes, linear reads ×4 | | ×3.94 to ×4.02 |

**Both predictions held.** The functions past half a point are `CardRegistry::create` and
`ChosenTargets::push` inlined in one arm and not the other. Errors and panics 0 on every arm, no
game at the turn limit, no audit disagreement.

Reachability, shipped, 200 games on stress, Menacing Ogre required once a deck: two seats, cast 99
and resolved 97 in 43% of games (1.18 copies a deck); four seats, 90 (90) in 42% at 2.35.

The copy check names `reads_entry_state` against `names_a_casting_choice` in `types/effects.rs`,
two exhaustive predicates over `Condition` that each gained the two new leaves; kept, as each
answers its own question. The kept list's four methods share `choice.kind == kind`, which is the
list's key. 250 s.

§3's rows, shipped, 50 games at seed 12345, performance / stress: turns 28.1 / 23.9, spells cast
21.1 / 18.5, creatures died 6.4 / 4.9, layer walks 333 / 328, memo hits 50,631 / 41,951,
replacement gathers 977 / 820, restriction queries 991 / 829, decisions 187 / 185.

Menacing Ogre on stress, read from the event dumps for a game's first loss whose last cause is
its reveal: its trigger ends 6 of 200 natural two-seat games, and with a copy in every deck 34 of
200 at two seats and 59 of 200 at four; the random agent answers an open number from 0 to 20.

**Rerun after the pre-review (2026-12-01)**, against **shipped** `79a5e9b1`: **reviewed**
`1f5c7435`, four commits of boards, polish and an item filed, none changing what a registered
card does. Predicted in the commit before the arms ran: every row `IDENTICAL` on both pools at
both seats, instructions within ±0.1%. Every gameplay row **IDENTICAL**; audit agreed
(188,886 / 178,304 at two seats, 453,009 / 499,688 at four); instructions a decision 0.5938 M
→ 0.5937 M, **−0.02%**; growth ×3.94 to ×4.02; the copy check names nothing. 189 s.

**Rerun after review round 1 (2026-12-02)**, against **shipped** `84914d0a`, the reviewed tip:
**review** `9d0e37a0`, 21 commits of renames, two debug assertions, the kept list's test moved,
two test helpers shared and four boards, none changing what a release build of a registered card
does. Predicted before the arms ran: every row `IDENTICAL` on both pools at both seats. Every
gameplay row **IDENTICAL**; audit agreed (188,886 / 178,304 at two seats, 453,009 / 499,688 at
four); instructions a decision 0.5937 M → 0.5940 M, **+0.06%**, every function past half a point
in one arm only (`advance_turn` against `run_turn_steps`, `ChosenTargets::push`), which is
inlining; growth ×3.94 to ×4.02; Menacing Ogre's reachability as at handover. The copy check
names `choice_dependencies.rs`' `count_reads` and `filter_reads` against `binding_reads.rs`',
the pair #334's record kept, new only because the file was renamed. 188 s.

**Rerun after the owner's answers (2026-12-03)**, against **round1** `8aecfb27`: **answers**
`6899bff2`, a debug assertion, a rename, a handoff, and the random agent's reach past an open
number's least lowered from 20 to 10, read only for a number with no most printed, which Menacing
Ogre and Choice of Damnations ask and no pooled card does. Predicted in the reach's commit before
the arms ran: performance `IDENTICAL` at both seats, stress differs at both, instructions within
±0.1%. All held: performance **IDENTICAL**; stress differs (predicted); audit agreed (188,886 /
185,822 at two seats, 453,009 / 502,473 at four); instructions a decision 0.5938 M → 0.5939 M,
**+0.02%**; growth ×3.94 to ×4.02; errors, panics and turn-limit games 0; the copy check names
nothing. Reachability on stress, Menacing Ogre required: two seats, cast 104 and resolved 102 in
43% at 1.18 copies a deck; four seats, 118 (118) in 54% at 2.35. 225 s.

Menacing Ogre on stress at reach 10, read as above at seed 12345: its trigger ends 1 of 200
natural two-seat games, and with a copy in every deck 11 of 200 at two seats and 19 of 200 at
four; at reach 20 the same read gave 6, 34 and 59, and rerun on round 1's arm, 6 again.

**Re-recorded 2026-11-18 for `several-choosers-at-one-step`, a choice each player makes, and its
answers** (`choices/several-choosers-at-one-step`, PR #334, the second of
`values-chosen-at-resolution`'s three and the first of the three PRs it split into: the walk,
"they", the open number, item 435's read list, the destroy's mark, a pick limited by a total).
Slaughter the Strong joins the registry and the performance pool (129 → 130), and Harsh Mercy,
Fortunate Few and Choice of Damnations the registry, so both §3 columns are new baselines. One
`close_out.py` sitting against **main** `6f1f13f1` (#333's merge): **engine** `3eb44e71`, a
throwaway commit that is the last code commit with the four cards unregistered, and **shipped**
`d5ddbb34`.

**Predictions**, in the PR body before any arm ran:
- engine vs `main`: every gameplay row `IDENTICAL` on both pools at both seats, since one
  chooser's answers are unchanged, no registered card reaches a step whose choice was never made,
  none regenerates, and none asks the total's question;
- engine's instructions a decision up by under 0.5%, each step building its read list;
- shipped: every game moves; on performance creatures died up and turns up by under two at two
  seats; stress moves by less than performance.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| every counter but the timings, engine vs `main`, performance / stress | the same file / the same file | the same file / the same file |
| audit, engine, dispatches agreed, performance / stress | 176,224 / 175,161 | 449,073 / 457,527 |
| gameplay rows, shipped vs `main`, performance / stress | differ (predicted) / differ (predicted) | differ (predicted) / differ (predicted) |
| audit, shipped, dispatches agreed, performance / stress | 188,886 / 180,622 | 453,009 / 486,050 |
| `Memo hits`, `main` → shipped, performance / stress | 49,029 → 56,495 / 53,167 → 54,201 | 243,123 → 248,601 / 260,547 → 274,513 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.5069 M → 0.5064 M, **−0.11%** |
| growth, 1,600 to 6,400 permanents, the nine shapes, linear reads ×4 | | ×3.94 to ×4.02 |

**The engine prediction held**: every counter is `main`'s. **Two of the shipped ones missed.**
Turns at two seats on performance rose 28.0 → 30.1, by 2.1 where under two was predicted, with
spells cast 21.3 → 22.5 and creatures died 7.0 → 7.6. And at four seats stress moved more than
performance: 65.0 → 68.6 turns and 15.5 → 16.6 creatures died on stress, against 69.7 → 70.5 and
22.6 → 22.4 on performance, since stress gained four cards that each remove permanents and
performance one. At two seats stress read 26.6 → 27.2 turns and 5.1 → 5.9 died. The read list
costs nothing a decision can show: the total fell 0.11%, and the functions past half a point are
`random_deck` and `CardRegistry::create` inlined in one arm and not the other. Errors and panics
0 on every arm, no game at the turn limit, no audit disagreement.

Reachability, shipped, 200 games on stress, each required once a deck. Two seats: Slaughter the
Strong cast 153 and resolved 149 in 54% of games (1.16 copies a deck), Harsh Mercy 137 (134) in
52%, Fortunate Few 117 (117) in 42%, Choice of Damnations 103 (101) in 42%. Four seats: 115
(115) in 50% at 2.33 copies, 118 (118) in 51%, 107 (105) in 46%, 133 (131) in 60%. The whole
suite passes with the card pooled, and in release `clone_bound_test`, `clone_fixture_test`,
`history_held_test` and `priority_fork_test`, the fork seeds unmoved. `prompt_subject_test`'s
fourth window was re-picked (0xA4_0004), where a random game asks the total's question three
times.

The copy check names `engine/choices_read.rs` against `triggers/binding_reads.rs`: two
functions near-copied (`count_reads`, `filter_reads`) and their compositions. Kept: each is an
exhaustive walk of the same effect tree answering a different question, the choices a step reads
and what a triggered ability reads of its binding, as `layers/board.rs` and `payment_order.rs`
already walk it for theirs; a new node does not compile until it answers each. The engine and
the random agent both check a pick against its limit (`allows_pick`), which is the design: a
client checks its own answer and the engine checks it again. 300 s.

§3's rows, shipped, 50 games at seed 12345, performance / stress: turns 28.1 / 25.4, spells cast
21.1 / 19.9, creatures died 6.4 / 6.5, layer walks 333 / 362, memo hits 50,631 / 52,858,
replacement gathers 977 / 905, restriction queries 991 / 916, decisions 187 / 219.

**Rerun after the pre-review (2026-11-18)**, against **shipped** `d5ddbb34`, the arm above:
**reviewed** `136ead7a`, seven commits: a life total saturating at an amount past its range; the
read list's gaps (a choose step's count and total, produced mana, a passed-over "if", a "may"
not offered) and its reads that need one answer; a pick with nothing inside its limit as a
choice never made; a draw for each player a walk chose; and names. Predicted, in the PR body
before either arm ran: every gameplay and counter row `IDENTICAL` on both pools at both seats,
since no registered card names a number past twenty, reads a choice never made, asks "or
greater" or acts on what a walk's several players chose; instructions a decision up by under
half a point, each instruction's read list being built a second time.

Every gameplay row **IDENTICAL** and every counter the same file, both pools at both seats;
audit agreed (188,886 / 180,622 at two seats, 453,009 / 486,050 at four); instructions a
decision 0.5937 M → 0.5938 M, **+0.02%**; growth ×3.94 to ×4.02; the copy check names nothing
but the same two walks. The whole suite and the four release tests pass on the reviewed tree.
177 s.

**Re-recorded 2026-11-15 for `value-chosen-as-an-effect-resolves`, a value or objects chosen as an
effect resolves, kept, and used** (`choices/value-chosen-as-an-effect-resolves`, PR #330, the first
of `values-chosen-at-resolution`'s three: the choose step, items 425, 426 and 292, most of item
394). Expel the Interlopers joins the registry and the performance pool (128 → 129), so both §3
columns are new baselines. One `close_out.py` sitting against **main** `7f0e97ef` (#328's merge):
**engine** `98cb9e2d`, the last commit before the card, and **shipped** `4fe420e5`.

**Predictions**, the design note's, before any arm ran:
- engine vs `main`: every gameplay row `IDENTICAL` on both pools at both seats, but for a game
  where a player verb's player is gone, at three seats or more, which the dumps would name. The
  new kinds are asked by no registered card, and Final Showdown and Feast of the Victorious Dead
  ask as two steps what they asked as one, in the same order;
- shipped: both pools move, with Expel alone.

Instructions a decision and growth were not predicted before the run, so they are read below and
not scored.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| every counter but the timings, engine vs `main`, performance / stress | the same file / the same file | the same file / the same file |
| audit, engine, dispatches agreed, performance / stress | 172,898 / 172,373 | 426,288 / 449,959 |
| gameplay rows, shipped vs `main`, performance / stress | differ (predicted) / differ (predicted) | differ (predicted) / differ (predicted) |
| audit, shipped, dispatches agreed, performance / stress | 176,224 / 177,434 | 449,073 / 461,179 |
| `Memo hits`, `main` → shipped, performance / stress | 48,059 → 49,029 / 52,985 → 58,173 | 226,401 → 243,123 / 269,616 → 280,448 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.6662 M → 0.6665 M, **+0.06%** |
| growth, 1,600 to 6,400 permanents, the nine shapes, linear reads ×4 | | ×3.94 to ×4.03 |

**The prediction held, and its exception did not come up**: no pooled or stress game at four seats
had a player verb act after its player left, so every engine counter is `main`'s. The functions
past half a point are `EffectiveCharacteristics`' drop glue and `random_deck` inlined in one arm
and not the other, and the choice's candidate collect under its new name; the total is inside
0.1 points. Errors and panics 0 on every arm. One stress game of 200 at four seats reaches the
turn limit, on `main` as on both other arms. `clone_bound_test`, `clone_fixture_test`,
`fork_copies_test`, `history_held_test` and `priority_fork_test` pass in release on the shipped
tree, the fork seeds unmoved.
Reachability, shipped, 200 games: Expel the Interlopers cast 154 and resolved 152 in 49% of games
at two seats, 1.38 copies a deck; 104 (101) in 44% at four, 2.68 copies a deck. Its number is a
random agent's, so about one cast in eleven is a 0, which destroys every creature with power 0 or
more: at two seats on performance the pool reads 27.4 → 28.0 turns a game and 20.7 → 21.3 spells
cast, with creatures died unmoved at 7.0. The copy check names three shapes in `ui/ask.rs` and
three compositions; `7c841f2c`, after this sitting, merges the first three, and the compositions are kept:
a choice's bounds beside `TargetCount::bounds` and a choice's question beside an announcement's
(#326's reasons, under the function's new name), and the game's seeded draw beside a provider's
own, two owners of randomness that must not share one. 241 s.

The questions Expel does not ask are played by the fixtures alone, so one checked sitting forced
them: `release-checked`, 50 games at four seats on the fixtures pool, the nine new fixtures
required. Each was cast and resolved in 40% to 64% of games (Duneblast's seven mana the least,
22 casts; the rest 28 to 34), 0 errors and 0 panics. CI's two-seat checked sittings, fixtures and
stress, read 0 and 0 as well.

**Rerun after the pre-review (2026-11-15)**, against **base** `4fe420e5`, the shipped arm above:
**reviewed** `3bbba67f`, a choice never made leaving nothing under its name, a filter naming one
describing no object, "at random" refused for a color, a type and a number, a divided choice kept
as pairs with one list of the verbs that read a share, the ask functions' two shapes merged, and
the registry's checks carrying what a name holds. Predicted, before either arm ran: every gameplay
and counter row `IDENTICAL` on both pools at both seats, since no registered card has a chooser
who can be missing, draws a value at random or divides behind a verb that reads no share;
instructions a decision within 0.3 points of base.

Every gameplay row **IDENTICAL** on both pools at both seats; audit agreed (176,224 / 177,434 at
two seats, 449,073 / 461,179 at four); instructions a decision 0.5063 M → 0.5072 M, **+0.16%**;
growth ×3.94 to ×4.03; the copy check names nothing new. The release tests pass again, and the
checked fixture sitting at two seats, now ten new fixtures with By Invitation Only's, reads 0
errors and 0 panics. 175 s.

**Rerun at the owner's first build review (2026-11-15)**, the first after the six reviews of the
design note, against **base** `070e0470`, the reviewed tree above: **round7** `02d32f76` (the
arm's name counts the design note's six), one word per kind of kept choice, the registry's check on order alone, four
renames, and seven printed cards registered from what had been fixtures (Wash Out, Kindred
Dominance, World Queller, Duneblast, The Nipton Lottery, By Invitation Only, Combat Tutorial),
none pooled. Predicted, before either arm ran: the performance pool `IDENTICAL` at both seats,
since no pooled card changes and the words build the same effects; the stress pool moves with the
seven cards.

Performance **IDENTICAL** at both seats; stress differs, as predicted. Audit agreed (176,224 /
182,557 at two seats, 449,073 / 491,435 at four); instructions a decision 0.5072 M → 0.5069 M,
**-0.07%**; growth ×3.94 to ×4.03; the copy check names nothing new. The release tests pass, and
the checked stress and fixture sittings at two seats read 0 errors and 0 panics. 189 s.

**Rerun at the owner's third build review (2026-11-15)**, against **base** `22f17505` (the second's tree,
with `main`'s `Decision*` rename merged): **new** `fe68e565`, five more printed cards registered
from what had been fixtures (Elven Rite, Remedy, Rolling Thunder, Mogg Mob, Essence of the Wild),
none pooled, and Inside Out's fixture cut to its first line. Predicted, before either arm ran: the
performance pool `IDENTICAL` at both seats; the stress pool moves with the five cards.

Performance **IDENTICAL** at both seats; stress differs, as predicted. Audit agreed (176,224 /
175,161 at two seats, 449,073 / 457,527 at four); instructions a decision 0.5066 M → 0.5068 M,
**+0.05%**, the two functions past half a point `CardRegistry::create` and `random_deck` inlined
in one arm and not the other; growth ×3.94 to ×4.02; the copy check names nothing new. The release
tests pass, and the checked stress and fixture sittings at two seats read 0 errors and 0 panics.
The §3 stress column below is this arm's. 219 s.

**§3, 50 games at seed 12345**, the new baseline: performance the shipped arm's, stress the third build review's:

| | performance | stress |
|---|---:|---:|
| Wins by seat | 21 / 28 | 26 / 24 |
| Wins by effect | 1 | 0 |
| Avg turns | 28.2 | 26.8 |
| Spells cast | 22.4 | 20.1 |
| Creatures died | 7.7 | 5.6 |
| Total damage | 67.4 | 44.1 |
| **Layer walks** | **355** | **368** |
| **Memo hits** | **52,366** | **54,495** |
| **Frames/walk** | **12.01** | **10.78** |
| **Dependency checks** | **12** | **17** |
| Decisions | 200 | 223 |

**Re-recorded 2026-11-14 for `sweep-order`, a battlefield sweep walks the table in id order**
(`design/sweep-order`, PR #328, a detour at the owner's word from #326's review). No card moves and no
pool changes, so neither §3 column is re-recorded. Two `close_out.py` sittings against **main**
`cf7a68d9` (#327's merge): the first with **c1** `57d0cc96` (the sweeps alone) and **engine**
`2facb69d` (the filed-source tables too); the second, after the pre-review's fixes, with **final**
`64647774` against **idmain** `82122d66`, a throwaway arm never pushed: `main` with each of its
timestamp sorts keyed on the id instead, so it plays C's games on `main`'s code.

**Predictions, before any arm ran**:
- main → c1 and main → engine: gameplay rows move on both pools at both seats, since every option
  list the battlefield feeds changes order and the random agents pick differently; the audit agrees;
- c1 → engine: every row identical, the tables walking in the order c1 sorted to;
- instructions per decision 1 to 3% lower, main → engine, not at identical counters;
- growth within ×4.35.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | differ (predicted) | differ (predicted) |
| cost rows, `main` → c1 and `main` → engine | the same readings to the digit | the same readings to the digit |
| audit, engine and final, performance / stress, dispatches agreed | 178,423 / 179,606 | 413,860 / 431,943 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.6600 M → 0.8627 M, +30.71%, different games |
| the same, 100 games | | 0.6196 M → 0.6382 M, +3.0%, different games |
| gameplay and cost rows, final vs idmain, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| instructions / decision, final vs idmain, callgrind, the Commander board | | 0.8775 M → 0.8623 M, **-1.74%** |
| clone, worst decision (`clone_bound_test`), engine | 41 allocations, 6.8 KB; 10.1 KB on the 50-Goblin board | |
| clone, c1 → the tables, the same games, every checkpoint | allocations equal or 1–4 fewer, 0–0.7 KB less | |
| growth, 1,600 to 6,400 permanents, the nine shapes, linear reads ×4 | | ×3.94 to ×4.03 |

**The instructions prediction missed, and the miss was the reading's, not the code's.** C changes
which games the agents play, so `main` → engine compares different games: the 20 seeds ran 111 turns
a game against 95, and 650 dependency checks against 362; 100 seeds, 92 turns against 89. A per-decision
total across different games is not the code's cost. idmain plays engine's games on `main`'s code,
every counter identical, and reads C at **-1.74%**: the sorts and the timestamp copy gone, the
state-based sweeps and the priority list walking the table without collecting. Native, 200 Commander
games at eight threads: 1.93 s → 1.88 s. The copy check's twelve compositions are the sweeps naming
`battlefield` where they called a sweep function, each with its own rule's predicate, and stay. 299 s
and 218 s.

**Re-read after merging #326 and #329 (2026-11-14)**, on **main** `a1220fe7`, whose performance pool
gained Feast of the Victorious Dead (127 → 128): **final** `9b3d9b6b`, the merge, against **idmain2**
`22fe03fe`, the same throwaway arm on the new base. Every gameplay and cost row **IDENTICAL** on both
pools at both seats; audit 172,898 / 172,373 at two seats and 426,288 / 449,959 at four; instructions
a decision 0.6791 M → 0.6660 M, **-1.94%**; growth ×3.94 to ×4.03; clone, worst decision, 42
allocations and 7.1 KB, 10.3 KB on the 50-Goblin board. 193 s.

**Re-recorded 2026-11-14 for `choose-as-an-effect-resolves`, an object chosen and a division made as an
effect resolves** (`choices/choose-as-an-effect-resolves`, the second of
`costs-and-choices-at-resolution`'s two: decision 8, item 28, decision 5's untargeted half). Feast of
the Victorious Dead joins the performance pool (127 → 128), and it and Final Showdown the registry,
so both §3 columns are new baselines. One `close_out.py` sitting against **main** `ef4d9291`
(#325's merge): **engine** `49f054a0`, the last commit before the cards, and **shipped** `6abd393d`,
now `fb7e8964` and `119fc851`, their trees but for the generated board each commit since carries;
the rerun's **reviewed** `92ec7bfd` is `08b0ec10` the same way.

**Predictions, before any arm ran**:
- engine vs `main`: every gameplay row `IDENTICAL` on both pools at both seats. No registered card
  constructs a `Choose`, and the one route finds every other recipient's objects in the order it
  found them;
- engine's cost rows `IDENTICAL` or lower: an "each [permanent]" verb matched its filter twice,
  in the walk and again in its arm, and now once, so a pooled sweep (a wipe's destroy, an
  anthem-like grant) asks fewer characteristics. Layer walks and memo hits may read lower; no row
  higher;
- shipped: both pools move, Feast's trigger choosing and dividing as it resolves on both; 0 errors,
  panics and turn limits;
- instructions per decision, engine vs `main`, within 0.3 points, at or below `main`;
- growth within ×4.35: a choice enumerates the battlefield once a resolution, as a target's
  announcement does, so no shape's class changes and no ladder shape is added.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Memo hits`, `main` → engine, performance / stress | 52,581 → 52,575 / 54,402 → 54,381 | 232,743 → 232,699 / 271,471 → 271,371 |
| audit, engine, dispatches agreed, performance / stress | 180,968 / 175,678 | 428,998 / 455,538 |
| gameplay rows, shipped vs `main`, performance / stress | differ / differ | differ / differ |
| audit, shipped, dispatches agreed, performance / stress | 177,540 / 181,174 | 445,134 / 452,925 |
| `Memo hits`, `main` → shipped, performance / stress | 52,581 → 51,549 / 54,402 → 59,857 | 232,743 → 244,707 / 271,471 → 278,506 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.6604 M → 0.6610 M, **+0.09%** |
| growth, 1,600 to 6,400 permanents, the nine shapes, linear reads ×4 | | ×3.94 to ×4.03 |

**Every prediction held but one direction**: the instructions are within the band and 0.09% above
`main`, not at or below it. The functions past half a point are the battlefield listing's `Vec`
collects and `get_effective_controller` and `random_deck` inlined in one arm and not the other;
the work the route saves (a sweep's filter matched once) is the memo hits' 6 to 100 fewer, too
small to show past the layout. Errors, panics and turn limits 0 on every arm.
Reachability, shipped, 200 games at two seats: Feast of the Victorious Dead cast 143 and resolved
142 in 53% of games, Final Showdown 148 (147) in 56%; at four seats 123 (120) in 51% and 104 (102)
in 45%. With Feast in every deck, the agent was asked `SelectRecipients` 9.49 times a game and
`DivideAmong` 0.07, Arc Lightning's division among them: most of Feast's divisions are forced,
one creature or as many counters as creatures, and taken unasked. 234 s.

**§3, shipped, 50 games at seed 12345**, the new baseline:

| | performance | stress |
|---|---:|---:|
| Wins by seat | 23 / 27 | 24 / 26 |
| Wins by effect | 0 | 0 |
| Avg turns | 29.9 | 24.8 |
| Spells cast | 23.1 | 20.0 |
| Creatures died | 8.2 | 4.5 |
| Total damage | 65.2 | 43.9 |
| **Layer walks** | **368** | **376** |
| **Memo hits** | **61,647** | **53,645** |
| **Frames/walk** | **12.65** | **11.01** |
| **Dependency checks** | **8** | **13** |
| Decisions | 213 | 233 |

**Rerun after the pre-review (2026-11-14)**, against **base** `6abd393d`, the shipped arm above:
**reviewed** `92ec7bfd`, a choice of nothing handed to its verb as an empty set, a division's
bounds read without an error past its total, one filter identity for a resolution, `GainControl`
reading its slice alone, and words. Predicted, before any arm ran: every gameplay and counter row
`IDENTICAL` on both pools at both seats, since Feast's division asks between the same bounds, an
empty division still does nothing, and no other registered card's recipient changes its route;
instructions a decision within 0.3 points of base.

Every gameplay row **IDENTICAL** on both pools at both seats and every counter file base's but its
timings; audit agreed (177,540 / 181,174 at two seats, 445,134 / 452,925 at four); instructions a
decision 0.5757 M → 0.5757 M, **+0.00%**; growth ×3.94 to ×4.03. The copy check names two
compositions, both kept: the division's bounds beside `TargetCount::bounds`, which errs past its
total because an announcement rewinds, where a choice made as the effect applies takes what it can;
and `condition_objects() + trigger`, the idiom a resolution's readers share, which the choice's
copy of it is now one function of (`filter_identity_for`). 225 s.

**Re-recorded 2026-11-14 for `ordered-sweeps-sort-their-matches`, an ordered sweep sorts what it keeps**
(`state/ordered-sweeps-sort-their-matches`, PR #325, a detour off the route: `codebase-state.md` item 77's
first part). No card moves and no pool changes, so neither §3 column is re-recorded. One
`close_out.py` sitting against **main** `b8e010ab` (#324's merge): **sorted** `08432489`,
measured as `51622aa2`, its tree but for the generated board each commit since carries.

**Predictions, before any arm ran**:
- every gameplay row `IDENTICAL` on both pools at both seats, the cost rows too: a sweep asks
  each permanent once against one board, as the sorted sweep did, so the same walks and hits
  happen in another order (the order #247 let the replacement gather ask in);
- the audit agreeing on every arm, the ordered sweeps' new audit among them;
- instructions per decision **6 to 11% lower**. From the 2026-11-14 profile of this board: the
  stable sort was 8.27% of all instructions, and `check_state_based_actions` and
  `activatable_abilities_with` are 12.32 of `battlefield_ordered`'s 12.59 inclusive points. The
  state-based sweeps keep nothing on most boards, so their sort and their `Vec` go, and three of
  `battlefield_ids_ordered`'s 2.37 points with them; the priority list still sorts the half of
  the board its player controls, unstably; every other caller keeps a full sort, unstably;
- growth within ×4.35, as #324 left it (×3.94 to ×4.03): no shape's class changes.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, sorted vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, sorted, dispatches agreed, performance / stress | 180,968 / 175,678 | 428,998 / 455,538 |
| instructions / decision, sorted vs `main`, callgrind, the Commander board | | 0.7370 M → 0.6584 M, **-10.66%** |
| the battlefield's stable sort (`driftsort`), inclusive, `main` → sorted | | 8.3 points → none; the unstable sort under the listing's half point |
| growth, 1,600 to 6,400 permanents, the nine shapes, linear reads ×4 | | ×3.94 to ×4.03 |

**Every prediction held**, the instructions at the top of their range. Every counter file matches
`main`'s line for line but its timings, the cost rows included, on both pools at both seats.
The moved functions are the sweeps' code changing places: `check_state_based_actions`' symbol
and two `Vec` collects of a filtered walk, which hold the filters' layer queries, appear in the
sorted arm only, and `battlefield_ordered` and `driftsort` leave the profile. The one shape the
copy check names, `assert_shortcut_agrees` beside `unobserved`, is each audited shortcut's own
check, the fifth of its kind, and stays. 194 s.

**Rerun after the pre-review (2026-11-14)**, against **main** `b8e010ab`: **reviewed** `bc31f6a7`,
`permanents_controlled_by` through the ordered sweep, one timestamp sort with a key, and names.
Predicted, before any arm ran: every gameplay and counter row `IDENTICAL` on both pools at both
seats, since each sweep keeps what it kept; instructions per decision within 0.3 points of the
first sitting's -10.66%, the controller's sweep paying one table probe a permanent where it read
a field.

Every gameplay row **IDENTICAL** on both pools at both seats and every counter file `main`'s but
its timings; audit agreed; instructions a decision 0.7371 M → 0.6603 M, **-10.42%**, 0.24 points
above the first sitting; growth ×3.94 to ×4.03. The copy check adds one composition, `controller`
beside `settled_holds()`, in four functions this branch does not touch: `board.rs`'s two reads of
`controller` left, so the pair now clears the check's chance threshold. 158 s.

**Re-recorded 2026-11-13 for `pay-as-an-effect-resolves`, a cost paid as an effect resolves**
(`choices/pay-as-an-effect-resolves`, PR #324: CR 118.12, 118.12a, 605.3a, 107.3f, 702.21a, items
418 and 219's half). Mana Leak joins the performance pool (126 → 127), and Mana Leak, Waterfall Aerialist
and Contamination the registry, so both §3 columns are new baselines. One `close_out.py` sitting
against **main** `6b99c6ce`: **engine** `a295a52a`, the last commit before the cards, and
**shipped** `3c68c509`.

**Predictions, before any arm ran**:
- engine vs `main`: every gameplay row `IDENTICAL` on both pools at both seats. No registered card
  has a payment, a `NamedBy` or `AnyPlayer` chooser, or a target under a `Conditional`, so the
  walk's new arm and the `Optional` arm's payment reach no game;
- shipped: both pools move, the payment asked on both; 0 errors, panics and turn limits;
- instructions per decision, engine vs `main`, within 0.3 points; no growth shape past ×4.35.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 176,672 / 173,574 | 428,501 / 430,772 |
| gameplay rows, shipped vs `main`, performance / stress | differ / differ | differ / differ |
| audit, shipped, dispatches agreed, performance / stress | 180,968 / 172,748 | 428,998 / 455,688 |
| `Memo hits`, `main` → shipped, performance / stress | 51,488 → 52,581 / 56,521 → 53,531 | 235,348 → 232,743 / 243,581 → 266,197 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.7072 M → 0.7058 M, **-0.21%** |
| growth, 1,600 to 6,400 permanents, the nine shapes, linear reads ×4 | | ×3.94 to ×4.03 |

**Every prediction held.** The functions past half a point are inlinings that moved
(`shared_entering_frame`'s `OnceCell`, `ChosenTargets::push`'s monomorphs, `seed_frame`).
Reachability, shipped, 200 games at two seats: Mana Leak cast 118 and resolved 116 in 48% of
games, Waterfall Aerialist 104 (97) in 41%, Contamination 142 (141) in 52%; at four seats 89,
102 and 89. Before registering, 200 four-seat stress games with Contamination in every deck read
64.7 turns a game against 63.5 and 48.4 spells cast against 49.3. **No ladder shape is added**:
the payment's check is castability's, which every priority question reads at each rung.

**§3, shipped, 50 games at seed 12345**, the new baseline; its stress column re-recorded at the
owner's second review round on `b2e264d3`, Rhystic Study, Wild Might and Clash of Wills
registered:

| | performance | stress |
|---|---:|---:|
| Wins by seat | 23 / 26 | 33 / 17 |
| Wins by effect | 1 | 0 |
| Avg turns | 30.0 | 25.7 |
| Spells cast | 23.9 | 19.8 |
| Creatures died | 8.9 | 5.3 |
| Total damage | 61.5 | 52.5 |
| **Layer walks** | **364** | **364** |
| **Memo hits** | **59,347** | **48,076** |
| **Frames/walk** | **12.69** | **9.99** |
| **Dependency checks** | **11** | **6** |
| Decisions | 212 | 203 |

**Rerun after the pre-review (2026-11-13), on `2558693a`** against shipped `3c68c509`: the
prompts naming the resolving object, the offer carrying its unit, X written once paid, one
payability check, and the merged ask of an X and an amount (`da5f38b4`, the copy the first
sitting found). Predicted every row `IDENTICAL`, since no registered card pays an amount and no
seat reads a prompt's subject. Every gameplay row **IDENTICAL** on both pools at both seats;
instructions a decision 0.7355 M → 0.7327 M, **-0.39%**; growth ×3.94 to ×4.03; no copy left;
143 s.

**Rerun after the owner's review (2026-11-14)**: against **base** `828c64c3`, the first round's
head, **engine** `09792eba` (`Effect::unless` in the card's order, `the_target()`, `Pay`'s one
mana component) and **shipped** `759767e0`, Rhystic Study and Wild Might registered and no card
pooled. Predicted, before any arm ran: engine every gameplay row `IDENTICAL` on both pools at
both seats, since each change rewrites how a card is built and not what it does; shipped,
performance `IDENTICAL` (neither card is pooled) and stress moved; 0 errors, panics and turn
limits past the baseline's; instructions a decision, engine vs base, within 0.3 points.

Engine **IDENTICAL** to base on both pools at both seats; shipped performance **IDENTICAL**,
stress moved, audit agreed on every arm. Instructions a decision 0.7330 M → 0.7365 M,
**+0.47%**, past the prediction by 0.17 points and inside the 2.5-point budget: type sizes
unchanged (`Primitive` 424 bytes, `Effect` 520, both arms), and every moved row a symbol present
in one arm only (`mana_payable` out of line, `total_is_payable` and `CardRegistry::create`
inlined). The copy check paired two loops adding copies of a unit, now
`ManaCost::with_copies_of` (`f8c77461`); its sitting against shipped read every row
**IDENTICAL** and 0.7370 M → 0.7334 M, **-0.49%**, unrelated closures moving back, so the
round nets +0.05% against base. Growth ×3.94 to ×4.03. Reachability, 200 games: Rhystic Study
cast 134 in 54% of games and Wild Might 159 in 61% at two seats, 115 and 102 at four; forced
into every four-seat deck, 60.9 and 62.5 turns a game against 61.6. 235 s and 162 s.

**Rerun for the owner's second round (2026-11-14)**: an {X} in a payment's cost, and Clash of
Wills registered, against **base** `d18b33f5`: **engine** `107c374e`, the X before the card, and
**shipped** the round's last commit. Predicted, before any arm ran: engine every gameplay row
`IDENTICAL` on both pools at both seats, since no registered card pays an X or an amount and the
payability check reads the same symbols in another order; shipped, performance `IDENTICAL`
(Clash of Wills is not pooled) and stress moved; instructions a decision within 0.3 points.

Engine **IDENTICAL** on both pools at both seats; shipped performance **IDENTICAL**, stress moved;
audit agreed on every arm. Instructions a decision 0.7336 M → 0.7366 M, **+0.41%**, past the
prediction and inside the budget, with `Primitive`, `Effect`, `ChoiceKind` and `ChoiceContext` the
same size in both arms (424, 520, 104 and 152 bytes). The moved rows are the same symbols the last
sitting moved back (`affected_members`' closure, `mana_payable`, `total_is_payable`): across the
three sittings the board reads one of two layouts, about 0.7333 M or 0.7367 M a decision, as an
unrelated change happens to inline them. Growth ×3.94 to ×4.03. Reachability: Clash of Wills
cast 125 in 50% of two-seat games, 112 in 49% of four-seat ones. The copy check's one grouping,
`from_symbols` beside `symbols` in three functions at 44× chance, is a shared idiom. 280 s.

**The retry (2026-11-14), on `254a3d5b`** against `f017df6d`, the renames' head: an amount chosen
at resolution and not paid is asked again below it. Predicted every row `IDENTICAL`, since no
registered card pays a chosen amount. Every gameplay row **IDENTICAL** on both pools at both
seats; instructions a decision 0.7371 M → 0.7368 M, **-0.05%**; growth ×3.94 to ×4.03; no copy.
202 s.

**Size**: 2,012 added and 119 removed in `mtgsim/src` and `mtgsim/tests`, 2,131 touched, against
the brief's 1,350–2,100: 1,494 before the pre-review's fixes and boards, 1,616 at handover, the
rest the owner's review rounds.

**Recorded 2026-11-07 for `mode-rules-and-costs`, the modal node's rules and a mode's own cost**
(`choices/mode-rules-and-costs`, PR #319: CR 700.2d, 700.2e, 700.2h, 700.2i, 702.172a, items 81, 154,
345, 412 and 413). Arc Trail, Explosive Derailment, Demonic Pact and Vindictive Lich join the
registry and no card the performance pool, so the stress column is a new baseline and the
performance one should not move; five fixtures join `CASTABLE`. One `close_out.py` sitting
against **main** `354270f6`: **engine** `7bbb6d51`, the last commit before the cards, and
**shipped** `8e4df895`.

**Predictions, before any arm ran**:
- engine vs `main`: every gameplay row `IDENTICAL` on both pools at both seats. No registered
  card prints a rule the node gained; item 413 reshapes the stack's record without moving a
  game; "another target" asks through its wrapper what the leaf asked (Incremental Growth, on
  stress); "target player" is every player, and the enumeration's player arms now ask the
  validator, which admits each seat in the game. A cost row may move on stress only, where
  Incremental Growth's castability now asks up to as many more candidates as its earlier
  instances took;
- shipped vs engine: performance `IDENTICAL`, its decks unchanged; stress moves, with
  `ChooseModes` asked more often (Explosive Derailment, Demonic Pact, Vindictive Lich);
  0 errors, panics and turn limits on every arm;
- instructions per decision, engine vs `main`, within 0.5 points; no growth shape past ×4.35;
- Demonic Pact ends few stress games by its fourth mode, under 3%: it has to see four of its
  controller's upkeeps.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 176,672 / 182,558 | 428,501 / 435,728 |
| gameplay rows, shipped vs `main`, performance / stress | **IDENTICAL** / differ | **IDENTICAL** / differ |
| audit, shipped, dispatches agreed, performance / stress | 176,672 / 173,574 | 428,501 / 430,772 |
| `Memo hits`, `main` → shipped, performance / stress | 51,488 → 51,488 / 61,432 → 56,521 | 235,348 → 235,348 / 262,256 → 243,581 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.7041 M → 0.7063 M, **+0.32%** |
| growth, 1,600 to 6,400 permanents, the nine shapes, linear reads ×4 | | ×3.94 to ×4.03 |

**Every prediction held**, the cost rows of the engine arm with the gameplay ones: the
Incremental Growth games asked no more than before. The functions past half a point are
castability's split into `total_is_payable` (`can_cast_with`'s cost moved, with
`mana_payable` inlined into it), and an iterator `affected_members` had inlined now standing
alone. Reachability, shipped, 200 games at two seats: Arc Trail cast 139 and resolved 139 in
55% of games, Explosive Derailment 139 (138) in 55%, Demonic Pact 104 in 48%, Vindictive Lich
91 (89) in 38%; at four seats 91, 101, 26 and 93. **Wins by effect** on stress read 0 → 1 of
50 games, Demonic Pact the one new card that ends a game by one: 2%. **No ladder shape is
added**: a set of modes is a constant per card, and castability's walk over the sets with
costs is one total each. The CI fixtures sitting (50 games, release-checked) and the checked
stress sitting read 0 errors, panics and turn limits.

**§3, shipped, 50 games at seed 12345**, the stress column a new baseline:

| | performance | stress |
|---|---:|---:|
| Wins by seat | 19 / 29 | 28 / 21 |
| Wins by effect | 2 | 1 |
| Avg turns | 28.5 | 26.5 |
| Spells cast | 22.5 | 19.0 |
| Creatures died | 8.1 | 3.8 |
| Total damage | 61.0 | 43.8 |
| **Layer walks** | **338** | **385** |
| **Memo hits** | **51,637** | **58,280** |
| **Frames/walk** | **11.24** | **11.10** |
| **Dependency checks** | **11** | **2** |
| Decisions | 189 | 222 |

**Rerun after the pre-review (2026-11-07), on `5b41408c`** against shipped `678202d3`: one
reading of "a different player", each mode's survivors held with it, what stops X one enum,
the record's own scope. Predicted every row `IDENTICAL`, since each changes no answer a
registered card's game reaches. Every gameplay row **IDENTICAL** on both pools at both seats;
instructions a decision 0.7062 M → 0.7054 M, **-0.11%**. Valgrind read no symbols from the
reviewed binary, whose read-only and code segments now share a file page, so its function
list was blank and the growth gate read zero; the same tree linked with `-z separate-code`
read ×3.94 to ×4.03, unchanged.

**Rerun after the review round (2026-11-09), on `2f526705`** against `046c3d27`, the tree you
reviewed: "another target" with no instance number, the fixture and five names renamed, the
announcement's own module, a test helper. Predicted every row `IDENTICAL`: the wrapper
excludes what the numbered one did on Arc Trail and Incremental Growth, and the rest moves no
answer. Every gameplay row **IDENTICAL** on both pools at both seats; instructions a decision
0.7053 M → 0.7046 M, **-0.11%**. The growth gate read the round's own binary this time,
×3.94 to ×4.03; the function list compares it against the measured binary valgrind could not
read, so its rows are one arm each and say nothing. The second round (`c8c5c46e` against
`03c75bc5`: the walk's visitor a named boolean, `pass_turn`'s cap a diagnostic) read the same:
every gameplay row **IDENTICAL**, instructions **-0.01%**, growth ×3.94 to ×4.03, in 219 s.
The third (`27cf5796` against `3264b7c7`: `AbilityRef`, mode groups) as well: **IDENTICAL**,
**+0.04%**, ×3.94 to ×4.03, in 243 s. Its copy report lists only pairs the renames gave new
names, each there before them.

**Size**: 2,445 added and 525 removed in `mtgsim/src` and `mtgsim/tests`, 2,970 touched, and
3,091 after the pre-review's fixes and 3,155 after the review round's (632 lines touched in
the round, most of them the announcement's move and its imports), against the intake's 1,410–2,380 without the picker: past
the band's top, the engine half 2,426 of it. The picker went to `mode-picker`, as the intake set. Registering the cards moved
`priority_fork_test`'s delayed-trigger seed (21 → 43, from the sweep: 0 of 13,064 branches
diverging) and `prompt_subject_test`'s second window (0xA4_0039).

**Re-recorded 2026-11-07 for `modes-chosen-and-resolved`, a mode chosen, targeted and resolved**
(`choices/modes-chosen-and-resolved`, PR #318: CR 700.2 and 603.3c, items 31 and 153). Abrade
joins the performance pool (125 → 126), and Abrade, Cryptic Command, Casualties of War
and Momentous Fall the registry, so both §3 columns are new baselines; six fixtures join
`CASTABLE` and one leaves it. One `close_out.py` sitting against **main** `dade3822`:
**engine** `1404e7c7`, the last commit before the cards, and **shipped** `8328e1fb`.

**Predictions, before any arm ran**:
- engine vs `main`: every gameplay row and cost counter `IDENTICAL` on both pools at both
  seats, no registered card being modal and a card with none costing castability one look
  at its spell abilities;
- shipped: both pools move; `ChooseModes` asked on both, `OrderCostPayments` on neither,
  Momentous Fall's two parts commuting on every registered board; 0 errors, panics and
  turn limits;
- instructions per decision, engine vs `main`, within 0.3 points; no growth shape past ×4.35.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 178,133 / 173,622 | 411,795 / 435,798 |
| gameplay rows, shipped vs `main`, performance / stress | differ / differ | differ / differ |
| audit, shipped, dispatches agreed, performance / stress | 176,672 / 182,558 | 428,501 / 435,728 |
| `Memo hits`, `main` → shipped, performance / stress | 51,433 → 51,488 / 57,572 → 61,432 | 221,374 → 235,348 / 250,038 → 262,256 |
| `ChooseModes` reaching the agent a game, shipped, 50 games, performance / stress | 0.08 / 0.12 | |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.8456 M → 0.8455 M, **-0.02%** |
| growth, 1,600 to 6,400 permanents, the nine shapes, linear reads ×4 | | ×3.94 to ×4.03 |

**Every prediction held**; `OrderCostPayments` read zero in `--census` on both shipped
pools. The functions past half a point are an inlining that moved: `advance_turn` to
`run_turn_steps`, `ChosenTargets::push`'s monomorphs, and `announce_modes_and_targets`
(+1.7 points), which is `announce_targets` reached through it. Reachability, shipped, 200
games at two seats: Abrade cast 191 and resolved 191 in 65% of games, Cryptic Command 145
in 58%, Casualties of War 105 (103 resolved) in 40%, Momentous Fall 134 in 46%. **No ladder
shape is added**: a modal offer is one castability check per mode, each linear in the board,
and a card's modes are a constant, so its cost cannot outgrow the board. The CI fixtures
sitting under `--audit` (50 games, release-checked) read 0 errors, panics and turn limits.

**§3, shipped, 50 games at seed 12345**, the new baseline:

| | performance | stress |
|---|---:|---:|
| Wins by seat | 19 / 29 | 26 / 24 |
| Wins by effect | 2 | 0 |
| Avg turns | 28.5 | 23.7 |
| Spells cast | 22.5 | 18.7 |
| Creatures died | 8.1 | 4.6 |
| Total damage | 61.0 | 48.8 |
| **Layer walks** | **338** | **386** |
| **Memo hits** | **51,637** | **58,019** |
| **Frames/walk** | **11.24** | **11.60** |
| **Dependency checks** | **11** | **29** |
| Decisions | 189 | 228 |

**Rerun after the pre-review (2026-11-07), on `63d2d6ed`** against shipped: one count for a
mode's scope, a node nothing announced refused, a mode's list read as it is made,
`ModeChosen` answered. Predicted `IDENTICAL`, since each refuses only what no game reaches.
Every gameplay row **IDENTICAL** on both pools at both seats; instructions a decision
0.7055 M → 0.7040 M, **-0.21%**, the functions past half a point drop glue and a clone of
`EffectiveCharacteristics` inlined elsewhere; growth unchanged.

**Size**: 1,882 added and 153 removed in `mtgsim/src` and `mtgsim/tests`, 2,035 touched,
1,807 before the pre-review's tests and fixes, against the brief's 1,500–2,300. The pool change moved `priority_fork_test`'s two seeds,
re-picked from the sweep (0 of 13,020 branches diverging), and dealt `phase_tr1b`'s audited
game Bone Splinters, whose payment-order audit traced its fork: fixed ahead of the cards.

**Re-recorded 2026-11-06 for `orders-the-cr-hands-a-player`, the orders the rules hand a player**
(`choices/orders-the-cr-hands-a-player`, PR #316: items 30, 79 and 165). No registered card
changed and neither table's pool moved; ten fixtures joined `CASTABLE`. One
`close_out.py` sitting of three arms, because dropping `OrderCostReductions`' prompt
moves the random stream on purpose: **sixb** `b421453b`, the commit that drops it and
does nothing else, as the baseline; **main** `8744a32a`, to show what that commit
moved; **shipped** `3a32b59d`, the last code commit, read against sixb. The budget
reads shipped against sixb, whose counters agree. No card registers here, so the
brief's middle arm, "the new cards alone", has nothing in it, and this one stands in.

**Predictions, before any arm ran**:
- main against sixb: only games that met two cost reductions differ, by the prompts
  6b removed. `OrderCostReductions` falls to 0 on sixb;
- shipped against sixb: every gameplay row identical, save a game where one batch
  stamped two controllers' objects, whose battlefield order the APNAP deal changes.
  Neither new question asked on either pool;
- instructions per decision under 2.5 points;
- no growth shape past ×4.35. All held.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, main vs sixb, performance / stress | **IDENTICAL** / differ: `Damage events`, `Total damage` | **IDENTICAL** / differ, most rows |
| gameplay rows, shipped vs sixb, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `OrderCostReductions` a game on stress, main → sixb → shipped | 0.01 → 0 → 0 | 0.03 → 0 → 0 |
| audit, shipped, dispatches agreed, performance / stress | 178,133 / 173,622 | 411,795 / 435,798 |
| errors, panics, turn limits, every arm, performance / stress | 0 / 0 | 0 / 0 |
| `Memo hits`, sixb → shipped, performance / stress | 51,402 → 51,403 / 57,533 → 57,535 | 221,246 → 221,248 / 249,843 → 249,849 |
| instructions / decision, shipped vs sixb, callgrind, 20 games at seed 12345, performance | | 0.8437 M → 0.8449 M, **+0.13%** |
| growth, 1,600 to 6,400 permanents, the nine shapes, linear reads ×4 | | ×3.94 to ×4.03 |

**`Memo hits` is the only counter to move**, by up to six a game, which is the size of
the payment order's new reads of a multi-part cost. Those reads were not traced site by
site. The function rows past half a point are `advance_turn` to `run_turn_steps`, 87.2 K
and 87.8 K, and `random_deck` and a `drop_glue`, each appearing in one arm only: a
different inlining of the same work, read from the sizes.

**The question itself is played only by the fixtures.** No pooled card's cost has two
parts that fail to commute, so both tables read zero of either new kind; 200 games of
each stress arm confirm it. Under `--audit` in `release-checked`, 100 games a sitting:

| `--pool fixtures` | Errors, panics | Turn limits | `OrderCostPayments` a game |
|---|---|---|---|
| 2 seats | 0, 0 | 0 | 0.17 |
| 4 seats | 0, 0 | 1 | 0.46 |

The turn limit is one long game under Godhead of Awe Fixture, whose creatures shrink to
1/1 and which ends in decking; read turn by turn, and not a loop. `OrderSimultaneousEntries`
read zero here too: a batch of distinct arrivals comes from until-returns alone, so
that question is proved by the integration tests and not by play.

**This close-out was the third.** The first read shipped IDENTICAL to sixb. The
pre-review's fixes then moved four-seat stress, and game-by-game dumps found one of those
fixes refusing every cost below 0 life under Platinum Angel, seeds 12366 and 12539. The
table above is after that fix, and it is also the first run of `assert_frames_agree`
once its bite test had shown it could fail.

**Rerun after the owner's first review round (2026-11-07), on `165f71ef`:**
summoning sickness moved from the {T} and {Q} costs to where an activation begins
(CR 602.5a). Predicted IDENTICAL and a budget within 0.2 points of +0.13%. Gameplay
held: shipped against sixb IDENTICAL on both pools at both seats, the checked sittings
as above. The budget first read **+0.35%** with `Memo hits` up 3%: the mana supply read
every tapped land's characteristics for a sickness its tapped status had settled.
Asking the resources first took it to **+0.24%** (0.8437 M → 0.8457 M), `Memo hits`
up 31 to 195 a game, the activation check reading sickness ahead of the costs.

**Size**: 2,657 added and 550 deleted in `mtgsim/src` and `mtgsim/tests`, 3,207 touched,
past the band's top. The design sized 600–1,100. What it did not size: the pool as a walk
input, the paid record and `ValueOf` with item 30's sacrifice, three watchers' readers in
the commute check, and the exhaustive `PaymentChannels` matches over every `Cost`, `AmountExpr`,
`Condition`, `ObjectFilter` and `EffectModification` arm.

**Re-recorded 2026-11-05 for `board-scale`, what a board can hold**
(`engine/board-scale`, PR #313: items 376, 377 and 378). No pool changed. One
`close_out.py` sitting against **main** `20b3ceb2`: **engine** `35deb5ec`, the
last code commit, after the review rounds that brought in item 380, the fixes
the ladder's survey found, the growth gate, which passed, and tokens leaving the
lists of cards.

**Predictions, before any arm ran**:
- both pools, two seats and four: every gameplay row identical;
- cost rows only down or sideways, `Memo hits` the largest move, and
  `Replacement gathers` and `Restriction queries` identical;
- instructions per decision: down a point or two, and no function's share up by
  half a point;
- for the token change, before its own arm: every gameplay row still identical,
  since a pooled token off the battlefield is gone at the next check and no pooled
  card prompts or counts first; instructions within 0.2%; a wipe under ×4.05. All held.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 178,133 / 173,623 | 411,795 / 436,528 |
| errors, panics, turn limits, performance / stress | 0 / 0 | 0 / 0 |
| `Layer walks`, main → engine, performance / stress | 386 → 336 / 408 → 360 | 944 → 832 / 1,163 → 1,045 |
| `Board walks`, main → engine, performance / stress | 217 → 213 / 222 → 220 | 529 → 519 / 598 → 590 |
| `Memo hits`, main → engine, performance / stress | 52,460 → 51,402 / 58,622 → 57,534 | 228,845 → 221,246 / 261,232 → 250,169 |
| `Layer frames`, main → engine, performance / stress | 4,046 → 3,911 / 4,393 → 4,293 | 18,499 → 18,022 / 21,023 → 20,566 |
| `Dependency checks`, main → engine, performance / stress | 16 → 16 / 16 → 16 | 142 → 139 / 106 → 105 |
| instructions / decision, callgrind, 20 games at seed 12345, performance | | 0.8767 M → 0.8393 M, **-4.27%** |

**The prediction about `Memo hits` was wrong in size.** It fell 3.3%, most of that
item 380's sweep, and `Layer walks` 12%. Most of the walks that went were
one-object walks: an event's object off the battlefield was asked about
indestructible too, and a walk of a card in a hidden zone is no memo hit.
`Frames/walk` rises for the same reason. `Dependency checks` falls with the passes
the same memo no longer needs.

**The function rows are renames**: `compute_as_entering` to `walk_as_entering`
and `shared_entering_frame`, `perform` to `perform_telling_reached`, the frame's
`OnceCell` to its `Arc`'s.

**Floor 1** stays on whole games as a coarse check at the owner's decision, 12,465
loaded, and fixed boards are the ratchet's, in `#the-latest-floor-readings`. The
token change did not move it: five interleaved runs against an earlier build of the
branch read 5.21–5.60 s and 5.18–5.82 s, where a run straight after the close-out
read 4.96 s, which is the machine.
**The token board** on one thread, the same games
on both arms (`codebase-state.md` item 354):

| Tokens a seat | main, µs a decision | engine | Turns |
|---:|---:|---:|---:|
| 0 | 64.3 | 63.7 | 88.7 |
| 50 | 73.9 | 58.0 | 72.9 |
| 100 | 123.3 | 57.5 | 57.5 |

**Reaching past the item's list**: an anthem's board stayed quadratic with all
three of the item's questions gone, 204,800 tokens in 7.3 s against 1.3 s bare,
and two batch searches showed at the top of the ladder. All three went, and four
seats' events now read, bare and under an anthem: 1,600 a seat 0.03 s and 0.04 s,
51,200 a seat 1.3 s and 1.6 s. The review's question about a mass replacement
found two more, neither a walk the counters could show: a board of N creatures
with counters paid an N by N table per application in `next_ready`, so 6,400
tokens under Master Biomancer took 43 s and now take 0.11 s; and each copy
entering paid a hidden pass for its record's name, which took one Essence of the
Wild's event to 5 µs a token. The growth gate's first reading then found the wipe's
captures, ×8.36 to ×4.82, which took 51,200 permanents from 803 ms to 191 ms. Tokens
leaving the lists of cards then took it to ×3.97 and 180 ms. What is left is items
381 to 384, 386 to 388.

**Re-recorded 2026-11-05 for the hunt's small fixes** (`rules/hunt-small-fixes`,
PR #310: items 366 to 371). No pool changed. One `close_out.py` sitting against
**main** `a0ebab44`: **engine** `3d4236c4`, the last engine commit.

**Predictions, before any arm ran**:
- two seats: every gameplay row nearly unmoved. Only the cleanup order, the clock
  and the placement pass reach two seats, and each needs a rare board;
- four seats: every game diverges, the random agent no longer declaring a creature
  at two players;
- instructions per decision: nothing, every addition sitting off the hot path.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | differ / differ |
| audit, engine, dispatches agreed, performance / stress | 178,133 / 173,623 | 411,795 / 436,528 |
| errors, panics, turn limits, performance / stress | 0 / 0 | 0 / 0 |
| average turns, main → engine, performance / stress | | 50.5 → 64.1 / 50.7 → 60.8 |
| instructions / decision, callgrind, 100 games at seed 12345, performance / stress | -0.10% / +0.01% | |
| Floor 1, main → engine, loaded, the Commander board | | 14,428 → 11,970 |

**The two-seat rows beat the prediction**: the sweep's boards reach none of the
fixes. **The budget reads at two seats**, where the games are identical. The
close-out's own line is four seats across different games, so its 0.5883 M →
0.8749 M is no reading.

**The four-seat move nobody predicted is the bound.** At the owner's review the
attack question took one pair per creature, and its most is the creature count,
not the pair count. The random agent draws how many to send from that bound, so
at four seats it sends fewer, as it always has at two, and games run longer on
bigger boards. Floor 1 moved with them; the engine did not. A 50-game audited
Commander-scale stress run met one 200-turn limit, where the close-out's boards
met none.

**Re-recorded 2026-11-03 for `divided-among-targets`, an effect divided among its targets**
(`choices/divided-among-targets`, PR #308: CR 601.2d on a cast, an activation
and a trigger, two label commits and a count the board can't meet rewinding). Arc
Lightning joins the registry and the performance pool (124 → 125), so both §3
columns are new baselines. One `close_out.py` sitting against **main**
`c364e92f` (#307's merge): **engine** `10b05ea1`, the commit before the card,
and **shipped**, the card.

**Predictions, before any arm ran**:
- engine vs `main`: every gameplay row `IDENTICAL` on both pools at both seat
  counts, no registered card dividing and none printing "X target";
- instructions per decision within half a point, the new work being one
  discriminant test per targeted atom and a chained iterator at CR 608.2b;
- shipped: every gameplay row moved by the pool, read as 0 errors, 0 panics and
  0 turn limits, with Arc Lightning cast and resolved.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 176,442 / 172,255 | 341,528 / 361,996 |
| gameplay rows, shipped vs `main`, performance / stress | differ / differ | differ / differ |
| audit, shipped, dispatches agreed, performance / stress | 178,133 / 173,623 | 331,075 / 357,511 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.6506 M → 0.6504 M, **-0.03%** |

**Every prediction held.** The functions past half a point come in pairs
present in one arm only, an inlining that moved: `EffectiveCharacteristics`'
drop glue, and `ChosenTargets::push`'s monomorphs, renamed by `targets()`'s
chained iterator.

**A second sitting reads the pre-review's fixes alone**, `2de3b636` against
`0c54fd30`, predicted `IDENTICAL`, since each is a shape, a refusal no
registered card reaches or a label: every gameplay row **IDENTICAL** on both
pools at both seat counts, the audit unmoved, and instructions a decision
0.5885 M → 0.5881 M on the shipped pool, which reads no number against the
table above.

**§3, shipped, 50 games at seed 12345**, the new baseline:

| | performance | stress |
|---|---:|---:|
| Wins by seat | 23 / 25 | 28 / 22 |
| Wins by effect | 2 | 0 |
| Avg turns | 28.7 | 23.6 |
| Spells cast | 21.5 | 17.9 |
| Creatures died | 8.1 | 4.1 |
| Total damage | 59.9 | 44.4 |
| **Layer walks** | **387** | **369** |
| **Board walks** | **222** | **189** |
| **Memo hits** | **54,445** | **45,683** |
| **Layer frames** | **4,111** | **3,242** |
| **Frames/walk** | **10.62** | **8.78** |
| **Dependency checks** | **8** | **5** |
| **Replacement gathers** | **1010** | **823** |
| **Restriction queries** | **1026** | **832** |
| Decisions | 195 | 189 |

**Reachability**, shipped, `performance`, 200 games, Arc Lightning forced: cast
165 and resolved 162 in 112 games (56%) at two seats, 1.35 copies a deck; 92 and
91 in 79 (40%) at four, 2.70 a deck.

**The fork sweep**, 192 games with the division in both pools: 0 of 13,103
branches diverged, 28 forked while a delayed trigger waited and 24 while a
return did. Two of `priority_fork_test`'s board seeds were re-picked from it.

**CI's checked sitting found what the suite did not.** `release-checked` on the
fixtures pool panicked at game 26: Meteor Swarm's shape at X = 3 with one
creature asked for three out of one, `TargetCount::ExactlyAmount`'s gap since
it landed, which no registered card reaches. Fixed before the engine arm; 50
games, 0 errors, 0 panics, 0 turn limits after it, and the same on `stress`.

**Measured 2026-11-02 for `modes-plus-choice-kinds`' first PR, every option named by what it is**
(`choices/modes-plus-choice-kinds`, PR #307: `ChoiceOption::Trigger` and
`::Replacement`, the typed matcher for scripts and setup lines, a cost's
whole cost in its words, and item 361's order-dependent tests named; the
design, `choices-architecture.md`, rides on the same branch). No pool
changed, so no table is re-recorded. One `close_out.py` sitting against
**main** `d00a2abd` (#306's merge): **engine** `ea52cb1f`, the last code
commit. A second sitting reads the pre-review's fixes alone: `b78c1025`, the
commit an earlier sitting measured at +0.05%, against `72322211`, the last of
them.

**Predictions, written before any arm ran** (`choices-architecture.md`'s
"Fuzz A/B, predicted per PR"): every gameplay row `IDENTICAL` on both pools
at both seat counts, since no question is asked or skipped that was not
before; instructions a decision near unchanged, the new work being an
option's words, read only where a log or a client is attached, and the
building of a trigger's or a replacement's option at a prompt that asks.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs main, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 176,442 / 172,255 | 341,528 / 361,996 |
| instructions / decision, engine vs main, callgrind, Commander scale, 20 games | | 0.6473 M → 0.6503 M, **+0.46%** |
| `72322211` vs `b78c1025` (the pre-review's fixes alone) | | 0.6477 M → 0.6503 M, **+0.40%** |

Against main, the functions whose inclusive share moved half a point come in
pairs present in one arm only, an inlining that moved and no work that did:
`advance_turn` +8.4 points against `run_turn_steps` −8.5, and
`get_effective_abilities` +5.1 against the mana window's offer read −3.3.

**The fixes' +0.40% is codegen.** All of it, 24.7 M instructions over the
sitting, is under `activatable_abilities_with` (`oracle/mana_helpers.rs`,
untouched): its call to `get_effective_abilities` was inlined at `b78c1025`
and is an out-of-line call 475,884 times at `72322211`, while every call
count beneath it is the same (`can_activate_as_its_controller` 1,162,839
times in both). The fixes add no work on that path; a field retyped on a
replacement row and an option's place wrapped moved the crate's inlining.

**Measured 2026-11-01 for `pausing-at-a-decision`'s design**
(`setup/pausing-at-a-decision-design`, PR #306, docs only; the design is
`setup-architecture.md#7e-pausing-at-a-decision`). No engine code changed, so
no table is re-recorded and no sitting ran. A throwaway probe outside the
tree, on `91b182a2`: a crate in the session's scratchpad depending on `mtgsim`
by path, release, `MTGSIM_HASH_SEED=1`, `fuzz_games`' own deals
(`random_deck`, `RandomStreams`) and default stack (`ManaWindowStop` over the
random agent), each seat's deck drawn by `random_deck` from the performance
pool, 20 games a board from seed 12345. It timed the engine between
prompts and asked two questions of each game: what re-running a game from its
last priority prompt through the answers since would cost at every other
prompt, and what a copy of the game at each priority prompt costs.

| Board | Prompts a game (priority) | Engine a game | Re-running from the last priority prompt | A copy at each priority prompt |
|---|---|---:|---:|---:|
| `performance`, 2 seats, 60 cards | 185 (66) | 5.6 ms | +70.8% of the game, 2.8 answers re-played a prompt | 1.13 µs, +1.3% |
| `performance`, 4 seats, 60 cards | 326 (115) | 15.1 ms | +79.1%, 2.8 | 1.63 µs, +1.2% |
| `performance`, Commander scale: 4 seats, 100 cards, 40 life | 477 (166) | 31.1 ms | +77.4%, 2.9 | 1.70 µs, +0.9% |

With anchors at round starts only, the re-running column reads +71.4%,
+82.4% and +82.9%: the stack asks 0, 1 and 2 mid-round priority prompts a
game. A fork at a prompt off a priority prompt costs its prefix once, 35, 58
and 79 µs. Sizes on the same tree: `GameState` 2,752 bytes, `StackEntry` 392,
`PendingTrigger` 240, `ChoiceContext` 152, `GameAction` 136, `ChoiceKind` 104,
`ChoiceOption` 56, `ReplacementInstanceId` 40.

**Measured 2026-11-01 for `card-layer-cleanup`'s fifth PR, the scripted answers by identity**
(`cards/scripted-answers-by-identity`, PR #305: every scripted test answer
names what it chose, the position forms gone, and the backlog's owners). No
pool changed, so no table is re-recorded. One `close_out.py` sitting against
**main** `eadd11ad` (#304's merge): **engine** `f53b373b`, the last code
commit.

**Predictions, written before any arm ran**: every gameplay row `IDENTICAL`
on both pools at both seat counts, since no fuzz seat uses the scripted
provider and `position_of`, the one engine function touched, runs only in a
replay and a scenario's setup; every cost row identical too, and instructions
a decision within ±0.05%, nothing on a game's path having changed.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs main, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 176,442 / 172,255 | 341,528 / 361,996 |
| instructions / decision, callgrind, the budget's board | | 0.6470 M → 0.6497 M, **+0.41%** |

The rows and the audit held, every counter file equal but its timing lines.
**The instruction row missed its prediction**, by an inlining boundary rather
than work: no changed function runs on the board (no `position_of`,
`reading_as` or scripted-provider row in the engine arm's profile), both arms
make 477 decisions a game, and the 25.5 M instructions move between copies of
the same code. `mana_helpers::activatable_abilities_with` calls
`characteristics::controls` and `get_effective_abilities` in the engine arm
where `main` inlined them, by exclusive cost −29 M in the inlined copies and
+55 M in the called ones. The boundary is the one the third PR's review
round read at −0.37% (`get_effective_abilities`, `ManaAbilityWindowOffer::read`),
flipping back as the crate's functions change around it.

**Re-measured at the review round's head** (`992aa351`: `position_named` as
the one selection under `position_of` and the script, and RG's own provider
naming its sources), against the same **main**. Predicted identical rows
again, since neither function runs in a fuzz game; read **IDENTICAL** on both
pools at both seat counts, the audit's counts unchanged, and instructions a
decision 0.6468 M → 0.6473 M, **+0.09%**, the boundary moved once more
(`GameState::advance_turn` against `Game::run_turn_steps`, each in one arm
only).

**The answers, checked one for one**: a recorder in the scripted provider,
never committed, logged the positions each test returned, before the
migration and on the final tree. 437 tests identical; three differ, each on
purpose: a validator test that now calls `check_pick_n` rather than script an
out-of-range position, a new unit test, and the devour test whose answer had
been Containment Priest while it asserted about the Bear.

**`picking(n)`'s order dependence** (item 361), the same way: a throwaway
instrument logged each `picking(` use's prompts, then reversed every list it
answers. Of 175 uses, 87 answer a prompt, 72 one with two or more options,
and 33 sit in the 44 tests that fail reversed.

**CI's other sittings, run locally**: clippy at `-D warnings` on both crates,
the suite (2,887 passing), the release clone, history and scenario tests, the
`release-checked` stress and fixtures sittings (50 games, seed 12345: 0
errors, 0 panics, 0 turn-limit hits), and the dev GUI's build and tests.

**Re-recorded 2026-11-01 for `card-layer-cleanup`'s fourth PR, the creature types and the fixtures' names**
(`cards/creature-types-plus-fixture-names`, PR #304: fourteen creatures'
printed types, Cerulean Wisps' untap, Moonlace Fixture, the eight misnamed
fixtures settled, and Five-Color Land Fixture dealt in Everywhere's place).
Bull Rush and Zhalfirin Shapecraft join the registry (215 → 217) and two
pooled names change (Moonlace, Everywhere), the pool staying at 124, so both
§3 columns are new baselines. One `close_out.py` sitting against **main**
`021bbc78` (#303's merge): **shipped** `12a73461`.

**Predictions, before any arm ran**:
- `performance` differing at both seat counts with its decks dealt as on
  `main`, since both renamed cards sort into the slots their old names held,
  each game's first divergence one of: a Cerulean Wisps resolving on a tapped
  creature, Thornweald Archer entering under Elvish Warmaster or pumped by it,
  Citanul Hierophants entering under Grumgully, the Generous;
- `stress` differing in every row, its decks redealt by the two new cards;
- instructions per decision within ±1.5%, no engine path changing.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, shipped vs `main`, performance / stress | differ / differ | differ / differ |
| `performance` games diverging of 200, by first divergence | 8: 7 at a Wisps untapping, 1 at the Archer pumped | 22: 19 at a Wisps untapping, 2 at the Hierophants under Grumgully, 1 at the Archer pumped |
| audit, shipped, dispatches agreed, performance / stress | 176,442 / 172,255 | 341,528 / 361,996 |
| instructions / decision, shipped vs `main`, callgrind, the Commander board | | 0.6471 M → 0.6471 M, **+0.01%** |

**Every prediction held.** The divergences were read off both arms' event
dumps, compared line by line on each event's kind, ids and numbers, since a
dump renders a card's name by where it ended and the two arms name two cards
differently; no game differs before its first divergence, so the decks are
dealt alike. **One cost row is a reading**: `stress` Frames/walk at two seats,
10.23 → 12.20, is one game, seed 12520, a 100-turn board stall at 68.75
frames a walk; without it the pool reads 9.75. Bull Rush and Zhalfirin
Shapecraft are each cast once in it, in its first 830 of 7,770 events.

**The two new cards' distortion, measured before registering them**:
200 `stress` games at seed 12345, two seats, the tree before them against
the tree with them.

| | before | after | after, both in every deck |
|---|---:|---:|---:|
| Avg turns | 25.7 | 24.9 | 25.6 |
| Wins by effect | 3 | 2 | 3 |
| Turn limits, errors, panics | 0 | 0 | 0 |

**Reachability**, shipped, `stress`, 200 games with the three newly dealt
cards forced. Resolved, in how many games:

| | 2 seats | 4 seats |
|---|---|---|
| Bull Rush | 161 in 122 (61%) | 95 in 84 (42%) |
| Zhalfirin Shapecraft | 159 in 124 (62%) | 103 in 92 (46%) |
| Five-Color Land Fixture, played | 1,893 in 200 (100%) | 1,251 in 200 (100%) |

**CI's steps, run locally**: clippy at `-D warnings` on both crates, the
suite, the release clone, history and round-trip tests, both fuzz pools,
determinism over three hash seeds, the `release-checked` stress and fixtures
sittings (50 games, 0 errors, 0 panics, 0 turn limits), and the dev GUI's
tests with its fifteen redrawn pictures.

**Copies** (`close_out.py`'s report against `main`): Five-Color Land Fixture
beside Everywhere, whose shape it is by design; Elvish Archers beside
Thornweald Archer and Hill Giant beside War Mammoth, printed cards alike.

**§3 fixture rows, shipped `12a73461`, two seats, 50 games / seed 12345.**

| | performance | stress |
|---|---|---|
| Wins by seat | 20 (40.0%) / 29 (58.0%) | 23 (46.0%) / 25 (50.0%) |
| Wins by effect | 1 | 2 |
| Avg turns | 26.5 | 25.6 |
| Spells cast | 20.7 | 19.9 |
| Lands played | 15.7 | 15.9 |
| Combat w/ atk | 9.7 | 8.4 |
| Creatures died | 7.4 | 5.3 |
| Damage events | 22.5 | 19.2 |
| Total damage | 63.0 | 53.7 |
| Life changes | 15.5 | 13.3 |
| **Layer walks** | **383** | **425** |
| **Board walks** | **217** | **231** |
| **Memo hits** | **49,619** | **60,447** |
| **Layer frames** | **4,033** | **4,411** |
| **Frames/walk** | **10.53** | **10.38** |
| **Dependency checks** | **12** | **13** |
| **Replacement gathers** | **927** | **949** |
| **Restriction queries** | **942** | **962** |
| Mana productions | 67 | 81 |
| Prevention allocations | 0.00 | 0.04 |
| Replacement prompts | 0.42 | 0.36 |
| Max batch depth | 4 | 4 |
| Decisions | 185 | 231 |
| Priority decisions | 66 | 92 |
| Actions reversed | 0.1 | 0.1 |
| Triggers placed | 7.5 | 4.7 |
| Windows past gate | 82.8 | 79.3 |
| Candidate visits | 112.8 | 93.2 |
| Trigger matches | 8.3 | 4.7 |

**Measured 2026-11-01 for `card-layer-cleanup`'s third PR, the move by first printing**
(`cards/cards-by-first-printing`, PR #303: filters as words, every card in its
first printing's set file, `cards::fixtures` and `cards::tokens`, the decklist,
the fingerprints gone and item 358's spellings). No pool changed, so no table is
re-recorded. One `close_out.py` sitting against **main** `5ba2f4a8` (#302's
merge): **engine** `f730a94a`, every code commit.

**Predictions, written before any arm ran**: every gameplay row `IDENTICAL` on
both pools at both seat counts, since every card built the value it built
through the move and item 358's spellings change only atom order across layers
and a recipient the resolution reads as none; instructions a decision within
noise, since no engine path changed.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs main, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 176,116 / 173,542 | 339,764 / 353,021 |
| instructions / decision, callgrind, the budget's board | | 0.6494 M → 0.6498 M, **+0.05%** |
| moved, inclusive, past half a point | | `random_deck` (14.2 K → 7.2 K, −1.1) and an iterator fold inside it (7.0 K, one arm only): an inlining boundary in a function that runs once a game |

Every row inside its prediction, and the audit's counts equal the second PR's
to the dispatch.

**CI's other sittings, run locally**: the release clone, history and scenario
tests pass; the `release-checked` stress and fixtures sittings (50 games, seed
12345) exit clean, 0 errors, 0 panics, 0 turn-limit hits; the dev GUI's tests
and its review boards pass.

**Re-measured 2026-11-01 at the first review round's head** (`f0678ae8`: two
words renamed, Everywhere in `cards::tokens` under the same registered name,
the creature tokens as `TokenDef::creature`, and the five `tdc` decklists),
against the same **main**. Predicted identical again: the renames change no
value, Everywhere's function moved unchanged, and the token commit's cards
were checked equal against a recording the old fingerprint test took before
it, restored for that comparison only; read **IDENTICAL** on both pools at both seat counts, the
audit's counts unchanged, and instructions a decision 0.6495 M → 0.6471 M,
**−0.37%**, the moves the inlining boundaries the second PR's sittings named
(`get_effective_abilities`, `ManaAbilityWindowOffer::read`,
`EffectiveCharacteristics`' drop glue, each in one arm only).

**Measured 2026-10-31 for `card-layer-cleanup`'s second PR, the instruction words**
(`cards/card-instruction-words`: every card-file instruction built by a verb and
recipient word, `RowId::UNASSIGNED`, every reader of a static body taking each
member of its kind, and Platinum Angel as one ability). No pool changed, so no
table is re-recorded. One `close_out.py` sitting against **main** `856aafd1`
(#301's merge): **engine** `0a36c0ad`, every code commit.

**Predictions, written before any arm's output was read**: every gameplay row
`IDENTICAL`, since every card but Platinum Angel fingerprints equal and it is
not pooled; the cost rows unchanged; instructions a decision within ±1%.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs main, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 176,116 / 173,542 | 339,764 / 353,021 |
| instructions / decision, callgrind, the budget's board | | 0.6432 M → 0.6480 M, **+0.75%**; at the final head after the pre-review's fixes (`c8e59d25`) the same, every row above identical |
| inclusive, the replacement gather: `gather` / `apply_replacements` / `prohibition_sweeping` | | 463.2 M → 462.2 M / 616.0 M → 616.0 M / 120.1 M → 121.4 M |
| moved, inclusive: `run_turn_steps` / `advance_turn`; `get_effective_abilities` / `ManaAbilityWindowOffer::read`; `EffectiveCharacteristics`' drop glue | | −8.4 / +8.4; +5.1 / −3.4; between functions, each in one arm only: inlining boundaries |

**The gather, which the readers sit on**: flat. Its reads became iterators over
a static body's members (`Effect::static_members`) where they matched one
shape, and the member index a replacement instance carries is a byte in the
enum tag's padding, so `GameEvent` stays at 80 bytes. Nothing moved past its
prediction.

**CI's other sittings, run locally**: the release clone, history and
scenario tests pass; the `release-checked` stress sitting (50 games, seed
12345) exits clean, 0 errors and 0 panics.

**Re-measured 2026-11-01 at the review round's head** (`f503f3df`: the
words' names, `RowId`'s constructors, main item 359's layer row under its
own clause, and the CR 603.11 fixture), one more `close_out.py` sitting
against the same **main** `856aafd1`.

**Predictions, written before any arm's output was read**: every gameplay
row `IDENTICAL`, since every fingerprint is unchanged and no card writes a
layer change under a member's own clause; instructions a decision within
0.3 points of the first sitting's +0.75%, since the existence check asks
the ability's clause as it did and the group key grows by a byte.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs main, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 176,116 / 173,542 | 339,764 / 353,021 |
| instructions / decision, callgrind, the budget's board | | 0.6434 M → 0.6494 M, **+0.94%**, 0.19 points past the first sitting's |
| inclusive, the replacement gather: `gather` / `apply_replacements` / `prohibition_sweeping` | | 463.4 M → 464.1 M / 615.8 M → 618.2 M / 119.9 M → 121.7 M |
| moved, inclusive, past half a point | | the first sitting's inlining boundaries again, and `run_pass` (+1.1, one arm only) and `compute_as_entering` (−0.6) |

Every row inside its prediction. The audit's counts equal the first
sitting's to the dispatch.

**Measured 2026-10-31 for `card-layer-cleanup`'s first PR, the ability words**
(`cards/card-layer-cleanup`, PR #301: every `AbilityDef` built by a word or
`AbilityDef::new`, the instance lists private, the activated kinds' `Activation`,
and the card fingerprints). No pool changed, so no table is re-recorded. One
`close_out.py` sitting against **main** `f7fa8a4e` (#300's merge): **engine**
`74537953`, every code commit.

**Predictions, before any arm ran**: every gameplay row `IDENTICAL`, the cost
rows unchanged, instructions a decision within ±1%.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs main, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 176,116 / 173,542 | 339,764 / 353,021 |
| instructions / decision, callgrind, the budget's board | | 0.6371 M → 0.6452 M, **+1.28%**; at the final head after the pre-review's fixes (`83f8b080`), 0.6373 M → 0.6462 M, **+1.40%**, every row above identical |
| moved, inclusive: `AbilityDef::tap_for` | | 0.0 → 7.5 K, +1.2 points, new |
| moved, inclusive: `run_pass` / `write_affected` / `apply_resolved` / `perform` | | +0.7 / +0.6 / +0.6 / +0.6 points |
| moved, inclusive: `memcpy` | | +0.6 points |
| moved, inclusive: `get_effective_abilities` / `ManaAbilityWindowOffer::read` | | +5.1 / −3.3 points, each in one arm only: an inlining boundary moved |

**The one move past its prediction**: +1.28% against ±1%, inside the
budget's 2.5 points at identical counters. Two causes, both measured. CR
305.6's ability a land type grants is built in the layer walk, and
`AbilityDef::tap_for` now computes its instances of "target" as every
ability is built (an empty walk), which is the new 1.2 points. And the kind
now carries its `Activation` inline: `AbilityType` grew from 1 byte to 40 and
`AbilityDef` from 616 to 632, read by a throwaway `size_of` probe at both
arms, and every ability copied into a layer frame moves the 16 bytes, which
is the `memcpy` row and the layer pass's. The final head's extra 0.1 point
is `EffectiveCharacteristics`' drop glue, its inclusive share moving between
functions in one arm only: where the compiler inlined it.

**CI's other sittings, run locally**: the release clone, history and
scenario tests pass; the `release-checked` stress sitting (50 games, seed
12345) exits clean.

**Measured 2026-10-30 for the item 6 audit's readiness, part 2**
(`audit/readiness-close`, PR #300: items 352 and 356 with item 22, item 41's
fork test over item 6's state, item 142 reconciled, k as `fuzz_games
--observe`, and the audit's close). No pool changed, so no table is
re-recorded. One `close_out.py` sitting against **main** `b5028f30` (#299's
merge): **engine** `7a2c8ae5`, every code commit. MTG Arena was closed for
every sitting.

**Predictions, before any arm ran** (the PR body): every gameplay row
`IDENTICAL`; `Memo hits` down, `Layer walks` the same or a little lower;
instructions a decision down 10–14%.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs main, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Layer walks`, performance / stress | 395 → 387 / 421 → 413 | 803 → 788 / 955 → 939 |
| `Board walks`, performance / stress | 226 → 219 / 230 → 223 | 447 → 432 / 489 → 473 |
| `Memo hits`, performance / stress | 55,487 → 53,971 / 57,393 → 55,347 | 156,585 → 152,712 / 183,387 → 176,816 |
| `Layer frames`, performance / stress | 4,335 → 4,199 / 4,364 → 4,228 | 13,001 → 12,579 / 14,921 → 14,485 |
| audit, engine, dispatches agreed, performance / stress | 176,116 / 173,542 | 339,764 / 353,021 |
| instructions / decision, callgrind, the budget's board | | 0.7516 M → 0.6392 M, **−14.95%**; at the final head after the pre-review's fixes (`316976f9`), 0.7514 M → 0.6370 M, **−15.23%**, every row above identical |
| moved, inclusive: `gather_sweeping` / `apply_replacements` | | −10.0 / −10.1 points |
| moved, inclusive: `finish_grow` / `__rust_realloc` | | −8.7 / −8.1 points |

**The one move past its prediction**: −14.95% against 10–14%. #299's probe
for item 356 still read a frame for every printed source; by kind, the
gather reads one only for a source filed under the proposal's kind, and
never for a tapland, which is the `Memo hits` and `Layer frames` rows.

**The audited smoke** (`fuzz_games --audit`, 1,000 games at seed 777):
`performance` and `stress` at two seats and four, 0 errors, 0 panics, 0
turn-limit hits, 5.3 million dispatches answered twice and no disagreement.

**Floor 1 and the token board**, five rounds (three on the token board, at
1,000 games) interleaved with `b5028f30` on an idle machine; `codebase-state.md`
item 138 has the table: **15,180 loaded**, from 13,330 in the same sitting,
54.6 µs a decision from 62.8; the token board at 50 a seat 7,840 from 7,030,
still under the floor (item 354). The levers re-ranked: the replacement
gather 7.5% inclusive, from 17.2%.

**k**, three rounds on the Commander board: **0.100**, an observation's 5.52
µs against the engine's 55.27 µs a decision. The observation costs what it
did at #300's design stop (5.7 µs); k rose because the engine got faster.

**The copies the branch made** (`similar_functions.py --against main`):
`replacement_ability_kinds` and `triggered_ability_kinds` are one shape, and
`named_replacement_carriers` and `named_trigger_carriers` one composition.
Kept: each pair reads a different ability body into a different mask, and
one generic over the body and the mask would cost both call sites more than
the ten lines it saves; each doc names its twin.

**Measured 2026-10-29 for the item 6 audit's readiness, part 1**
(`audit/throughput-and-floors`: the ratchet at item 6's close, the census,
the three floors with a token board, the contention read and the levers
re-ranked; `codebase-state.md` items 138 and 143, items 352–355 filed). The
tree item 6 left, `98b7538e`, with this PR's harness and instrument
commits, which move no game: `fuzz_games --tokens` and `--census`, and the
clone instruments counting a decision by the engine's predicates. No pool
changed, so no table is re-recorded. MTG Arena held about 1.5 of the 16 threads through every
sitting.

**The ratchet**, five rounds interleaved with #225's merge `6b6d61e`, floor
1's last reading; seed 12345, 200 games, four seats, one thread, the median
round:

| board | decisions / game, `ui::ask` · reaching the agent | CPU / game | per core-second | µs / decision | `6b6d61e`, same sitting |
|---|---|---:|---:|---:|---|
| `performance`, 60 cards | 359 · 329 | 17.64 ms | 20,350 | 49.1 | 388, 16.28 ms, 23,830, 42.0 µs |
| `performance`, Commander | 480 · 437 | 31.07 ms | 15,450 | 64.7 | 564, 32.99 ms, 17,100, 58.5 µs |
| `stress`, 60 cards | 442 · 398 | 21.27 ms | 20,780 | 48.1 | 548, 21.53 ms, 25,450, 39.3 µs |
| `stress`, Commander | 713 · 629 | 39.73 ms | 17,950 | 55.7 | 912, 48.56 ms, 18,780, 53.2 µs |

**Worse per decision than #225's tree on every board, and why.** #225's is
the last tree CPU time was read on: CI checks floors 2 and 3 (allocations
and bytes) on every push, and each PR's close-out held its instructions per
decision within the budget (0.7530 M at #225, 0.7515 M here, on the budget's
board), but nothing between two readiness passes reads time, and time is
what moved. On the Commander board, 7.2 of the 10.6 points are CL-1's (`0bb30e2d`): its table's
iterator reports no length, so the ordered lists regrow on every call. A
throwaway arm giving it one reads 0.7515 M → 0.7040 M instructions a decision
on the budget's board, counters identical, and 30.93 → 28.70 ms a game over
three rounds (item 352). The rest is the games: 21 cards joined
`performance` (103 → 124), 69 turns a game against 83. Callgrind over the 200
games reads 0.6734 M → 0.6906 M instructions a decision; the CPU rose about
8% more than that.

**Floor 1, by the census** (`fuzz_games --census`, counting every prompt
inside `ManaWindowStop`). 43 of the Commander
board's 480 decisions are windows the stop answers, so 437 reach the agent:
14,070 per core-second on one thread by CPU a game and 13,430 by the wall;
7.08 times the one-thread wall on 16 threads, so **11,900 loaded, 19% room**. #225's tree read 14,100
loaded here by `ui::ask`'s count against its 15,700 of 2026-10-06, so this
sitting reads about 10% low loaded and 4.5% at one thread.

**The contention read** (CPU a game against one worker; wall speed-up):
`performance` 60 cards +42% at 8 workers and +122% at 16, 5.37× and 6.71×;
Commander +36% and +112%, 5.76× and 7.08×. #225's tree reads the same within
three points, so item 6 did not change how the engine scales.

**The token board** (`--tokens N`: N 1/1 Goblins each seat, before the first
turn), `performance` at Commander scale, 200 games, three rounds:

| Goblins a seat | decisions, reaching the agent | turns | µs / decision | one thread, by CPU a game | loaded, by the 16-thread wall | CPU / turn, p50 / p99 |
|---:|---:|---:|---:|---:|---:|---|
| 0 | 437 | 69.1 | 72.6 | 13,780 | 11,630 | 0.44 / 0.76 ms |
| 25 | 292 | 37.2 | 72.0 | 13,880 | 11,580 | 0.57 / 1.11 ms |
| 50 | 189 | 20.4 | 141.0 | 7,090 | 5,700 | 1.47 / 2.76 ms |
| 100 | 185 | 12.3 | 363.8 | 2,750 | 2,020 | 6.32 / 13.68 ms |

Floor 1 fails from 50 a seat: 1.70 M instructions a decision against 0.69 M,
the replacement gather's walk over every permanent 30.5% of them, a
board-wide layer pass under the restriction query's keyword check 13.8%,
CR 614.12's look-ahead 13.7% (item 354). Floors 2 and 3 hold on it. Measured
at #299's review, each alone and three rounds against this tree: a gather
walking only its printed sources reads 5.0% less CPU on the Commander board
and 11.2% less on this one, every game and cost row identical (item 356);
item 352's size hint reads 4.7% less on this one.

**Floors 2 and 3** (item 143's table has the rows): at most 39 allocations
over all 10,675 decisions of the clone test's 24 games (the instruments read
10,268 before this PR) and 36 between turns; 6.6 KB; 1.70–1.83 µs at the
worst checkpoint and 1.87–1.97 at the 20 heaviest decisions, by the median
of five means of 2,000; 4.4–5.6 µs and 8.7 KB on the 8,000 stacked triggers.
The churn board's clone grows with the ids minted, 2.6 → 5.5 KB from 4,000
tokens to 16,000 (item 355). `fork_copies_test` reads 1,815 intervals, 2.34
chunks on average. The probe's instruments are in the tree since this PR:
`clone_bound_test` counts the token board in CI too (14,025 decisions), and
the clone tests' ignored tests time every row above.

**Measured 2026-10-26 for items 61, 62, 63, 134, 330 and 332** (#294,
`batch-legality-and-entry-choices`: an entry's sacrifices and payments
decided as they apply and performed as one event right before the entries,
a granted devour chosen by its creature's controller, devour by a count, a
shockland's 2 life under CR 614.12b, a trigger's filter reading an object as
its event found it, and tribute's opponent; A6e's cleanup PR 5b, item 26
retired). No card moves, so no table is re-recorded. One `close_out.py`
sitting against **main** `384f224` (#293's merge): **engine** `20e8094`,
every item's commit.

**Predictions, before any arm ran** (the design note): both pools identical,
since no registered card reaches a new path, and a single devour entry's
sacrifices stay a window dispatched before its entry performs.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / differ: 2 of 200 games |
| `Memo hits`, `main` → engine, performance / stress | 55,486 → 55,487 / 57,393 → 57,393 | 156,584 → 156,585 / 183,472 → 183,387 |
| `Layer frames`, `main` → engine, performance / stress | 4,336 → 4,335 / 4,365 → 4,364 | 13,003 → 13,001 / 14,929 → 14,921 |
| audit, engine, dispatches agreed, performance / stress | 176,116 / 173,542 | 339,764 / 353,021 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.7446 M → 0.7515 M, **+0.93%** |
| clone floors, held memory and the round trip (CI's release step) | | pass, as `main` |
| audited smoke, engine, 1,000 games at seed 777, performance / stress: errors, panics, turn limits | 0 / 0 | 0 / 0 |

**The prediction missed, in one way, game by game.** Games 83 and 145 of
the stress pool's 200 at four seats diverge, each where Thunder-Thrash
Elder devours a permanent whose own replacement modifies its entry: Master
Biomancer in game 83 (9 counters on `main`, 11 here, its power of 2 added)
and Winding Constrictor in game 145 (3, then 4). On `main` the sacrifice was
performed mid-loop, so the devoured permanent was gone before CR 616.1f
looked again; here nothing performs until phase 1 ends (#293's decision 2,
"every decision is made against the event's one board"), so its effect is
still there and applies. Game 83's divergence reads in the 200-game dump;
game 145, whose dump loses its names to a player eliminated at its end, was
replayed alone at seed 12489 under a 28-turn cap. Whether a devoured
permanent's replacement should still apply was put to the owner, who
confirmed it at #294's review (CR 616.1f, 614.13a). The cost rows move by
those games and by the devour
window's frames.


(#293, `durations-and-control`: a resolution's "for as long as" ended with
its object in every registry and by its control leg, a card switching off
a rule's own action, a change of control announced before the next effect
a resolution writes, the control sweep's view held once, CR 302.6's clock
seeded from the entry turn, and `GainControl` naming who gains control;
A6e's cleanup PR 5, its first half). No card moves and neither pool moved,
so no table is re-recorded. Two `close_out.py` sittings against **main**
`5b57860` (#292's merge): **engine** `70d6919`, every item's commit, and
then `d94532f`, with the pre-review's fixes.

**Predictions, before any arm ran:**
- gameplay identical on both pools at two seats and four, unless a game
  reaches a decision through Ray of Command's steal, now announced before
  its haste is written and its delayed trigger created, each such game
  attributed;
- no registered card writes a "for as long as" from a spell or a stale
  ability, so CR 611.2b's "never starts" moves nothing;
- instructions per decision up a little, the settle before each effect a
  resolution writes being gated on the layer epoch.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress (both sittings) | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Restriction queries`, `main` → engine, performance / stress (both sittings) | 978 → 993 / 929 → 941 | 1,894 → 1,924 / 1,934 → 1,964 |
| `Memo hits`, `main` → engine, performance / stress | 55,460 → 55,486 / 57,261 → 57,393 | 156,468 → 156,584 / 183,182 → 183,472 |
| audit, engine, dispatches agreed, performance / stress | 176,116 / 173,542 | 339,764 / 353,027 |
| instructions / decision, `d94532f` vs `main`, callgrind, the Commander board | | 0.7442 M → 0.7443 M, **+0.02%** (`70d6919`: +0.07%) |
| clone floors, held memory and the round trip (CI's release step) | | pass, as `main` |
| audited smoke, both arms, 1,000 games at seed 777, performance / stress: errors, panics, turn limits | 0 / 0 | 0 / 0 |

The restriction queries are the state-based check asking the new axis of
each member it gathers; the memo hits, the frames those questions and the
per-effect settle read again. Ray of Command's steal is announced before
its haste row now, and no game of either pool moved for it.

**Measured 2026-10-25 for items 291, 296, 326 and 327** (#291,
`one-fact-one-type`: one type each for an object or a player, what an
effect is affecting and which objects an amount counts, a zone statement
out of `Condition`, a player's turns and a spell's cost decisions held
once; A6e's cleanup PR 4). No card moves and neither pool moved, so no
table is re-recorded. Two `close_out.py` sittings against **main**
`655874d` (#290's merge): **engine** `b825d68`, every item's commit, and
then `99c2c96`, with the fix the audited smoke asked for.

**Predictions, before any arm ran** (#291's body):
- the engine arm identical to `main` on both pools at two seats and four,
  every engine-work row and the audit's counts too;
- instructions per decision within ±0.3%;
- the clone floor one allocation under #290's 40, item 326 having removed
  a `Vec` from `GameState`, and held memory 4,234 B a turn;
- `GameEvent` under its 80-byte ceiling.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress (both sittings) | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 176,116 / 173,542 | 339,764 / 353,027 |
| instructions / decision, `99c2c96` vs `main`, callgrind, the Commander board | | 0.7411 M → 0.7438 M, **+0.37%** (`b825d68`: +0.38%) |
| the same, item 291's commits alone (`fd28908`) vs `main` | | 0.7409 M → 0.7435 M, **+0.35%** |
| clone, worst decision (`clone_bound_test`), `main` → `99c2c96` | | 40 → 39 allocations, 6.0 KB, `stress` 777; one fewer in every game |
| held, log and store together (`history_held_test`), `99c2c96` | | 4,234 B a turn, as `main` |
| audited smoke, `99c2c96`, 1,000 games at seed 777, performance / stress: errors, panics, turn limits | 0 / 0 | 0 / 0 |
| the review's arm, `ab7a987` (the zone statement hoisted to every ability's root): gameplay rows; instructions; audited smoke | **IDENTICAL** on both pools and seats; 0 / 0 errors, panics, turn limits | 0.7414 M → 0.7443 M, **+0.39%** |

**The miss: the audited smoke, at the first engine arm.** `stress` at four
seats, seed 1476: Blood Artist dies in the window where Bridge from
Below's owner loses, so the card has left the game when the window is
dispatched. The dispatcher finds no candidate; the audit, asking every
object with its shortcuts off, found Bridge by its frame and triggered its
exile ability. On `main` the zone statement was the intervening "if", asked
where the card is now; item 296's zone gate read the candidate's zone,
which the audit takes from the look-back frame. `99c2c96` asks the
statement beside the intervening "if" again, and the replay agrees with
`main`. The gameplay rows could not see it: the dispatcher never had the
candidate.

**The cost: +0.37%, where the prediction was ±0.3%.** Two sittings read it
within 0.01 point, and a probe arm of item 291's commits alone reads
+0.35%, so the rest of the branch is about +0.02 point. It was not
bisected inside item 291; the budget is 2.5 points. The floor moved as
predicted, the one `Vec` item 326 removed from `GameState`; the byte figure
rounds the same.

**Measured 2026-10-25 for item 328** (#290, `record-existences`: every
record names each object it is about by existence, and a trigger remembers
that existence; A6e's cleanup PR 3b). No card moves and neither pool moved,
so no table is re-recorded. One `close_out.py` sitting against **main**
`c4d7942` (#289's merge): **types** `9b34db7`, the five commits that convert
the records with every reader still asking by id, and **shipped** `3242c64`.

**Predictions, before any arm ran** (#290's body):
- the types arm identical to `main` on both pools at two seats and four,
  every engine-work row too, and the log the same;
- the shipped arm differing on both pools (the plan's row), each first
  divergence at a window where an object a record names moved again in its
  batch; the session's own reading of the batches expected few or none;
- instructions per decision within ±0.3% for the types arm, `GameEvent`
  growing from 72 to 80 bytes and `EventRecord` from 144 to 152;
- the clone floors and held memory as #289 left them.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, types vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, types, dispatches agreed, performance / stress | 176,116 / 173,542 | 339,764 / 353,027 |
| gameplay rows, shipped vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, shipped, dispatches agreed, performance / stress | 176,116 / 173,542 | 339,764 / 353,027 |
| instructions / decision, types vs `main`, callgrind, the Commander board | | 0.7442 M → 0.7412 M, **−0.40%** |
| clone, worst decision (`clone_bound_test`), `main` → shipped | | 40 allocations, 6.4 KB, as `main` |
| held, log and store together (`history_held_test`), `main` → shipped | | 4,234 B a turn, as `main` |
| audited smoke, shipped, 1,000 games at seed 777, performance / stress: errors, panics, turn limits | 0 / 0 | 0 / 0 |

**Neither pool moved, where the plan's row predicted both.** A record and a
later move of its object share a window only inside one batch, and no
registered card's batches put them there: a cost's tap and its sacrifice
are each their own action, the declarations are unbatched, and a rider runs
as its own batch. The one shape in the tree is a state-based check that
removes a creature's counters and kills it (CR 704.8), and the only
registered removal trigger is Protean Hydra's on itself, whose ability is
gone once the check kills it. #290's fixture puts a removal trigger naming
the creature on that board.

**The cost: −0.40%, where the bound was ±0.3%.** The types arm adds an
existence lookup to each emission and 8 bytes to each record and removes no
work, so the cheaper reading is not explained; it was not probed, since a
cost below the prediction is inside the budget. A clone mid-batch
copies the window's records, so one entering-attacker prompt went from 6.3
to 6.4 KB; the worst decision's figure is unchanged. The held reading is
the history's rows, which hold no record.

**Re-recorded 2026-10-25 for item 317** (#289, `trigger-matcher-merges`:
the trigger matcher's facts each written once, items 247, 301, 302, 304,
309, 315 and 319–321, and item 317 as its last commit; A6e's cleanup PR 3).
No card moves, and item 317 moves both pools, so both §3 columns are new
baselines. One `close_out.py` sitting against **main** `1e7b6f9` (#288's
merge): **merges** `f762a2f`, every commit before item 317, and **shipped**
`74d4c6b`.

**Predictions, before any arm ran** (#289's body):
- the merges arm identical to `main` on both pools at two seats and four,
  every engine-work row too, since nothing changes what is matched or asked;
- the shipped arm differing on both pools, each move at a dropped order
  prompt for one ability's agreeing triggers that target, Blood Artist's;
- instructions per decision within ±0.3% for the merges arm;
- the clone floors and held memory as #288 left them.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, merges vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, merges, dispatches agreed, performance / stress | 175,509 / 173,877 | 337,915 / 353,342 |
| gameplay rows, shipped vs `main`, performance / stress | differ / differ | differ / differ |
| audit, shipped, dispatches agreed, performance / stress | 176,116 / 173,542 | 339,764 / 353,027 |
| shipped vs merges, 100 games at seed 4242: games diverging, each first at a dropped prompt, performance / stress | 4 / 4 | 16 / 9 |
| instructions / decision, merges vs `main`, callgrind, the Commander board | | 0.7405 M → 0.7346 M, **−0.79%** |
| the same, `main` with only `battlefield_ids_ordered`'s sort unstable | | 0.7404 M → 0.7338 M, **−0.90%** |
| clone, worst decision (`clone_bound_test`), `main` → merges | | 40 allocations, 6.5 → 6.4 KB |
| held, log and store together (`history_held_test`), merges | | 4,265 B a turn, as #288 |
| audited smoke, shipped, 1,000 games at seed 777, performance / stress: errors, panics, turn limits | 0 / 0 | 0 / 0 |

**The miss: −0.79% where ±0.3% was the bound, and one change is all of
it.** Self costs did not reconcile (inlining moves them between callers), so
a throwaway arm of `main` changed one line, row 13's: `in_timestamp_order`
sorts the battlefield with `sort_unstable_by_key`, which keys that never tie
allow, where `battlefield_ids_ordered` ran a stable sort, eight times a
state-based sweep. That arm alone reads −0.90%, gameplay identical, so the
rest of the merges is about +0.1 point, the reading's spread between
sittings. **The 0.1 KB** at the worst decision is the three `left_at` fields
item 321 removed, 16 bytes a delayed trigger and a remembered object.

**Item 317's moves, game by game.** The shipped and merges binaries dumped
100 games of each board at seed 4242, compared line by line as each line's
kind and the objects it names (a dump renders names at the game's end, by
where each card ended, so a later divergence renames an early line). 33 of
400 diverge, and every one first differs at the shipped arm's `NotAsked:
OrderTriggers` note where the merges arm asked: Blood Artist's in 17, a card
the dump cannot name, having ended in a hidden zone, in 15, and two
Flickerwisps' targeted entries in one. The random agent answered that prompt
from the RNG, so each game moves from there.

**§3 fixture rows, shipped `74d4c6b`, two seats, 50 games / seed 12345.**

| | performance | stress |
|---|---|---|
| Wins by seat | 20 (40.0%) / 29 (58.0%) | 23 (46.0%) / 26 (52.0%) |
| Wins by effect | 1 | 1 |
| Avg turns | 26.5 | 24.2 |
| Spells cast | 20.7 | 19.5 |
| Lands played | 15.7 | 14.9 |
| Combat w/ atk | 9.7 | 8.3 |
| Creatures died | 7.4 | 4.2 |
| Damage events | 22.5 | 19.0 |
| Total damage | 63.0 | 54.8 |
| Life changes | 15.5 | 15.9 |
| **Layer walks** | **390** | **423** |
| **Board walks** | **225** | **226** |
| **Memo hits** | **51,083** | **53,636** |
| **Layer frames** | **4,171** | **4,240** |
| **Frames/walk** | **10.69** | **10.03** |
| **Dependency checks** | **12** | **17** |
| **Replacement gathers** | **927** | **877** |
| **Restriction queries** | **929** | **879** |
| Mana productions | 67 | 70 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.42 | 1.84 |
| Max batch depth | 4 | 5 |
| Decisions | 185 | 200 |
| Priority decisions | 66 | 78 |
| Actions reversed | 0.1 | 0.1 |
| Triggers placed | 7.5 | 7.3 |
| Windows past gate | 82.8 | 87.6 |
| Candidate visits | 112.8 | 116.4 |
| Trigger matches | 8.3 | 6.7 |

**Measured 2026-10-24 for item 137** (#288, `resolution-context-rider`:
`ResolutionContext`'s two rider numbers one optional `ReplacedEvent`, and the
sweep of its literals; A6e's cleanup PR 2). No card moves, so no table is
re-recorded. Two `close_out.py` sittings against **main** `a0e4c51` (#287's
merge): **rider** `8811d91`, the first push's struct, and **event** `8087b3b`,
the enum the review asked for, the branch's last engine commit.

**Predictions, before any arm ran:**
- every game identical on both pools at two seats and four, and the
  engine-work rows identical, since no prompt, event or draw changes;
- instructions per decision within ±0.3%: the context shrinks by 8 bytes, on
  no hot path;
- the clone floors and held memory as #287 left them, since the context is
  not held on `GameState`.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, rider and event vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, rider and event, dispatches agreed, performance / stress | 175,509 / 173,877 | 337,915 / 353,342 |
| instructions / decision, callgrind, the Commander board, rider | | 0.7441 M → 0.7412 M, **−0.39%** |
| the same, event | | 0.7435 M → 0.7409 M, **−0.34%** |
| clone, worst decision (`clone_bound_test`) | | 40 allocations, 6.5 KB, as #287 |
| held, log and store together (`history_held_test`) | | 4,265 B a turn, as #287 |

**The miss: −0.39% and −0.34% where ±0.3% was the bound, and it is
inlining.** Callgrind's self cost per function, arm against arm: the
castability and mana cluster (`oracle::mana_helpers`, `mana_supply` and
`characteristics`, with `prohibition_sweeping`) reads −30.8 M of the total
−27.6 M at the first sitting and −30.3 M of −24.5 M at the second, the rest
scattered. In it `controls`, `mana_production_of` and
`can_begin_to_cast` are inlined into `activatable_abilities_with`,
`can_cast_with` and `ManaSupply::read`: the functions #278's +0.55% was read
off, moving back. None of them is code this PR changes, and the rider path is
flat (`resolve_riders`, 151,286 → 151,284 instructions over the 20 games). Not
chased. `main` itself read 0.7441 M at the first sitting and 0.7435 M at the
second, one commit built twice, so the reading moves about 0.1% between
sittings.

**Measured 2026-10-24 for 1d** (#287, `concept-census-and-register`: the
census of the fields the game holds, its register and gate, and
`ObjectInformation::Characteristics` naming its moment; A6e's cleanup PR 1d).
No card moves, so no table is re-recorded. Three `close_out.py` sittings
against **main** `e4779a0` (#286's merge); **leaves** `3fd18d1` is the
branch's last engine commit.

**Predictions, before any arm ran:**
- every game identical on both pools at two seats and four, and the
  engine-work rows identical, since no registered card reaches a leaf whose
  answer the moment changes and no prompt changes;
- instructions per decision within ±0.3%;
- the clone floors and held memory as #285 left them.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, leaves vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, leaves, dispatches agreed, performance / stress | 175,509 / 173,877 | 337,915 / 353,342 |
| instructions / decision, callgrind, the Commander board | | 0.7428 M → 0.7437 M, **+0.13%** |
| clone, worst decision (`clone_bound_test`) | | 40 allocations, 6.5 KB, as #285 |
| held, log and store together (`history_held_test`) | | 4,265 B a turn, as #285 |

**The first sitting missed, and callgrind's self cost per function said
where.** It read +1.18%, all of it in `object_filter::answer_or_refuse` on
the layer walk's path. The arm's moment tag grew `ObjectInformation` from 24
bytes to 40, the evaluator passed it by value through every `And`, `Or` and
`Not`, and every call matched `lki()` and built the environments of two
closures that only a few leaves read. Passed by reference: +0.61%. The leaf
helpers as functions, called only by the leaves that ask: +0.13%, the
reading above.

**Measured 2026-10-24 for item 318** (#285, `last-known-information-store`:
one LKI store keyed by existence, the keepers' lists and the second captures
gone, the four view types folded into `ObjectInformation`; A6e's cleanup PR
1b). No card moves, so no table is re-recorded. One `close_out.py` sitting
against **main** `0e599b9` (#284's merge); **store** `3cc52da` is the branch's
last commit.

**Predictions, written in `triggers-architecture.md` §3.11 before the build:**
- every game identical on both pools at two seats and four, and the
  engine-work rows identical but Memo hits, lower by `pay_costs`' captures,
  0.4 to 1.6 a game;
- instructions per decision within ±0.3%;
- the clone floors at 40 allocations, or 39, at the worst four-seat decision,
  bytes within 0.1 KB; held memory about 4,200 B a turn.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, store vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Layer walks`, performance / stress | 394 → 394 / 422 → 422 | 798 → 798 / 955 → 954 |
| `Memo hits`, performance / stress | 55,202 → 55,201 / 57,393 → 57,392 | 155,049 → 155,048 / 183,270 → 183,269 |
| audit, store, dispatches agreed, performance / stress | 175,509 / 173,877 | 337,915 / 353,342 |
| instructions / decision, callgrind, the Commander board | | 0.7438 M → 0.7430 M, **−0.12%** |
| clone, worst decision (`clone_bound_test`; two seats from its two-seat copy) | 28 → 29 allocations, 3.2 KB | 39 → 40 allocations, 6.4 → 6.5 KB |
| held, log and store together (`history_held_test`) | | 4,043 → 4,265 B a turn |

**The one move beyond the Memo hits: a layer walk at four seats in `stress`.**
`pay_costs` framed the source before every cost that could move it, and in
two cases of three the cost moved something else (the probe: 53 of 79 at two
seats in `performance`). A frame taken and never used can be a memo miss,
whose walk goes with it. The clone's extra allocation is the id table's outer
vector (decision 2).

**Measured 2026-10-22 for item 185** (#278: the record of each question not
asked, every forced prompt decided in `ui/ask.rs`, the shortcuts' audits; the
item 6 audit's pass 5). No card moves, so no table is re-recorded. One
`close_out.py` sitting against **main** `1767fcd` (#277's merge); **engine**
`ab46f12` is the last engine commit, after the review's fixes. The first
sitting, on `1fa2f8f` before them, read the same rows and +0.50%.

**Predictions, before any arm ran** (#278's body):
- every row, gameplay and cost, identical on both pools at two seats and four,
  since the record takes no `EventId` and the audits' reads restore what they
  touch;
- instructions per decision +0.0% to +0.3%.

| | 2 seats | 4 seats |
|---|---|---|
| every counter row, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 175,509 / 173,877 | 337,915 / 353,342 |
| instructions / decision, callgrind, the Commander board | | 0.7392 M → 0.7433 M, **+0.55%** |
| audited smoke, 1,000 games at seed 777, performance / stress: errors, panics, turn limits | 0 / 0 | 0 / 0 |

**The one move nobody predicted: +0.55% where +0.3% was the ceiling.** Read off
the first sitting's callgrind profiles, inclusive: the PR's own work is about
5 M of its 35 M (the two ask helpers, the notes, the cost sweep's switch),
about 0.07%; the review's fix adds a mark per priority action for a reversal
to return to, the other 0.05%. Nearly all the rest is `activatable_abilities_with`, +55 M, code the PR
does not touch: `mana_production_of` is inlined into it on the engine arm, and
`controls` stopped being inlined (12 M → 102 M inclusive). An inlining shift,
inside §3.1's 2.5-point budget, so not chased.

The audited smoke ran every new audit (the three gates, the control sweep,
the castability fold) on 4,000 games beside the dispatcher's, and none fired.

**Re-recorded 2026-10-22 for TR-7** (#269: the persist loop). Grumgully,
the Generous, Wingrattle Scarecrow and Viscera Seer join the registry
(212 → 215) and the first two the pool (122 → 124), so both §3 columns are
new baselines. One `close_out.py` sitting against **main** `f2955a3` (#268's
merge). **engine** `c97090e` is every code commit with the three cards
unregistered, a throwaway commit; **shipped** is `02e4e5d`.

**Predictions, before any arm ran** (`triggers-architecture.md` §12, TR-7):
- the engine arm identical to `main` on both pools at two seats and four,
  since no fuzz seat takes the ordering decorator;
- instructions per decision within ±0.3%;
- the shipped arm differing on both pools, since every seed builds new decks.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 170,640 / 166,023 | 342,562 / 355,499 |
| gameplay rows, shipped vs `main`, performance / stress | differ / differ | differ / differ |
| audit, shipped, dispatches agreed, performance / stress | 175,509 / 173,877 | 337,915 / 353,342 |
| `stress` avg turns, `main` → shipped, 200 games | 24.3 → 25.7 | 49.6 → 49.6 |
| `stress` avg turns, shipped, unforced → Viscera Seer forced | 25.7 → 27.2 | 49.6 → 51.4 |
| `stress` creatures died, shipped, unforced → Viscera Seer forced | 4.7 → 6.1 | 10.5 → 12.4 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.6713 M → 0.6695 M, **−0.28%** |

**Every prediction held.** The engine arm's −0.28% is code no fuzz seat runs,
inside the ±0.3% a code-only change reads. Viscera Seer's distortion, forced
into every `stress` deck: games run 1.5 turns longer at two seats and 1.8 at
four, and 30% and 18% more creatures die, since the agent sacrifices its own.
It is registered and not pooled (the owner, at #269's review), so
`performance` never deals it. Grumgully and the Scarecrow ask the agent
nothing; with the three registered, unforced `stress` games ran 1.4 turns
longer at two seats and no longer at four.

**Reachability**, shipped, `stress` (the Seer is unpooled), 200 games with the
four loop cards forced together. Resolved, in how many games:

| | 2 seats | 4 seats |
|---|---|---|
| Grumgully, the Generous | 125 in 98 (49%) | 86 in 83 (42%) |
| Wingrattle Scarecrow | 140 in 112 (56%) | 86 in 81 (40%) |
| Viscera Seer | 151 in 118 (59%) | 74 in 73 (36%) |
| Blood Artist | 129 in 98 (49%) | 88 in 82 (41%) |

The same games under `--audit`: no error, no panic, every dispatch agreed
(173,381 and 351,415), and every game finished, so the agent stopped
whatever loop it started. No row counts the Seer's activations, so how often
the loop itself ran is not read here; its tests play it whole.

**Memory.** The release clone tests and `history_held_test` pass; the worst
decision of the printed games clones at 39 allocations and 6.3 KB, against
floors of 64 and 128 KB.

**CI's steps, run locally**: clippy at `-D warnings` on both crates, the
suite's 2,748 tests, the release clone and round-trip tests, both fuzz pools,
the checked `stress` run, determinism over three hash seeds, and the dev
GUI's build, clippy, tests and pictures, all passing.

**Copies** (`close_out.py`'s report against `main`): no near-copies. One
composition, `AutoOrderTriggers::choose_ordering` beside `AutoPayer`'s: one
prompt kind answered and the rest passed down, the decorators' shape.

**§3 fixture rows, shipped `02e4e5d`, two seats, 50 games / seed 12345.**

| | performance | stress |
|---|---|---|
| Wins by seat | 20 (40.0%) / 29 (58.0%) | 23 (46.0%) / 26 (52.0%) |
| Wins by effect | 1 | 1 |
| Avg turns | 26.6 | 24.2 |
| Spells cast | 20.8 | 19.5 |
| Lands played | 15.8 | 14.9 |
| Combat w/ atk | 9.7 | 8.3 |
| Creatures died | 7.4 | 4.2 |
| Damage events | 22.6 | 19.0 |
| Total damage | 63.2 | 54.8 |
| Life changes | 15.6 | 15.9 |
| **Layer walks** | **391** | **422** |
| **Board walks** | **225** | **226** |
| **Memo hits** | **51,343** | **53,607** |
| **Layer frames** | **4,192** | **4,227** |
| **Frames/walk** | **10.71** | **10.02** |
| **Dependency checks** | **12** | **17** |
| **Replacement gathers** | **931** | **877** |
| **Restriction queries** | **933** | **879** |
| Mana productions | 68 | 70 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.42 | 1.84 |
| Max batch depth | 4 | 5 |
| Decisions | 186 | 200 |
| Priority decisions | 67 | 78 |
| Actions reversed | 0.1 | 0.1 |
| Triggers placed | 7.6 | 7.3 |
| Windows past gate | 83.6 | 87.6 |
| Candidate visits | 113.8 | 116.4 |
| Trigger matches | 8.4 | 6.7 |

**Re-recorded 2026-10-21 for TR-6** (#268: state triggers, the draw, and
the rule-owned arm). Emperor Crocodile joins the registry and the pool (211 →
212 registered, 121 → 122 pooled), so both §3 columns are new baselines. One
`close_out.py` sitting against **main** `ccab756` (#267's merge). **engine**
`2984293` is every engine commit with the Crocodile unregistered; **shipped**
is `9586ac2`.

**Predictions, before any arm ran** (`triggers-architecture.md` §11's table):
- the engine arm identical to `main` on both pools at two seats and four,
  since no registered card has a state trigger and both of the engine's
  counts keep their numbers;
- instructions per decision within ±0.3%: a state check at each outermost
  dispatch and placement pass, a mask test over the trigger sources when
  none is filed under the board-state kind;
- the shipped arm moving every game, since every seed builds new decks.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 170,344 / 180,970 | 344,016 / 364,613 |
| gameplay rows, shipped vs `main`, performance / stress | differ / differ | differ / differ |
| audit, shipped, dispatches agreed, performance / stress | 170,640 / 166,023 | 342,562 / 355,499 |
| `stress` avg turns, `main` → shipped, 200 games | 26.2 → 24.3 | 50.9 → 49.6 |
| `performance` avg turns, `main` → shipped, 200 games | 27.3 → 27.4 | 52.1 → 51.8 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.7644 M → 0.7662 M, **+0.24%** |
| the same, second sitting, after the review's code | | 0.7643 M → 0.7666 M, **+0.30%** |

**Every prediction held**, the second sitting at the edge of its ±0.3%.
That sitting ran on the review's code, against a throwaway engine arm
(`7d098ad`, the review's tree with the Crocodile unregistered) and
shipped `03a8e8c`. The engine arm was IDENTICAL again on both pools at two
seats and four, so "each [permanent]" reaching every primitive moved no
game. The state check after every dispatch, not only the outermost, cost
0.06 points and moved `Memo hits` alone. The audit asked every state check again over
every object that may trigger, and agreed throughout. Emperor Crocodile's
distortion: `stress` games run about two turns shorter at two seats and one
at four, and no game ends differently in kind. It has no agent choice, so it
is pooled and its distortion reported.

**Reachability**, shipped, 200 games forced: Emperor Crocodile cast 141 times
in 109 games at two seats (54%) and 94 in 87 at four (44%).

**Memory.** The release clone tests and `history_held_test` pass; the worst
decision of the printed games clones at 36 allocations and 6.1 KB.

**CI's steps, run locally**: clippy at `-D warnings`, the release tests, both
fuzz pools, the checked `stress` run, determinism over three hash seeds, and
the dev GUI's build, clippy, tests and pictures, all passing.

**Copies** (`close_out.py`'s report against `main`): one near-copy, the state
trigger's trace record beside the matcher's (0.70), which is it without a
record. The compositions are the state check reusing the gate's legs and the
audit's shape, by design.

**§3 fixture rows, shipped `03a8e8c` (the review's tree), two seats, 50 games / seed 12345.**

| | performance | stress |
|---|---|---|
| Wins by seat | 24 (48.0%) / 25 (50.0%) | 24 (48.0%) / 25 (50.0%) |
| Wins by effect | 1 | 1 |
| Avg turns | 26.4 | 22.9 |
| Spells cast | 20.5 | 18.3 |
| Lands played | 15.6 | 14.2 |
| Combat w/ atk | 9.8 | 7.5 |
| Creatures died | 7.2 | 4.4 |
| Damage events | 22.7 | 17.0 |
| Total damage | 62.2 | 48.8 |
| Life changes | 16.1 | 12.9 |
| **Layer walks** | **367** | **375** |
| **Board walks** | **206** | **209** |
| **Memo hits** | **49,044** | **49,193** |
| **Layer frames** | **3,632** | **3,721** |
| **Frames/walk** | **9.89** | **9.92** |
| **Dependency checks** | **4** | **17** |
| **Replacement gathers** | **914** | **823** |
| **Restriction queries** | **916** | **825** |
| Mana productions | 63 | 69 |
| Prevention allocations | 0.00 | 0.02 |
| Replacement prompts | 0.00 | 0.64 |
| Max batch depth | 4 | 5 |
| Decisions | 174 | 198 |
| Priority decisions | 64 | 79 |
| Actions reversed | 0.0 | 0.1 |
| Triggers placed | 6.6 | 5.4 |
| Windows past gate | 62.4 | 58.0 |
| Candidate visits | 83.7 | 76.7 |
| Trigger matches | 7.2 | 5.2 |

**Re-recorded 2026-10-21 for CL-1** (#267: the board and the stack shared
between forks, B10's build). No pool change, so no new baselines: one
`close_out.py` sitting against **main** `906dbb0` (#266's merge), **engine**
`7299533`.

**Predictions** (`clone-architecture.md` §4, before any arm ran): gameplay
rows identical on both pools at two seats and four, since no rule reads the
change; instructions per decision within ±2.5 points; floors 2 and 3 at 34
allocations and 12.1 KB between turns, 37 and 12.2 KB at every decision.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 170,344 / 180,970 | 344,016 / 364,613 |
| instructions / decision, callgrind, the budget's board | | 0.7648 M → 0.7644 M, **−0.05%** |

**Every prediction held.** Floors 2 and 3 are read at every decision now
(decision 6): 37 allocations and 6.7 KB at worst over `clone_bound_test`'s
10,253 decisions, 34 and 6.0 KB between turns, and 1.8 µs at the worst
checkpoint by the means method (three runs: 1.75, 1.69, 1.73). On
`clone_fixture_test`'s boards: 14 allocations, 8.7 KB and 4.5–4.7 µs at
8,000 stacked triggers, and 1.5 KB after 4,000 tokens came and went. A fork
copies 2.45 chunks between decisions on average (`fork_copies_test`). Bytes
read under the prediction, which priced the memo and the object store as
hash tables. The checked sitting (release with debug assertions, 50 `stress`
games at two seats and four) played the arrivals list's debug walks with no
error and no panic. The copies the branch made: the arrivals list's
existence test, merged onto `GameState::find`; `create_in_zone` and
`create_tokens` both read `is_token` beside `add_object`, one to note a
token's arrival and one to make it, so kept.

**Floors 2 and 3 re-read 2026-10-21 for B10's design**, on #265's tree
(`b86c59c1`), before anything else was measured: the board still carried
TR-5d's readings, and TR-5g's own run (53 allocations, 90.6 KB) had not
reached it.

- **Allocations and bytes**, `cargo test --release --test clone_bound_test --
  --nocapture`, exact over 188 checkpoints: at most **53** allocations
  (`performance` 12353 at turn 40; its end reads 50) and **90.8 KB**
  (`stress` 12351 under Teferi's clause, turn 80).
- **Time**, a scratchpad probe replaying the same 24 games under the System
  allocator, at each checkpoint the median of five means of 2,000
  clone-and-drops. The worst checkpoint of each of three runs read 6.91, 6.93
  and 8.10 µs; the 8.10 was `stress` 12351 under the clause at turn 60, which
  read 6.61 in the next run, so two more runs were taken: 7.44 and 7.50. The
  median checkpoint read 5.1–5.2 µs in every run. The board takes 8.1, the
  worst. The same method read #225's tree at 8.9–9.5 µs on 2026-10-14.

**Re-recorded 2026-10-20 for TR-5g** (#264: the multiplier, tokens and
scry). Panharmonicon joins the registry and the pool (210 → 211 registered,
120 → 121 pooled), so both §3 columns are new baselines. Two `close_out.py`
sittings against **main** `477e5e4` (#263's merge), the second after review
fixed the model pass's four defects; this block is the first's, with the
second's where it differs. **engine** `97d740ea` and then `9b4a8607`, every
engine commit with Panharmonicon unregistered, throwaway commits cut for the
sittings and never pushed; **shipped** `f42667c` and then `3089fda`. Panharmonicon's
stress distortion was read first, registered and unpooled against the
engine arm, as the brief asked before pooling.

**Predictions, before any arm of the sitting ran** (the PR body): engine
identical to `main` everywhere, within ±0.3% instructions per decision;
shipped moving every game, since every seed builds new decks, its stress
distortion small; the clone
floors as before on the same board.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, dispatches agreed, performance / stress | 176,057 / 171,731 | 339,366 / 358,393 |
| gameplay rows, shipped vs `main`, performance / stress | differ / differ | differ / differ |
| audit, shipped, dispatches agreed, performance / stress | 170,344 / 180,970 | 344,016 / 364,613 |
| `stress` avg turns, engine → registered, 400 games, seeds 12345 / 777 | 25.2 → 25.4 / 27.2 → 26.1 | 50.1 → 50.7 / 51.7 → 50.6 |
| `stress` triggers placed a game, engine → registered, the same games | 3.9 → 4.5 / 5.1 → 4.5 | 12.0 → 11.7 / 13.0 → 12.4 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.7932 M → 0.7949 M, **+0.21%** |
| the same, second sitting, after the review's code | | 0.7935 M → 0.7949 M, **+0.18%** |
| shipped before vs after the review, outside timing, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |

**Every prediction held but the clone floor's.** The budget is read at
identical counters, which the engine arm has: +0.21%, one set check per
window that triggered and a kind for `TokenCreated` and `Scried`. The
distortion moves average turns by about one either way and leaves the
outcomes the same in kind; the triggers placed move both ways because the
decks change.

**Reachability**, shipped, 200 games forced: Panharmonicon cast 158 times
in 108 games at two seats (54%) and 104 in 90 at four (45%).

**The 1,000-game audited smoke** (seed 777, both pools, both seat counts),
shipped: 0 errors, 0 panics and 0 turn-limit games everywhere, every
dispatch agreed (864,914 / 911,703 at two seats, 1,691,489 / 1,845,268 at
four).

**Memory.** `history_held_test` reads 3,877 B a turn over 1,625 turns, every
game together, against TR-5d's 3,923. **The release clone test fails on
shipped**, the one prediction that did not hold: `performance` 12353 at four
seats, a new game since the pool grew, ends with 31 Sphere Grid triggers waiting,
queued in the combat damage step whose state-based check ended the game, at
one allocation each (a pending trigger's binding keeps its events in a
`Vec`): 82 allocations and 63 KB against 64 and 128. A provider that clones
at every prompt of the same game reads 68 and 77 at two trigger-ordering
prompts mid-turn, so the board passes floor 2's proxy at a decision and not
only at the end. No multiplier is on the battlefield; it is the batch of
triggers mid-turn `roadmap-v2.md` B10 names, which the between-turns
checkpoints had not dealt before. **At review** (the owner): a finished game
drops its waiting triggers (CR 104.1), so the checkpoint reads the board,
50 allocations and 49.5 KB, the worst reading 53 at 12353's turn 40 and the
largest 90.6 KB; the per-object costs went to `codebase-state.md` item 183,
and B10's design moved up to right after TR-5g.

**Copies** (`close_out.py`'s report against `main`, and the model pass,
`plans/references/duplicate-inventory.md` §3.10): the report's twelve
compositions are the candidate building `find_trigger_matches` was split into beside
the audit's deliberate re-derivation, and two merges (a match's arm, a
functioning static ability). The model pass named four defects in the
branch's new code, fixed at review, and four merges; the shipped arm before
and after them plays the same games.

**§3 fixture rows, shipped `f42667c`, two seats, 50 games / seed 12345.**

| | performance | stress |
|---|---|---|
| Wins by seat | 25 (50.0%) / 25 (50.0%) | 28 (56.0%) / 21 (42.0%) |
| Wins by effect | 0 | 1 |
| Avg turns | 25.1 | 26.0 |
| Spells cast | 20.2 | 19.9 |
| Lands played | 15.0 | 15.7 |
| Combat w/ atk | 9.1 | 8.7 |
| Creatures died | 6.9 | 4.9 |
| Damage events | 21.5 | 19.4 |
| Total damage | 59.2 | 53.8 |
| Life changes | 15.3 | 14.2 |
| **Layer walks** | **367** | **414** |
| **Board walks** | **206** | **223** |
| **Memo hits** | **44,921** | **61,415** |
| **Layer frames** | **3,475** | **4,107** |
| **Frames/walk** | **9.47** | **9.92** |
| **Dependency checks** | **3** | **13** |
| **Replacement gathers** | **867** | **960** |
| **Restriction queries** | **869** | **962** |
| Mana productions | 63 | 78 |
| Prevention allocations | 0.00 | 0.02 |
| Replacement prompts | 0.14 | 0.44 |
| Max batch depth | 4 | 5 |
| Decisions | 172 | 225 |
| Priority decisions | 64 | 90 |
| Actions reversed | 0.0 | 0.0 |
| Triggers placed | 6.3 | 4.4 |
| Windows past gate | 58.4 | 61.5 |
| Candidate visits | 87.9 | 80.6 |
| Trigger matches | 7.0 | 4.3 |

**Re-recorded 2026-10-20 for TR-5d** (#263: prevention and excess damage;
items 16, 275, 289 and 290). Selfless Squire and Goblin Negotiation join
the registry and the pool (208 → 210 registered, 118 → 120 pooled), so both
§3 columns are new baselines. Two `close_out.py` sittings against **main**
`185d4d9` (#262's merge), the second after review added items 289 and 290
and Goblin Negotiation; this block is the second's, which read the first's
engine numbers again. Three arms beside `main`, because item 275 drops a
prompt: **pre275** `55c5f81`, every engine commit with item 275's two
comparisons reverted, and **engine** `266f1b8`, every engine commit, both
with the two cards unregistered, throwaway commits cut for the sitting and
never pushed; and **shipped** `5a657f6`.

**Predictions, before any arm ran** (the PR body): pre275 identical to
`main` everywhere; engine moved only by games where Protean Hydra's delayed
triggers fire together; instructions per decision within +0.2%; shipped
moving every dealt game, its stress distortion small; a history row 104 →
112 bytes, the clone floors still.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, pre275 vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Memo hits`, `main` → pre275, performance / stress | 50,783 → 50,810 / 52,577 → 52,595 | 156,560 → 156,623 / 170,239 → 170,289 |
| audit, pre275, dispatches agreed, performance / stress | 171,563 / 160,706 | 340,483 / 346,229 |
| gameplay rows, engine vs `main`, performance / stress | differ (item 275) / differ | differ / differ |
| audit, engine, dispatches agreed, performance / stress | 171,456 / 161,282 | 339,668 / 345,702 |
| audit, shipped, dispatches agreed, performance / stress | 176,057 / 171,731 | 339,366 / 358,393 |
| `stress` avg turns, engine → shipped, 200 games | 23.6 → 24.9 | 48.5 → 50.0 |
| `stress` avg turns, engine → shipped, 400 games, seeds 12345 / 777 | 24.5 → 25.2 / 26.7 → 27.2 | 49.1 → 50.1 / 51.4 → 51.7 |
| instructions / decision, pre275 vs `main`, callgrind, the Commander board | | 0.7481 M → 0.7491 M, **+0.13%** |
| instructions / decision, engine vs `main`, the same board (first sitting) | | 0.7483 M → 0.7520 M, +0.50%, over moved games |

**Every prediction held, the budget read where the counters agree.** The
budget is read at identical counters, which only pre275 has: +0.13% in both
sittings, the lethal amounts taken per damage batch, and `Memo hits` rising
by the walks they ask. Items 289 and 290 moved no game: pre275 and engine
read the first sitting's numbers again. The engine arm's +0.50% is over
other games, since item 275 moves the callgrind board's own (74.3 → 73.5
turns, 494 → 491 decisions). Game by game, 5 of 200 `performance` games at
two seats diverge between pre275 and engine, each after Protean Hydra's
delayed triggers fired together. In two, the first differing event is
their order. In the other three, the first differing event is later, since
a prompt leaves no event of its own (dumps repeat byte for byte across runs
and hash seeds).

**Reachability**, shipped, 200 games forced: Selfless Squire cast 184 times
in 124 games at two seats and 110 in 91 at four; Goblin Negotiation 173 in
121 and 95 in 87.

**The two cards lengthen `stress` games a little**, by up to 1.5 turns at
four seats and under one at two, across three readings.

**The 1,000-game audited smoke** (seed 777, both pools, both seat counts),
shipped: 0 errors and 0 panics everywhere, every dispatch agreed (1,031,920
/ 923,703 at two seats, 1,717,545 / 1,908,254 at four). Two `stress` games
hit the turn limit, seed 810 at two seats and 1238 at four, both the Words
of Worship standoff recorded before. One `performance` two-seat game, seed
1181, ran 14.8 s with 49,134 triggers: player 0's Pariah enchants player 1's
Protean Hydra, so each time the Hydra attacks player 0 its own damage is
dealt to it, prevented, and returns as twice the counters at the end step,
one trigger per counter removed (its fourth ruling). The prevented amounts
run 6 × 2¹², so the game is right and exponential; item 275 makes it
cheaper, since those triggers no longer ask their order.

**Memory.** A history row is 112 bytes, from 104. `history_held_test`
(release only, outside CI) asserts every game together since the review
(the owner, 2026-10-20): 3,923 B a turn over 1,630 turns on shipped, against
`main`'s 3,592. Asserted one game at a time it had failed once the Squire was
pooled: the changed decks built a 42-turn game holding an ordinary 329 KB,
8,018 B a turn. The clone test reads 41 allocations and 91.3 KB at worst on
shipped, over 191 checkpoints.

**The ratchet** re-bases on shipped, which moves the stream.

**Copies** (`close_out.py`'s report against `main`, and the model pass,
`plans/references/duplicate-inventory.md` §3.9): five merged after the first
sitting, 50 audited games on both pools at two seats and four playing the
shipped arm's exactly; T30 fixed at review as item 290.

**§3 fixture rows, shipped `5a657f6`, two seats, 50 games / seed 12345.**

| | performance | stress |
|---|---|---|
| Wins by seat | 24 (48.0%) / 25 (50.0%) | 28 (56.0%) / 21 (42.0%) |
| Wins by effect | 1 | 1 |
| Avg turns | 27.2 | 24.8 |
| Spells cast | 20.9 | 19.7 |
| Lands played | 16.2 | 15.0 |
| Combat w/ atk | 11.0 | 8.6 |
| Creatures died | 7.7 | 5.0 |
| Damage events | 24.9 | 20.3 |
| Total damage | 64.0 | 55.2 |
| Life changes | 16.9 | 14.0 |
| **Layer walks** | **384** | **406** |
| **Board walks** | **214** | **224** |
| **Memo hits** | **49,691** | **59,192** |
| **Layer frames** | **3,938** | **4,371** |
| **Frames/walk** | **10.24** | **10.77** |
| **Dependency checks** | **8** | **11** |
| **Replacement gathers** | **946** | **914** |
| **Restriction queries** | **949** | **916** |
| Mana productions | 64 | 75 |
| Replacement prompts | 0.24 | 0.52 |
| Max batch depth | 4 | 4 |
| Decisions | 181 | 224 |
| Priority decisions | 65 | 91 |
| Actions reversed | 0.0 | 0.1 |
| Triggers placed | 7.7 | 3.4 |
| Windows past gate | 66.6 | 59.7 |
| Candidate visits | 97.7 | 79.3 |
| Trigger matches | 7.7 | 3.7 |

**Measured 2026-10-19 for TR-5h** (#262: one history of what happened;
item 280 and item 279's damage half). No card registered and no pool
changed, so no §3 table is re-recorded. One `close_out.py` sitting against
**main** `336a0f7` (#261's merge), one arm: **engine** `16fe587`, the last
code commit; the earlier commits were read the same way as they landed, at
+1.48% to +1.84%.

**Predictions, before any arm ran** (`triggers-architecture.md` §12, now in
the archive's "TR-5h"): every gameplay row identical, both pools, both seat
counts, since every reader answers as before and a record's place in its
turn is the same number; instructions per decision +0.3% to +1%, from a row
and a frame per logged record; floor 3 about 2.3 KB lower at four seats,
floor 2 unchanged; about 3.5 KB a turn held by a game.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, dispatches agreed, both arms, performance / stress | 171,563 / 160,706 | 340,483 / 346,229 |
| audit, triggers agreed, both arms, performance / stress | 1,405 / 934 | 3,598 / 2,513 |
| `Layer walks`, `main` → engine, performance / stress | 326 → 381 / 345 → 396 | 701 → 804 / 833 → 934 |
| `Layer frames`, `main` → engine, performance / stress | 3,763 → 3,967 / 3,922 → 4,075 | 12,580 → 13,074 / 13,228 → 13,597 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.7382 M → 0.7483 M, **+1.37%** |
| clone, allocations at worst / KB, `main` → engine, `clone_bound_test`'s 190 readings | | 39 → 39 / 93.5 → 91.2 KB, 2.2 KB lower on average |
| held by a game, `history_held_test`'s 23 games | | 2.7–4.6 KB a turn, 378 KB in the largest |

**The gameplay, floor and held predictions held; instructions read past
theirs.** The +1% bound missed by 0.37 points. At the gate, elimination arms
put 0.93 points on the entry rows' frames, which the cost table named as the
new per-record work; dropping the draw rows' frames instead read 0.07, so
the owner kept every frame. The layer walks and frames that rose are those
frames: objects no static's pass reached before, a spell on the stack, a
card drawn, a permanent entering. The window's own rows in its frames cost
nothing when no static reads a row; its first version read +0.31 points and
was rewritten.

**The 1,000-game audited smoke** (seed 777, both pools, both seat counts),
engine: 0 errors and 0 panics everywhere, every dispatch agreed (873,785 /
912,616 at two seats, 1,702,566 / 1,843,125 at four, `main`'s counts). One
two-seat `stress` game hit the turn limit: seed 810, the Words of Worship
standoff recorded before.

**Copies** (`close_out.py`'s report against `main`, and the model pass,
`plans/references/duplicate-inventory.md` §3.8): three fixes, each shown
failing first, and one merge, inside the arm measured above.

**Re-recorded 2026-10-18 for TR-5c** (#261: blocks, targeting and
activation; items 11 and 12). Loyal Sentry and Cephalid Aristocrat join the
registry and the pool (206 → 208 registered, 116 → 118 pooled), so both §3
columns are new baselines. One `close_out.py` sitting: **main** `2e9ac04`
(#260's merge), **engine** `cddb76d`, every engine commit with both cards
unregistered, a throwaway commit cut for the sitting and never pushed, and
**shipped** `7f71f87`.

**Predictions, before any arm ran** (`triggers-architecture.md` §12, now in
the archive's "TR-5c"): engine against `main`, every gameplay row the same,
both pools, both seat counts, since no registered card reads a new arm; the
dispatch counters up, as the new kinds reach the gate; instructions per
decision +0.1% to +0.5%, most of it the mana abilities' records. Shipped
moving every dealt game, its stress distortion reported.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, dispatches agreed, `main` → engine, performance / stress | 161,704 → 176,223 / 157,476 → 173,665 | 318,253 → 346,291 / 316,874 → 348,753 |
| audit, triggers agreed, both arms, performance / stress | 1,421 / 951 | 3,498 / 2,408 |
| `Windows past gate`, `main` → engine, performance / stress | 74.9 → 75.4 / 79.3 → 79.5 | 201.2 → 201.4 / 197.7 → 198.5 |
| gameplay rows, shipped vs `main`, performance / stress | differ (the pool) / differ (the registry) | differ / differ |
| audit, shipped, performance / stress, dispatches agreed | 171,563 / 160,706 | 340,483 / 346,229 |
| `stress` avg turns, `main` → shipped, 50 games | 26.8 → 23.8 | 49.1 → 48.5 |
| `stress` avg turns, `main` → shipped, 400 games, seeds 12345 / 777 | 24.7 → 24.5 / 26.3 → 26.6 | |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.6813 M → 0.6824 M, **+0.15%** |

**Every prediction held.** The dispatches that rose are the mana
abilities' activations, each its own window outside every batch; every
trigger the audit agreed on is the same.

**Reachability**, shipped, 200 games forced: Loyal Sentry cast 172 times in
126 games at two seats and 111 in 98 at four; Cephalid Aristocrat 133 in
101 and 82 in 76.

**The two cards' distortion is within the deal's noise.** The 50-game
two-seat stress table read three turns shorter; 400 games at two seeds
read a fifth of a turn either way, and four seats moved by under one.

**The 1,000-game audited smoke** (seed 777, both pools, both seat counts),
shipped: 0 errors and 0 panics everywhere, and every dispatch agreed
(873,785 / 912,616 at two seats, 1,702,566 / 1,843,125 at four). One
two-seat `stress` game hit the turn limit: seed 810, the Words of Worship
standoff recorded twice before, which the new decks deal again.

**The ratchet** re-bases on shipped, which moves the stream.

**Copies** (`close_out.py`'s report against `main`, and the model pass,
`plans/references/duplicate-inventory.md` §3.7): two fixes, each shown
failing first, and eight merges, after the sitting. 50 audited games at
seed 12345 on both pools, at two seats and four, read identical against
shipped once the timing lines are set aside, so the tables below stand.

**§3 fixture rows, shipped `7f71f87`, two seats, 50 games / seed 12345.**

| | performance | stress |
|---|---|---|
| Wins by seat | 29 (58.0%) / 20 (40.0%) | 24 (48.0%) / 26 (52.0%) |
| Wins by effect | 1 | 0 |
| Avg turns | 28.3 | 23.8 |
| Spells cast | 21.3 | 19.1 |
| Lands played | 16.8 | 15.2 |
| Combat w/ atk | 10.8 | 7.4 |
| Creatures died | 7.6 | 4.6 |
| Damage events | 24.4 | 17.8 |
| Total damage | 64.1 | 51.1 |
| Life changes | 18.2 | 12.3 |
| **Layer walks** | **335** | **339** |
| **Board walks** | **212** | **204** |
| **Memo hits** | **53,562** | **49,728** |
| **Layer frames** | **3,902** | **3,864** |
| **Frames/walk** | **11.64** | **11.40** |
| **Dependency checks** | **8** | **16** |
| **Replacement gathers** | **987** | **848** |
| **Restriction queries** | **989** | **850** |
| Mana productions | 66 | 72 |
| Replacement prompts | 0.24 | 0.26 |
| Max batch depth | 4 | 4 |
| Decisions | 186 | 201 |
| Priority decisions | 68 | 80 |
| Actions reversed | 0.0 | 0.1 |
| Triggers placed | 6.7 | 3.9 |
| Windows past gate | 74.4 | 51.5 |
| Candidate visits | 107.5 | 70.9 |
| Trigger matches | 7.5 | 4.7 |

**Re-recorded 2026-10-18 for MA-2's dev GUI notes** (#260: item 276).
`GameEvent::DamagePrevented` is announced where a prevention applies (CR
615.13), ahead of the trigger arm TR-5d builds, and no pool moves, so the §3
columns stand. One `close_out.py` sitting: **main** `8274a8b` (#259's merge)
and **engine** `1634162`, the record's commit, which carries the branch's
`ui::why::not_offered_yet` too, a function no game calls.

**Predictions, before any arm ran:** every gameplay row the same, both pools,
both seat counts, since no decision reads the record and no arm matches it;
audit dispatches the same, or up by the batches whose only record is a
prevention; instructions per decision within ±0.3%.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, dispatches agreed, `main` → engine, performance / stress | 161,688 → 161,704 / 157,454 → 157,476 | 318,208 → 318,253 / 316,829 → 316,874 |
| audit, triggers agreed, both arms, performance / stress | 1,421 / 951 | 3,498 / 2,408 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.6810 M → 0.6814 M, **+0.06%** |

**Every prediction held.** The dispatches that rose are batches a
prevention emptied, which now hold a record and dispatch it; every trigger
the audit agreed on is the same. `--dump-events`, 50 stress games at seed
12345 and two seats on each arm: identical once each line's number and
each game's event count are set aside and the new lines removed. 40
`DamagePrevented` lines in 11 of the 50 games: Daunting Defender's,
Gisela's, Safe Passage's and Protean Hydra's.

**Re-recorded 2026-10-18 for MA-2** (#259: the legal values of X; item
214). Blaze joins the registry and the pool (205 → 206 registered, 115 →
116 pooled), and Protean Hydra becomes castable, so both §3 columns are new
baselines. Two `close_out.py` sittings, since it compares every arm with its
first: the IDENTICAL pair, **cube_nh** `867b545` and **engine_nh** `387c3fe`,
throwaway commits on item 214's commit `b8ea007` and the engine commit
`c4ca1c8`, each with Protean Hydra out of the registry and the pool and
never on the branch, so no registered card has an X; then **main**
`baf55ae` (#258's merge), **cube** `b8ea007` and **shipped** `d552ae3`.

**Predictions, before any arm ran** (`mana-architecture.md` §6.1, now in the
archive's "MA-2"):
- cube differing from `main` where Doubling Cube is dealt, "Actions
  reversed" toward 0;
- engine_nh against cube_nh, every gameplay row the same, both pools, both
  seat counts, and instructions per decision within ±0.1%;
- shipped moving every game that deals Protean Hydra or Blaze, and no
  reversal from an X cast.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine_nh vs cube_nh, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine_nh, performance / stress, dispatches agreed | 159,795 / 168,189 | 315,861 / 344,010 |
| gameplay rows, cube vs `main`, performance / stress | differ (the Cube's games) / differ | differ / differ |
| "Actions reversed", `main` → cube → shipped, performance / stress | 0.2 → 0.1 → 0.0 / 0.5 → 0.4 → 0.1 | 0.4 → 0.0 → 0.0 / 0.3 → 0.2 → 0.3 |
| gameplay rows, shipped vs `main`, performance / stress | differ (the pool) / differ (the registry) | differ (the pool) / differ (the registry) |
| audit, shipped, performance / stress, dispatches agreed | 161,688 / 157,454 | 318,208 / 316,829 |
| `stress` avg turns, engine → shipped | 25.8 → 25.3 | 51.2 → 49.1 |
| `stress` total damage, engine → shipped | 51.6 → 49.9 | 136.5 → 130.4 |
| instructions / decision, engine_nh vs cube_nh, callgrind, the Commander board | | 0.6586 M → 0.6590 M, **+0.07%** |

**Every prediction held on the first sitting.** On the pooled Commander
board (the callgrind board, 20 games), "Actions reversed" reads 0.4 on
`main`, 0.0 with item 214, and 0.1 shipped; the one reversal a traced
shipped run shows is an activated ability's "Not enough mana", not an X
cast. The +0.07% is the bound's budget reading as well: the owner's
fallback triggers past half a point (`mana-architecture.md` §3.7).

**Reachability**, shipped, 200 games forced: Protean Hydra cast 169 times
in 123 games at two seats and 112 in 95 at four; Blaze 182 in 135 and 102
in 90.

**Blaze's distortion is within the deal's noise**: both seat counts moved
average turns down by under two turns, and total damage by a few points.

**The 1,000-game audited smoke** (seed 777, both pools, both seat counts),
on shipped: 0 errors, 0 panics, and no disagreement (796,907 / 814,181
dispatches at two seats, 1,555,751 / 1,643,852 at four). One four-seat
`stress` game reached the 200-turn limit, seed 810: a three-player stall
after a departure at about turn 41. Its three reversals are Rancor's and
Yixlid Jailer's, the agent's, and Blaze, in one deck, was never cast.
`main`, cube and engine reach no limit on their deals, which differ from
shipped's, since the registry moved.

**The ratchet** re-bases on shipped, which moves the stream.

**Copies** (`close_out.py`'s report against `main`): "`mana_cost` +
`x_count()`" at three sites (the gather's guard, the cast, the scenario's
build), each reading a different object; the split's caps and their why
share "`demand_without_choices()` + `pips_of()`" by design; and
`XOffer::only`'s `min == max` beside `only_pick`. Kept.

**§3 fixture rows, shipped `d552ae3`, two seats, 50 games / seed 12345.**

| | performance | stress |
|---|---|---|
| Wins by seat | 22 (44.0%) / 27 (54.0%) | 22 (44.0%) / 27 (54.0%) |
| Wins by effect | 1 | 1 |
| Avg turns | 28.4 | 26.8 |
| Spells cast | 20.7 | 21.0 |
| Lands played | 16.6 | 16.6 |
| Combat w/ atk | 10.7 | 8.5 |
| Creatures died | 7.4 | 4.9 |
| Damage events | 25.0 | 19.6 |
| Total damage | 68.4 | 58.0 |
| Life changes | 16.9 | 14.2 |
| **Layer walks** | **349** | **377** |
| **Board walks** | **222** | **233** |
| **Memo hits** | **55,478** | **68,190** |
| **Layer frames** | **4,161** | **4,818** |
| **Frames/walk** | **11.92** | **12.78** |
| **Dependency checks** | **15** | **31** |
| **Replacement gathers** | **993** | **1003** |
| **Restriction queries** | **995** | **1005** |
| Mana productions | 69 | 85 |
| Replacement prompts | 0.14 | 0.62 |
| Max batch depth | 4 | 4 |
| Decisions | 196 | 244 |
| Priority decisions | 72 | 96 |
| Actions reversed | 0.0 | 0.0 |
| Triggers placed | 6.9 | 4.7 |
| Windows past gate | 79.8 | 76.2 |
| Candidate visits | 110.1 | 99.5 |
| Trigger matches | 8.0 | 5.3 |

**Re-recorded 2026-10-17 for TR-5b** (#258: counters, and one history
struct; items 6 and 'Before Triggered abilities' 17). Simic Ascendancy and
Protean Hydra join the registry and the pool (203 → 205 registered, 113 →
115 pooled), so both §3 columns are new baselines. `close_out.py` against
**main** `65d33bc` (#257's merge), with **engine** `1d0f99c` (everything
built, both cards written and unregistered) and **shipped** `2cdc54e`.

**Predictions, before any arm ran** (in the PR body):
- the history commit `309cac0` IDENTICAL against `main`, and the worst
  clone three allocations fewer at four seats;
- engine vs `main`, every gameplay row the same, both pools, both seat
  counts; the event dumps moved (the two records, an entry's counters);
  the audited dispatch counts up, since counter records reach the gate;
- instructions per decision +0.1 to +0.3%;
- shipped moving every dealt game; Simic Ascendancy's share of the games
  it wins reported.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, history commit vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Replacement gathers`, `main` → engine, performance / stress | 956 → 956 / 830 → 830 | 1,938 → 1,939 / 1,893 → 1,893 |
| audit, engine, performance / stress, dispatches agreed | 156,528 / 143,472 | 311,743 / 316,878 |
| gameplay rows, shipped vs `main`, performance / stress | differ (the pool) / differ (the registry) | differ (the pool) / differ (the registry) |
| `Windows past gate`, `main` → shipped, performance / stress | 51.3 → 70.4 / 44.9 → 85.1 | 143.3 → 194.4 / 163.9 → 218.3 |
| audit, shipped, performance / stress, dispatches agreed | 154,440 / 167,410 | 308,471 / 330,137 |
| `stress` avg turns, engine → shipped | 23.5 → 26.1 | 49.4 → 50.7 |
| `stress` total damage, engine → shipped | 46.5 → 52.8 | 132.9 → 137.4 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.6997 M → 0.7005 M, **+0.11%** |

**One prediction missed: the audited dispatch counts did not move.** A
counter record joins a window its event already dispatched (an entry's,
an instruction's, the state-based check's), so no window was added.
`Replacement gathers`' +1 at four seats is CR 704.5q's removals, which are
proposals now.

**The clone floors.** Like for like, on `main`'s pool, the history commit
took `clone_bound_test`'s worst checkpoint from 41 allocations to 38 and
from 96.4 KB to 93.4 (162 checkpoints −3, 24 at turn 1, before any
snapshot, +1). The shipped tree plays other games, with two cards in the
registry: its worst is 42 allocations, `stress` 12351 under Teferi's clause
at turn 30, and 93.3 KB.

**Protean Hydra was cast 0 times** in the reachability pass (200 games
forced, both seat counts): MA-1's gate refuses an `{X}` symbol, which
`mana-architecture.md` §3.7 gives to MA-2. Its six rulings are tests that
cast it directly. MA-2 moved up to the next PR.

**Simic Ascendancy's distortion**, 200 `stress` games: wins by effect 0.5%
→ 0.5% at two seats and 1.5% → 4.0% at four in natural decks (`main` →
shipped); with a copy forced into every deck, 3.5% and 10.5%. Cast 157
times in 123 games at two seats and 117 in 97 at four, forced. Pooled, at
the owner's word, for the variety of ways a game ends.

**The 1,000-game audited smoke** (seed 777, both pools, both seat counts):
0 errors and 0 panics everywhere, and every dispatch agreed (809,925 /
817,721 at two seats, 1,543,541 / 1,666,209 at four).

**Copies.** `phase_tr5b_cards::static_replacement` is the per-file helper
three earlier card files carry; kept, as they are, until the hoist
`codebase-state.md`'s "Before card breadth" item 10 records.

**§3 fixture rows, shipped `2cdc54e`, two seats, 50 games / seed 12345.**
Both columns are new baselines.

| | performance | stress |
|---|---|---|
| Wins by seat | 24 (48.0%) / 25 (50.0%) | 24 (48.0%) / 26 (52.0%) |
| Wins by effect | 1 | 0 |
| Avg turns | 25.8 | 26.3 |
| Spells cast | 19.5 | 20.4 |
| Lands played | 15.7 | 16.0 |
| Combat w/ atk | 9.3 | 8.4 |
| Creatures died | 6.4 | 5.2 |
| Damage events | 21.6 | 18.2 |
| Total damage | 55.1 | 53.4 |
| Life changes | 14.9 | 13.0 |
| **Layer walks** | **328** | **413** |
| **Board walks** | **205** | **244** |
| **Memo hits** | **45,898** | **63,012** |
| **Layer frames** | **3,625** | **4,668** |
| **Frames/walk** | **11.05** | **11.31** |

**Re-recorded 2026-10-17 for TR-5f** (#257: creatures put onto the
battlefield attacking, and removal from combat; items 128 and 270). Hanweir
Garrison joins the registry and the pool, Relentless Assault the registry
(201 → 203 registered, 112 → 113 pooled), so both §3 columns are new
baselines. `close_out.py --fixtures` against **main** `1e20410` (#256's
merge), with **engine** `e5ff2e1` (the branch with both cards unregistered, a
close-out commit never pushed) and **shipped** `66c7b08`.

**Predictions, before any arm ran** (in the PR body):
- engine vs `main`, every gameplay row the same in `performance`, and in
  `stress` except the games where a combatant stops being a creature before
  blocks or damage, which now leaves combat (Mirrorweave's copies of a land).
- `Windows past gate` and `Candidate visits` a little apart, from a control
  change a batch causes now sharing its cause's window; the audit agreeing.
- Instructions per decision +0.1 to +0.5%: the settlement's epoch check at
  each outermost batch's close, and its frame reads all memo hits.
- shipped moving every dealt game; both cards reached; Hanweir Garrison's
  distortion of `stress` reported, not gated.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / differ (Mirrorweave) |
| games apart, game by game, `stress` | | 1 of 200, seed 12497 |
| `Layer walks`, `main` → engine, performance / stress | 313 → 315 / 375 → 376 | 697 → 702 / 882 → 885 |
| `Layer frames`, `main` → engine, performance / stress | 3,492 → 3,555 / 4,580 → 4,617 | 12,275 → 12,437 / 14,271 → 14,344 |
| `Memo hits`, `main` → engine, performance / stress | 48,569 → 48,477 / 62,809 → 62,759 | 159,199 → 158,773 / 182,586 → 182,025 |
| `Windows past gate`, `main` → engine, performance / stress | 50.1 → 50.1 / 61.5 → 61.5 | 134.9 → 134.9 / 159.1 → 158.9 |
| audit, engine, performance / stress, dispatches agreed | 154,696 / 159,372 | 322,383 / 333,292 |
| gameplay rows, shipped vs `main`, performance / stress | differ (the pool) / differ (the registry) | differ (the pool) / differ (the registry) |
| `Windows past gate`, `main` → shipped, performance / stress | 50.1 → 51.3 / 61.5 → 44.9 | 134.9 → 143.3 / 159.1 → 163.9 |
| audit, shipped, performance / stress, dispatches agreed | 156,528 / 143,472 | 311,743 / 316,878 |
| `stress` avg turns, engine → shipped | 25.6 → 23.5 | 50.9 → 49.4 |
| `stress` total damage, engine → shipped | 50.5 → 46.5 | 139.4 → 132.9 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.6125 M → 0.6172 M, **+0.77%** |

**Seed 12497 is the predicted game.** Mirrorweave resolves in the declare
attackers step and five attackers become copies of Everywhere, a land; on the
engine arm they leave combat (`CombatantTypeChanged`) and deal no damage, on
`main` they stayed attacking. The dispatch counters moved only with it.

**Not predicted: the instructions, and the frame rows with them.** The first
sitting, with `EnterMods.attacking` inline, read +0.94%: `GameAction` had grown
from 128 bytes to 152. Boxing it (`66c7b08`, 136 bytes) took the second
sitting to +0.77% at identical counters. The rest is the type half's frame
reads, which the design's probe had found to be memo hits because it read the
layer epoch's field alone. Probed on the budget's board (20 games): the
settlement passed its epoch gate 9,829 times and walked 34,395 frames, 31,506
of them in the type half; the arm's total rose 6,750 frames (+1.7%) over
`main`, the rest being frames a later reader would have walked anyway. Within
the 2.5-point budget; no narrowing in this PR.

**Hanweir Garrison's distortion**: both seat counts shorter, by 2.1 and 1.5
turns, with Relentless Assault's extra combats beside it. Reported, not gated.

**Reachability**, shipped, 200 games forced: Hanweir Garrison cast 124 times in
97 games at two seats and 129 in 121 at four; Relentless Assault 95 in 77 and
65 in 61.

**The 1,000-game audited smoke** (seed 777, both pools, both seat counts),
shipped: 0 errors and 0 panics everywhere, and every dispatch agreed
(799,665 / 855,094 at two seats, 1,547,231 / 1,725,609 at four). One
two-seat `stress` game hit the turn limit: game 34 (seed 810), a standoff in
which both players replace their draws with life through Words of Worship,
past 300 each by turn 200. Neither card was cast in it. The engine arm reads
`main`'s 0 on the same smoke, with the same 3,741 triggers agreed, so the
registry's new decks reached it.

**§3 fixture rows, shipped `66c7b08`, two seats, 50 games / seed 12345.**
Both columns are new baselines.

| | performance | stress |
|---|---|---|
| Wins by seat | 31 (62.0%) / 19 (38.0%) | 25 (50.0%) / 25 (50.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 27.3 | 23.6 |
| Spells cast | 21.7 | 18.2 |
| Lands played | 15.7 | 15.1 |
| Combat w/ atk | 10.4 | 7.5 |
| Creatures died | 7.8 | 3.9 |
| Damage events | 24.8 | 16.1 |
| Total damage | 61.0 | 49.6 |
| Life changes | 18.2 | 11.6 |
| **Layer walks** | **323** | **344** |
| **Board walks** | **199** | **200** |
| **Memo hits** | **47,663** | **51,090** |
| **Layer frames** | **3,568** | **3,588** |
| **Frames/walk** | **11.03** | **10.44** |

**Re-recorded 2026-10-16 for TR-5e** (#256: the attack declaration; item
11's attackers half). Hellrider joins the registry and the pool (200 → 201
registered, 111 → 112 pooled), so both §3 columns are new baselines.
`close_out.py --fixtures` against **main** `7fec5d7` (#255's merge), with
**engine** `6a90cd4` (the branch with Hellrider unregistered) and **shipped**
`ed7434e`.

**Predictions, before any arm ran** (in the PR body):
- engine vs `main`, every gameplay and cost row the same, both pools, two
  seats and four: no registered card has an attack trigger, reads
  "defending player", or attacks a planeswalker.
- Instructions per decision +0.0 to +0.3%.
- shipped moving every dealt game; Hellrider reached at both seat counts; its
  distortion of `stress` reported, not gated (decision 7).

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 158,957 / 152,086 | 328,606 / 335,275 |
| gameplay rows, shipped vs `main`, performance / stress | differ (the pool) / differ (the registry) | differ (the pool) / differ (the registry) |
| `Windows past gate`, `main` → shipped, performance / stress | 52.5 → 50.1 / 60.9 → 61.5 | 143.5 → 134.9 / 158.9 → 159.1 |
| `Candidate visits`, `main` → shipped, performance / stress | 86.7 → 78.1 / 84.1 → 86.0 | 282.4 → 270.1 / 281.8 → 266.5 |
| audit, shipped, performance / stress, dispatches agreed | 152,944 / 157,974 | 317,789 / 329,751 |
| `stress` avg turns, engine → shipped | 24.9 → 25.6 | 52.9 → 51.0 |
| `stress` total damage, engine → shipped | 47.5 → 50.5 | 142.9 → 139.5 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.6577 M → 0.6580 M, **+0.05%** |

Every prediction held on the first sitting. **Hellrider's distortion is within
the deal's noise**: every dealt deck changes with the pool, and the two seat
counts moved average turns in opposite directions, by under two turns.

**Reachability**, shipped, 200 games forced: Hellrider cast 158 times in 115
games at two seats and 123 in 103 at four.

**The 1,000-game audited smoke** (seed 777, both pools, both seat counts), on
the tree after `e5113a6`, which plays as shipped: 0 errors, 0 panics, no game
at the turn limit, and no disagreement (812,381 / 829,375 dispatches at two
seats, 1,583,674 / 1,705,681 at four).

**§3 fixture rows, shipped `ed7434e`, two seats, 50 games / seed 12345.**
Both columns are new baselines.

| | performance | stress |
|---|---|---|
| Wins by seat | 28 (56.0%) / 22 (44.0%) | 29 (58.0%) / 21 (42.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 29.0 | 25.0 |
| Spells cast | 22.4 | 19.0 |
| Lands played | 16.8 | 15.8 |
| Combat w/ atk | 11.1 | 7.2 |
| Creatures died | 7.1 | 3.9 |
| Damage events | 24.3 | 14.6 |
| Total damage | 64.7 | 46.8 |
| Life changes | 18.8 | 11.4 |
| **Layer walks** | **331** | **363** |
| **Board walks** | **200** | **207** |
| **Memo hits** | **54,773** | **52,961** |
| **Layer frames** | **3,811** | **3,883** |
| **Frames/walk** | **11.53** | **10.70** |

**Re-recorded 2026-10-16 for TR-5a** (#255: the binding's roles; items 250,
255 and 267). Sphere Grid joins the registry and the pool (199 → 200
registered, 110 → 111 pooled), so both §3 columns are new baselines.
`close_out.py --fixtures` against **main** `42d7828` (#254's merge), with
**engine** `81c8674` (the branch's head with Sphere Grid unregistered, a
close-out commit never pushed) and **shipped** `f3e08bf`.

**Predictions, before any arm ran** (in the PR body):
- engine vs `main`, every gameplay row the same, both pools, two seats and
  four, except the games where Ray of Command resolves on an attacking or
  blocking creature, which item 267's fix moves; each such game diverges
  first at that steal, and no game for another reason.
- Cost rows only with those games; instructions per decision +0.0 to +0.4.
- shipped differing from `main` by the pool; Sphere Grid's trigger and grant
  reached.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | differ (item 267) / differ (item 267) | **IDENTICAL** / **IDENTICAL** |
| games apart, game by game, performance / stress | 2 of 200 / 1 of 200 | 0 / 0 |
| `Memo hits`, `main` → engine, performance / stress | 53,251 → 53,190 / 51,789 → 51,733 | 157,237 → 157,237 / 220,838 → 220,838 |
| `Layer frames`, `main` → engine, performance / stress | 3,691 → 3,679 / 3,634 → 3,630 | 11,848 → 11,848 / 15,976 → 15,976 |
| `Windows past gate`, `main` → engine, performance / stress | 49.8 → 49.9 / 50.6 → 50.6 | 129.8 → 129.8 / 168.2 → 168.2 |
| `Candidate visits`, `main` → engine, performance / stress | 81.1 → 81.4 / 71.4 → 71.4 | 261.2 → 261.2 / 277.1 → 277.1 |
| audit, engine, performance / stress, dispatches agreed | 161,597 / 149,105 | 317,148 / 349,688 |
| gameplay rows, shipped vs `main`, performance / stress | differ (the pool) / differ (the registry) | differ (the pool) / differ (the registry) |
| `Windows past gate`, `main` → shipped, performance / stress | 49.8 → 52.5 / 50.6 → 60.9 | 129.8 → 143.5 / 168.2 → 158.9 |
| `Candidate visits`, `main` → shipped, performance / stress | 81.1 → 86.7 / 71.4 → 84.1 | 261.2 → 282.4 / 277.1 → 281.8 |
| audit, shipped, performance / stress, dispatches agreed | 158,957 / 152,086 | 328,606 / 335,275 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.6722 M → 0.6723 M, **+0.02%** |

Every prediction held on the second sitting. **The first sitting did not
hold one**: a four-seat `stress` game moved with no Ray of Command in it. The
game-by-game diff put it at two Grafted Wargears on one dying host, whose
triggers `main` placed unasked and the branch asked to order. The elision
compared every participant, each Wargear's own attachment included, where it
should compare the ones the def reads (`5e235b5`, shown failing first). The
three games apart in the second sitting each first differ in combat right
after a Ray of Command steal: game 89 of the two-seat `performance` run has a
stolen Strangleroot Geist blocking itself on `main`. The cost rows move only
with them. Instructions per decision read +0.21% in the first sitting and
+0.02% in the second.

**Reachability**, shipped, 200 games forced: Sphere Grid cast 188 times in 132
games at two seats and 138 in 117 at four; in the two-seat run its trigger
placed 731 times, each counter on the creature that dealt the damage.

**The 1,000-game audited smoke** (seed 777, both pools, both seat counts),
shipped: 0 errors, 0 panics, no game at the turn limit, and no disagreement
(812,583 / 826,969 dispatches at two seats, 1,624,039 / 1,712,118 at four).

**§3 fixture rows, shipped `f3e08bf`, two seats, 50 games / seed 12345.**
Both columns are new baselines.

| | performance | stress |
|---|---|---|
| Wins by seat | 25 (50.0%) / 25 (50.0%) | 27 (54.0%) / 23 (46.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 29.5 | 24.6 |
| Spells cast | 22.9 | 19.3 |
| Lands played | 17.3 | 15.3 |
| Combat w/ atk | 10.7 | 7.5 |
| Creatures died | 7.7 | 4.4 |
| Damage events | 22.1 | 16.6 |
| Total damage | 58.1 | 52.6 |
| Life changes | 15.0 | 12.1 |
| **Layer walks** | **344** | **379** |
| **Board walks** | **204** | **206** |
| **Memo hits** | **55,793** | **56,103** |
| **Layer frames** | **3,870** | **4,100** |
| **Frames/walk** | **11.24** | **10.82** |
| **Dependency checks** | **8** | **51** |
| **Replacement gathers** | **1023** | **888** |
| **Restriction queries** | **1025** | **890** |
| Mana productions | 68 | 74 |
| Prevention allocations | 0.00 | 0.00 |

**Re-recorded 2026-10-15 for TR-4d** (#254: control, countering, loss, and
the records' missing facts; items 13, 131, 253 and 258). Multani's Presence
and Ray of Command join the registry and Ray of Command the pool (197 → 199
registered, 109 → 110 pooled), so both §3 columns are new baselines.
`close_out.py --fixtures` against **main** `7705986` (#253's merge), with
**engine** `d202dbd` (every engine change, the two cards written and not
registered) and **shipped** `55c535e`.

**Predictions, before any arm ran:**
- engine vs `main`, gameplay rows `IDENTICAL`, both pools, two seats and
  four: no registered card reads the new arms, and the new records
  (`ControlChanged`, `SameZoneMove`, the countered spell's frame) move no game.
- Cost rows: `Windows past gate` up a little on `stress`, where Act of
  Treason's steals make sweep windows; memo hits up under 1%. Instructions per
  decision +0.1 to +0.6 points: Act of Treason is pooled, so the sweep walks
  every permanent at each batch head for a steal's turn, and everywhere else
  it is two bool tests a batch.
- shipped differing from `main` on both pools, by the pool and the registry.
- Reachability: Ray of Command reaches its delayed trigger (45 control
  changes and 22 triggers over 40 two-seat `stress` games, taken first).

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Memo hits`, `main` → engine, performance / stress | 52,497 → 52,590 / 71,587 → 71,652 | 159,223 → 159,641 / 187,756 → 187,940 |
| `Layer frames`, `main` → engine, performance / stress | 3,762 → 3,763 / 4,940 → 4,941 | 11,884 → 11,886 / 14,211 → 14,211 |
| `Windows past gate`, `main` → engine, performance / stress | 53.2 → 53.5 / 62.6 → 62.8 | 135.3 → 136.2 / 170.7 → 171.0 |
| `Candidate visits`, `main` → engine, performance / stress | 62.5 → 63.1 / 75.3 → 75.6 | 185.1 → 186.9 / 247.6 → 248.2 |
| audit, engine, performance / stress, dispatches agreed | 161,020 / 172,261 | 320,776 / 330,241 |
| gameplay rows, shipped vs `main`, performance / stress | differ (the pool) / differ (the registry) | differ (the pool) / differ (the registry) |
| `Layer walks`, `main` → shipped, performance / stress | 337 → 334 / 397 → 345 | 696 → 703 / 891 → 935 |
| `Windows past gate`, `main` → shipped, performance / stress | 53.2 → 49.8 / 62.6 → 50.6 | 135.3 → 129.8 / 170.7 → 168.2 |
| `Candidate visits`, `main` → shipped, performance / stress | 62.5 → 59.3 / 75.3 → 61.8 | 185.1 → 171.6 / 247.6 → 237.0 |
| audit, shipped, performance / stress, dispatches agreed | 161,801 / 149,272 | 317,148 / 349,688 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.7594 M → 0.7619 M, **+0.32%** |

Every prediction held. The engine arm's cost rows moved as the sweep's windows
and frames predict: memo hits +0.1% to +0.3%, windows past the gate +0.3 to
+0.9 a game, layer frames unchanged within two. Ray of Command was cast in
117 of 200 games (58%) at two seats and 86 (43%) at four, resolving all but
three times. Shipped's rows are a new pool and registry, read as baselines.
The sitting ran in 138 s.

**Before the sweep's commit**, priced on 200 four-seat `stress` games, seed
12345: every gameplay counter as `main`'s; with eight Act of Treasons forced
into every deck, +2 layer walks a game (965 → 967), memo hits +3% and CPU per
game +0.9%, the audit agreeing.

**Before registering**, each card forced into every `stress` deck, 200 games
at two seats with the audit on, no error or panic: Ray of Command 25.2 turns
and Multani's Presence 25.3, against 24.9 at seed 12345.

**The 1,000-game audited smoke** (seed 777, both pools, both seat counts),
shipped: 0 errors, 0 panics, no game at the turn limit, and every dispatch
agreed (835,735 / 813,027 at two seats, 1,662,007 / 1,715,200 at four).

**§3 fixture rows, shipped `55c535e`, two seats, 50 games / seed 12345.**
Both columns are new baselines.

| | performance | stress |
|---|---|---|
| Wins by seat | 24 (48.0%) / 26 (52.0%) | 27 (54.0%) / 22 (44.0%) |
| Wins by effect | 0 | 1 |
| Avg turns | 31.5 | 25.5 |
| Spells cast | 23.9 | 19.2 |
| Lands played | 17.7 | 15.7 |
| Combat w/ atk | 11.1 | 7.2 |
| Creatures died | 8.5 | 4.1 |
| Damage events | 24.0 | 15.9 |
| Total damage | 64.7 | 50.5 |
| Life changes | 16.0 | 12.1 |
| **Layer walks** | **358** | **357** |
| **Board walks** | **213** | **205** |
| **Memo hits** | **60,291** | **54,545** |
| **Layer frames** | **4,142** | **3,875** |
| **Frames/walk** | **11.56** | **10.85** |
| **Dependency checks** | **16** | **21** |
| **Replacement gathers** | **1105** | **903** |
| **Restriction queries** | **1107** | **904** |
| Mana productions | 74 | 76 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.34 | 0.74 |

**Re-recorded 2026-10-15 for TR-4c** (#253: the other two look-back classes
and the zone statement, items 15, 173, 249, 259 and 260). Bridge from Below,
Guerrilla Tactics, Angelic Destiny and Rancor join the registry and Bridge
from Below the pool (193 → 197 registered, 108 → 109 pooled), so both §3
columns are new baselines. `close_out.py --fixtures` against **main**
`4edf04f` (#252's merge), with **engine** `533593a` (every engine change, the
cards written and not registered) and **shipped** `8b09aae`.

**Predictions, before any arm ran:**
- engine vs `main`, gameplay rows `IDENTICAL`, both pools, two seats and
  four: no registered card has a trigger in CR 603.10a's second or third
  class, a stated zone, a trigger on the card itself leaving a hidden zone or an Aura's "this
  card".
- Cost rows: two seats about unchanged; four seats `Layer walks` +20 to +35 a
  game, a departing player's graveyard now framed (priced at 33 cards a game
  on `performance`, 27 on `stress`), and candidate visits up where a player
  leaves.
- Every dispatch agreed. Instructions per decision +0.1% to +0.5%.
- shipped differing from `main` on both pools, by the registry and the pool.
- Reachability: Bridge from Below cast in about 45% of games at two seats and
  40% at four.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Layer walks`, `main` → engine, performance / stress | 327 → 327 / 366 → 366 | 697 → 718 / 915 → 933 |
| `Candidate visits`, `main` → engine, performance / stress | 52.3 → 52.5 / 54.4 → 54.6 | 171.0 → 185.0 / 203.1 → 214.3 |
| audit, engine, performance / stress, dispatches agreed | 160,470 / 157,117 | 325,379 / 345,609 |
| gameplay rows, shipped vs `main`, performance / stress | differ (the pool) / differ (the registry) | differ (the pool) / differ (the registry) |
| `Windows past gate`, `main` → shipped, performance / stress | 44.7 → 53.2 / 45.7 → 121.9 | 125.0 → 135.7 / 152.1 → 368.5 |
| `Candidate visits`, `main` → shipped, performance / stress | 52.3 → 62.5 / 54.4 → 142.6 | 171.0 → 197.7 / 203.1 → 505.1 |
| audit, shipped, performance / stress, dispatches agreed | 160,964 / 172,232 | 320,609 / 330,059 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6680 M → 0.6706 M, **+0.39%** |

Every prediction held; the four-seat walks came in at the low end (+21 and
+18). Bridge from Below was cast in 104 of 200 games (52%) at two seats and 75
(38%) at four. **The move nobody predicted** is shipped's `stress` gate: windows
past it rose 2.7×, candidate visits 2.6×. Guerrilla Tactics functions in every
public zone a discard can leave it in, so once cast it sits in a graveyard on
the zone map, whose `is_empty` probe then passes every window, though its
condition can match only the window that moved it (`codebase-state.md` item
266). Bridge from Below in a graveyard carries the rest, as it should. The
sitting ran in 184 s.

**Before registering**, each card forced into every `stress` deck, 200 games
at two seats with the audit on, no error or panic: Angelic Destiny 25.3 turns,
Rancor 26.0 and Guerrilla Tactics 26.8 against 27.6 at seed 12345; Bridge from
Below 27.1 against 26.7 at seed 777, reaching a graveyard 23 times (18
discarded) and triggering 24. At seed 12345 Bridge's decks reach a board of
about twenty Primal Vigor copies (game 69, seed 12414, P1's turn 43) whose
upkeep Saproling is doubled about 2^20 times, and the game never ends; the
unforced run finishes (item 264).

**The 1,000-game audited smoke** (seed 777, both pools, both seat counts),
shipped: 0 errors and 0 panics, and every dispatch agreed (810,411 / 820,504
at two seats, 1,653,286 / 1,735,682 at four). One four-seat `stress` game hit
the turn limit.

**Review round (2026-10-15).** Three fixes moved the engine: a card leaving
the game from a graveyard leaves no graveyard (Erebos's Titan's third ruling),
so a departing player's graveyard is no longer framed; CR 400.7f finds the
Aura in the graveyard only; and a discard trigger works in the hidden zones
too, CR 603.2f refusing it there (Library of Leng). `close_out.py --fixtures`
again, against the same **main**, with **engine** `bfcd9e9` (`533593a` and
the review's engine commits, cherry-picked onto it with no card registered)
and **shipped** `8ba8817`. The predictions were not written down before this
run, which the close-out asks for: the four-seat walks back to `main`'s with
the graveyard capture gone, instructions below the first sitting's, and
shipped's `stress` gate further up, the library now among Guerrilla Tactics'
zones.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Layer walks`, `main` → engine, performance / stress | unchanged | unchanged |
| `Candidate visits`, `main` → engine, performance / stress | 52.3 → 52.5 / 54.4 → 54.6 | 171.0 → 171.3 / 203.1 → 203.4 |
| audit, engine, performance / stress, dispatches agreed | 160,470 / 157,117 | 325,379 / 345,609 |
| `Layer walks`, `main` → shipped, performance / stress | 327 → 337 / 366 → 467 | 697 → 696 / 915 → 1,119 |
| `Windows past gate`, `main` → shipped, performance / stress | 44.7 → 53.2 / 45.7 → 301.6 | 125.0 → 135.3 / 152.1 → 815.8 |
| `Candidate visits`, `main` → shipped, performance / stress | 52.3 → 62.5 / 54.4 → 382.2 | 171.0 → 185.1 / 203.1 → 1,221.1 |
| audit, shipped, performance / stress, dispatches agreed | 160,964 / 172,232 | 320,609 / 330,180 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.6681 M → 0.6700 M, **+0.28%** |

The engine arm's four-seat walks are `main`'s again, and the first sitting's
+21 a game was the departing graveyard, now gone. Shipped's `performance` rows
match the first sitting's (Bridge from Below has no hidden-zone trigger).
Shipped's `stress` is item 266 grown: a Guerrilla Tactics in a library is on
the zone map from the first turn, so windows past the gate rose 6.6× at two
seats and 5.4× at four, and layer walks 28% and 22%. It is `stress` only,
where the card is registered and not pooled. The sitting ran in 136 s.

**Item 266 built, a third sitting (2026-10-15).** An ability whose every
condition is the object itself moving waits off the battlefield on
`newcomer_trigger_sources` and is asked only as one of the window's
newcomers. **engine** `0888530` (the second sitting's engine and this commit,
no card registered), **shipped** `3b5068b`. Predictions, written before the
run: engine as in the second sitting, instructions about +0.28% within
±0.05; shipped's `stress` windows past the gate back below the first
sitting's, to Bridge from Below's share, about 50–80 and 160–250; shipped's
`performance` unchanged.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Candidate visits`, `main` → engine, performance / stress | 52.3 → 52.5 / 54.4 → 54.6 | 171.0 → 171.3 / 203.1 → 203.4 |
| audit, engine, performance / stress, dispatches agreed | 160,470 / 157,117 | 325,379 / 345,609 |
| `Windows past gate`, `main` → shipped, performance / stress | 44.7 → 53.2 / 45.7 → 62.6 | 125.0 → 135.3 / 152.1 → 170.7 |
| `Candidate visits`, `main` → shipped, performance / stress | 52.3 → 62.5 / 54.4 → 75.3 | 171.0 → 185.1 / 203.1 → 247.6 |
| `Layer walks`, `main` → shipped, performance / stress | 327 → 337 / 366 → 397 | 697 → 696 / 915 → 891 |
| audit, shipped, performance / stress, dispatches agreed | 160,964 / 172,232 | 320,609 / 330,180 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.6681 M → 0.6686 M, **+0.06%** |

Every prediction held but the instruction one: +0.06% against about +0.28%,
on an engine arm whose `performance` path the commit leaves alone (the set is
empty there, and the new probe returns before reading a record). That is
inside the ±0.3-point band a code-only change moves by layout alone. The
1,000-game audited smoke on the shipped tree (seed 777, both pools, both seat
counts): 0 errors, 0 panics, every dispatch agreed. The sitting ran in 120 s.

**§3 fixture rows, shipped `3b5068b`, two seats, 50 games / seed 12345.**
Both columns are new baselines. The `stress` cost rows were re-recorded with
item 266 built; every other cell is the first sitting's.

| | performance | stress |
|---|---|---|
| Wins by seat | 27 (54.0%) / 23 (46.0%) | 28 (56.0%) / 21 (42.0%) |
| Wins by effect | 0 | 1 |
| Avg turns | 27.4 | 26.4 |
| Spells cast | 21.0 | 19.4 |
| Lands played | 15.9 | 16.0 |
| Combat w/ atk | 10.0 | 8.1 |
| Creatures died | 6.8 | 3.8 |
| Damage events | 21.3 | 17.4 |
| Total damage | 58.3 | 48.6 |
| Life changes | 15.6 | 13.3 |
| **Layer walks** | **321** | **396** |
| **Board walks** | **189** | **234** |
| **Memo hits** | **47,967** | **69,165** |
| **Layer frames** | **3,473** | **4,619** |
| **Frames/walk** | **10.82** | **11.67** |
| **Dependency checks** | **3** | **32** |
| **Replacement gathers** | **938** | **993** |
| **Restriction queries** | **940** | **995** |
| Mana productions | 63 | 82 |
| Prevention allocations | 0.02 | 0.00 |
| Replacement prompts | 0.38 | 0.52 |

**Re-recorded 2026-10-14 for TR-4b** (#252: attachment's records, items
178 and 228, and main item 6's detach and token halves). Grafted Wargear and
Bramble Elemental join the registry, and Bramble Elemental the pool at the
review (191 → 193 registered, 107 → 108 pooled), so both §3 columns are new
baselines. `close_out.py` against **main** `c8ba097` (#251's merge), with
**engine** `d542385` (every engine change, no card registered) and
**shipped** `1a54e6e`; then again at the review with **shipped** `19cf33c`,
Bramble Elemental pooled. The table below is the first sitting's.

**Predictions, before any arm ran:**
- engine `IDENTICAL` to `main` on every row outside timing, gameplay and cost
  alike, both pools, two seats and four: no pooled or registered source reads
  `Unattached`, the entry's `Attached` or `TokenCeasedToExist`, the token
  check that moves a check later dispatches a window no source reads, and the
  census found no registered pair that reaches CR 704.5n/p's timing case.
- Every dispatch agreed. Instructions per decision +0.1% to +0.5%:
  `EnterMods` grew 16 bytes with `attached_to`, and `GameAction` with it.
- shipped `IDENTICAL` to engine on `performance`, differing on `stress` by
  the pool.
- Reachability: the Wargear cast in about half the games at two seats and 40%
  at four, Bramble Elemental about 40% at both.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Layer walks`, `main` → engine, performance / stress | 344 → 336 / 366 → 359 | 728 → 717 / 896 → 886 |
| `Layer frames`, `main` → engine, performance / stress | 4,136 → 3,975 / 4,281 → 4,158 | 13,140 → 12,813 / 14,363 → 14,074 |
| `Replacement gathers`, `main` → engine, performance / stress | 1044 → 1044 / 933 → 934 | 2102 → 2103 / 2066 → 2068 |
| audit, engine, performance / stress, dispatches agreed | 165,507 / 155,712 | 329,139 / 339,519 |
| gameplay rows, shipped vs `main`, performance / stress | **IDENTICAL** / differ (the pool) | **IDENTICAL** / differ (the pool) |
| audit, shipped, performance / stress, dispatches agreed | 165,507 / 157,117 | 329,139 / 345,609 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6203 M → 0.6098 M, **−1.69%** |

Every gameplay prediction held, and the cost one went the other way. The
cost rows fell: layer walks by about 8 a game at two seats, frames by about
160, instructions per decision by 1.69%, with every gameplay row unmoved. The
CR 704.5n and 704.5p conditions ran after the check's batch, on a board the
batch had just changed, so each question about an attached permanent was a
fresh walk; decided before the batch, they read frames 704.5f, 704.5g and
704.5m's sweeps have already memoized. `GameAction` did grow, 112 → 128 bytes
(`EnterMods` 88 → 104, measured on both arms), and the cheaper check covers
it. `Replacement gathers` rise by one or two a game where a token ceases to
exist, since its member now passes through the pipeline. The audits count
more dispatches on the engine arm than on `main` (165,507 against 165,451 at
two seats on `performance`) for the same reason: a token that dies ceases to
exist at the next check, which is a batch of its own. The sitting ran in 143 s.

**Before registering**, each card forced into every `stress` deck, 200 games
at seed 12345 with the audit on: no error, panic or new turn-limit game at
two seats or four. Grafted Wargear: 26.9 turns against 25.4 at two seats,
56.3 against 55.7 at four, creatures died 5.3 against 4.5 and 12.4 against
11.2. Its two-seat event dump holds 382 of its unattaches: 262 moves to
another creature, each sacrificing the creature it left, 90 hosts leaving, 24
state-based unattaches and 6 of its own leavings. That is the random agent
taking Equip {0} at every main phase, and why the card is not pooled. Bramble
Elemental: 25.9 against 25.3, and 53.8 against 53.6, its trigger reached
rarely, since a random Aura seldom lands on it.

**The 1,000-game audited smoke** (seed 777, both pools, both seat counts),
shipped: 0 errors and 0 panics everywhere, and every dispatch agreed
(811,619 / 866,484 at two seats, 1,664,672 / 1,760,165 at four). One
four-seat `stress` game hit the turn limit: game 553 (seed 1329), a standoff
with life totals in the hundreds (Words of Worship, Exquisite Archangel),
where Grafted Wargear was cast on turn 199 of 200.

**Bramble Elemental pooled, at #252's review (2026-10-15).**
`engineering-practices.md#cards-and-pools`: a phase that opens a new engine path adds one card to the pool, and
Bramble Elemental is the benign reader of the phase's records. The same
**main** and **engine** arms, and **shipped** `19cf33c`, which carries the
review's renames too; they change no behavior. Predictions, before the run:
engine as in the first sitting, being the same binary; shipped's `stress`
counters unchanged from the first sitting's shipped, since the registry is
the same; its `performance` rows differing from `main` by the pool, the cost
rows up by about a slot's 12–14% (§3.1a), and the dispatch rows up, since
attach windows now have a reader.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| gameplay rows, shipped vs `main`, performance / stress | differ (the pool) / differ (the pool) | differ (the pool) / differ (the pool) |
| `Layer walks`, `main` → shipped, performance | 344 → 327 | 728 → 697 |
| `Candidate visits`, `main` → shipped, performance | 55.5 → 52.3 | 185.0 → 171.0 |
| `Windows past gate`, `main` → shipped, performance | 46.9 → 44.7 | 130.7 → 125.0 |
| audit, shipped, performance / stress, dispatches agreed | 160,470 / 157,117 | 325,379 / 345,609 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | | 0.6202 M → 0.6102 M, **−1.60%** |

The engine arm read as in the first sitting, and shipped's `stress` counters
matched the first sitting's at both seat counts. The cost prediction was
wrong a second time: shipped's `performance` cost rows fell, the dispatch
rows with them. §3.1a's 12–14% is CPU per game, measured as the pool went
from 72 cards to 73, not these counters. One card in 108 changes every deck,
so the games are other games, and the per-game counters follow them.
Unforced on `performance`, 200 games at two seats: Bramble Elemental was
cast 35 times, an Aura landed on it once (Pariah), and seven Bonesplitter
equips were matched against its arm, which is the cost it measures. The
1,000-game audited smoke on `performance`, shipped: 0 errors, 0 panics, no
turn-limit game, and every dispatch agreed (836,457 at two seats, 1,656,890
at four); `stress`'s smoke above stands, its pool unchanged. The sitting ran
in 137 s.

**§3 fixture rows, shipped `19cf33c`, two seats, 50 games / seed 12345.**
Both columns are new baselines; the `stress` column matches the first
sitting's.

| | performance | stress |
|---|---|---|
| Wins by seat | 20 (40.0%) / 30 (60.0%) | 35 (70.0%) / 15 (30.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 29.3 | 24.9 |
| Spells cast | 23.1 | 18.9 |
| Lands played | 16.9 | 15.9 |
| Combat w/ atk | 11.1 | 7.6 |
| Creatures died | 8.1 | 4.8 |
| Damage events | 23.3 | 16.5 |
| Total damage | 60.6 | 46.2 |
| Life changes | 16.4 | 13.8 |
| **Layer walks** | **333** | **382** |
| **Board walks** | **204** | **224** |
| **Memo hits** | **55,023** | **60,859** |
| **Layer frames** | **3,787** | **4,181** |
| **Frames/walk** | **11.36** | **10.95** |
| **Dependency checks** | **10** | **6** |
| **Replacement gathers** | **1027** | **925** |
| **Restriction queries** | **1028** | **927** |
| Mana productions | 70 | 80 |
| Prevention allocations | 0.02 | 0.00 |
| Replacement prompts | 0.10 | 1.02 |

**Re-recorded 2026-10-14 for TR-4a** (#251: the frame's facts and their
readers, items 14, 168, 251 and 252). Strangleroot Geist joins the pool, and
it, Demonic Vigor and Compost join the registry (188 → 191 registered, 106 →
107 pooled), so both §3 columns are new baselines. `close_out.py` against
**main** `72f93d1` (#250's merge), with **engine** `682fa2c` (every engine
change, no card registered) and **shipped** `5699bc9`.

**Predictions, before any arm ran:**
- engine `IDENTICAL` to `main` on gameplay and cost rows, both pools, two
  seats and four: every changed reader is reached only through an object that
  has left, and no registered card asks one there.
- Every dispatch agreed. Instructions per decision within ±0.3%.
- shipped differing from `main` on both pools by the pool.
- Reachability: the Geist cast in about half the games at two seats and
  about 40% at four.

| | 2 seats | 4 seats |
|---|---|---|
| every row outside timing, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 162,773 / 165,843 | 332,014 / 341,588 |
| gameplay rows, shipped vs `main`, performance / stress | differ (the pool) / differ (the pool) | differ (the pool) / differ (the pool) |
| audit, shipped, performance / stress, dispatches agreed | 165,451 / 155,669 | 329,030 / 339,349 |
| `Candidate visits`, `main` → shipped, performance / stress | 41.0 → 55.5 / 43.9 → 58.3 | 161.1 → 185.0 / 143.5 → 195.2 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6462 M → 0.6473 M, **+0.17%** |

Every prediction held but one count. The Geist was cast in 110 of 200 games
(55%) at two seats and 100 (50%) at four, above the 40% predicted: the
prediction came from forced `stress` runs, and the close-out's read is on
`performance`. `Candidate visits` rise with the pool, by the Geist's own
trigger and the deaths it adds. The sitting ran in 173 s.

**Before registering**, each card forced into every `stress` deck, 200 games
at seed 12345 with the audit on: no error, panic or turn-limit game at two
seats or four. Average turns 25.3 with none required, against 25.3 (Geist),
25.7 (Vigor) and 26.1 (Compost) at two seats; 53.3 against 52.1, 51.8 and
54.4 at four. The Geist's event dump holds 113 deaths and 67 undying returns.

**The 1,000-game audited smoke** (seed 777, both pools, both seat counts),
shipped: 0 errors and 0 panics everywhere, and every dispatch agreed
(811,385 / 867,438 at two seats, 1,664,112 / 1,774,760 at four). One
four-seat `stress` game hit the turn limit: game 503 (seed 1279), where P1
casts Nexus of Fate every turn and takes the extra turn, 583 casts by turn
600 with damage frozen at 90. It is a loop with an optional action, which CR
104.4b makes no draw and the random agent never stops (§4.9's turn limit
standing in, TR-6's). None of the three cards was cast in it. The engine arm
reads `main`'s 0 on the same smoke, to the audit count, so the pool's new
decks reached it.

**The model pass round** (three readings fixed, two merges; the triggers
doc's archive, TR-4a). Predicted identical to shipped, since no registered
card reads "it" in an intervening "if", `SpellWasKicked` or a gone source's
owner. `fuzz_ab.py` against shipped `5699bc9`, 200 games at seed 12345,
audited: every row outside timing **IDENTICAL** on both pools at two seats
and four. The rows below stand.

**§3 fixture rows, shipped, two seats, 50 games / seed 12345.** Both columns
are new baselines.

| | performance | stress |
|---|---|---|
| Wins by seat | 26 (52.0%) / 24 (48.0%) | 31 (62.0%) / 19 (38.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 28.8 | 27.3 |
| Spells cast | 21.6 | 20.3 |
| Lands played | 16.8 | 16.2 |
| Combat w/ atk | 10.3 | 8.5 |
| Creatures died | 7.6 | 5.0 |
| Damage events | 22.3 | 18.5 |
| Total damage | 60.4 | 51.7 |
| Life changes | 14.4 | 14.5 |
| **Layer walks** | **328** | **418** |
| **Board walks** | **203** | **245** |
| **Memo hits** | **50,853** | **79,344** |
| **Layer frames** | **3,670** | **5,346** |
| **Frames/walk** | **11.19** | **12.78** |
| **Dependency checks** | **10** | **40** |
| **Replacement gathers** | **985** | **1056** |
| **Restriction queries** | **987** | **1058** |
| Mana productions | 63 | 91 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.14 | 0.48 |
| Max batch depth | 4 | 5 |
| Decisions | 183 | 269 |
| Priority decisions | 68 | 111 |
| Actions reversed | 0.2 | 0.5 |
| Triggers placed | 2.9 | 2.6 |
| Windows past gate | 49.4 | 46.8 |
| Candidate visits | 58.4 | 55.5 |
| Trigger matches | 4.1 | 3.1 |

**Re-recorded 2026-10-14 for A6m's second PR** (#250: mana's copies, one
`ObjectFilter` leaf table, and the scenario format's and the dev GUI's copies;
`codebase-state.md` items 243, 245 and 246). No card joins the registry or the
pool (188 registered, 106 pooled). `close_out.py` against **main** `09dfcb1`
(#249's merge), one arm:
- **engine** `2bffe98`, the final code. The docs commits after it change no
  `fuzz_games`.

**Predictions, made before any arm ran (#250's body):** `IDENTICAL` on every
gameplay row, both pools, at two seats and four, no registered card reaching an
answer that moved; cost rows free to move a little, `sacrifice_candidates`
re-reading the controller's permanents once per sacrifice outlet; instructions
per decision within ±0.3 points.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Memo hits`, `main` → engine, performance / stress | 54,555 → 54,555 / 65,372 → 65,372 | 170,153 → 170,155 / 194,913 → 194,913 |
| audit, engine, performance / stress, dispatches agreed | 162,773 / 165,843 | 332,014 / 341,588 |
| instructions / decision vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6448 M → 0.6461 M, **+0.20%** |

Every prediction held. `Memo hits` moved by two at four seats on the
performance pool, the one cost row that moved and inside what the predictions
allowed; not traced further, a cost row being a reading. The PR touches the
dispatcher (the `ManaAdded` arm, a trigger subject's referents,
`SourceFilter`), so the audited smoke ran on the engine arm: `fuzz_games
--audit --games 1000 --seed 777`, both pools at two seats and four, with no
error, panic or disagreement (832,267 / 1,666,583 dispatches answered twice on
performance, 876,892 / 1,754,487 on stress).

**Re-recorded 2026-10-14 for A6m's first PR** (#249: the board's queries and
the set a resolution affects, `codebase-state.md` items 242 and 244). No card
joins the registry or the pool (188 registered, 106 pooled). `close_out.py`
against **main** `63e9f47` (#248's merge), in two sittings:
- **engine** `5cda2d0`: the merges, the answers that moved on boards no card
  reaches, and the declaration lists kept to one pass over the battlefield;
- **engine** `ffe634c`, the final code: two commits more, a refusal no engine
  provider reaches (an attack on a departed player) and one shared peel. The
  docs commits after it change no `fuzz_games`.

**Predictions, made before any arm ran (#249's body):** `IDENTICAL` on every
row, gameplay and cost, both pools, at two seats and four; every dispatch
agreed, at `main`'s counts; instructions per decision within ±0.3 points.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, both arms vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, both arms, performance / stress, dispatches agreed | 162,773 / 165,843 | 332,014 / 341,588 |
| instructions / decision vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | `5cda2d0` 0.6442 M → 0.6444 M, **+0.04%**; `ffe634c` 0.6441 M → 0.6449 M, **+0.12%** |

Every prediction held, and no cost row moved. The predictions were written
after `5cda2d0`: as first built, the two declaration lists asked who controls
each candidate twice, which is a frame read once a control-changing row
exists. The audit's candidates lost only a resolving ability's object.

**Re-recorded 2026-10-13 for A6r** (#248: a draw's place counted as it is
drawn, a redirect's destination the resolving spell's, an unbatched
dispatch's error passed on; `codebase-state.md` items 254, 261, 262). No card
joins the registry or the pool (188 registered, 106 pooled). `close_out.py`
against **main** `a60d54c` (#247's merge), one arm:
- **engine** `2a2e5e2`: the three fixes. The commit after it touches only the
  scenario writer and loader, which `fuzz_games` does not run.

**Predictions, made before any arm ran:** `IDENTICAL` on every row of the
performance pool, which holds no card whose answer moved; `IDENTICAL` on
every gameplay row of the stress pool, where item 254 moves an answer only
when the active player's draw step draw is replaced and that player draws
again in the same step under Teferi's Ageless Insight, the Archive, Bard or an
opponent's Notion Thief, a board expected in no game of 200; `Errors`
unchanged; every dispatch agreed; instructions per decision within ±0.3
points.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 162,773 / 165,843 | 332,014 / 341,588 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6440 M → 0.6444 M, **+0.06%** |

Every prediction held.

**The review arm** `aeb4001` (2026-10-14, #248's review): `DrawCounts` folded
into the history, which counts each card of a draw instruction as that card's
draw ends. Predicted `IDENTICAL` on every gameplay row against both `main` and
the engine arm, every dispatch agreed, within ±0.3 points. Against **main**:
**IDENTICAL** on every gameplay row, both pools, at two seats and four; the
same dispatch counts agreed; instructions per decision 0.6439 M → 0.6441 M,
**+0.04%**. Every prediction held.

**Re-recorded 2026-10-13 for A6q** (#247: the invariants as checks,
`engineering-practices.md#invariant-gates`). No card joins the registry or the pool (188
registered, 106 pooled), and no pool moved: the record is the budget's, and
the first reading of the checked sitting. `close_out.py` against **main**
`62361c6` (#246's merge), with two arms and an attribution arm:
- **engine** `55e72ca`: the five sweeps put in a fixed order, the tags, the
  gate, `clippy.toml`, the `release-checked` profile. The docs commits after
  it change no `fuzz_games`;
- **probe** `6c9c0c1`, never pushed: engine with `replacement/gather.rs`'s
  order fix reverted, run once the engine arm read past its prediction.

**Predictions, made before any arm ran:** `IDENTICAL` on every row, gameplay
and cost, both pools, at two seats and four; instructions per decision
within ±0.3 points; every dispatch agreed.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| gameplay rows, probe vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 162,773 / 165,843 | 332,014 / 341,588 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6438 M → 0.6459 M, **+0.33%** |
| instructions / decision, probe vs `main`, the same board | | 0.6438 M → 0.6435 M, **−0.05%** |

**One prediction broke, by a little: +0.33 against ±0.3, and it is one
change.** The replacement gather now orders its off-battlefield sources
before it asks any of them, so every gather where such a source exists
reads each one's timestamp, allocates and sorts, where it asked in the
map's order before. About 0.38 points per decision, on the Commander board,
for a trace that cannot differ by process; inside the 2.5-point budget.
The other four orderings are on paths a decision rarely crosses (a
first-strike step, an X bound, a player's loss, the scenario writer).

**The review arm** `3371336`, where the gather sorts only while the trace is
on (the owner, at review: the floors are worth more than an order no
untraced game reads), against **main**: **IDENTICAL** on every gameplay
row, both pools, at two seats and four; the same dispatch counts agreed;
instructions per decision 0.6440 M → 0.6438 M, **−0.02%**. Traced, 60
stress games still agree under `MTGSIM_HASH_SEED` 1 and 2.

**The event streams, outside the close-out:** both pools' 200-game
`--dump-events` at seed 12345 are byte-identical to `main`'s (193,185 and
198,206 lines). The trace of 60 stress games under `MTGSIM_HASH_SEED` 1 and
2 differs on `main`, in game 32, where the first-strike sweep walks Elvish
Archers and Elvish Warmaster in either order, and agrees on the engine arm.

**The checked sitting, first reading** (16 threads, an idle machine): 200
stress games in 25.2 s under `release-checked` against 0.21 s in release;
CPU per game 1,211 ms, p99 13.2 s, the slowest 14.7 s (seed 12531). 200
performance games in 14.9 s. CI's sitting, 50 stress games at four threads:
14.3 s. Every sitting: 0 errors, 0 panics, 0 turn-limit hits.

**Re-recorded 2026-10-12 for RH-3** (#245: the record's new object, its
applied replacements and its moment, `replacement-architecture.md`
§2b.4–§2b.8). No card joins the registry or the pool (188 registered, 106
pooled). `close_out.py` against **main** `2dae2be` (#244's merge), with two
arms:
- **record** `e51762c`: the ordered applied set, `new_epoch` and its readers,
  `applied` and the destination's cause, and L1–L6's homes;
- **shipped** `ae618f1`: the record arm and decision 5, the two-part dispatch.
  The docs commits after it change no `fuzz_games`.

**Predictions, written before any arm ran (#245's body):**
- record: `IDENTICAL` on every row, gameplay and cost, both pools, at two
  seats and four.
- shipped against record: `performance` gameplay `IDENTICAL`, its cost rows
  moving by the dispatches a Darksteel Colossus window adds; `stress`
  differing where a rider-bearing window carries a trigger, of the order of
  RH-2's 22 four-seat games.
- Instructions per decision, shipped against `main`, between −0.05 and +0.2
  points, and likely within ±0.05.
- Every dispatch agreed.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, record vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| gameplay rows, shipped vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / 2 games of 200 apart |
| `Memo hits`, `main` → shipped, performance / stress | 54,555 → 54,555 / 65,372 → 65,372 | 170,153 → 170,153 / 194,998 → 194,913 |
| `Layer frames`, `main` → shipped, performance / stress | 3,993 → 3,993 / 4,607 → 4,607 | 13,223 → 13,223 / 14,591 → 14,588 |
| `Candidate visits`, `main` → shipped, performance / stress | 41.0 → 41.0 / 44.0 → 43.9 | 161.1 → 161.1 / 143.8 → 143.5 |
| audit, record, performance / stress, dispatches agreed | 162,763 / 165,786 | 331,993 / 341,502 |
| audit, shipped, performance / stress, dispatches agreed | 162,773 / 165,843 | 332,014 / 341,588 |
| instructions / decision, record vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6442 M → 0.6446 M, **+0.07%** |
| instructions / decision, shipped vs `main`, the same board | | 0.6442 M → 0.6449 M, **+0.11%** |

**One prediction broke: `stress` moved far less than predicted.** Two
four-seat games of 200 diverge, and none at two seats. A rider-bearing window
changes a game only when something in its first dispatch acts before the
riders, and on this board that is one thing. In games 72 and 115 (a per-game
diff of the `--dump-events` streams of the record and shipped arms, names
masked) the event exiled an "until" source, and the CR 610.3 return it made
due is now performed in the first dispatch, ahead of the Zombies Kalitas's
rider makes. Three more games only announce their triggers before the riders'
records, with the same events. That ordering is §2b.11's open question about a
rider's records in the play. `main` read 0.6442 M on this sitting, against the
0.6453 M #244's sitting read, so the brief's baseline is re-read here. The
record arm's +0.07% is code-only (the applied set's entries and the record's
`Arc`), and decision 5 adds +0.04. Every dispatch agreed in both arms. The
sittings ran in 137 s, with one more for shipped's callgrind reading.

**§3 fixture rows, shipped, two seats, 50 games / seed 12345:** RH-2's to the
digit on both pools, gameplay and cost.

**The review arm** `afc6c11`, where a batch's riders became a batch of their
own instead of a reopened one, against shipped `ae618f1`: **IDENTICAL** on
every row, gameplay and cost, both pools, at two seats and four; the same
dispatch counts agreed (162,773 / 165,843 and 332,014 / 341,588);
instructions per decision 0.6448 M → 0.6445 M, −0.05%.

**Re-recorded 2026-10-12 for RH-2** (#244: the batch's members, decided
together, `replacement-architecture.md` §2b.6, §2b.8, §2b.10). No card joins
the registry or the pool (188 registered, 106 pooled). `close_out.py` against
**main** `35dffa0` (#243's merge), with three arms:
- **record** `5dfff9f`: one record per batch member, and `LossReason` folded
  into the cause;
- **member** `b286e1b`: the record arm and L7's one set;
- **shipped** `df2e1ee`: the member arm, item 248, and CR 800.4a's exiles as
  one event. The docs commits after it change no `fuzz_games`.

**Predictions, written into #244's body before any arm ran:**
- record: `IDENTICAL` on every row, gameplay and cost, both pools, at two
  seats and four.
- member: gameplay rows `IDENTICAL`, save a four-seat game where a leaving
  player controlled an ability-list source they did not own; Memo hits drop
  wherever a loss is decided, since the frames are of what departs.
- shipped: `performance` gameplay `IDENTICAL`, its cost rows moving; `stress`
  differing where Kalitas dies in the batch that kills an opponent's
  creature, or a Zombie no longer enters between two deaths.
- Instructions per decision, shipped against `main`, between −0.1 and +0.1
  points. §2b.10 priced item 248 at −0.04.
- Every dispatch agreed.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay and cost rows, record vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| gameplay rows, member vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Memo hits`, `main` → member, performance / stress | 54,577 → 54,551 / 65,419 → 65,395 | 170,213 → 170,145 / 195,042 → 194,975 |
| gameplay rows, shipped vs `main`, performance / stress | **IDENTICAL** / 4 games of 200 apart | **IDENTICAL** / 22 games of 200 apart |
| `Layer frames`, `main` → shipped, performance / stress | 4,039 → 3,993 / 4,642 → 4,607 | 13,397 → 13,223 / 14,714 → 14,591 |
| `Board walks`, `main` → shipped, performance / stress | 210 → 209 / 233 → 231 | 440 → 435 / 488 → 484 |
| audit, record and member, performance / stress, dispatches agreed | 162,763 / 165,874 | 331,993 / 341,449 |
| audit, shipped, performance / stress, dispatches agreed | 162,763 / 165,786 | 331,993 / 341,502 |
| instructions / decision, member vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6501 M → 0.6496 M, **−0.07%** |
| instructions / decision, shipped vs `main`, the same board | | 0.6503 M → 0.6453 M, **−0.77%** |

**One prediction broke: instructions per decision, at −0.77%.** The member
arm reads −0.07%, so item 248 is about −0.7 points of it. §2b.10 priced only
the nested batch it removes (−0.04). It said the move's gather "can only hit
the layer memo more often", and did not price that. Before, a destruction's
move was decided after earlier members had performed, and each performance
bumps the layer epoch, so the move's gather re-walked a board that had just
changed. Now every move is decided before any member performs. On the
callgrind board that is about 174 fewer layer frames a game (13,397 → 13,223
at four seats on `performance`), with gameplay `IDENTICAL`, so the drop is
the same games doing less work.

**The `stress` games apart: 4 of 200 at two seats and 22 of 200 at four,
every one item 248's**, by its first difference in a per-game diff of the
event dumps (the `PlayerLost` line masked, the one intended text change):
- **A rider now runs after the whole batch** (CR 615.5): a Kalitas Zombie,
  or a Divine Visitation Angel in its place, enters after every death of the
  check, and after a loss in the same check. Four-seat games 24, 39, 49, 72,
  84, 89, 92, 115, 119, 122, 125, 131, 137, 140, 166 and 200, and two-seat
  161. In two-seat game 11, the loss in that check ended the game first (CR
  104.1), so no Angel is made.
- **An exile replacement's source dying first is still there when the other
  deaths are decided**: Kalitas in four-seat games 41, 110 and 198 and
  two-seat games 115 and 86 (in 86 its owner is now offered Kalitas beside
  another exile, so Replacement prompts moves), and an animated Rest in
  Peace in four-seat games 95 and 147.
- **Four-seat game 54, the reverse**: Humility dies first in batch order. On
  `main` the later deaths were decided after it had left, so an exiling
  ability it had removed had come back, and they went to exile. Now they are
  decided while Humility is still there, so they go to the graveyard. It is
  the same rule (CR 704.3, 614.4) from the other side.

None is L7's: the member arm is `IDENTICAL` on gameplay at both seat counts,
so no pooled game reaches the controlled-source board its fixture found. Every
dispatch agreed in every arm. The sittings ran in 174 s, 81 s for the member
arm's reading, and 23 s for the fixture rows.

**§3 fixture rows, shipped, two seats, 50 games / seed 12345.** The gameplay
rows read TR-3c's to the digit on both pools; only the cost rows move.

| | performance | stress |
|---|---|---|
| Wins by seat | 21 (42.0%) / 29 (58.0%) | 26 (52.0%) / 24 (48.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 27.8 | 27.6 |
| Spells cast | 21.3 | 21.0 |
| Lands played | 16.5 | 17.0 |
| Combat w/ atk | 10.3 | 8.4 |
| Creatures died | 6.7 | 4.4 |
| Damage events | 21.3 | 18.7 |
| Total damage | 54.6 | 54.9 |
| Life changes | 14.9 | 13.4 |
| **Layer walks** | **318** | **390** |
| **Board walks** | **197** | **232** |
| **Memo hits** | **49,385** | **63,565** |
| **Layer frames** | **3,625** | **4,416** |
| **Frames/walk** | **11.38** | **11.31** |
| **Dependency checks** | **6** | **37** |
| **Replacement gathers** | **958** | **1025** |
| **Restriction queries** | **959** | **1027** |
| Mana productions | 62 | 89 |
| Prevention allocations | 0.02 | 0.00 |
| Replacement prompts | 0.20 | 0.64 |
| Max batch depth | 5 | 4 |
| Decisions | 182 | 256 |
| Priority decisions | 68 | 104 |
| Actions reversed | 0.2 | 0.2 |
| Triggers placed | 2.0 | 2.0 |
| Windows past gate | 31.2 | 52.2 |
| Candidate visits | 36.9 | 55.6 |
| Trigger matches | 3.0 | 2.9 |

**Re-recorded 2026-10-11 for RH-1** (`replacement/rh-1-act-and-cause`: the
act and the cause, `replacement-architecture.md` §2b). No card joins the
registry or the pool (188 registered, 106 pooled): Guerrilla Tactics was
withdrawn under §2b.10's rule (`codebase-state.md` item 249), so the engine
arm is also the shipped one. `close_out.py` against **main** `661c4a9`
(#242's merge), with one arm: **engine** `8d5d535`, every commit of the PR
that changes a `fuzz_games` (the docs and pictures after it change none).

**Predictions, from the brief, before any arm ran:**
- engine `IDENTICAL` to `main` on every row, gameplay and cost, on both
  pools at two seats and four. RH-1 renames what a record says and decides
  nothing from it: no pooled card reads a cause, and the folds keep every
  answer the old fields gave.
- Every dispatch agreed.
- Instructions per decision within ±0.3%, the stamp growing from a
  resolution to a cause.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 162,763 / 165,874 | 331,993 / 341,449 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6498 M → 0.6510 M, **+0.18%** |

Every prediction held. The audit's counts are TR-3c's shipped arm's to the
digit, as an `IDENTICAL` pool should read. The copies report found no near-copy
and no shared shape. Its sixteen "same composition" pairs are the cause
threaded through callers that already existed (`emit_event_caused` beside
`cause`, `paying_cost` beside `plan_payment`). The sitting ran in 120 s.

**§3 fixture rows:** unchanged, since the engine arm is `IDENTICAL` on both
pools. TR-3c's tables below stand.

**After the review round** (`2146713`, every emitter naming its cause and the
batch carrying none, `replacement-architecture.md` §2b.11 decision 11), the
same sitting against `main` `661c4a9`: gameplay rows **IDENTICAL** on both
pools at two seats and four, the audit's counts the same to the digit, and
instructions per decision 0.6499 M → 0.6501 M, **+0.03%**. The per-member
restamp and the batch's cause were most of the first reading's +0.18%. The
copies report found no near-copy and no shared shape. 104 s.

**Re-recorded 2026-10-09 for TR-3c** (#239: the reflexive trigger, and items
229, 225, 103 and 99's first half). Cornered Crook joins the registry, not
the pool (187 → 188 registered, 106 pooled), so the `stress` §3 column is a
new baseline and `performance`'s stands. `close_out.py` against **main**
`50cd3b3` (#238's merge), with two arms: **engine** `77619db` (every engine
commit, the card written and not registered) and **shipped** `43c1e81` (the
registration and the resolving object's leg; the commits after it change no
`fuzz_games`).

**Predictions, before any arm ran:**
- engine `IDENTICAL` to `main` on `performance`, gameplay and cost rows, at
  two seats and four. No pooled card chooses a source of damage, reads
  "another" at resolution or prints "when you do"; the frames carry the same
  characteristics, and `GameEvent` (72 bytes) and `GameAction` (112) are the
  sizes they were.
- engine on `stress` `IDENTICAL`, or apart in a few games, each traced to a
  source choice item 99 widened or a shield item 225 kept.
- Every dispatch agreed.
- Instructions per decision, engine against `main`, within ±0.3%.
- shipped `IDENTICAL` to `main` on `performance`, the Crook unpooled;
  `stress` differing by the pool.
- Reachability: the Crook cast in about half of the games.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / 1 game of 200 apart | 2 games apart / 3 games apart |
| cost rows, engine vs `main` | as gameplay: unmoved where it is `IDENTICAL` | moved with the games apart (`Layer walks` 731 → 729 performance, 977 → 981 stress) |
| audit, engine, performance / stress, dispatches agreed | 162,763 / 171,448 | 331,993 / 361,979 |
| gameplay rows, shipped vs `main`, performance / stress | **IDENTICAL** / differ (the pool) | engine's 2 games apart / differ (the pool) |
| audit, shipped, performance / stress, dispatches agreed | 162,763 / 165,874 | 331,993 / 341,449 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6495 M → 0.6506 M, **+0.17%** |

**One prediction broke: `performance` at four seats.** Diffed game by game,
two of 200 games differ from `main`. In both, a creature died in the
state-based check that made its owner lose, and left the game with them (CR
800.4a) before that check's triggers were found. Blood Artist's "another
creature dies" asks its filter of the creature, and on `main` the filter
asked the store for the object first, found it gone, and the matcher read the
`Err` as no: a missed trigger, reachable and wrong today. Item 103's frame
half reads the object only for the leaves no frame answers, so the record's
CR 603.10a frame says it was a creature and Blood Artist triggers (in the
second game it is the departing player's own Blood Artist, which triggers and
is not put on the stack, CR 800.4d). `phase_tr3c_integration_test` pins it,
and fails with the eager read put back. The prediction missed it because it
read item 103's half as a damage source's, and a trigger's subject asks the
same filter.

**The `stress` games apart are all CR 609.7a's choice**, diffed the same way:
at two seats, one game, where Circle of Protection: Red is offered Blessed
Wine as it last existed, which its waiting delayed trigger names (item 99's
third leg); at four seats, three games, each at a Circle activation offered a
source a waiting shield or stack object names (items 99 and 225). Every
dispatch agreed in every arm. The sitting ran in 144 s.

**Reachability**, shipped, `--require "Cornered Crook"`, `stress`, 200 games:
cast 119 times in 95 games (48%) at two seats, and 95 times in 86 (43%) at
four. Before registering, 200 `stress` games at seed 12345 with the Crook
required read no error, panic or turn-limit game at either seat count, the
audit agreeing; their event dump holds 104 reflexive entries made and 23
triggered, each right after a sacrifice.

**§3 fixture rows, shipped, two seats, 50 games / seed 12345.** `performance`
reads TR-3b's to the digit; `stress` is a new baseline.

| | performance | stress |
|---|---|---|
| Wins by seat | 21 (42.0%) / 29 (58.0%) | 26 (52.0%) / 24 (48.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 27.8 | 27.6 |
| Spells cast | 21.3 | 21.0 |
| Lands played | 16.5 | 17.0 |
| Combat w/ atk | 10.3 | 8.4 |
| Creatures died | 6.7 | 4.4 |
| Damage events | 21.3 | 18.7 |
| Total damage | 54.6 | 54.9 |
| Life changes | 14.9 | 13.4 |
| **Layer walks** | **320** | **392** |
| **Board walks** | **199** | **234** |
| **Memo hits** | **49,407** | **63,587** |
| **Layer frames** | **3,671** | **4,455** |
| **Frames/walk** | **11.46** | **11.36** |
| **Dependency checks** | **6** | **37** |
| **Replacement gathers** | **958** | **1025** |
| **Restriction queries** | **959** | **1027** |
| Mana productions | 62 | 89 |
| Prevention allocations | 0.02 | 0.00 |
| Replacement prompts | 0.20 | 0.64 |
| Max batch depth | 5 | 4 |
| Decisions | 182 | 256 |
| Priority decisions | 68 | 104 |
| Actions reversed | 0.2 | 0.2 |
| Triggers placed | 2.0 | 2.0 |
| Windows past gate | 31.2 | 52.2 |
| Candidate visits | 37.1 | 55.7 |
| Trigger matches | 3.0 | 2.9 |

**The review round (2026-10-10)**, after the sitting: typed filter
refusals, "another" in costs, the reflexive check reading "that action" and
a record's place in its turn, and one rule for a stack object's last known
information. Predicted `IDENTICAL` to the pre-review binary: Cornered Crook's
"that action" is its "you may" sacrifice, the same records; a record's place
is the same number whoever reads it; in release a refusal reads as no, as
before; no registered card writes "another" in a cost; and a trigger's source
LKI comes from the same frame by one road instead of two. `fuzz_ab.py`, pre
`43c1e81` against the review's `6f04a0f`, 200 games at seed 12345: every row
outside timing **IDENTICAL** on both pools at two seats and four. The fixture
rows above stand. A debug build, whose asserts the release fuzz compiles out,
played 60 `stress` games at each seat count, the Crook required, without one
firing.

**Measured 2026-10-09 for TR-3b's dev GUI notes** (#238: item 234's
`UntilReturnId` and `UntilReturnMade` record, the hover's columns and the
Waiting panel's returns). No card registered and no pool changed, so no §3
table is re-recorded. `close_out.py` against **main** `cf0fbf6` (#237's
merge), one arm: **engine** `258129f` (every engine commit; the dev GUI and
docs commits build the same `fuzz_games`).

**Predicted at the build:** every gameplay and cost row `IDENTICAL` on both
pools at two seats and four, since the record is read by no trigger kind
(`EventKind::from_record` is `None`) and by no counter row, and the id is
read only for display; the audit's dispatch count up by one per "until"
exile, as #233's creation record moved it; instructions per decision within
±0.3%.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay and cost rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, `main`, performance / stress, dispatches agreed | 162,715 / 171,434 | 333,105 / 359,864 |
| audit, engine, performance / stress, dispatches agreed | 162,763 / 171,446 | 333,199 / 359,903 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6495 M → 0.6496 M, **+0.02%** |

Every prediction held. Each counter file reads `main`'s to the digit outside
the timing lines and the audit's count; the triggers agreed are the same in
both arms (659 / 523, 1,725 / 1,251). The sitting ran in 110 s.

**Re-recorded 2026-10-08 for TR-3b** (the returns and "until": item 223's
row half, `Effect::Remember`, `ReturnToBattlefield` with CR 303.4f/g, CR
610.3's returns). Flickerwisp and Banishing Light join the registry and the
pool (185 → 187 registered, 104 → 106 pooled), and Cobbled Wings costs its
printed {2} (item 226), so both §3 columns are new baselines.
`close_out.py` against **main** `bf406d3` (#233's merge), with two arms:
**engine** `7030a47` (every engine commit, the two cards written and not
registered) and **shipped** (item 226 and the registration).

**Predictions, before any arm ran:**
- engine `IDENTICAL` to `main` on both pools, gameplay and cost rows, at two
  seats and four. No registered card's ability makes a "for as long as"
  row, so the narrowed sweep ends what it ended before. A row an ability
  makes now names the permanent, which nothing that decides play reads. The
  new primitives have no registered user, and the held window changes when
  records flush, not what they say.
- Every dispatch agreed.
- Instructions per decision, engine against `main`, within ±0.3%.
- shipped differing from `main` on both pools by the pool.
- Reachability: each card cast in about half of the games.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Candidate visits`, `main` → engine, performance / stress | 44.8 → 44.8 / 37.9 → 37.9 | 140.3 → 140.3 / 158.1 → 157.5 |
| audit, engine, performance / stress, dispatches agreed | 165,363 / 166,572 | 337,395 / 349,829 |
| gameplay rows, shipped vs `main`, performance / stress | differ (the pool) / differ (the pool, item 226) | differ (the pool) / differ (the pool, item 226) |
| audit, shipped, performance / stress, dispatches agreed | 162,715 / 171,434 | 333,105 / 359,864 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6432 M → 0.6434 M, **+0.04%** |

Every prediction held but one cost row. `Candidate visits` fell from 158.1 to
157.5 at four seats on `stress`, with gameplay unchanged. That is the look-back
gate's narrowing. A spell's "until end of turn" row used to put the spell
in `ability_list_sources`, so a four-seat player's loss, which departs
everything they own, took a snapshot for it. The row outlives its source
(CR 611.2a), so no list changes and no snapshot is needed. Every other cost
row read `main`'s to the digit. The audit agreed on every dispatch, and the
sitting ran in 118 s.

**Reachability**, shipped, `--require "Flickerwisp,Banishing Light"`,
`stress`, 200 games. At two seats, Flickerwisp was cast 160 times in 112
games (56%) and Banishing Light 158 times in 110 (55%). At four seats, 103
times in 91 games (46%) and 112 times in 88 (44%). Before registering, 200
`stress` games at seed 12345 with each card required read no error, panic or
turn-limit game at either seat count, and moved average turns by about one
at most. Their event dumps hold 126 returns from exile through Flickerwisp
and 42 through Banishing Light's "until".

**The review round** (after the sitting): the until-event became any
`TriggerEvent`, CR 111.8 landed, and the 611.2b predicate moved onto
`Duration`. Predicted identical to shipped, since every registered "until"
waits for a leaving, matched now by the trigger matcher instead of by hand.
A token exiled by Flickerwisp or Banishing Light ceases to exist before any
return could find it. `fuzz_ab.py` against shipped `a8fc1da`, 200 games at
seed 12345: every row outside timing **IDENTICAL** on both pools at two seats
and four. The fixture rows below stand.

**§3 fixture rows, shipped, two seats, 50 games / seed 12345.** Both columns
are new baselines.

| | performance | stress |
|---|---|---|
| Wins by seat | 21 (42.0%) / 29 (58.0%) | 26 (52.0%) / 24 (48.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 27.8 | 26.6 |
| Spells cast | 21.3 | 20.7 |
| Lands played | 16.5 | 16.6 |
| Combat w/ atk | 10.3 | 8.7 |
| Creatures died | 6.7 | 5.9 |
| Damage events | 21.3 | 19.6 |
| Total damage | 54.6 | 59.2 |
| Life changes | 14.9 | 14.3 |
| **Layer walks** | **320** | **387** |
| **Board walks** | **199** | **231** |
| **Memo hits** | **49,407** | **62,842** |
| **Layer frames** | **3,671** | **4,503** |
| **Frames/walk** | **11.46** | **11.62** |
| **Dependency checks** | **6** | **21** |
| **Replacement gathers** | **958** | **987** |
| **Restriction queries** | **959** | **991** |
| Mana productions | 62 | 83 |
| Prevention allocations | 0.02 | 0.04 |
| Replacement prompts | 0.20 | 1.90 |
| Max batch depth | 5 | 5 |
| Decisions | 182 | 239 |
| Priority decisions | 68 | 92 |
| Actions reversed | 0.2 | 0.1 |
| Triggers placed | 2.0 | 2.4 |
| Windows past gate | 31.2 | 51.0 |
| Candidate visits | 37.1 | 56.4 |
| Trigger matches | 3.0 | 3.5 |

**Re-recorded 2026-10-08 for TR-3a's dev GUI notes** (#233: item 223's event
half, a source that left dealing its damage as it last existed, the delayed
trigger's creation record and the Waiting panel). Loxodon Warhammer joins the
registry, not pooled (184 → 185), so the `stress` §3 column is a new baseline;
nothing moves `performance`. `close_out.py` against **main** `08592d4` (#232's
merge), with two arms: **warhammer** `e313877` (the card registered, nothing
else) and **shipped** `3d4cd62` (every engine commit; the dev GUI commit after
it builds the same `fuzz_games`).

**Predictions, before any arm ran:** both arms `IDENTICAL` on `performance`,
gameplay and cost rows, at two seats and four, since no pooled card's ability
deals damage or creates a delayed trigger and the lifelink and deathtouch
readers walk the layers as `has_keyword` did; `stress` differing from `main`
by the pool; shipped `IDENTICAL` to warhammer on `stress`, since the life an
ability gains changes only the source its record names and the creation
record is read by no trigger and no counter row; instructions per decision
within ±0.3%; every dispatch agreed.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, warhammer vs `main`, performance / stress | **IDENTICAL** / differ (the pool) | **IDENTICAL** / differ (the pool) |
| gameplay rows, shipped vs `main`, performance / stress | **IDENTICAL** / differ (the pool) | **IDENTICAL** / differ (the pool) |
| gameplay and cost rows, shipped vs warhammer, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, warhammer, performance / stress, dispatches agreed | 165,363 / 166,508 | 337,395 / 349,698 |
| audit, shipped, performance / stress, dispatches agreed | 165,363 / 166,572 | 337,395 / 349,829 |
| instructions / decision, shipped vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6432 M → 0.6432 M, **−0.00%** |

Every prediction held. The cost rows on `performance` read `main`'s to the
digit in both arms, and shipped's cost rows on `stress` read warhammer's. The
shipped-against-warhammer row is read from the sitting's own outputs through
`fuzz_ab`'s comparison, since `close_out.py` compares each arm with the first.
The only trace of the creation record is the audit's: 64 and 131 more
dispatches on `stress`, where Blessed Wine and Final Fortune are, every one
agreed. The sitting ran in 127 s.

**Reachability**, shipped, `--require "Loxodon Warhammer"`, `stress`, 200
games: cast 151 times in 112 games (56%) at two seats, about 1.2 copies a
deck, and 123 times in 112 games (56%) at four, about 2.5.

**§3 fixture rows, shipped, two seats, 50 games / seed 12345.** `stress` is a
new baseline; `performance` keeps TR-3a's rows to the digit.

| | performance | stress |
|---|---|---|
| Wins by seat | 28 (56.0%) / 22 (44.0%) | 29 (58.0%) / 21 (42.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 28.4 | 27.9 |
| Spells cast | 22.2 | 22.5 |
| Lands played | 16.7 | 17.4 |
| Combat w/ atk | 10.4 | 9.2 |
| Creatures died | 7.2 | 5.6 |
| Damage events | 21.2 | 20.7 |
| Total damage | 57.0 | 55.4 |
| Life changes | 15.0 | 15.5 |
| **Layer walks** | **334** | **425** |
| **Board walks** | **205** | **246** |
| **Memo hits** | **51,433** | **64,664** |
| **Layer frames** | **3,779** | **4,848** |
| **Frames/walk** | **11.32** | **11.40** |
| **Dependency checks** | **47** | **27** |
| **Replacement gathers** | **988** | **1056** |
| **Restriction queries** | **989** | **1059** |
| Mana productions | 70 | 92 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.26 | 0.46 |
| Max batch depth | 5 | 6 |
| Decisions | 192 | 259 |
| Priority decisions | 69 | 99 |
| Actions reversed | 0.2 | 0.2 |
| Triggers placed | 2.3 | 1.8 |
| Windows past gate | 42.7 | 34.5 |
| Candidate visits | 47.8 | 38.8 |
| Trigger matches | 3.7 | 2.1 |

**The dev GUI's own reading**, `cargo run --release --example prompt_cost` on
`large.scenario`, `main` against the branch: every allocation count the same
but the editor's views, one more each (the registry's 185th name in the
search list); the times within the machine's noise (the warm snapshot 414.0 →
401.6 µs median). The board holds no delayed trigger and no extra turn, so the
Waiting view costs one empty read.

**Re-recorded 2026-10-07 for TR-3a** (the delayed-trigger registry;
`triggers-architecture.md` §12). Final Fortune and Blessed Wine join the
registry, neither pooled (182 → 184), so the `stress` §3 column is a new
baseline; item 222 moves the `performance` column's cost rows and none of its
gameplay. `close_out.py` against **main** `570eadd` (#231's merge), with three
arms: **item222** `b79a1bf`, **registry** `2c165a9` (the last engine commit,
the cards unregistered) and **shipped** `591ce93`. A second sitting read
item222's instructions alone.

**Predictions, before any arm ran:** item222 and registry `IDENTICAL` on every
gameplay row, both pools, two seats and four; `Candidate visits` back near
their pre-Cryptoplasm 45.1 and 124.4 a game on `performance`; shipped
`IDENTICAL` on `performance` and a re-record on `stress`; instructions per
decision down by at most a few percent for item222, the registry within +0.5%
of it.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, item222 vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| gameplay rows, registry vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Candidate visits`, `main` → item222 = registry, performance / stress | 797.4 → 44.8 / 215.9 → 49.4 | 2,090.8 → 140.3 / 1,511.2 → 167.9 |
| `Windows past gate`, the same | 60.6 → 40.4 / 51.4 → 44.8 | 151.8 → 110.2 / 165.4 → 138.0 |
| `Memo hits`, the same | 57,266 → 56,507 / 65,552 → 65,386 | 176,705 → 174,734 / 251,486 → 250,143 |
| audit, registry, performance / stress, dispatches agreed | 165,363 / 170,317 | 337,395 / 381,392 |
| gameplay rows, shipped vs `main`, performance / stress | **IDENTICAL** / differ (the pool) | **IDENTICAL** / differ (the pool) |
| instructions / decision, item222 vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6518 M → 0.6439 M, **−1.21%** |
| instructions / decision, registry vs `main`, the same board | | 0.6519 M → 0.6431 M, **−1.35%** |

Every prediction held. The registry's own cost, by the two readings, is about
−0.1% against item222, though `GameEvent` grew from 64 to 72 bytes and every
dispatch and every move probes the empty registry; a code-only change moves
±0.3%, and the refactored arm matcher may have saved what those cost. The
cost rows of registry and item222 agree to the digit: the new
`AbilityResolved` kind took no window past the gate on these pools. The
sittings ran in 158 s and 77 s.

**Reachability**, shipped, `--require "Final Fortune,Blessed Wine"`, `stress`,
200 games. At two seats, about 1.2 copies a deck: Final Fortune cast 129 times
in 127 games (64%), Blessed Wine 135 times in 101 (50%). At four, about 2.4
copies: Final Fortune 7 times in 7 games, Blessed Wine 99 in 88 (44%). In
natural `stress` decks, before the owner added Blessed Wine, Final Fortune ended
29 of 200 two-seat games at its extra turn. Floors 2 and 3, CI's release
`clone_bound_test`: ≤ 41 allocations and ≤ 94.4 KB a clone over 196 readings,
CV-1b's worst cases unchanged.

**§3 fixture rows, shipped, two seats, 50 games / seed 12345.** `stress` is a
new baseline; `performance` keeps CV-1b's gameplay rows to the digit, and its
cost rows are item 222's.

| | performance | stress |
|---|---|---|
| Wins by seat | 28 (56.0%) / 22 (44.0%) | 25 (50.0%) / 25 (50.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 28.4 | 27.6 |
| Spells cast | 22.2 | 23.2 |
| Lands played | 16.7 | 17.1 |
| Combat w/ atk | 10.4 | 9.2 |
| Creatures died | 7.2 | 5.3 |
| Damage events | 21.2 | 20.3 |
| Total damage | 57.0 | 57.8 |
| Life changes | 15.0 | 15.1 |
| **Layer walks** | **334** | **415** |
| **Board walks** | **205** | **244** |
| **Memo hits** | **51,433** | **65,298** |
| **Layer frames** | **3,779** | **4,853** |
| **Frames/walk** | **11.32** | **11.70** |
| **Dependency checks** | **47** | **30** |
| **Replacement gathers** | **988** | **1043** |
| **Restriction queries** | **989** | **1045** |
| Mana productions | 70 | 90 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.26 | 0.86 |
| Max batch depth | 5 | 7 |
| Decisions | 192 | 246 |
| Priority decisions | 69 | 93 |
| Actions reversed | 0.2 | 0.3 |
| Triggers placed | 2.3 | 2.1 |
| Windows past gate | 42.7 | 53.2 |
| Candidate visits | 47.8 | 59.6 |
| Trigger matches | 3.7 | 2.9 |

**The review round, 2026-10-08:** four engine commits — the names, item 224,
`delayed_occurrences` in named steps, and `source_frame`. `close_out.py`
against **tr3a_landed** `141b85b` (TR-3a as opened), one arm,
**tr3a_review** `206552f`. **Predictions, before the arms ran:** every
gameplay row and the dispatcher's counters `IDENTICAL`, since no pooled card
creates a delayed trigger and the two new registry loops run over an empty
registry; instructions per decision within ±0.3%.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, tr3a_review vs tr3a_landed, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, tr3a_review, performance / stress, dispatches agreed | 165,363 / 184,810 | 337,395 / 357,790 |
| instructions / decision, tr3a_review vs tr3a_landed, the same board | | 0.6436 M → 0.6436 M, **−0.01%** |

Every prediction held: `Candidate visits` read 44.8 and 140.3 a game on
`performance` in both arms. `--require "Final Fortune,Blessed Wine"` on
`stress` reads the landing's counts to the game, each spell now framed as it
leaves the stack. The sitting ran in 125 s.

**Measured 2026-10-07 for CV-1b's dev GUI notes** (#231). Two engine
changes, both records no trigger reads: `AbilityFizzled` and
`AbilityCountered` named by identity, and `Targeted` at the three places CR
601.2c's announcement is final, with `AbilityActivated` moved after the
costs. No pool changed, so the §3 tables stand. `close_out.py` against
**main** `7037db4` (#230's merge), one arm, **engine** `b403c93`, the last
engine commit.

**Predictions, before any arm ran:** every gameplay row `IDENTICAL`; the
event and dispatch counts up by the `Targeted` records; instructions per
decision up by at most 0.5%.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| cost rows, engine vs `main` | none moved | none moved |
| audit, dispatches agreed, `main` → engine, performance / stress | 163,154 → 165,363 / 168,380 → 170,317 | 332,406 → 337,395 / 377,171 → 381,392 |
| audit, triggers agreed, both arms, performance / stress | 750 / 452 | 1,798 / 1,329 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6508 M → 0.6520 M, **+0.18%** |

Every prediction held. The added dispatches are the `Targeted` records, each
refused at the gate since no trigger reads the kind, and no trigger count
moved. `GameEvent` stays 64 bytes. The close-out ran in 99 s. The review
round's engine commit, a `controller` on `SpellFizzled` and `SpellCountered`
to mirror their ability twins, was not re-measured: two fields on records no
trigger reads, the owner's call for small fixes.

**Re-recorded 2026-10-06 for CV-1b** (copies that last, and CR 400.7's new
object; `copy-effects-architecture.md` §7d). Cryptoplasm joins
`PERFORMANCE_POOL` (103 → 104), and on `stress` Mirrorform's copies now last
until the end of the game, so **both §3 columns are a new baseline.**
`close_out.py` against **main** `d7af3cd` (#229's merge), with four arms:
**rule** `3092567` (the prune, targets by identity, the applied set's key),
**combat** `6415df8` (CR 506.4's removal), **engine** `d8be020` (all but
Cryptoplasm's registration) and **shipped** `950d088`. Two later sittings:
**rulefix** `dde1b09`, the rule arm with `84b999c`'s fix on a throwaway
branch, and shipped again at `84b999c`, the last code commit, for the budget
board's new reading.

**Predictions, before any arm ran:** rule `IDENTICAL` on every gameplay row,
its cost rows a little lower, instructions per decision within ±0.3%; combat
moving a few games; engine `IDENTICAL` on `performance` wherever combat is, and
`stress` moving through Mirrorform; shipped a re-record.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, rule vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Candidate visits`, `main` → rule, performance / stress | 45.1 → 44.8 / 44.3 → 44.0 | 124.4 → 119.5 / 166.1 → 165.4 |
| gameplay rows, combat vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | differ, 9 rows / differ, 6 rows |
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / differ, 14 rows | differ / differ |
| `Candidate visits`, `main` → engine, stress | 44.3 → 108.1 | 166.1 → 173.7 |
| `Windows past gate`, `main` → shipped, performance / stress | 27.3 → 60.6 / 33.6 → 51.4 | 70.6 → 151.8 / 107.0 → 165.4 |
| `Candidate visits`, `main` → shipped, performance / stress | 45.1 → 797.4 / 44.3 → 215.9 | 124.4 → 2,091.3 / 166.1 → 1,511.6 |
| audit, shipped, performance / stress, dispatches agreed | 163,154 / 168,380 | 332,406 / 377,171 |
| instructions / decision, rule vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.7528 M → 0.7625 M, **+1.29%** |
| instructions / decision, rulefix vs `main`, the same board | | 0.7526 M → 0.7543 M, **+0.23%** |
| instructions / decision, shipped at `84b999c` vs `main`, the same board (the games differ: not a budget reading) | | 0.7527 M → 0.6546 M, −13.03% |

Every other prediction held: the rule arm's audit agreed on as many dispatches
as `main`'s, and its cost rows fell where a pruned row stops being visited.
The sittings ran in 173 s, 84 s and 84 s. **Three moves nobody predicted:**
- **The rule arm's +1.29% against ±0.3.** Joined by function, nearly all of it
  was `replacement::gather`: the applied set's new key looked up each
  permanent's zone-change epoch on every gather, though only the counter leg
  builds a key. With the lookup moved into that leg's loop (`84b999c`), the
  same arm read +0.23%. That is the budget's reading. The rule arm is the
  last whose counters are identical, since the combat fix moves four-seat
  games.
- **The dispatcher's gate** (`codebase-state.md` item 222). On `performance`
  with Cryptoplasm in the pool, `Windows past gate` doubles and `Candidate
  visits` rises about seventeenfold. A copy row that carries a triggered
  ability adds the battlefield to `unattributed_trigger_zones`, so every
  window visits every permanent while one exists. Cryptoplasm's copies always
  carry its upkeep trigger. The engine arm's `stress` column shows the same
  through Mirrorform's lasting copies (44.3 → 108.1 at two seats). No game is
  wrong; it costs instructions. ~30 lines, slotted TR-3a.
- **The budget board's −13%, against no prediction**, since its games differ.
  There `Candidate visits` read 294.6 → 6,068.2 a game, and the run's
  instructions still fell, from about 8,910 M to 7,330 M (`Decisions` 592 →
  560 a game, `Spells cast` 62.5 → 56.8). The visits are not where a game's
  instructions go, though nothing here prices them; item 222's arm will.

**Reachability**, shipped, `--require Cryptoplasm`, 200 games. At two seats:
cast 165 times and resolved 164, in 115 games (58%), at 1.45 copies a deck. At
four seats: 112 and 110, in 92 games (46%), at 2.85 copies. Floors 2 and 3,
CI's release `clone_bound_test`: ≤ 41 allocations and ≤ 94.4 KB a clone over 199 readings (MA-1's ≤ 39 and ≤ 100.0 KB over 207), the bytes' high-water at `performance` 12346's turn 80.

**§3 fixture rows, shipped, two seats, 50 games / seed 12345.** These are a
new baseline for both columns; MA-1's block below holds the last one.
`84b999c`, after this arm, moves no counter (the rulefix arm).

| | performance | stress |
|---|---|---|
| Wins by seat | 28 (56.0%) / 22 (44.0%) | 25 (50.0%) / 24 (48.0%) |
| Wins by effect | 0 | 1 |
| Avg turns | 28.4 | 27.0 |
| Spells cast | 22.2 | 20.1 |
| Lands played | 16.7 | 16.1 |
| Combat w/ atk | 10.4 | 8.9 |
| Creatures died | 7.2 | 5.2 |
| Damage events | 21.2 | 18.5 |
| Total damage | 57.0 | 47.6 |
| Life changes | 15.0 | 15.6 |
| **Layer walks** | **334** | **400** |
| **Board walks** | **205** | **245** |
| **Memo hits** | **51,995** | **70,354** |
| **Layer frames** | **3,783** | **4,686** |
| **Frames/walk** | **11.33** | **11.73** |
| **Dependency checks** | **47** | **12** |
| **Replacement gathers** | **988** | **1002** |
| **Restriction queries** | **989** | **1005** |
| Mana productions | 70 | 93 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.26 | 1.30 |
| Max batch depth | 5 | 4 |
| Decisions | 192 | 293 |
| Priority decisions | 69 | 117 |
| Actions reversed | 0.2 | 0.2 |
| Triggers placed | 2.3 | 1.4 |
| Windows past gate | 61.0 | 48.9 |
| Candidate visits | 608.7 | 175.3 |
| Trigger matches | 3.7 | 2.2 |

**The review round** (2026-10-07), one more sitting: **head** `84b999c`, the
first round's last code commit, against **review** `21b4cbd` (the renames,
and items 218 and 221). Expected, though not written down before the arm
ran: every gameplay row `IDENTICAL`, since a retired row was hidden and its
statics' rows inert; the cost rows a little lower; instructions within ±0.3%.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, review vs head, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Memo hits`, head → review, performance / stress | 57,541 → 57,266 / 65,636 → 65,552 | 177,007 → 176,705 / 251,637 → 251,486 |
| audit, review, performance / stress, dispatches agreed | 163,154 / 168,380 | 332,406 / 377,171 |
| instructions / decision, review vs head, callgrind, the budget board | | 0.6541 M → 0.6506 M, **−0.54%** |

The saving ran past the band, in the expected direction: a re-copied
Cryptoplasm's walk no longer grows a row per copy. Not attributed by
function. The sitting ran in 103 s.

**Measured 2026-10-06 for the dev GUI audit** (`roadmap-v2.md` A6g's last
PR). Two engine changes, neither on a release game's path:
`GameState::audit_each_frame_once`, the layer memo's audit checking each frame
once inside a read, which is `read()` in a release build and which
`fuzz_games` never calls; and the writer's report of a token, which no fuzz
game writes. No pool changed, so the §3 tables stand. `close_out.py` against
**main** `00a9b44` (#227's merge), one arm, **engine** `18a52c6`, the last
engine commit.

**Predictions, before any arm ran:** every gameplay and cost row
`IDENTICAL`, both pools, two seats and four; instructions per decision
within ±0.3%.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| cost rows, engine vs `main` | none moved | none moved |
| audit, engine, performance / stress, dispatches agreed | 164,309 / 173,758 | 324,859 / 355,449 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.7527 M → 0.7527 M, **−0.01%** |

Every prediction held. The close-out ran in 110 s. What the audit's scope
does for a debug window is `engineering-practices.md#what-one-prompt-costs-the-window`'s reading, not
this table's: the release binary `fuzz_games` builds has no audit.

**Measured 2026-10-06 for the editor's advanced settings, first part**
(`setup-architecture.md` §8's ✅ section). The engine's one change: a counter
count saturates at `u32::MAX` where its add overflowed, which no game
reaches, so no pool changed and the §3 tables stand. `close_out.py` against
**main** `f5a5f20` (#226's merge), one arm, **engine** `62f1fa5`, the fix.

**Expected, though not written down before the arms ran:** every gameplay and
cost row `IDENTICAL`, both pools, two seats and four; instructions per
decision within ±0.3%.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| cost rows, engine vs `main` | none moved | none moved |
| audit, engine, performance / stress, dispatches agreed | 164,309 / 173,758 | 324,859 / 355,449 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.7520 M → 0.7521 M, **+0.01%** |

As expected. The close-out ran in 106 s. The PR's later engine commit
(`fb890cf`: history counts and P/T totals saturating, and the loader
beginning only the last rotation's turns) was not re-measured, the owner's
call for small fixes; the P/T add sits on the layer pass's path.

**Measured 2026-10-06 for SU-8** (what happened, from the trace;
`setup-architecture.md` §8's ✅ section). The sink writes nothing unless
`--trace` asks, so no game moves and no pool changed: the §3 tables stand.
`close_out.py` against **main** `6b6d61e` (#225's merge), one arm, **engine**
`8bfeb01`, the last code commit.

**Predictions, before any arm ran** (the PR body): every gameplay and cost row
`IDENTICAL`, both pools, two seats and four; instructions per decision within
±0.3%; with `--trace`, the `pipeline` record's new field the only change in a
trace's text, beside the header's commit.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| cost rows, engine vs `main` | none moved | none moved |
| audit, engine, performance / stress, dispatches agreed | 164,309 / 173,758 | 324,859 / 355,449 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.7530 M → 0.7522 M, **−0.10%** |

Every prediction held. The traces: both arms' release `fuzz_games` traced ten
games a sitting at seed 12345, each pool at two seats and four, 40 games and
402,318 lines with 92,494 `pipeline` records. With the `prohibited` field taken
from the engine arm's records and the header's commit from both, every file
matched line for line; the field named 1,066 "can't"s. The close-out ran in
94 s.

**Re-recorded 2026-10-05 for MA-1** (the inventory and the exact mana check;
`mana-architecture.md` §10's ✅ section). Its gate offers a card or ability
exactly when a payment covers it, where `find_mana_sources`' greedy count
offered what none did and hid what one did, so the agent's stream moves; its
last commit pools Krark-Clan Ironworks and Doubling Cube. **Both §3 columns
are a new baseline, and so is the ratchet.** `close_out.py` against **main**
`a1815e3` (#224's merge), with `mana-architecture.md` §5's arms: **counter**
`66a0c6c`, **inert** `ced375f`, **window** `c6cae27`, **cost** (a throwaway
patch on `eabdc9e`: today's greedy answers, read as counts per type, the exact
check run black-boxed), **shipped** `eabdc9e` and **pooled** `2e16467`.

**Predictions, before any arm ran** (the PR body): counter and inert
`IDENTICAL`, "Actions reversed" 22.4 a game on the budget board; window
`IDENTICAL`, −0.6 points; cost `IDENTICAL`, −3.0 points (−0.6 the window's,
−2.4 the gate's; −2 to −4); shipped differs, "Actions reversed" 0–1 and about
30 fewer decisions a game at first order.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, counter, inert, window and cost vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL**, each | **IDENTICAL** / **IDENTICAL**, each |
| `Memo hits`, `main` → cost, performance / stress | 68,817 → 65,502 / 78,652 → 76,206 | 179,631 → 175,387 / 233,500 → 231,116 |
| instructions / decision, window vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6257 M → 0.6181 M, **−1.22%** |
| instructions / decision, cost vs `main`, the budget's reading | | 0.6256 M → 0.6133 M, **−1.96%** |
| "Actions reversed" / `Decisions` / `Priority decisions` a game, the budget board: counter → shipped → pooled | | 22.4 / 628 / 225 → 0.0 / 547 / 196 → 2.3 / 592 / 207 |
| instructions, the budget board: `main` → shipped → pooled (the games differ: not a budget reading) | | 7,857.8 M → 7,299.6 M → 8,914.0 M; a decision 0.6256 M → 0.6672 M → 0.7529 M |

Every counter prediction held. The instruction readings, per function
(`callgrind_annotate --inclusive=yes`, joined by name):
- **The window, −1.22 against −0.6.** The warm re-reads it drops saved 8.3K
  a decision, not §3.8's 4.5K: 3,669 prompts after the first of 1,928
  windows, about 28K each (`run_mana_ability_window` 765.1 M → 661.3 M).
- **The cost arm, −1.96 against −3.0**, at the range's edge (the design's
  −2.3 was the gate's share alone). Against the window arm the gate's share
  is about −0.75. `candidate_priority_actions` 1,472.1 M → 1,378.6 M, −1.19
  points: the inventory (`ManaSupply::take`, 363.3 M, 28.9K a decision) and
  the check (`covers`, 57.8 M, 4.6K) replace `find_mana_sources` (529.0 M,
  42.1K), which the design priced at 30.3K against 45.6K. Then +0.37 in the
  random agent's view, `ask_activate_mana_ability` 57.1 M → 86.0 M, which
  reads each ability's production on the board at each of 5,597 window
  prompts. Not priced. The arm's first reading, on `d495df4` with a greedy
  over the per-ability list, was +0.72 (the archive's MA-1, item 9).
- **Shipped.** "Actions reversed" 22.4 → 0.0. `Priority decisions` fell 29 a
  game, as first order said (−31); `Decisions` fell 81, the other 52 being
  the reversed casts' own window prompts, which the first-order count left
  out.
- **Pooled is a new board, not a cost.** +1,614 M over shipped, games running
  longer (89.7 turns against 80.5, the longest 177; lands played 46.9 →
  50.4), most of it in the walks, gathers and state-based checks of those
  boards (`check_state_based_actions` +584 M, `gather` +576 M); the inventory
  and the check +111 M of it.

**"Actions reversed" reads 2.3 a game on the pooled budget board, 0.1 and 0.2
on the §3 columns below, and none of them is an over-offer.** Each of the 64
read in `--trace` output (that board's 46, and 18 in 50 two-seat games a pool)
is a payment the random agent did not make:
- 42 are on Blood Moon boards, where only the Cube's doubling makes a second
  `{W}`. The agent declines once no offered source makes one, and the same
  spells are offered and reversed again, 28 times in one game.
- 18 activate the Cube with mana the spell needed.
- 2 tap an Everywhere for the wrong color.
- 2 tap Mind Stone for its own `{1}`.

`codebase-state.md` item 214.

**The ratchet re-bases** (`mana-architecture.md` §5): the next PR's `main`
reads 0.7529 M instructions a decision on the budget board, and floor 1's
next reading is a new operating point, fewer decisions a game, not compared
across this PR (§3.1). Floors 2 and 3 (`clone_bound_test`, release):
≤ 39 allocations and ≤ 100.0 KB a clone over 207 readings, from ≤ 39 and
≤ 90.7 KB over 210, the bytes' high-water at `performance` 12347's turn 150.
Reachability, pooled, 200 games: Ironworks cast in 63% of games at two seats
and 50% at four, the Cube in 70% and 50% (`--require`, 1.4 and 2.8 copies a
deck).

**§3 fixture rows, pooled, two seats, 50 games / seed 12345.** A new baseline
for both columns; the first-strike block below holds the last one.

| | performance | stress |
|---|---|---|
| Wins by seat | 26 (52.0%) / 24 (48.0%) | 29 (58.0%) / 19 (38.0%) |
| Wins by effect | 0 | 2 |
| Avg turns | 27.8 | 30.9 |
| Spells cast | 22.1 | 23.3 |
| Lands played | 16.6 | 18.0 |
| Combat w/ atk | 10.4 | 10.5 |
| Creatures died | 6.6 | 6.4 |
| Damage events | 21.1 | 22.1 |
| Total damage | 63.6 | 56.7 |
| Life changes | 15.3 | 16.8 |
| **Layer walks** | **338** | **456** |
| **Board walks** | **205** | **267** |
| **Memo hits** | **51,229** | **77,148** |
| **Layer frames** | **3,773** | **5,508** |
| **Frames/walk** | **11.18** | **12.08** |
| **Dependency checks** | **4** | **9** |
| **Replacement gathers** | **972** | **1177** |
| **Restriction queries** | **974** | **1179** |
| Mana productions | 68 | 102 |
| Prevention allocations | 0.02 | 0.00 |
| Replacement prompts | 0.56 | 2.58 |
| Max batch depth | 5 | 5 |
| Decisions | 190 | 298 |
| Priority decisions | 69 | 115 |
| Actions reversed | 0.1 | 0.2 |
| Triggers placed | 1.7 | 1.5 |
| Windows past gate | 29.3 | 42.5 |
| Candidate visits | 50.2 | 59.0 |
| Trigger matches | 3.0 | 2.2 |

**Measured 2026-10-05 for SU-7** (why an option is not offered;
`setup-architecture.md` §8's ✅ section). Its engine change gives each check
the priority question and the declarations build their options by a typed
reason in place of a `String`, and makes the enforcement ask the same checks.
`fuzz_games` never asks a why. No pool change, so the §3 tables stand.
`close_out.py` with three arms: **main** `52f900f` (#221's merge),
**behavior** `f7861c8` (every commit but the last code one) and **engine**
`4cabaab`, whose one change drops a second `is_creature` query the old
`can_attack` asked (the owner's split, so the behavior arm carries "nothing
moved", TR-1's cost-lever recipe).

**Predictions, before any arm ran** (2026-10-05, said in the session before
the close-out): every gameplay and cost row `IDENTICAL` at the behavior arm;
at the engine arm only `Memo hits`, down; instructions per decision −1.0% ±
0.3, from the error `String`s the failing checks no longer allocate: 463,270
a run on SU-6's engine arm (321,734 in `can_pay_costs`, 141,536 in
`check_sorcery_timing`), about 180 instructions each.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, behavior vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| cost rows, behavior vs `main` | none moved | none moved |
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Memo hits`, `main` → engine, performance / stress | 68,888 → 68,817 / 78,709 → 78,652 | 179,796 → 179,631 / 233,653 → 233,500 |
| audit, both arms, performance / stress, dispatches agreed | 187,097 / 189,589 | 347,496 / 383,208 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6289 M → 0.6254 M, **−0.55%** |

The counter predictions held. Instructions read 0.15 points short of the
band's low end: the saving came in as priced and something new took part of
it back. Per function (`callgrind_annotate --auto=no`, the `=>` lines dropped,
joined by name), of the −43.7 M (7,898.7 M → 7,855.0 M):
- **−86.3 M in malloc, free and memcpy**, the `String`s, −1.09%: the
  prediction's own term;
- **+44.1 M on the activation path**, +0.56%: `can_activate_as_its_controller`
  +37.0 M and `activatable_abilities` +7.1 M. The old loop skipped a mana,
  static or triggered ability with an inline `continue`; now every ability
  of every permanent the player controls is a call that returns a `Result`.
  Not priced. An `#[inline]` would likely take it back, and is left for a PR
  with its own A/B;
- **+5.0 M on the cast path**, `castable_spells`' body moved into `can_cast`
  and `can_begin_to_cast`;
- **−6.8 M of placement** in `board.rs`, `affected_members`' closure against
  `Copied<Iter<ObjectId>>`, equal and opposite pairs in source this PR does
  not change;
- **+0.3 M elsewhere**, `can_play_land`'s per-card check (+5.0 M) about
  balanced by small moves both ways.

`prompt_cost` on the large board, release: a why at a question 38.7 µs median
for the busiest permanent, its question section and the layers' together
(SU-6: 38 µs, the layers' alone); 6.9 µs for a card in hand, which asks the
cast check; the panel's view 1.7 µs a repaint.

**Measured 2026-10-05 for SU-6** (the why panel, and what the layers did;
`setup-architecture.md` §8's ✅ section). Its engine change threads a
recorder through the layer pass, which every game path hands `None`:
`fuzz_games` never asks a why. No pool change, so the §3 tables stand as the
first-strike block below recorded them. `close_out.py`: **main** `7f8532a`
(#219's merge) against **engine** `0195717`, the last commit touching
`mtgsim/`.

**Predictions, before any arm ran** (`setup-architecture.md` §8, at #220):
every gameplay and cost row `IDENTICAL` on both pools at two seats and four;
instructions per decision within ±0.3%.

| | 2 seats | 4 seats |
|---|---|---|
| each counter file outside `=== Timing ===`, engine vs `main`, performance / stress | byte-identical / byte-identical | byte-identical / byte-identical |
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 187,097 / 189,589 | 347,496 / 383,208 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6255 M → 0.6286 M, **+0.50%** |

The gameplay and cost predictions held. Instructions read 0.20 points past
the band, inside §3.1's 2.5. **The first arm read +0.55%** (`d1dceb9`,
0.6256 M → 0.6290 M), and the per-function reading named part of it: each
function's own instructions (`callgrind_annotate --auto=no`, the `=>` call
lines dropped), joined across the arms by name. The recorder's checks in
`run_pass` and `compute_non_member` matched a tuple, `(recorder, before)`,
and building it moved `before`, an `Option` of a frame, on every walk the
game runs, where it is `None`: 41,709 more `memcpy` calls in the non-member
walk alone. Let-chains (`0195717`) took the reading to +0.50%. Of the
+38.9 M instructions left (7,856.8 M → 7,895.7 M):
- **about 8 M in code this PR changed**: `run_pass` +6.0 M, its recorder
  checks once a pass and once an application; the non-member walk +0.7 M;
  `add_intrinsic`, out of line now, +1.0 M; `Own::stripped` against the
  `cda_still_there` it replaced, +0.1 M;
- **about 31 M in functions whose source it does not change**:
  `affected_members`' filter closure folded into an iterator's `try_fold`,
  net +11.2 M (+148.1 M against −118.8 M and −18.1 M);
  `apply_set_subtypes` and `apply_add_subtype` each making three `memcpy`
  calls a call where `main` made one (111,321 → 333,963 and 18,487 → 55,461
  calls), +16.2 M of `memcpy`'s +18.1 M; `cda_modifications` +2.7 M; and
  `EffectiveCharacteristics::clone` out of line, +6.6 M against the −7.7 M
  its callers shed, a wash.

So the PR's own share is about 0.10 points, inside the prediction, and the
rest is SU-2's case (that block): the crate builds in 16 codegen units, and
new code moves the compiler's inlining in code it does not touch.

**Measured 2026-10-03 for SU-4** (the replay; `setup-architecture.md` §8's ✅
section). Its engine changes put nothing new on a fuzz game's path:
`fuzz_games` attaches no log and uses no replay, and meets the stop only on a
scenario's refused line. No pool change, so the §3 tables stand as the
first-strike block below recorded them. `close_out.py`: **main** `fb1767a`
(#215's merge) against **engine** `b9bf556`, the last commit touching
`mtgsim/`.

**Predictions, before any arm ran** (`setup-architecture.md` §8, at #216):
every gameplay and cost row `IDENTICAL` on both pools at two seats and four;
instructions per decision within ±0.3%, for code the compiler places
differently.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 187,097 / 189,589 | 347,496 / 383,208 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6280 M → 0.6256 M, **−0.39%** |

The gameplay and cost predictions held. Instructions read 0.09 points past
the band predicted, on the cheap side, and not from the one change that does
less work: the validators' duplicate check no longer fills a `HashSet` per
`pick_n`, and a probe arm restoring it (`981fe25`, discarded) read 0.6258 M →
0.6260 M, +0.03%. So it is where the compiler places the shorter validators,
as SU-2's +0.28% was (that block).

**Measured 2026-10-03 for SU-3** (the board editor; `setup-architecture.md`
§8's ✅ section). Its engine changes are a listing of the cards in
development, the grammar's spellings made public, and a card line written
straight into its formatter; no game reads any of them. No pool change and
no game moved, so the §3 tables stand as the first-strike block below
recorded them. `close_out.py`: **main** `7832f22` (#214's merge) against
**engine** `3fd36b0`, the last commit touching `mtgsim/`.

**Predictions, before any arm ran** (`setup-architecture.md` §8, at the
design): every gameplay and cost row `IDENTICAL` on both pools at two seats
and four; instructions per decision within ±0.3, for code the compiler
places differently.

| | 2 seats | 4 seats |
|---|---|---|
| each counter file outside `=== Timing ===`, engine vs `main`, performance / stress | byte-identical / byte-identical | byte-identical / byte-identical |
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 187,097 / 189,589 | 347,496 / 383,208 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6271 M → 0.6280 M, **+0.14%** |

Every prediction held. No pooled game runs a line of SU-3: the writer whose
formatter changed runs only in the dev GUI and under `--scenario`'s round
trip, so the +0.14% is where the compiler placed code.

**Measured 2026-10-02 for the playable PR's second review round** (subtypes
in printed order with every creature type one mark, `Subtypes`; the type
line against the copiable values, `ui::display::type_line_now`; a cost still
owed in its printed order; `codebase-state.md` items 205 and 206 filed). No
pool change and no game moved, so the §3 tables stand as the first-strike
block below recorded them. `close_out.py`: **fix** `ec38a02` against
**order** `a54e1b7`, the subtypes alone, and **final** `1665105`, the round's
last commit.

**Predictions, before any arm ran** (PR #211's body): every gameplay and
cost row `IDENTICAL` for both arms on both pools at two seats and four;
instructions per decision within ±0.3 for each, more likely down for order.

| | 2 seats | 4 seats |
|---|---|---|
| each counter file outside `=== Timing ===`, final vs fix, performance / stress | byte-identical / byte-identical | byte-identical / byte-identical |
| gameplay rows, order vs fix, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, both arms, performance / stress, dispatches agreed | 187,097 / 189,589 | 347,496 / 383,208 |
| instructions / decision, order vs fix, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6533 M → 0.6275 M, **−3.95%** |
| instructions / decision, final vs fix, the same board | | 0.6533 M → 0.6256 M, **−4.24%** |

**One prediction missed, in the engine's favor: −3.95% where ±0.3 was
predicted.** Hashing subtypes was about 4.7% of the program. A per-function
callgrind diff of the two arms, exclusive instructions over the 20 games:
SipHash 196 M → 75 M, hashing a `Subtype` 109 M → 0 and the hash sets' own
operations, lookups, clones and inserts, 154 M → 0, against 57 M for the
new scans and set methods and 23 M more allocation; the program fell 324.5 M
of 8,206 M. The prediction priced the scan and not the SipHash it replaced.
The type line and the payment order read −3.97% together, so 0.02 points;
the one-pass commit's further 0.27 is codegen, since no game calls it.

**Re-read after the third round** (`3451716`: a gained card type in Oracle's
order, `Eq` dropped from `Subtypes`, item 207 filed): every counter file
byte-identical to fix's again, and instructions per decision −4.06%, the
0.18 points from final's −4.24% codegen, since no game calls the display.

**Re-recorded 2026-10-02 for the first-strike step** (CR 510.4: a combat has
a first-strike combat damage step only when an attacking or blocking creature
has first strike or double strike, where every combat with an attacker had
one; the owner found it in the dev GUI while reviewing PR #211). No pool
change, but **the stress pool's two-seat gameplay rows are a new baseline**.
`close_out.py`: **playable** `467fce6`, the PR's head before the review,
against **fix** `ec38a02`.

**No prediction went in the PR body before the arms ran**, which §3.1 asks
for; the fix came mid-review. The expectation when they started: games move
where a player could act in the removed step, and every cost row falls.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, fix vs playable, performance / stress | differ: Wins by seat, Total damage / differ: Wins by seat, Avg turns, Spells cast, Damage events, Total damage, Life changes, Mana productions, Replacement prompts, Decisions, Priority decisions | differ: Avg turns, Spells cast, Lands played, Combat w/ atk, Creatures died, Damage events, Total damage, Life changes, Replacement prompts, Decisions, Priority decisions, Triggers placed, Trigger matches / differ: Wins by seat, Wins by effect, Avg turns, Max turns, Spells cast, Lands played, Combat w/ atk, Creatures died, Damage events, Total damage, Life changes, Turns after a departure, Mana productions, Replacement prompts, Decisions, Priority decisions, Trigger matches |
| `Memo hits`, playable → fix, performance / stress | 70,550 → 68,888 / 81,996 → 78,709 | 182,976 → 179,796 / 240,042 → 233,653 |
| `Replacement gathers`, playable → fix, performance / stress | 1215 → 1204 / 1172 → 1153 | 2254 → 2243 / 2412 → 2381 |
| audit, performance / stress, dispatches agreed: playable; fix | 189,225 / 193,277; 187,097 / 189,589 | 350,537 / 388,612; 347,496 / 383,208 |
| instructions / decision, fix vs playable, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6629 M → 0.6535 M, **−1.43%** |

Where nobody could act in the step, it was work and nothing else: its
`BeginStep` proposal, with a replacement gather and a restriction query, its
dispatch, and a priority round the engine passed through without asking.
That is the cost rows' move, and why the 50 two-seat `performance` games below
read the gameplay rows they read before the fix. Where a player could act
there, with an instant or an ability, the agent was asked and drew from its
stream; without the step the stream moves, and the game with it. The `stress`
pool holds more of those cards, so more of its rows moved.

**The −1.43% is not a budget reading**: the counters differ, and the fall is
work removed. The PR's reading stays playable's +0.16% at identical counters,
below. What the fix adds is one ordered pass over the battlefield per combat
with an attacker, and a second when a first striker is in it.

**§3 fixture rows, fix, two seats, 50 games / seed 12345.** A new baseline for
`stress` and for the bold rows; `performance`'s gameplay rows read as before.
Item 194's block below holds the last one, and playable reproduced its
gameplay rows to the digit first, its bold rows at most a walk and thirteen
frames from it.

| | performance | stress |
|---|---|---|
| Wins by seat | 26 (52.0%) / 24 (48.0%) | 29 (58.0%) / 20 (40.0%) |
| Wins by effect | 0 | 1 |
| Avg turns | 29.9 | 30.4 |
| Spells cast | 22.9 | 22.2 |
| Lands played | 17.3 | 17.4 |
| Combat w/ atk | 10.6 | 9.7 |
| Creatures died | 7.2 | 5.9 |
| Damage events | 22.2 | 20.8 |
| Total damage | 61.5 | 54.3 |
| Life changes | 15.7 | 17.0 |
| **Layer walks** | **374** | **471** |
| **Board walks** | **237** | **293** |
| **Memo hits** | **57,678** | **84,837** |
| **Layer frames** | **4,292** | **6,168** |
| **Frames/walk** | **11.47** | **13.10** |
| **Dependency checks** | **14** | **50** |
| **Replacement gathers** | **1070** | **1197** |
| **Restriction queries** | **1072** | **1200** |
| Mana productions | 87 | 130 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.42 | 2.12 |
| Max batch depth | 5 | 5 |
| Decisions | 232 | 360 |
| Priority decisions | 87 | 140 |
| Triggers placed | 1.3 | 2.1 |
| Windows past gate | 29.1 | 54.6 |
| Candidate visits | 37.5 | 97.2 |
| Trigger matches | 2.7 | 3.3 |

**Measured 2026-10-02 for A6g's playable PR** (a re-ask names what the
engine rejected and the engine stops filtering, `codebase-state.md` item 193,
archived; the engine writes the decision log; in the dev GUI, which
`fuzz_games` does not run, full control, auto-yield, the card as printed and
keyboard shortcuts). No pool change. `close_out.py`: **main** `07d9187`
(#210's merge) against **playable** `467fce6`, the branch's head.

**Predictions, before any arm ran** (the PR's design review): every gameplay
row `IDENTICAL`, since the random agent filters what its window rejected
before it shuffles and a shuffle's draws depend on the length alone; the
decision counters may rise, where a re-ask still offers the reversed action
and the agent is asked where the engine took `Pass`; instructions per
decision within ±0.3.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, playable vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / differ: Decisions |
| audit, playable, performance / stress, dispatches agreed | 189,225 / 193,277 | 350,537 / 388,612 |
| instructions / decision, playable vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6620 M → 0.6630 M, **+0.16%** |

Every prediction held. The row that moved is the one predicted to: Decisions,
648 to 649 a game at four seats on the stress pool, with every other counter
row beside it identical, so the games are the same games. Where a re-ask's
list still holds the reversed action, the agent is now asked, a prompt with
two legal answers that counts, and skips it with no draw, where the engine
used to take the `Pass` its filtered list held alone. `close_out.py` counts
Decisions as a gameplay row, which is why this PR has a block.

**Measured 2026-10-02 for A6g's ability names** (each ability's own rules
text and the paragraph of its card it prints as, `AbilityDef::rules_text`; a
spell's abilities one per paragraph, read through `card_data::spell_effect`;
`ui::display`'s questions and labels for both clients; `codebase-state.md`
item 202, archived). No pool change. `close_out.py`: **main** `5fb64a5`
(#208's merge) against **engine** `fc11931`, the last code commit, after the
review's paragraph stamp.

**Predictions, before any arm ran** (PR #209's body): every gameplay and cost
row `IDENTICAL` on both pools at two seats and four, since no rule reads an
ability's text; instructions per decision within ±0.3, `AbilityDef` growing
from 384 bytes to 408 and the builder finding each ability's paragraph once
per card built.

| | 2 seats | 4 seats |
|---|---|---|
| every counter row, gameplay and cost, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 189,225 / 193,277 | 350,537 / 388,612 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6601 M → 0.6619 M, **+0.27%** |

Every prediction held, the last on a second reading. The first, with the
stamp allocating two vectors per card built, read **+0.43%**; a per-function
callgrind diff named them, and the stamp now allocates nothing. Of the +0.27,
about a tenth of a point is the stamp's scan of a card's text, ~2,700 builds
over the 20 games, and the rest is code the compiler moved between functions
(`has_subtype`'s set lookup, `EffectiveCharacteristics`' drop), as SU-2's
was. The engine arms before review, `49ddfac`, and before the stamp,
`baaf787`, read the same rows and −0.11% and −0.03%.

**Measured 2026-10-01 for A6g's review practices** (the dev GUI's review
path, `engineering-practices.md#the-dev-gui`), whose one engine change is a loss
bumping the layer epoch: finding 1 of PR #208's table, `layers-architecture.md`
§12's list of walk inputs. No pool change. `close_out.py`: **main** `a51afec`
(#207's merge) against **engine** `81b727f`, the fix's commit and the PR's only
engine change.

**Predictions, before any arm ran** (PR #208's body): every gameplay counter
`IDENTICAL` on both pools at two seats and four; the cost rows `IDENTICAL`
unless `fuzz_games` reads characteristics after a two-seat game ends, a walk
or two a game; instructions per decision within ±0.3.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Layer walks`, performance / stress | 402 → 402 / 466 → 467 | unmoved |
| `Board walks`, performance / stress | 259 → 260 / 283 → 283 | unmoved |
| `Memo hits`, performance / stress | 70,551 → 70,550 / 81,996 → 81,996 | unmoved |
| `Layer frames`, performance / stress | 5,195 → 5,207 / 5,853 → 5,863 | unmoved |
| `Dependency checks`, performance / stress | 17 → 17 / 23 → 24 | unmoved |
| audit, engine, performance / stress, dispatches agreed | 189,225 / 193,277 | 350,537 / 388,612 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6601 M → 0.6600 M, **−0.01%** |

**The two-seat cost rows moved, inside the caveat:** in one game a pool, a
read after the loss is a walk where it was a memo hit, one board pass's worth
of frames. Four seats are unmoved, since the leaving seat's cards move and
bump there anyway. The bug was found by the dev GUI's random-click games in a
debug build, where the memo's audit checks every hit against a fresh walk;
`fuzz_games` runs in release, so its games could not have shown it.

**Measured 2026-10-01 for SU-2** (setup actions; `setup-architecture.md` §8's ✅
section) and item 198 (deathtouch damage read by one check; `codebase-state.md`,
archived). No pool change and no game moved, so the §3 tables stand as item
194's block below recorded them. `close_out.py`: **main** `4dbdd4a` (#206's
merge) against **su2** `c62d493`, the last commit before item 198, and
**engine** `b935367`, the last code commit; instructions read for each arm.

**Predictions, before any arm ran** (PR #207's body): every gameplay and cost
row `IDENTICAL` for both arms on both pools at two seats and four, `engine`'s
perhaps a fraction lower on `Restriction queries`; instructions per decision
within ±0.1 points for each.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, su2 vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| cost rows, both arms | unmoved | unmoved |
| audit, both arms, performance / stress, dispatches agreed | 189,225 / 193,277 | 350,537 / 388,612 |
| instructions / decision, su2 vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6569 M → 0.6588 M, **+0.28%** |
| instructions / decision, engine vs `main`, the same board | | 0.6570 M → 0.6601 M, **+0.47%** |

**The instructions missed for both arms, past the ±0.1 predicted.** The games
are byte-identical and no pooled game runs a line of SU-2, so neither is work
it adds. A probe arm, `su2` with its one change to shared code undone
(`ui::random`'s window preference private again, the driver tapping the first
source), read +0.26%, so that is not it either. Callgrind's functions, `main`
against the probe: `has_subtype`'s hash lookup no longer inlined, +10 M
instructions net over the 20 games, and `memcpy` +17 M; `engine` shows the
same two. The crate builds in sixteen codegen units, and new code moves what
inlines where, as SU-1's −0.23% read in the other direction. Item 198's own
work is the pass each check makes over the battlefield to read and clear the
marks, `RawIterRange::fold_impl` at +4.6 M of 8,291 M, 0.06%. All of it is
inside §3.1's 2.5 points.

**Scenario games** (`fuzz_games --scenario`, 20 games each, seed 12345): the
template, which now casts a Bolt, 7.0 turns a game; §5.3's sample, 17.0, each
game opening with the three setup actions' events before an agent is asked.
No error, no panic, no turn-limit hit, and both identical under hasher seeds
1, 2 and 3; CI's determinism step plays the template's. **The round trip** reads
as SU-1's block below: 1,527 boards compared at two seats and 47 at four,
every one identical.

**Measured 2026-10-01 for SU-1** (the scenario loader; `setup-architecture.md`
§8's ✅ section). No pool change and no game moved, so the §3 tables stand as
item 194's block below recorded them. `close_out.py`: **main** `1fa5c90`
(#205's merge) against **engine** `f34374b`, the last code commit.

**Predictions, before any arm ran:** every gameplay and cost row `IDENTICAL`
on both pools at two seats and four, since play passes the current turn
wherever it now passes an arrival turn and the streams keep their salts; and
instructions per decision within ±0.1 points.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| each counter file outside `=== Timing ===`, cost rows included | byte-identical / byte-identical | byte-identical / byte-identical |
| audit, engine, performance / stress, dispatches agreed | 189,225 / 193,277 | 350,537 / 388,612 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6593 M → 0.6578 M, **−0.23%** |

**One prediction missed: the instructions fell 0.23%,** past the ±0.1
predicted. The games are byte-identical, so it comes from the build's code,
most likely what inlines once `place_on_battlefield` calls its state half.
It is unattributed and far inside §3.1's budget.

**Re-read after the review round** (engine `c7883e0`: the renames, the
once-over's fixes, `HistorySpan` moved into `types::history`): every counter
file byte-identical to `main`'s again, at both seat counts and on both pools,
the audit's dispatches unchanged, and instructions per decision −0.31%
(0.6591 M → 0.6571 M), the same direction on the same games.

**The scenario round trip** (`tests/scenario_round_trip_test.rs`, release,
CI's new step): 24 two-seat games from seeds 100–123 and 8 four-seat games
from 200–207, `performance` decks, each round start the writer reports nothing
for written, loaded and compared by the text written again and every object's
computed characteristics.

| | 2 seats | 4 seats |
|---|---:|---:|
| boards compared, every one identical | 1,527 | 47 |
| boards skipped | 548 | 1,901 |
| … "since your last turn" past two seats | — | 1,312 |
| … turns off the natural rotation | — | 288 |
| … the mana pool | 191 | 96 |
| … entered as a copy | 126 | 57 |
| … a token | 122 | 51 |
| … a resolution's rows | 88 | 64 |
| … the stack | 19 | 30 |
| … a resolution's shield or "can't" | 2 | 2 |

A board counts once per reason it has. The first run found the loader
refusing the end of combat step without attackers, which CR 508.8 does not
skip; fixed before the writer's commit.

**Scenario games** (`fuzz_games --scenario`, 20 games each): the template
at seed 12345, 8.4 turns a game; `holy-strength` and `four-seats-commander` at
seed 1, 19.4 and 26.6. No error, no panic, no turn-limit hit. The template's
twenty games read identical under hasher seeds 1, 2 and 3, the check CI's
determinism step now runs.

**Re-recorded 2026-10-01 for item 194** (the first-draw PR: CR 103.8's
answer derived where a game is built, and the starting player's first draw
step skipped as a step, CR 500.11; `codebase-state.md` item 194, archived).
No pool change, but **every two-seat row is a new baseline**: every two-seat
game the clients play changes at turn 1. `close_out.py`: **main** `f80cab6`
(#204's merge) against **derivation** `348ae50`, the derivation alone, and
**engine** `78b8467`, with the step skip.

**Predictions, before any arm ran:** two seats `differ` on both pools for
both arms, every game's starting player keeping seven cards; four seats
`IDENTICAL` on every row for both arms, since CR 103.8c's answer is the one
the test config gave, and the audit's 350,537 / 388,612 there on every arm;
instructions per decision within ±0.02%; and, derivation against engine, a
few games of 200 differing, those where an agent acted in turn 1's draw step.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, derivation vs `main`, performance / stress | differ / differ | **IDENTICAL** / **IDENTICAL** |
| gameplay rows, engine vs `main`, performance / stress | differ / differ | **IDENTICAL** / **IDENTICAL** |
| gameplay rows, engine vs derivation, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| `Replacement gathers`, main → derivation → engine, performance / stress | 1199 → 1216 → 1215 / 1124 → 1173 → 1172 | 2254 / 2412 on every arm |
| `Restriction queries`, main → derivation → engine, performance / stress | 1201 → 1218 → 1217 / 1126 → 1175 → 1174 | 2258 / 2417 on every arm |
| audit, performance / stress, dispatches agreed: main; derivation; engine | 186,510 / 185,438; 189,425 / 193,477; 189,225 / 193,277 | 350,537 / 388,612 on every arm |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6592 M → 0.6590 M, **−0.04%** |

Every other cost row moved with the games at two seats, between `main` and
the derivation only, and none moved at four.

**One prediction missed: the step skip changed no game.** No game of 200
differed between the two arms on either pool. In turn 1's draw step nobody
has a land on the battlefield yet, so its priority window only ever offered
`Pass`, which the engine takes without asking. What the skip removed is the
step's `BeginStep` proposal, one a game: one replacement gather, one
restriction query, and one dispatch (`StepBegin`), 200 of them in the audit.
The instruction reading is twice the prediction's width on byte-identical
four-seat games, so it comes from the build's code and not from the games,
unattributed, and far inside §3.1's budget.

At 200 games the starting player won 57.5% → 52.0% of `performance` games
and 51.0% → 51.5% of `stress` ones, a share carrying about ±3.5 points of
noise there; games ran 32.1 → 32.8 and 28.8 → 29.7 turns.

**§3 fixture rows, engine, two seats, 50 games / seed 12345.** A new
baseline. CV-2b's block below holds the last one, and `main` reproduced it
to the digit first.

| | performance | stress |
|---|---|---|
| Wins by seat | 26 (52.0%) / 24 (48.0%) | 29 (58.0%) / 20 (40.0%) |
| Wins by effect | 0 | 1 |
| Avg turns | 29.9 | 30.8 |
| Spells cast | 22.9 | 22.5 |
| Lands played | 17.3 | 17.6 |
| Combat w/ atk | 10.6 | 9.9 |
| Creatures died | 7.2 | 6.2 |
| Damage events | 22.2 | 21.2 |
| Total damage | 61.5 | 55.3 |
| Life changes | 15.7 | 17.1 |
| **Layer walks** | **374** | **481** |
| **Board walks** | **237** | **302** |
| **Memo hits** | **58,973** | **91,693** |
| **Layer frames** | **4,279** | **6,550** |
| **Frames/walk** | **11.45** | **13.63** |
| **Dependency checks** | **14** | **50** |
| **Replacement gathers** | **1079** | **1233** |
| **Restriction queries** | **1081** | **1235** |
| Mana productions | 87 | 134 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.42 | 2.22 |
| Max batch depth | 5 | 5 |
| Decisions | 232 | 376 |
| Priority decisions | 87 | 147 |
| Triggers placed | 1.3 | 2.1 |
| Windows past gate | 29.1 | 56.2 |
| Candidate visits | 37.5 | 99.5 |
| Trigger matches | 2.7 | 3.2 |

**Re-recorded 2026-09-30 for A6g's display PR** (`ui/display.rs`'s names
and keywords, its board printer deleted, and each log line naming an object as
it was: `codebase-state.md` item 191, archived). No pool change.
`close_out.py`, **main** `f53e8cf` (#202's merge) against two arms: **display**
`5ffa6c2`, the display fixes, and **engine** `6dc8a3f`, with the log's names.

**Predictions, before any arm ran:** every gameplay and cost row `IDENTICAL`
on both pools at two seats and four, on both arms. The display arm's by
construction, since no engine logic changes and `fuzz_games` prints no names.
The brief's version of the name fix would have broken it, and a test caught
that before any arm was built: the dispatch audit writes its report after
restoring its observers, so a name read through the layers there moved `Memo
hits` in an audited game (12,525 against 12,519,
`an_audited_game_counts_and_traces_what_an_unaudited_one_does`), and
`close_out.py` reads audited counters. The observers read `printed_name`. The
engine arm's because a record's names are read off the memo or inside the
audit's observer bracket; its instructions were predicted up a little, since
every announced event now asks of each object it names whether a copy could
have renamed it.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, both arms vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, both arms, performance / stress, dispatches agreed | 186,510 / 185,438 | 350,537 / 388,612 |
| instructions / decision vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | display 0.6576 M → 0.6574 M, **−0.03%**; engine 0.6578 M → 0.6589 M, **+0.16%**; after review, `00d0419`, 0.6576 M → 0.6591 M, **+0.23%** |

All held, cost rows included: the counter files differ only in their timing
lines. The display arm's reading is unattributed, since no path `fuzz_games`
runs changed. The engine arm's +0.16% is the names' price: a match over the
event and a battlefield lookup per object it names, on every announced event.
The two readings come from two sittings, which callgrind's pinned seed makes
comparable, and both are far inside §3.1's budget. The review's last reading
(`00d0419`, its own sitting, every gameplay and cost row again `IDENTICAL`)
adds 0.07 points: while a row that writes a name is registered, the record
now reads every object an event names in any zone, not only permanents, and
Cytoshape's copy row is one, in the pool.

**Re-recorded 2026-09-30 for A6j** (full control, auto-yield and the
`[Pass]`-only prompt: `codebase-state.md` items 161, 164 and 192, archived).
No pool change. `close_out.py`: **main** `6aaaf38` (#201's merge) against
**engine** `89c56ec`.

**Predictions, the brief's and the items', before any arm ran:** every
gameplay and cost row `IDENTICAL` on both pools at two seats and four. Item
164's forced prompt because the random agent draws nothing on a one-option pick and
`Priority decisions` never counted those prompts; items 161 and 192 because an
agent reports `SeatMode`'s default and `fuzz_games` stacks neither new
decorator. No instruction prediction was written; item 138 had priced the
provider round trip, its lever 10, at about 2%.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 186,510 / 185,438 | 350,537 / 388,612 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6630 M → 0.6580 M, **−0.75%** |

All held, cost rows included. The instruction reading is item 164's
saving: a `[Pass]`-only priority point no longer builds an option list,
validates an answer or passes through the bot's stack. It is under half of
lever 10's price, which was read on 2026-09-16, before the triggers phase made
a decision dearer, and proving a list is `[Pass]` (lever 4's enumeration) still
runs.

**Re-recorded 2026-09-29 for CV-2b** (CR 707.9's exceptions on an entry copy,
with Spark Double — `copy-effects-architecture.md` §7c, landed). **Pool
change**: `performance` goes 100 → 101 and `stress` 180 → 181, both Spark
Double. The shipped columns are a new baseline, and the engine columns are
comparable to the cleanup fix's above.

**Predictions, written before any arm ran** (§7c's A/B arms, now archived).
- **engine vs `main`.** `IDENTICAL`: no registered card prints an exception
  before Spark Double, so the applier never runs. Instructions per decision
  within ±0.1 points.
- **shipped.** A pool change, so every row moves. Spark Double reached in
  about as many games as Clone at CV-2a (61% at two seats), copying less often
  than Clone; two to four look-aheads per copy; 0 errors, panics and
  turn-limit hits.

**The A/B, three arms, `close_out.py`**: `main` (`4f057d4`, #198's merge);
**engine** (`eccfc6b`, Spark Double written but unregistered); **shipped**
(`e1bc838`).

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 179,382 / 192,907 | 356,547 / 377,160 |
| audit, shipped | 186,510 / 185,438 | 350,537 / 388,612 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6386 M → 0.6394 M, **+0.12%** |

The engine held `IDENTICAL` on every gameplay and cost row. **The instruction
reading is 0.02 over its prediction and not a new path's cost: it is a wider
proposal.** A size probe on both trees: `EnterMods::copy` went from one `Arc`
to the whole `EntryCopy` (values and what the exceptions added), so
`EnterMods` grew 56 → 88 bytes and `GameAction` 80 → 112, and every entry
proposal the pipeline moves or clones carries the difference. The lever is
`Option<Arc<EntryCopy>>`, which restores 56 bytes; it was left to the review,
since the arm is far inside §3.1's budget.

**The shipped arm is a pool change and is not budgeted.** In 200 traced
two-seat `performance` games Spark Double asked its choice 34 times and copied
19; Clone, beside it, asked 41 times and copied 22. Per choice it is the same
coin, as the random provider answers a `(0, 1)` pick, over 2.1 donors on
average against Clone's 4.0, since its candidates are its controller's own
creatures. So it copies less often by count, as predicted, and not per choice.
0 errors, panics and turn-limit hits in all 18 runs. The suite passed
unchanged with Spark Double registered.

**Reachability** (`--require`, shipped, `performance`, 200 games):

| | 2 seats | 4 seats |
|---|---|---|
| Spark Double — cast / resolved / games / copies per deck | 199 / 199 / 132 (66%) / 1.44 | 116 / 116 / 97 (48%) / 2.82 |
| board diversity | 200 of 200 | 200 of 200 |

**§3 fixture rows, shipped, 50 games / seed 12345**

| | performance | stress |
|---|---|---|
| Wins by seat | 25 (50.0%) / 25 (50.0%) | 24 (48.0%) / 26 (52.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 30.7 | 28.6 |
| Spells cast | 24.0 | 21.2 |
| Lands played | 18.1 | 17.3 |
| Combat w/ atk | 11.1 | 9.1 |
| Creatures died | 8.8 | 5.0 |
| Damage events | 23.8 | 20.7 |
| Total damage | 67.1 | 54.7 |
| Life changes | 16.0 | 15.6 |
| **Layer walks** | **388** | **446** |
| **Board walks** | **248** | **278** |
| **Memo hits** | **63,522** | **81,552** |
| **Layer frames** | **4,662** | **5,740** |
| **Frames/walk** | **12.00** | **12.87** |
| **Dependency checks** | **7** | **8** |
| **Replacement gathers** | **1137** | **1141** |
| **Restriction queries** | **1139** | **1144** |
| Mana productions | 96 | 117 |
| Prevention allocations | 0.00 | 0.06 |
| Replacement prompts | 0.96 | 2.56 |
| Max batch depth | 5 | 4 |
| Decisions | 246 | 332 |
| Priority decisions | 90 | 130 |
| Triggers placed | 1.5 | 1.7 |
| Windows past gate | 30.1 | 43.7 |
| Candidate visits | 38.9 | 56.3 |
| Trigger matches | 2.9 | 2.3 |

**Re-recorded 2026-09-29 for item 188's cleanup fix** (`turns/repeated-cleanup`,
stacked on RG). No pool change. `close_out.py`: **base** `2e95119` (#197's head)
against **cleanup** `f991069`.

**Predictions, written before any arm ran:** every gameplay and cost row
`IDENTICAL` on both pools at two seats and four, since a probe had counted 8
repeated cleanup steps in four 200-game runs and none left an effect behind;
instructions per decision within ±0.05 points.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, cleanup vs base, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, cleanup, performance / stress, dispatches agreed | 179,382 / 192,907 | 356,547 / 377,160 |
| instructions / decision, cleanup vs base, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.6384 M → 0.6387 M, **+0.05%** |

Both held. No cost row moved, and the instruction reading sits at the
prediction's edge: the fix adds one expiry pass per repeated cleanup step.

**Re-recorded 2026-09-28 for RG** (the entry state, CR 614.1c —
`replacement-architecture.md` §3.5, landed). **Pool change**: `performance`
goes 99 → 100 and `stress` 179 → 180, both Archelos, Lagoon Mystic. The
shipped columns are a new baseline, and the engine columns are the ones
comparable to CV-2a's.

**Predictions, written before any arm ran** (Phase RG's A/B arms, now archived).
- **engine vs `main`.** `performance`: every gameplay row identical at two
  seats and four. The one cost row that moves is premise (d)'s, where two
  counter writers meet at an entry, and the Mutant adds no dependency check.
  `stress`: gameplay moves where (d) asks, Doubling Season beside two counter
  writers at one entry. `Replacement gathers` and `Restriction queries` rise
  by one per Loyalty Probe entry, and `Dependency checks` may rise where
  Opalescence meets a Mutant. Instructions per decision within +0.3 points.
- **shipped.** A pool change, so every row moves; `Replacement prompts` rise
  where Archelos meets Idyllic Beachfront or Root Maze.

**The A/B, three arms, `close_out.py`**: `main` (`d18b098`); **engine**
(`7f5ed44`, Archelos written but unregistered); **shipped** (`a16300c`).

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / differ: `Replacement prompts` 3.97 → 3.98 |
| `Dependency checks`, `main` → engine, performance / stress | 25 → 30 / 99 → 100 | 74 → 78 / 134 → 135 |
| the other cost rows that moved, `main` → engine | `stress`: `Board walks` 286 → 287, `Restriction queries` 1,203 → 1,204 | `performance`: `Layer frames` 14,632 → 14,634; `stress`: `Replacement gathers` 2,439 → 2,440, `Memo hits` +1 |
| audit, engine, performance / stress, dispatches agreed | 179,794 / 198,645 | 355,798 / 389,389 |
| audit, shipped | 179,382 / 192,907 | 356,547 / 377,160 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.8676 M → 0.8903 M, **+2.62%** |

**The gameplay move is the predicted one, on another doubler.** One game in
200 diverges (four seats, `stress`, game 153, masking the memo's epoch and
the renamed `EnterMods` fields). Adaptive Shimmerer enters under Master
Biomancer beside Primal Vigor. `main` suppressed the Biomancer-or-Shimmerer
order and the engine asks it. The random answer took `main`'s order, so the
game runs on identically but for the one prompt.

**Two moves nobody predicted, both cost.**
- **`Dependency checks` in `performance`.** A probe on both arms counted every
  hypothetical. All 662 extra ones on the callgrind board are Urborg against
  Blood Moon (149 → 811), and none involves an entry edit. The Mutant has no
  rules interaction with either card: the cost is in how the engine orders
  one layer. Layer 4 holds every type-changing application on the board at
  once, Urborg's, Blood Moon's and each Mutant's, and CR 613.8 orders them in
  one loop that picks the earliest ready application, applies it, and
  re-decides every dependency from scratch (CR 613.8c's re-evaluation, with
  nothing remembered). Urborg depends on Blood Moon, so it waits. A Mutant
  whose creature's timestamp falls between theirs depends on nothing, so it
  is the earliest ready application and applies first. Then the loop
  re-decides, and re-running "does Urborg depend on Blood Moon?" is a
  hypothetical walk. One more per such Mutant, in every pass.
- **Instructions, +2.62 points against +0.3 predicted: 0.12 over §3.1's
  budget.** By callgrind's inclusive rows, `main` → engine, of +301 M:
  - `add_intrinsic_entry_abilities`, 0 → 124 M (about 1.1 points). The
    synthesis tests `HashSet<CardType>`, a SipHash of about 60 instructions,
    on every frame of every pass and every non-member walk, about 2 M times.
    The prediction priced it at a few instructions.
  - `depends_on`, +152 M (about 1.3 points): the hypotheticals above.
  - The rest, about 0.2 points, is the entry notes and the pipeline's table.

  Two levers would take the arm back under: the frame's types as a bitset,
  and `next_ready` keeping its graph across an application whose writes no
  pending read meets. The reviewer chose the first (below).

**The review (2026-09-29): the frame's types as a bitset.** CardType's
SipHash rows summed to about 2.0 of `main`'s 11.5 billion instructions on the
callgrind board, the 5.5% this block first quoted being one of its rows.
`close_out.py`, `main` (`d18b098`) against two measurement-only commits:
**bitset** (`747beee`, the bitset commit alone on `main`) and **engine**
(`39ff3d7`, the bitset on RG's engine arm, `7f5ed44`).

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, bitset vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / differ: `Replacement prompts` (game 153, as above) |
| instructions / decision, bitset vs `main` (`prof_arm.sh`, same board) | | 0.8675 M → 0.7472 M, **−13.87%** |
| instructions / decision, engine vs `main` (`close_out.py --cpu engine`) | | 0.8675 M → 0.7585 M, **−12.56%** |

The bitset arm matches `main` on every counter, cost rows included. RG's own
cost over the bitset is 0.7472 M → 0.7585 M, +1.51 points: the CR 306.5b
test is a mask now, and what is left is mostly the dependency hypotheticals.

The review's other changes (`9668538`: the names, `EnteredAsNote::new`, the
tag enum, one `TypeChange` lowering), against the bitset commit (`507100d`),
both shipped: every gameplay row **IDENTICAL** on both pools at two seats and
four, no cost row moved, and instructions per decision 0.6388 M → 0.6384 M,
−0.06%.

**The shipped arm is a pool change and is not budgeted.** In 200 traced
two-seat `performance` games, Archelos is a candidate in 260 pipeline
iterations across 30 games. It applies alone in 225 of them and asks CR
616.1's order in 24. The other 11 are suppressed, as equal statuses or
beside a counter writer. The pool's `Replacement prompts` fell anyway (0.84 →
0.69 at two seats, 2.19 → 1.04 on `stress`), because a pool change redeals
every deck (§3.1: never A/B across one).

**Reachability** (`--require`, shipped, `performance`, 200 games):

| | 2 seats | 4 seats |
|---|---|---|
| Archelos, Lagoon Mystic — cast / resolved / games / copies per deck | 153 / 153 / 112 (56%) / 1.43 | 120 / 120 / 105 (52%) / 2.88 |
| board diversity | 200 of 200 | 200 of 200 |

**§3 fixture rows, shipped, 50 games / seed 12345**

| | performance | stress |
|---|---|---|
| Wins by seat | 26 (52.0%) / 24 (48.0%) | 29 (58.0%) / 20 (40.0%) |
| Wins by effect | 0 | 1 |
| Avg turns | 28.4 | 28.1 |
| Spells cast | 22.2 | 20.3 |
| Lands played | 17.0 | 16.8 |
| Combat w/ atk | 9.8 | 9.3 |
| Creatures died | 6.9 | 4.7 |
| Damage events | 20.5 | 19.4 |
| Total damage | 63.6 | 49.5 |
| Life changes | 15.1 | 15.4 |
| **Layer walks** | **362** | **429** |
| **Board walks** | **232** | **262** |
| **Memo hits** | **56,000** | **66,853** |
| **Layer frames** | **4,269** | **4,853** |
| **Frames/walk** | **11.81** | **11.32** |
| **Dependency checks** | **4** | **22** |
| **Replacement gathers** | **1040** | **1075** |
| **Restriction queries** | **1041** | **1077** |
| Mana productions | 91 | 110 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.50 | 0.98 |
| Max batch depth | 5 | 5 |
| Decisions | 230 | 304 |
| Priority decisions | 84 | 119 |
| Triggers placed | 2.0 | 1.5 |
| Windows past gate | 29.1 | 46.2 |
| Candidate visits | 37.0 | 69.1 |
| Trigger matches | 3.6 | 2.4 |

The four-seat rows are in the sitting's output (`--players 4`, shipped, 200
games), `performance` / `stress`: `Layer walks` 802 / 985, `Memo hits`
188,071 / 223,567, `Decisions` 470 / 612, `Triggers placed` 5.2 / 4.0, and
`Turns after a departure` 21.0 / 16.7.

**CI's steps, run locally on the shipped build**: both 200-game pools with 0
errors, 0 panics and 0 turn-limit hits, at two seats and four; three runs
under `MTGSIM_HASH_SEED` 1, 2 and 3 (50 games, seed 12345) identical outside
`=== Timing ===`; and `clone_bound_test` in release.

**Re-recorded 2026-09-28 for CV-2a** (a permanent that enters as a copy, CR
707.5 and 616.1c — `copy-effects-architecture.md` §7b, landed). **Pool
change**: `performance` goes 98 → 99 and `stress` 178 → 179, both Clone. The
shipped columns are a new baseline, and the engine columns are the ones
comparable to item 183's.

**Predictions, written before any arm ran** (§7b's A/B arms, now archived).
- **engine vs `main`.** Every gameplay and diagnostic counter `IDENTICAL` on
  both pools at two seats and four. Instructions per decision within +0.3
  points.
- **shipped.** A pool change, so every row moves. Clone copies in about half
  its entries, since the random provider declines a `(0, 1)` pick half the
  time; `Decisions` rise by that prompt; 0 errors, panics and turn-limit hits.
  No scripted fixture migrates, because no existing test casts Clone.

**The A/B, three arms, `close_out.py`**: `main` (`861a812`); **engine**
(`c11748a`, Clone written but unregistered); **shipped** (`014544b`).

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 175,494 / 194,377 | 346,773 / 401,732 |
| audit, shipped | 179,794 / 198,645 | 355,798 / 389,389 |
| instructions / decision, engine vs `main`, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.7387 M → 0.7388 M, **+0.01%** |

Every engine counter file is byte-identical to `main`'s outside `=== Timing
===`, the cost rows and the audit's totals included, as predicted: only
`Rewrite::EnterAsCopy` reaches what CV-2a added, and the frame's loyalty is the
printed number for everything that is not a copy.

**The shipped arm is a pool change and is not budgeted.** In 200 traced
two-seat `performance` games, Clone asked its choice 50 times and copied 27,
a coin as predicted; the other 48 `ChooseCopySource` prompts were Cytoshape's
forced picks. The suite passed unchanged with Clone registered.

**Reachability** (`--require`, shipped, `performance`, 200 games):

| | 2 seats | 4 seats |
|---|---|---|
| Clone — cast / resolved / games / copies per deck | 187 / 186 / 122 (61%) / 1.47 | 119 / 119 / 93 (46%) / 2.85 |
| board diversity | 200 of 200 | 200 of 200 |

**§3 fixture rows, shipped, 50 games / seed 12345**

| | performance | stress |
|---|---|---|
| Wins by seat | 32 (64.0%) / 18 (36.0%) | 21 (42.0%) / 29 (58.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 30.1 | 35.5 |
| Spells cast | 23.2 | 23.5 |
| Lands played | 18.1 | 20.2 |
| Combat w/ atk | 11.2 | 11.3 |
| Creatures died | 7.2 | 5.9 |
| Damage events | 25.4 | 23.2 |
| Total damage | 93.8 | 64.6 |
| Life changes | 14.5 | 18.9 |
| **Layer walks** | **385** | **627** |
| **Board walks** | **245** | **399** |
| **Memo hits** | **69,830** | **186,948** |
| **Layer frames** | **5,008** | **13,687** |
| **Frames/walk** | **13.00** | **21.84** |
| **Dependency checks** | **26** | **336** |
| **Replacement gathers** | **1142** | **1553** |
| **Restriction queries** | **1145** | **1556** |
| Mana productions | 94 | 171 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 1.72 | 6.18 |
| Max batch depth | 5 | 5 |
| Decisions | 245 | 549 |
| Priority decisions | 89 | 219 |
| Triggers placed | 1.7 | 3.4 |
| Windows past gate | 28.0 | 53.0 |
| Candidate visits | 46.3 | 74.9 |
| Trigger matches | 3.2 | 4.3 |

The four-seat rows are in the sitting's output (`--players 4`, shipped, 200
games), `performance` / `stress`: `Layer walks` 800 / 1,079, `Memo hits`
195,068 / 244,735, `Decisions` 456 / 639, `Triggers placed` 5.4 / 4.2, and
`Turns after a departure` 20.9 / 18.0.

**CI's steps, run locally on the shipped build**: both 200-game pools with 0
errors, 0 panics and 0 turn-limit hits; three runs under `MTGSIM_HASH_SEED` 1,
2 and 3 (50 games, seed 12345) identical outside `=== Timing ===`; and
`clone_bound_test` in release.

**Re-recorded 2026-09-27 for item 183's stacked effect** (`StackEntry.effect`
shared across a fork; `codebase-state.md` item 183's TR-2b note; `roadmap-v2.md`
B10 stays open). No pool change. `close_out.py`, `main` = `b4328fa` against the
engine arm `6f94cf7`:

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs main, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 175,494 / 194,377 | 346,773 / 401,732 |
| instructions / decision, engine vs main, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.7385 M → 0.7389 M, **+0.06%** |

Every counter file is byte-identical to `main`'s outside `=== Timing ===`, the
cost rows and the audit's totals included, as predicted: no counter reads a
clone, and nothing in play clones a `StackEntry`. Instructions moved inside the
predicted ±0.1%, a push adding the `Arc`'s allocation and resolution its free
against a smaller entry to move.

**The clone**, read by `tests/stacked_effect_clone_test.rs`: eight spells cast
from hand onto one stack, then one clone's allocations and bytes.

| | `main` (`b4328fa`) | engine (`6f94cf7`) |
|---|---|---|
| eight Diabolic Edicts | 42, 16,227 | 26, 10,019 |
| eight heap-free instants, the edict's cost and target | 26, 15,267 | 26, 10,019 |
| per edict | +2, +120 | 0, 0 |

The heap-free board's 5,248 bytes are the stack's 16-slot table at 328 bytes a
slot: `StackEntry` fell from 688 bytes to 360.

**Re-recorded 2026-09-26 for TR-2b** ("may", CR 118.12's answer, and the
`departed` frames — `triggers-architecture.md` §12, TR-2b; `codebase-state.md`
items 24 and 169 closed, 163's elision half built). **Pool change**:
`performance` goes 96 → 98 (Psychosis Crawler, Cosi's Trickster) and `stress`
175 → 178 (plus Nykthos Paragon). The shipped columns are therefore a new
baseline, and the engine columns are the ones comparable to TR-2a's.

**Predictions, written before any arm ran** (§12's TR-2b section, now
archived).
- **engine vs `main`.** Every gameplay row `IDENTICAL` on both pools at both
  seat counts, and the dumps identical game by game. `Windows past gate` and
  `Candidate visits` identical, or up where a zone-map or granted trigger
  exists. Every other row identical. CPU per decision inside the budget.
- **elision vs engine.** `differ`, and each diverging game's first difference
  an `OrderTriggers` prompt one arm asks and the other does not. Only the
  engine arm asks Soul Warden's triggers for creatures entering together; only
  the elision arm asks two Vengeful Warchiefs on one first life loss, and on
  `stress` two Paladins of Atonement at one upkeep.
- **shipped.** A pool change. `Triggers placed` rises with Crawler's draws,
  and the Trickster's trigger is rare: its only shuffle on `performance` is an
  opponent's Darksteel Colossus shuffled back in.
- **audit.** Agrees on every arm.

**The A/B, four arms, `close_out.py`**: `main` at #191's merge (`5fdf342`);
**engine** (`c4d508a`, TR-2b with TR-1's predicate, the cards unregistered);
**elision** (`808147c`, the new predicate, the cards still unregistered);
**shipped** (`02edc7a`). Both pools at two seats and four, 200 games at seed
12345, the counter runs audited; timing 3 × 200 on `performance`.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs `main`, both pools | **IDENTICAL** | **IDENTICAL** |
| dumps, engine vs `main`, games differing of 200, `performance` / `stress` | 0 / 0 | 0 / 0 |
| `Memo hits`, `main` → engine, `performance` / `stress` | 62,169 → 62,167 / 82,694 → 82,693 | 182,102 → 182,093 / 244,473 → 244,465 |
| instructions / decision, engine vs `main`, callgrind, the Commander board | — | 0.7677 M → 0.7674 M, **−0.03%** |
| `µs / decision`, engine vs `main`, `performance` — §3.1's budget | 28.7 → 27.9, −2.7% | — |
| audit, engine, `performance` / `stress` | 174,774 / 195,883 agreed | 343,421 / 393,287 agreed |
| audit, elision | 175,298 / 195,722 agreed | 343,380 / 395,064 agreed |
| audit, shipped | 175,494 / 194,377 agreed | 346,773 / 401,732 agreed |
| deterministic, every arm | yes | yes |

**The cost rows, attributed.**
- **`Memo hits` fell by 1–9, which the prediction missed.** A probe rebuilt
  the engine arm with the old reads restored, and every reading came back
  within 1 of `main`'s. Most of it is the edict's choice. It reads its filter
  only for the chooser's own permanents, where `main`'s enumeration read every
  creature's. The rest is CR 109.5's named "you", which skips the source's
  frame: 2 of four-seat `stress`'s 8.
- **The first sitting read `Restriction queries` 2,216 → 2,217** at four seats
  on `performance`. `Sacrifice` re-ran `admits` on a permanent its choice's
  candidate filter had just admitted, with nothing moved in between. The
  re-check was folded out of the choice's commit (`2369229`), and the re-run
  sitting reads the row identical to `main`'s. Every number in this block is
  the re-run's.

**Game by game, elision vs engine.** The 200-game `--dump-events` streams
diffed per game, then each diverging game traced on both arms (`--trace-game`)
and its first differing trace record read.

| the first difference | `performance`, 2 / 4 seats | `stress`, 2 / 4 seats |
|---|---|---|
| engine asks one Soul Warden's triggers for creatures entering together, and elision does not | 2 / 9 | 3 / 12 |
| elision asks two Vengeful Warchiefs of one player on one first life loss, and engine does not | 0 / 1 | 0 / 0 |
| anything else | 0 / 0 | 0 / 0 |

27 of 800 games diverge, each at an `OrderTriggers` decision one arm asks and
the other does not. No game put two Paladins of Atonement's triggers in one
upkeep, so that predicted case never arose.

**The shipped arm is a pool change and is not budgeted.** `Triggers placed`
reads 2.2 / 5.0 on `performance` (`main` 1.2 / 3.6) and 1.4 / 4.0 on `stress`
(1.3 / 3.6). In the two-seat `performance` dump, Psychosis Crawler places 142
triggers in 200 games, one per card drawn, and Cosi's Trickster places 1. All
ten shuffles in those games are a Darksteel Colossus shuffled into its owner's
library, and the Trickster's one trigger follows an opponent's.

**Reachability** (`--require`, shipped, `performance`, 200 games):

| | 2 seats | 4 seats |
|---|---|---|
| Psychosis Crawler — cast / resolved / games / copies per deck | 202 / 200 / 131 (66%) / 1.46 | 129 / 128 / 115 (58%) / 2.94 |
| Cosi's Trickster | 212 / 211 / 139 (70%) / 1.47 | 107 / 106 / 90 (45%) / 2.86 |
| board diversity | 200 of 200 | 200 of 200 |

**§3 fixture rows, shipped, 50 games / seed 12345**

| | performance | stress |
|---|---|---|
| Wins by seat | 31 (62.0%) / 19 (38.0%) | 29 (58.0%) / 20 (40.0%) |
| Wins by effect | 0 | 1 |
| Avg turns | 29.2 | 28.8 |
| Spells cast | 22.3 | 20.2 |
| Lands played | 17.3 | 17.8 |
| Combat w/ atk | 10.6 | 9.0 |
| Creatures died | 6.7 | 4.6 |
| Damage events | 22.9 | 19.9 |
| Total damage | 67.4 | 61.4 |
| Life changes | 15.7 | 14.1 |
| **Layer walks** | **375** | **495** |
| **Board walks** | **240** | **290** |
| **Memo hits** | **61,114** | **88,340** |
| **Layer frames** | **4,446** | **6,423** |
| **Frames/walk** | **11.85** | **12.99** |
| **Dependency checks** | **11** | **33** |
| **Replacement gathers** | **1065** | **1167** |
| **Restriction queries** | **1067** | **1169** |
| Mana productions | 85 | 122 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.44 | 0.78 |
| Max batch depth | 4 | 5 |
| Decisions | 233 | 362 |
| Priority decisions | 88 | 144 |
| Triggers placed | 2.2 | 0.9 |
| Windows past gate | 26.3 | 35.3 |
| Candidate visits | 46.8 | 67.3 |
| Trigger matches | 3.3 | 1.5 |

The four-seat rows are in the sitting's output (`--players 4`, shipped, 200
games), `performance` / `stress`: `Layer walks` 772 / 1,077, `Memo hits`
183,013 / 257,828, `Decisions` 445 / 706, `Triggers placed` 5.0 / 4.0, and
`Turns after a departure` 20.4 / 18.0.

**Determinism**: three `fuzz_games` runs under `MTGSIM_HASH_SEED` 1, 2 and 3
(200 games, seed 12345, shipped) were identical line for line outside `===
Timing ===`, on both pools at two seats and four. Every timing round of the
sitting also reproduced its counter run.

**Review round 4** (the owner's code review of #193): names and shapes, no
behavior. The round's head (`2b0a4bb`) against the landing head (`1a36b55`),
both pools at two seats and four: every counter `IDENTICAL`, cost rows
included, and the audit agreed on the same dispatches, 175,494 / 194,377 and
346,773 / 401,732.

**Re-recorded 2026-09-25 for LL** (a card in a library or a hand walked only
when something reads it; `layers-architecture.md` §13e; `codebase-state.md`
items 181 and 182 closed, 183 and 184 filed; `roadmap-v2.md` A6b). No pool
change. `close_out.py`, `main` = `3656382` against the engine arm `0a69aa4`:

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs main, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 174,774 / 195,883 | 343,421 / 393,287 |
| instructions / decision, engine vs main, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.7655 M → 0.7682 M, **+0.36%** |

Every counter file is byte-identical to `main`'s outside `=== Timing ===`, the
cost rows included, as predicted. The +0.36% is at the top of the predicted
+0.1% to +0.4%: item 182's gate scans the registry once per nonland hand card
per castability check, and the seed probes `seen` once per `SourceOnly`
static row. The last commit, `0c5e313`, only gates a debug-only enum variant.

**`zone_reach_cost_test`**, re-read, with the card out; cells read
`performance` / `stress`, and item 181's reading is the "before":

| | no row | Teferi's clause, before → LL | Lattice's clause, before → LL |
|---|---|---|---|
| µs / decision | 68.4 / 55.8 | 206.2 / 146.8 → **78.5 / 64.8** | 215.3 / 154.4 → **84.0 / 71.2** |
| floor 1, decisions / s on one thread | 14,620 / 17,920 | 4,850 / 6,810 → **12,734 / 15,435** | 4,640 / 6,480 → **11,907 / 14,054** |
| layer frames / decision | 41.5 / 25.1 | 307.7 / 214.1 → 55.1 / 47.0 | 307.7 / 218.6 → 58.9 / 43.4 |
| layer walks / decision | 1.61 / 1.21 | 1.14 / 0.74 → 5.83 / 5.05 | 1.14 / 0.74 → 5.21 / 5.90 |
| worst clone on `performance`: µs, KB, allocations | 7.3, 98.2, 40 | 10.0, 112.4, 65 → 9.3, 94.5, 39 | 10.1, 112.4, 65 → 7.9, 98.4, 40 |
| redeal cold − warm, by-turn medians from turn 10, µs | 3.1–30.4 / 2.9–35.3 | 76–146 / 119–179 → 5.5–50.8 / 5.4–63.8 | 84–159 / 137–224 → 6.0–40.5 / 7.1–49.3 |
| games diverging from the no-row arm | | 0 → 20 of 20 / 0 → 3 of 3 | 0 → 0 of 20 / 1 → 1 of 3 |

A pass now adds 15.4 / 12.1 objects off the battlefield, and leaves 317.6 /
342.0 cards in libraries and hands out. Three moves nobody predicted:
- **Floor 1 holds; this sitting read it under the predicted ≥ 12,800 /
  ≥ 16,500, and the machine was why.** The sitting ran seconds after about
  four minutes of full-core builds and a debug test suite, on the native
  Windows machine: a wall-clock reading, where callgrind's count above is
  not one. Every arm read slow, the no-row arm 9–13% under the two sittings
  before it. Two re-reads on an idle machine at review (2026-09-26) put the
  no-row arm at 60.7 / 44.6 µs and floor 1 at **14,290–15,756 /
  18,092–18,922**, above the prediction. The lever's ratio moved between
  sittings too, ×1.05–1.24 against this sitting's ×1.15–1.23.
- **Layer walks per decision rose to 5–6.** Item 182's gate asks about every
  nonland hand card at each castability check, and on these boards each is a
  replayed walk once per epoch.
- **Floor 3 breaks on `stress` 12351 under Teferi's clause**, a game item 182
  changed. A stack 29 deep during turn 79 left `stack_entries` at 56 slots of
  664 bytes, and the battlefield map at 112 of 360: 138.3 KB at turn 80 and
  150.4 KB at the end, against 75.1 and 76.9 without the clause. A throwaway
  that cloned each public field alone put 54.5 KB on the two maps and about 9
  on LL's memo (`codebase-state.md` item 183). **Fixed at review:** a clone
  rebuilds a map whose capacity is past twice its length
  (`types::ids::FitOnClone`), and the game reads 73.2 KB, the worst of the
  gate's 210 readings 90.7 KB, and the worst clone 7.8 µs, from 6.8. A clone
  taken during a deep stack is `roadmap-v2.md` B10's.

**A tripped board**, where the guard holds the hidden zones, costs `main`'s
price. `main`'s engine measured one: a {2} artifact carrying Biotransference's
and Arcane Adaptation's clauses read 219.9–265.1 / 156.9–187.2 µs per decision,
3,770–4,550 / 5,340–6,370 per second. The worse order is item 181's board
plus one CR 613.8 exact test per pass, about 50 µs, which always answers
"no". **The pre-check's grain on the pools**, for the owner's note at
approval: 1,337 / 1,844 exact tests in 20 Commander games answered "no",
about 1% and 0.7% of engine time, and a value grain and a direction grain
would have skipped most of them (`backlog.md` §2.39).

**Re-recorded 2026-09-25 for item 180** (registry rows shared across a fork;
`codebase-state.md` item 180 closed; `roadmap-v2.md` A6b). No pool change.
`close_out.py`, `main` = `be6e181` against the engine arm `e710961`:

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs main, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 174,774 / 195,883 | 343,421 / 393,287 |
| instructions / decision, engine vs main, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.7663 M → 0.7654 M, **−0.12%** |

Every counter file is byte-identical to `main`'s outside `=== Timing ===`, the
cost rows included, as predicted.

**The clone**, read by `tests/clone_bound_test.rs` itself: 24 games, 211
checkpoints, `MTGSIM_HASH_SEED=1`, allocations and KB.

| | before (`e8c8316`) | rows shared (`4c76f1a`) | and the zone lists (`e710961`) |
|---|---|---|---|
| `performance` 12350, turn 100 | 68, 100.4 | 40, 97.8 | **34, 93.3** |
| worst allocations | 68 (12350, turn 100) | 43 (12350's turns 30–60; 12358's turn 50) | **40** (12358, turn 50) |
| worst KB | 102.2 (12350's end) | 100.0 (`stress` 12351's end) | 99.9 (the same) |
| mean allocations per checkpoint | 36.3 | | 29.9 |

Every checkpoint fell or held, by 0–34 allocations. **Three moves nobody
predicted:**
- **34 at 12350, not 33.** The rows took exactly the 28. The lists took six,
  not seven: the seventh allocation #189's attribution put under that field is
  the map's own table, which stays.
- **The worst clone is `performance` 12358's turn 50**, not a `stress` seed or
  12349. Its rows and lists held three allocations between them: 43 → 40.
- **Instructions fell 0.12%**, against a predicted small rise. Not attributed.
  One place the change does less work is `add`'s insert, `retain`'s rebuild and
  `update_rows`' re-sort, which now move pointers rather than rows.

**Measured 2026-09-25 for item 181** (a row reaching the hidden zones;
`codebase-state.md` items 181 and 182). No engine or pool change.
`tests/zone_reach_cost_test.rs`, 64 s in release: `close_out.py`'s 20
`performance` games and the clone test's three `stress` seeds at Commander scale,
each played with a blank {2} artifact under player 0 from setup on, and with each
of two fixtures in its place: **Teferi's clause** (player 0's creature cards off
the battlefield have flash) and **Lattice's** (every card off it is colorless).
Time is the median of five interleaved rounds; "card on" counts the turns the card
stayed on the battlefield, 82–89% of decisions. Cells read `performance` / `stress`:

| | no row | Teferi's clause | Lattice's clause |
|---|---|---|---|
| board walks / decision | 1.01 / 0.70 | 1.01 / 0.70 | 1.01 / 0.71 |
| layer frames / decision | 41.5 / 25.1 | 307.7 / 214.1 (×7.4 / ×8.5) | 307.7 / 218.6 (×7.4 / ×8.7) |
| µs / decision, whole games | 68.7 / 50.1 | 188.1 / 133.6 (×2.74 / ×2.66) | 195.7 / 142.6 (×2.85 / ×2.84) |
| µs / decision, card on | 62.7 / 49.6 | 206.2 / 146.8 (×3.29 / ×2.96) | 215.3 / 154.4 (×3.43 / ×3.11) |
| floor 1, decisions / s on one thread, card on | 15,950 / 20,160 | **4,850 / 6,810** | **4,640 / 6,480** |
| games diverging from the no-row arm | | 0 of 20 / 0 of 3 | 0 of 20 / 1 of 3 |
| worst clone on `performance`: KB, allocations, µs | 102.7, 65, 7.8 | 112.4, 65, 10.0 | 112.4, 65, 10.1 |
| worst clone on `stress` | 92.9, 43, 6.8 | 102.1, 45, 9.7 | 101.8, 42, 9.7 |
| redeal, first decision cold − warm, by-turn medians from turn 10, µs | 3–37 / 3–39 | 76–146 / 119–179 | 84–159 / 137–224 |

- **Floor 1 fails with either row.** Board walks per decision did not move; each
  walk seeds every object off the battlefield, 333–354 at the checkpoints, of
  which Teferi's filter matches 7.0–8.3%.
- **Floors 2 and 3 hold on the proxies, and floor 2's time is at its bound.** The
  memo holds a frame for every card from the first pass: 0–19 KB more at each
  game's end, no allocations more on Lattice's board and two on Teferi's (its
  `And` filter's boxes), and 1.5–4 µs more for a clone and its drop, which count
  every memoized `Arc` up and down. The 65 allocations at `performance` 12350's
  turn 100 are the board's: with no card placed, that game reads 68 there (item 180).
- **The cold redeal is one walk of about 400 objects** at every stage of the game;
  without the row it grows with the battlefield. The redeal itself took 0.5–3.4 µs.
- Teferi's row changes no game, since the cast-timing check reads printed flash
  (item 182); Lattice's changed one of 23, at its 129th decision.

**Where the extra goes**, from a throwaway probe: thread-local timers and
counters, the median of three rounds, totals 4% over the instrument's. µs per
decision on `performance`:

| | no row | Teferi's | Lattice's |
|---|---:|---:|---:|
| seeding members off the battlefield / collecting them | 0.5 / 0.7 | 49.1 / 6.0 | 46.6 / 5.8 |
| seeding battlefield members | 5.3 | 6.8 | 6.6 |
| the layer loop | 14.6 | 52.4 | 61.8 |
| storing frames in the memo, the stale ones dropped | 3.7 | 30.9 | 30.5 |

- **Frames built and thrown away are 61–67% of the extra**, counting seeding,
  collecting and storing. The layer loop is the rest: every row's zone gate over
  ~270 more members, and the fixture's own row.
- **0.22% of the frames seeded off the battlefield are read before the next
  bump**, and 0.28% on `stress`, under one read per pass. The cast path asks a
  hand card's printed characteristics, and nothing asks a library card's.
- **6–13% of epoch writes are ones no frame off the battlefield depends on**
  (counters, attachments, an entity's arrival, battlefield-only rows): every zone
  move has one end off the battlefield, and only 1.3–3.9% of passes follow nothing
  but such writes. The look-ahead's boards seed the same members (14,512 seeds
  against 12,189 memo misses).

**Attributed at the review**, with a throwaway that clones each field and
each registry row of one state alone:
- **`performance` 12350's 68 allocations at turn 100.** 28 are eight registry
  rows' filter trees: five Blood Moon rows at 4 each, March of the Machines' two
  rows at 3 each, and Wonder's row at 2 (item 180). Of the other 40, only the
  zone replacement sources' 7 grow with the board.
- **The row's clone cost is the memo alone.** At `performance` 12351's end,
  every public field clones the same with and without Teferi's clause. The rest
  goes from 6.3 KB and 1.67 µs to 25.0 KB and 3.36 µs.
- **Objects off the battlefield per prompt**, over the 23 games: 280.6 in
  libraries (88.9%), 14.3 in hands (4.5%), 17.7 in graveyards, 2.9 in exile
  and 0.3 on the stack.

**Against the PR body's predictions**, three moves nobody predicted: reads at 0.2%
against "10% or fewer", floor 3 holding (+0–19 KB against +12–40), and floor 2's
proxy broken without the row. Frames came in under their range (×7.4–8.7 against
×10–16), time at its low end (×3.0–3.4 with the card on, against ×3–5).

**Measured 2026-09-25 for the bounded-state PR** (`roadmap-v2.md` A6a;
`codebase-state.md` items 42 and 179 closed). No pool change. `close_out.py`,
`main` = `e5ec152` against the engine arm `2f1860c`:

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, engine vs main, performance / stress | **IDENTICAL** / **IDENTICAL** | **IDENTICAL** / **IDENTICAL** |
| audit, engine, performance / stress, dispatches agreed | 174,774 / 195,883 | 343,421 / 393,287 |
| instructions / decision, engine vs main, callgrind, `--games 20 --seed 12345 --pool performance --players 4 --deck-size 100 --life 40` | | 0.7674 M → 0.7666 M, **−0.11%** |

No cost row moved, and the fixture rows, read off the recorder now, match to
the digit. All three held as predicted, the budget line as "flat".

**The clone, by item 143's method**, from a throwaway probe: time is the median
of five means of 2,000 clone-and-drops, in a release build on one thread;
bytes and allocations come from one held clone; `MTGSIM_HASH_SEED=1`. On
`main` the probe first reproduced the floors report's KB and allocation
columns exactly, once a checkpoint was named by the turn about to be played.
Each game's end, and this branch's worst checkpoint over three sittings:

| game, turns | `main`: with the log / without | this branch | branch worst: µs / KB / allocs |
|---|---|---|---|
| `stress` 12345, 70 | 39.6 µs, 430.0 KB, 580 / 4.4, 136.9, 33 | 3.7 µs, 92.9 KB, 29 | 8.5 / 92.9 / 46 |
| `stress` 777, 49 | 32.2, 347.7, 417 / 4.0, 96.2, 30 | 3.3, 68.6, 26 | 6.0 / 73.0 / 36 |
| `stress` 12351, 184 | 135.7, 1,175.9, 1,479 / 7.3, 194.5, 45 | 4.9, 101.0, 41 | 6.6 / 101.0 / 44 |
| `performance` 12345, 64 | 40.5, 395.2, 554 / 4.3, 101.9, 29 | 3.5, 66.6, 25 | 6.1 / 72.0 / 42 |
| `performance` 12387, 168 | 110.2, 834.9, 1,022 / 7.6, 209.0, 34 | 4.9, 107.1, 30 | 7.9 / 107.1 / 46 |

The window held no record at any checkpoint. The bounded history costs 5.2 KB
and four allocations against an emptied one, at every size of game. Bytes and
allocations repeat exactly across sittings. The worst µs moves between them,
by up to 2 µs at one checkpoint: it is 8.5, 8.2 and 6.4 µs at `stress` 12345's
turn 10 in three sittings, and timing a clone of a fresh clone reads the same.

**The observation cost k** (`backlog.md` §2.9's cost section). The naive
Commander observation is every public object's effective characteristics, the
decider's hand and every player's hidden-zone counts. It is written into a
reused buffer, as item 140's binding would write it, at every prompt with two
or more answers that reaches the provider below `ManaWindowStop`. k is its time
over the engine time of the same games unobserved, medians of five:

| board | games | decisions (`ui::ask`) | observed | engine µs / decision | observation µs | u32s | k |
|---|---:|---:|---:|---:|---:|---:|---:|
| `performance`, Commander | 20 | 14,022 | 12,738 | 66.3 | 7.7 | 1,002 | **0.106** |
| `stress`, Commander, the three above | 3 | 4,833 | 4,013 | 54.0 | 9.0 | 1,109 | 0.139 |

**The naive redeal** (§2.34), at the same checkpoints. It shuffles the viewer's
library and redeals each opponent's hand from their hand and library together,
drawing on `GameState.rng`. It took **1.7–6.1 µs**, falling as the libraries
empty: about one clone again (3.7–8.5 µs), so a determinized fork is about
twice a plain one. **The first decision after it:**
- **Warm**, with no epoch bump, it spends the layer walks a fork without a
  redeal spends.
- **Cold**, with the epoch bumped, it spends one board walk more, 10–40 µs from
  mid-game on.
- **The warm result does not carry to v1.** The bump is needed whenever a
  registry row reaches a hidden zone the redeal moves cards between
  (`layers/board.rs`'s membership, one compare on
  `RegistryScopeSummary::reachable_zones`). None of the 39 checkpoints had
  such a row only because these pools have no card that makes one: their
  zone-reaching effects reach graveyards. Mycosynth Lattice, Painter's Servant
  and Arcane Adaptation do, and they are played. **With one on the table every
  redeal is cold, and the cold walk is bigger too**, because every card in the
  zones the row reaches joins every pass: about 400 objects at four seats
  instead of about 40 (`layers-architecture.md`, LJ). That board is
  unmeasured, for the redeal and for ordinary play alike (`codebase-state.md`
  item 181).
- **What the missing information model does change is the redeal itself.**
  With no knowledge record every hidden card counts as unknown, so the redeal
  shuffles all of them. A real one keeps the known cards in place and pays a
  lookup for each. So these are first readings of the shuffle, and the
  observation above has no visibility query in it either.

**Review round 2: a board heavy in grant and copy rows.** The clone was
measured at every priority prompt of ten Commander games (`stress`,
12345–12354), with eight copies each of Citanul Hierophants, Cytoshape,
Mirrorweave and Mirrorform in every deck:

| | before | after the `Arc`s (`244c64a`) |
|---|---|---|
| worst clone, allocations | 97 | 65 |
| the registry's share, at the prompt with the most rows (10 grant, 1 copy) | 58 | 23 |
| mean allocations per clone, by game | 36.1–49.7 | 32.0–42.9 |
| worst clone, KB | 118.0 | 116.6 |

The grant and copy payloads are shared now, and a match shares its trigger's
def. The one game in ten that is still one over floor 2's proxy is paying for
the registry's per-row payloads (`codebase-state.md` item 180). `close_out.py`
on `ddbf5ad` against `main`: every gameplay row **IDENTICAL** on both pools at two seats and four, no cost row moved, and 0.7675 M → 0.7665 M instructions per decision (**−0.14%**). Round 1's arm read 0.7666 M, so on this board, whose pool has few grants and fewer trigger matches, the `Arc`s cost nothing and save little.

**Calibrated 2026-09-25: does a cycle estimate read CPU better than
instructions?** (the process PR; `engineering-practices.md#the-budget`). The
owner adopted callgrind for the per-PR budget on one condition: any cycle
estimate had to rest on data. The sample was six engine builds whose layouts
differ: 2026-09-15 (UUID ids), A4g's two 2026-09-16 arms, `28a1d18`, `45d32e7`
and `e0e5ed0`. They ran on four boards at seed 12345: `performance` at two seats
(40 games), `performance` and `stress` at four (20 each), and Commander scale
(10). That is 23 samples, since the 2026-09-15 build predates `--deck-size`.

Each sample ran once under `valgrind --tool=callgrind --cache-sim=yes
--branch-sim=yes`, with the reference machine's L1 and L2 pinned
(`--I1=32768,8,64 --D1=32768,8,64 --LL=1048576,8,64`). It then ran seven times
natively, interleaved and serial, for its median CPU time. `MTGSIM_HASH_SEED=1`
was set throughout. Each pair of builds on one board, 55 pairs, was predicted
three ways:

| predictor of the measured delta | error in points, mean / median / max |
|---|---|
| instructions alone | **1.76 / 1.40 / 5.19** |
| KCachegrind's weights: instructions, plus 10 per L1 miss, 100 per last-level miss and 10 per mispredict | 2.89 / 2.81 / 9.08 |
| weights fitted to the 23 times by least squares, refit without both builds of each pair | 2.39 / 2.21 / 6.12 |

- The fit is not physical. Against 0.07 ns an instruction, its L1-miss weight
  comes out negative (−1.6 ns), an L2 miss 44 ns, and a mispredict 4.5 ns.
- The simulation costs 2.6× a plain run (18.2 s against 6.9 s on five
  Commander games). Its miss counts repeat to 0.1%.
- A plain instruction count repeats to 0.05% run to run, and to 0.01% with the
  hasher's seed pinned; std's `RandomState` keys vary the rest.
- The stopwatch is the noisy side. Seven-run spreads were 4–16% on runs of
  0.2–1.6 s, so part of every error above is the timing's.

**So the budget reads instructions per decision**, and stalls are read in time
at the readiness pass. The probe script is not committed: it read WSL-local arm
builds that exist on this machine only.

**The wrapper's first reading.** `plans/close_out.py` was validated on TR-2a's
arms, `71b3caa` against `0e5f34a` and `4c6d469`, and reproduced every recorded
row. TR-2a's engine arm reads **+0.18% instructions per decision** on the
20-game Commander board (0.7256 M → 0.7269 M; +0.19% in one of three runs).
Three timing sittings had put that cost at +2.9%, +1.3% and −0.2%. The
wrapper's verdict names `Life changes` on `performance` (17.4 → 17.3,
lifelink's merged gain lines). TR-2a's block below kept that row out of its
IDENTICAL line and gave it a row of its own.

**Re-recorded 2026-09-24 for TR-2a** (the histories, the gates and each
player — `triggers-architecture.md` §12, TR-2a; `codebase-state.md` items 122
and 172 closed, 171 half closed). **Pool change**: `performance` goes 94 → 96
(Vengeful Warchief, Elvish Warmaster) and `stress` 171 → 175 (plus Paladin of
Atonement and Temple Bell). The shipped columns are therefore a new baseline,
and the engine columns are the ones comparable to TR-1b's.

**Predictions, written before any arm ran.**
- Each engine step against `main` reads every gameplay row `IDENTICAL` on both
  pools.
- On `stress`, the rider's new order changes which draw line comes first, not
  which cards anyone draws.
- Lifelink's summed gain changes no life total, and no pooled card triggers on
  a single gain.
- The Layer 4 fix likely moves no game at seed 12345.
- The cost rows move up with the histories, which read a spell's types as it
  is cast.
- CPU per decision stays inside the budget, and the audit agrees on every arm.

**The A/B, five arms, `fuzz_ab.py`**: `main` at #185's merge (`71b3caa`);
**each** (`0e5f34a`, item 122, the last commit before lifelink);
**lifelink** (`925781d`); **engine** (`4c6d469`, the engine complete with the
four cards unregistered); **shipped** (`dd5d48b`). Both pools at two seats and
four, 200 games at seed 12345, timing 3×200 on `performance`, and the counter
runs audited.

| | 2 seats | 4 seats |
|---|---|---|
| gameplay rows, each, lifelink and engine vs `main`, both pools | **IDENTICAL** | **IDENTICAL** |
| `Layer walks`, `main` → each, `performance` / `stress` | 358 → 380 / 487 → 504 | 764 → 805 / 1,057 → 1,086 |
| `Candidate visits`, `main` → engine, `performance` / `stress` | 31.0 → 31.0 / 30.2 → 30.3 | 109.0 → 111.0 / 112.7 → 113.9 |
| `Life changes`, each → lifelink, `performance` | 17.4 → 17.3 | 46.2 → 46.1 |
| `µs / decision`, engine vs `main` — §3.1's budget | 30.6 → 31.7, +3.8% | 48.0 → 49.4, +2.9% |
| the same, re-taken at five rounds (three arms) | — | 49.1 → 49.8, **+1.3%**; each +0.1% |
| audit, engine arms, `performance` / `stress` | 177,397 / 209,234 agreed | 360,439 / 410,372 agreed |
| deterministic, every arm | yes | yes |

**The budget.** The three-round sitting read the engine arm over the
four-seat line, at +2.9%. The re-take at five rounds read +1.3%, with the
each arm at +0.1%, so the first reading sat inside the sitting's own spread
(~2–6%, `fuzz_ab.py`). Both are recorded here for the reviewer. The review
asked for another reading: at seven rounds the engine arm read **−0.2%** at
four seats and −2.4% at two. Three sittings of the same two binaries read
+2.9%, +1.3% and −0.2% at four seats, so TR-2a's cost is below what a timing
sitting can resolve.

**The cost rows, attributed by bisect** (each commit built alone, 200 games,
four seats, `performance`):
- **`Layer walks` +41 (+5.4%) is the histories commit** (`88d78a1`), as
  predicted: one walk per cast, for a spell the memo has not seen yet. The new
  walks are cheap. `Frames/walk` falls 19.53 → 18.60 and `ms / 1,000 walks`
  falls 3–5%, so the rows move more than the time does.
- **`Candidate visits` +0.6 is the `CastsSpell` commit** (`bf7e08e`), and
  the prediction missed it. `main` gave `SpellCast` no kind, so a cast's
  window returned at the kinds probe. With a kind, the window passes that
  probe. Where a granted or zone-map trigger exists, it then takes the
  whole-list legs, which the mask does not narrow (§11).
- **The engine arm's further +1.4 is the Layer 4 fix**, the only runtime
  change between lifelink and engine. A batch that departs Blood Moon or Urborg
  now takes a snapshot, so its window reaches the frame legs, and `Windows past
  gate` goes 70.8 → 70.9.

**Game by game**: the 200-game `--dump-events` streams of neighboring arms,
diffed per game.

| step | `performance`, 2 / 4 seats | `stress`, 2 / 4 seats |
|---|---|---|
| `main` → each | 0 / 0 | 0 / 1 |
| each → lifelink | 103 / 139, 7 / 16 of them merging | 76 / 115, 2 / 9 of them merging |
| lifelink → engine | 0 / 0 | 0 / 0 |

- **`main` → each.** The one game is four-seat `stress` game 146. P0 is
  active and controls Alms Collector, and P1's draw-two is replaced. `main`
  drew P1's card first, where CR 121.2c draws the active player's first. The
  lines are the same, reordered.
- **each → lifelink.** In every differing game, the event sequences are
  identical once the `LifeChanged` lines are removed. Every player's life
  total is also identical at every step boundary.
  - A gain now comes after its batch's other members (CR 120.4c–d).
  - A lifelinker's simultaneous gains merge (CR 702.15e): 7 / 17 fewer gain
    lines on `performance` and 2 / 13 on `stress`.

  The prediction foresaw the merge and not the move, which is the larger
  half: any lifelink damage dealt in one batch with other damage moves its
  gain.
- **lifelink → engine.** No game differs.

**The shipped arm is a pool change and is not budgeted.** CPU per decision
against `main` is −1.2% at two seats and +1.0% at four. `Triggers placed`
reads 1.2 / 3.6 on `performance` and 1.3 / 3.6 on `stress`. The two pooled
cards take slots, so fewer TR-1 triggers are dealt.

**Reachability** (`--require`, shipped, `performance`, 200 games):

| | 2 seats | 4 seats |
|---|---|---|
| Vengeful Warchief — cast / resolved / games / copies per deck | 165 / 164 / 109 (54%) / 1.44 | 123 / 123 / 104 (52%) / 2.90 |
| Elvish Warmaster | 189 / 187 / 135 (68%) / 1.43 | 119 / 118 / 99 (50%) / 2.88 |
| `Triggers placed`, with the two forced | 1.7 | 5.1 |
| board diversity | 200 of 200 | 199 of 200 |

**The audited sittings on the shipped arm found zero disagreements.**
- A thousand games at seed 777 on both pools, at two seats and four:
  864,066 / 1,772,511 dispatches on `performance`, and 999,769 / 2,015,689 on
  `stress`.
- The four TR-2a cards ×4 on `stress`: 208,865 / 390,836 dispatches, and 6.3 /
  13.4 triggers placed a game.

Before the Layer 4 fix, the four-seat `stress` sitting at seed 777 panicked in
game 889. That was the audit's first catch on a shipped pool
(`triggers-architecture.md` §4.10).

**§3 fixture rows, shipped, 50 games / seed 12345**

| | performance | stress |
|---|---|---|
| Wins by seat | 29 (58.0%) / 21 (42.0%) | 27 (54.0%) / 22 (44.0%) |
| Wins by effect | 0 | 1 |
| Avg turns | 28.7 | 31.4 |
| Spells cast | 21.8 | 22.6 |
| Lands played | 17.5 | 18.7 |
| Combat w/ atk | 9.5 | 9.3 |
| Creatures died | 6.8 | 5.0 |
| Damage events | 20.8 | 20.2 |
| Total damage | 57.3 | 59.4 |
| Life changes | 13.1 | 16.3 |
| **Layer walks** | **363** | **510** |
| **Board walks** | **223** | **313** |
| **Memo hits** | **56,579** | **97,183** |
| **Layer frames** | **3,985** | **6,565** |
| **Frames/walk** | **10.98** | **12.88** |
| **Dependency checks** | **23** | **20** |
| **Replacement gathers** | **1032** | **1267** |
| **Restriction queries** | **1034** | **1271** |
| Mana productions | 84 | 134 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.10 | 2.64 |
| Max batch depth | 4 | 4 |
| Decisions | 220 | 388 |
| Priority decisions | 83 | 154 |
| Triggers placed | 0.6 | 1.3 |
| Windows past gate | 23.3 | 48.1 |
| Candidate visits | 39.9 | 66.6 |
| Trigger matches | 2.0 | 2.0 |

The four-seat fixture rows are in the sitting's output (`--players 4`,
shipped), `performance` / `stress`: `Layer walks` 745 / 1,200, `Memo hits`
179,434 / 290,725, `Decisions` 431 / 775, `Triggers placed` 2.2 / 2.8, and
`Turns after a departure` 19.6 / 19.6.

**Determinism**: three `fuzz_games` runs under `MTGSIM_HASH_SEED` 1, 2 and 3
(200 games, seed 12345, shipped) were identical line for line outside `===
Timing ===`, on both pools at two seats and four. Every timing round of the
sitting also reproduced its counter run (`deterministic: yes` on all five
arms).

**Review round 1** (the owner's review of #186). The round's head was run
against the first head, both pools, two seats and four. Counters were
`IDENTICAL`, and the audit agreed on the same dispatches. The round only
refactored: it changed the history's shape, the recipient's shape, names,
and the turn the opening hands are drawn in. **Review round 2** (lifelink's
gain from the batch's own damage, no state) was also `IDENTICAL` against round
1's head on both pools at two seats and four.

**Re-recorded 2026-09-24 for item 176** (a redirect keeps the act —
`codebase-state.md` item 176; `GameActionTemplate::ZoneChangeTo` names only a
destination). **No pool change**, so there is no new fixture table:
`performance` stays at 94 and `stress` at 171. What moves is a label on the
performed record, and one prompt.

**Expected, as the brief stated it before the run:** a `differ` only where a
redirect moves. Academy's CR 616.1 prompt now comes in both orders under
Leyline of the Void, and a move that Rest in Peace or Leyline redirects changes
its label.

**The A/B, `fuzz_ab.py`**: `main` at #183's merge (`ebe9266`) against the fix
(`c7b9a1b`), 200 games, seed 12345, both pools, timing 3×200 on `performance`.
**Counters `IDENTICAL` on both pools**, `Replacement prompts` included (0.14 /
1.80), and the audit agreed on both arms (177,397 / 209,234 dispatches).
Timing: 6.94 → 6.96 ms/game median (+0.3%), µs/decision 29.5 → 29.6,
deterministic on both arms. The counters cannot see a label, and seed 12345's
200 `stress` games never dealt a discard that Leyline and an Academy both
watched with Leyline chosen first.

**Game by game**, the 200-game `--dump-events` streams diffed per game. A line
counts as the same event when only its `[cause]` differs:

| board | games differing | lines, cause only | any other difference |
|---|---|---|---|
| `performance` | 7 of 200 | 10 | 0 |
| `stress` | 77 of 200 | 478 | 0 |

Every line is a redirected move that now carries its act. On `performance`,
all 10 are `Hand -> Library` from `[PutIntoLibrary]` to `[Discarded]`: a Nexus
of Fate or a Darksteel Colossus discarded and shuffled in instead. On `stress`:

- `Battlefield -> Exile`, from `[Exiled]`: 202 `DestroyedBySba`,
  25 `Sacrificed`, 14 `Destroyed`, 7 `ZeroToughness`, 5 `AuraSba`;
- `Stack -> Exile`: 147 `Resolved`, 3 `Countered`. `Stack -> Library`:
  32 `Resolved`, Nexus of Fate;
- `Hand -> Exile`: 30 `Discarded`. `Hand -> Library`: 11 `Discarded`;
- `Hand -> Exile`: 2 `PlayedAsLand`, a Dryad Arbor played under Containment
  Priest, which is decision 2's other act that is its destination.

**The Leyline board**: `--pool stress --require "Leyline of the Void,Nephalia
Academy,Mind Rot,Hymn to Tourach" --copies 4`, 200 games, seed 12345, `main`
against the fix. `Replacement prompts` goes 1.90 → 2.31 per game. 169 of 200
games differ, 142 by labels only, and 27 change course. Each was attributed at
its first divergence that is not a label:

- **15** at a discard Leyline was chosen for, where Academy is now offered next
  and accepted: `Hand -> Exile [Exiled]` becomes
  `Hand -> Library [Discarded]`;
- **10** after an earlier discard of that shape where Academy was offered and
  declined. The outcome matches `main`'s but for the label, and the prompt
  spent a draw of the random provider's stream, so a later choice differs;
- **2** after a Nexus of Fate or Darksteel Colossus discard (games 164 and
  174), where the discarding player's Academy is now offered after the card's
  own redirect. It is the same CR 616.1f reader.

**Determinism**: three `fuzz_games` runs, `stress`, 200 games, seed 12345,
under `MTGSIM_HASH_SEED` 1, 2 and 3, were identical line for line except the
timing lines.

**Re-recorded 2026-09-22 for TR-1b** (the dispatch audit — `triggers-architecture.md`
§4.10 and §12's TR-1b row — with main item 174's fix as its first commit, the
dispatcher's counts as three rows, and the first Commander-scale callgrind
reading). **No pool change**, so there is no new fixture table: `performance`
stays at 94 and `stress` at 171. What this block records is four arms'
attribution, the audit's sittings, what it costs, and a baseline.

**Predictions, written before any arm ran.** 174's fix against `main`:
gameplay moving only where a batch departs Humility ahead of a creature whose
look-back ability it had removed (or March ahead of an artifact it animated),
each diverging game attributed; the cost rows moving down, since the frame
became a memo read before the batch performs where it was an uncached board walk per
departure. The audit arm unaudited against 174's: `IDENTICAL`. The audit arm
audited against itself unaudited: `IDENTICAL` counters. The counts arm
against the audit arm: the three new rows and nothing else. Every audited
sitting: zero disagreements.

**The A/B, four arms, `fuzz_ab.py`**: `main` at #178's merge (`28a1d18`),
**fix174** (`e25ceb7`), **audit** (`e083bbd`), **counts** (`45d32e7`). Both
pools, two seats and four, 200 games, seed 12345, timing 3×200 on
`performance`. The sitting now audits its counter runs on every arm whose
binary has `--audit` (audit and counts), and its timing rounds never.

| arm | counters | µs / decision vs `main`, two seats / four |
|---|---|---|
| fix174 vs `main` | every gameplay row identical; six cost rows move, all down | −1.9% / −5.9% |
| audit (audited) vs fix174 (unaudited) | **IDENTICAL** on both pools at two seats and four | −0.8% / −6.1% vs `main` |
| counts vs audit, both audited | **IDENTICAL** outside the three new rows | −0.7% / −6.5% vs `main` |

The six rows, `performance` / `stress`: at two seats `Layer walks` 366 → 358 /
494 → 487, `Board walks` 245 → 237 / 317 → 310, `Memo hits` 64,525 → 64,559 /
101,673 → 101,707, `Layer frames` 4,748 → 4,551 / 7,071 → 6,905, `Frames/walk`
12.96 → 12.71 / 14.32 → 14.19, `Dependency checks` 30 → 29 / 18 → 17; at four
seats 815 → 764 / 1,107 → 1,057, 540 → 489 / 643 → 593, 196,290 → 196,412 /
284,988 → 285,114, 16,765 → 14,922 / 21,574 → 19,750, 20.56 → 19.53 /
19.48 → 18.69, 106 → 92 / 129 → 117. The four-seat saving is the larger
because a player leaving departs a whole board, and each permanent was one
uncached walk.

**What moves in fix174, game by game** — the 200-game `--dump-events` streams
of `main` and fix174 diffed per game. `performance`: 0 of 200 at either seat
count. `stress`: 1 of 200 at two seats and 5 of 200 at four, and in **every
one the only difference is a frame's type annotation** — seven lines in six
games, `Creature` → `Creature Land` (one `Artifact Creature` →
`Artifact Creature Land`), where Ashaya, Soul of the Wild ("nontoken creatures
you control are Forest lands") left in the same batch ahead of the creature.
The fix frames the creature before the event, a land; `main` framed it after
Ashaya left. Named by name at two seats and, for the three four-seat games
whose owners had left, by replaying each alone under a turn cap (seeds 12386,
12504, 12523). No trigger and no decision moved: every watcher in those games
reads "a creature", which both frames are. So the prediction's shape held and
its example did not: the shipped pools reach item 174's appearance half
through Ashaya, not March, and reach its trigger half not at all.

**Reachability** — `--require "Humility,Blood Artist" --copies 4`, 200 games,
`main` against fix174 game by game. On `stress` **1 of 200 at two seats and 1
of 200 at four change an answer**, both item 174's board exactly: one
state-based check after a Pyroclasm (seed 12413) and after combat (seed
12502) moves Humility ahead of a Blood Artist, and `main` triggers that
Blood Artist on every death in the event where fix174 triggers it on none.
Four more four-seat games differ by the Ashaya annotation only. On
`performance` 0 of 200 at both seat counts. `Triggers placed` reads 2.0 and
4.5 on both arms: one game's three triggers are below the row's precision.

**The audited sittings** — `fuzz_games --audit` on the counts arm, 200 games,
seed 12345, **zero disagreements on every board**:

| board | dispatches answered twice | triggers agreed | `Triggers placed` |
|---|---|---|---|
| `performance`, two seats / four | 177,397 / 360,439 | 538 / 1,219 | 1.5 / 4.2 |
| `stress`, two seats / four | 209,234 / 410,372 | 331 / 965 | 1.0 / 3.7 |
| Commander scale (four seats, 100 cards, 40 life), `performance` / `stress` | 493,427 / 556,543 | 1,657 / 1,623 | 4.7 / 5.3 |
| `stress`, Humility and Blood Artist ×4, two seats / four | 248,868 / 557,494 | 567 / 1,118 | 2.0 / 4.5 |
| `performance`, the three TR-1 cards ×8, two seats / four | 263,880 / 602,841 | 13,228 / 36,662 | 47.5 / 149.6 |

Audited against unaudited, the audit arm's output outside `=== Timing ===` is
identical line for line on both pools at two seats and four (by hand), and
every timing round of the sitting above, unaudited, reproduced its audited
counter run (`deterministic: yes` on all four arms at both seat counts).

**The audit bites** — recorded, not committed; each a one-line switch in a
release build, the tree restored after. **Item 167's snapshot off**
(`departs_an_ability_list_source` answering false): the forced Humility
board on `stress` panics in game 175 (seed 12519): Humility and Parallel
Lives die in one state-based check, and the dispatcher triggers the surviving
Blood Artist twice where the reference says none. **Item 174's capture
off** (the move walking the board it finds): the same board panics in game
69 at two seats and game 158 at four, Humility moved ahead of a Blood Artist
and the dispatcher triggering on each death. **F1 as it stood** (CR 113.6
asked of the object, and the per-condition check round 1 added to
`match_def` off with it — `match_def` is shared with the reference, and the
per-condition check alone masks the per-def one on Dread, whose two
abilities have one condition each): `the_audit_agrees_over_a_zone_map_card`
panics at the damage window, naming Dread's damage trigger as the
dispatcher's alone, before the fixture's own assertion.

**What the audit costs** (decision 2: every zone, libraries included, unless
the cost said otherwise). CPU per game, serial, audited against unaudited:
7.7 → 85.0 ms at two seats (×11), 23.0 → 314.9 ms at four (×14), 39.3 → 750.3
ms at Commander scale (×19, 50 games). A threaded 200-game audited sitting is
3 s at two seats, 8 s at four and about 20 s at Commander scale, which is
what an A/B's counter runs now pay per arm and pool. Not prohibitive, so
libraries stay in reach.

**The dispatcher's rows** read 25.5 / 31.0 / 2.7 (`Windows past gate`,
`Candidate visits`, `Trigger matches`) on `performance` at two seats and
70.8 / 109.0 / 6.1 at four; with eight copies each of the three TR-1 cards at
two seats, 189.0 / 712.9 / 66.1. `plans/archive/triggers-architecture-landed.md` §11.1's throwaway
probe read 25 / 30 / 2.7 and 189 / 707 / 66.1 on the first two boards.
Windows and matches reproduce it; candidates are counted per ability list,
and counting distinct objects instead gives 30.6 and 708.9, so the per-list
definition is part of the gap and the rest is not attributed.

**Callgrind at Commander scale — the baseline.** `plans/profile/`'s scripts
(new in this PR; the board is their argument), `--games 200 --seed 12345
--pool performance --players 4 --deck-size 100 --life 40`, `main` and the
head (`45d32e7`) built and run in WSL the same hour; each arm's counters
identical native and under valgrind. **Totals: 99,927,135,440 instructions
on `main`, 95,957,039,123 on the head (−3.97%).** The whole difference is
the CR 603.10a capture: `compute_characteristics_uncached` is 4.00 G (4.01%)
on `main`, 13,414 calls, and has no row on the head, where the frame is a
memo read before the batch performs. Inclusive rows, first row per function, down to 6% of
the head:

| function | `main` (G) | head (G) | head % |
|---|---|---|---|
| `Game::run_turn` | 98.12 | 94.16 | 98.1% |
| `GameState::run_priority_round` | 83.37 | 79.39 | 82.7% |
| `GameState::check_state_based_actions` | 39.03 | 35.22 | 36.7% |
| `layers::compute::compute_characteristics` | 33.21 | 33.25 | 34.6% |
| `layers::board::compute_board_to` | 22.49 | 22.39 | 23.3% |
| `GameState::execute_batch_inner` | 26.32 | 22.32 | 23.3% |
| `replacement::pipeline::apply_replacements` | 19.80 | 19.72 | 20.5% |
| `oracle::legality::candidate_priority_actions` | 18.33 | 18.34 | 19.1% |
| `replacement::gather::gather` | 17.04 | 16.99 | 17.7% |
| `oracle::characteristics::is_creature` | 15.88 | 15.90 | 16.6% |
| `GameState::execute_actions` | 14.33 | 13.97 | 14.6% |
| `oracle::mana_helpers::available_mana_sources` | 12.47 | 12.47 | 13.0% |
| `oracle::mana_helpers::castable_spells` | 12.11 | 12.11 | 12.6% |
| `layers::board::perform` | 12.49 | 10.89 | 11.4% |
| `GameState::drain` | 10.41 | 10.42 | 10.9% |
| `GameState::resolve_top_of_stack` | 10.04 | 9.91 | 10.3% |
| `GameState::battlefield_ordered` | 9.85 | 9.85 | 10.3% |
| `GameState::change_zone` | 8.87 | 8.85 | 9.2% |
| `__rust_alloc` | 9.75 | 8.81 | 9.2% |
| `RandomState::hash_one::<&CardType>` | 8.94 | 8.56 | 8.9% |
| `GameState::run_mana_ability_window` | 8.22 | 8.22 | 8.6% |
| `GameState::cast_spell` | 8.12 | 8.09 | 8.4% |
| `__rust_dealloc` | 8.01 | 7.66 | 8.0% |
| `GameState::battlefield_ids_ordered` | 7.61 | 7.53 | 7.8% |
| `oracle::mana_helpers::find_mana_sources` | 7.32 | 7.32 | 7.6% |
| `driftsort_main::<(ObjectId, &PermanentState)>` | 7.27 | 7.27 | 7.6% |
| `GameState::perform_sba_and_triggers` | 6.75 | 6.70 | 7.0% |
| `layers::board::write_affected` | 7.38 | 6.43 | 6.7% |
| `oracle::characteristics::get_effective_abilities` | 6.37 | 6.38 | 6.6% |
| `oracle::mana_helpers::activatable_abilities` | 6.05 | 6.05 | 6.3% |
| `layers::board::row_affected` | 6.61 | 5.76 | 6.0% |

The dispatcher itself (`dispatch_inner`, which `find_trigger_matches` inlines into on
the head) is 1.72 G on `main` and 1.73 G on the head, 1.8%: §11.2's 2% at this
scale, now an instruction count. Two rows no phase has named sit in the top
third: the sort behind `battlefield_ordered` (10.3% inclusive, 7.6% of it
`driftsort` over `(ObjectId, &PermanentState)`) and SipHash over the type set
(`hash_one::<&CardType>`, 8.9%). They are a reading, not a plan.

**Determinism** holds under three `MTGSIM_HASH_SEED`s, line for line outside
`=== Timing ===`, `stress`, 60 games, seed 99, at two seats and four, audited
and unaudited.

**Review round 1, same PR** (the owner's review of #179, 2026-09-23). The
audit above was a second matcher; the review rebuilt it as the dispatcher's
own loop run over a candidate set with no shortcut in it
(`triggers-architecture.md` §4.10), fixed the one bug that matcher had found
in the shared loop (CR 603.2c: an ability matched through a survivor's two
lists triggered once per list), and tidied three things. **Prediction,
written before the sitting:** the round's head (`1a09270`) against the first
head's engine (`45d32e7`; `aef30d6` changed no code) `IDENTICAL` on every row,
audited counter runs included, since the CR 603.2c fix is unreachable on the
pools and the rest is refactoring or an audit that leaves no trace.
**Result:** `IDENTICAL` on both pools at two seats and four, 200 games, seed
12345, the audit agreeing on the same 177,397 / 209,234 / 360,439 / 410,372
dispatches; CPU per decision −0.6% and −0.7%, inside the spread;
deterministic on every arm. On `stress`, audited and unaudited are identical
line for line at both seat counts.

**What the audit costs now**, serial CPU per game audited against unaudited:
7.0 → 15.4 ms at two seats (×2.2, was ×11), 22.6 → 53.2 ms at four (×2.3,
was ×14), 38.4 → 102.9 ms at Commander scale (×2.7, was ×19, 50 games). A
threaded audited sitting is 1–6 s on every board below, where the
Commander-scale one took 23 s. Most of the difference is that an object no
row reaches and that printed no triggered ability is skipped before a frame
is computed, which is almost every card in a library or a hand.

**Zero disagreements** on the same boards as above — both pools at two seats
and four, Commander scale on both pools, Humility and Blood Artist ×4 on
`stress`, the three TR-1 cards ×8 on `performance` — with the same dispatch
and trigger counts. **It still bites**: item 167's snapshot off panics in
game 175 at two seats (and seven games at four), item 174's capture off in
game 69 at two seats and game 158 at four, the same games the first audit
named. **F1's demonstration no longer reproduces**: CR 113.6 asked per
ability is inside the loop the two answers share. Determinism holds under
three hasher seeds, audited and unaudited, at two seats and four.

**Re-recorded 2026-09-22 for the TR-1 review, theme E** (provenance ids —
`triggers-architecture.md` §3.6, as built — and main item 167's
look-back snapshot, §4.3). **No pool change**: `performance` stays at 94 and
`stress` at 171, and every row of the 2026-09-19 tables still reads. What
this block records is two arms' attribution and one cost.

**Predictions, written before any arm ran.** Provenance against `main`:
`IDENTICAL` on every row, because the mana window dedupes on the definition
and the elision's def key equals the old id key for the five pooled
triggers. Both against provenance: gameplay identical except where Humility
leaves in a batch beside a death while a Blood Artist survives; the cost
rows moving only where an ability list's source leaves while a Blood Artist
is on the battlefield; CPU inside the spread for both.

**The A/B, three arms, `fuzz_ab.py`**: `main` at #177's head (`073f348`),
provenance at `83dcc58`, both at the next commit. Both pools, two seats and
four, 200 games, seed 12345, timing 3×200 on `performance`.

| arm | vs `main`, counters | CPU/game vs `main`, two seats / four |
|---|---|---|
| provenance | **IDENTICAL** on both pools at two seats and four | −0.3% / +1.1% |
| both | **IDENTICAL** at two seats; at four, cost rows and three games' play (below) | −0.1% / +0.1% |

**The first sitting missed one prediction, and the miss was the agent's.**
Provenance read one game in 200 different on `performance` at two seats
(seed 12543): `ui/random.rs`' mana preference counted a permanent's
flexibility per `(permanent, ability)` entry, so under two Citanul
Hierophants every creature's two instances of `{T}: Add {G}` counted twice
where they had collapsed into one key, and the agent's least-flexible pick
moved. Keyed on the definition, as the window is, in provenance's own
commit; the re-run above is `IDENTICAL`, and 0 of 200 games differ replayed
one by one.

**What moves in "both", game by game** — each of the 200 games replayed
alone on both arms. At two seats 10 `performance` and 3 `stress` games
differ, each by 1–4 `Memo hits` and nothing else, the snapshot's own memo
reads, below the table's precision. At four seats 24 and 10 games differ in
the cost rows alone, and **three change an answer, all three item 167's
board**, named off each game's trace on the provenance arm: seeds 12352 and
12457 on `performance`, where one state-based check kills a creature and
makes P2 lose, P2's Humility leaves the game in the same event (CR 800.4a)
and a surviving Blood Artist no longer triggers on the death; and seed
12366 on `stress`, an Opalescence-animated Humility dying in combat beside
Parallel Lives.

**Reachability** — `--require "Humility,Blood Artist" --copies 4`, 200
games, seed 12345, both arms. On `performance` no game changes an answer at
either seat count, since the pool can remove Humility only by its
controller leaving, while 125 and 172 games take a snapshot (cost rows
only). On `stress` 2 of 200 at two seats and 6 of 200 at four change an
answer, `Triggers placed` 2.0 → 2.0 and 4.7 → 4.5. Item 167's verdict held:
reachable, wrong, rare.

**The owner's condition on the two-half `AbilityId`** (§3.6: kept if the CPU
line shows no cost of the wider key, a field on `AbilityDef` otherwise):
the provenance arm is −0.3% and +1.1% per game, inside the sitting's
spread at both seat counts, so the id keeps its two halves.

**Determinism** holds under three `MTGSIM_HASH_SEED`s, line for line outside
`=== Timing ===`: `stress`, 60 games, seed 99, at two seats and four, and on
the forced Humility and Blood Artist board at four.

**Review round 1, same PR** (the owner's review of #178). Two code changes,
each its own arm against the one before. **A candidate is one ability list**
(`42ccd0e`): a survivor's list from before is its own candidate beside its
live one, rather than rows tagged with where they came from. It reads
`IDENTICAL` to the previous head on every row, diagnostics included, on
both pools at two seats and four and on the forced Humility and Blood
Artist `stress` board at both seat counts, where snapshots are taken; CPU
+0.6% and +1.4%, inside the spread. **The snapshot reads every printed
trigger source** (`6fdca3b`), not only those whose kinds a look-back arm
reads, since that filter was a second table of `TriggerEvent::looks_back`
that TR-4's new look-back classes would have fallen out of. Gameplay is
identical everywhere, and only engine-work rows move, by one or two
`Memo hits` a game on average and one `Layer frames` on `stress` at two
seats. Determinism holds under three hasher seeds at four seats, on the
shipped `stress` pool and on the forced board.

**Re-recorded 2026-09-22 for the TR-1 review, theme C** (the matcher — F1's
CR 113.6 fix, #16's flatten, `triggers-architecture.md` §11's kind mask, #38,
and `fuzz_games --copies N`). **No pool change**, so there is no new fixture
table: `performance` stays at 94 and `stress` at 171, and every row of the
2026-09-19 tables above still reads. What this block records is a cost
reading and one row of a gate that could not be met.

**The A/B, three arms, `fuzz_ab.py` against `main` at #175's head.** Both
pools, two seats and four, 200 games, seed 12345.

| arm | vs `main`, counters |
|---|---|
| F1 + #16's flatten (`d39b9ae`) | **IDENTICAL** on both pools at two seats and four |
| plus §11's mask (shipped) | every gameplay counter identical; **six engine-work rows move, all down** |

The six are `Layer walks`, `Board walks`, `Memo hits`, `Layer frames`,
`Frames/walk` and `Dependency checks` — on `performance` at two seats
372 → 366, 251 → 245, 64,786 → 64,524, 4,861 → 4,748, 13.08 → 12.96,
31 → 30; the same shape on `stress` and at four seats.
`Triggers placed`, `Decisions`, `Priority decisions`, `Replacement gathers`,
`Restriction queries`, `Mana productions` and every game-content row are
identical everywhere. **This is the one gate row the phase could not meet and
should not have been asked to**: those six rows are `state/diagnostics.rs`'s
cost model, the mask exists to stop asking a source that cannot match, and
the two cannot both hold. The F1-only arm is what carries "no behavior
moved", and it carries it byte for byte.

**The dispatcher's own sitting** is `plans/archive/triggers-architecture-landed.md` §11.1 — a
throwaway `Instant` build, before and after, on the `--copies` boards the
2026-09-20 reading used. The headline: candidate visits per game 297 → 30 on
the shipped pool and 10,131 → 707 with eight copies each of the three, with
`matches` and `Triggers placed` unchanged on every board. Whole-game CPU on
the heavy boards −11% at both seat counts; on the shipped pool −0.4% and
−2.7%, inside the sitting's spread.

**The instrument is now in the tree.** `--copies N` reproduces the retired
`--stuff N` probe's count columns exactly (243 / 297 / 2.7 at zero copies,
1,252 / 10,131 / 66.1 at eight, two seats), so the 2026-09-20 reading and
this one are one sitting rather than two builds that no longer exist. The
`Instant` half is still a throwaway; §3 refuses to store a timer and is
right to.

**Determinism** holds under three `MTGSIM_HASH_SEED`s, line for line outside
`=== Timing ===`, `stress`, 60 games, seed 99.

**Review round 1, same PR** (the owner's review of #176: Dread for the
invented "Ichorid" fixture, the candidate types renamed and folded, the dead
tag guard removed for a registry invariant, the mask selecting sources before
ordering them, the mask API renamed, and CR 113.6k asked per condition). No
pool change and nothing a pooled card can reach, so the claim is the
strongest one there is: the round's head against the previous head
(`f88d421`) is **IDENTICAL on every row, diagnostics included**, on both
pools at two seats and four and on the eight-copy board; against `main` the
same six cost rows move as above. Determinism holds under three hasher seeds
at four seats, which is the case that iterates `trigger_sources` to select
readers.

**The Commander-scale sitting** is `triggers-architecture.md` §11.2 — the
probe widened to time the replacement gather and the restriction check. At
four seats, 100 cards and 40 life the dispatcher is 2% of CPU on the shipped
pool and 7–9% with the three forced; **the replacement gather is 14–16% on
every board and passes its gate on 90–99% of calls**, which makes it the
next lever of the three sweeps. It is not this PR's.

**Re-recorded 2026-09-19 for TR-1** (the trigger spine — `triggers-architecture.md`
§12, TR-1; `codebase-state.md` "Before Triggered abilities" items 1, 3, 7, 9,
10 and 18 closed). **Pool change**: `performance` 91 → 94 (Soul Warden, Blood
Artist, Wild Growth) and `stress` 166 → 171 (plus Verdant Force and Felidar
Sovereign), so the shipped columns are a new baseline and the engine column
is the one comparable to A4c's.

**Three arms, two seat counts.** `main` (bec4c04); **engine** — this tree
with the pools exactly as `main` has them (the five cards unregistered, the
pool array at 91), which is the arm §11's prediction was written about;
**shipped** — the tree as merged. Each at `--players 2` and `--players 4`,
both pools, `--rounds 3 --games 200`.

**The probe first, as the brief asked: is the gate really empty on the old
pools?** A fourth binary — the engine arm plus a `panic!` the moment a
dispatch passes the gate and reaches the matcher — ran 200 games on each pool
at each seat count: no panic, `Triggers placed 0.0` on all four. So on the old
pools every dispatch is the five set probes plus the per-departure frame scan
(`archive/triggers-architecture-landed.md`, TR-1 note 4), and nothing else.

| | 2 seats | 4 seats |
|---|---|---|
| engine vs `main`, every counter, both pools | **IDENTICAL** | **IDENTICAL** |
| `µs / decision`, engine vs `main` — §3.1's budget | 27.5 → 27.8, **+1.0%** | 46.8 → 47.4, **+1.5%** |
| shipped vs `main`, both pools | differ | differ |
| `Triggers placed`, shipped, `performance` / `stress` | 1.5 / 1.0 | 4.2 / 3.7 |
| `Decisions`, `main` → shipped, `performance` | 223 → 235 | 440 → 469 |
| `µs / decision`, shipped vs `main` — recorded, a pool change | +6.2% | +4.6% |
| `Wins by effect`, shipped | 1 (`performance`), 1 (`stress`) | 0, 4 |
| deterministic across rounds, three hasher seeds | yes / yes / yes | yes / yes / yes |

**The engine arm is inside the budget and the counters say why.** At
identical counters — every gameplay counter and every engine-work counter
`IDENTICAL` on all four pool-and-seat cells — the cost is the gate and the
scan, +1.0% and +1.5% CPU per decision against a run-to-run spread §3.1 puts
at ~2.4%. `Layer walks`, `Board walks` and `Memo hits` did not move, which is
the cost model's claim in §11: with no trigger source no candidate is walked.

**The shipped arm is a pool change and is not budgeted; its numbers are the
new fixture.** `Triggers placed` is the phase's own row: Soul Warden, Blood
Artist and Wild Growth between them put 1.5 abilities a game on the stack at
two seats and 4.2 at four, and Wild Growth's resolutions never reach the row —
CR 605.4a keeps them off the stack. `Wins by effect` is Felidar Sovereign
(registered, not pooled, in `stress`) and Blood Artist's drain at two seats.
`Replacement prompts` on four-seat `stress` went 3.40 → 9.55 because Blood
Artist's "target player loses 1 life" and Rest in Peace share boards; a
reading, not a regression. `main`'s one `Hit turn limit` on four-seat `stress`
is `main`'s (A4c's block reads the same game).

**Reachability** (`--require`, shipped, `performance`, 200 games):

| | 2 seats | 4 seats |
|---|---|---|
| Soul Warden — cast / resolved / games / copies per deck | 216 / 216 / 135 (68%) / 1.43 | 143 / 143 / 118 (59%) / 2.83 |
| Blood Artist | 212 / 209 / 136 (68%) / 1.45 | 151 / 151 / 124 (62%) / 2.87 |
| Wild Growth | 204 / 202 / 131 (66%) / 1.42 | 126 / 124 / 105 (52%) / 2.85 |
| `Triggers placed`, with the three forced | 4.8 | 13.5 |
| board diversity | 197 of 200 (98%) | 195 of 200 (98%) |

`Triggers placed` is the placement count and Wild Growth's stackless
resolutions are not in it; per-card trigger counts are the ledger's next
instrument, not this one's.

**§3 fixture rows, shipped, 50 games / seed 12345**

| | performance | stress |
|---|---|---|
| Wins by seat | 27 (54.0%) / 22 (44.0%) | 26 (52.0%) / 24 (48.0%) |
| Wins by effect | 1 | 0 |
| Avg turns | 30.4 | 28.7 |
| Spells cast | 23.1 | 20.8 |
| Lands played | 18.1 | 17.2 |
| Combat w/ atk | 10.6 | 8.7 |
| Creatures died | 6.9 | 4.9 |
| Damage events | 22.1 | 19.7 |
| Total damage | 62.3 | 54.4 |
| Life changes | 15.9 | 16.8 |
| **Layer walks** | **351** | **428** |
| **Board walks** | **238** | **274** |
| **Memo hits** | **62,059** | **69,977** |
| **Layer frames** | **4,632** | **4,957** |
| **Frames/walk** | **13.20** | **11.59** |
| **Dependency checks** | **14** | **9** |
| **Replacement gathers** | **1107** | **1097** |
| **Restriction queries** | **1110** | **1100** |
| Mana productions | 82 | 114 |
| Prevention allocations | 0.02 | 0.02 |
| Replacement prompts | 0.22 | 1.26 |
| Max batch depth | 4 | 5 |
| Decisions | 221 | 314 |
| Priority decisions | 83 | 124 |
| Triggers placed | 1.9 | 0.7 |

The four-seat fixture rows are in the sitting's output (`--players 4`,
shipped): `Layer walks` 813 / 1,186, `Memo hits` 195,321 / 316,833,
`Decisions` 455 / 798, `Triggers placed` 4.4 / 2.8, `Turns after a departure`
21.0 / 20.7, `Departed-owned permanents` 0.0 / 0.0.

**Re-recorded 2026-09-18 for A4c** (the trace sink — `roadmap-v2.md` row
A4c; `codebase-state.md` "Before Triggered abilities" item 5 closed). **No pool
change**: `performance` 91 and `stress` 166, as A4q left them, so every column
here is comparable to the A4q block below. The record exists because the row's
check is that **no counter moves**: the sink is an observer, and an observer
that moved one would have become a participant.

**Three arms, two seat counts.** `main` (2958c1e); **off** (4a2a803) — the
sink compiled in and not attached, which is the binary every untraced game
runs; **on** — the same binary under `--trace DIR`, every game written to its
own file. Each at `--players 2` and `--players 4`, both pools, `--rounds 3
--games 200`; `plans/fuzz_ab.py --arm-args` is what the on arm needed.

| | 2 seats | 4 seats |
|---|---|---|
| off vs `main`, every counter, both pools | **IDENTICAL** | **IDENTICAL** |
| on vs `main`, every counter, both pools | **IDENTICAL** | **IDENTICAL** |
| `µs / decision`, off vs `main` — §3.1's budget | 28.9 → 29.1, **+0.8%** | 51.4 → 51.8, **+0.7%** |
| `µs / decision`, on vs `main` — recorded, not budgeted | 28.9 → 67.0, +131.5% | 51.4 → 101.0, +96.5% |
| CPU/game median, main → off → on | 6.45 → 6.50 → 14.93 ms | 22.62 → 22.78 → 44.44 ms |
| one traced `performance` game, seed 12345 | 3,091 records, 0.65 MB | 7,533 records, 1.6 MB |
| the on arm's 200 `performance` games | 206 MB | 465 MB, 1.3–4.8 MB a game |
| deterministic across rounds, three hasher seeds | yes / yes / yes | yes / yes / yes |
| one traced game under three `MTGSIM_HASH_SEED`s | byte-identical | byte-identical |

**Off is one branch per emit point, and it reads at the spread's floor.**
+0.8% and +0.7% per decision, against a run-to-run spread §3.1 puts at
~2.4% — not distinguishable from zero, and inside the 2.5-point budget either
way. That is what "every payload built behind the branch" buys: the untraced
path renders nothing, sorts nothing and takes no lock.

**On is the price of writing, and it is not budgeted.** A traced two-seat
game writes about 3,000 records and two thirds of a megabyte, a four-seat
game 7,500 and a megabyte and a half, through a `BufWriter` behind a `Mutex`.
The `pipeline` record is the largest kind — one per CR 616.1 iteration, the
event rendered as proposed and as it left — and the `event` record's text is
`format_event`'s, which resolves every name. A sink asked for one batch, or
one kind, would cost proportionally less; nothing selects yet because nothing
has asked for less.

**Every counter `IDENTICAL` on all four arms is the row's whole claim.** The
gameplay rows say the sink decided nothing; the diagnostic rows — `Layer
walks`, `Memo hits`, `Decisions` — say it *asked* nothing, which is the finer
check: a `layer_walk` record built by re-querying the memoized entry would
have moved `Memo hits`, and this one reads the frame the walk just computed.
The four-seat `stress` `Hit turn limit: 1` is the standing one A4n, A4p and
A4q's blocks carry, identical on all three arms.

**The §3 fixture rows, as shipped**: the `main` arm reproduced A4q's two
tables digit for digit at both seat counts, and the off and on arms
reproduced `main`'s. The tables are A4q's, below, and are not repeated.

**Re-recorded 2026-09-18 for A4q** (identical clauses that read no earlier
instance are checked once — `roadmap-v2.md` row A4q; A4i's review, theme I.2's
third rider, split out of A4n). **No pool change**: `performance` 91 and
`stress` 166, the cards A4i left, so every column here is comparable to the A4n
and A4p blocks below. The record exists because a counter moves — one counter,
the one the fold is about.

**Two arms, two seat counts.** `main` (bf7bfb0, post-#166) and `new` (dbc57dd),
each at `--players 2` and `--players 4`, both pools, `--rounds 3 --games 200`.

| | new vs main |
|---|---|
| every **gameplay** counter, both pools, two seats and four | **IDENTICAL** |
| `Memo hits`, `performance`, two seats / four seats | 58,274 → **58,004**, −0.46% / 183,117 → **181,724**, −0.76% |
| `Memo hits`, `stress`, two seats / four seats | 70,914 → **70,806**, −0.15% / 257,253 → **256,736**, −0.20% |
| `Layer walks`, every pool and seat count | **unchanged** — `performance` 343 and 791, `stress` 428 and 1,081 |
| `µs / decision`, `performance`, two seats / four seats | 27.2 → 26.9, −1.3% / 47.0 → 47.2, +0.3% |
| CPU/game median, two seats / four seats | 6.07 → 5.99 ms / 20.70 → 20.77 ms |
| deterministic across rounds, three hasher seeds | yes / yes |

**`IDENTICAL` on everything the game does, `Memo hits` down, was the whole
prediction and it held on all four arms.** A castability answer the fold does
not change cannot change a game, and none did: same wins, same turns, same
spells cast, same decisions, and the four-seat `stress` `Hit turn limit: 1`
that A4n's and A4p's blocks also carry. What went away is the asking.

**`Layer walks` did not move, and the row's "may move with it" was the right
worry about the wrong shape.** The concern was that a scan the fold skips is a
frame the memo never gets filled with, so some later question would walk where
it used to hit. It cannot happen for *this* fold: the clauses it collapses are
identical, so the surviving clause walks the same candidates the skipped ones
would have and fills the memo with exactly them — only the repeat hits behind
it go away. A fold across clauses with *different* filters is the one that
would trade a hit for a walk, and this is not that fold.

**Attributed to one card, forced.** With `--require "Seeds of Strength"` in
every deck — 1.44 copies, cast 188, resolved 186, in 124 of 200 games (62%),
those four numbers identical on both arms — the same `performance` gap at two
seats is **58,504 → 57,675, −1.42%**. Three times the unforced −0.46%, which
is what a per-card effect does when the card goes from a share of the draws to
a guaranteed copy in every deck.

**And it is one card in the registry, not just one in the pool.** A probe over
`default_registry` — every card built, every `AbilityDef::instances` and
`CardData::spell_instances` walked for a clause equal to an earlier one in the
reusable range — names **Seeds of Strength alone**, out of 166. The other two
registered cards with several instances do not fold and should not: Incremental
Growth's three clauses each exclude the ones before them, and Plague Spores'
two name a creature and a land. So `stress`'s narrower gap is dilution — one
card competing for 36 deck slots against 166 names rather than 91 — and not a
second shape behaving differently. Nothing is owed in `codebase-state.md` for
that reason.

**The §3 fixture rows, as shipped** (50 games / seed 12345, both pools). The
`main` arm reproduced A4p's two tables digit for digit, which is the check that
the baseline is the baseline; the tables below are those tables with `Memo hits`
moved and nothing else. At two seats 56,661 → 56,556 on `performance` (−0.19%)
and 63,025 → 62,943 on `stress` (−0.13%); at four, 178,408 → 176,892 (−0.85%)
and 269,509 → 269,118 (−0.15%).

| | performance | stress |
|---|---|---|
| Wins by seat | 16 (32.0%) / 34 (68.0%) | 27 (54.0%) / 23 (46.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 28.3 | 28.1 |
| Spells cast | 22.1 | 19.2 |
| Lands played | 16.8 | 17.0 |
| Combat w/ atk | 9.8 | 7.3 |
| Creatures died | 6.5 | 4.3 |
| Damage events | 22.3 | 15.8 |
| Total damage | 59.9 | 44.1 |
| Life changes | 14.5 | 11.7 |
| **Layer walks** | **339** | **414** |
| **Board walks** | **228** | **243** |
| **Memo hits** | **56,556** | **62,943** |
| **Layer frames** | **4,162** | **4,382** |
| **Frames/walk** | **12.29** | **10.58** |
| **Dependency checks** | **21** | **26** |
| **Replacement gathers** | **1029** | **1037** |
| **Restriction queries** | **1031** | **1039** |
| Mana productions | 82 | 104 |
| Prevention allocations | 0.02 | 0.04 |
| Replacement prompts | 0.14 | 0.56 |
| Max batch depth | 4 | 5 |
| Decisions | 225 | 279 |
| Priority decisions | 84 | 112 |

**And the four-player table:**

| | performance | stress |
|---|---|---|
| Wins by seat | 24 (48.0%) / 14 (28.0%) / 10 (20.0%) / 2 (4.0%) | 16 (32.0%) / 17 (34.0%) / 13 (26.0%) / 4 (8.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 58.6 | 65.5 |
| Spells cast | 43.3 | 43.4 |
| Lands played | 35.3 | 37.7 |
| Combat w/ atk | 24.6 | 24.0 |
| Creatures died | 14.3 | 11.5 |
| Damage events | 53.7 | 53.4 |
| Total damage | 149.0 | 158.5 |
| Life changes | 38.9 | 42.5 |
| Turns after a departure | 19.3 | 18.7 |
| Departed-owned permanents | 0.0 | 0.0 |
| **Layer walks** | **768** | **1,160** |
| **Board walks** | **496** | **640** |
| **Memo hits** | **176,892** | **269,118** |
| **Layer frames** | **14,706** | **20,463** |
| **Frames/walk** | **19.14** | **17.64** |
| **Dependency checks** | **96** | **131** |
| **Replacement gathers** | **2184** | **2625** |
| **Restriction queries** | **2189** | **2630** |
| Mana productions | 158 | 249 |
| Prevention allocations | 0.00 | 0.04 |
| Replacement prompts | 1.54 | 2.50 |
| Max batch depth | 5 | 5 |
| Decisions | 446 | 709 |
| Priority decisions | 166 | 281 |

**Re-recorded 2026-09-18 for A4n** (the instance list is computed once, in
`CardDataBuilder::build`, and stored — `roadmap-v2.md` row A4n; A4i's review,
themes H and I.2). **No pool change**: `performance` 91 and `stress` 166, the
cards A4i left, so every column here is comparable to the A4p block below —
and **both arms reproduce A4p's fixture tables to the digit**, two seats and
four, both pools, which is why no table is repeated here. The record exists
because the number the finding was measured in moved, and the timing did not.

**Two arms, two seat counts, three sittings each.** `main` (879f114, the merge
base, post-#165) and `new` (9f6eb55), each at `--players 2` and `--players 4`,
both pools, `--rounds 3 --games 200`.

| | new vs main |
|---|---|
| every counter, both pools, **two** seats | **IDENTICAL** |
| every counter, both pools, **four** seats | **IDENTICAL** |
| `µs / decision`, `performance`, two seats, three sittings | 30.0 → 30.3 (+0.9%), 29.3 → 28.6 (−2.3%), 28.4 → 27.9 (−1.7%) |
| `µs / decision`, `performance`, four seats, three sittings | 49.3 → 49.5 (+0.5%), 49.6 → 49.3 (−0.6%), 50.4 → 48.4 (−4.0%) |
| CPU/game median, first sitting, two seats / four seats | 6.69 → 6.75 ms / 21.69 → 21.79 ms |
| deterministic across rounds, three hasher seeds | yes / yes |

**`IDENTICAL` was the prediction and it held everywhere.** The stored list is
the walk's own answer — `cards::registry`'s new test compares the two for every
registered card — so no game could play differently, and none did: every
counter on every arm, and the four-seat `Hit turn limit: 1` on `stress` that
A4p's block also carried.

**The lower CPU reading the row predicted is not readable, and the row said
it would not be.** The median of three sittings is −1.7% per decision at two
seats and −0.6% at four, inside a spread the script itself puts at ~2–6%; the
sign is the predicted one in four sittings of six and the size is the noise
floor's. That is what "a cost-model finding, not a timing one" meant: ~366
allocations against a ~6,700 µs game sit below what an interleaved sitting can
resolve. A timing table cannot show this change, so the instrument that found
it is the one that records it.

**The instrument, re-read on both arms.** A counter on the walk itself —
`effect_instances` on `main`, `Effect::instances` on `new` — 50 games at seed
12345, `--threads 1`, printed per game beside `Decisions`:

| derivations of the instance list, per game | performance | stress |
|---|---|---|
| `main`, on the cast / activate / resolve paths | 365.7 | 512.7 |
| `new`, on those paths | **0** | **0** |
| `new`, inside `CardDataBuilder::build` | 659.7 | 1031.6 |

The `main` reading reproduces A4i's review to the decimal (366, against 339
layer walks and 225 decisions on the same board). The zero is structural rather
than measured: the walk has two callers left, the builder and the registry test,
and the play-path readers take `&[EffectRecipient]` off the def or the card.

**The third row is the harness, not the engine, and it is outside the timer.**
`fuzz_games::random_deck` calls `registry.create(name)` — a fresh `build()` —
for every slot of every deck and again for every registered name in each of
its two name filters, so a two-seat `performance` game constructs roughly 480
cards, each build now walking each def's effect once. `run_one_game` starts its
clock after the decks exist, so none of it reaches `CPU/game`; and the walk
allocates nothing for a def that declares no instance, which is most of them.
It is recorded because a reader of the probe would otherwise see the count go
*up*, and because a harness that builds one registry per process — the GUI, the
AI harness — pays it once.

**Re-recorded 2026-09-18 for A4p** (a seat that has left the game is not a
target — `codebase-state.md` item 160, struck; `roadmap-v2.md` row A4p).
**No pool change**: `performance` 91 and `stress` 166, the cards A4i left, so
every column here is comparable to the A4o block below. The record exists
because the fix changes what CR 601.2c enumerates for the `Player` and `Any`
filters from the first elimination of a game on — and above two seats, that is
every game.

**Four arms — two trees, two seat counts.** `main` (c0b52ca, post-#163) and
`fix` (b544a30), each at `--players 2` and `--players 4`, both pools,
`--rounds 3 --games 200`.

| | fix vs main |
|---|---|
| every counter, both pools, **two** seats | **IDENTICAL** |
| every counter, both pools, **four** seats | **differ** — attributed below |
| `µs / decision`, `performance`, two seats | 29.2 → 29.7, **+1.5%** |
| `µs / decision`, `performance`, four seats | 51.4 → 52.2, **+1.5%** |
| CPU/game median, two seats / four seats | 6.52 → 6.62 ms / 22.73 → 22.97 ms |
| deterministic across rounds, three hasher seeds | yes / yes |

**The two-seat `IDENTICAL` is the rule, not luck.** CR 104.2a ends a two-player
game the moment a player leaves, so `in_game` is false for a seat only in a
window the game does not survive: at two seats the filter has nothing to
remove. Both arms also reproduced the A4o block's recorded two-seat fixture
table to the digit, which is the check that the baseline is the baseline.
Neither µs/decision reading is a cost — both sit inside the sitting's own ~2–6%
spread, and the two seat counts moved by the same +1.5% while their CPU/game
medians moved by +1.5% and +1.1%.

**Attributed game by game rather than assumed.** Both arms dumped 200 games per
pool at four seats (`--dump-events --threads 1`), diffed per game; then a probe
build of the `fix` tree replayed all 200 games one at a time by their per-game
seeds (`game_seed = master + game_num`). The probe carries a `println!` at each
of the **four** sites whose answer this fix can change (the enumeration's offer
list, the two count arms, and `validate_any_target`), printing only when the two
answers differ and returning the fixed one either way. The probe's own
200-game dump is byte-identical to the `fix` arm's on both pools, which is what
makes it a probe of that arm rather than a fifth tree.

| | diverging games | games where an answer changed | changed answers |
|---|---|---|---|
| four seats, `performance` | 65 of 200 | 100 | 189 |
| four seats, `stress` | 68 of 200 | 113 | 343 |

**Every diverging game is a game where an answer changed**, on both pools, with
no diverging game left over. The converse does not hold and should not: a
shorter candidate list the agent would have passed on anyway leaves the stream
where it was, which is why 189 changed answers produce 65 forks. All 400 games
have a departure — a four-player game ends when three seats are gone — so the
population the fix can reach is every game, and it reaches half of them.

**Only the enumeration ever changed an answer, and that is a finding about the
pool rather than about the fix.** Every registered card with a
`Player` or `Any` instance declares `TargetCount::Exactly(1)`, so both count
arms are asked `n = 1` and answer `true` while any seat remains: the count
half of the fix is correct and unreachable at once, and what would reach it is
a card with two instances of "target player" and two seats left. The
`validate_any_target` half never fired either, because on the `fix` arm the
enumeration withholds the seat and CR 608.2b's re-check never meets a departed
one. The whole measured difference is the offer list.

**The defect was live in the measured games, and this is what it cost.** A
second probe, this one on the `main` tree — a `println!` at the `DamageDealt`
performer when the target player is not in the game, dump byte-identical to
`main`'s — names every one of them: **11 Lightning Bolts resolved against a
player who had left the game**, 10 over 10 games on `performance` and one on
`stress`, for 3, 6 and 12 damage (the pool's damage doublers are why the
numbers are not all 3). The `fix` arm manufactures **zero** on both pools,
which is the same claim `tests/phase_a4p_integration_test.rs` makes on one
board. The sibling half cost nothing observable: "target player" was offered
and then refused by `validate_player_target`, so the agent lost a priority
action to a rewind and no effect landed.

**The §3 fixture rows, as shipped** (50 games / seed 12345, both pools). The
two-seat table is unchanged from A4o's, digit for digit:

| | performance | stress |
|---|---|---|
| Wins by seat | 16 (32.0%) / 34 (68.0%) | 27 (54.0%) / 23 (46.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 28.3 | 28.1 |
| Spells cast | 22.1 | 19.2 |
| Lands played | 16.8 | 17.0 |
| Combat w/ atk | 9.8 | 7.3 |
| Creatures died | 6.5 | 4.3 |
| Damage events | 22.3 | 15.8 |
| Total damage | 59.9 | 44.1 |
| Life changes | 14.5 | 11.7 |
| **Layer walks** | **339** | **414** |
| **Board walks** | **228** | **243** |
| **Memo hits** | **56,661** | **63,025** |
| **Layer frames** | **4,162** | **4,382** |
| **Frames/walk** | **12.29** | **10.58** |
| **Dependency checks** | **21** | **26** |
| **Replacement gathers** | **1029** | **1037** |
| **Restriction queries** | **1031** | **1039** |
| Mana productions | 82 | 104 |
| Prevention allocations | 0.02 | 0.04 |
| Replacement prompts | 0.14 | 0.56 |
| Max batch depth | 4 | 5 |
| Decisions | 225 | 279 |
| Priority decisions | 84 | 112 |

**And the four-player table** (50 games / seed 12345), which is the one that
moves:

| | performance | stress |
|---|---|---|
| Wins by seat | 24 (48.0%) / 14 (28.0%) / 10 (20.0%) / 2 (4.0%) | 16 (32.0%) / 17 (34.0%) / 13 (26.0%) / 4 (8.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 58.6 | 65.5 |
| Spells cast | 43.3 | 43.4 |
| Lands played | 35.3 | 37.7 |
| Combat w/ atk | 24.6 | 24.0 |
| Creatures died | 14.3 | 11.5 |
| Damage events | 53.7 | 53.4 |
| Total damage | 149.0 | 158.5 |
| Life changes | 38.9 | 42.5 |
| Turns after a departure | 19.3 | 18.7 |
| Departed-owned permanents | 0.0 | 0.0 |
| **Layer walks** | **768** | **1,160** |
| **Board walks** | **496** | **640** |
| **Memo hits** | **178,408** | **269,509** |
| **Layer frames** | **14,706** | **20,463** |
| **Frames/walk** | **19.14** | **17.64** |
| **Dependency checks** | **96** | **131** |
| **Replacement gathers** | **2184** | **2625** |
| **Restriction queries** | **2189** | **2630** |
| Mana productions | 158 | 249 |
| Prevention allocations | 0.00 | 0.04 |
| Replacement prompts | 1.54 | 2.50 |
| Max batch depth | 5 | 5 |
| Decisions | 446 | 709 |
| Priority decisions | 166 | 281 |

Errors, panics and `Uncast resolved` are 0 on every arm and every run. The one
turn-limit hit is four-seat `stress` **game 159 (seed 12503)**, the long game
A4o's block already identified — both arms reach the cap on it, and the fix
does not touch what makes it long.

**Re-recorded 2026-09-18 for A4o** ("counter target spell" may not name an
activated ability — `codebase-state.md` item 159, struck; `roadmap-v2.md` row
A4o). **No pool change**: `performance` 91 and `stress` 166, the cards A4i left,
so every column here is comparable to the block below. The record exists anyway
because the fix moves the random agent's stream — it changes what
`castable_spells` offers and what CR 601.2c enumerates whenever an activated
ability is on the stack, and both halves of that are in the pool.

**Four arms — two trees, two seat counts.** `main` (8e5a8d8, post-#162) and
`fix` (2613f77), each at `--players 2` and `--players 4`, both pools,
`--rounds 3 --games 200`.

| | fix vs main |
|---|---|
| every counter, both pools, **two** seats | **differ** — predicted, and attributed below |
| every counter, both pools, **four** seats | **differ** — same |
| `µs / decision`, `performance`, two seats | 28.5 → 28.7, **+0.5%** |
| `µs / decision`, `performance`, four seats | 51.5 → 49.3, **−4.2%** |
| CPU/game median, two seats / four seats | 6.36 → 6.39 ms / 22.81 → 21.80 ms |
| deterministic across rounds, three hasher seeds | yes / yes |

**`differ` is the finding, not a failure**, and it is the one case §3.1's
`IDENTICAL` prediction does not apply to: the fix removes a *candidate action*
from a priority window, so the agent's `random_range(0..n)` draws against a
shorter list and every game that reaches such a window forks. Both µs/decision
readings sit inside the sitting's own ~2–6% spread and neither is a cost; the
four-seat −4.2% is spread, not a speedup.

**Attributed game by game rather than assumed.** Both arms dumped 200 games per
pool per seat count (`--dump-events --threads 1`), diffed per game; then a probe
build of the `fix` tree — a `println!` at each of the two changed answers, the
count arm and the enumeration arm, returning the fixed value either way so the
probe plays the fix arm's line — replayed all 200 games one at a time by their
per-game seeds.

| | diverging games | games where a `Spell` answer changed | phantom cards `main` made |
|---|---|---|---|
| two seats, `performance` | 11 of 200 | 22 | 10, over 9 games |
| two seats, `stress` | 10 of 200 | 20 | 6, over 6 games |
| four seats, `performance` | 14 of 200 | 58 | 3, over 3 games |
| four seats, `stress` | 21 of 200 | 53 | 7, over 7 games |

**Every diverging game is a game where the filter's answer changed**, in all
four arms, with no diverging game left over. The converse does not hold and
should not: a shorter option list the agent would have passed on anyway leaves
the stream where it was, which is why 22 changed answers produce 11 forks.
**Both** changed answers had to be probed to get the containment — the count
arm alone leaves four-seat `stress` game 124 unexplained, because with a real
spell on the stack beside the ability the count is ≥ 1 either way and only the
announcement's candidate list shrinks.

**The defect was live in the measured games, and this is what it cost.** In
`main`, 26 stack objects across the four arms were countered without ever having
been cast — an activated ability's ephemeral object moved to a graveyard by
`Primitive::CounterSpell`, landing there as a second copy of its source's card
while the source stood on the battlefield. Chainbreaker, Bonesplitter, Merfolk
Thaumaturgist, Samite Healer, Mind Stone, Words of Worship, Deep Water,
Circle of Protection: Red, Aggravated Assault. The `fix` arm manufactures **zero**
in all four arms, which is the same claim `tests/phase_a4o_integration_test.rs`
makes on one board.

**The §3 fixture rows, as shipped** (50 games / seed 12345, both pools):

| | performance | stress |
|---|---|---|
| Wins by seat | 16 (32.0%) / 34 (68.0%) | 27 (54.0%) / 23 (46.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 28.3 | 28.1 |
| Spells cast | 22.1 | 19.2 |
| Lands played | 16.8 | 17.0 |
| Combat w/ atk | 9.8 | 7.3 |
| Creatures died | 6.5 | 4.3 |
| Damage events | 22.3 | 15.8 |
| Total damage | 59.9 | 44.1 |
| Life changes | 14.5 | 11.7 |
| **Layer walks** | **339** | **414** |
| **Board walks** | **228** | **243** |
| **Memo hits** | **56,661** | **63,025** |
| **Layer frames** | **4,162** | **4,382** |
| **Frames/walk** | **12.29** | **10.58** |
| **Dependency checks** | **21** | **26** |
| **Replacement gathers** | **1029** | **1037** |
| **Restriction queries** | **1031** | **1039** |
| Mana productions | 82 | 104 |
| Prevention allocations | 0.02 | 0.04 |
| Replacement prompts | 0.14 | 0.56 |
| Max batch depth | 4 | 5 |
| Decisions | 225 | 279 |
| Priority decisions | 84 | 112 |

**And the four-player table** (50 games / seed 12345):

| | performance | stress |
|---|---|---|
| Wins by seat | 23 (46.0%) / 16 (32.0%) / 9 (18.0%) / 2 (4.0%) | 14 (28.0%) / 18 (36.0%) / 12 (24.0%) / 6 (12.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 59.6 | 65.1 |
| Spells cast | 43.7 | 43.4 |
| Lands played | 35.5 | 37.7 |
| Combat w/ atk | 25.2 | 23.8 |
| Creatures died | 14.4 | 11.6 |
| Damage events | 55.0 | 54.3 |
| Total damage | 154.2 | 159.5 |
| Life changes | 40.0 | 42.8 |
| Turns after a departure | 20.2 | 18.4 |
| Departed-owned permanents | 0.0 | 0.0 |
| **Layer walks** | **780** | **1,152** |
| **Board walks** | **505** | **632** |
| **Memo hits** | **183,848** | **266,714** |
| **Layer frames** | **15,168** | **20,383** |
| **Frames/walk** | **19.45** | **17.69** |
| **Dependency checks** | **115** | **132** |
| **Replacement gathers** | **2227** | **2601** |
| **Restriction queries** | **2231** | **2606** |
| Mana productions | 160 | 247 |
| Prevention allocations | 0.00 | 0.02 |
| Replacement prompts | 1.52 | 2.52 |
| Max batch depth | 5 | 5 |
| Decisions | 456 | 694 |
| Priority decisions | 169 | 273 |

Errors, panics and turn-limit hits are 0 on every arm and every run but one:
four-seat `stress` **game 159 (seed 12503)**, which both arms hit at the cap and
which is the long game RF's block already identified — 246 turns at
`--max-turns 600`, not a loop.

**Re-recorded 2026-09-17 for A4i** (CR 601.2c's instances of "target" —
`backlog.md` §2.20, graduated; `codebase-state.md` items 152–156).
**Pool change**: `performance` 90 → **91** (Seeds of Strength) and `stress`
161 → **166**, so the `card` column below is a new baseline and is compared to
nothing. The `rule` column is not: it is the engine change with no card
registered, at 90 and 161, which is what makes an engine reading possible
across a pool change at all (§3.1).

**Three arms.** `main` (aafb79a); **rule** (72617d5 + ee67476) — the instance
model and the six migrated effects, no card registered, both pools the size
`main` has them; **card** (3ce6186) — the five cards, Seeds of Strength pooled.

| | rule vs main |
|---|---|
| every counter, `performance`, 200 games | **IDENTICAL** |
| every counter, `stress`, 200 games | **differ** — and that is the finding below |
| `µs / decision`, three sittings | 30.3 (+2.4%), 29.7 (+0.6%), 30.3 (+0.4%) |
| CPU/game median, first sitting | 6.96 → 7.13 ms |
| deterministic across rounds, three hasher seeds | yes / yes |

`IDENTICAL` on `performance` was the prediction and it held: no card in the
pool announced a second instance, so the loop is entered with n = 1 everywhere
and n = 1 is the straight line it replaced. The median over three sittings is
**+0.6% µs/decision**, inside §3.1's 2.5-point budget, against a run-to-run
spread §3.1 itself puts at ~2.4% — which is what the first sitting's +2.4% is.

**What the A/B found, and it is not a cost.** `stress` differs on wins, turns,
spells and decisions with the *same 161-card pool on both arms*, so a
registered-but-unpooled card was playing differently. It is **Skullcrack**:
three atoms, the first two `EffectRecipient::Controller`, and the pre-A4i rule
took a `Sequence`'s first atom's recipient as the whole spell's — so the cast
announced no target and its three damage went nowhere. Registered since RE-3
and never caught, because RE-3's tests stage a `ResolutionContext` with the
target written in by hand. `codebase-state.md` item 152; shown to fail against
`main` before the fix, and the regression casts from hand.

**And a cost the first sitting found, fixed before the second.**
`every_instance_has_a_choice` fed each instance's legal choices forward so the
next clause could exclude them, for every spell rather than only the "another
target" family — enumerating every candidate where `has_legal_choices` would
have stopped at the first. The arms played identically game for game and
**memo hits moved 63,427 → 65,649, +3.5% per game**: no game reached a
different board, the engine just asked more questions to get to the same one.
That is the shape §3.1's `IDENTICAL` prediction exists to catch, and it is why
a difference is a finding rather than a tolerance.

The `card` arm's re-record, `performance`, 200 games at seed 12345, pool 91:
CPU/game median **6.25 ms**, **28.0 µs/decision**, 343 layer walks, 57,816
memo hits, 223 decisions, 28.7 average turns. Reachability, `--require`:
Seeds of Strength **cast 190, resolved 188, in 124 of 200 games (62%)**, and
the two that did not resolve are CR 608.2b. `stress`, 166 cards: 0 errors,
0 panics, 0 turn-limit hits.

**The review's round, 2026-09-17** (themes A, B, C, F of A4i's review; the
handoff was evicted with A4n and `codebase-state.md`'s A4i section is the index). **No pool change** — `performance` 91 and
`stress` 166, as the block above left them, so these columns are comparable to
it. Two arms: **preC** (c731e55, A4i as reviewed) and **postC** (3ea4cb5, the
flat `ChosenTargets`, the one-pass `surviving_targets`, and the bounded
castability enumeration). Theme A's renames sit between them and are
behaviour-free.

| | postC vs preC |
|---|---|
| every counter, `performance`, 200 games | **IDENTICAL** |
| every gameplay counter, `stress`, 200 games | **IDENTICAL** |
| `Memo hits`, `stress` | **71,580 → 71,469, −0.16%** |
| `µs / decision`, `performance` | 29.3 → 29.0, **−1.1%** |
| CPU/game median, `performance` | 6.54 → 6.47 ms |
| deterministic across rounds, three hasher seeds | yes / yes |

**The only counter that moved is the one the change was about, and it moved
down.** Same games, same turns, same decisions, fewer memoized layer queries:
the castability check's feed-forward used to enumerate every legal candidate and
keep the first `n`, and now stops at `n`. It runs only for a clause that a later
clause excludes — the "another target" family — which today is Incremental
Growth alone, registered and unpooled, hence `performance` `IDENTICAL` and
`stress` down a little.

**Attributed rather than assumed.** With `--require "Incremental Growth"`
putting the card in every deck, the same gap is **71,184 → 70,593, −0.83%** —
five times wider, which is what a per-card effect does when the card goes from
a third of games to all of them.

It is the mirror image of the +3.5% the first sitting found: that was the
feed-forward running where nothing read it, this is the same loop no longer
reading more than it needs.

**Re-recorded 2026-09-16 for A4h** (the retry re-ask's stale list —
`codebase-state.md` item 139, closed, and item 150 beside it; item 41's fork
test). **No pool change**: `performance` 90 and `stress` 161, as A4g left
them, so every column below is comparable to A4g's. Recorded because the
stream moves in every game after its first rejected action.

**Four arms, and the third is the one the budget is read on.** `main`
(9c3c8e6); **inert** (43ae182) — `#[derive(Clone)]` on the random provider and
`Game::resume_turn_at_priority`, no engine change; **cost** — a throwaway
build of the inert arm that does A4h's extra work on every re-ask and throws
the answer away, so it plays `main`'s games while paying A4h's bill; **new**
(HEAD) — both fixes and the test.

| | 2 seats | 4 seats |
|---|---|---|
| inert vs `main`, every counter, both pools | **IDENTICAL** | **IDENTICAL** |
| cost vs `main`, every gameplay counter, both pools | **IDENTICAL**; the layer diagnostics move, because the probe calls the engine (`Layer walks` 352 → 364 at 50 games) | **IDENTICAL**, same exception |
| new vs `main`, both pools | differ, by construction | differ, by construction |
| **`µs / decision`, cost vs inert — the overhead** | **+2.8%**, **+0.7%** | **+3.9%**, **+2.8%**, **+2.1%** |
| `µs / decision`, new vs `main` | 28.7 → 30.3, **+5.6%** | 48.9 → 51.2, **+4.7%** |
| `ms / 1,000 walks`, cost | −1.3% vs `main`, −2.7% vs inert | −0.7% vs `main`, −0.5% / −1.2% vs inert |
| CPU/game median, main → inert → cost → new | 6.78 → 6.75 → 6.93 → 7.13 ms | 22.31 → 22.02 → 22.89 → 23.42 ms |
| `Decisions` a game, `performance` | 236 → 235 | 456 → 457 |
| `Priority decisions` a game, `performance` | 94 → **89** | 182 → **172** |
| deterministic across rounds, three hasher seeds | yes / yes / yes / yes | yes / yes / yes / yes |

**The overhead is one extra enumeration per re-ask, and the cost arm is what
isolates it.** §3.1's budget is 2.5 points of CPU per decision *at identical
counters*, and a stream-moving PR has none — so an arm that does A4h's work
without A4h's effect is the only honest read. Five sittings, three rounds or
five: **+0.7% and +2.8% at two seats, +2.1%, +2.8% and +3.9% at four**. That
is the budget's line, over it as often as under, against a run-to-run spread
§3.1 itself puts at ~2.4% — so this block says why rather than claiming the
gate, and the reviewer decides.

**Why it is worth paying.** What it buys is item 40's invariant at the
priority boundary: the prompt is a function of `GameState`, so a clone taken
at one can be resumed, which is the property the AI track is built on and the
one `tests/priority_fork_test.rs` now asserts every run. Where it goes is the
re-ask path only, which exists because the candidate list is an
overapproximation by contract
(`dp-middleware-and-candidate-enumeration.md` §2). What removes it is Phase
10's exact action space — item 140's third option — which retires the re-asks
and this cost together.

`ms / 1,000 walks` moves the *other* way in all five (−0.5% to −2.7%): the
cost is more layer walks, not slower ones, because
`candidate_priority_actions` reads every permanent's effective abilities. A
calibration the cost arm gave for free — an earlier build enumerating on
*every* iteration rather than only on a re-ask read **+21.3%**, which is what
one whole extra `candidate_priority_actions` per priority window costs. A4h
pays about a tenth of that. And ordering inside item 150's check is worth
1.5 points on its own: with `has_any_legal_choice` ahead of the cost check
the shipped arm read +7.2% at two seats, and +5.6% behind it.

**The rest of the shipped arm's delta is a different game, not overhead.**
At two seats on `performance` the new arm casts 23.0 spells a game against
22.3, plays 18.3 lands against 17.9 and runs 30.8 turns against 30.4 — a
busier board, walked more (`Layer frames` 4,496 → 4,726). It is also a
*better-behaved* one: `Priority decisions` — the prompts offering more than
`Pass` — fall 94 → 89 at two seats and 182 → 172 at four, which is item 150's
check taking the equip abilities no creature could receive off the list.

**No callgrind row.** The stream moved, so an instruction count would be a
new baseline rather than a comparison; §12's reading stays A4g's.

**Which games diverge, and why the event dump cannot attribute them.** 40
games, two seats, `performance`, `--dump-events` both arms, split per game:
**36 of 40 differ** — 35 of them already with item 139's fix alone. The first
difference is never *at* a rejection in the dump, and it cannot be: a cast
that `castable_spells` offered and 601.2g could not pay taps nothing and
emits no event, so the re-ask the fix changed is invisible and the divergence
first surfaces at the next decision that happens to differ. The instrument
that *can* see it is the fork test, which compares the offered lists at the
prompt — all 119 of its pre-fix failures name a list the branch could not
rebuild, none a silent divergence after one.

**One fresh turn-limit hit, and it is a long game.** Four seats, `stress`:
`Hit turn limit` 1 → 2. `main`'s is game 159 (seed 12503); the new one is game
111 (seed 12455), and at `--max-turns 600` it finishes — P1 wins in 242
turns, against 246 for the pre-existing one. Neither is a loop.

**The §3 fixture rows (50 games, two seats), new arm.**

| | performance | stress |
|---|---|---|
| Wins by seat | 24 (48.0%) / 26 (52.0%) | 21 (42.0%) / 29 (58.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 27.6 | 32.2 |
| Spells cast | 21.9 | 22.4 |
| Lands played | 17.1 | 18.1 |
| Combat w/ atk | 10.0 | 10.9 |
| Creatures died | 6.1 | 4.8 |
| Damage events | 20.6 | 25.3 |
| Total damage | 61.1 | 59.1 |
| Life changes | 14.4 | 19.9 |
| **Layer walks** | **349** | **490** |
| **Board walks** | **229** | **331** |
| **Memo hits** | **54,467** | **133,051** |
| **Layer frames** | **4,133** | **8,338** |
| **Frames/walk** | **11.83** | **17.01** |
| **Dependency checks** | **10** | **4** |
| **Replacement gathers** | **1010** | **1417** |
| **Restriction queries** | **1012** | **1419** |
| Mana productions | 82 | 142 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.30 | 1.28 |
| Max batch depth | 5 | 5 |
| Decisions | 221 | 415 |
| Priority decisions | 82 | 176 |

**Re-recorded 2026-09-16 for A4g** (process-stable ids —
`codebase-state.md` item 144, closed; `layers-architecture.md` §12, the
second 2026-09-16 re-read). **No pool change**: `performance` 90 and `stress`
161, as RF left them, so every column below is comparable to RF's. Recorded
because a counter moved, and the block says which, where, and why.

**Three arms, one per commit.** `main` (a41fcc2); **swap** (a8931ea) — the
type swap alone, `ObjectId` from the state's counter and `AbilityId` derived
from the card, every id-keyed map still on `RandomState`; **hash** (87bee60)
— `types::ids::IdHash` on all 27 id-keyed declarations, seeded per process,
with `fuzz_ab.py` giving each timing round its own seed from this PR on.

| | 2 seats | 4 seats |
|---|---|---|
| hash vs swap, every counter, both pools | **IDENTICAL** | **IDENTICAL** |
| swap vs main, `performance` | **IDENTICAL** at 200 games and in the 50-game §3 run | differ: **5 games of 200** (10, 34, 116, 123, 179); nine rows move by a digit — `Memo hits` 179,038 → 179,113, `Layer frames` 15,314 → 15,316, `Dependency checks` 117 → 118, gathers 2227 → 2228, restriction queries 2231 → 2232, and four gameplay averages by 0.1 |
| swap vs main, `stress` | differ: **1 game of 200** (36); `Memo hits` 80,380 → 80,330, `Layer frames` 5,772 → 5,769, `Frames/walk` 12.50 → 12.49 | differ: **2 games of 200** (36, 179); `Memo hits` 273,206 → 273,265, `Layer frames` 21,435 → 21,437, `Dependency checks` 171 → 170, gathers 2597 → 2598, restriction queries 2602 → 2604, total damage 149.4 → 149.5 |
| `µs / decision`, main → swap → hash | 43.9 → 41.1 → **29.0** (−6.6% / **−34.0%**) | 76.9 → 68.9 → **48.2** (−10.4% / **−37.3%**) |
| CPU/game median, main → swap → hash | 10.37 → 9.69 → 6.84 ms | 35.07 → 31.44 → 22.00 ms |
| CPU/game p99 median | 36.34 → 33.97 → 22.98 ms | 87.22 → 81.27 → 57.36 ms |
| deterministic across rounds, three hasher seeds | yes / yes / yes | yes / yes / yes |

**The moved games are one board, and it is not an order leak.** The hasher
arm reads identical to the swap arm on every counter at every seat count on
both pools, with a different `MTGSIM_HASH_SEED` per timing round — so no
sweep leaks iteration order, which was the difference the two-arm design was
built to catch. What moves is the swap itself, and it is the decision item
144 made: a printed `AbilityId` is derived from the card name and the def's
ordinal, so two copies of one card share their ids where two runs of the
factory used to mint two sets. On every one of the six diverging games the
acting player controls **two Citanul Hierophants** at the divergence ("creatures
you control have '{T}: Add {G}'"): each creature carries two grants of one
ability under one id, `enumerate_activatable_mana_abilities` dedupes by
`(ObjectId, AbilityId)` and offers one candidate where `main` offered two, and
the random agent's uniform pick over a shorter list lands on a different
option — a different color off an Everywhere, or a Forest for an Everywhere.
Attributed, not guessed: a probe build that appended a per-build nonce to the
card name (restoring per-copy uniqueness and nothing else) read `main` to the
digit on both boards. CR 113.10b calls the two grants two instances of one
ability and `LoseAbility` already removes both (phase LF's test), so the
shorter list is the reading the ids now carry; activating either instance
taps the same creature for the same mana. `codebase-state.md` item 149 holds
what it leaves open (per-instance counting, CR 603.7h) — a note for the
triggers doc, nothing owed here.

**The §3 fixture rows (50 games, two seats).** `performance` is byte-identical
to RF's run. `stress` moves because game 36 is inside the first fifty:
`Layer walks` 487 → 486, `Memo hits` 91,715 → 91,515, `Layer frames`
6,542 → 6,529, `Frames/walk` 13.44 → 13.43, `Dependency checks` 11 → 10,
gathers 1237 → 1236, restriction queries 1239 → 1238, mana productions
134 → 133, `Decisions` 386 → 385, priority decisions 165 → 164, total damage
49.7 → 49.6; every other row as RF recorded it.

**Where the milliseconds went, and the ratchet.** The swap alone is the
16-byte key becoming 8 bytes under the same SipHash: −6.6% per decision at two
seats, −10.4% at four. The hasher is the rest: −34.0% and −37.3%, the largest
per-decision drop the record holds after A4f's, on a board whose decisions
per game are unchanged to the digit on `performance` at two seats. Both arms
are inside §3.1's 2.5 points by a wide margin, in the right direction. The
instruction reading that travels is §12's.

**Re-recorded 2026-09-16 for RF** (the gather's zone leg —
`replacement-architecture.md` §9, Phase RF; §3.3's source 2). `PERFORMANCE_POOL`
+1 — Darksteel Colossus, 89 → 90 — and the stress pool +2 (159 → 161: Nexus of
Fate and the pooled one), so **both tables are a re-record and neither column
is comparable to A4e's**.

**Three arms, and the middle one is the engine's reading.** `main` (1fe9a14),
the leg with both cards registered and unpooled, and the pool entry on top —
**as measured at the review commit (ca88adf)**, which added the printed-def
precheck; the landing's own sitting is kept below it, because the difference
between the two is the review's finding.

| | 2 seats | 4 seats |
|---|---|---|
| engine vs `main`, `performance`, every counter | **IDENTICAL** | **one row**: `Memo hits` 189,560 → 189,566, every other row identical — attributed below |
| engine vs `main`, `stress` | differ, by construction (registration moves the decks) | differ, by construction |
| pooled vs `main`, both pools | differ, by construction | differ, by construction |
| `µs / decision`, engine vs `main` | 68.7 → 66.7, **−2.9%** | 121.1 → 119.2, **−1.6%** |
| `µs / decision`, pooled vs `main` | 68.7 → 68.6, −0.1% | 121.1 → 114.9, −5.1% |
| `Layer walks`, `performance`, main → engine → pooled | 367 → 367 → 363 | 809 → 809 → 787 |
| `Frames/walk`, `performance` | 12.61 → 12.61 → 12.38 | 20.29 → 20.29 → 19.46 |
| `Replacement gathers`, `performance` | 1081 → 1081 → 1097 | 2270 → 2270 → 2227 |

**The engine half is inside §3.1's 2.5 points at both seat counts.** A board
that plays no zone-functioning card has an empty candidate map, and the leg
costs it one `is_empty` per gather. **The pooled half now costs nothing the
walk row can see**: the pooled arm walks *fewer* frames than `main` because
its games are different games, not because a Colossus is cheaper than
nothing. The cost scales with the number of such cards in play, not with the
size of the libraries, which is what a candidate map buys over a zone walk.

**The six memo hits are attributed, not guessed.** A fourth arm — the review
commit with one change reverted, `puts_a_replacement_ability` matching only a
bare `Effect::Replacement` body as the two old bools did — is byte-identical
to `main` at four seats on every line outside `=== Timing ===`, and the engine
arm differs from it on that one line alone. So the six are the wrapper peel:
a **copied** Laboratory Maniac ("if you would draw a card while your library
has no cards in it", a `Conditional` body, pooled beside Cytoshape) now
lights the gate its wrapper had hidden it from, and the battlefield sweep
walks that board's permanents — six memo hits, no new frame — in the few
games where the copy exists. That was a silent gap: the copied ability was
never gathered (`cost-architecture.md` §8 item 1 named the shape for the cost
gate). No draw from an empty library met it in 200 games, so no other row
moved.

**At landing (2026-09-16, before the review), the same three arms read**:
engine vs `main` IDENTICAL at both seat counts, +0.6% / −1.2% per decision;
pooled `Layer walks` 367 → **521** at two seats and 809 → **1,365** at four,
`Frames/walk` 12.61 → 8.93 and 20.29 → 11.65, per decision +3.9% / −0.3%. One
non-member frame per gather per Colossus in a hand or a library, on every
event — the shape decision 1 predicted and the review declined to accept;
decision 7 (the printed-def precheck) is what took the rows back to `main`'s.

**Reachability** (`--require "Darksteel Colossus,Nexus of Fate"` on the pooled
binary, `--pool stress` because Nexus is unpooled, 200 games, seed 12345,
one copy of each forced into every deck):

| | 2 seats | 4 seats |
|---|---|---|
| Darksteel Colossus — cast / resolved / games with a cast / copies per deck | 45 / 45 / 38 (19%) / 1.25 | 68 / 68 / 60 (30%) / 2.46 |
| Nexus of Fate — cast / resolved / games with a cast / copies per deck | 138 / 137 / 89 (44%) / 1.28 | 127 / 127 / 88 (44%) / 2.51 |

One of the two-seat Nexuses was countered, which is the stack-side
replacement reached in a random game; every resolved Nexus is CR 608.2n's
move replaced. Errors, panics and turn-limit hits are 0 on every arm and
every run but the one four-seat `stress` game A4e already recorded at the
cap.

**The §3 fixture rows, as shipped** (50 games / seed 12345, both pools):

| | performance | stress |
|---|---|---|
| Wins by seat | 20 (40.0%) / 30 (60.0%) | 27 (54.0%) / 23 (46.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 29.3 | 30.8 |
| Spells cast | 22.2 | 22.5 |
| Lands played | 17.7 | 18.0 |
| Combat w/ atk | 10.0 | 9.0 |
| Creatures died | 6.1 | 4.7 |
| Damage events | 21.6 | 19.8 |
| Total damage | 67.6 | 49.7 |
| Life changes | 13.4 | 15.9 |
| **Layer walks** | **352** | **487** |
| **Board walks** | **237** | **316** |
| **Memo hits** | **58,513** | **91,715** |
| **Layer frames** | **4,203** | **6,542** |
| **Frames/walk** | **11.94** | **13.44** |
| **Dependency checks** | **6** | **11** |
| **Replacement gathers** | **1063** | **1237** |
| **Restriction queries** | **1066** | **1239** |
| Mana productions | 83 | 134 |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.34 | 1.16 |
| Max batch depth | 5 | 5 |
| Decisions | 233 | 386 |
| Priority decisions | 91 | 165 |

**And the four-player table** (50 games / seed 12345):

| | performance | stress |
|---|---|---|
| Wins by seat | 22 (44.0%) / 15 (30.0%) / 11 (22.0%) / 2 (4.0%) | 18 (36.0%) / 20 (40.0%) / 9 (18.0%) / 3 (6.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 57.4 | 66.6 |
| Spells cast | 42.4 | 47.3 |
| Lands played | 34.5 | 38.6 |
| Combat w/ atk | 23.9 | 25.5 |
| Creatures died | 13.8 | 11.9 |
| Damage events | 51.2 | 58.3 |
| Total damage | 148.5 | 149.7 |
| Life changes | 37.4 | 42.0 |
| Turns after a departure | 18.6 | 21.2 |
| Departed-owned permanents | 0.0 | 0.0 |
| **Layer walks** | **773** | **1,230** |
| **Board walks** | **496** | **705** |
| **Memo hits** | **169,819** | **292,195** |
| **Layer frames** | **14,505** | **23,859** |
| **Frames/walk** | **18.77** | **19.39** |
| **Dependency checks** | **144** | **96** |
| **Replacement gathers** | **2150** | **2775** |
| **Restriction queries** | **2155** | **2780** |
| Mana productions | 151 | 279 |
| Prevention allocations | 0.00 | 0.06 |
| Replacement prompts | 1.22 | 3.40 |
| Max batch depth | 5 | 5 |
| Decisions | 437 | 821 |
| Priority decisions | 175 | 341 |

**Re-recorded 2026-09-16 for A4e** (item 138's two decision counters and item
145's forced-prompt guard, PR #155). **The pool did not change** — 89 and 159,
the same cards — and this is a re-record anyway, which is the unusual part and
the reason it is here: the guard stops the engine asking a question with one
legal answer, a skipped prompt is a skipped RNG draw for
`RandomDecisionProvider::allocate`, and every seed-deterministic row moves
because the games that follow are different games.

**Three arms, and the middle one is the proof.** `main` (be65deb), the
counters-only commit, and the guard on top:

| | 2 seats | 4 seats |
|---|---|---|
| counters vs `main`, both pools, every row | **IDENTICAL** | **IDENTICAL** |
| guard vs `main`, both pools | differ, by construction | differ, by construction |
| `Decisions`, `performance` | ? → 266 → 236 | ? → 483 → 464 |
| `Priority decisions`, `performance` | ? → 103 → 96 | ? → 188 → 188 |
| `Layer walks`, `performance` | 394 → 394 → 367 | 793 → 793 → 809 |
| `Avg turns`, `performance` | 32.1 → 32.1 → 30.0 | 61.0 → 61.0 → 60.9 |

The walk row moves *up* at four seats and down at two, which is what a moved
stream looks like: nothing here measures a cost change, and the guard's own
saving is 30 provider round trips a game — about 15 µs in process, and out of
process the difference between shipping 2,544 prompts and 2,514.

**One four-seat `stress` game reaches the 200-turn cap**, where none did on
`main`. At `--max-turns 600` that run's longest game is 234 turns and the cap
is never reached, so it is a long game rather than a hang — RE-9 recorded the
same shape for its pooled arm.

**The six-board decision reading** this record's instrument exists for is
`codebase-state.md` item 138's table, not repeated here; the headline is
**8,790 decisions per core-second** on the 60-card `performance` board at four
seats and **6,420** at Commander scale (`--deck-size 100 --life 40 --players
4`, new flags in this PR).

**The §3 fixture rows, as shipped** (50 games / seed 12345, both pools):

| | performance | stress |
|---|---|---|
| Wins by seat | 29 (58.0%) / 21 (42.0%) | 24 (48.0%) / 25 (50.0%) |
| Wins by effect | 0 | 1 |
| Avg turns | 29.9 | 30.5 |
| Spells cast | 23.4 | 23.3 |
| Lands played | 18.1 | 17.7 |
| Combat w/ atk | 10.5 | 10.1 |
| Creatures died | 6.9 | 5.2 |
| Damage events | 21.7 | 23.2 |
| Total damage | 60.7 | 54.0 |
| Life changes | 14.3 | 15.6 |
| **Layer walks** | **367** | **451** |
| **Board walks** | **248** | **289** |
| **Memo hits** | **59,089** | **79,362** |
| **Layer frames** | **4,448** | **5,658** |
| **Frames/walk** | **12.12** | **12.55** |
| **Dependency checks** | **21** | **25** |
| **Replacement gathers** | **1071** | **1187** |
| **Restriction queries** | **1073** | **1190** |
| Mana productions | 80 | 120 |
| Prevention allocations | 0.00 | 0.08 |
| Replacement prompts | 0.12 | 1.18 |
| Max batch depth | 5 | 5 |
| Decisions | 238 | 333 |
| Priority decisions | 96 | 138 |

**And the four-player table** (50 games / seed 12345), which RE-7 established
is diffed against its own predecessor and never against a two-player arm:

| | performance | stress |
|---|---|---|
| Wins by seat | 17 (34.0%) / 22 (44.0%) / 8 (16.0%) / 3 (6.0%) | 18 (36.0%) / 22 (44.0%) / 8 (16.0%) / 2 (4.0%) |
| Avg turns | 59.9 | 67.7 |
| Spells cast | 45.2 | 48.0 |
| Lands played | 36.1 | 38.9 |
| Combat w/ atk | 25.5 | 26.0 |
| Creatures died | 14.9 | 13.5 |
| Damage events | 54.4 | 59.9 |
| Total damage | 159.5 | 151.5 |
| Life changes | 37.1 | 41.9 |
| Turns after a departure | 22.2 | 19.9 |
| Departed-owned permanents | 0.0 | 0.0 |
| **Layer walks** | **814** | **1,275** |
| **Board walks** | **529** | **702** |
| **Memo hits** | **188,573** | **287,180** |
| **Layer frames** | **16,046** | **23,833** |
| **Frames/walk** | **19.71** | **18.70** |
| **Dependency checks** | **116** | **122** |
| **Replacement gathers** | **2273** | **2763** |
| **Restriction queries** | **2278** | **2770** |
| Mana productions | 156 | 262 |
| Prevention allocations | 0.00 | 0.08 |
| Replacement prompts | 2.52 | 3.62 |
| Max batch depth | 5 | 6 |
| Decisions | 467 | 793 |
| Priority decisions | 186 | 331 |

**Re-recorded 2026-09-15 for RE-9** (CR 106.6a's mana production event and
CR 106.12's "tapped for mana"; `replacement-architecture.md` §9, the last of
RE's ten PRs). `PERFORMANCE_POOL` +1 — Mana Reflection, 88 → 89 — and the
stress pool +5 (154 → 159: Nyxbloom Ancient, Deep Water, Pale Moon, Doubling
Cube and the pooled one), so **both tables are a re-record and neither column
is an engine reading.** The A/B sitting ran at 157; Pale Moon and Doubling
Cube were registered at the PR's review, unpooled, so the `performance`
columns below are the sitting's to the byte and the `stress` columns were
re-recorded at 159 afterwards.

**The review's two probe arms, and the number the phase was actually
worried about.** The sitting's engine arm measures a proposal with nothing
watching it; a third arm held the game fixed and made a mana replacement
*apply* on every tap — one `Indefinite` no-op `Multiplier(1)` row per player
from a source in exile — and a fourth gated `gather` for `ProduceMana` the
way §8's event-kind bitmask would. Against the engine arm at `--rounds 7`:

| | 2 seats | 4 seats |
|---|---|---|
| a mana replacement applying on every tap, CPU/game | 13.95 → 14.32 ms (**+2.7%**) | 47.57 → 48.61 ms (**+2.2%**) |
| the event-kind gate for `ProduceMana`, CPU/game | 13.95 → 13.97 (+0.1%) | 47.57 → 47.29 (−0.6%) |
| Replacement gathers, applying arm | 1063 → 1144 | 2,163 → 2,312 |
| every gameplay and layer row | identical | identical |

The applying arm's rounds sit clear of the engine arm's; the gated arm's
straddle them. So a board with a mana doubler pays about 2.5 points for the
pipeline's work per tap, and the gate returns nothing for this event kind —
the +1.2% a proposal costs is the chokepoint's fixed per-event work, not the
sweep (`codebase-state.md` item 136 names the lever that would touch it). The
engine reading is the third arm, this branch with the three cards
unregistered, whose counters are `main`'s on every gameplay and layer row at
both seat counts by construction; what it adds is one row and one movement:
`Mana productions`, **new**, and `Replacement gathers` up by that many.

**The row this PR exists to read, and it read as predicted.** Every mana
production is a proposal now, so every land tap is a gather — RE-1's shape,
one proposal per unit that also gathers — and the question the section asked
in advance was whether the hottest path in the engine could carry it without
§8's event-kind gate. `Mana productions` is the denominator that question is
read against, added to the table here and to `fuzz_ab.py` in this sitting
(the `main` column reads `?` for it once, by construction):

| | 2 seats | 4 seats |
|---|---|---|
| CPU/game median (engine arm) | 13.82 → 13.98 ms (**+1.2%**) | 44.51 → 44.83 ms (**+0.7%**) |
| ms / 1,000 walks | 38.18 → 38.62 (+1.2%) | 57.21 → 57.62 (+0.7%) |
| CPU/turn p50 | 0.410 → 0.410 | 0.690 → 0.700 |
| Replacement gathers | 983 → 1063 | 2,012 → 2,163 |
| Mana productions | ? → 81 | ? → 151 |
| Memo hits | 59,133 → 59,397 (+0.4%) | 175,453 → 176,255 (+0.5%) |
| Layer walks / frames / frames-per-walk | 362 / 4,538 / 12.54, identical | 778 / 15,246 / 19.59, identical |

Rounds straddle at both seat counts (two seats: `main` 13.65–14.00, engine
13.79–14.03), and the number is under the 2.5-point gate §11 item 54 named,
so **the gate was not built**. The pooled arm is the bigger board a six-drop
that doubles mana makes — two seats: turns 29.6 → 32.1, spells 22.8 → 24.3,
walks 362 → 394, `Frames/walk` 12.54 → 13.96, CPU/game **+20.1%** with the walk
flat per *frame* (3.04 → 3.02 ms per thousand) — and at four seats +4.0%, a
four-player game being the bigger board already. `--require`: Mana Reflection
cast 119 / resolved 118 in **82 of 200 games (41%)**, 1.46 copies/deck, 100%
board diversity. One four-player `stress` game on the pooled arm ran to the
200-turn cap; at `--max-turns 600` it ends at 208 with nothing else moved, and
`main`'s longest four-player `stress` game is 194.

**The §3 fixture rows, as shipped** (50 games / seed 12345, both pools, the
`pooled` arm):

| | performance | stress |
|---|---|---|
| Wins by seat | 25 (50.0%) / 25 (50.0%) | 23 (46.0%) / 27 (54.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 33.0 | 31.8 |
| Spells cast | 25.6 | 23.9 |
| Lands played | 19.3 | 18.4 |
| Combat w/ atk | 11.5 | 10.6 |
| Creatures died | 8.2 | 6.2 |
| Damage events | 24.2 | 24.1 |
| Total damage | 67.3 | 57.7 |
| Life changes | 15.4 | 16.9 |
| **Layer walks** | **401** | **491** |
| **Board walks** | **279** | **303** |
| **Memo hits** | **73,622** | **82,252** |
| **Layer frames** | **5,856** | **6,009** |
| **Frames/walk** | **14.61** | **12.25** |
| **Dependency checks** | **46** | **9** |
| **Replacement gathers** | **1221** | **1243** |
| **Restriction queries** | **1223** | **1245** |
| Mana productions | 90 | 123 |
| Prevention allocations | 0.00 | 0.06 |
| Replacement prompts | 0.38 | 2.74 |
| Max batch depth | 5 | 5 |

The `main` arm's same rows, for the pool these replace: performance
358 / 242 / 54,349 / 4,201 / 11.74 / 11 / 927 / 930; stress
476 / 282 / 74,632 / 5,567 / 11.70 / 21 / 1026 / 1028. The engine arm's
`Mana productions` at 50 games: 80 and 115.

**The four-player table** (50 games / seed 12345, `--players 4`, both pools,
the `pooled` arm):

| | performance | stress |
|---|---|---|
| Wins by seat | 23 (46.0%) / 19 (38.0%) / 7 (14.0%) / 1 (2.0%) | 11 (22.0%) / 19 (38.0%) / 14 (28.0%) / 6 (12.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 60.9 | 64.5 |
| Spells cast | 44.4 | 47.4 |
| Lands played | 36.1 | 37.9 |
| Combat w/ atk | 25.2 | 25.3 |
| Creatures died | 14.9 | 11.4 |
| Damage events | 53.7 | 61.0 |
| Total damage | 153.9 | 149.9 |
| Life changes | 39.2 | 43.6 |
| Turns after a departure | 21.6 | 21.8 |
| Departed-owned permanents | 0.0 | 0.0 |
| **Layer walks** | **801** | **1,156** |
| **Board walks** | **531** | **677** |
| **Memo hits** | **186,728** | **269,381** |
| **Layer frames** | **15,778** | **22,920** |
| **Frames/walk** | **19.71** | **19.84** |
| **Dependency checks** | **156** | **143** |
| **Replacement gathers** | **2270** | **2677** |
| **Restriction queries** | **2274** | **2682** |
| Mana productions | 155 | 260 |
| Prevention allocations | 0.00 | 0.06 |
| Replacement prompts | 2.54 | 2.98 |
| Max batch depth | 4 | 6 |

The `main` arm's same rows at four seats: performance
788 / 515 / 178,289 / 15,083 / 19.15 / 147 / 2059 / 2064; stress
1,216 / 644 / 256,962 / 19,940 / 16.40 / 111 / 2354 / 2359.

Every arm `deterministic: yes` at both seat counts on both pools — seven
timing rounds each identical to the threaded counters run outside
`=== Timing ===`; zero errors and zero panics everywhere; zero turn limits at
two seats and the one four-seat tail above.

**Re-recorded 2026-09-14 for LK** (CR 113.6, which abilities function in which
zone; `layers-architecture.md` §13d). `PERFORMANCE_POOL` +1 — Wonder, 87 → 88
— and the stress pool +1 (152 → 153, the pooled one; `exiled_ancestor` is a
fixture registered nowhere), so **both tables are a re-record and neither
column is an engine reading.** Wonder resolves in **45% of games** at 20 games
/ seed 12345, and dies like any other creature, so the board carries a
graveyard source for the rest of the game once it does.

**The headline number of this sitting is not in the tables, and the tables are
why.** Registering a card changes the decks, so the two-arm counters differ and
a timing delta cannot be attributed — games got 3.6% shorter here and CPU/game
went *down* 3.8%, which says nothing about the engine. The sitting therefore
built a **third arm with Wonder unregistered**, whose counters are
byte-identical to `main` by construction (`replacement-architecture.md` §11
item 80's technique). That arm read **+16.5%**, which is how
`layers-architecture.md` §13d decision 2's field move was caught: moving
CR 613.7's timestamp off `PermanentState` onto `GameObject` put it one
`HashMap` hop away from `battlefield_ordered` and `battlefield_ids_ordered`,
which run ~5,700 times a game over ~16 permanents (`codebase-state.md` item
77). Post-fix the same arm reads **−2.5%**, counters still identical on both
pools.

**Build the unregistered arm first.** The pool-moving arm cannot tell a 16%
regression from a shorter game, and in this sitting it very nearly did not: the
two-arm read was +5.2%, which is inside the documented spread and would have
shipped.

| | 2 seats | 4 seats |
|---|---|---|
| CPU/game median | 14.73 → 14.17 ms (−3.8%) | 54.23 → 49.33 ms (−9.0%) |
| ms / 1,000 walks | 39.49 → 39.14 (−0.9%) | 63.65 → 63.41 (−0.4%) |
| Layer walks | 373 → 362 | 852 → 778 |
| Layer frames | 4,646 → 4,538 | 16,847 → 15,246 |
| Frames/walk | 12.46 → 12.54 (+0.6%) | 19.78 → 19.59 (−1.0%) |
| Memo hits | 61,908 → 59,133 | 193,334 → 175,453 |

**Frames/walk is the row LJ's block said to watch, and it says the prediction
held.** LJ moved it +1.1% at two seats and +4.1% at four, and the ratio was the
shape of its cost: it scaled with how much of the *named zone* exists. LK puts
a **source** off the battlefield instead, so its cost is per *row* — one
`compute_non_member` walk and cache insert per layer per zone-functioning row —
and should not scale with seat count at all. It does not: +0.6% at two seats
and −1.0% at four, with the four-seat number moving the other way. Every other
row here is the pool, not the engine.

**The §3 fixture rows, as shipped** (50 games / seed 12345, both pools, the
`new` arm):

| | performance | stress |
|---|---|---|
| Wins by seat | 24 (48.0%) / 26 (52.0%) | 30 (60.0%) / 20 (40.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 28.3 | 30.9 |
| Spells cast | 21.8 | 21.5 |
| Lands played | 17.0 | 17.9 |
| Combat w/ atk | 9.5 | 9.9 |
| Creatures died | 6.3 | 4.8 |
| Damage events | 20.4 | 20.7 |
| Total damage | 56.6 | 58.3 |
| Life changes | 13.5 | 15.4 |
| Turns after a departure | ? | ? |
| Departed-owned permanents | ? | ? |
| **Layer walks** | **358** | **441** |
| **Board walks** | **242** | **286** |
| **Memo hits** | **54,349** | **77,676** |
| **Layer frames** | **4,201** | **5,599** |
| **Frames/walk** | **11.74** | **12.70** |
| **Dependency checks** | **11** | **17** |
| **Replacement gathers** | **927** | **1063** |
| **Restriction queries** | **930** | **1066** |
| Prevention allocations | 0.02 | 0.06 |
| Replacement prompts | 0.00 | 0.98 |
| Max batch depth | 5 | 5 |

The `main` arm's same rows, for the pool these replace: performance
376 / 247 / 59,404 / 4,687 / 12.47 / 37 / 999 / 1002; stress
512 / 307 / 89,245 / 6,335 / 12.38 / 27 / 1167 / 1171.

Determinism: three shell `fuzz_games` runs at seed 777, 40 games, identical
line for line but the timing lines (`CLAUDE.md`).

**Re-recorded 2026-09-14 for LJ** (the zone-reaching `ObjectSet`;
`layers-architecture.md` §13c). `PERFORMANCE_POOL` +1 — Yixlid Jailer, 86 → 87
— and the stress pool +2 (150 → 152: Scarwood Treefolk and the pooled one), so
**both tables are a re-record and neither column is an engine reading.**

**This is the first real reading of item 9's `reachable_zones` argument**, which
was that the facility costs nothing until a zone-reaching card is played. Half
of that is structural and needs no measurement: with the mask at `BATTLEFIELD`
the seed's zone loop does not run and `membership` answers as before, so an
ordinary board pays exactly zero (`tests/phase_lj_integration_test.rs` asserts
it). The half worth measuring is what a board that *does* play one pays, and
the pool is what makes that a measured game rather than a fixture — the Jailer
resolves in **130 of 200 games (65%)** at seed 12345.

| | 2 seats | 4 seats |
|---|---|---|
| CPU/game median | 14.84 → 14.94 ms (**+0.7%**) | 55.01 → 56.21 ms (**+2.2%**) |
| ms / 1,000 walks | 39.79 → 40.05 (+0.7%) | 67.25 → 65.97 (**−1.9%**) |
| Layer walks | 373 → 373 | 818 → 852 (+4.2%) |
| Layer frames | 4,596 → 4,646 (+1.1%) | 15,545 → 16,847 (+8.4%) |
| Frames/walk | 12.33 → 12.46 (+1.1%) | 19.01 → 19.78 (+4.1%) |
| Memo hits | 61,262 → 61,908 | 191,269 → 193,334 |

**Read the two middle rows together, because they say different things.** At
four seats the CPU/game delta is +2.2% — the bottom of the documented ~2–6%
spread — while **ms per 1,000 walks went down 1.9%**. The walk did not get
slower. There are more of them (+4.2%) and each frames more objects (+4.1%),
which is precisely the zone members being seeded: from the turn the Jailer
resolves, every card in every graveyard is a member of every pass, and
graveyards only grow. That is the cost the facility has, it is confined to the
one zone the card names, and it is what the mask exists to keep confined — the
unguarded version is every library too, which at four seats is ~400 members a
pass instead of ~40.

**Frames/walk is the row to watch in the next phase that widens a `ZoneSet`.**
It moved 4.1% for a card reaching graveyards at four seats and 1.1% at two,
and the ratio between those two numbers is the shape of the cost: it scales
with how much of the named zone exists, not with how many rows name it.

**The §3 fixture rows, as shipped** (50 games / seed 12345, both pools, the
`new` arm):

| | performance | stress |
|---|---|---|
| Wins by seat | 23 (46.0%) / 27 (54.0%) | 28 (56.0%) / 21 (42.0%) |
| Wins by effect | 0 | 1 |
| Avg turns | 29.6 | 33.0 |
| Spells cast | 23.7 | 24.6 |
| Lands played | 17.7 | 18.9 |
| Combat w/ atk | 10.9 | 11.1 |
| Creatures died | 7.3 | 7.0 |
| Damage events | 23.1 | 26.1 |
| Total damage | 63.4 | 69.5 |
| Life changes | 15.7 | 16.5 |
| Turns after a departure | ? | ? |
| Departed-owned permanents | ? | ? |
| **Layer walks** | **376** | **512** |
| **Board walks** | **247** | **307** |
| **Memo hits** | **59,404** | **89,245** |
| **Layer frames** | **4,687** | **6,335** |
| **Frames/walk** | **12.47** | **12.38** |
| **Dependency checks** | **37** | **27** |
| **Replacement gathers** | **999** | **1167** |
| **Restriction queries** | **1002** | **1171** |
| Prevention allocations | 0.00 | 0.00 |
| Replacement prompts | 0.26 | 0.84 |
| Max batch depth | 4 | 5 |

The `main` arm's same rows, for the pool these replace: performance
369 / 240 / 61,692 / 4,622 / 12.53 / 19 / 1003 / 1005; stress
447 / 281 / 75,034 / 5,331 / 11.94 / 20 / 1076 / 1079.

Both arms `deterministic: yes`; zero errors and zero panics on both pools at
both seat counts. Counters differ from `main` by construction — the pool moved,
so the decks moved — which is why no counter row above is an engine reading.

**Re-recorded 2026-09-14 for RE-8** (CR 701.9's discard and CR 701.22's scry;
`replacement-architecture.md` §9). `PERFORMANCE_POOL` +2 — Mind Rot and Opt,
84 → 86 — and the stress pool +5 (145 → 150: Hymn to Tourach, Nephalia
Academy, Eligeth, Crossroads Augur, and the two pooled ones), so **both tables
are a re-record and neither column is an engine reading**.

**The engine's reading took a fifth arm, and it is the one worth keeping.**
`main`; **engine**, this branch with the five cards unregistered (84 / 145);
**registered**, the old pool (84 / 150); **pooled**, as shipped (86 / 150); and
**engine-oldcleanup**, the engine arm with CR 514.1's one-card-at-a-time
cleanup loop restored. **That fifth arm is `IDENTICAL` to `main` outside
`=== Timing ===` on both pools at two seats and at four** — so two new
producers, `ReplacementDef::by`'s third clause in `applies_to`, a `GameAction`
variant with its three exhaustive arms and a `TemplateAmount` on a template
cost a board with nothing watching them **nothing at all**, which is what §9
predicted of the middle arm. Everything the engine arm *does* move is the
cleanup reshape: the rule is one turn-based action over "enough cards" and the
engine asked one card at a time, so the fix spends the random agent's RNG
differently from that turn on. Counted game by game, **23 of 200 games on
`performance` and 29 of 200 on `stress`** reach a cleanup discard of two or
more; the aggregates move by tenths (avg turns 31.4 → 31.3, gathers
1060 → 1052, walks 384 → 383, prompts 1.14 → 1.16).

**The pooled column is a re-record and a *smaller* board, which is the
direction to read it in.** Two nonland cards in a 36-slot deck dilute what was
there: `Replacement prompts` 1.14 → **0.57** per game on `performance` at two
seats is Hardened Scales meeting a second Scales less often, not a prompt that
stopped being asked, and `Replacement gathers` 1060 → 1018 and avg turns
31.4 → 30.4 say the same thing. At four seats, prompts 2.42 → 1.95 and gathers
2150 → 2135. On `stress` all five cards are in every deck and the board moves
much further: gathers 2345 → 2213 at four seats, prompts 5.64 → 6.79.

**CPU flat or down on every arm, both seat counts.** Two seats, medians of
three interleaved rounds: `main` 16.65 ms, engine 16.26 (−2.3%), registered
16.40 (−1.5%), pooled 15.16 (−8.9%); `CPU/turn p50` 0.430 → 0.440 / 0.440 /
0.430. Four seats, medians of two: 55.07 ms → +0.7% (engine-oldcleanup), +0.8%
(engine), −2.0% (registered), −2.0% (pooled); `CPU/turn p50` 0.775 → 0.785 /
0.770 / 0.770 / 0.805. The pooled −8.9% is the shorter game and not a faster
walk — `ms / 1,000 queries` is −1.6%. **Reachability**, `--require`, 200 games
— `performance`: Mind Rot cast 173, resolved 172, in **129 of 200 games
(64%)**, copies/deck 1.43; Opt cast 210, resolved 209, in **139 of 200 (70%)**,
1.52 — unchanged by the counter fix below, `performance` holding none of the
three cards that replace a resolution's last move. `stress`: Hymn to Tourach cast 149, resolved
**146** (re-read at the review: the first pass counted `cause == Resolved`,
and seventeen Hymns had resolved under a Leyline of the Void, which replaces
CR 608.2m's graveyard move — §11 item 91), in **102 of 200 (51%)**, 1.28;
Nephalia Academy cast 221, resolved 221, in **149 of 200 (74%)**, 1.31;
**Eligeth, Crossroads Augur** cast 121, resolved 121, in **99 of 200 (50%)**,
1.23 — the first `--require` row this project has for a card whose name
contains a comma, which the now-repeatable flag is what bought. Zero errors,
zero panics and **zero turn limits** on every arm, both pools, both seat
counts; the longest `stress` game at two seats is `main`'s own 155 turns, which
the engine arm reproduces and the registered decks reshuffle away (78).
`deterministic: yes` on every arm; three shell runs at one seed, `--threads 1`,
both pools and both seat counts, `IDENTICAL` outside `=== Timing ===`.

| | performance (86 cards) | stress (150 cards) |
|---|---|---|
| P0 / P1 | 24 (48.0%) / 26 (52.0%) | 20 (40.0%) / 30 (60.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 29.5 | 31.0 |
| Spells cast | 23.1 | 22.9 |
| Lands played | 18.0 | 18.3 |
| Combat w/ atk | 10.6 | 10.3 |
| Creatures died | 6.6 | 5.1 |
| Damage events | 22.3 | 22.4 |
| Total damage | 64.0 | 56.0 |
| Life changes | 15.9 | 15.4 |
| **Layer walks** | **369** | **447** |
| **Board walks** | **240** | **281** |
| **Memo hits** | **61,692** | **75,034** |
| **Layer frames** | **4,622** | **5,331** |
| **Frames/walk** | **12.53** | **11.94** |
| **Dependency checks** | **19** | **20** |
| **Replacement gathers** | **1003** | **1076** |
| **Restriction queries** | **1005** | **1079** |
| Prevention allocations | 0.00 | 0.02 |
| Replacement prompts | 0.22 | 2.94 |
| Max batch depth | 4 | 5 |

**The four-player table, re-recorded** — the pool moved, so this one moves with
it. `engine-oldcleanup` is `IDENTICAL` to `main` here too, on both pools, so
the attribution holds at both seat counts; `engine` and `registered` produce
identical counters on `performance`, as a registration that does not touch that
pool should. `Replacement prompts` 3.08 → 2.02 on `performance` and 4.94 →
9.60 on `stress` at 50 games — the same dilution one way and the five new
cards the other. No turn limit and no draw on any arm.

| 4 players, 50 games / seed 12345 | performance (86 cards) | stress (150 cards) |
|---|---|---|
| Wins by seat | 21 (42.0%) / 13 (26.0%) / 12 (24.0%) / 4 (8.0%) | 23 (46.0%) / 12 (24.0%) / 11 (22.0%) / 4 (8.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 57.5 | 66.9 |
| Spells cast | 43.6 | 48.7 |
| Lands played | 35.2 | 38.3 |
| Combat w/ atk | 23.4 | 26.7 |
| Creatures died | 14.7 | 13.7 |
| Damage events | 49.6 | 59.4 |
| Total damage | 155.7 | 153.0 |
| Life changes | 33.8 | 40.5 |
| Turns after a departure | 19.8 | 20.8 |
| Departed-owned permanents | 0.0 | 0.0 |
| **Layer walks** | **816** | **1,154** |
| **Board walks** | **516** | **667** |
| **Memo hits** | **170,069** | **266,040** |
| **Layer frames** | **14,588** | **21,183** |
| **Frames/walk** | **17.88** | **18.36** |
| **Dependency checks** | **113** | **126** |
| **Replacement gathers** | **1980** | **2437** |
| **Restriction queries** | **1985** | **2444** |
| Prevention allocations | 0.00 | 0.08 |
| Replacement prompts | 2.02 | 9.60 |
| Max batch depth | 4 | 5 |

**Re-recorded 2026-09-13 for RE-5** (CR 614.16's counter half, 122.1, 122.6,
122.6a; `replacement-architecture.md` §9). `PERFORMANCE_POOL` +1 — Hardened
Scales, 83 → 84 — and the stress pool +6 (139 → 145: Doubling Season,
Vorinclex, Monstrous Raider, Winding Constrictor, Live Fast, Primal Vigor),
so **both tables are a re-record and neither column is an engine reading**.
The engine's reading is the four arms (`replacement-architecture.md` §11
item 80): `main`; **engine**, the branch with the cards *unregistered*;
**registered**, the old pool; **pooled**, as shipped. **Re-measured after
the review's theme A (2026-09-14) — the named putter and the split pattern
arms — and every row was identical; re-recorded after theme B the same day
— the commutation table — whose cells the random agent reaches rarely**:
`Replacement prompts` 2.14 → 2.12 at two seats and 3.12 → 3.08 at four on
`performance`, 5.04 → 4.94 on `stress` at four, and the four-player rows
re-routed by those few games; at 200 games the pooled row reads 1.14 → 1.14
and 2.44 → 2.42. The prompts the pool still asks are not counter pairs — two
Guardian Seraphs (`PreventUpTo` beside `PreventUpTo`, the table's next
cell) and devour beside Master Biomancer (opaque by design). The engine arm
stays `IDENTICAL` to `main` everywhere but `stress` at four seats, where the
one new cell in `main`'s registry — Divine Visitation beside Parallel Lives —
re-routes a game or two (prompts 11.28 → 11.27, gathers 2385 → 2385). CPU
flat on all four arms, both times.

**Engine and registered `IDENTICAL` to `main` outside `=== Timing ===` on
`performance` at two seats and at four, and the engine arm `IDENTICAL` on
`stress` at both** (200 games / seed 12345) — the counter pattern's entry
door is an arm no def in the old pool or in `main`'s registry reaches, the
`Amount` legs are never entered, and the subject enum changes no proposal's
count. CPU/game +0.1% (engine) and +1.1% (registered) at two seats, −0.5%
and −1.5% at four; `CPU/turn p50` 0.400 → 0.400 and 0.710 → 0.710 — flat.

**The pooled column is a re-record, and the row the section said would move
is the one that did.** `Replacement prompts` 0.74 → 1.14 per game at two
seats and 1.83 → 2.44 at four on `performance`: Hardened Scales beside a
second Scales, and beside Master Biomancer at an entry's second iteration —
additive pairs with one outcome, asked because the predicate has no shape
for them yet (`backlog.md` §2.29). `Replacement gathers` 1043 → 1060 at two
seats, the sweep Scales opens on every `AddCounters` and counter-bearing
entry; avg turns 30.7 → 31.4, total damage 69.3 → 59.0, a different board.
CPU/game −0.4% and +1.3%, `ms / 1,000 queries` −2.4% and −0.7%: flat.
**Reachability**, `--require`, 200 games — `performance`: Hardened Scales
cast 226, resolved 226, in **136 of 200 games (68%)**, copies/deck 1.54;
`stress`: Doubling Season cast 119, resolved 119, in **97 of 200 (48%)**, 1.29; Winding Constrictor cast 150, resolved 148, in **112 of 200 (56%)**, 1.23; Live Fast cast 133, resolved 119, in **91 of 200 (46%)**, 1.26; Primal Vigor cast 136, resolved 136, in **101 of 200 (50%)**, 1.33. Zero errors, zero panics, every arm; the two
two-seat `stress` turn limits are `main`'s own stall (seeds 12386 and
12538), reproduced line for line by the engine arm and reshuffled away by
the registered decks.

| | performance (84 cards) | stress (145 cards) |
|---|---|---|
| P0 / P1 | 28 (56.0%) / 22 (44.0%) | 25 (50.0%) / 25 (50.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 31.4 | 31.4 |
| Spells cast | 25.1 | 22.1 |
| Lands played | 19.0 | 17.6 |
| Combat w/ atk | 11.6 | 9.3 |
| Creatures died | 7.7 | 4.5 |
| Damage events | 24.2 | 20.0 |
| Total damage | 60.9 | 57.3 |
| Life changes | 15.9 | 17.1 |
| **Layer walks** | **395** | **498** |
| **Board walks** | **256** | **327** |
| **Memo hits** | **67,768** | **103,220** |
| **Layer frames** | **5,098** | **6,975** |
| **Frames/walk** | **12.92** | **14.00** |
| **Dependency checks** | **16** | **11** |
| **Replacement gathers** | **1085** | **1090** |
| **Restriction queries** | **1087** | **1092** |
| Prevention allocations | 0.00 | 0.04 |
| Replacement prompts | 2.12 | 1.80 |
| Max batch depth | 6 | 5 |

**The four-player table, re-recorded** — the pool moved, so this one moves
with it. Engine and registered are `IDENTICAL` to `main` on `performance`
here too, and the pooled column is the same re-record: `Replacement
prompts` 1.83 → 2.44 at 200 games, `Layer walks` 839 → 826, gathers
2145 → 2145, CPU/game +1.3% (`CPU/turn p50` 0.710 → 0.685). No turn limit
and no draw on any arm at four seats. Three shell runs at one seed and
`--players 4`: `IDENTICAL` outside `=== Timing ===` on both pools.

| 4 players, 50 games / seed 12345 | performance (84 cards) | stress (145 cards) |
|---|---|---|
| Wins by seat | 22 (44.0%) / 19 (38.0%) / 6 (12.0%) / 3 (6.0%) | 24 (48.0%) / 14 (28.0%) / 9 (18.0%) / 3 (6.0%) |
| Wins by effect | 0 | 0 |
| Avg turns | 59.2 | 61.5 |
| Spells cast | 44.1 | 44.5 |
| Lands played | 35.9 | 36.5 |
| Combat w/ atk | 24.2 | 23.9 |
| Creatures died | 15.0 | 11.2 |
| Damage events | 51.2 | 57.4 |
| Total damage | 144.2 | 166.8 |
| Life changes | 36.1 | 42.6 |
| Turns after a departure | 20.9 | 18.4 |
| Departed-owned permanents | 0.0 | 0.0 |
| **Layer walks** | **818** | **1,083** |
| **Board walks** | **529** | **618** |
| **Memo hits** | **182,914** | **251,639** |
| **Layer frames** | **15,586** | **19,482** |
| **Frames/walk** | **19.05** | **17.99** |
| **Dependency checks** | **116** | **227** |
| **Replacement gathers** | **2066** | **2258** |
| **Restriction queries** | **2070** | **2264** |
| Prevention allocations | 0.00 | 0.02 |
| Replacement prompts | 3.08 | 4.94 |
| Max batch depth | 6 | 6 |

**Re-recorded 2026-09-13 for RE-4** (CR 614.16's token half;
`replacement-architecture.md` §9) — **re-measured after its review**, whose
three themes moved the engine (a rider carries its lineage; an exit beside
enters-with effects is not asked; the creation pattern's kind and its
template) and the registry (Divine Visitation, Bard, King of Dale).
`PERFORMANCE_POOL` +2 — Parallel Lives and Raise the Alarm, 81 → 83 — and the
stress pool +6 (133 → 139), so **both tables are a re-record and neither
column is an engine reading**. The engine's reading is the arms, and there
are four now (`replacement-architecture.md` §11 item 80): `main`; **engine**,
the branch with the cards *unregistered*, so `main`'s registry in both pools;
**registered**, the old pool; **pooled**, as shipped.

**Both `performance` pools: engine and registered `IDENTICAL` to `main`
outside `=== Timing ===` and the two rows the new binary prints**, at two
seats and at four (200 games / seed 12345). Nothing in the 81 creates a token,
meets a rider across a Reflection, or puts an exit beside an enters-with, so
the review's three themes cost the pool nothing and change no seeded stream.
CPU/game −0.4% and +0.1% at two seats, −1.0% and +0.2% at four; `CPU/turn
p50` 0.390 → 0.390 and 0.720 → 0.720 — flat.

**The engine arm on `stress` is the reading the middle arm could not give,
and it is exact.** At two seats 188 of 200 games are byte-identical to
`main`; eleven differ by exactly one `TokenCreated` line per Zombie Kalitas
makes (26 lines across them); and **one game diverges** — seed 12441 (game
97), Containment Priest and Root Maze beside a Dryad Arbor, the one-exit
prompt theme C stopped asking, after which the random agent's stream is a
different game. That one game is `Layer walks` 521 → 519 and the win split
103/97 → 102/98. **No two-seat game was re-routed by theme A**: the boards
with a Collector and a Reflection (games 150, 153, 168, 182) differ only by
their creation lines. Four seats: `Layer walks` 1,240 → 1,240, gathers
2517 → 2513, frames 23,502 → 23,476, seats 91/53/41/14 → 92/54/39/14 — the
same handful of re-routed games.

**Two rows are new, and both are baselines from here.** `Replacement
prompts` — CR 616.1 questions actually put to a player, per game — is 0.49 on
`performance` at two seats (0.74 pooled) and 2.38 at four (1.83 pooled), 2.54
on the engine arm's `stress` at two seats and 23.80 at four; it is the row a
phase that widens `ordering_cannot_change_outcome` moves, and nothing else
should. `Max batch depth` — the deepest nesting any game reached — is **7**,
on `stress` at both seat counts (6 on `performance`), across 1,600 games;
`engine::actions::BATCH_NESTING_LIMIT` is 32, which is that with headroom.

*The pooled column is a re-record and a bigger board.* Two 1/1 Soldiers a
cast are two permanents that attack, block, die and are walked: at 200 games
on `performance`, `Replacement gathers` 1002 → 1043, `Layer walks` 373 → 386,
avg turns 29.9 → 30.7, total damage 57.8 → 69.3, max turns 72 → 95 (the p99,
43 → 78 ms). CPU/game +11.0% this sitting and +12.9% and +9.0% the two before,
`ms / 1,000 queries` +1.0%, `CPU/turn p50` 0.390 → 0.400: more game, not a
slower walk. **Reachability**, `--require`, 200 games — `performance`:
Parallel Lives cast 168, resolved 168, in **116 of 200 games (58%)**,
copies/deck 1.54; Raise the Alarm 201 / 201 in **140 (70%)**, 1.49; `stress`:
Divine Visitation 131 / 131 in **98 (49%)**, 1.30; Bard, King of Dale
135 / 135 in **94 (47%)**, 1.29. Zero errors, zero panics, every arm.

| | performance (83 cards) | stress (139 cards) |
|---|---|---|
| P0 / P1 | 26 (52.0%) / 24 (48.0%) | 29 (58.0%) / 20 (40.0%) |
| Avg turns | 30.1 | 35.6 |
| Spells cast | 23.3 | 25.3 |
| Lands played | 18.3 | 19.4 |
| Combat w/ atk | 10.8 | 13.6 |
| Creatures died | 7.5 | 6.7 |
| Damage events | 23.1 | 27.5 |
| Total damage | 68.3 | 72.4 |
| Life changes | 14.5 | 19.0 |
| **Layer walks** | **389** | **663** |
| **Board walks** | **249** | **463** |
| **Memo hits** | **62,489** | **312,875** |
| **Layer frames** | **4,545** | **18,214** |
| **Frames/walk** | **11.69** | **27.48** |
| **Dependency checks** | **23** | **45** |
| **Replacement gathers** | **1021** | **1513** |
| **Restriction queries** | **1023** | **1518** |
| Prevention allocations | 0.02 | 0.00 |
| Replacement prompts | 0.62 | 18.66 |
| Max batch depth | 4 | 5 |

**The `stress` column's missing game is a turn limit**, and there are two in
200: seeds 12386 and 12538, both the Circle of Protection: Red and Words of
Worship stall — a two-seat endgame the random agent cannot end, RE-3's and
RD-3's cards on decks the two new registrations reshuffled, with no token in
either game's last four hundred events (74 Circle activations in one, 58
Words in the other). Neither is an engine reading, for RE-1's reason.

**The four-player table, re-recorded** — the pool moved, so this one moves
with it. Engine and registered are `IDENTICAL` to `main` on `performance`
here too, and the pooled column is the same bigger board: gathers 2102 → 2145
at 200 games, avg turns 61.0 → 61.4, CPU/game −4.5% (a different board;
`Dependency checks` 171 → 111). No turn limit and no draw on any arm at four
seats: the loop RE-4's landing found at seed 12523 is theme A's fixture now,
and the decks it ran on have moved. Three shell runs at one seed and
`--players 4` identical outside `=== Timing ===` on both pools.

| 4 players, 50 games / seed 12345 | performance (83 cards) | stress (139 cards) |
|---|---|---|
| Wins by seat | 24 (48%) / 13 (26%) / 9 (18%) / 4 (8%) | 25 (50%) / 11 (22%) / 10 (20%) / 4 (8%) |
| Wins by effect | 0 | 0 |
| Avg turns | 55.8 | 65.5 |
| Spells cast | 42.0 | 48.5 |
| Lands played | 33.5 | 38.7 |
| Combat w/ atk | 22.5 | 26.9 |
| Creatures died | 14.7 | 12.5 |
| Damage events | 50.2 | 59.6 |
| Total damage | 156.0 | 155.8 |
| Life changes | 35.5 | 41.6 |
| Turns after a departure | 18.5 | 21.3 |
| Departed-owned permanents | 0.0 | 0.0 |
| **Layer walks** | **786** | **1,303** |
| **Board walks** | **498** | **719** |
| **Memo hits** | **161,430** | **316,380** |
| **Layer frames** | **14,310** | **24,881** |
| **Frames/walk** | **18.21** | **19.10** |
| **Dependency checks** | **90** | **154** |
| **Replacement gathers** | **1922** | **2532** |
| **Restriction queries** | **1926** | **2542** |
| Prevention allocations | 0.00 | 0.04 |
| Replacement prompts | 2.82 | 19.18 |
| Max batch depth | 5 | 7 |

At 200 games the same run reads: `performance` avg turns 61.4, wins by seat
96/59/31/14, turns after a departure 21.9, gathers 2145, `Layer walks` 839,
CPU/game median 49.69 ms with `CPU/turn p50` 0.74 ms; `stress` avg turns
63.6, 89/51/40/20, 20.8, gathers 2385, `Layer walks` 1,189. The stress column
is not an engine reading, for RE-1's reason: the registry grew by six.

**Re-recorded 2026-09-13 for RE-7** (CR 800.4a; `replacement-architecture.md`
§9). `PERFORMANCE_POOL` unchanged at 81 and the stress pool at 133 — RE-7
registers no card — so unlike the re-records before it, **this whole table is an
engine reading and not a pool one**, and it is the first four-player diff the
project has taken.

**The two-player table is not re-recorded, and that is the reading rather
than an omission.** RE-7 is CR 800.4, which CR 800.1 scopes to a game that
*began* with more than two players, so both two-player pools are byte-identical
to `main` outside `=== Timing ===` — there is no number to write down. The two
tables are not alternatives: **a phase re-records whichever ones it moves**, and
from RE-6 on that is a question with two answers rather than one. A phase that
changes a two-player path re-records the two-player table; a phase whose rules only
exist at three or more re-records this one; a phase that moves the pool
re-records both, because the decks changed under each.

**The row it exists to move: "Departed-owned permanents" 32.2 → 0.0 and
34.2 → 0.0** at 200 games, 32.7/32.8 → 0.0/0.0 at the 50 below.
`codebase-state.md` item 108 closed with it. **Every engine-work row moves and
one number says why: `Frames/walk` 21.22 → 18.69.** A walk fills the whole
working set (LI-1), and the working set is a board about 32 permanents smaller,
so each one got cheaper: `Memo hits` −11.8%, `Layer frames` −8.0%,
`Dependency checks` 307 → 171. CPU/game median **−15.8% and −14.0%** across
two sittings, `ms / 1,000 walks` −19.4% and −17.7%, `CPU/turn p50` 0.860 →
0.800 and 0.840 → 0.800. **That is not a speed-up the engine earned**; it is a board it
stopped carrying, and it is the size of what item 108 was costing every
four-player number measured before it.

**`Layer walks` is the one row that goes *up*, 802 → 838, and it is CR 603.6c's
price.** A permanent leaving the game carries the CR 603.10a frame a
leaves-the-battlefield trigger will read, and the frame is an uncached walk
each — about 33 per game across three departures, +4.5%, and **zero at two
seats**. It buys back more than it costs here and would not on a wider board;
recording it as a rate rather than as a total is what makes that checkable
later.

`Replacement gathers` 2104 → 2102 and `Restriction queries` 2107 → 2107 —
flat, as predicted: this PR adds no proposal. **Both two-player pools are
`IDENTICAL` outside `=== Timing ===`**, which is CR 800.1's doing rather than a
gate's: the section is about what two-player games cannot do.

**The gameplay rows below are a different board, not a delta** — the departed
players' creatures stopped blocking and attacking — so `Avg turns`, `Total
damage` and the seat shares moved and should be read as a fresh fixture.
**Both of `stress`'s outliers resolved, and reading them before the averages
is what found them**: `Hit turn limit` 1 → 0 (seed 12413 ran to turn 200 with
**99** departed-owned permanents on the board and now ends at 196), `Draw`
1 → 0 (seed 12492's CR 104.4a draw is a game that diverged, not a rule that
changed: with three seats' boards gone it ends at turn 43 instead of 46), and
**`Wins by effect` 0 → 1** — seed 12410 is Thought Reflection beside Laboratory
Maniac in a draw step, the first card the last in the library and the second
replaced by the win. RE-6's "games ended by a win: zero on every table" loses
its zero here. Zero errors and zero panics on both pools, both arms; three
shell runs at one seed and `--players 4` identical outside `=== Timing ===`.

| 4 players, 50 games / seed 12345 | performance (81 cards) | stress (133 cards) |
|---|---|---|
| Wins by seat | 27 (54%) / 9 (18%) / 10 (20%) / 4 (8%) | 26 (52%) / 15 (30%) / 6 (12%) / 3 (6%) |
| Wins by effect | 0 | 0 |
| Avg turns | 63.8 | 62.7 |
| Spells cast | 47.2 | 45.0 |
| Lands played | 37.9 | 36.4 |
| Combat w/ atk | 26.5 | 23.7 |
| Creatures died | 16.3 | 9.2 |
| Damage events | 56.5 | 51.4 |
| Total damage | 162.2 | 138.2 |
| Life changes | 39.0 | 34.5 |
| Turns after a departure | 23.9 | 20.0 |
| **Departed-owned permanents** | **0.0** | **0.0** |
| **Layer walks** | **899** | **1,112** |
| **Board walks** | **569** | **601** |
| **Memo hits** | **201,330** | **224,139** |
| **Layer frames** | **17,314** | **17,982** |
| **Frames/walk** | **19.26** | **16.17** |
| **Dependency checks** | **137** | **153** |
| **Replacement gathers** | **2238** | **2220** |
| **Restriction queries** | **2243** | **2226** |
| Prevention allocations | 0.00 | 0.02 |

At 200 games the same run reads: `performance` avg turns 61.0, wins by seat
95/58/34/13, turns after a departure 20.8, departed-owned permanents 0.0,
gathers 2102, `Layer walks` 838, CPU/game median 56.27 ms with `CPU/turn p50`
0.80 ms; `stress` avg turns 66.2, 91/53/41/14 and one win by effect, 22.6 and
0.0, gathers 2517, `Layer walks` 1,240 — where `main`'s was 1,239, so the
frame's cost and the smaller board cancel almost exactly on the wider pool.
**Do not carry the milliseconds across sittings**: the same two binaries read
58.87/48.00 ms in one sitting and 66.85/56.27 in the next, which is §8's point
about a stored ms, and the ratio is the finding.

**What a seat costs, measured in one sitting on one binary so the ratio means
something** (200 games / seed 12345, `performance`, `--threads 1`): two players
**14.94 ms/game** and `CPU/turn p50` **0.430 ms** over 29.9 turns; four players
**56.70 ms/game** and **0.800 ms** over 61.0. So a four-player game costs
**3.8×** a two-player one, lasts **2.0×** as long, and its turn is **1.86×** as
expensive — the last figure being the board being wider, and the one RE-7 moved
(it was 2× when item 108 left 32 permanents on the table). **This pair is the
number v1 reads**, since `CLAUDE.md` names four-player Commander and highly
parallel CLI games as the two use cases, and it is worth re-taking whenever a
phase claims to be flat: "flat at two seats" has been true of a phase that was
not flat at four.

**Re-recorded 2026-09-12 for RE-6** — `PERFORMANCE_POOL` +1 (Laboratory
Maniac, 80 → 81) and the stress pool +4 (129 → 133). **The middle arm moves
exactly the row §9 predicted and nothing else in gameplay**: `Replacement
gathers` 999 → 1000 and `Restriction queries` 1001 → 1002 per game on
`performance` — the loss, proposed once per game — with every gameplay row
identical to `main` and `Layer walks` identical. `Memo hits` 61,652 → 61,444
(−0.3%) is the one other movement, and it is CR 104.1: a player who had just
lost used to keep receiving priority until the phase ended, and the questions
their random agent asked in that tail are gone. So the middle arm reads
`differ` outside `=== Timing ===` on both pools and the check is the
aggregates, which are identical to the printed digit. CPU/game −1.0% and −1.7%
across two sittings, `ms / 1,000 walks` −1.0% and −1.7%, `CPU/turn p50`
0.440 → 0.440 and 0.490 → 0.480: flat, and the two sittings' medians (15.7
and 17.5 ms) are §8's reminder about stored milliseconds.

*The pooled column is a re-record, not a speed-up.* Laboratory Maniac is a 2/2
for three displacing a slot's share of costlier cards: `Layer walks` 385 → 373,
`Layer frames` 4,629 → 4,487, `Dependency checks` 41 → 34, CPU/game −4.7% and
−5.0%. **Reachability:** `--require "Laboratory Maniac"` on `performance`, 200
games / seed 12345: cast 203, resolved 201, in **117 of 200 games (58%)**,
copies/deck 1.57, board diversity 100%. **Games ended by a win: zero** on
every table at 200 games; the path that makes decking a win is walked in 58%
of games and reached its end in none at two seats — a 30-turn game does not
empty a 60-card library. Zero errors, zero panics.

| | performance (81 cards) | stress (133 cards) |
|---|---|---|
| P0 / P1 | 30 (60.0%) / 20 (40.0%) | 26 (52.0%) / 24 (48.0%) |
| Avg turns | 30.8 | 30.4 |
| Spells cast | 24.3 | 22.6 |
| Lands played | 18.9 | 18.0 |
| Combat w/ atk | 10.9 | 9.5 |
| Creatures died | 7.3 | 4.5 |
| Damage events | 22.9 | 20.9 |
| Total damage | 58.9 | 52.1 |
| Life changes | 15.2 | 15.7 |
| **Layer walks** | **388** | **490** |
| **Board walks** | **250** | **289** |
| **Memo hits** | **62,231** | **76,188** |
| **Layer frames** | **4,774** | **5,534** |
| **Frames/walk** | **12.31** | **11.30** |
| **Dependency checks** | **32** | **20** |
| **Replacement gathers** | **1043** | **1045** |
| **Restriction queries** | **1045** | **1047** |
| Prevention allocations | 0.00 | 0.02 |

**The stress column is not an engine reading**, for RE-1's reason: the
registry grew by four, so the arms play different decks from `main` there.

**The four-player table (first recorded 2026-09-12, RE-6) — RE-7's baseline,
never diffed against a two-player arm.** `fuzz_games --players 4`, the same
seed and the same shape as the table above, plus the two rows only a table of
three or more can move. `python plans/fuzz_ab.py --players 4 --arm
re6=<binary>` prints all of it; RE-7 runs it with two arms and diffs.
**Departed-owned permanents** is `codebase-state.md` item 108's wrong answer
counted — permanents a player who has left still owns when the game ends —
and RE-7 zeroes it. Zero errors and zero panics on both pools. Two `stress`
games of 200 are worth a sentence each: one ran to its 200th turn and ended
there with a win (seed 12413, all four seats took about fifty turns), and one
is **CR 104.4a's draw** — at turn 46 the two survivors dealt each other lethal
combat damage in one damage step, both losses were members of one check, and
the batch settled a draw rather than crowning whichever performed second
(seed 12492), which is the per-batch settlement doing in a random game what
its test says. Three shell runs at one seed line-for-line outside
`=== Timing ===`. **Read the first version of this table as a warning**: its
first run had avg turns 86.6 and total damage 496 per game, because a departed
seat was still an attack target and the random agent had been hitting empty
chairs for a hundred turns — CR 506.2, fixed in RE-6
(`replacement-architecture.md` §11 item 66). A wider table's first number is a
measurement of the harness until the harness is checked.

| 4 players, 50 games / seed 12345 | performance (81 cards) | stress (133 cards) |
|---|---|---|
| Wins by seat | 24 (48%) / 12 (24%) / 9 (18%) / 5 (10%) | 25 (50%) / 14 (28%) / 7 (14%) / 4 (8%) |
| Wins by effect | 0 | 0 |
| Avg turns | 62.7 | 61.9 |
| Spells cast | 45.0 | 43.6 |
| Lands played | 37.4 | 36.2 |
| Combat w/ atk | 26.1 | 23.7 |
| Creatures died | 16.0 | 8.6 |
| Damage events | 55.8 | 51.9 |
| Total damage | 159.2 | 137.6 |
| Life changes | 38.9 | 35.9 |
| Turns after a departure | 22.9 | 19.2 |
| **Departed-owned permanents** | **32.7** | **32.8** |
| **Layer walks** | **848** | **1,067** |
| **Board walks** | **520** | **546** |
| **Memo hits** | **223,086** | **244,752** |
| **Layer frames** | **18,326** | **18,965** |
| **Frames/walk** | **21.60** | **17.77** |
| **Dependency checks** | **185** | **207** |
| **Replacement gathers** | **2185** | **2191** |
| **Restriction queries** | **2189** | **2197** |
| Prevention allocations | 0.00 | 0.06 |

At 200 games the same run reads: `performance` avg turns 61.2, wins by seat
87/63/36/14, turns after a departure 21.0, departed-owned permanents 32.2,
gathers 2104, CPU/game median 75.0 ms with `CPU/turn p50` 0.96 ms — a
four-player game costs about four and a half times a two-player one and lasts
twice as long, so the turn is twice as expensive, which is the board being
twice as wide; `stress` avg turns 66.3, 80/57/49/13 and one draw, 22.8 and
34.2, gathers 2502.

**Re-recorded 2026-09-12 for RE-3** — `PERFORMANCE_POOL` +1 (Rhox Faithmender,
79 → 80) and the stress pool +6 (123 → 129). **The middle arm is identical to
`main` outside `=== Timing ===` on both pools**, which is the byte-level form of
§9's prediction: two `EventPattern` arms, an `AmountRewrite` variant, two
templates and a field on `Restriction::Event` cost a game nothing until a card
watches one. CPU median 15.73 → 15.49 ms (−1.5%; main 15.36–16.11, middle
15.32–15.77 — straddling, so flat). Seven rounds, on RE-2's rule.

*The shipped arm's CPU/game is up and it is the card, which the per-unit rows
are what say.* Two sittings put CPU/game at **+4.0% and +2.1%** — both inside
§8's 2–6% spread, both with the arms' rounds barely straddling, and the 1.9
points between them is what §8 already says a stored ms number is. What is
stable across both is the reading that matters: `ms / 1,000 walks` **+0.2% then
−1.6%**, and `CPU/turn p50` **+2.3% then 0.0%**. The walk did not get slower;
there are more of them. Rhox Faithmender is a 1/5 lifelinker that doubles its own
lifelink, so at 200 games `performance` runs 29.6 → 29.8 turns, spells 22.8 →
23.4, damage events 19.6 → 21.3, total damage 56.1 → 61.1, life changes 12.9 →
13.9, layer walks 371 → 385. `Replacement gathers` **974 → 999 (+25)** is one
per doubled gain, and the honest reading is that **the sweep was already running
on every lifelink gain and finding nothing** — this phase gave it something to
find rather than giving it somewhere new to look. Per turn: 32.9 → 33.5
gathers, 0.450 → 0.460 `CPU/turn p50`, which is the slot.

| | performance (80 cards) | stress (129 cards) |
|---|---|---|
| P0 / P1 | 29 (58.0%) / 21 (42.0%) | 30 (60.0%) / 20 (40.0%) |
| Avg turns | 31.9 | 30.8 |
| Spells cast | 24.9 | 22.0 |
| Lands played | 19.2 | 18.2 |
| Combat w/ atk | 11.6 | 9.3 |
| Creatures died | 7.8 | 4.9 |
| Damage events | 23.9 | 20.1 |
| Total damage | 62.2 | 55.6 |
| Life changes | 15.4 | 14.6 |
| **Layer walks** | **406** | **494** |
| **Board walks** | **264** | **296** |
| **Memo hits** | **67,873** | **77,925** |
| **Layer frames** | **5,107** | **5,922** |
| **Frames/walk** | **12.58** | **11.98** |
| **Dependency checks** | **32** | **13** |
| **Replacement gathers** | **1086** | **1058** |
| **Restriction queries** | **1089** | **1063** |
| Prevention allocations | 0.00 | 0.04 |

**Reachability.** `--require "Rhox Faithmender"` on `performance`, 200 games /
seed 12345: cast 176, resolved 174, in **114 of 200 games (57%)**, copies/deck
1.52 — between Eon Hub's 64% at five mana and Thought Reflection's 46% at seven,
which is where a four-drop belongs. **Reach is not the number that mattered
here**, and §9 said which was: it is the only RE consumer that needs no second
card to do anything, because Knight of Meadowgrain and Vampire Nighthawk were
already pooled and lifelink's contained gain was already a proposal.
Zero errors and zero panics. The other five were forced through `stress` the
same way, since three of them are the phase's kind-changing substitutions:
Tainted Remedy 164/164 in 119 games (60%), Words of Worship 172/172 in 117
(58%), Ali from Cairo 161/160 in 112 (56%), Alhammarret's Archive 148/148 in 106
(53%), Skullcrack 215/196 in 131 (66%) — zero errors and zero panics on each.
Skullcrack's 19 unresolved casts are CR 608.2b doing its job: it targets, and a
target that has left is a spell that does not resolve.

**The stress column is not an engine reading**, for RE-1's and RE-2's reason:
`default_registry` grew by six, so the middle and shipped arms play different
decks from `main` on that pool. `Avg turns` 29.0 → 32.3 and `Memo hits` +44% are
the six new cards being drawn.

**Re-run at the PR's review, and the stress column moved by a hair — the second
instance of RE-2's rule, and the first that was predicted.** The review added
`ordering_cannot_change_outcome`'s fourth shape, which suppresses CR 616.1's
prompt between two identical substitutions. *Answer-preserving is not
stream-preserving*: `RandomDecisionProvider::pick_n` draws from its own `StdRng`
on every prompt, so a game in which two Tainted Remedies met one life gain lost
a draw and shifted from there. `performance` is **identical to the digit** — no
pooled card carries two identical `Instead` statics — and `stress` moves `Avg
turns` 30.9 → 30.8, gathers 1062 → 1058, `Memo hits` −0.4%: less than one game's
worth, which is the check the rule prescribes. The table above is the re-run.
RC-4's entry suppression had the same property and nothing said so; this is the
line that says it.

**Re-recorded 2026-09-11 for RE-2** — `PERFORMANCE_POOL` +1 (Thought
Reflection, 78 → 79) and the stress pool +4 (119 → 123). **The middle arm is
free, and the shipped arm is faster than `main`** — both readings need a
sentence, and neither says what it looks like it says.

*The engine's share, `performance`, 200 games / seed 12345.* Every
seed-dependent gameplay row is **identical to `main`** — turns 31.6, spells
23.6, lands 18.4, combats 10.1, deaths 7.1, damage events 21.0, total damage
59.1, life changes 13.7, wins 117/83 — and so is every layer row: walks 375,
board walks 249, frames 4,549, frames/walk 12.13, dependency checks 24, all
unchanged. `Memo hits` 64,069 → 64,160 (+0.14%). What moved is
**`Replacement gathers` 1003 → 1037 and `Restriction queries` 1006 → 1039,
both +34** at 31.6 turns a game — one per turn for the draw step's instruction
plus about two per game for the pool's cantrips, which is §9's prediction
("+1 per draw instruction, so roughly +1 per turn plus one per cantrip") to
within a rounding. The new proposal is the *outer*; the inner is the event that
was already being proposed, which is why the count moves by one per instruction
rather than by one per card drawn.

*And it costs nothing measurable.* CPU/game median **16.15 → 16.23 ms, +0.5%**
(seven interleaved rounds, `--threads 1`; main 15.74–16.62, middle
15.92–17.03). **Seven rounds and not three, because three said +6.0% and the
three were wrong**: one `main` round came in at 20.32 ms against its own
15.97 median, and a 27% outlier in a three-round median is a 6% answer. The
rule that follows is worth more than the number — **when an arm's rounds
straddle another arm's, raise `--rounds` before writing the delta down**, and
`fuzz_ab.py --rounds 7 --no-fixtures` re-runs the timing block alone in about
70 seconds. RE-1 cost +5.0% for +447 gathers; +34 gathers costing +0.5% is the
same per-proposal price, which is the cross-check that says both numbers are
real.

| | performance (79 cards) | stress (123 cards) |
|---|---|---|
| P0 / P1 | 26 (52.0%) / 24 (48.0%) | 29 (58.0%) / 21 (42.0%) |
| Avg turns | 28.2 | 28.2 |
| Spells cast | 22.7 | 21.0 |
| Lands played | 17.7 | 17.4 |
| Combat w/ atk | 9.4 | 9.5 |
| Creatures died | 6.4 | 4.4 |
| Damage events | 20.3 | 19.9 |
| Total damage | 58.4 | 51.8 |
| Life changes | 13.4 | 13.6 |
| **Layer walks** | **362** | **469** |
| **Board walks** | **234** | **260** |
| **Memo hits** | **54,867** | **70,035** |
| **Layer frames** | **4,424** | **4,945** |
| **Frames/walk** | **12.22** | **10.55** |
| **Dependency checks** | **12** | **55** |
| **Replacement gathers** | **932** | **986** |
| **Restriction queries** | **935** | **988** |
| Prevention allocations | 0.02 | 0.02 |

**The shipped arm's −5.0% is the game getting shorter, not the engine getting
faster, and every absolute counter on it has to be read that way.** At 200
games `performance` goes 31.6 turns → 29.6, spells 23.6 → 22.8, and
`Replacement gathers` **1003 → 974 — down, on the arm that adds a card**. Per
turn it is the middle arm's: 31.7 for `main`, 32.8 for middle, 32.9 for the
shipped arm, so Thought Reflection's own contribution to the sweep is about a
tenth of a gather per turn and the 63-gather drop is two fewer turns. CPU/game
median 16.15 → 15.35 (**−5.0%**) is the same arithmetic; `CPU/turn p50` is
0.440 → 0.450 (**+2.3%**), which is what the slot actually costs. A card that
draws extra cards ends games sooner, and a per-game counter cannot tell that
from an engine that got cheaper — **so a pooled card that changes game length
is read per turn**, which no earlier pool addition had forced.

**Reachability.** `--require "Thought Reflection"` on `performance`, 200 games
/ seed 12345: cast 133, resolved 131, in **91 of 200 games (46%)**, copies/deck
1.58. Seven mana is the most any pooled card has cost and this is the number
that was measured rather than argued: Eon Hub reaches 64% at five. Zero errors
and zero panics. The other three were forced through `stress` the same way and
are recorded because two of them can loop if their encoding is wrong
(`replacement-architecture.md` §11 items 42 and 53): Alms Collector 134/134 in
98 games (49%), Teferi's Ageless Insight 144/143 in 99 (50%), Notion Thief
130/129 in 91 (46%) — zero errors and zero panics on each.

**The stress column is not an engine reading this time either**, for RE-1's
reason: `default_registry` grew by four, so the middle and shipped arms play
different decks from `main` on that pool and are byte-identical to each other.
`Avg turns` 29.1 → 29.0 and `Dependency checks` 33 → 46 are the new cards being
drawn, not the pipeline.

**Re-run at the PR's review (2026-09-12), and the `performance` column moved by
a hair — which is worth a paragraph, because the change was supposed to be
answer-preserving and in the sense that matters it was.** Suppressing CR 616.1's
prompt between two draw doublers (§11 item 55) changes no rules answer: the
total is the product either way. It changes one thing the fuzz harness can see —
`RandomDecisionProvider::pick_n` draws from its own `StdRng` on every prompt, so
a prompt that no longer happens is one fewer draw and that game's decision
stream shifts from there. At 200 games the aggregate rows are identical (turns
29.6, layer walks 371) and `Restriction queries` moves by **1**; at 50 the
smaller sample shows it, which is why the table above is the re-run. Stress is
unchanged to the digit, because no `stress` deck put two draw doublers on one
battlefield in these 50 games.

**The rule that generalizes**, and it applies to every suppression this codebase
has: *answer-preserving is not stream-preserving.* An A/B whose arms differ by a
prompt cannot be read as "byte-identical or the change is wrong" — the check is
that the **gameplay aggregates** hold and the counters move by less than a game.

**Re-recorded 2026-09-11 for RE-1** — `PERFORMANCE_POOL` +1 (Eon Hub,
77 → 78) and the stress pool +5 (114 → 119). **The first re-recording whose
middle arm is not free**, and the two halves are worth separating.

*The engine's share, `performance`, 200 games / seed 12345.* Every
seed-dependent gameplay row is **identical to `main`** — turns, spells, lands,
combats, deaths, damage events, total damage, life changes, wins — and so is
every layer row: walks 363, board walks 241, frames 4,262, frames/walk 11.73,
dependency checks 36, all unchanged. Three real behaviour changes moved none of
them, which is what the prediction said they would do: turn 1's untap step now
runs (on an empty battlefield, with a land-drop count already at zero),
CR 508.8's three combat steps no longer happen (they granted no priority and
ran no turn-based action when they did), and "until your next turn" expires at
the turn's begin rather than at the untap step's (the same instant while
nothing in either pool skips the untap step).

What moved is the proposals: **`Replacement gathers` 507 → 954** and
**`Restriction queries` 509 → 957**, both +447 per game — one turn, five phases
and eight steps per turn with no attackers, eleven with, at 30.2 turns a game.
§9's RE-1 bullet predicted "about sixteen per turn … ~+450 per game" and it
landed at +14.8. **`Memo hits` 58,262 → 59,191 (+1.6%) is the row the
prediction got wrong**, and the correction is worth keeping: `gather`'s fast
path stops the *walk*, not the *query*, and `is_prohibited` asks one per
proposal, which the memo answers. A flat `Layer walks` beside a moved
`Memo hits` is what "the gate held" looks like, not a contradiction.

*And it costs.* CPU/game median **12.92 → 13.57 ms, +5.0%** (five interleaved
rounds, `--threads 1`, cleanly separated: main 12.90–12.99, middle 13.55–13.66).
A fourth arm with a hard-coded event-kind gate in `gather` — the shape §8's
answer-preserving lever would have — measured **13.24, +2.5%**, which attributes
exactly half the cost to the sweep and half to the chokepoint itself: the batch,
the APNAP sort, `is_prohibited`, the grouping and the event. The second half is
not recoverable by any gate and is what the three begin events cost.
`replacement-architecture.md` §9 records the decision that followed.

| | performance (78 cards) | stress (119 cards) |
|---|---|---|
| P0 / P1 | 30 (60.0%) / 20 (40.0%) | 27 (54.0%) / 23 (46.0%) |
| Avg turns | 30.1 | 26.8 |
| Spells cast | 22.9 | 20.6 |
| Lands played | 17.9 | 16.3 |
| Combat w/ atk | 10.1 | 8.3 |
| Creatures died | 6.9 | 3.6 |
| Damage events | 20.9 | 17.2 |
| Total damage | 59.2 | 47.5 |
| Life changes | 14.3 | 12.5 |
| **Layer walks** | **351** | **429** |
| **Board walks** | **233** | **242** |
| **Memo hits** | **58,082** | **58,549** |
| **Layer frames** | **4,163** | **4,249** |
| **Frames/walk** | **11.85** | **9.91** |
| **Dependency checks** | **14** | **21** |
| **Replacement gathers** | **949** | **868** |
| **Restriction queries** | **951** | **871** |
| Prevention allocations | 0.02 | 0.00 |

At 200 games the shipped arm is `performance` walks 363 → 375 and gathers
954 → 1003 — Eon Hub opens the per-permanent sweep on every begin proposal for
as long as it is on the battlefield, which is the first pooled card whose
static watches something the *turn machinery* proposes rather than something a
spell does. CPU/game median 12.99 → 14.80 (+13.9% against `main`, +7.9% against
the middle arm), which is the ordinary price of a slot: §3.1a measured Bone
Splinters at +13.8% and rejected Altar's Reap at +20.2%. Zero errors and zero
panics on every arm and pool; three shell runs at one seed identical outside
the timing lines.

**Reachability.** `--require "Eon Hub"` on `performance`, 200 games / seed
12345: cast 211, resolved 209, in **129 of 200 games (64%)**, copies/deck
1.57 — so the two-copy board is common, and CR 616.1's prompt between two
applicable skips on one upkeep is answered by the random agent in a measured
game rather than only in a fixture. Zero errors and zero panics on that run.
Unforced, the shipped arm's `Replacement gathers` is 1003 against the middle
arm's 954, which is the card reaching the battlefield without being pushed.

**The stress column is not an engine reading this time, and saying so is the
point.** `--pool stress` draws from `default_registry`, which RE-1 grew by
five, so its decks are different in the middle arm as well as the shipped one
— Yawgmoth's Bargain gives the random agent a use for its life total and it
decks itself, which takes `Avg turns` 31.2 → 29.1 and `Total damage` 60.9 →
48.0. That is the card doing exactly what §9 predicted and why it is
registered and not pooled; the engine delta is the `performance` column, where
the decks are byte-identical.

**Re-recorded 2026-09-09 for RD-3** — `PERFORMANCE_POOL` +1 (Guardian Seraph,
75 → 76) and the stress pool +8 (102 → 110). **The engine's share is zero, and
this is the cleanest reading the protocol has produced:** the middle arm —
RD-3's engine with `registry.rs` and both pools unchanged — is *byte-identical*
to `main` outside `=== Timing ===` at 200 games on both pools, so every
movement below is the pool's. A widened `EventPattern` arm costs nothing until
a def writes the new fields (`replacement-architecture.md` §11 item 32).

| | performance (76 cards) | stress (110 cards) |
|---|---|---|
| P0 / P1 | 23 (46.0%) / 27 (54.0%) | 29 (58.0%) / 21 (42.0%) |
| Avg turns | 31.1 | 32.1 |
| Spells cast | 23.8 | 23.4 |
| Lands played | 18.4 | 18.8 |
| Combat w/ atk | 10.4 | 9.5 |
| Creatures died | 7.7 | 5.4 |
| Damage events | 21.3 | 19.9 |
| Total damage | 62.4 | 55.0 |
| Life changes | 14.4 | 12.5 |
| **Layer walks** | **374** | **514** |
| **Board walks** | **242** | **284** |
| **Memo hits** | **61,239** | **73,967** |
| **Layer frames** | **4,427** | **5,262** |
| **Frames/walk** | **11.84** | **10.23** |
| **Dependency checks** | **29** | **78** |
| **Replacement gathers** | **534** | **565** |
| **Restriction queries** | **536** | **568** |
| Prevention allocations | 0.02 | 0.00 |

At 200 games the shipped arm is `performance` walks 368 → 361 and gathers
506 → 508 — a source-side `ObjectFilter` on every damage event is free at this
board size — against `stress` walks 437 → 496 and gathers 513 → 563, which is
eight cards in every deck. CPU/game median 14.10 → 14.15 ms (+0.4%); zero
errors and zero panics on every arm and pool; three shell runs at one seed
identical outside the timing lines.

**Re-recorded 2026-09-09 for RD-2** — `PERFORMANCE_POOL` +1 (Mending Hands,
74 → 75) and the stress pool +4 (98 → 102). The table gains a row,
**Prevention allocations**, which `plans/fuzz_ab.py` prints from here on: CR
615.7's allocation prompts per game — a *reachability* count and not a cost,
which is why it is not bold, and `?` on any binary older than RD-2. Every
other movement below is the pool's: with the registry and pools unchanged,
RD-2's engine (the `loop` arm) reproduces RD-1's 50-game `performance` table
to the digit — 372 walks, 4,602 frames, 518 gathers — and the item-29
suppression moves it by one game's worth (373 / 4,612 / 519); on `stress`
both differ by a hair in the two-Furnace games (448 → 446 → 448 walks). The
shipped columns are a different game set, because a one-mana instant in every
white deck reshuffles every deck; read them as RD-1's were read.

| | performance (75 cards) | stress (102 cards) |
|---|---|---|
| P0 / P1 | 26 (52.0%) / 24 (48.0%) | 26 (52.0%) / 24 (48.0%) |
| Avg turns | 32.3 | 26.8 |
| Spells cast | 23.9 | 21.2 |
| Lands played | 18.7 | 16.4 |
| Combat w/ atk | 10.8 | 8.4 |
| Creatures died | 7.8 | 4.9 |
| Damage events | 22.6 | 17.5 |
| Total damage | 65.4 | 52.4 |
| Life changes | 14.4 | 12.5 |
| **Layer walks** | **399** | **419** |
| **Board walks** | **258** | **237** |
| **Memo hits** | **67,128** | **50,792** |
| **Layer frames** | **4,717** | **4,023** |
| **Frames/walk** | **11.82** | **9.59** |
| **Dependency checks** | **16** | **18** |
| **Replacement gathers** | **561** | **445** |
| **Restriction queries** | **562** | **448** |
| Prevention allocations | 0.00 | 0.00 |

The engine's share, by the four-arm protocol (`replacement-architecture.md`
§9, RD-2 as landed): gathers and walks flat on both middle arms; the middle
arms differ from `main` outside the timing block in three and four of 200
`performance` games, every one with two Furnaces of Rath on the battlefield —
one CR 616.1 prompt where a two-member batch had two, then none where the
suppression removes it — and in nothing else; CPU/game −0.8% and −0.9% on the
middle arms, +2.1% shipped. Reachability is the `Prevention allocations` row
and the `--require` counts in that section: 0.02 per `stress` game unforced,
0.05 with the three unpooled cards forced.

**Re-recorded 2026-09-08 for RD-1** — `PERFORMANCE_POOL` +1 (Furnace of Rath,
73 → 74) and the stress pool +5. Every row moved, and that is what a damage
doubler in every red deck does: games end sooner (avg turns 28.9 → 30.0 on
`performance` is the *other* direction and is deck-mix noise at 50 games; the
200-game run has 31.0 → 29.7), total damage per game rises 59.4 → 63.8, and
CPU/game falls **6.4%** because there is less game to play.

| | performance (74 cards) | stress (98 cards) |
|---|---|---|
| P0 / P1 | 27 (54.0%) / 23 (46.0%) | 20 (40.0%) / 30 (60.0%) |
| Avg turns | 30.0 | 27.2 |
| Spells cast | 23.5 | 21.0 |
| Lands played | 17.9 | 16.7 |
| Combat w/ atk | 9.7 | 9.2 |
| Creatures died | 7.0 | 4.1 |
| Damage events | 20.8 | 19.8 |
| Total damage | 63.8 | 56.3 |
| Life changes | 14.4 | 13.3 |
| **Layer walks** | **372** | **448** |
| **Board walks** | **245** | **245** |
| **Memo hits** | **60,807** | **56,268** |
| **Layer frames** | **4,602** | **4,374** |
| **Frames/walk** | **12.36** | **9.77** |
| **Dependency checks** | **22** | **18** |
| **Replacement gathers** | **518** | **480** |
| **Restriction queries** | **520** | **483** |

The `stress` column moved by a hair between the first recording and this one
(449 → 448 walks, 4,414 → 4,374 frames) — the review's `Primitive::Mill` fix,
which turns a mill of N into one batch instead of N and so bumps the layer
epoch once rather than N times. Nothing a game can see changes;
`performance` is untouched because Angel of Suffering is not in it.

Reachability, 200 `stress` games with Loyalty Probe forced into every deck:
cast 206, resolved 204, **in 133 games (66%)**, 1.49 copies per deck. It is
`{2}` and colorless, which is why the number is that high and why the fixture
is worth registering: **CR 704.5i fires 4 times in 400 unforced `stress`
games** — three Probes bolted to zero, and one Merfolk Thaumaturgist that
Cytoshape turned into a copy of a Probe and which died on the spot, because
CR 707.2 does not copy counters. That state-based action had measured 0 at
every game count since it was written.

**Re-recorded 2026-09-08 for the CR 704.5p fix** (`codebase-state.md` item 82).
No card and no pool change — a bug fix and, riding with it, the largest engine
speed-up the project has measured. **Every row that moved is the engine's.**

The bug is one sentence of CR 704.5p that was never implemented (an Equipment
that *becomes* a creature stayed attached). The speed-up is unrelated to it and
was found while fixing it: both attachment sweeps asked their `has_subtype`
questions *before* reading `attached_to`, so three characteristics frames were
computed for every permanent on the battlefield, every state-based-action
check, to answer a question about the handful that were attached. Reading the
field first is the whole change.

| | main | fixed |
|---|---:|---:|
| Memo hits, `performance` (200 games) | 99,530 | **62,215** (−37.5%) |
| Memo hits, `stress` | 97,783 | **61,424** (−37.2%) |
| CPU/game median (200 games, ×3) | 16.09 ms | **14.29 ms** (−11.2%) |
| ms / 1,000 walks | 42.57 | 37.70 (−11.4%) |
| Layer walks / frames | 378 / 4,504 | 379 / 4,510 |

**Read `ms/1,000 queries` carefully here: it rises 41.8%, and that is the
speed-up rather than a regression.** Queries are walks plus memo hits, so a
37% fall in memo hits shrinks the denominator faster than the numerator falls.
This is the case §3.1 warns about — "fewer questions walked" is a different
finding from "the walk got slower" — and it is the first time the project has
produced it. CPU/game and memo hits are the rows to read.

One behavioural row moves, and it is the bug: total damage 56.6 → 56.5 per
`performance` game, which is an equipped Bonesplitter detaching under March of
the Machines and no longer granting +2/+0. Zero errors and zero panics on both
pools; three shell runs at one seed identical outside the timing lines.

| | performance (73 cards) | stress (94 cards) |
|---|---|---|
| P0 / P1 | 28 (56.0%) / 22 (44.0%) | 25 (50.0%) / 25 (50.0%) |
| Avg turns | 28.9 | 28.2 |
| Spells cast | 22.3 | 22.6 |
| Lands played | 17.5 | 17.0 |
| Combat w/ atk | 9.9 | 10.1 |
| Creatures died | 6.6 | 4.5 |
| Damage events | 21.7 | 22.7 |
| Total damage | 59.3 | 58.6 |
| Life changes | 14.3 | 14.8 |
| **Layer walks** | **371** | **434** |
| **Board walks** | **235** | **251** |
| **Memo hits** | **55,610** | **57,618** |
| **Layer frames** | **4,267** | **4,547** |
| **Frames/walk** | **11.50** | **10.48** |
| **Dependency checks** | **10** | **42** |
| **Replacement gathers** | **475** | **485** |
| **Restriction queries** | **477** | **487** |

**Re-recorded 2026-09-08 for CM-3** (lock-in's payment side;
`cost-architecture.md`). One new card in `performance` — **Bone Splinters**,
72 → 73 — and six in `stress` (Bone Splinters, Altar's Reap, Thunderscape
Familiar, Krark-Clan Ironworks, Foundry Inspector, Mind Stone; 88 → 94).

**`cost-architecture.md` §6 said CM-3 "opens no new path a pooled card would
measure". The A/B says the first half and disproves the second.** The middle
arm — CM-3's engine with all five cards registered and the *old* pool — is
`IDENTICAL` to `main` on `performance` at 200 games, so the payment order,
the plan/pay split, the mandatory-cost announcement and the castability gate
cost the pool nothing and change no seeded stream. But `Cost::Sacrifice`
*is* a new engine path, and no card in the 72 could reach it: that is the
`PERFORMANCE_POOL` doc's own failure mode, "a gated subsystem no card in the
pool could open", and its rule is that a phase which opens a path adds one
card deliberately. So the pool gains one and §6's second clause was wrong.

The pooled card opens four things at once — the first non-mana cost paid
through `pay_costs`, the first mandatory additional cost (CR 118.8b), the
first castability answer that turns on something other than the mana cost,
and the first payment prompt that is not an allocation. The other five stay
registered and out: the Familiar and the Inspector open the path Thalia
already opens, and the Ironworks pair's window is CM-4's to measure once the
window stops closing early.

**Which card is a separate question from which path, and it was measured.**
Altar's Reap was pooled first, because CR 601.2h's example is written on it.
It costs **+20.2%** CPU/game, and it draws two cards, so the games it makes
are bigger. Bone Splinters opens the identical set of paths, sacrifices the
same way, and destroys a creature instead of drawing two: **+13.8%** in the
same sitting, +11.9% in a second. Altar's Reap stays registered — its tests
are the rule's — and the pool carries Bone Splinters.

### 3.1a What a pooled card costs is mostly the *slot*, measured 2026-09-08

The obvious reading of the paragraph above is that Altar's Reap's card draw is
the cost and a leaner card avoids it. **Half right, and the other half is the
more useful number.** A third arm settles it: `Cobbled Wings` — already
registered, opening *no new engine path at all*, since Bonesplitter is pooled
and equip is the same code — as the 73rd card instead.

| 73rd card | opens a new path | CPU/game vs `main` | ms / 1,000 queries |
|---|---|---:|---:|
| *(none — 72)* | — | +0.0% | 0.154 |
| Cobbled Wings (inert control) | no | **+14.0%** | 0.165 |
| Bone Splinters | yes | **+11.9%** | 0.158 |
| Altar's Reap | yes | +20.2% (prior sitting) | 0.161 |

**A card that does nothing new costs as much as Bone Splinters does.** So
~12–14% is what *a pool slot* costs, not what a mechanic costs: a 73rd
playable card changes deck composition, boards get bigger, and the layer walk
covers more objects per walk (frames 3,998 → 4,542 for the inert control,
which introduces no rows of its own). Only the surcharge above that line is
attributable to a card, and Altar's Reap's ~6 points is one; Bone Splinters is
indistinguishable from the control.

Three things follow, and they are what to quote the next time this comes up:

- **Choosing a leaner card is worth doing and worth about 6 points.** Between
  two cards that open the same path, take the cheaper board. Past that there is
  nothing to optimise: the slot is the cost.
- **This is not an engine regression and no engine work removes it.**
  ms/1,000 queries — the cost of a unit of work rather than of a game — moves
  2.8% for Bone Splinters and 7.2% for a card with no mechanic, both inside
  the sitting's 2–6% spread. The games got bigger; nothing got slower. Every
  CM phase's middle arm has been byte-identical to `main`.
- **The growth is the price of representativeness, and it is bounded by how
  often a phase opens a genuinely new path** — three times across CM-1, CM-2
  and CM-3. A pool that stopped growing would go back to measuring a shrinking
  fraction of the engine, which is the failure the freeze was lifted for.

**And the A/B sitting is not the development bottleneck it feels like**:
three arms, both pools, counters, fixture rows and three interleaved timing
rounds is **32 seconds** of wall clock (2026-09-08). What costs minutes is
building one release binary per arm and orchestrating them, which is
`--rounds`-independent. If a sitting ever does need to be cheaper, `--rounds 2`
or `--games 100` halves the timing block at the price of a wider spread; that
knob is there and has not been needed.

Reachability, 200 games with Bone Splinters forced into every `performance`
deck: cast 193, resolved 110, in 84 games (42%), **1.58 copies per deck**.
Casts and not resolutions is the number that matters here — the sacrifice is
paid at CR 601.2h whether or not the spell later resolves — and 193 against
Altar's Reap's 223 is 87% of the payment-path exercise for two-thirds of the
cost. Zero errors, zero panics and zero `Uncast resolved` in every arm on both
pools, which is the statement that matters most for a new payment arm.

| | performance (73 cards) | stress (94 cards) |
|---|---|---|
| P0 / P1 | 28 (56.0%) / 22 (44.0%) | 26 (52.0%) / 24 (48.0%) |
| Avg turns | 28.9 | 28.1 |
| Spells cast | 22.3 | 22.5 |
| Lands played | 17.5 | 16.9 |
| Combat w/ atk | 9.9 | 10.1 |
| Creatures died | 6.6 | 4.5 |
| Damage events | 21.7 | 22.7 |
| Total damage | 59.4 | 58.8 |
| Life changes | 14.3 | 14.8 |
| **Layer walks** | **371** | **431** |
| **Board walks** | **235** | **248** |
| **Memo hits** | **88,901** | **89,949** |
| **Layer frames** | **4,265** | **4,445** |
| **Frames/walk** | **11.49** | **10.32** |
| **Dependency checks** | **10** | **38** |
| **Replacement gathers** | **475** | **481** |
| **Restriction queries** | **477** | **483** |

**Re-recorded 2026-09-07 for CM-2** (the spell's own cost abilities;
`cost-architecture.md`). One new card in `performance` — Myr Enforcer, 71 → 72
— and two in `stress` (Myr Enforcer and Frogmite; 86 → 88). The middle arm —
CM-2's engine, both cards registered, the *old* `PERFORMANCE_POOL` — is
`IDENTICAL` to `main` on `performance` outside the timing block, so every
movement below is the pool's.

**It was not identical on the first run, and that is the whole reason the arm
exists.** +5 layer walks and +5 layer frames per 200 games, with every gameplay
counter unchanged — five non-member frames computed and thrown away. The cause:
source 2's gate asked "does this card print a cost ability", which is true of a
**Thalia in hand**, so her frame was computed at every castability preview and
then refused because her subject is other spells. The gate now asks the
subject. Nobody would have found five walks by reading the diff, and nobody
needed to.

Timing, 200 games, three interleaved rounds: CPU/game 16.63 ms `main` → 16.50
ms registered (−0.8%, inside the sitting's ~2–6% spread) → 15.01 ms pooled;
`deterministic` yes in all three arms, and three shell runs at one seed match
line for line on both pools. **The pooled column is a re-record, not a
speed-up**: never A/B a number across a pool change.

Reachability, 200 games: Myr Enforcer cast 167, resolved 166, in 113
`performance` games (56%), **1.74 copies per deck** — so the board where one
Enforcer counts the one already on the battlefield is routine rather than
contrived. `stress` with Trinisphere forced beside it: 158 / 157 in 108 games
(54%) and 193 / 192 in 136 games (68%), ~1.5 copies per deck each, which is
affinity's reduction and a direct-total effect meeting on one spell.

| | performance (72 cards) | stress (88 cards) |
|---|---|---|
| P0 / P1 | 27 (54.0%) / 23 (46.0%) | 24 (48.0%) / 26 (52.0%) |
| Avg turns | 28.4 | 30.0 |
| Spells cast | 21.5 | 22.9 |
| Lands played | 17.3 | 17.7 |
| Combat w/ atk | 9.3 | 10.5 |
| Creatures died | 6.3 | 4.2 |
| Damage events | 20.3 | 23.7 |
| Total damage | 47.6 | 59.6 |
| Life changes | 13.5 | 15.2 |
| **Layer walks** | **352** | **433** |
| **Board walks** | **220** | **254** |
| **Memo hits** | **80,262** | **99,787** |
| **Layer frames** | **3,602** | **4,734** |
| **Frames/walk** | **10.24** | **10.94** |
| **Dependency checks** | **11** | **73** |
| **Replacement gathers** | **449** | **527** |
| **Restriction queries** | **451** | **530** |

**Re-recorded 2026-09-07 for CM-1** (cost modification; `cost-architecture.md`).
One new card in `performance` — Thalia, Guardian of Thraben, 70 → 71 — and
three in `stress` (Thalia, Goblin Electromancer, Trinisphere; 83 → 86). **Every
movement below is the pool's, and this time that was checked by construction
rather than argued**: a third arm, the CM-1 engine with the three cards
registered but the *old* `PERFORMANCE_POOL`, reproduces `main`'s 200-game
`performance` run byte for byte outside the timing block (`fuzz_ab.py`:
`unpooled vs main outside Timing: IDENTICAL`), because a cost pipeline gated on
an empty source set is not there; on `stress` that arm and the pooled arm are
identical to each other, so pooling Thalia moved `performance` and nothing else.
Timing, 200 games, three interleaved rounds: CPU/game 15.67 → 15.70 ms
(+0.2%), ms per 1,000 walks 46.2 → 43.0, deterministic in all three arms.

Reachability, 200 games (`--require`, which since this phase re-joins a card
name that contains its own separator — the flag split "Thalia, Guardian of
Thraben" into two names nobody had registered): Thalia cast 210, resolved 210,
in 131 `performance` games (66%), 1.66 copies per deck; with Humility forced
beside her, Thalia in 138 games (69%) and Humility in 105 (52%), which is the
stripped-source path in a measured game. `stress`, Goblin Electromancer and
Trinisphere forced: 180 cast / 178 resolved in 126 games (63%) and 193 / 191 in
131 games (66%), ~1.5 copies per deck each.

| | performance (71 cards) | stress (86 cards) |
|---|---|---|
| P0 / P1 | 32 (64.0%) / 18 (36.0%) | 26 (52.0%) / 24 (48.0%) |
| Avg turns | 29.3 | 31.4 |
| Spells cast | 22.1 | 23.7 |
| Lands played | 17.3 | 18.4 |
| Combat w/ atk | 10.4 | 11.1 |
| Creatures died | 6.4 | 5.6 |
| Damage events | 21.4 | 25.3 |
| Total damage | 56.1 | 67.4 |
| Life changes | 14.7 | 15.8 |
| **Layer walks** | **363** | **467** |
| **Board walks** | **235** | **270** |
| **Memo hits** | **91,298** | **105,142** |
| **Layer frames** | **4,253** | **5,021** |
| **Frames/walk** | **11.70** | **10.76** |
| **Dependency checks** | **14** | **114** |
| **Replacement gathers** | **479** | **549** |
| **Restriction queries** | **482** | **552** |

**Re-recorded 2026-09-06 for LI-3** (conditional statics;
`layers-architecture.md` §13b). One new card in `performance` — Kird Ape,
69 → 70 — and none in `stress`, and no new row. **Every movement below is
the pool's**: with the registry and pools unchanged, LI-3's engine
reproduces LI-2's table byte for byte on both pools, at 50 games and at
200 (the middle arm of the three-arm table below), because no *registered*
card's static ability had a condition before Kird Ape and the new branch
in the existence check therefore never ran.

| | performance (70 cards) | stress (81 cards) |
|---|---|---|
| P0 / P1 | 28 (56.0%) / 22 (44.0%) | 27 (54.0%) / 23 (46.0%) |
| Avg turns | 29.3 | 30.3 |
| Spells cast | 22.9 | 23.2 |
| Lands played | 17.7 | 17.7 |
| Combat w/ atk | 10.0 | 9.8 |
| Creatures died | 6.8 | 5.1 |
| Damage events | 22.5 | 22.3 |
| Total damage | 57.2 | 57.8 |
| Life changes | 15.1 | 14.5 |
| **Layer walks** | **321** | **361** |
| **Board walks** | **232** | **269** |
| **Memo hits** | **87,860** | **102,836** |
| **Layer frames** | **4,074** | **4,975** |
| **Frames/walk** | **12.70** | **13.79** |
| **Dependency checks** | **21** | **44** |
| **Replacement gathers** | **476** | **522** |
| **Restriction queries** | **479** | **524** |

**Three arms again (2026-09-06, LI-3).** `plans/fuzz_ab.py`, one sitting:
`main` at 9011d42 (A), LI-3's engine with the registry and both pools
unchanged (B), and LI-3 as shipped (C).

| | A: main | B: engine, pools unchanged | C: LI-3 |
|---|---|---|---|
| performance / stress, 200 games, outside `=== Timing ===` | — | **identical** | differs — pool |
| performance layer walks / board walks (50 games) | 334 / 241 | 334 / 241 | 321 / 232 |
| performance frames, frames/walk (50 games) | 4,296, 12.85 | 4,296, 12.85 | 4,074, 12.70 |
| performance dependency checks (50 games) | 23 | 23 | 21 |
| performance CPU/game median (200 games, ×3) | 15.72 ms | 15.89 ms (+1.1%) | 16.01 ms (+1.8%) |
| performance ms / 1,000 questions (walks + hits) | 0.163 | 0.164 (+1.1%) | 0.162 (−0.2%) |
| performance CPU/game p99 median | 45.36 ms | 45.68 ms | 70.31 ms |
| stress dependency checks (200 games) | 87 | 87 | 72 |

**B is identical to A this time, not "identical the new row aside".**
Every counter, every behavioural row and every cost row matches at 50 and
at 200 games on both pools; the three serial timing rounds are identical
line for line outside `=== Timing ===`; and on 40-game `--dump-events`
streams with the id masks applied, the whole stream is byte-identical on
both pools — 0 of 40 games differ. That is what a conditional-existence
clause predicts for a pool with no conditional card: `Effect::Conditional`
is an arm no registered ability's body reaches, so `condition::holds` is
never called and `condition_reads` adds no channel. The claim the A/B can
make is therefore narrow and exact — **the change is inert until a
conditional card is in the pool** — and every row that moves in C is Kird
Ape's.

Then C. 40 of 40 games differ on each pool, the first divergence in
`performance` being event 18, `Keldon Warlord ... Library -> Hand` against
`Kird Ape ... Library -> Hand`: the registry's sorted name list grew by
one, so `random_deck` draws different cards from the same seeded stream.
Nothing in those diffs is the engine's. The p99 column is the one to read
carefully — 45.36 → 70.31 ms is a *different set of games*, not a slower
engine, since B's p99 sits on A's; CPU/game median moves +1.8%, inside the
sitting's spread, and ms per 1,000 questions is flat to slightly down.

**Re-recorded 2026-09-06 for LI-2** (CR 613.8a/b/c, the dependency loop;
`layers-architecture.md` §13b). One new card in `performance` — Urborg,
Tomb of Yawgmoth, 68 → 69 — and three in `stress` — Urborg, Opalescence,
Ashaya, Soul of the Wild, 78 → 81 — and a new bold row, **`Dependency
checks`**: the CR 613.8a hypotheticals a game ran, which are the pairs the
static channel check could not settle. **Every movement below is the
pool's**: with the registry and pools unchanged, LI-2's engine reproduces
LI-1's table row for row on both pools (the middle arm of the three-arm
table), so what moved is Urborg dropping into `performance` decks and, in
`stress`, three new names in the list `random_deck` draws from — every
stress game's deck changed, and that column is not comparable to LI-1's
beyond the fact that the engine did not move it.

| | performance (69 cards) | stress (81 cards) |
|---|---|---|
| P0 / P1 | 26 (52.0%) / 24 (48.0%) | 30 (60.0%) / 20 (40.0%) |
| Avg turns | 31.2 | 28.5 |
| Spells cast | 23.9 | 21.7 |
| Lands played | 18.4 | 17.4 |
| Combat w/ atk | 11.0 | 9.6 |
| Creatures died | 7.2 | 4.1 |
| Damage events | 23.7 | 20.8 |
| Total damage | 58.0 | 54.6 |
| Life changes | 16.6 | 14.1 |
| **Layer walks** | **334** | **334** |
| **Board walks** | **241** | **247** |
| **Memo hits** | **95,297** | **93,311** |
| **Layer frames** | **4,296** | **4,452** |
| **Frames/walk** | **12.85** | **13.34** |
| **Dependency checks** | **23** | **63** |
| **Replacement gathers** | **513** | **483** |
| **Restriction queries** | **516** | **486** |

**Three arms, and the middle one is `main` (2026-09-06, LI-2).**
`plans/fuzz_ab.py`, one sitting: `main` at a6f2ed8 (A), LI-2's engine with
the registry and pools unchanged (B), and LI-2 as shipped (C).

| | A: main | B: engine, pools unchanged | C: LI-2 |
|---|---|---|---|
| performance, 200 games, outside `=== Timing ===` | — | identical (the new row aside) | differs — pool |
| performance layer walks / board walks (50 games) | 328 / 236 | 328 / 236 | 334 / 241 |
| performance frames, frames/walk (50 games) | 4,289, 13.08 | 4,289, 13.08 | 4,296, 12.85 |
| performance dependency checks (50 games) | — | 13 | 23 |
| performance CPU/game median (200 games, ×3) | 15.42 ms | 15.89 ms (+3.0%) | 15.72 ms (+1.9%) |
| performance ms / 1,000 questions (walks + hits) | 0.155 | 0.160 (+3.0%) | 0.163 (+4.8%) |
| performance CPU/game p99 median | 48.12 ms | 49.25 ms | 45.45 ms |
| stress, 200 games | — | identical (the new row aside) | differs — pool |
| stress dependency checks (200 games) | — | 7 | 87 |

Read B first, because it is the finding. **The engine change alone changes
no game in either pool**: every counter and every behavioural row matches
A at 50 and at 200 games, the three serial timing rounds are identical
line for line outside `=== Timing ===`, and on 40-game `--dump-events`
streams with the id masks applied, 0 of 40 games differ on `performance`
and 0 of 40 on `stress`. That is CR 613.8's prediction for this pool: its
only dependency-shaped pairs are Humility beside a creature's static
ability, and the dependency's answer there was already timestamp order's
in both directions (LI-1's flipped pin). B's 8 hypotheticals per game at
200 games are exactly those pairs, each confirming a dependency that
changes nothing. (`fuzz_ab.py` prints "differ" for B against A because the
new counter row is a new line; the raw outputs under `--out` minus that
line are what "identical" means here.)

Then C. 29 of 40 `performance` games and 40 of 40 `stress` games differ
from A, every one first at a `Library -> Hand` draw event: the registry's
sorted name list changed, so `random_deck` draws different cards from the
same seeded stream. Nothing in those diffs is the engine's. The cost rows
move with the pool too — `Dependency checks` 13 → 23 on `performance` is
Blood Moon meeting Urborg — and CPU/game is flat inside the sitting's
spread: B +3.0% and C +1.9% against A, with round 3 reading B *faster*
than A. The loop's fast path is why: a layer whose applications are
pairwise independent under the channel check costs N² bit-ands and no
hypothetical, which is every layer of every board that has no
dependency-shaped card.

**How to read `Dependency checks` from now on.** It is the CR 613.8 loop's
slow path — pairs the static check could not settle, each a frame clone
per member the other application reaches, applied and taken back. Zero
means every pair in every layer was settled statically. Read it beside
`Board walks`: checks per board walk is how many pairs per pass reached
the expensive half, and a rise against unchanged board walks means a
dependency-shaped card started meeting another more often.

**Re-recorded 2026-09-06 for LI-1** (the board-wide sequential pass;
`layers-architecture.md` §13b). No new card and no pool change — the
consumer, Humility beside Citanul Hierophants, was already in both pools —
so for once **every row is the engine's**, and the table gains a row,
`Board walks`: the layer walks that computed the whole working set at once.
Since LI-1 a miss for a permanent walks the whole board and fills the memo
for every member, so `Layer walks` is the number of *boards* computed plus
the walks of objects no row can reach, and `Frames/walk` reads near the
board's size.

| | performance (68 cards) | stress (78 cards) |
|---|---|---|
| P0 / P1 | 29 (58.0%) / 21 (42.0%) | 31 (62.0%) / 19 (38.0%) |
| Avg turns | 30.7 | 33.1 |
| Spells cast | 23.4 | 24.3 |
| Lands played | 18.3 | 18.9 |
| Combat w/ atk | 10.1 | 11.6 |
| Creatures died | 6.6 | 4.0 |
| Damage events | 21.8 | 25.6 |
| Total damage | 53.6 | 60.1 |
| Life changes | 15.7 | 17.4 |
| **Layer walks** | **328** | **382** |
| **Board walks** | **236** | **286** |
| **Memo hits** | **95,005** | **122,108** |
| **Layer frames** | **4,289** | **5,682** |
| **Frames/walk** | **13.08** | **14.88** |
| **Replacement gathers** | **505** | **602** |
| **Restriction queries** | **507** | **604** |

**Two arms, and the second legitimately differs from `main` (2026-09-06,
LI-1).** `plans/fuzz_ab.py`, one sitting: `main` at 650633f (A) and LI-1
(B). There is no "engine, pool unchanged" arm distinct from the shipped one,
because the pool did not change; and B is not A's stream, because the pooled
board's answer did — a creature under Humility no longer taps for the
Hierophants' {G}.

| | A: main | B: LI-1 |
|---|---|---|
| performance, 200 games, outside `=== Timing ===` | — | differs |
| performance layer walks / board walks (50 games) | 2,425 / — | 328 / 236 |
| performance frames, frames/walk (50 games) | 3,755, 1.55 | 4,289, 13.08 |
| performance CPU/game median (200 games, ×3) | 14.56 ms | 14.81 ms (+1.7%) |
| performance ms / 1,000 questions (walks + hits) | 0.146 | 0.149 (+2.1%) |
| performance CPU/game p99 median | 48.28 ms | 46.58 ms |
| stress, 200 games | — | differs |

Read the divergence first, because it is the finding. On 40-game
`--dump-events` streams with the id masks applied, **one game in forty
differs on each pool** — `performance` game 38, `stress` game 20 — and in
both, Humility and Citanul Hierophants had entered the battlefield before
the first divergent event, which is a choice made by index (a mana source
tapped for a payment; a blocker) from a list in which a creature under
Humility no longer offers the granted ability. Every other game is
byte-identical to `main`'s. The behavioural rows move by that one game per
pool: `performance` by a tenth of a turn, `stress` by more because its game
20 diverged early (event 521 of 814) and ran to 1,297 events.

Then the cost rows, which are the pass's shape rather than its price. Layer
walks fell 7× because one board walk fills the memo for every member where
each member used to miss on its own; frames rose 14% because a pass builds one frame
per member where a walk built 1.55; the two together are the +1.7% of
CPU/game and the +2.1% per question, both inside the sitting's spread
(round 1 read +0.5%, round 2 +4.7%, round 3 +1.7%). The look-ahead's cost —
a pass per entry where it was one walk — is in there and did not show;
`layers-architecture.md` §13b names the two answer-preserving levers if a
later board makes it show.

**The `main` arm has to be built at the commit the worktree is synced to.**
The first sitting compared against a `fuzz_games.exe` built the day before
#102's last commits, and every game differed from its first draw because the
decks did. `git worktree list` says where the source is; only a
`cargo build --release --bin fuzz_games` in that worktree says where the
binary is.

**How to read `Board walks` from now on.** A layer walk is a board walk or
the walk of an object no row can reach (`board::membership`); board walks ×
the working set is the bulk of `Layer frames`. A board-walk count that rises
against unchanged layer walks means the engine started asking about
permanents at more epochs; frames rising against unchanged board walks means
the boards got bigger.

**Re-recorded 2026-09-06 for LH-2** (CR 613.7e and Equip;
`layers-architecture.md` §13a). Two new cards: Bonesplitter in both pools —
the first Equipment, the first `Primitive::Attach` / `GameAction::Attach`,
and the first activation restriction — and Cobbled Wings in `stress` only,
since it opens no path Bonesplitter does not. That moves `performance` from
67 cards to 68 and `stress` from 76 to 78. **The rows are the pool's and a
bugfix's, not the walk's**: the four arms below say which.

| | performance (68 cards) | stress (78 cards) |
|---|---|---|
| P0 / P1 | 29 (58.0%) / 21 (42.0%) | 31 (62.0%) / 19 (38.0%) |
| Avg turns | 30.8 | 32.3 |
| Spells cast | 23.5 | 23.7 |
| Lands played | 18.3 | 18.6 |
| Combat w/ atk | 10.1 | 11.4 |
| Creatures died | 6.6 | 4.0 |
| Damage events | 21.8 | 25.1 |
| Total damage | 53.6 | 59.1 |
| Life changes | 15.7 | 17.2 |
| **Layer walks** | **2,425** | **3,384** |
| **Memo hits** | **93,215** | **113,452** |
| **Layer frames** | **3,755** | **4,629** |
| **Frames/walk** | **1.55** | **1.37** |
| **Replacement gathers** | **506** | **579** |
| **Restriction queries** | **508** | **581** |

**Four arms this time, because the consumer found a bug (2026-09-06,
LH-2).** `plans/fuzz_ab.py`, one sitting: `main` (A); LH-2's engine with the
`activate_ability` allocation fix reverted and both new cards unregistered
(B, "clean"); the engine as shipped, both registered and Bonesplitter not
pooled (B′); and LH-2 shipped (C). B is the "engine, pool unchanged" arm the
protocol asks for. B′ exists because the fix — an activated ability with a
generic pip had never been payable, so it was blacklisted at every
activation — changes what Chainbreaker, a pooled card, does in a game.

| | A: main | B: clean engine | B′: engine + fix | C: shipped |
|---|---|---|---|---|
| performance, 200 games, outside `=== Timing ===` | — | **A's, but `Memo hits` +4** | differs | differs |
| performance walks (50 games) | 2,421 | 2,421 | 2,543 | 2,425 |
| performance frames/walk | 1.44 | 1.44 | 1.43 | 1.55 |
| performance CPU/game median (200 games, ×3) | 13.16 ms | 13.23 ms (+0.5%) | 13.65 ms (+3.7%) | 14.92 ms (+13.4%) |
| performance ms / 1,000 walks | 5.454 | 5.483 (+0.5%) | 5.695 (+4.4%) | 5.637 (+3.4%) |
| stress, 200 games | — | A's, but `Memo hits` +3 | **identical to C** | — |

Read B against A first. Its event stream *is* `main`'s — 40-game dumps
identical after the id masks, and the sweeps keying on a timestamp CR 613.7e
now reassigns moved no pick in 200 games — and the extra memo hits are the
new `can_pay_costs` pre-check in `activate_ability` asking cached questions.
The walk itself is `main`'s code: a re-stamp at attach time
(`retime_static_rows`) costs one registry pass per equip, not a per-frame
sort, and B's +0.5% is inside the sitting's own noise (round 2 had B faster
than A). B′ against B is Chainbreaker's ability resolving at all (85 times
per 40 games, from 0): more stack, more resolutions. C against B′ is the
card: an Equipment on the battlefield in 140 of 200 games, whose `Host` row
walks its source for the existence check. That is the frames/walk
1.43 → 1.55 and the +13.4% of CPU/game, of which +3.4% is per walk — the
shape LH-1 measured for Holy Strength at 1.39 → 1.44, on a card cast about
three times as often because it is a colorless {1}. The first version of
this PR read the rows' timestamps live in the walk instead, and the same
board then cost +9.5% per 1,000 walks; §13a records why that shape was
replaced.

**Re-recorded 2026-09-04 for LH-1** (the Aura host becomes addressable;
`layers-architecture.md` §13a). One new card, Holy Strength, in both pools —
the first `ObjectSet::Host` row, and the first spell whose target
is its enchant ability rather than a spell ability — which moves `performance`
from 66 cards to 67 and `stress` from 75 to 76. **Every row here is the pool's
and none is the engine's**, measured the way RC-5 measured it, below.

| | performance (67 cards) | stress (76 cards) |
|---|---|---|
| P0 / P1 | 30 (60.0%) / 20 (40.0%) | 32 (64.0%) / 18 (36.0%) |
| Avg turns | 31.9 | 28.3 |
| Spells cast | 24.6 | 21.1 |
| Lands played | 19.0 | 17.1 |
| Combat w/ atk | 11.7 | 10.1 |
| Creatures died | 7.7 | 3.4 |
| Damage events | 26.0 | 22.3 |
| Total damage | 66.2 | 56.1 |
| Life changes | 18.0 | 15.0 |
| **Layer walks** | **2,421** | **1,962** |
| **Memo hits** | **94,202** | **75,607** |
| **Layer frames** | **3,496** | **2,697** |
| **Frames/walk** | **1.44** | **1.37** |
| **Replacement gathers** | **527** | **452** |
| **Restriction queries** | **530** | **454** |

**The engine's share is zero again, by the same three-arm protocol
(2026-09-04, LH-1).** `plans/fuzz_ab.py`, one sitting: `main` (A), LH-1's
engine with `PERFORMANCE_POOL` exactly as `main` had it (B), and LH-1 shipped
(C).

| | A: main | B: engine, pool unchanged | C: shipped |
|---|---|---|---|
| performance, 200 games, outside `=== Timing ===` | — | **byte-identical to A** | differs |
| performance walks (50 games) | 2,550 | 2,550 | 2,421 |
| performance frames/walk | 1.39 | 1.39 | 1.44 |
| performance CPU/game median (200 games, ×3) | 12.84 ms | 12.78 ms (−0.5%) | 12.15 ms (−5.4%) |
| performance ms / 1,000 walks | 5.116 | 5.092 (−0.5%) | 5.035 (−1.6%) |
| stress, 200 games | — | **identical to C** | — |

Read as RC-5's was read. B against A is byte-identical on `performance`, so
the new `effect_applies_to` arm, the `StackEntry` field and the recipient
helper cost the pool nothing when no card reaches them; B against C is
identical on `stress`, because a registered card is in that pool whether or
not it joined the measured one. **The shipped column's −5.4% is the game, not
the walk**: a +1/+2 Aura in roughly a third of decks ends games sooner (33.3 →
31.8 turns over 200 games), so fewer walks happen, while `ms / 1,000 walks`
moves −1.6% — inside the sitting's spread, and not a finding. `Frames/walk`
rises on `performance` (1.39 → 1.44) for the reason RC-5 gave for Master
Biomancer: a row scoped to one host puts a sub-frame under its source. And
`stress` loses a death a game (4.4 → 3.4) because a creature wearing +1/+2
survives combats it used to lose — the one behavioural row LH-1 moves on its
own.

*Previous values, 2026-09-03 (performance 66, stress 75 — RC-5; reproduced to
the digit by this sitting's `main` arm, which is the check that the re-record
is the cards and not the machine): performance 27/23, 34.5 turns, 24.9 spells,
20.0 lands, 12.0 combats, 7.9 deaths, 24.3 damage events, 54.7 damage, 16.3
life changes, 2,550 walks / 102,077 memo hits / 3,555 frames / 1.39 per walk /
567 gathers / 570 queries; stress 28/22, 30.6, 22.3, 18.2, 10.2, 4.4, 24.0,
56.9, 17.0, 2,214 / 87,597 / 3,116 / 1.41 / 504 / 506. RC-5's own three-arm
A/B read engine +0.7% and shipped +1.0% CPU/game against its `main`, B
byte-identical to A on `performance` and to C on `stress` — the same partition
this sitting reproduces. Before that, 2026-09-03 (performance 64, stress 72 —
before RC-5's three cards; reproduced to the digit by RC-5's `main` arm): performance 28/22, 34.6
turns, 26.0 spells, 20.3 lands, 13.1 combats, 8.2 deaths, 26.7 damage events,
58.4 damage, 18.4 life changes, 2,663 walks / 105,963 memo hits / 3,818 frames /
1.43 per walk / 584 gathers / 585 queries; stress 24/26, 34.4, 25.3, 19.7, 11.6,
3.5, 25.6, 54.4, 17.5, 2,719 / 108,699 / 3,612 / 1.33 / 599 / 600. Before that,
2026-09-03 (performance 64, stress 72 — the Everywhere pool,
mana base and agent, before the epoch memo; every row but the three cost rows
is unchanged by it, and `Memo hits` did not exist): performance 108,626 walks
/ 161,827 frames / 1.49 per walk / 584 gathers / 585 queries; stress 111,418 /
152,428 / 1.37 / 599 / 600 — reproduced to the digit on `main` at 90692f7 in
the same sitting. Before that, 2026-09-03 (performance 63 → 64, stress 71 → 72
— the same PR, before the random agent learned to tap for the pip it owes):
performance
30/20, 36.0 turns, 22.2 spells, 20.6 lands, 11.2 combats, 5.2 deaths, 22.3
damage events, 50.8 damage, 16.5 life changes, 108,423 walks / 158,203 frames /
1.46 per walk / 650 gathers / 651 queries; stress 31/19, 36.6, 21.7, 20.7,
11.0, 3.2, 22.2, 48.2, 17.9, 114,839 / 148,874 / 1.30 / 694 / 696. Before
that, 2026-09-02 (pools unchanged at 63 / 71; a cast whose payment fails now
rewinds instead of resolving unpaid, 16c): performance 25/25, 30.6
turns, 26.4 spells, 19.2 lands, 11.8 combats, 6.7 deaths, 24.9 damage events,
50.9 damage, 16.8 life changes, 104,622 walks / 146,052 frames / 1.40 per walk /
588 gathers / 590 queries; stress 25/25, 30.8, 25.1, 18.8, 11.8, 5.6, 25.2,
58.9, 16.9, 100,674 / 137,318 / 1.36 / 578 / 582 — reproduced to the digit on
`main` at 6dedaf8 before the Everywhere re-record. Before that, 2026-09-02
(performance 62 → 63, stress 68 → 71; Cytoshape,
Mirrorweave and Mirrorform, CV-1): performance 23/27, 28.8 turns, 21.0 spells,
18.4 lands, 11.0 combats, 6.7 deaths, 24.2 damage events, 49.8 damage, 16.8 life
changes, 93,914 walks / 136,338 frames / 1.45 per walk / 531 gathers / 533
queries; stress 27/23, 28.3, 19.6, 17.6, 10.5, 4.4, 23.4, 55.3, 15.7, 88,252 /
117,612 / 1.33 / 514 / 517 — reproduced to the digit on `main` at 650a263
before the 16c re-record. Before that, 2026-09-02 (performance 60 → 61, Root
Maze, RC-3): performance
23/27, 31.7 turns, 23.0 spells, 19.8 lands, 12.4 combats, 7.8 deaths, 25.7 damage
events, 52.2 damage, 17.0 life changes, 108,632 walks / 135,449 frames / 1.25
per walk / 669 gathers / 670 queries; stress 30/20, 29.8, 21.8, 18.1, 11.6, 4.5,
25.8, 58.8, 16.5, 98,843 / 118,256 / 1.20 / 618 / 618. Before that, 2026-09-01
(performance 59 → 60, Battlegrowth and Adaptive
Shimmerer): performance 25/25, 30.4 turns, 22.1 spells, 19.1 lands, 11.9
combats, 7.6 deaths, 25.0 damage events, 52.3 damage, 17.0 life changes, 99,877
walks / 123,802 frames / 1.24 per walk / 626 gathers / 627 queries; stress 26/24,
29.6, 21.4, 18.1, 11.1, 4.7, 24.7, 57.4, 15.5, 93,245 / 108,422 / 1.16 / 600 /
601. Before that (performance 57 → 59, RC-2): performance 25/25,
31.8 turns, 22.8 spells, 19.7 lands, 12.7 combats, 8.6 deaths, 26.7 damage
events, 53.3 damage, 17.6 life changes, 108,902 walks / 135,893 frames / 1.25
per walk / 669 gathers / 670 queries; stress 27/23, 30.6, 21.9, 18.6, 12.1, 4.8,
27.5, 60.5, 17.3, 101,929 / 127,209 / 1.25 / 648 / 649. Before that (performance
55 → 57, RS-1): performance 29/21, 28.4 turns, 21.0 spells, 18.1 lands, 11.2
combats, 5.9 deaths, 22.8 damage events, 49.1 damage, 16.6 life changes; stress
28/22, 28.8, 20.9, 17.9, 12.1, 3.8, 25.5, 57.0, 19.2.*
