# Handoff — the process PR

**Opened 2026-11-13** on `process/ci-review-at-320`, as that PR emptied the
queue before it. This is the queue for the process PRs, the first of which
lands beside the CI review (`plans/spine-phase-audit.md#the-ci-review`) when a
merged PR's number crosses #340. Process changes wait here, a bug in a gate
being the one exception, so an engine PR carries none. A new gate or rule
raised in review joins it unless the owner says now. This queue outgrew one
PR, so it lands in the pieces below, and the last of them empties this file.

## Split across PRs (the owner, 2026-12-04)

Surveyed at #339's merge, the queue had grown past one PR, so it lands in
pieces. #340 took the CI review, every rule-text item, the three board
gates and `rust-version` following the pin. #341 was the name sweep's pilot
on `decision/` (`plans/handoffs/name-and-comment-sweep.md`), ahead of the
builds, since each choice-kind PR adds tests that ask in its types (the
owner, 2026-12-05, at #340's review). Next is the rest of the name sweep,
all of it, a unit at a time in the handoff's order: about 25–33 PRs
forecast at #342's close (the owner, 2026-12-05, at #341's merge: unclear
names multiply in new code; past 22 with the owner's yes at #342).
Then the two builds of
`values-kept-past-the-resolution`, the last of `choices`' rows; then the
choices hunt (`plans/spine-phase-audit.md#when-it-runs`); then
`fork-test-at-every-decision`, which closes step 5 (the owner, 2026-12-05,
at #340's review: the hunt reads the subsystem while it is fresh, and every
row after step 5 writes choice kinds the fork test guards). After them, one
PR at a time: the spec database after the phases, with the held-out draw
step 5's close brings due; the counting instruments (the
family residue and its check, the copy census, `similar_functions` reading
`mtgsim/tests`); the mechanical moves (`registry.rs`'s lints with the
unit-test move, then the ruling tests); the Oracle-text comparison. An
entry leaves this file when its PR lands.

## Decided, to build

**The first held-out draw from a fetch, at step 5's close.**
`plans/references/card-census/held_out_draw.py` has run on a made-up card file
only. The draw at #315 was read by hand and its needs were named and not filed:
emblems, populate, a target that is a player or a planeswalker, villainous
choice, and perhaps a spend restriction on {X}. The step 5 draw files what it
finds, and those five where they hold
(`plans/references/card-census/README.md#the-held-out-draws`).

**A general cleanup of files that outgrew their job** (the owner, at #330's
review, 2026-11-15), with the split's mechanical moves above. The first:
`cards/registry.rs` is 2,283 lines, about 970 of them 19 tests, most of those
lints run over every card (back-references, division totals, modal nodes,
player verbs, reads of a kept choice); they move to a module of their own,
each with a doc saying the card mistake it catches. The pass looks for the
others the same way: a file whose test module or helpers are larger than what
the file is for.

**Ruling tests beside their cards** (the owner, at #330's review,
2026-11-15), in a process or audit PR: one `mtgsim/tests/rulings.rs` with a
module per set file, mirroring `mtgsim/src/cards/sets/`, so a card's rulings
and their boards are read in one place (one file, since each file in
`mtgsim/tests/` builds as its own program). 270 `// RULING:` annotations sit
in about 60 test files today; `check_rulings.py` reads them wherever they are,
so the move needs no gate change. A card registered after this lands puts its
ruling tests there from the start.

**The test folder, one program per subsystem** (the owner, 2026-12-06),
after the ruling-test move, which takes the same shape. 105 of the 134 files
in `mtgsim/tests/` are named `phase_*`, 84 of them for a retired phase code,
so a file's name does not say what it tests. Each subsystem gets a folder
that builds as one program (`mtgsim/tests/triggers/main.rs` and a file per
rule group), not one program for all, so that editing a test recompiles its
subsystem only. The tests that need a process of their own stay single
files: the ones that install the counting allocator or set
`MTGSIM_HASH_SEED`, and the release-only ones. **No test body changes**: the
files move with `git mv`, each gains a `mod` line, and a test's assertions
are read as they were. The new file names are a table for the owner, in the
rename tables' form, drafted from each file's `// COVERS:` rules and test
names. The same PRs clean the test files' comments of pointers into `plans/`
(482 lines, `name-and-comment-sweep.md`), change `CLAUDE.md`'s convention
line, and extend `check_module_layout.py` to refuse a `phase_*` file. The
`test_` prefix stays (the owner, 2026-12-06): a codebase-wide search lists a
test function beside engine functions, and the prefix says which it is.

