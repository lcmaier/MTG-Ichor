# Handoff — the name and comment sweep

**Opened 2026-12-03** in PR #336's review, when the owner scheduled it: "Let's
schedule this comment/name sweep plan between critical path items, don't want
to sidetrack right now, especially since the fix is in for future PRs (the
blind read)." The pilot landed in #341; this file is the plan for the rest,
and it is deleted, with `plans/name_sweep_coverage.py`, when the last sweep PR
lands or the owner stops it.

## Why

Almost every PR's review found names the owner could not read, and comments
that did not explain. Since #336's review round 1, every name a change adds or
renames is read blind before it is pushed (the `blind-reader` agent, run by
`/design-note`, `/pr-handover` and `/review-round`), so new code is covered.
The sweep is for the code written before that.

#337's review was the case for it. `NamedPlayers::FirstInstance`, written
before the blind read, cost the owner two rounds of explanation before round
3 renamed it `ReplacedEventsPlayer`. In the owner's words: "just another place
where the blind reader could have saved me, more evidence that it should be
codebase-wide". (Its reader, which picks the player by position, is item 351,
slotted elsewhere.)

## When

The pilot is the next PR after #340, ahead of `values-kept-past-the-resolution`'s
two builds (the owner, 2026-12-05, at #340's review: unclear names compound
in new code that references them). It was to follow step 5's last row and
the unit-test move; the move cuts test blocks out whole and is checked by
fingerprint, so renamed tests cost it nothing. `decision/`'s 22 types had
4,973 uses outside the folder that day, mostly tests, and each choice-kind
PR adds more.

