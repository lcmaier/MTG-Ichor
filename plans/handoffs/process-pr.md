# Handoff — the process PR

**Opened 2026-11-13** on `process/ci-review-at-320`, as that PR emptied the
queue before it. This is the queue for the PR that lands beside the CI review
(`plans/spine-phase-audit.md#the-ci-review`) when a merged PR's number crosses
#340. Process changes wait here and land together there, a bug in a gate being
the one exception, so an engine PR carries none. A new gate or rule raised in
review joins it unless the owner says now. The landing of that PR empties this
file: a new queue opens with the next change.

## Split across PRs (the owner, 2026-12-04)

Surveyed at #339's merge, the queue had grown past one PR, so it lands in
pieces. #340 takes the CI review, every rule-text item, the three board
gates (Owner lines naming only landed rows, the Sizing subsystem column, an
empty State cell on a landed row) and `rust-version` following the pin. Then
the two builds of `values-kept-past-the-resolution`. After them, one PR at a
time: the spec database after the phases; the counting instruments (the
family residue and its check, the copy census, `similar_functions` reading
`mtgsim/tests`); the mechanical moves (`registry.rs`'s lints with the
unit-test move, then the ruling tests); the name sweep's pilot
(`plans/handoffs/name-and-comment-sweep.md`). The held-out draw stays at
step 5's close. An entry leaves this file when its PR lands.

## Decided, to build

**The first held-out draw from a fetch, at step 5's close.**
`plans/references/card-census/held_out_draw.py` has run on a made-up card file
only. The draw at #315 was read by hand and its needs were named and not filed:
emblems, populate, a target that is a player or a planeswalker, villainous
choice, and perhaps a spend restriction on {X}. The step 5 draw files what it
finds, and those five where they hold
(`plans/references/card-census/README.md#the-held-out-draws`).

**The nightly's start times, read at the next CI review.** Its cron moved from
07:23 to 00:23 UTC on a trial: each of its first eight runs started 6 h 46 min
to 10 h 15 min late. If the runs after this PR's merge still start between 9 am
and 1 pm Eastern, no cron moves them, and the choice is a scheduler outside
GitHub calling `workflow_dispatch`, or a midday run
(`.github/workflows/nightly.yml`'s opening comment).

**The midpoint hygiene pass gains a docs leg** (the owner, 2026-11-13), limited
to the facts the gates and the board read: ✅ headings, the Sizing and forecast
tables, Slotted lines, backlog Owner lines and the gap census's records. The
docs pass ran only at v0.5's close. `plans/spine-phase-audit.md`'s midpoint
section and the practices page say so.

**A backlog Owner line naming only landed rows fails the board's check** (the
owner, 2026-11-13), as a Slotted line does. Four live entries do today and are
re-homed or marked shipped first: §2.12, §2.17, §2.22 and §2.44. It is the
lapse that lost §2.37's parity table.

**Each Sizing row names its subsystem, as a column** (the owner, 2026-11-13),
and the board's "When each subsystem closes" reads it in place of the docs'
headings. 20 of the 42 rows to come are defined in no architecture doc, and
five have no design stop ahead to name them: `resolution-recipients-and-amounts`,
`game-formats`, `multiplayer-rules`, `player-scoped-values` and
`layers-combat-and-counters`. Their subsystems would never show as closed, the
first at step 7, so this lands at #340 and no later.

**Each crate's `rust-version` follows the pin** (the owner, at #322's merge,
2026-11-13), rather than staying at a measured floor. A newer feature such as
the never type raises the real floor, and nothing notices until the next
re-measure; nobody builds the tree on an older compiler. Both `Cargo.toml`s
take the pinned version, and the comments on the pin in `ci.yml` and on
`rust-version` in `mtgsim/Cargo.toml` stop asking for a floor to be read, as
does the CI review's last bullet in `plans/spine-phase-audit.md#the-ci-review`.

