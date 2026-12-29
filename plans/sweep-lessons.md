# What the sweeps taught

The name and comment sweep reads the engine one folder at a time, closer than
anything else will. This page keeps what each folder taught, a section per
folder, written when the folder is done (the owner, 2026-12-16). It outlives
the sweep's own plan, `handoffs/name-and-comment-sweep.md`, which is deleted
when the last folder lands.

A lesson is here when it changed how the work is done. Each says what
happened, with the real names, then the rule, then **Held by**: the check, the
review step or the page that keeps it, or "nothing yet".

## `decision/`: the questions the engine asks a player

PRs #341, #342, #344 and #346, December 2026. The folder had 354 names when it
began. The first three PRs followed an agent that reads names cold, and
renamed or removed 46 of them. In #346 the owner read every name at a place it
is used, and 202 of the 351 then in the folder were renamed or removed.

### For any code

**1. A name that keeps failing points at the shape.** The question a permanent
asks as it enters went through round after round, because it was two
questions: pay a cost, or have the permanent enter with something. Split, both
named themselves.

```rust
// before: what is being accepted?
AcceptAsObjectEnters { object, source, offer: EntryOffer::Pay(cost) }
AcceptAsObjectEnters { object, source, offer: EntryOffer::PutCounters { counter, n } }
// after
PayCostAsObjectEnters { entering_object, replacement_effect_source, cost }
HaveObjectEnterWith { entering_object, replacement_effect_source, enters_with: EntersWith::Counters { counter_type, how_many } }
```

After a second rejected name, ask what the thing is for before offering a
third. *Held by:* `engineering-practices.md#names` splits a function after five
candidates fail. Nothing yet asks sooner.

**2. A `None` that means something gets a name.** `forced_pick` returned
`Option`, and `None` meant "two or more answers are legal, so ask the player".
`rejected: None` meant "this is the first time of asking". Every reader had to
be told. They are `WhoAnswers::DecisionProvider` and `Reask::No`. An `Option`
is right when the thing may be missing, and only then. *Held by:*
`engineering-practices.md#names`, "A `None` that means something is a named
case".

**3. A name says no more than the thing does.** `DecisionOption::ManaType`
reads as "choose a mana type". It is one share of paying a generic cost, so it
is `ManaTypeToPayGeneric`. The owner's reason: a name that claims too much is
worse than an unreadable one, because it makes sense and review passes over
it. *Held by:* `engineering-practices.md#names`, "A name claims no more than
the thing does".

**4. Ask what every place puts in a field, and run it.** A count of the places
that fill `source` said that on nine questions it was always the spell or
ability on the stack. For four of the nine that was wrong: a replacement
effect's follow-up ("exile it instead, then you may draw a card") asks with
nothing on the stack, and a test showed it. A claim of "always" or "only"
needs a run or the full list of places, the callers' callers among them.
*Held by:* the sweep's method.

**5. Two of a kind are told apart by name, never by position.** A block was
`BlockerAttacker(blocker, attacker)`, two creatures that could be swapped with
nothing to notice. It is `SingleBlockDeclaration { blocker, blocked_attacker }`.
*Held by:* `engineering-practices.md#names`, "A return names its parts", for
what a function returns; by review elsewhere.

**6. Code in the wrong file looks like code with the wrong name.** Four
functions reached the owner as four names to fix. Nothing was wrong with the
names: they wrote the decision log's sentences and looked up a test's script,
from a file about questions. Ask whose job a thing does before asking what to
call it. *Held by:* the method's first step, and `owner-review` on new code.

**7. Engine code is never bent so a test can skip something.** Two ability
labels always compared equal, so that a test could leave out how an ability
reads. Every test that compared one checked less than it seemed to. *Held by:*
`check_invariants.py`, which fails a hand-written comparison with no rule
named beside it, or one that ignores a side.

**8. A comment's promise is tested like code.** The provider for an action
that asks nothing said every answer it gave would be refused. A test written
to show that failed: for a number with no maximum it gave the largest number
there is, which is a legal answer. *Held by:* review.

**9. A rename can change a file.** The decision log writes a question by its
name, so renaming the question changed the log. Twice the search for what
moved stopped early: #341's missed two kinds of line that print a name, and
#346 changed the log's words with its format number still at 1, until the last
review caught it. When a name is printed, list everything that prints it, then
raise the format's number. *Held by:* the log's pinned record in its tests,
which shows the change in a diff and does not ask for the number.

**10. "The code already does it this way" is not a reason.** Several names were
argued for from code the sweep had not reached, which is the code in question.
Argue from a card, the rules, or how it reads. *Held by:* review.

