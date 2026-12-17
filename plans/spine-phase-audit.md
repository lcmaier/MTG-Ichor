# The spine-phase audit

A stretch of the route that has closed is audited before the next one starts
(`engineering-practices.md#the-spine-phase-audit`, the owner's decision at the
post-RE audit, 2026-09-15). This doc is how: the passes, each with its named
instruments, planned in a `plans/handoffs/` file that the last pass's PR
deletes, each pass its own PR. The run's own record is a
`### … — audited YYYY-MM-DD` heading in `codebase-state.md`, pointers and
not prose, written when the handoff goes.

**Why it is a practice and not a checklist in the closing PR.** The first run
found "done" defined in five places and collected in none, `owed` never run
for the phase, the comment sweep eighty PRs overdue, and the performance
levers ranked by argument rather than by a profile. None is a bug a test
catches; each is a claim about the tree that went stale with nothing
re-reading it. The person closing a phase believes its claims, so the
audit is its own sitting, run while the material is fresh.

## When it runs

**The hunt when a subsystem closes, and the whole audit once, at v0.5's
close** (the owner, 2026-11-13). It replaces "when a critical-path item closes,
audit it before the next starts": after item 6 the route is steps and rows, so
that rule named no audit before v0.5, and the item 6 audit ran to 28 PRs with
its cleanup builds, against the 1.5 merged PRs for each route PR that
`roadmap-v2.md`'s Sizing section holds the route to.

- **A subsystem closes when the last row naming it lands**, in the
  Subsystem column of `roadmap-v2.md`'s Sizing table: the doc that defines
  the row, or one chosen by judgment, a subsystem with no doc yet among them
  (the owner, 2026-11-13). The board names that row for each subsystem
  (`state-of-play.md`, "When each subsystem closes"), and the rows of cards,
  the dev GUI and the route's own work, which close none. `/next-brief` reads it at each
  merge, and the hunt (pass 5) is the next PR: its report and small fixes in
  one PR, larger findings filed as slotted items, a second PR only on the
  owner's yes.
- **The whole audit runs at v0.5's close**, every pass below, with its PR
  budget stated in its plan as any detour's is
  (`engineering-practices.md#sizing-a-phase`).
- The CI review and the process PR keep the clocks their section below gives
  them, and the hygiene pass runs at the midpoint, after step 9, as its
  section says.

## The passes

In this order: the close-out gates the rest, the eviction opens second,
hygiene, readiness and the hunt commute, and scheduling needs the close-out,
readiness and the hunt.

1. **The close-out.** The phase's done-checklist read off the tree, every
   entry closed, scheduled with an owner, or deferred with a dated
   reachability line and a size. Instruments:
   - **the board**: `check_state_of_play.py --write`, then `--check`, whose
     bolded rows are the work;
   - **`specdb owed --phase "<the phase>"`**, once `SHIPPED_PHASES` holds it,
     a report since 2026-11-06: each atom it lists is triaged as a fact or a
     feature, and no close waits on it (`engineering-practices.md#the-spec-database`);
   - the doc's own findings list, known-missing table and out-of-scope list,
     re-read against what landed;
   - the summaries (`codebase-state.md`'s TL;DR and CR row, the README's
     status block, implemented table and roadmap rows), rewritten in place,
     never appended to.

   It produces the retrospective in `replacement-architecture.md` §14's
   shape: pointers, under 150 lines, written once. A fix found here is shown
   to fail first; one that moves a pool is its own PR with a `fuzz-record.md`
   block.
2. **The eviction.** The phase doc's pre-build reasoning and closed findings
   move to `plans/archive/<doc>-landed.md` under the 40-line stub rule,
   planned section by section with line counts before anything moves: every
   heading byte-identical so a grep still lands, every closed item leaving its
   `N. **title**` line so every outside citation resolves, every outside
   citation of a moved section read against its stub, and `check_glossary.py`
   on the result. It opens after the close-out merges, so the stubs point at a
   retrospective on `main`.
3. **Hygiene and CI.**
   - **The comment sweep** (`engineering-practices.md#the-comment-sweep`):
     `plans/references/comment-census.py` at both ends.
   - Every `TODO` given a live owner or deleted.
   - **Clippy counted before it is decided**: `cargo clippy --all-targets`,
     the count deciding which lints go to `-D` and which are allowed with a
     reason each. The toolchain pin measured. Every step in `ci.yml` carries
     a comment giving its reason.
   - **Helpers built more than once**: `plans/similar_functions.py`, whose
     token scan lists near-identical functions and whose keys (inputs, pairs
     of reads in a row, equality tests) list what functions in different
     files share; its docstring says what it cannot see. `--against main`
     leaves what a branch added, and `close_out.py` prints that at every
     close.
   - **A model pass** beside it: a subagent not shown the report reads the
     code for one fact computed twice, with
     `plans/references/duplicate-inventory.md` §2a's prompt, over the files a
     branch changed at every close and over a spine phase's whole subsystem at
     its close. It is not repeatable, so the script stays the list of record.
     Each copy is routed to one helper or kept with its reason.
