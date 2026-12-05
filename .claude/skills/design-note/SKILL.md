---
name: design-note
description: Write a phase's design note at its design stop - re-count the items, count the printed card families before shaping any new type, arm, field or prompt kind, put each decision to the owner with its tradeoffs, have the owner-review agent read the note, and open a draft PR. Use when a brief asks for a design stop, and before building anything that adds or reshapes a type.
---

# The design note

The owner reviews a design before any code is written. A note is good when
every decision in it is a real choice, shaped for everything the rules and
the printed cards ask of it, not only for the cards the brief names. Do these
in order, then stop.

## 1. Intake and re-count

- `python plans/check_state_of_play.py --slotted <name>`, then each item's
  body and each backlog entry it lists; take each or re-slot it.
- `python plans/specdb.py next --rule <rule>` for each rule the phase names.
  Its atoms are the scenarios the note's tests are checked against: each is
  covered by a planned test, or the note says why not.
- Re-count each item's **Sized:** line against the tree, code and tests apart
  (`plans/engineering-practices.md#sizing-a-phase`).

## 2. Count before you shape

Every decision that adds or reshapes a type counts what the type must hold
before any option is written (`plans/engineering-practices.md#what-a-new-type-must-express`).
A type here is a struct or enum, an arm of one (a `DecisionKind`, a `Rewrite`
or `EventPattern` arm), or a field of either.

- **The rules**: the rule that states the thing, and the rules that watch it
  (`plans/engineering-practices.md#the-rules-pass`).
- **The printed cards**: one Scryfall query per family, through curl with a
  user-agent header, `total_cards` read off page one, under
  `game:paper -is:funny`. `o:` skips reminder text and `kw:` counts a keyword.
  Search every axis the rule names, and try two phrasings before saying none
  exists: since 2024 the text says "this creature", not the card's name.
- **The rulings** of two or three cards in each family, read for timing and
  for which object is which.
- **The table**, at the head of the decision, ahead of the options: the
  families grouped by what the shape must do (never by card), each with its
  count, an example, and what holds it today. The query and the date go
  under it.
- **The script that reproduces it.** Every count in the table comes from a
  script under `plans/references/`, named under the table. It checks each
  Scryfall query against a second instrument (the clause census,
  `choice-kinds-census.py`, or a second phrasing) and reads by hand the residue
  of a broad net neither caught; `value-queries-residue.py` is the pattern.
  At #339's stop a card-name query found 42 of 46 and a fourth value kind went
  unseen.
- **Every kind the type covers.** Before any card gets an arm of its own,
  count its category across every kind the type holds (colors, types, names,
  keywords, numbers…), never only the card's own kind: #339's three narrowings
  were each shaped for one kind, and every one crossed kinds.
- **The client**: each new surface names its v1 client, a person at the
  four-seat GUI, an AI client, or neither. One serving only a test, the random
  agent or an existing function says so, and lives outside the engine
  (`autopilot/random`, the harness, the tests).

A shape drawn from the cards the brief happens to name is the miss this step
exists for. A decision with no printed family, such as a rename or a type no
card reaches, says so in one line, with why.

**Each new field, enum variant or arm names the printed cards that need it**,
as its row in the table: the family, its count and an example. At one card,
the note asks the owner whether the general shape is right:
#324's `any_amount_of` was cut to fit Leyline Tyrant's {R}, one card of the 46
whose amount is chosen as it is paid (`plans/choices-architecture.md`'s count).

**The binding table.** Every new piece of rules state gets a row: when it is
bound, whether it stays live or is latched, where it is stored, who reads it,
and what invalidates it. A cell the note cannot fill is a decision it has not
made (`plans/engineering-practices.md#key-a-concept-before-storing-it`).

## 3. The decisions

- Each in `/review-round`'s format: its retrofit cost, the problem the options
  share, each option's code shape, performance and upkeep, then the
  recommendation.
  Number them from 1, ask only genuine choices, and fix a defect you found
  instead of asking about it. A card another row blocks is a finding, never a
  decision: its fixture is written now (`plans/engineering-practices.md#cards-and-pools`).
- Lead with where the work sits on the event path. Gloss every item number,
  row and phase code once, and cite docs by heading anchor.
- Audit every name a code block proposes, before the fresh read: each type,
  field, arm and function is read against
  `plans/engineering-practices.md#names`, carries its subsystem's noun
  (`ManaSpendFilter`, not `SpendFilter`), and is grepped against `mtgsim/src`
  for the bare word and for a near name already taken.
- Then read them blind, as `/pr-handover`'s step 3 does: the `blind-reader`
  agent gets each proposed name in a line of code as a card or the engine
  would use it, twins in one snippet, and nothing else. A name it guesses at
  or cannot tell from its twin is renamed before the fresh read.
- The note is `plans/handoffs/<name>.md`; regenerate the board with
  `python plans/check_state_of_play.py --write`.

## 4. A fresh read

Launch the `owner-review` agent at its design stop: the note's path, and
nothing about why the decisions are what they are. Fix what it finds, and put
a genuine choice it raises to the owner.

## 5. The draft PR, then stop

- **The design stop is its own PR**: docs only, merged once its decisions are
  settled. `gh pr create --draft`, its body mapping each decision to the code
  it changes, with `file:line`.
- In chat: each decision in a line with its recommendation, and the size.
  Then stop. The build starts on the owner's answers, as a new branch and PR
  off `main` once this one merges, so its review reads the build alone (#336's
  review read the stop's commits beside four concepts of build).
- Each review round on the note runs as `/review-round`, and a decision it
  reopens is counted again as in step 2.