**A pin move lands in this PR** (the owner, at #322's merge, 2026-11-13). When
the CI review finds a newer Rust out, the move rides here instead of costing a
PR of its own: neither reads performance, and the next engine PR's baseline is
built on the new compiler either way. The same bullet says so. Rust ships every
six weeks and the review has come every 8 to 13 days (#280 to #320), so a
release still lands within about two. An unpinned `stable` and a
`rust-toolchain.toml` were weighed at #322 and not proposed: every warning is an
error here, so each release's lints would fail whichever PR was open, and an A/B
arm built at an older commit would compile with that commit's compiler.

**Where a read-only query goes, in `engine-map.md`** (the owner, at #324's
review, 2026-11-14). `oracle/` holds the queries a client or the priority
question asks: characteristics through the layers, castability and
activatability, the mana inventory, the legal values of X. A procedure's own
check stays beside it in `engine/`, as `can_pay_costs` beside `pay_costs`,
which re-checks with the same function just before it pays. The line is
written today only in `oracle/`'s file headers and the historical
`design_doc.md`, so the owner read `can_pay_costs` in `engine/` as drift. One
paragraph in `engine-map.md`, and the practices page points at it.

**An error a caller branches on is a typed enum** (the owner, at #324's
review, 2026-11-14), as `CannotPay` and `CannotCast` are; a wiring error, such
as a card written against a surface that cannot express it or a broken
invariant, stays a `String`. A sentence on the practices page. The migration of
the rest waits in `backlog.md` §2.38, designed with what a client is handed.

**`backlog.md` §2.38 becomes the register of v1 gaps the route review re-reads**
(the owner, 2026-11-14, in `ordered-sweeps-sort-their-matches`' brief, which
landed the design note's client and card guards and queued this one). Two
lessons join it: `available_mana_sources` is a helper only the random agent
calls, sitting in `oracle/`, where the client guard puts such a helper outside
the engine; and a shape cut to one card is a v1 gap of its own kind, as #324's
`any_amount_of` was cut to fit Leyline Tyrant's {R}, one card of the 46 whose
amount is chosen as it is paid.

**An auxiliary system bends to fit the engine, never the other way** (the
owner, at #328, 2026-11-14, a standing rule). A reason for an engine shape that
lives in a client (the scenario format and its round trip, a
`DecisionProvider`, a bot, the dev GUI, the trace, a test helper) is a reason
to change that client. #326's review turned down "a provider answers by index"
for the battlefield's sort, and #328 turned down "a save reloads alike". A
sentence on the practices page, beside the client guard.

**A general cleanup of files that outgrew their job** (the owner, at #330's
review, 2026-11-15), at the next process and CI breakpoint. The first:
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

**The board fails a Sizing row whose work has landed and whose State cell is
empty** (raised at #330's review, 2026-11-15). Seven rows of steps 1 to 5
stayed empty after they landed (`route-review`, readiness, and five more),
and nothing noticed: the board reads an empty cell as "not landed". A row
whose name has a ✅ heading in an architecture doc, or whose PR has merged,
and whose cell is empty, fails `check_state_of_play.py --check`.

**A card's rules text is compared with Scryfall's Oracle text** (queued by
Claude in a reply at #334's review, 2026-12-01; not the owner's ask). Nothing compares them today: the ledger holds
rulings only, and a card's text rests on its author's copy and the "verified
on Scryfall" line in its comment. `check_rulings.py --fetch` already asks
Scryfall for each registered card, so it keeps the Oracle text beside the
rulings, and `--check`, offline, fails a registered card whose `rules_text`
differs. Two things to settle at the build: reminder text, which Scryfall
prints and the card files' practice has to be read for; and a card whose
Oracle text changed since its fetch, reported as a new ruling is.

**A card another row blocks gets a fixture now, and is not a decision** (the
owner, at #336's design review, 2026-12-01). When a row's card cannot be
registered for a reason another row owns (Prisoner's Dilemma's flashback), the
row first looks for a simpler printed card that tests the same thing. Failing
that it writes the part it can play as a fixture, tests the card's rulings on
it, and files the card on the item that waits for the blocker. The design note
states that as a finding; it puts no decision to the owner about it. The
practices page's "Cards and pools" says so. With it: a row's invented spells
go in `cards::fixtures`, on the castable list, and not inside a test file, so
that the fixture pool plays them and the registry's test walks them.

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

**Four rules from #336's review** (the owner, 2026-12-02), which took two
hours to review and left most of its "why" unread: a design note's private
vocabulary in names and comments, four concepts in one build, and the design
stop's commits in the same diff.

- *A design stop is its own PR*: docs only, merged once its decisions are
  settled, and the build opens a new PR off `main`. `/design-note` opens it
  that way, and `/pr-handover` presents the build alone.
- *A build splits where its concepts share no code.* #336 was four: the
  record of each choose step, the secret mark with its reveal and label, the
  word with its readers, and the cards. `engineering-practices.md#sizing-a-phase`
  gains it beside the band.
- *A doc comment's first sentence says what the thing does, in plain words*,
  with no term a design note coined unless the code defines it, and a card
  named only as "for example". `engineering-practices.md#comments` gains it.
- *A PR body walks one card through the code*, step by step with `file:line`,
  in "How to read this PR". The pull request template and `/pr-handover` gain
  it.

**A helper a second test file needs moves to the shared test support** (the
owner, 2026-12-02, #336's review), at the moment it would be copied:
`mtgsim/src/test_support.rs`, or `mtgsim/tests/support/` for one that only
integration tests include. No rule said so; two copies were moved when a review
caught them (`copy_onto` at A6e, the prompt watcher at #334), and an invented
instant is written three times today, with three signatures, in
`phase_several_choosers_at_one_step`, `phase_secret_choices_and_words` and
`phase_tr3a`. Two parts: the rule on `engineering-practices.md#names`' page
beside its siblings, and the copy check reading `mtgsim/tests`, which it never
has (`plans/similar_functions.py`'s `SOURCE_DIRS` is `mtgsim/src` and
`devgui/src`), so the close-out lists a helper copied between test files.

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

**What a commit records rides with what it records** (the owner, 2026-12-03,
at #336's 53 commits, of which the build was 4). A regenerated board, a filed
or queued item and a close-out's record get no commit of their own: the board
goes in the commit that changed its input (`update-index --cacheinfo` from a
throwaway worktree), and what a review round files or measures is one docs
commit at its end. #336 had nine such commits.

**A review round's renames are one commit** (the owner, 2026-12-03, same
review), with an old → new table in its message, not a commit per rename. A
rename that changes what a thing means or reshapes a type keeps its own, as
`EachPlayerChose` did. #336 had twelve rename commits. `/review-round`'s
"Fixing" and the name sweep's handoff say so.

**A family count names its second instrument, and a category is counted
across every kind** (the owner, 2026-12-05, on #339: "There's been a
pattern of undercounting card families in these design docs, can we put in
a check somewhere to help out with that?"). #324's `any_amount_of` was cut
to one card of 46. At #339's design stop, the card-name query found 42 of
46, the protection query missed 7 cards, a fourth value kind went
unseen, and three narrowings were each shaped for one kind when every one
crosses kinds. Three parts:

- *The method*, in `engineering-practices.md#what-a-new-type-must-express`
  and `/design-note`'s count step. Every count in a decision's table is
  reproduced by a script under `plans/references/`. The script checks the
  Scryfall query against a second instrument (the clause census,
  `choice-kinds-census.py`, or a second phrasing) and reads by hand the
  residue of a broad net that neither instrument caught.
  `value-queries-residue.py` is the pattern. Before any card gets an arm
  of its own, its category is counted across every kind the type covers
  (colors, types, names, keywords, numbers…), not just the card's own kind.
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

## Open, for the owner

**Should the mana pool join the write gate's fields?** Raised at
`mana-provenance`'s design (2026-11-13). `check_invariants.py`'s `EVENT_FIELDS`
does not list a player's mana pool, so `turns.rs` empties pools and `costs.rs`
spends from them outside `perform_action` with no tag. That design routes the
emptying through the chokepoint and tags the spending
(`mana-architecture.md#decision-5-mana-kept-past-a-steps-end-and-mana-lost`
and its decision 4). The gate would then keep it so: a pool written anywhere
but those two places fails. If yes, it lands with `mana-kept-and-lost`, the row
that removes the last untagged write.

Nothing else open. The blind-read question raised at #337's review round 1
(2026-12-03) was built in that PR's round 3, under the owner's rule that work
a round raises under 50 lines lands in it: `blind-reader` asks of every name
whether the CR or common play uses its words for something else, and
`/pr-handover`'s step 3 shows each name bare once. The naming question raised at #323's review (2026-11-13)
was answered there and built in that PR, at the owner's word: the
`owner-review` agent applies its naming check at a design stop, and
`/design-note` audits each name a note proposes. The question raised at #322
was answered at its merge, as the two entries above. The two this queue opened with were answered in #321's review and
built there: the hygiene pass runs at the midpoint of the run to v0.5, after
step 9, and a backlog entry with no Owner line fails the board's check.