4. **Readiness.** Is the engine on track for the harness use case? **Its first
   duty is the ratchet's re-reading** (`engineering-practices.md#the-budget`):
   decisions per core-second on both boards at four seats and one thread, a
   dated reading beside the previous close's, never worse per decision
   without a written reason; then the three floors
   (`engineering-practices.md#the-floors`). Instruments:
   - **the census**, `fuzz_games --census`, counting decisions where they
     reach the agent, floor 1 at 16 threads, and timing them by the rows
     their seat sees;
   - **the ladder**, `fuzz_games --ladder --threads 1`, the ratchet's fixed
     boards, every rung against the last close's;
   - **the clone timer**, `clone_bound_test`'s and `clone_fixture_test`'s
     ignored tests, at item 143's checkpoints, the heaviest decisions and the
     fixture boards;
   - **the token board**, `fuzz_games --tokens 50` at Commander scale, read
     beside each floor (the clone tests count it in CI);
   - **the fork record-and-replay**: record every answer, clone at a round
     start, replay, compare the logs verbatim (item 41's test);
   - **`plans/panic_surface.py`**: the engine's release-active panic surface,
     apart from the unit-test tails; a surface growing faster than the engine
     is the finding;
   - **the three-run contention read**: `--threads 1`, 8 and 16 at 200 games;
   - **k**, `fuzz_games --observe`: a naive AI observation built at each
     decision that reaches the agent, its cost against the engine's, since
     floor 1 scales by 1 + k (`plans/references/ai-performance-floors.md`);
   - **callgrind under WSL** (`layers-architecture.md` §12's instrument
     paragraph, `plans/profile/`): the instruction count is the reading that
     travels between machines, and the milliseconds stay in this pass.

   It produces the lever list re-ranked by instruction share, each lever sized
   in its item.
5. **The hunt.** Boards built to make the subsystem that closed give a wrong
   answer. A test, a gate and a fuzz sweep each check what someone thought to
   ask, and a sweep cannot tell a wrong life total from a right one, so this
   finds what they cannot. Instruments:
   - **the `rules-hunter` agent**, one per area of the subsystem, briefed with
     the area and nothing else: a brief naming a suspected bug gets it
     confirmed;
   - **a running board for every finding**, with a control arm, in a throwaway
     crate outside the tree. A board whose control also fails proves nothing,
     and a finding traced by reading alone stays `PLAUSIBLE`.

   A wrong board reaches the owner as a question, with its rule number and the
   board, since rules correctness is theirs; a confirmed one becomes a numbered
   `codebase-state.md` item. Boards that held are listed in the report: they
   say what was tried. Card-text slips in a bootstrapped card are the planned
   card phases', not this pass's.
6. **Scheduling.** One table: each open track phase and lattice entry, what it
   unlocks in cards (the ledger and the docs' consumer lists, no Scryfall
   count re-derived) and in atoms (`spec.sqlite` by rule prefix), what it
   needs, and which of the next spine item's design questions needs it landed
   first; then a proposed order. The pass proposes; the owner decides.
   `roadmap-v2.md` §3a's A table is the first instance. It re-reads
   `backlog.md` §2.38's register of v1 gaps, giving each gap a row or a why
   (the owner, 2026-11-14).

## Across the passes

- **Docs and small fixes only.** Anything larger becomes a scheduled item with
  an owner.
- **No count is re-derived that a doc already carries with a date**, and a
  number in a heading is a number that will be wrong.
- **A pass re-reads what it touches.** Every number in a pass's brief is a
  starting point, and the brief says so about itself.
- **Discovery may fan out; fixing stays sequential.** A read-only discovery
  workflow finds, then independent verifiers try to refute each finding, each
  agent with a budget and a stop rule, and only survivors become work; the
  output is a list, never a diff (`git show 7a2c8ae5:plans/handoffs/item-6-audit.md`, §2).
- **At the trace-page decision**, each phase of the item is decided on its
  heading (`engineering-practices.md#trace-pages`), and
  `check_glossary.py --suggest` is triaged.

## The hygiene pass at a long item's midpoint

A critical-path item longer than about eight PRs gets pass 3 halfway through
(the owner, 2026-10-08), planned in a handoff and dispositioned as the close's
passes are, with one more question: a shape review of the code the rest of
the item will extend. Which lists hand a position across a call or a
mutation; which facts the rules fix at a moment the code recomputes later;
where matching is done outside the one matcher; and what a per-event path
scans, read off a profile. Item 6's was A6k.

**The run to v0.5 is one such stretch** (the owner, 2026-11-13). Its hygiene
pass is the PR after step 9 closes, about halfway by steps, with one PR and a
second on the owner's yes. `/next-brief` says when it falls due.

**It has a docs leg** (the owner, 2026-11-13), so the docs are not read first
at v0.5's close: a docs pass over the facts the gates and the board read, the ✅
headings, the Sizing and forecast tables, the Slotted lines, the backlog's
Owner lines and the gap census's records.

## The CI review

Due at each audit, and whenever a merged PR's number crosses a multiple of 20
(the owner, 2026-11-05), which `/next-brief` watches for. It reads the last run
on main for where the minutes went, not for whether it passed:

- each job's time, its slowest step, and which job finishes last, each read off
  its steps: GitHub's end for a job has lagged its last step by six minutes
  (#337's run);
- inside a test step, the slowest binary, its slowest test, and that test's
  slowest game: `random_clicks`'s five minutes were one stalled game, which no
  step's time could show;
- each time a `ci.yml` comment quotes, against what it reads now;
- the nightly's failures and length, when each run started against its cron,
  and what Dependabot has open;
- whether a newer Rust is out. If so the pin moves on purpose, in the process PR
  beside the review, which reads no performance (the owner, 2026-11-13):
  `ci.yml`, `nightly.yml` and the local toolchain together, new clippy lints
  fixed, and both crates' `rust-version` moved to the pin, never re-measured.

A small finding goes in the next PR; a larger one becomes an item.

**Process changes land beside this review**, in one PR when a number crosses a
multiple of 20, queued in `plans/handoffs/process-pr.md`, and never inside an
engine PR. A queue grown past one PR lands in pieces, the first beside the
review, as #339's survey split it (the owner, 2026-12-04). A bug in a gate is the one exception: it is fixed where it is found.
**A new gate or rule raised in review is a process change**, so it joins the
queue unless the owner says now (the owner, 2026-11-13). `/review-round`'s
default for other new work, the next PR, did not say which of the two a gate
took.
**While the name and comment sweep runs, a process change goes in at once**
(the owner, 2026-12-11, #346: "these sweeps are frontrunning a bunch of
process stuff", and a guard for the changes being made is defeated by
waiting). The sweep is the process work #320's review left, so the owner
expects the process PR due at the next multiple of 20, and perhaps the one
after, to be skipped. The queue and its clock come back when the sweep ends.

## The runs

- **The post-RE audit**, 2026-09-15, at critical-path item 5's close:
  `git show 341ebf9:plans/handoffs/post-re-audit.md`, and `codebase-state.md`,
  "Was critical-path item 5 done, and what sits before item 6? — audited
  2026-09-15". Where each pass's output went:
  `archive/engineering-practices-records.md#9-the-spine-phase-audit--a-close-is-audited-not-declared`.
- **The item 6 audit**, 2026-10-22 → 2026-10-30, at critical-path item 6's
  close: `git show 7a2c8ae5:plans/handoffs/item-6-audit.md`, and
  `codebase-state.md`, "Was critical-path item 6 done, and what sits before
  `information-model-design`? — audited 2026-10-30". Run as the plan (#270), a
  read-only discovery (#271), then each pass its own PRs: the close-out
  (#272), the eviction (#273), hygiene (#274) and the cleanup it scheduled
  (#283–#291, #296), the card-homed triage (#280), the docs audit (A6h,
  #275–#279), names for the phases ahead (#282), readiness (#299, #300);
  scheduling was `route-review`'s (#298).
  **What the next run adds:**
  - **A docs pass and a names pass from the plan.** This run added both, and
    the card-homed triage, after it began.
  - **The ratchet read first, against the last close's tree.** Between two
    closes CI reads allocations and bytes and each PR its instructions, and
    nothing reads time: CL-1's regrowth (item 352) cost 7 points a decision
    and was found only here.
  - **Every lever one subsystem's doc hands another is an item with a
    slot.** `triggers-architecture.md#112-the-same-probe-at-commander-scale-and-what-it-says-is-next`
    named the replacement gather "the bigger lever" on 2026-09-22 in a paragraph, and it waited five
    weeks for the token board (item 356). The next run greps the
    architecture docs for a lever, a fix or a sweep they hand elsewhere and
    checks each has its item.