**The Oracle-text comparison** (the owner, 2026-12-05, at #340's review), a
PR of its own after the ruling-test move, which is mechanical, so the two are
not one concept. `check_rulings.py --fetch` already downloads each registered
card's Scryfall object through `/cards/collection`; it keeps the Oracle text,
and `--check` fails a card whose `rules_text` differs, offline. A card whose
Oracle text changed since its last fetch is reported the way a new ruling is.
Under 200 lines, with the card text fixes it finds. It is the card parser's
first piece (`backlog.md` §2.60), whose entry stays open for the rest.

**The spec database after the phases** (the owner, at #336's design review,
2026-12-01). Two things the vote's rule showed.

*A rule the corpus deferred reads as a rule with nothing left to test.*
`specdb.py next --rule 701.38` printed "nothing uncovered matches that
filter" for a rule with no atom: its first read deferred all four subrules to
Phase 9. 346 of the CR's 3,120 rules carry a DEFERRED verdict and have no atom
under them (CR 701: 60; 801: 28; 903: 25; 309 and 728: 16 each; 310 and 709: 12
each; 103: 11). They are not written up front. At the first read's rate, 1,772
atoms from 803 testable rules, that is some 750 atoms, each for the owner to
approve, and most are off the route. Instead `next --rule` lists the rules
under its filter that were deferred with no atom, and `/design-note`'s atoms
step drafts atoms for those, for the owner's approval, as #336 did for CR
701.38.

*The corpus's phase labels name a plan that is archived.* Each atom carries
one (Phase 8: 645; Phase 9: 239), `stats` groups by it, a bare `next` reads
three of them, all landed (`CRITICAL_PATH`), and `owed` reads "a shipped
phase". The labels are not rewritten by hand, 1,772 of them. An atom's owner is
derived from its rule, as `orphaned` already finds which plan doc cites a rule,
so that `stats` groups by subsystem and a bare `next` reads the route. To
settle at the build: whether the `Phase:` line stays in the session files as
the first read's note.

*`stats` reads as doneness, and its denominator is the atoms written, not the
CR* (the owner, at #339's design review, 2026-12-04: "we can't trust the
scripts that read it for summaries of doneness"). Of the baseline CR's 3,120
rules, 1,271 have an atom; `stats`, `next` and `owed` see only those. The rest,
by their first-read verdict: 542 definitions or meta, nothing to test alone;
445 deferred; 399 mentioned in a session and never classified, most of them
keyword subrules in CR 701 and 702; 363 out of scope; 53 "already
implemented", a claim no atom checks; 11 judged testable and never written; 34
that no session mentions, newer than the first read. Three fixes, beside the
two above:

- `stats` prints that breakdown under its table, so its percentage is never
  read without its denominator.
- The OUT-OF-SCOPE verdicts are the archived plan's scope, not the route's.
  101 of them are the multiplayer variants (CR 805–811), which
  `multiplayer-rules` designs. Each is re-read against the route; ante (CR
  407) is the one exclusion the owner has made.
- `gaps` reports 150 rules NEVER SEEN where 34 are: a rule classified inside a
  range ("123.1–123.8 — OUT-OF-SCOPE") has a verdict but not its own number in
  the text, and `gaps` reads only the literal number. It counts a classified
  rule as seen.

**A module's unit tests live in a file of their own** (the owner, 2026-12-03,
#336's review). `state/kept_choices.rs` moved its tests to
`state/kept_choices/tests.rs` in review round 1 and was the only module to: about
96 files in both crates keep theirs inline, about 21,600 lines, 23 of them past
300 lines (`registry.rs`, `sba.rs`, `layers/compute.rs` and `decision/ask.rs`
the largest). Every `#[cfg(test)]` module moves to a file under its parent's
directory, named as the module is, at any size: a size threshold is the drift
`check_module_layout.py`'s docstring describes. That check fails an inline one,
and `engineering-practices.md#module-layout` says so. The check fails the tree
until every file has moved, so it lands with the move, a mechanical PR of its
own beside this one: each test block cut out whole, a `mod` line in its place,
nothing else changed. The registry's lints moving to a module of their own
(above) is a different split and composes with it.

**A family count names its second instrument, and a category is counted
across every kind** (the owner, 2026-12-05, on #339: "There's been a
pattern of undercounting card families in these design docs, can we put in
a check somewhere to help out with that?"). #324's `any_amount_of` was cut
to one card of 46. At #339's design stop, the card-name query found 42 of
46, the protection query missed 7 cards, a fourth value kind went
unseen, and three narrowings were each shaped for one kind when every one
crosses kinds. Its method landed at #339's CI review, in
`engineering-practices.md#what-a-new-type-must-express` and `/design-note`'s
count step; two parts wait:

- *The tool.* `value-queries-residue.py` becomes a general
  `plans/references/family_residue.py`, which takes a family's queries and
  the census's column, so that no note writes its own.
- *The check*, joining the family as a `check_*.py`. It fails a design
  note whose count table names no script that reproduces it. It reads the
  tables under a decision's count heading in `plans/handoffs/*.md`. A
  note written before the check is exempt by a tag, never by date. The
  limit is derived when it is built: it must admit #339's tables and
  refuse a bare query count.

**A census for one category copied per kind or per module** (the owner,
2026-12-05, at #339's decision 6: should we "consolidate similar patterns
elsewhere in the codebase?"). Two shapes of copy turned up in that review:

- *Twin arms that differ only by the value kind.* Decision 6's per-kind
  narrowings are the example.
- *Twin walks that differ only by the leaf's answer.* The example is the
  four read-only walks over the definition tree:
  `engine/choice_dependencies.rs` and `engine/triggers/binding_reads.rs`
  each have about 330 lines of the same `*_reads` functions, and there is
  a `filter_reads` in `payment_order.rs` and in `layers/board.rs`.
  #339's second PR builds the visitor they can share (its decision 1).

`plans/similar_functions.py` already sees parts of these walks, but as
separate function pairs among about 570 lines of output, never as a family.
The census adds a sixth reading to it: two modules sharing three or more
function names that walk the same types. Its first run is read by hand,
and what it finds is filed as cleanups, each sized.

**A guard against an engine type stretched for a test** (the owner,
2026-12-11, at #346's word rounds: "we need some kind of structural guard
against this kind of this, this isn't the first time this has happened").
What prompted it: `AbilityNumberAndText` (`AbilityUiLabel` then) held a hand-written `eq` that returned
`true` for any two labels, and a `None` that meant "the test left it out",
so a test could build an option without saying how its ability reads. #346
takes both out. Counted that day in `mtgsim/src` and `devgui/src`, test
modules apart: two hand-written `PartialEq` and no hand-written `Eq`,
`Hash` or `Ord`. One of the two is the `eq` above. The other, `Subtypes`,
compares as sets for a rule's reason. Four items sit under `#[cfg(test)]`
outside a tests module, each compiled out of the engine. To build:
- *A rule in `check_invariants.py`*: a hand-written `PartialEq`, `Eq`,
  `Hash`, `PartialOrd` or `Ord` in engine source carries a tag with the
  game's reason for it, as the layer and chokepoint exemptions do. It
  admits `Subtypes` and refuses an `eq` that does not read both sides. With
  equality derived everywhere else, a test that leaves a field out of a
  value it compares fails on its own, which is the guard.
- *In the name sweep's census* (`plans/name_sweep_field_readers.py`): the
  value tests most often write for a payload, printed when no engine code
  ever writes it. `(None)` on this type was such a value.
- *The rule, one sentence in `engineering-practices.md`*: an engine type
  holds no value, arm or `impl` that only a test needs.
- *Not guardable by text*: an engine function or behavior shaped so that a
  test can reach it. That stays with review.

## Open, for the owner

Nothing open. Whether the mana pool joins the write gate's fields, raised at
`mana-provenance`'s design (2026-11-13), was answered yes at #340's review
(2026-12-05), and it lands with `mana-kept-and-lost`, the row that removes the
last untagged write
(`mana-architecture.md#decision-5-mana-kept-past-a-steps-end-and-mana-lost`).
The blind-read question raised at #337's review round 1
(2026-12-03) was built in that PR's round 3, under the owner's rule that work
a round raises under 50 lines lands in it: `blind-reader` asks of every name
whether the CR or common play uses its words for something else, and
`/pr-handover`'s step 3 shows each name bare once. The naming question raised at #323's review (2026-11-13)
was answered there and built in that PR, at the owner's word: the
`owner-review` agent applies its naming check at a design stop, and
`/design-note` audits each name a note proposes. The question raised at #322
was answered at its merge, as two entries #340 landed (`rust-version`
follows the pin, and a pin move lands in the process PR). The two this queue opened with were answered in #321's review and
built there: the hygiene pass runs at the midpoint of the run to v0.5, after
step 9, and a backlog entry with no Owner line fails the board's check.
