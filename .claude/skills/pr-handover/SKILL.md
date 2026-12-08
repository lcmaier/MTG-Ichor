---
name: pr-handover
description: Close a build and hand the PR to the owner - size it, run only the gates that can fail, read its new names blind with the blind-reader agent, pre-review it with the owner-review agent, open the PR from the template, and give the owner the list of changes by concept. Use when a build's last code commit is in.
---

# Handing a PR over

The owner reviews every line, and a handover is good when that review is
spent on rules and design. Do these in order.

## 1. Size

`git diff --numstat <base> HEAD`: report code plus tests (`mtgsim/src`,
`mtgsim/tests`), the band's measure, and the total with docs. Past 2,500 in
code plus tests, say so before anything else
(`plans/engineering-practices.md#sizing-a-phase`).

## 2. The gates that can fail here

Run what the change can break, and name each gate skipped with why it cannot
fail:

- **Engine code changed:** `cargo build --all-targets` with zero warnings,
  `cargo test`, `cargo clippy --all-targets -- -D warnings`, and the
  close-out's measurements (`plans/engineering-practices.md#the-close-out`).
- **Docs or tooling only:** the `check_*.py` family in `CLAUDE.md`'s Commands.
- **The dev GUI:** only when `devgui/` changed, an engine type it matches on
  changed, the A/B moved two-seat games, or a card was registered or pooled.
- **A fix of a few lines:** its own test shown failing first, then the
  module's tests; CI runs the rest.

## 3. Blind read

Every name the PR adds or renames is read by an agent that has never seen the
design note or the code around it, since the builder and the pre-review both
have, and a name that only makes sense to them passes their checks (#336: six
of sixteen names were guesses to a cold reader, and two of their first
replacements were too).

- From `git diff <base> HEAD -- mtgsim/src devgui/src`, list each new or
  renamed type, variant, field, function, method, authoring word, and each
  local and parameter of a non-test function the PR adds, each with
  one to three lines that use it, as a reviewer meets them in the diff: a card
  file, a match arm, a struct literal, a call. Where what tells two names apart
  is the point, show them in one snippet, a writer beside its readers. Show
  each name at least once bare, in a match arm or a call, outside a literal
  whose other fields explain it, and with no neighboring line that says what
  it acts on (a `let answer = why(…)` above the call gives the referent away).
  The bare call keeps the reader from being handed the answer. It is not the
  bar a name must clear: the owner judges a name at a real call site, with
  the lines around it (this step's last bullet). Add the first sentence of each doc
  comment the PR adds to a public item.
- Launch the `blind-reader` agent with that list and nothing else. A reading
  whose task notification shows any tool use is discarded and run again.
- Rename every name it reads as a guess, reads wrong, or cannot tell from its
  twin; rewrite every first sentence it reads wrong. Read the new names blind
  again, until each is read right at medium or better, at most five candidates
  a name, then split the function (`engineering-practices.md#names`). The renames are one commit, with an old → new
  table in its message; a rename that changes what a thing means or reshapes a
  type keeps a commit of its own.
- Record it in the PR body's "Review before handover": how many names were
  read, and each one renamed, from what to what, shown at a real call site
  with the lines around it (the owner, #343: a name is judged in context).

## 4. Pre-review

Launch the `owner-review` agent with the base commit and the design note's
path, and nothing about why the code is the way it is. For each finding:
fix a defect (its own commit when it is its own concept), answer a false
alarm in a line, and put a genuine choice to the owner with its tradeoffs.
Record it in the PR body's "Review before handover" section, a line per
finding with its consequence and one outcome: **fixed**, **test added**,
**kept** (why), **false alarm** (why) or **for the owner**; then the polish in
one line, how many taken and why any were left. The fixed words are what a
later review of the agent counts.

## 5. Open the PR

Push the code commits, then fill `.github/pull_request_template.md` section by
section and open the PR with `gh pr create --body-file`. Write the PR number
into any doc only after the PR exists. Lead with engine changes and their
`file:line` when the PR also touches the dev GUI. The PR is the build alone: a
design stop merged as its own PR first (`/design-note`), so none of its commits
are in this diff.

"How to read this PR" walks one card through the code, step by step, each
step a `file:line`: what the card's text becomes, where the engine meets it,
and what a player sees, so the owner reads the why before the diff.

What a commit records rides with what it records: a regenerated board goes
in the commit that changed its input (`git update-index --cacheinfo` from a
throwaway worktree, for a commit already made), and the close-out's records
are one docs commit, never a commit each.

When the PR lands a row of `roadmap-v2.md`'s Sizing table, set the row's
State cell to `✅ <date> (PR #N)`, or `(PRs #N, #M)`, and its PR cell to how
many PRs it took, a count such as `2`; then
`python plans/check_state_of_play.py --write`. A row that is half a phase or a
§C paragraph has no ✅ heading to land it, so that cell is its only record.
The check fails a State cell it cannot read, a landed row whose State cell is
empty, and a landed row whose PR cell is still a range.

When the diff is mostly a sweep or a move, open "How to read this PR" with
"N files carry the design; everything else is mechanical", list those files,
and say what checks the rest (fingerprints, close-out, compiler). Lead the
chat handover with the same list.

## 6. In chat

The same list of changes by concept as the PR body: for each, what was wrong
with a concrete card or board, what changed, and why, with item numbers only
in brackets at the end. Then the size, the gates, what the blind read renamed
and the pre-review caught, and the PR URL. Every question left for the owner goes here in full, in
`/review-round`'s format, its retrofit cost first. Merging is the owner's call;
do not offer to watch CI.
