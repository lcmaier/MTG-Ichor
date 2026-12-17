---
name: review-round
description: Handle one round of the owner's review comments on an open PR - inline code comments, numbered answers to decisions, or questions about what the PR does. Use whenever the owner leaves review notes.
---

# A review round

The round is the comments. Fix what the owner named, answer what they asked,
push, and report. Anything else you notice gets one line offering it, not the
work, unless it blocks a comment.

## New work raised in review

When a comment asks for something beyond fixing this PR's own change (a
neighboring cleanup, a new rule, another struct with the same problem), size
it first. Under 50 lines, do it in the round, its own commit: a loose end
between PRs costs more than a small commit's review (the owner, 2026-12-03).
Past 50, ask "this PR or the next?" in one line before doing it, unless it
blocks the merge. A new gate or rule past that size is a process change: it
goes in `plans/handoffs/process-pr.md`'s queue for the next process PR unless
the owner says now, and a bug in a gate is fixed where it is found.
**While the name and comment sweep runs, a process change goes in at once**,
in the PR that raised it and as its own commit (the owner, #346): the sweep
is process work, and a guard for the changes at hand is worth nothing queued.

## Answering

- **Start from Magic, then the code.** For "walk me through" or "I don't
  understand": what a player would see, then where it sits on the event path,
  then `file:line`.
- **Gloss everything once.** Every item number, roadmap row, phase code and
  engine term the first time it appears in the reply; cite docs by heading
  anchor, never by section number.
- **A question back to the owner** leads with its retrofit cost: what changing
  the answer after the merge would take (the files and lines, and whether a
  game, a log or a test moves), so the owner knows how hard to weigh it. Then
  the problem the options share, each option's code shape in a line or three,
  its performance and its upkeep, then the recommendation. Only genuine choices
  go to the owner; a defect you found is yours to fix.
- **A name goes to the owner in context, before it is applied** (the owner,
  #343): a real call site with the lines around it, as the owner will meet it,
  and each candidate in that same block, so the owner chooses. A blind read
  informs the choice and never makes it.
- **An approval of small changes is an approval of those changes.** Do exactly
  them; anything larger is asked first.

## Fixing

- One concept per commit, so the owner can review commit by commit.
- A name a round adds or renames is read blind before it is pushed, as
  `/pr-handover`'s step 3 does. **The round's renames are one commit**, with
  an old → new table in its message, never a commit per rename (#336 had
  twelve); a rename that changes what a thing means or reshapes a type keeps
  its own, as `EachPlayerChose` did.
- **What a commit records rides with what it records** (the owner, #336): what
  the round files or measures is one docs commit at its end, and a regenerated
  board goes in the commit that changed its input.
- A bug fix shows its own test failing against the pre-fix tree first
  (`python plans/fails_before_fix.py`); then run the module's tests and push.
  CI runs the rest.

## The report

A list in the owner's order: each comment, then the commit that answers it or
the answer itself. Then anything offered in one line, then the push.