### For the next folder

**11. Words before names.** About ten words the engine had made up and never
explained, "forced", "metadata" and "label" among them, stood behind nine of
the 16 misses in the second sample. *Held by:* the word page in the method.

**12. Only the owner's read clears a name.** The agent that reads names cold
found one of the first sample's three misses and one of the third's five. On
the last day it passed `ending_if_secret_or_for_another_player`, which made no
sense to the owner. It can refuse a candidate early and can never approve one.

**13. Read the whole folder sooner.** Three samples were read, with 3 misses in
10 names, 16 in 60 and 5 in 60, and each failure sent the folder back. The
whole read then took six sittings, 12 to 15 December, and settled it. *Open,
for the owner:* whether `types/effects.rs` starts with its whole read.

**14. Who reads each field is counted before its name is discussed.** One field
went through four rounds of names before anyone asked who used it.
`name_sweep_field_readers.py` asks first.

**15. What goes to the owner stands by itself.** A question that pointed back
to an earlier round, gave a number that had moved, or showed a name without
the lines around it cost a round each time. Show the real line, the candidates
under it, and never renumber.

**16. A ruling is saved where the next folder will meet it.** "`LKI` in
capitals" was decided here, and other folders still write `Lki`.
`name_sweep_classes.py` holds such rulings and lists the names each still
applies to.

**17. One PR for a folder, however many rounds.** A second PR for a later round
was opened once and folded back the same day. The price is a large PR, so its
description has to say which files carry the design.

## `types/effects.rs`: the words a card's effect is written in

The file's first PR, December 2026: what had to land before its renames. It
held 3,752 lines of its own code and 61 public types. Its renames come next
and its split into files after them, and this section grows with each.

### For any code

**1. Names are settled before anything is built on them.** The plan was to cut
the file into fifteen files first, so that each name would be read in the file
it stays in. One of the fifteen was `choose_steps`, and the owner asked what a
"step" is. 76 lines of doc comment say "choose step" and no type carries the
word. One private function of the authoring words does, `choose_step`, and a
file name was about to be the first public one. Then the owner asked the
larger question: could a clearer name be turned down later because the files
would have to move again? It could. Fifteen files with settled names make
merging two types across them cost a reshuffle and a second ruling, which is a
reason against a name that is no part of the name, and one that "sounds good
now and bites months down the road". The file stays whole until its names are
settled. Nothing had to be undone, because the fifteen files were built in a
throwaway copy and put to the owner as a list before a line moved. *Held by:*
the sweep's order in its handoff. Nothing checks it.

**2. Rule out what would reverse a recommendation before making it.** The
session wrote that it would split after the renames if the renames might merge
types, and recommended splitting first in the same message, because it could
list no merge that was likely. Listing none is not ruling one out, and the
owner said so in a line. *Held by:* nothing yet.

**3. A count that moves less than what was moved is a finding.** Moving
`CounterType`, an enum of 22 variants and four methods, took 4 names off its
file's inventory: the methods. The inventory finds an item by its header, and
an enum written
inside `counted_enum! { ... }` has the macro's header. Five enums and 107
names in the folders to come were never listed, so no sample could have drawn
one. *Held by:* nothing. `name_sweep_coverage.py` reads through the macro now.

### For the next folder

**4. What is another folder's moves before the names are read, and the
folder's own file is cut after.** The first PR had both under one word,
"placement", and they are two questions. `KeptChoice` went to
`state/kept_choices.rs`, the one file that names it, and `CounterType` to a
file of its own in `types/`. Each move changes who reads the name and draws no
line inside the folder. Cutting the folder's own file draws nothing else.
*Held by:* the method's first step for the moves, and the order for the cut.

**5. Grouping is a read, and what it finds is about the things grouped.** An
agent given only the fifteen file names could not tell `recipients`,
`affected_set`, `selection`, `objects` and `players` apart: "which things the
effect hits", five times. Each file had its type's own word, so the trouble is
five families of type, and it goes to the word page. *Held by:* the drawing's
record in the handoff.

**6. Enums read as families show what one name at a time does not.**
`name_sweep_sets.py` listed 71 pairs of enums that share three variant names
or more. Read as 19 families they gave up two enums nothing names,
`KeywordAction` and `ZoneFilter`; a shape, `Condition`'s four arms for what
`HistorySpan` holds as one value; and one thing under two words, `CreateToken`
beside `CreateTokens`. *Held by:* the two tables in the handoff, which the
owner has not ruled on.