**The whole sweep runs before the route goes on** (the owner, 2026-12-05,
at #341's merge): unclear names multiply in new code, so the sweep's PRs
come one after another, ahead of `values-kept-past-the-resolution`'s two
builds. The authoring words come first after `decision/`, since cards are
read next and the deck cards still to come are all written in them.

**Forecast: 17–22 PRs**, set at #341's close. Each unit's uses, counted by
grep, times the pilot's 0.046–0.064 lines touched per use, gives about
25.7k–35.5k lines in all, cut into the 1,500–2,500 band. Each sweep PR's
close estimates it again with its own ratio beside the pilot's; past 22
needs the owner's yes.

**Re-estimated at #342's close: about 25–33 PRs, past 22 with the owner's
yes** (#342's review, round 2). The renames alone came in below the pilot's
ratio: #342 touched about 1,700 lines against 2,050–2,850 estimated, about
0.038 a use. But the units in **Order** set the floor, one subsystem per
PR, so the 16–21 rename PRs still to come stand. The large-file splits add
up to 14 PRs of moved lines (`decision/ask.rs`'s first, a catch-up), fewer
where small splits share one, so about 6–10. The citation check adds a
reader per unit and few lines.

## The pilot

One subsystem: `decision/`, the questions clients are shown (the owner,
2026-12-04; `cards/authoring/` was the other candidate). It measures what the
rest is sized from: tokens per name read, the share of names renamed, lines
touched, and how long the owner's review of the rename table took.

## The method, each PR

- **Names**: each public name's call-site lines, or its declaration when it
  has no caller, read by `blind-reader` in large batches. A call costs about
  130k tokens however many names it reads, so batch. A name read wrong or
  unsure joins a rename table.
- **Comments**: only the first sentence of each public item's doc comment,
  read blind beside its name. A sentence that misleads is rewritten.
- The rename table goes to the owner before anything is renamed, **in chat,
  in full**, as well as in the PR body: every row with its old name, its new
  name, what the reader said of each (both are read, the new one in its own
  call), and a line or two of code with the new name in use (the owner,
  #342's locals table). The pilot's stop sent a summary and asked
  about "Row 10" by number. Then the renames go in as one commit with the
  table in its message
  (`plans/handoffs/process-pr.md` queues the rule).
- One subsystem per PR, inside the 1,500–2,500 band
  (`engineering-practices.md#sizing-a-phase`).

The recurring comment sweep (`engineering-practices.md#the-comment-sweep`, every
15–20 PRs) reads for comments a later change made stale: numbers, tenses and
history words. This one reads for whether a cold reader understands them, so a
sweep PR can run both over its subsystem.

## Order

By who reads the code: what clients see first (`decision/`, the question and
option types), then the authoring words (`cards/authoring/`), then engine
internals a subsystem at a time. The units, each a run of PRs in the order
the owner set on 2026-12-05:

1. the authoring words and test helpers (`cards/authoring/`,
   `cards/fixtures/`, `test_support.rs`), with `decision/`'s private
   functions, which the pilot did not read;
2. `types/effects.rs` (2–3 PRs);
3. trigger, replacement and the rest of `types/` (3–5);
4. events, then objects and oracle (2);
5. game state's core, then its records with `restrictions.rs` and `tally.rs`
   (3–4);
6. layers, with `state/continuous_effects.rs`, `layer_memo.rs` and
   `duration_registry.rs` (1);
7. the engine's top-level files, then replacement, triggers, combat, costs
   and restriction (2);
8. display words, scenario and the autopilots (1–2);
9. the dev GUI (2).

`plans/name_sweep_coverage.py` holds the map from file to unit and each
unit's state, inventories the names each has to read, and lists any file no
unit owns. Eight files the order above does not name sit with what they
are read beside: `cards/registry.rs`, `printings.rs`, `tokens.rs`,
`random_deck.rs`, `cards/mod.rs` and `bin/fuzz_games.rs` with the
autopilots, and `lib.rs` and `main.rs` with the engine's top-level files.

**Scope** (the owner, 2026-12-05): public names, private functions, and
each public item's first doc sentence. Out: card set functions, which are
named for their cards; `types/card_types.rs`, the CR's word lists; test
names; and helpers private to a test file.

**Added at #342's design stop** (the owner): each unit's locals and function
parameters, read with their function, and `decision/`'s with the authoring
unit, since the pilot did not read them. Tests' locals stay out: a test is
read whole, beside its board. And each function with one caller, inlined
unless its name says what its body would not at the call site.

**Added at #342's review, round 1** (the owner, 2026-12-05), work that
needs every file read, which the sweep is already doing:

- **Each unit's dead and over-exposed public functions.** A `pub fn` no
  other file names is deleted, or made private when its own file calls
  it. Authoring vocabulary with no card yet stays, since custom cards
  will use it. The authoring unit had none: `and_becomes_color` is
  vocabulary, and its two fixtures are reached through their names.
- **Each unit's CR citations, read against the rule they cite**, taken
  for every unit after the pilot (the owner, #342's review, round 2). A
  script pairs each citation with its comment and the cited rule's text,
  a general reader judges each, and every finding is checked against
  `tmnt.txt` before it is fixed. A citation of a rule that does not exist
  is a script's job, and #342 fixed the tree's three (CR 701.21b for
  701.21a). `decision/` was read with the authoring unit, so no unit
  swept before the pilot is behind.
  **The pilot, measured in #342:** 647 citations, a script pairing each with its
  rule's text and two general readers (200,116 and 173,436 tokens, about
  580 a citation). 30 were wrong (4.6%), each checked against `tmnt.txt`
  before it was fixed; the reader's notes held on all 30. Most cite the
  rule beside the right one (602.1b for 602.2b, 704.5n for 704.5m), and
  one doc said a delayed trigger is controlled by its recipient, which
  CR 603.7d–e do not allow and no card writes. The tree holds about 8,600
  citations, so at that rate about 400 are wrong.
- **The test helpers copied between test files**, with the layout entry
  below.
- **Each unit's files over 1,500 lines of their own code** (the owner,
  #342's review, round 2), split at the unit's start where the file holds
  more than one job: a split is its own PR of moved lines, read with
  `git diff --color-moved`, ahead of the unit's renames. The unit-test
  move does not do this: of the 19 files outside the card sets over 1,500
  lines on 2026-12-05, 14 stay over with their tests gone
  (`engine/resolve.rs` and `types/effects.rs` the largest).

Not taken: crashes (`expect`, `panic!`) in engine code, where the owner saw
no value, and the doc-link placeholders (held to the release cleanup,
`roadmap-v2.md`'s `names-and-hygiene-sweeps`).

## Measured 2026-12-02, to size the pilot from

`mtgsim/src`: about 4,300 functions, unit tests included, and 700 types in 269
files. `devgui/src`: about 390 functions and 97 types. Doc-comment lines: about
28,600 between them. In #336's round 1, the blind read renamed 4 of about 60
names the owner had already reviewed.

## The pilot, measured 2026-12-05 (`decision/`)

What the rest's shape is chosen from. The rename table itself is the pilot
PR's body.

- **Read.** 229 public items in `decision/`, plus about 40 fields of
  `DecisionKind`'s variants: about 270 names in two `blind-reader` calls. The
  215 doc first sentences took a third call; 14 items have no doc comment.
  The proposed names took two more calls, 35 names and then 9.
- **Tokens.** 139,951 and 132,673 for the names, about 1,000 a name;
  146,112 for the sentences, about 680 a sentence; 132,451 and 125,833 for the
  proposals. The cost is a floor per call, not a rate per name: 9 names cost
  126k and 35 cost 132k. So batch to the call, and put a round's reruns in one
  call. Five calls, about 677k tokens, for the subsystem.
- **Flagged.** About 40 of the 270 names (15%) read low, wrong, or impossible
  to tell from their twin. About 95 more read medium and right.
- **Renamed, as proposed.** 27 names in 17 rows, 10% of the names read. 14
  flagged names are kept: some are a word the codebase uses for the concept
  elsewhere, some follow a type outside the folder, and for some no candidate
  read better. Four more are the Context family's, out of the pilot. Of the
  first round's 31 candidates, 19 read medium or high and 12 low. Alternates
  in the same call fixed 3 of the 12, and a second round fixed 3 more.
- **Lines touched, measured at the sweep.** 1,266 lines of diff in 114
  files, against about 1,260 estimated by grep: 1,148 of Rust in 99 files
  (engine, tests and the dev GUI), of which 73 are the doc-sentence rewrites
  and 171 are row 15's field, and 118 of docs and research scripts.
- **Formats.** Six of the renames are `DecisionKind` variants, so they move the
  word written for a kind (`DecisionKind::as_str`): in the decision log, the
  trace's `choice`, and the event log's `NotAsked` lines, which
  `--dump-events` writes and an A/B compares. The trace also writes two
  fields with `{:?}`, so row 8 moved a refused answer's `rejected` text and
  rows 16 and 17 a replacement option's. The pilot's check found the first
  two only: `trace_sink_test` caught the `{:?}` fields and the pre-review the
  `NotAsked` lines. So a format check lists every caller of the renamed
  thing's text, `as_str` and `{:?}` alike, not the files it knows.
- **A doc line that records the past keeps its names; a plan's line takes
  the new ones.** Quoted output, a dated census or count, and an old shape in
  the past tense keep the name they were written under: 6 of the docs
  sweep's 64 lines. A plan's count is renamed with its name, since the build
  it plans will look for the new one (`mana-architecture.md`'s provenance
  sweep, whose 11 and 10 sites still hold; `backlog.md`'s tap-solver
  decorator).
- **Doc sentences.** 3 mislead outright: one sits on the wrong item, and two
  point at an item number the reader cannot follow. About 12 more say
  something the reader could not place.
- **The owner's review of the table:** about 8 minutes, the first pass. It
  sent back 3 of the 17 rows (3, 5 and 6) for new names, and asked about 3
  more (15–17). A sixth call, 126,756 tokens, read the new names, and a
  seventh, 129,164, the handover's, read the whole diff's. The handover's
  three questions added one sweep: one field name, `source`, on the eight
  cost and payment kinds, 212 lines in 39 files. An eighth call, 127,258
  tokens, read it right on seven of the eight kinds. It read
  `ManaAbilityWindow { source }` as the mana source, the word's other
  meaning in Magic, where a reader is already thinking about mana sources.
  The owner split the two meanings by prefix: the four payment kinds took
  `paying_for`, the cost event's word for the same object, and the mana
  window's locals took `mana_source`. A ninth call, 126,598 tokens, read
  `paying_for` right on all four, medium. It read the test locals low,
  since they hold an option list, so they became `offered`. And it read
  `source` on `ChooseXValue` low beside `paying_for`: the right object,
  but it could not see why one object has two names. A split by step
  costs that.
- **Two candidates for one name, read in one call, are not compared.** The
  reader takes the second as a copy of the first ("I can't tell it apart
  from item 7"). In the sixth call, where each pair sat side by side, it read
  all three seconds low. Read one candidate a call, or put the alternates in
  the next round's call.

## The authoring unit, measured 2026-12-05 (#342)

- **Read.** The unit's 427 public names and 24 private functions, with
  `decision/`'s 18 private functions, and 508 locals and parameters, in 15
  `blind-reader` calls: 2,080,019 tokens, about 139k a call, the same floor
  per call the pilot found. The citation pilot's two general readers took
  373,552 more.
- **Renamed for a wrong or unsure read.** 15 table rows, row 19's four
  names, and 8 locals: about 27 of some 980 names read, 3%, against the
  pilot's 10%. The authoring words were written later and read better.
  Five one-caller functions were folded in (rows 9 and 16).
- **Reshaped by the owner's design calls.** Subject-first (34 new names)
  and then a player's verb in its bare form (29 renamed again), which were
  not misreads but the spelling the owner chose for the words.
- **Lines.** About 1,750 inserted and 1,400 deleted against `main`, in
  about 175 files, under the 2,050–2,850 estimated.
- **The owner's review.** A design stop and two review rounds; the table
  came back with three rows for new names (7, 9 and 11), and each later
  table shows both reads and a line of code.

## Raised in review, waiting for the sweep

- **The "Context" family** (#338's review round 1, 2026-12-03). The owner asked
  to settle one suffix for "additional information" between `ChoiceMetadata`
  and the `*Context` types. Six types, and "Context" means three things today:
  a bundle carried alongside a call (`ActionContext`, `ResolutionContext`,
  `SpendContext`), the question a seat is sent (`DecisionContext`), and a
  moment (`FrameContext`, an enum of when held characteristics are from).
  `ChoiceMetadata`, the facts on a choose step's question, is a fourth kind.
  The answer proposed on the thread is to keep "Context" for the bundles and
  name the other three by what they hold, each read blind and the table
  approved before any rename. It crosses `engine/`, `decision/`, `oracle/` and
  `types/`, so it is a row of its own, not one subsystem's pilot.
- **Subject-first authoring words** (#338, the same round): landed in #342
  as the one spelling for the verbs a card prints after its subject
  (`each_opponent().sacrifice_all(…)`, `you().draw_cards(1)`, a
  `Chooser` trait for the choose steps). A player's verb is spelled as
  printed after "you", an object's with its -s (the owner, #342's review,
  round 1). Imperatives stay functions; damage waits on its source
  (`backlog.md`'s bite entry).
- **The test helpers' layout** (the owner, #342's design stop, 2026-12-05).
  `test_support.rs` is one file of 72 public functions in 12 sections; it
  splits into a `test_support/` module that re-exports them, so no call site
  moves, in a PR of its own read with `git diff --color-moved`. With it, the
  helpers a test file keeps for itself that share an authoring verb's name
  (`mill`, `scry`, `lose_life`, `gain_life`, `sacrifice`) take names saying
  they act on the board directly, so the two cannot be mistaken. And a
  helper that test files copy word for word moves into `test_support/`;
  copies that differ take names saying how.
