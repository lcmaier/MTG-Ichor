# Handoff — the name and comment sweep

**Opened 2026-12-03** in PR #336's review, when the owner scheduled it: "Let's
schedule this comment/name sweep plan between critical path items, don't want
to sidetrack right now, especially since the fix is in for future PRs (the
blind read)." Nothing is built yet; this file is the plan, and it is deleted
when the last sweep PR lands or the owner stops it.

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
PR adds more. The rest's shape is the owner's call at the pilot, made from
its numbers: all of it in one run of PRs, or a PR at a time between
critical-path PRs. The authoring pass comes before step 9's close at the
latest, when the deck cards start: 1,773 authoring calls in 260 cards, and
374 deck cards to come.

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
- The rename table goes to the owner before anything is renamed; then the
  renames as one commit with the table in its message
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
internals a subsystem at a time. Card set files come last or not at all,
since their functions are named for their cards.

## Measured 2026-12-02, to size the pilot from

`mtgsim/src`: about 4,300 functions, unit tests included, and 700 types in 269
files. `devgui/src`: about 390 functions and 97 types. Doc-comment lines: about
28,600 between them. In #336's round 1, the blind read renamed 4 of about 60
names the owner had already reviewed.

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
- **Subject-first authoring words** (#338, the same round). "Each opponent
  sacrifices …" is written `sacrifice(all_their(each_opponent(), …))`, the
  verb first and the player inside it, as every instruction word is
  (`mill(each_opponent(), 2)`). The owner's reading is
  `each_opponent().sacrifices(…)`. That is a method for every verb on the
  recipient type, a second spelling of every instruction, so it belongs to
  the `cards/authoring/` pass, sized there.
