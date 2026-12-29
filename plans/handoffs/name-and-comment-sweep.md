# Handoff — the name and comment sweep

**Opened 2026-12-03** in PR #336's review, when the owner scheduled it: "Let's
schedule this comment/name sweep plan between critical path items, don't want
to sidetrack right now, especially since the fix is in for future PRs (the
blind read)." The pilot landed in #341; this file is the plan for the rest,
and it is deleted, with `plans/name_sweep_coverage.py`,
`plans/name_sweep_sample.py`, `plans/name_sweep_sets.py`,
`plans/name_sweep_classes.py`, `plans/name_sweep_field_readers.py`,
`plans/name_sweep_words.py`, `plans/name_sweep_placement.py` and each
`plans/handoffs/name-sweep-words-*.txt`, when the last
sweep PR lands or the owner stops it, and not while a row of **What holds
each fix afterward** is still planned.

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

**Re-estimated at #343's close: about 26–34 PRs.** The estimate at #342's
close counted the renames, the splits and the citation reader, not the test
helpers, which took #343 of their own. Nothing #343 measured moves the rest:
its lines were the copies' call sites, which no other unit has.

## The pilot

One subsystem: `decision/`, the questions clients are shown (the owner,
2026-12-04; `cards/authoring/` was the other candidate). It measures what the
rest is sized from: tokens per name read, the share of names renamed, lines
touched, and how long the owner's review of the rename table took.

## The method, each PR

- **Where each thing sits is settled before what it is called** (the owner,
  2026-12-16, on `as_logged`: "I'm fairly confident this isn't the only time
  we'll find some code that's 'out of place'. Can such evaluation be a part
  of future sweeps?"). Numbers 300 to 303 of `decision/`'s page 6 reached
  the owner as four names, and what was wrong was the file each was in. So
  this comes first in a unit, right after its walkthrough, which is what the
  unit's code is measured against.
  1. *The sheet.* `python plans/name_sweep_placement.py UNIT --out
     SHEET.txt` writes the unit's folder docs, one sentence for every other
     file, and each function, type and constant of the unit with its doc's
     first sentence, the files that name it and the files it calls into.
  2. *Two fresh readers*, separate and told nothing of what is suspected,
     each read the sheet and no code, and say what does not do the job its
     file and folder say they are for, and whose job it does. They are
     general readers: the `blind-reader` is asked only what a name says.
  3. *The session checks each in the code* and gives one verdict:
     - **moves**, when its file's or folder's own doc leaves it out and the
       place it goes is plain: done as found, a commit for each destination,
       no name changed, so `git diff --color-moved` reads it;
     - **waits**, when it is out of place and where it belongs is a question
       for a unit still to come: filed under **Raised in review**;
     - **stays**, with the reason in a line;
     - **the owner's**, when it changes what a folder is for or which crate
       holds it, as `words/` would (`backlog.md` "2.38").
  4. *The verdicts are the first thing on the unit's first page*, so a name
     reaches the owner in the file it will stay in.

  **Tried on `decision/` as it stood before its five misplaced functions
  moved** (`2f5669f0`). One reader put all five on its list, and the other
  four, saying the fifth could follow. The counts alone do not find them: "no
  caller in its own folder" or "calls another folder more than its own" held
  of 59 functions in 125 and missed two of the five. A reader cost about
  72,000 tokens for that unit's 62 KB sheet. The units to come have sheets
  of 71 to 248 KB (measured 2026-12-16); a unit of several PRs is read a PR's
  files at a time.
- **Names**: each public name's call-site lines, or its declaration when it
  has no caller, read by `blind-reader` in large batches. A call costs about
  130k tokens however many names it reads, so batch (to measure again: **The
  reader's context**, below). A name read wrong or unsure joins a rename
  table.
- **Comments**: only the first sentence of each public item's doc comment,
  read blind beside its name. A sentence that misleads is rewritten.
- The rename table goes to the owner before anything is renamed, **in chat,
  in full**, as well as in the PR body: every row with its old name, its new
  name, what the reader said of each (both are read, the new one in its own
  call), and a real call site with the lines around it, the new name in use
  (the owner, #342's locals table; in context, not one bare line, #343). The pilot's stop sent a summary and asked
  about "Row 10" by number. Then the renames go in as one commit with the
  table in its message
  (`plans/handoffs/process-pr.md` queues the rule).
- **Fields and variants are read as a class, at a use** (the owner,
  2026-12-09, after `decision/`'s first draw). A variant is a miss when it
  leaves a question its enum's name does not answer; one word is not a miss
  in itself (`EntryOffer::Pay` fails, "pay what?"; `DecisionOption::Object`
  passes). A field is a miss the same way, read in the braces at a use,
  where neither its type nor its doc is shown: `{ answered: 0 }`,
  `{ bottom: true }`, `{ source, remaining }`. A doc sentence explains a
  field and rescues no name. `python plans/name_sweep_classes.py UNIT -v`
  lists a unit's field names and one-word variants for the session to sort;
  they are candidates for a reader and the script flags none. The sort goes
  to the owner as the rename table does. Where one role has several words
  in a unit (`n`, `count`, `how_many`), it takes one.
- **A pronoun in a name is asked what it stands for** (the owner,
  2026-12-12, on `AbilityNumberAndText::ObjectHasIt`: "What is 'it'? Why
  wasn't this caught by that simple question?"). Nothing had asked it. The
  owner approved the name from a sketch with the old line above it, and the
  blind reader had the enum's name beside it, so both read the pronoun with
  its answer in view. `python plans/name_sweep_classes.py UNIT -v` lists the
  unit's names that hold `it`, `its`, `them` or their kin, or end in `this`,
  `these` or `those`. Each goes on the unit's word page as a numbered change
  that puts the noun in, or says why the use already names it: "the vast
  majority of the time that means it should be renamed".
- **A name claims what the thing does, and no more** (the owner,
  2026-12-12, on `DecisionOption::ManaType`, one bucket of the generic
  mana split: "if this is only for generic allocation, it should say so
  ... I don't understand why we're okay with names claiming more than
  they do at all"). A thing with one use is named for that use, and the
  name widens in the change that widens the thing. "A later question
  could reuse it" is no reason for the wider name.
- **The session reads a page before the owner does** (the owner,
  2026-12-12, on `count_and_log`: "Count what? Should have been asked and
  fixed before getting to me"). Every name on a page or in a sample is
  asked these, and what they find goes to the owner with candidates
  beside the page, so the owner's read is spent on what a question cannot
  find. The list grows with each kind of mark the owner makes:
  - what does each pronoun stand for;
  - what is each verb's object ("count what?", "accept what?");
  - which sense has a bare `type`, `kind` or `amount` ("`mana_type`, not
    plain `_type_`");
  - does the name claim more than each of its uses, or less;
  - does a list of two things read as a choice between them
    (`ask_choose_objects_or_players`);
  - does a word the unit's renames retired survive in it, the session's
    own candidates included (`prompt_pick_n_even_if_forced` went to the
    owner on 2026-12-12 holding `forced`, the first of four spellings the
    finders had shed: it "raises more questions than it answers,
    particularly what `_forced` means since we took it out of the
    engine!");
  - does it do by hand what Rust has a word for (the owner, 2026-12-12, on
    `recipient_options`, which was a `From`: "it should at least be
    flagged, no?"): a lossless conversion (`From`), the twin that hands
    back the error where the plain one panics (`try_`), one variant's
    accessor (`as_`), an enum of one payload and one empty arm (`Option`),
    a count or an emptiness (`len`, `is_empty`), a getter spelled `get_`.
    It is flagged with the Rust word beside it and never swapped unasked,
    since the Rust word can say less: "`default()` instead of the named
    default constants we have in various types";
  - is the name one function word and nothing else (the owner, 2026-12-12,
    on `ChooseAmountOfManaToPay::of`: "'of what?' Again I ask how this got
    through"). It got through because the session saw it twice and left
    it, "whose type `AmountOf` is written beside it at every use": a type
    beside a name is no reason, since the name is bound bare one line
    later. `python plans/name_sweep_classes.py UNIT -v` lists them;
  - what are the things a plural shape word holds, and why are they here
    (the owner, 2026-12-12, on `offered_numbers` where the numbers are
    amounts of mana a payer can pay: "What are these numbers and why are
    they being offered?"). `numbers`, `values`, `items` and `options` are
    asked as a bare `type` or `amount` is, at each variant that holds one,
    since a word settled where the numbers are only numbers says too
    little where they are amounts of something;
  - what reads each field, and what does every site that fills it pass
    (the owner, 2026-12-12, on three fields of page 3: "why this variant
    needs to carry the mana cost at all", "Is there a compelling reason
    to have it on the variant?", "Why is this an auxiliary field"). A
    field nothing outside tests reads goes to the owner as a question
    about the shape, with the count of readers; a field whose reader is
    not plain from the name gets a doc sentence saying who reads it; and
    a field that holds one kind of thing at one site and another at the
    next (`source`: the spell at a cast, a permanent's replacement effect,
    an Aura entering) is listed site by site before its name is judged.
    A site that passes a value another function built is followed to
    every builder of that value: the first census of `source` read the
    sites that pass `ctx.source` and called it the stack object at nine
    variants, and the rest of a replacement effect builds that context
    with a permanent, which a probe run showed for four of the nine;
  - does a rule send something through this procedure that the engine
    does not ask it for yet (the owner, 2026-12-13, on the same fields:
    "want to make sure the split isn't just overindexing on the Kalitas
    effect counterexample"). A list of today's sites shows the engine and
    not the rules. Before a name claims what every site passes, read the
    rules that run the same steps for another thing: CR 605.3 activates a
    mana ability by 602.2's steps with no object on the stack, which no
    site of `ChooseXValue` showed. A case the rules have and the engine
    does not goes to the owner beside the name, and into the debt list;
  - does the name, or the sentence about it, claim more than every use
    bears out (the owner, 2026-12-12: "overclaiming is worse than an
    inscrutable name because then I pass over it in the review because
    what it names makes sense"). A claim of "always" or "only" in what
    goes to the owner is one a run or a full list of sites has shown;
  - does it hold a word the owner ruled on while another unit was swept
    (the owner, 2026-12-13, on the `Lki` names other units keep after
    `DecisionOption::ObjectLKI` was picked: "there should be some way to
    save this choice so that when we reach those we don't have to
    rediscover this--or worse, decide on a different solution").
    `python plans/name_sweep_classes.py UNIT -v` lists each identifier of
    the unit that holds one, a local or a private type among them, under
    the ruling and where it was made. Each takes the ruling, or goes to
    the owner with the reason it should not. **A ruling that reaches past
    the unit being swept goes into that script's `RULED_WORDS` in the
    round that makes it**, and the unit being swept stays the only one
    renamed.
- **What goes to the owner stands on its own** (the owner, 2026-12-12:
  "you can't just refer contextlessly to some decision I made 2, 3 rounds
  ago, that goes for *any* response", and of "the function under it is
  the rule alone": it "makes ***no sense*** to a reader who can't see 'the
  function under it'"). A decision, an item or a doc's heading is said in
  words each time it is named, its number after. A function is named and
  shown at a line before anything is said about it, and a sentence about
  two functions names both. Whose decision it was is said too: a heading
  in a design doc is not a ruling from this read.
- **A decision of the owner's is asked on a page or in chat, never only in
  this file** (the owner, 2026-12-23, of a page line that said two rules
  "were put to you in the handoff": "I don't read the handoff, that's for
  you, decisions I need to make shouldn't be going there"). This file
  records what was asked and what was answered. A table written here for
  the owner is still unasked until a page or a message shows it.
- **A change is asked with the lines it rests on** (the owner, 2026-12-23,
  three answers on one page). A name another enum shares is asked with the
  other enum's lines beside it: "the context of the other users needs to be
  present when I make that call otherwise I'm doing it blind". An exception
  a pick admits is shown at its line: "in the future when there's an
  exception like this it would be nice to see in context". A rule stated in
  words gets a real line for each thing it tells apart: "The fact there are
  no examples of this is a problem, I can't make an informed decision".
- **Engine work that is a pure fold or merge is not kept out of a sweep PR**
  (the owner, 2026-12-23: "Shouldn't exclude engine work if it's a pure
  fold/merge"). Before a fold is called pure, the session lists where the
  two things differ, from the code, and a fold that changes what a card does
  goes back to the owner as a shape question with those differences on it.
- **Every name that holds an id says `_id`** (the owner, 2026-12-28, group
  12 change 2 of `types/effects.rs`'s page, against the session's pick of
  marking the whole object instead: "it muddies things too much to have to
  think about whether something is a reference or not, and `_object` is not
  universal (like what would the suffix be to delineate a PlayerId from a
  Player? Players aren't objects so `_object` wouldn't work)"). A field, a
  parameter or a local that holds one `ObjectId` or one `PlayerId` ends
  `_id`, one that holds several ends `_ids`, the bare `id` stays, and so
  does a suffix that says which id, as `_definition`. The plural and the
  timing are the session's reading, put to the owner the same day: each
  unit does its own names as it is swept, in a commit of its own, and the
  units already swept get theirs in the consolidation step. The rule is by
  type and `RULED_WORDS` reads words, so nothing gates it yet.
- **A "not run" on a page is checked on the machine the day the page is
  sent** (the owner, 2026-12-28, of a page that argued from reading the
  lints "since the laptop has no Rust" on a day it had Rust: "So I'm
  confused"). What can be run is run, in a probe with a control, and the
  page says which it was.
- **A blind reader is asked what a name says, never what the code does**
  (the owner, 2026-12-12, on two runs asked whether a game would run
  differently with a line deleted: "Aren't they only for names? Like who
  cares if they 'think' it'll change how a game runs, the way we check that
  is by changing it and running a game, what's the point of the speculation
  at all, especially from a reader that explicitly has low context?"). A
  claim about behavior is checked by changing the code and running it, and
  until then it is said as read in the code and not run.
- **An idea the rules spell as two words is named in this order** (the
  owner, 2026-12-12, on "object or player" and "spell or ability": "I like
  the 3 step order"). First the role or the event, so the pair never
  appears: `payer`, `source`, "during resolution". Else the one word the
  code already has for the pair, when it has exactly one. Else both words,
  with "and" where both may be present and "or" where exactly one is. A
  pair the code spells two ways (`StackEntry` and `stack_object`) is a
  finding for the unit that declares it.
- **Who reads each field is counted before the unit's word page** (the
  owner, 2026-12-11, after `decision/` went four rounds of names for a field
  that was the wrong shape: "that seems like something we should have picked
  up in the initial doc?"). Three rules, on every unit.
  1. *The census.* `python plans/name_sweep_field_readers.py UNIT` counts,
     for each payload of the unit's enums, the patterns that take it whole,
     match an arm of it, or skip it, in three classes of reader: the engine
     and its clients, the players that stand in for a person (the random
     provider and the tests' helpers), and tests. It flags a payload that no
     engine or client code reads, and one whose readers only ever match the
     same arm. **A flag is a candidate, never a verdict** (the owner: "some
     of these seem like false positives, like surely `OrderTriggers::tier`
     and `Vote::vote_count` will eventually graduate out of test-only code
     right?"). The session gives each flagged payload one of the five
     verdicts in the script's doc, from the evidence it prints. Three are
     questions of shape and go on the unit's first page, ahead of any name:
     one fact of a bigger type, a repeat of what its reader already has, and
     a value that never varies and no rule varies. Two stay with nothing
     asked: rules data waiting for a reader or for a card, and an identity
     that `==` reads.
  2. *A unit's doc that admits a debt is a finding for the first page*:
     "predates the rule", "its own piece of work", "for now".
  3. *A vague word that is not Magic's* ("recipient") is checked for
     covering two Magic things before a second name is offered.
- **A walkthrough and the unit's words come before its sample** (the owner,
  2026-12-10, after `decision/`'s second draw: "feels like the only way to
  be comprehensive"). Two steps, on every unit ("it would be useful in every
  module").
  1. *The walkthrough* is the doc comment at the top of the unit's module:
     what the module is for, its pieces, one thing followed start to finish,
     the rules it keeps. It has no section of words the owner happened to
     stop on: such a list "only exists because of the pass of the 60 I did
     before this" and "inherently overindexes".
  2. *The word page*: every word the unit's names are built from, sorted by
     what it names, each with its names and what it means in the unit
     (`python plans/name_sweep_words.py UNIT --groups
     plans/handoffs/name-sweep-words-UNIT.txt --page OUT.html`). The session
     writes the groups file; the script takes every name, count and code line
     from the tree and refuses a file that leaves a word out. **What the
     owner answers is numbered changes**, each with what changes, why, a real
     line of code today and the same line after, and what it touches; a
     flagged word names the change that answers it or says it is left as it
     is and why, and the script refuses a flag that does neither. The first
     page flagged words and kept its proposals in loose paragraphs, and the
     owner could not answer it: "The members of each group don't have
     proposed changes, just highlights of potential issues so I don't even
     know what I'm saying yes or no to" (2026-12-11). **A change the owner
     has not settled shows more than one real line, and each candidate under
     the line it changes**, lettered, with the session's own pick last (the
     owner, on the second page: "can I see other callsites and options?").
     **A number the owner has seen never moves within a unit, and neither
     does the page's order**: "that's an easy way for me to completely lose
     what a number is referencing". A change a round splits keeps its number
     with a part (27.1, 27.2), and a round's answered changes fold under
     their group. **Since 2026-12-28 no change gets a part again**: a
     follow-on question takes the next whole number at the end of its group
     and names its parent in its first sentence. `types/effects.rs`'s second
     page hung each follow-on on its parent as a part, and in a reply a
     group's number went in front, so "1.1" was a part under one heading and
     group 1's change 1 in the next sentence (the owner: "Feels like
     something that can get out of hand and become self-defeating"). The
     parts already seen keep their numbers. **From the next unit on, changes are numbered from 1 in
     each group**, and a new one goes at the end of its group: `decision/`'s
     second page gave its new changes 32 to 44 and placed them among the
     old, and the owner had to answer 43 and then 6 ("unacceptable").
     The script numbers them so since `types/effects.rs`'s page: a change is
     answered as "group 3, change 2", a flag names another group's as
     "change 2 of group 5", and a group may hold changes and no words (a
     unit's shape questions, the tables across units). `decision/`'s groups
     file was numbered in one run and names what its PR renamed, so it no
     longer builds. The blind read runs on the
     names the owner picks, before anything is renamed.
  The sample stays the closing check, at the bar it has: "any
  hesitation/misses are probably bad. The engine is only going to get more
  complex so any misunderstanding now is going to amplify and compound over
  time." A word list cannot find a name whose words are fine and which says
  less than the thing, a doc sentence that does not answer, or a function's
  shape: 7 of the second draw's 16.
- One subsystem per PR. A sweep PR may run past the 1,500–2,500 band
  (`engineering-practices.md#sizing-a-phase`): it adds no behavior, and its
  review is lighter than an engine PR's (the owner, 2026-12-06, at #344).
  **And one PR per subsystem, however many rounds it takes** (the owner,
  2026-12-12): "I'm not reading these rename PRs line by line, that's why we
  did this whole sampling thing/consolidated read". The sample and the whole
  read are the review, so a second PR for a later round buys nothing: "just
  churn". `decision/`'s third round was opened as a second PR stacked on the
  first, and was folded back the same day.

The recurring comment sweep (`engineering-practices.md#the-comment-sweep`, every
15–20 PRs) reads for comments a later change made stale: numbers, tenses and
history words. This one reads for whether a cold reader understands them, so a
sweep PR can run both over its subsystem.

## When a unit is done

**Added before #344's merge** (the owner, 2026-12-06), after two backtracks.
"Every name read" is a claim nothing can check, so each miss found later
reopened a unit. A unit is done at a miss rate, and the owner's reading
measures it.

- **The closing sample.** 60 names are drawn by seed from the unit's
  inventory, each shown at a real call site with the lines around it and its
  doc comment's first sentence
  (`python plans/name_sweep_sample.py UNIT --seed N`, with `--html` for one
  page). The owner marks each item that fails **What a miss is**, below.
- **The owner names the seed** (2026-12-07), after the PR's last commit that
  touches a name, and a new one for every draw. A seed the session knows
  while it works is a list of the 60 names to polish, and the sample then
  measures those 60 and not the unit. The session reads each drawn site
  before the owner does, and from the draw on it changes only the script: a
  site that is another item's use of the same word is the script's to fix,
  and a drawn name is not touched until the owner has read it. A draw read
  on after a miss keeps its seed. A redraw after a class is fixed takes a
  new one.
- **What is drawn** (the owner, 2026-12-07: "Those need coherence too"): the
  inventory's public names and private functions, and with each function its
  parameters and locals. A drawn function is shown whole below its use, its
  signature and its body's first 40 lines, since a call names neither a
  parameter nor a local. Every function is as likely as any other name and
  all of its insides are read, so they are read in their own share of the
  unit with no ratio chosen. They are about two thirds of each swept unit's
  names. The item is still the drawn name, and it fails on any name inside
  it. A test function's locals are not drawn.
- **A name is drawn however far it travels** (the owner, 2026-12-09: "let's
  draw from everything"). The draw considered beside it was only the names
  another folder uses, which would weight the sample toward what most
  readers meet. It would also stop drawing what only tests call, and
  `OrderLibraryCards::source`, one of `decision/`'s three misses, is such a
  name.
- **A use shows its subject** (the owner, 2026-12-07, on
  `limit.an_allowed_pick(..)`): where the drawn name is a method called on a
  local or a parameter, or a field read off one, the line that declares that
  subject is shown above the use. "A perfectly good name in context could be
  a miss due to a bad name": the drawn name is read with its subject known,
  and a subject whose own name does not read is listed beside the count,
  against the unit that owns it.
- **What a miss is.** The owner reads the use before the doc sentence and
  says what the name is or does: what a function does to what and what comes
  back, what a field holds, when a variant is the case. Then the sentence,
  and for a function each parameter and local in its body. The sample shows
  the use alone and folds the sentence and the body away below it (the
  owner, 2026-12-07: "it's very easy for me to accidentally read the
  answer"). An item is a miss when:
  - the owner could not say it without guessing: "of what?" (`lines`,
    `answered`), "which one?" (`source` beside `paying_for`), a word that
    means something else elsewhere in the project, an abbreviation to decode;
  - the owner was sure and the doc sentence says otherwise;
  - the doc sentence is false to the code shown, restates the name, or tells
    history or plans;
  - a parameter or local of the function shown fails the same test.

  In doubt the test is a diff: reviewing one that held these lines, would
  the owner open another file? Yes is a miss, and so is a hesitation. Not a
  miss, and listed beside the count: a word as clear as the one the owner
  would have chosen; a rules term the CR defines; another name in the
  snippet, which was not drawn at random and is fixed uncounted; the file or
  folder the use sits in (`words/`); a bug or a design objection; a snippet
  that shows the wrong thing, which is the script's and is replaced. Each miss comes back with a few words of why,
  which name the class its fix searches for.
- **What a pass does not say.** A name read alone cannot disagree with
  another. Whether one concept has one word is **Before `types/effects.rs`'s
  renames**' reading.
- **The bar is 5%** (the owner). No miss in 60 puts the unit's rate under it:
  with no miss in *n*, the 95% bound is about 3 in *n*. One miss, and 35 more
  are drawn down the same order (`--skip 60 --count 35`): one in 95 passes.
  Two, and 31 more: two in 126. Drawing on after a miss loosens the bound, so
  a unit at exactly 5% passes about one time in twelve, not one in twenty.
  Those three counts fit a unit of any size. The script prints the exact ones
  for the unit drawn, which are smaller, since a name read is no longer among
  those left: 53, 82 and 108 for `decision/`'s 351 names.
- **What a result says** (the owner's question, 2026-12-10: "how do we know
  the sampling is sufficient?"). The sample measures the unit and finds no
  name: a given poor name is drawn with the chance of the share read, 60 of
  351 in `decision/`. The class fix does the finding, and the sample says
  whether it worked. Every draw prints its reading. None marked in 60 of 351:
  as likely as not 3 or fewer poor names are left, and 15 or fewer at 19
  chances in 20. One marked: 8 and 24. Two: 13 and 31. The reading takes the
  owner to catch every poor name shown, which nothing measures, and counts a
  name used 500 times as one name.
- **Each kind in its share** (the owner, 2026-12-10). The first draw's misses
  were all fields and variants, and a draw where every name is as likely can
  give a kind few names by luck: a kind that holds ten poor names among 351
  goes unmet by 60 about one time in seven. The draw now spreads fields,
  variants, functions, and types and constants evenly down the seed's order,
  so 60 of `decision/` are 20, 17, 19 and 4. It is each kind's own share and
  no ratio is chosen. A kind where misses gather is still read whole as a
  table (`name_sweep_classes.py`), which a sample does not replace.
- **A 3% bar, costed and declined 2026-12-10** (the owner raised it, and on
  these counts: "we can stay at 5%"). `--bar 3 --to-the-bar` draws it. It asks for none
  marked in 83 of `decision/`'s names, one in 127 or two in 164, and 87, 135
  and 176 of `types/effects.rs`'s 572. With none marked in 83, 10 or fewer
  poor names are left at 19 chances in 20, where 60 says 15. A unit of
  `decision/`'s size that holds 18 poor names passes 1 time in 100, against 5
  under the 5% counts above. One that holds 4 passes 78 times in 100 against
  89: the other 22 stop it for a class on three names that share none.
- **Three misses mean a class was missed.** The class is found and fixed
  across the unit by search, and a new sample is drawn under a new seed.
- **A unit whose redraw fails is read whole** (the owner, 2026-12-12, after
  `decision/`'s third draw read 5 of 60 behind 16 of 60: "if it's manageable
  on my end might be the way the rest of the sweeps have to go, to be
  sure"). `python plans/name_sweep_sample.py UNIT --seed S --whole
  --read-already FILE` shows every name the owner has not read at a use, in
  the order the unit's files declare them, so an enum's variants and a
  struct's fields sit together. FILE is the `--list` of each draw the owner
  has read, kept as `plans/handoffs/name-sweep-read-UNIT.txt`, and a name is
  left out only under the name it was read with. `--skip` and `--count` cut
  the read into sittings at a file's or a type's edge, and a number holds for
  as long as the unit's names do, so no name changes until the last sitting
  is read. The marks are fixed with their classes, as a miss is. The unit is
  then done: every name has been read, so no sample follows. Whether the
  next unit starts here in place of a sample is the owner's to say once
  `decision/`'s whole read has been timed.
- **A miss is fixed with its class.** It is renamed in context, as a rename
  table's row is, and where it names a class (`lines` "of what", #343) the
  unit is searched for that class. The unit is not read again.
- **A miss found after a unit passes is inside the bar.** It is fixed in the
  PR that finds it and reopens nothing.
- **A unit closes with two things for people to read** (the owner,
  2026-12-16), after its last name is settled:
  1. *Its lessons*, a section of `plans/sweep-lessons.md`, written for the
     next unit and for code in general. A lesson that is a rule for any code
     goes into `engineering-practices.md` with it.
  2. *Its share of the engine map*: for its folder, what the code there does
     in words, and recorded cards whose path runs through it. The map is one
     a person can open and follow a card through, down to each function, with
     the docs beside it. Its first version, with `decision/` as the first
     folder, is a PR of its own (**Order**).
- **The goal list is closed.** What the sweep fixes is the rows of **What
  holds each fix afterward** as #344 leaves them. A goal raised later gets a
  pass of its own after the last unit, sized then, and no swept unit is read
  again for it. **One was raised by the owner for the units to come**
  (2026-12-16): where each thing sits, the first step of **The method, each
  PR**. Of the swept units, `decision/` was read for it while the step was
  tried, and the authoring words and test helpers were not.

Each unit's draws, as they are read. **Result** is one of `passed`, `not
passed` and `to read`, and a unit's last row is its state: the code map
(`python plans/code_map.py`) shows it on every box, through
`name_sweep_coverage.py`'s `unit_states`.

| Unit | Seed | Drawn | Misses | Result | |
|---|---|---|---|---|---|
| `decision/` | 1861 | 10 read of 60 | 3 | not passed | read 2026-12-07 and stopped at ten: a class was missed |
| the authoring words and test helpers | 1861 | 60 | | to read | drawn 2026-12-07, in the order `--uniform` now gives |
| `decision/` | bioshock | 60 | 16 | not passed | read 2026-12-10, all 60, about an hour: **`decision/`'s second draw**, below. Drawn 2026-12-10 after the class fix, each kind in its share: 20 fields, 17 variants, 19 functions, 4 types. The session read the 60 sites: one, `ScriptedDecisionProvider::is_empty`, was a `Vec`'s `is_empty`, and the script now reads such a call by its receiver |
| `decision/` | corvo | 60 | 5 | not passed | read 2026-12-11, all 60: **`decision/`'s third draw**, below. Three more raised beside the five. The session read the 60 sites by script: each showed the drawn name |
| `decision/` | corvo, the whole read | 313 | | passed | read 2026-12-12 to 2026-12-15 in six sittings: **`decision/`'s third draw, the owner's rulings** and each page's own sections, below. Every name the corvo draw did not show under the name it has now, in the order the files declare them |

**`decision/`'s first draw, read 2026-12-07.** The three misses:
`PayAsItResolves::any_amount_of` ("of what?": it holds mana, and the name
does not say), `EntryOffer::Pay` ("pay what?": the owner's `PayCost`), and
`OrderLibraryCards::source` (a guess, and no doc names it). Beside the
count: `words/`, the folder one use sat in, and `limit`, the subject of
another in `autopilot/random.rs`.

- **Where they sit.** Six of the ten were fields or variants and held all
  three misses; four were functions or methods and held none. The draw is 35
  fields and variants of 60, the authoring unit's 1 of 60, so that unit's
  read is the one that says whether the functions held.
- **The classes, counted over the unit.** Of 116 public fields, 7 have a doc
  comment of their own, 62 are named by a sentence of their variant's or
  struct's, and 47 by neither. Of 98 variants, 26 are one word. Five doc
  sentences say only the name. `source` is a field of 22 variants in
  `question.rs`, "the object whose spell, ability or effect asks", written
  out in 18 of their docs and in no one place.
- **The blind reader did not find them.** Given the ten uses, one run, it
  read one of the three misses low and the other two medium, which
  `/pr-handover`'s bar passes. Asked whether a reviewer would open another
  file, it flagged two of the three and four the owner did not count.

### `decision/`'s fields and variants: the design stop, 2026-12-09

The class fix for the first draw's three misses, by search and not by a
second reading of the unit. **Nothing below is decided but the two rulings**;
the sort and every candidate are the session's, for the owner to correct, and
each correction is recorded here with its few words of why, since they
calibrate the reading of the eight units to come.

**The owner's rulings, 2026-12-09.**

- A variant is a miss when it leaves a question its enum's name does not
  answer. One word is not a miss in itself. `EntryOffer::Pay` fails ("pay
  what?"); `DecisionOption::Object` passes.
- `DecisionOption::Object` and `DecisionOption::Player` "read fine here" and
  stay.

**The counts, reproduced** by `python plans/name_sweep_classes.py decision`,
which reads the declarations, and with `--uses`, which reads rust-analyzer's
index. 116 public fields under 58 names: 7 with a doc of their own, 62 named
in a sentence of their variant's or struct's doc, 47 by neither. 98
variants, 26 of one word, with 1,127 uses, tests included: `Object` 509 and
`Player` 168 stay, which leaves 24 variants and 450 uses, `Action` 151 of
them. Five doc sentences say only the name, all `DecisionOption`'s:
`Player`, `Color`, `CounterType`, `AlternativeCost`, `AdditionalCost`. Not
in the first count:

- six variants have no doc comment at all, `ScriptedResponse::Number` and
  `DecisionKind`'s first five, so those five's three fields are among the 47;
- eight of the 47 are one field, `metadata`, on variants whose doc writes
  `metadata.source` and never `metadata`;
- two docs write `source` for a variant that holds only `metadata`
  (`ChoosePlayer`, `SelectObjectsWithinATotal`).

**The sort of the 24** (the session's). What separated them: a variant that
reads "an *enum* that is a *variant*" leaves no question (`DecisionOption::
Object`, an option that is an object), and neither does the CR's own word
for the thing. A verb with no object, or a participle with no subject,
leaves the question the ruling names, unless the enum's name supplies it
(`PriorityAction::Pass` passes priority). The two tests can disagree, and
the close calls are where they do.

**The blind reader's column ranks nothing.** It is there because the method
shows it. It read the ruled miss `Pay` at medium and would not have opened a
file, and it gave four of the five renames below the same grade as the name
they replace. A candidate's evidence is the owner's read at the call site.

| Variant | Uses | Leaves a question? | Why | The blind reader, one run |
|---|---|---|---|---|
| `EntryOffer::Pay` | 7 | yes, ruled | "pay what?" | medium |
| `ScriptedResponse::Take` | 2 | yes | "take what?", `Pay`'s shape | low, a guess |
| `RunStop::Diverged` | 5 | yes | "what diverged?": its siblings carry their subject (`LogSpent`, `SetupRefused`) | medium, "what it diverged from" |
| `ScriptedResponse::Choose` | 2 | close, no | "choose what?" by the verb test. But both uses are in `provider.rs`, and the name a test meets is `expect_choice`, 468 calls: `Picks`, the word `LoggedAnswer` and `UnaskedAnswer` use, would make that method build a `Picks` | medium |
| `ReplacementOption::Ability`, `::Counter`, `::Rule` | 8, 10, 4 | close, no | each is a replacement option that is one. Against: Magic's "counter" is also a verb, and their sibling says `FromResolution`. A rename moves trace text and mirrors `ReplacementInstanceId` in `engine/replacement/`, a later unit, whose arms are `StaticAbility`, `Counter`, `GameRule` | low, read together |
| `EntryRole::Controller` | 8 | close, no | a role that is controller; its one engine call also passes `chosen.controller`, who is the chooser | low, "could be read as the chooser" |
| `DecisionKind::Vote`, `::Discard`, `::Scry` | 18, 17, 16 | close, no | the CR's keyword actions (701.38, 701.9, 701.22). Against: verbs with no object, where most of `DecisionKind`'s variants are a verb and its object (`ChooseColor`, `OrderTriggers`), and `Scry` asks only which cards go to the bottom. A rename moves the decision log: `as_str` writes a kind's name and a replay compares it | medium, high, medium |
| `DecisionOption::Action` | 151 | no | an option that is an action; 140 uses write `PriorityAction::` on the same line. Its doc says "A game action", which is `GameAction`'s word, and is rewritten | high |
| `PriorityAction::Pass` | 54 | no | the enum's name answers | high |
| `ScriptedResponse::Number`, `::Allocation`, `::Order` | 3, 2, 2 | no | nouns, and `LoggedAnswer`'s words | high, medium, medium |
| `DecisionOption::Number`, `::Modes`, `::Color`, `::Word`, `::Pile`, `::Trigger`, `::Replacement` | 23, 9, 17, 27, 11, 17, 30 | no | an option that is one, as `Object` is | high or medium |
| `TriggeredAbility::Delayed` | 7 | no | CR 603.7's word | medium |

**The candidates**, each read blind in a call that showed it alone. The
table with each at a real call site goes to the owner in chat and in the PR
body (**The method, each PR**).

| Now | Candidates | The reader on each |
|---|---|---|
| `EntryOffer::Pay` | `PayCost`, the owner's word | medium, read right |
| `ScriptedResponse::Take` | `TakeTheOneOption`; `TakeTheOffer` | medium, read right; low, a guess. The method stays `expect_take`, beside `ask_take_or_leave` |
| `RunStop::Diverged` | `ReplayDiverged`; `LogDiverged` | medium, read right; medium, "which log" |
| `ScriptedResponse::Choose`, if the owner rules it a miss | `Picks` | medium, read right |
| `ReplacementOption`'s three, if ruled | `FromAbility`, `FromCounters`, `FromRule`, read; `FromStaticAbility` and `FromGameRule`, the engine's words, not read | medium; low; low, each read right |
| `PayAsItResolves::any_amount_of`, the first draw's field miss | `any_amount_of_mana`; `mana_unit_of_any_amount`; `unit_paid_any_number_of_times`; `repeatable_cost` | low, all four. The last two were read right, as guesses |

**`any_amount_of` has no candidate that reads.** The value is the unit paid
any number of times, Leyline Tyrant's {R}. It is written `any_amount_of` on
24 lines in ten files: this field, `Primitive::Pay`'s field in
`types/effects.rs`, the next unit, and the three parameters that carry it
between them (`ask_pay_as_it_resolves`, `offer_payment`, `payment_words`),
where it is bound as `unit` twice. `AmountOf::AnyAmountOf` holds the same
unit. One role, so one rename for all of them, in this PR or with
`types/effects.rs`; and the word is the owner's, as `PayCost` was.

**Fields: does a sentence of the variant's doc count as explaining one?**
Three of the 62. `ChooseModes::words` is defined outright ("`words` is each
mode's line of the announcing ability's text"). `ChooseEnteringDefender::
object` is the subject of its sentence and never defined ("`object` is put
onto the battlefield attacking"). `PayAsItResolves::any_amount_of` is
defined, and was still the owner's miss at its use. By the text, 44 of the
62 are followed by "is", "says" or the like and 18 are only used. The
session's recommendation: the sentence counts, defined or used, since a
variant written on one line has no room for a doc on each field; and it
rescues no name, since a use is read before any doc. The other reading
gives every field a `///` of its own, which an editor shows on hover at a
use and a variant's doc does not: about 110 doc lines, and about 150 more
to open `DecisionKind`'s one-line variants to one field a line.

**Fields: the names are not sorted yet.** The counts above say where a doc
is. Two of the first draw's three misses were fields that failed at the use,
and a doc changes neither. The 116 fields have 58 names (`source` 24,
`metadata` 10, `object` 6, `paying_for` 4), so the same sort the variants
got is 58 rows, each at a use. The ones a first pass would bring: `answered`
and `line` on `RunStop`, which **What a miss is** already names; `n`,
`count`, `of`, `bottom`, `why`, `written`; and `OrderCostReductions::source`,
"the spell or ability whose cost they reduce", beside `OrderCostPayments::
paying_for` for the same object. Whether the build sorts them before the
redraw is the owner's: the brief asks for docs on fields, and the redraw
draws fields as readily as it did the first time.

**What the build does with the answers.** The renames, one commit. Then the
doc sentences: the 47 fields no sentence names, the five that restate, the
six undocumented variants, and `source` once. That sentence goes on
`DecisionKind`'s own doc and points at `DecisionKind::subject`, which
already owns the contract across `source`, `paying_for`, `object` and the
rest; the 21 variants that hold a `source` and the ten that hold it as
`metadata.source` keep only what is particular to each. The 22nd `source`
in the file, `ReplacementOption::FromResolution`'s, is the card an effect
came from, and says so itself. The stop is about 365 lines, this section and
the script; the build about 40 lines of renames and 80 to 110 of doc
sentences, more if the field names are sorted. Under the band either way.

**What a rename here moves.** The trace writes an option by `{:?}`, its own
or its priority action's, unless it is an object or a player
(`engine/trace_records.rs`'s `render_option`), so `ReplacementOption`'s
three would move trace text. A kind is written by `as_str` to the decision
log and the trace, so `Vote`, `Discard` and `Scry` would move both. The
three renames the session brings move no line: an offer is not written, and
`ScriptedResponse` and `RunStop` reach no log.

**The owner's answers, 2026-12-10.** `EntryOffer::Pay` is `PayCost` and
`RunStop::Diverged` is `ReplayDiverged`. `ScriptedResponse::Take` is
`TakeTheOnlyOption`, the owner's word over the session's `TakeTheOneOption`:
"`One` is kind of ambiguous to if there are other options". So a count word
in a name has to say whether it is all there is. The other 21 one-word
variants were shown and not moved. The method stays `expect_take`. The
blind reader read all three right at a use, medium, medium and high.

**The fields, sorted 2026-12-10.** Of the 58 names, eight rows went to the
owner as leaving a question at a use. Each word below is the owner's, or the
session's where the owner let it stand, with the owner's reason where one
was given.

| Was | Is | The question it left, and the owner on the word |
|---|---|---|
| `RunStop::LogSpent::answered` | `answers_replayed` | "answered what?" |
| `RunStop::ReplayDiverged::line` | `log_line` | "line of what?" The session's `at_answer` was "still ambiguous" |
| `RunStop::SetupRefused::line`, `::written` | `line_number`, `line_text` | a number or the text; `line_text` over the session's `line_as_written` |
| `Scry::n`, `EntryOffer::PutCounters::n`, `ChooseSacrificeForCost::count` | `how_many` | three words for one role, which `ChoosePile::how_many` already named |
| `SelectObjectsWithinATotal::of`, `Rejection::TotalOutsideTheLimit::of` | `total_kind` | "of what?" The owner over the session's `total_of`: "something to impart this is about what kind of total this is". `_kind` and not the owner's other word, `_type`, which is the CR's for a card type |
| `OrderLibraryCards::bottom` | `to_bottom` | "bottom what?" The owner's, over the session's `going_to_the_bottom` |
| `AllocatePreventionAmongSources::remaining` | `prevention_amount_left` | "remaining what?" The session's `prevention_left` was "too vague": the word has to tell prevention points from prevention shields |
| `OrderCostReductions::source` | `paying_for` | the object `OrderCostPayments` calls `paying_for`. The owner: "reads better as a plain `for`", which Rust reserves; then, of `cost_of`, `paying_for` and `reducing_cost_of`, "I like `paying_for` the most" |

Each function parameter that carries one of them took the same word
(`ask_scry`, `order_scry_group`, `ask_select_objects_within_a_total`,
`ask_choose_sacrifice_for_cost`, `ask_allocate_prevention_among_sources`).
The blind reader read all seven new names right at a use, two high and five
medium. Looked at and left: `source`, which `DecisionKind`'s doc now defines
once; `metadata`, vague, and half a fix without its type `ChoiceMetadata`;
`attacker_id`, the unit's one `_id` field and the combat code's word on 74
lines, so that unit's; `ChooseAmountToPay::of`, whose type `AmountOf` is
written beside it at every use; and `any_amount_of`, above.

**The doc sentences.** Every field in the unit is now named by a doc of its
own or by its variant's or struct's sentence, but for the ten `metadata`,
which `DecisionKind`'s doc defines once. No variant is undocumented and no
sentence says only its name (`python plans/name_sweep_classes.py decision`).

### `decision/`'s second draw, read 2026-12-10: 16 of 60, and a stop

The owner read all 60 in about an hour and marked 16, with notes on 22
more. **Nothing is renamed from this read.** It is the second failure, on
classes the first did not name, which the PR's brief made a stop to rethink
the method; the owner's words on finishing were that the codebase looks
unfixable and that a restart or a rewind is on the table. What the read
found is recorded here whatever is decided.

**The 16, by what caused each** (the session's sort; the words quoted are
the owner's).

- *A word the engine coined and the owner was never given*, nine:
  `ChoiceMetadata::open` (9, "should be `non_secret` or something");
  `ChooseAuxiliaryZoneChange` (10, "almost too generic to be useful": the
  player is choosing what to sacrifice to devour) and its `entering` (44,
  "complete and total miss"); `ReplacementOption::FromResolution` (20, "what
  option is there?") and `DecisionOption::Pile` (28, "why is this a
  `DecisionOption` if it's simply a reference to a specific pile?");
  `ui_label_in_list` (21, "I don't know what `label` means");
  `allocate_unless_forced` (43, "I don't know what `forced` means");
  `AllocatePreventionAmongSources` (53, "bare `Sources` is ambiguous":
  `…AmongDamageSources`); `DecisionContext::rejected` (57, and why it is on
  every context).
- *A name that says less than the thing*, four: `EntryRole::Controller` (6,
  the doc says an opponent and the name does not; "kind of hate `EntryRole`");
  `Delayed::refers_to` (11, "to what? An object? A player?");
  `SelectRecipients::recipient` (14, "why is it non-plural?");
  `ScriptedDecisionProvider::is_empty` (52, `queue_is_empty`).
- *The doc sentence did not answer*, two: `ChooseManaToPayGeneric::mana_cost`
  (32: the page showed the variant's sentence, which describes the question,
  and the owner took it for the field's; the field is the whole mana cost, as
  the owner first read it) and `ScriptedResponse::Order` (49, "what does 'the
  items, first first' even mean?").
- *A function's shape*, one: `indices_of_options` (2): `options` and `chosen`
  are one type, and `index_of_option` takes four positional arguments. Rust
  has no named arguments, and an editor's inlay hints do not reach a diff.

**Beside the count, the same words again.** `DecisionKind` beside
`DecisionOption` "read similar" (16, 3); `forced_allocation` and
`number_unless_forced` (27, 58: the word is in eight names on 76 lines);
`AbilityUiLabel` (7, and why it is declared in `decision/`);
`ask_allocate_prevention_among_sources` (55); `buckets` (18, "has *always*
been suspect to me", 398 lines in 37 files); `AttackerTarget` (38, "Target"
outside the rules' meaning of it); `metadata` (35); `DecisionContext::kind`
(59, `decision_kind`). So nine of the 16 misses and eight of the notes come
down to about ten words. The rest of the notes: `TotalLimit::an_allowed_pick`
(12) was read as a boolean check and returns a pick, so it is a miss the
owner did not count; `dp_for` (33) was read as creating a provider and looks
one up; `CouldNotComplete` wants `Action` (42); `SetupRefused` or
`InvalidSetup` (34, "on the fence"); `TriggeredAbility` and
`DecisionOption::Trigger` (37, 60: an engine noun declared in
`decision::question`); `ScriptedExpectation` belongs with the test helpers
(51); a drawn type should show its definition folded, as a function shows
its body (22, the script's). Two are other units' names: `subject_object`
(26, the pipeline's) and `line.line` (29, the scenario loader's). Four are
questions about the design and no name's fault (15, 16, 41, 50).

**What the session's own instruments said of these.** The design stop
sorted `EntryRole::Controller`, `ReplacementOption`'s three and `metadata`
as close calls to leave, and the blind reader read every renamed name right.
Neither predicted this read. **The blind reader did not find them**, above,
said so of ten names; it holds of sixty.

**What the session takes from it**, for the owner to rule on. A draw is 60
unrelated names, and it met the same ten words twenty times. The misses are
not a class a search finds: they are words, and a word is ruled on once.
Four of the notes ask what a thing is for, which no rename answers. So the
unit of the owner's reading may be the unit's vocabulary, each word with its
meaning and two or three uses, after a page on how a question travels (the
kind, its options, the answer, a rejection); the names follow from the
words, and the draw goes back to being the check at the end.

### `decision/`'s walkthrough and words, 2026-12-10: with the owner

The owner took that direction, with a caution: "this would be like the 5th
change to this process before we've finished the first module with it,
always at least a little concerning to have that kind of churn this early".
So the change is the one bullet in **The method, each PR**, and the sample,
its bar and the seed rule are as they were.

- **The walkthrough is written**: `mtgsim/src/decision/mod.rs`'s doc
  comment.
- **The word page is with the owner and nothing is renamed from it.**
  `decision/`'s 351 names are built from 282 words, a function's parameters
  counted. The session sorted 152 into 13 groups, flagged 39 rows and
  proposes 31 numbered changes; 80 are the rules' own words and 50 plain
  English (`plans/handoffs/name-sweep-words-decision.txt`). 254 of the 282
  are in another unit's names too, so a ruling carries. The owner's answers
  come by change number and are recorded in the next section.
- **`forced` stays apart from an elision, whatever it is called.** The owner
  asked whether it should be `_forced_by_engine` or `_elided` (2026-12-11).
  The session's answer, not yet ruled on: forced is one legal answer and
  assumes nothing beyond the option list; an elision is several legal
  answers the engine claims leave one game, on a premise an audit checks
  (`plans/elisions.md`). The game forces the first and the engine chooses in
  the second, so "by engine" names the wrong one. Change 12 is the page's
  proposal.
- **For `oracle/`'s unit**: `ability_ui_label` reads an object's effective
  abilities and `engine/resolve.rs` calls it for a resolving ability's text,
  so the function is no part of asking a question; the value belongs on the
  option, which an entering object's abilities require (CR 614.12).
- **What the session would change, largest first**, each the owner's to
  rule on: `DecisionKind` to `Question`, on 1,363 lines; `buckets` and
  `items` to `options`, the word being on 445 lines; `forced` to "only
  legal", 247 lines; `Select` to `Choose`, 160 lines; an asker named `ask_`
  and its question's name, nine askers on 42 lines; `source` kept to one
  meaning of its four. It would leave `dp`, on 2,839 lines, and `metadata`.
- **A central map is wanted and not designed**: "we should probably have a
  central doc that conglomerates all of these into a more comprehensive
  engine map (I was complaining about the current one's inefficacy
  recently)". The session's proposal, not ruled on: a page generated from
  the module doc comments with a `--check`, so that each walkthrough has one
  copy, beside or in place of `plans/engine-map.md`. Of the crate's twelve
  top-level modules, seven have no module doc today. The owner's answer is
  in the next section.

### `decision/`'s words, the owner's first answers, 2026-12-11

The owner answered all 31 changes and commented on ten rows the page had
proposed nothing for. The
groups file holds each answer in the owner's words (`said:`), each change's
state (`status:`) and, for an open one, its candidates and the session's pick;
the page is rebuilt from it. It now has 44 changes: 19 settled, 23 open and 2
withdrawn. **Nothing is renamed yet**: the renames are one commit, made when
the open ones are picked and the picked names are read blind.

- **Settled as proposed**: 1 (`Question`), 2 (`non_secret`), 4 (an asker is
  `ask_` and its question's name), 5 (`Select` to `Choose`, the verb alone),
  8, 10, 18, 19, 20, 28, 29, 30, 31.
- **Settled with the owner's own name**: 16 `get_dp_for` ("`provider` ... can
  mean many things"), 21 `cost_reducing_objects`, 24 `objects_referred_to`
  ("almost reads like a boolean"), 36 `decision_providers`, 41
  `trigger_tier`.
- **Settled in part**: 12. The four finders become `only_legal_*`; the four
  askers ending `_unless_forced` are change 44, since
  `_unless_only_one_is_legal` was "too verbose and I think it adds
  confusion". The word a decision log writes follows the field, `forced` to
  `only_legal`: the session had kept it to protect saved logs, which the
  owner ruled is no reason (the next section).
- **Withdrawn**: 9, `buckets` stays ("does impart that you're splitting some
  amount greater than one"), and `items` and the two `per_bucket_` names
  with it. 23, folded into 42.
- **Open, with candidates on the page**: 3, 6, 7, 11, 13, 14, 15, 17, 22, 25,
  26, 27, and the owner's own rows, 32 (`values`), 33 (`TotalLimit`: "failing
  to meet a threshold" is no limit), 34 (`validate_*`), 35 (`*_fits`: the
  owner prefers `is_valid`), 37 (`DispatchDecisionProvider` "reads like a
  verb"), 38 (`SeatMode`), 39 (`subject()`), 40 (`line_number`), 42 (the word
  `Recipients` in the question's name), 43 ("within" in
  `SelectObjectsWithinATotal`), 44.
- **What the owner asked that is no rename**, and the session's answers, not
  ruled on. *Why is the logging not its own function?* It is,
  `count_and_log`, and each `validate_*` calls it so that no asker can check
  an answer and leave it out of the log a replay answers from; the open part
  is the name (34). *Is `ChooseAuxiliaryZoneChange` too abstract, and should
  it split?* CR 614.13a makes devour's sacrifice and Sutured Ghoul's exile
  one choice, and `to` tells them apart; a split grows a variant for each
  thing a card does as it enters (17). *Should every id say `_id`?* That is a
  rule for the tree: of 1,047 role-named id fields and parameters in
  `mtgsim/src`, 934 have no suffix and 113 have one, and a whole object is
  declared 15 times; the session's pick is to leave `attacker_id` here and
  rule once (22).
- **A rename of a question moves written text**: its name is what a decision
  log and the trace write and what a replay matches, so a log saved before
  stops replaying at its first renamed question. The session weighed that on
  the second page, and the owner ruled it out as a reason (the next section).
- **For other units, written down here so they are not lost**: the word
  `Recipient` is `types/`'s, where `EffectRecipient` is declared and every
  card writes it, and the owner finds it ambiguous (the session would bring
  `ActsOn`, `Affects`, `AppliesTo`); `XOffer` is the type of
  `ChooseNumber::values`, a question with no X, and is `oracle/`'s; splitting
  `SelectRecipients` into a targets question and a without-targeting one is a
  reshape the folder's own doc already lists as owed, and would follow
  `types/`'s word.
- **The central map sits beside `plans/engine-map.md` for now, with a plan to
  supersede it** (the owner). It is not designed, and it needs a walkthrough
  in every module first, which the sweep writes a unit at a time.

### `decision/`'s words, the owner's second answers, 2026-12-11

The owner answered the second page's 23 open changes. The groups file holds
each answer; the page now shows 13 open, 31 settled and 2 withdrawn, under
the numbers they had. **Nothing is renamed yet.**

- **Settled by letter**: 3 (the string parameter is dropped and the panic
  names the question from its context, a commit of its own), 43
  `ChooseObjectsWithATotal`, 6 (`ManaAbilityWindow` stays and its asker is
  `ask_mana_ability_window`), 7 `ChooseLegendToKeep`, 33 `TotalBound` held as
  `total_bound`, 14 `find_an_allowed_pick_if_any`, 37
  `DecisionProviderDispatcher`, 38 `SeatPreferences`, 26
  `ReplacementEffectFrom` with the arms `Resolution`, `StaticAbility`,
  `Counters` and `GameRule`, 22 (`attacker_id` stays; the rule is under
  **Raised in review, waiting for the sweep**).
- **Settled with the owner's own name**: 40, `scenario_line_number` and
  `scenario_line_text` ("I don't think `setup` is clear enough").
- **Settled as no change**: 34. `validate_*` keep their names: "`validate`
  can and often does mean a series of (sometimes disparate) steps".
- **Withdrawn**: 25, which asked the owner to approve a doc sentence. A doc
  sentence is the session's to write and is not put on a word page.
- **Open, 13**: 42 (the owner's `ChooseWhatSourceAffects`, and its field), 9
  (reopened for `items` alone: the owner kept `buckets` and had said nothing
  of `items`), 32, 11, 44, 35, 13, 15, 17, 39, and three that the owner's
  comments made: 26.1 (whether `ChooseReplacementEffect` says it is one
  effect chosen and no order), 27.1 (`TriggeredAbility`) and 27.2
  (`TriggerOption`), which were one change the owner could not answer as
  one.
- **32 is a rename in `oracle/` that this PR takes**: "If it's not, the
  members shouldn't reference `X`!" `XOffer` holds the numbers on offer for
  three questions and only one has an X, so the type loses its X here and is
  not left for `oracle/`'s unit, as the first answers' section had it.
- **13 is about the field's shape and no name answers it** (the owner, after
  two rounds of names): "It looks weird *as a field* to carry this random
  field that's `None` most of the time". Four of the 46 questions can be
  asked again, and `DecisionContext` is the question and that one field. The
  page puts three shapes: an enum of a first ask and an ask again, the
  session's pick; no wrapper, with the engine telling a provider of a
  rejection in a call of its own; or the struct as it is. Either reshape is
  a commit of its own after the renames.
- **Saved logs, traces and scenarios are no reason for or against a name
  before v1** (the owner): "this should NEVER influence ANY naming decision
  before v1 ... *No one* uses the logs or scenarios right now, so changing
  them hurts *nothing*". The rename commit's message says in a line which
  written words moved, and no page weighs it.
- **What the owner asked that is no rename.** *Should `OrderTriggers` and
  `ChooseReplacementEffect` share a verb?* No: a player orders triggers in
  one answer (CR 603.3b) and chooses one replacement effect to apply, after
  which the engine looks again (CR 616.1), so the five `Order...` questions
  keep their verb. *Why is a pile in id order?* The rules give a pile none,
  and the engine's order where no rule gives one is id order, so one pile is
  written one way in every run.

### `decision/`'s words, the owner's third answers, 2026-12-11

The owner answered the third page's 13 open changes. The page now shows 6
open, 40 settled and 2 withdrawn. **Nothing is renamed yet.**

- **Settled by letter**: 32 (`OfferedNumbers`, held as `offered_numbers`),
  13 (the enum of a first ask and an ask again, a commit of its own), 15
  ("refuse" with three fixed qualifiers), 17
  (`ChooseOtherObjectsToMoveAsObjectEnters`), 39 (`referenced_object()`),
  26.1 (`ChooseReplacementEffectToApply`), 27.1 (`AbilityThatTriggered`).
- **Settled with the owner's own name**: 11,
  `object_contributions_to_total`, and 44, the prefix `answer_`
  (`answer_pick_n`, `answer_pick_one`, and by the same pattern
  `answer_allocate` and `answer_pick_number`).
- **39 reaches every `subject` that means the same** (the owner: "will those
  be updated?"): 40 lines in 9 files, counted by reading each, among them
  the GUI's fields, the trace's key and `prompt_subject_test.rs`. The word
  stays where it is a trigger's or an event's subject, which `types/`'s and
  `events/`'s units own.
- **Open, 6**: 42, 9 (`items`, with new candidates), 35 (`validate_pick`,
  the owner's, is not free across the family: `validate_allocation` and
  `validate_ordering` are the functions that call these checks), 27.2, and
  two that the owner's comments made: 13.1 (the field `rejection_reason`,
  the owner's, and whether its type says "reason" too) and 27.3 (the arm
  `OfItsSource`, which will have two neighbors once a rule's own triggered
  ability, the monarch's, is built).
- **42 is a question of shape, found on the third round of names.** The
  owner proposed a pair, `Target` and `Choice`. The question's field holds
  the card-authoring type `EffectRecipient` whole, which `decision/`'s own
  doc calls owed work, and its one reader takes one fact from it: target or
  not. 22 sites fill it with a filler, since a script matches a question by
  its name alone. The page puts two shapes: two questions, `ChooseTargets`
  and `ChooseWithoutTargeting`, the session's pick; or one question holding
  the owner's pair. Either takes `EffectRecipient` out of `decision/`, and
  leaves `EffectRecipient::Choose`, which no card writes and which labels
  this question, for `types/effects.rs`'s unit to remove.
- **How a shape is shown** (the owner on 42: "these code snippets are not
  grokking to me"): the same few places written out today and under each
  candidate, as one block each, starting from what a player does. Three
  separate real lines with their context did not carry it.
- **The owner's observation on the units' order, not ruled.** "Change 42
  raises a concern of what names belong to what modules, and that raises
  the question of if we should plan to tackle the modules in a specific
  order", to cut down "wait until a later module" names. Measured that
  day, by the type names one unit declares that another unit's files hold
  (a word match over whole files, comments included, so rough):
  `decision/` holds 27 of the two `types/` units' type names and `types/`
  holds 5 of `decision/`'s; the authoring unit holds 108 of theirs. For the
  units still to come the order under **Order** already puts the
  definitions first at every step: the rest of `types/` before events,
  objects and oracle (41 against 19), those before game state (19 against
  14), the engine after all of them, the display words after the engine,
  the GUI last. So the two units swept first, chosen for who reads them
  first, are the two that borrowed from units not yet read. The session's
  answer: keep the order, and from `types/effects.rs` on a unit's word page
  lists the type names it borrows from a unit not yet swept, so the owner
  rules each as 32 was ruled (settle it now) or as `EffectRecipient` was
  (note it for its owner).

### `decision/`'s words, the owner's fourth answers, 2026-12-11

The owner answered the fourth page's six open changes. The page now shows 1
open, 45 settled and 2 withdrawn. **Nothing is renamed yet.**

- **Settled by letter**: 42 (two questions, `ChooseTargets` and
  `ChooseWithoutTargeting`, each holding `source` alone, a commit of its
  own), 9 (`options_to_order`), 13.1 (the field `rejection_reason` and the
  type `RejectionReason`), 27.2 (`TriggerToOrder`, for the type and for the
  entry `DecisionOption::Trigger`), 27.3 (`PrintedOrGranted`).
- **Open, 1**: 35, the five checks `pick_fits` to `attacks_fit`. The owner
  on 9: "`order_fits` reads vague--order fits what?", which holds for all
  five and for `check_order` as much. The page shows three families for all
  five, the session's pick being the one where each name says its own check
  (`check_order_names_each_option_once`).
- **"Two layers" explained nothing** (the owner, twice). What carried it:
  one answer a provider could give, what is wrong with it, and then "one
  check, two things call it".
- **Why 42 took four rounds, and the check that finds it** (the owner:
  "that seems like something we should have picked up in the initial doc?
  Is there something we can take away for the future module sweeps?"). The
  walkthrough says what each type is for and the word page sorts words, and
  neither asks who reads a field. The session had three signs and answered
  each with a name: the owner's first note that `recipient` read vague, the
  22 fillers, and the sentence in `decision/`'s own doc calling the field
  owed work. **Proposed for every unit from here, and ruled yes in the
  fifth answers:**
  1. *A census of readers before the word page.* For each field of the
     unit's types: who binds it whole, who matches one arm of it, who skips
     it, and how often a test fills it with a filler. A field with no
     reader, or with readers that take one fact from it, goes on the first
     page as a question of shape, ahead of any name. A scratch script did
     this for `decision/`'s 74 question fields in one run and flagged
     `SelectRecipients::recipient` as "no reader takes it whole, one
     matches it in part". It landed as `plans/name_sweep_field_readers.py`.
  2. *A unit's doc that admits a debt is a finding for the first page*:
     "predates the rule", "its own piece of work", "for now".
  3. *A vague word that is not Magic's* ("recipient") is checked for
     covering two Magic things before a second name is offered.
- **The same census found seven more fields no code outside tests reads**,
  each checked by search. None holds the wrong thing, as 42's did:
  `OrderTriggers::player` and `OrderSimultaneousTimestamps::player`, which
  repeat the `player` every provider call is handed; `Vote::vote_count`,
  always 1; `OrderTriggers::tier`, which a test asserts;
  `ApplyOptionalReplacement::affected_object`; and `values` on
  `ChooseNumber` and on `ChooseAmountToPay`, whose numbers also arrive as
  the call's range or options. The session's lean, put to the owner: drop
  the two `player` fields, and leave the other five for the dev GUI's unit,
  where what a client reads is the subject. Changes 10, 32 and 41 rename
  three of the seven. The fifth answers give each a verdict.

### `decision/`'s words, the owner's fifth answers, 2026-12-11

Every change on the page is ruled: 46 settled and 2 withdrawn. **Nothing is
renamed yet**, and the picked names are read blind first.

- **35, settled by letter**: each of the five checks says what it checks
  (`check_order_names_each_option_once`).
- **The fourth answers' three proposals are ruled yes** and are in **The
  method, each PR**. The census landed here, at the owner's word, as
  `plans/name_sweep_field_readers.py`.
- **The owner's two corrections to the census**, both built into it. A
  payload read only by a scripted or random provider is no better read than
  one read only by tests, so those providers are a class of reader of their
  own. And a payload nothing reads yet is not thereby wrong: `tier` and
  `vote_count` "will eventually graduate out of test-only code". So the
  script prints evidence beside each flag and the session gives the verdict.
- **`decision/`'s flags and their verdicts**, the flags reproduced by
  `python plans/name_sweep_field_readers.py decision`:
  - *One fact of a bigger type*: `SelectRecipients::recipient`, change 42.
  - *Repeats what its reader already has*: `OrderTriggers::player` and
    `OrderSimultaneousTimestamps::player`. Each is built from the `player`
    the same call asks, which every provider call and every record of a
    question already carries, and no other question holds the player it is
    asked of. **Put to the owner, not ruled.**
  - *Rules data waiting for a reader*, which stays: `OrderTriggers::tier`
    (CR 603.3b's two tiers; no client words the tier yet);
    `Vote::vote_count` (CR 701.38d; 1 until a card gives a player a second
    vote); `ApplyOptionalReplacement::affected_object` (code reads the same
    payload on `ChooseReplacementEffect`); and `values` on `ChooseNumber`
    and `ChooseAmountToPay` (code reads it on `ChooseXValue`, to say why a
    value is refused). Those last two are the nearest of the five to a
    repeat, since the same numbers reach a provider as the call's range or
    options.
  - *What tells two values apart*, which stays:
    `TriggeredAbility::OfItsSource::ability` and
    `ReplacementOption::Ability::ability`.
  - `ReplacementOption::Rule::rule` is flagged because its type has one arm
    today, so its two readers match all of it.
- **The settled names, read blind the same day**: one call, no tool used,
  each name on a line as it will read after the renames. No name was read
  as something else. Four were read right and held as a guess:
  `only_legal_order` (the reader could not tell when an order of several
  options is the only legal one; it is with fewer than two),
  `ChooseOtherObjectsToMoveAsObjectEnters` and its asker (the meaning
  right, the rule not known to it), `AbilityNumberAndText` (what its
  `None` stands for), and `trigger_tier`, below. The table and these four
  go to the owner before anything is renamed.

### `decision/`'s words, the owner's sixth answers, 2026-12-11

The owner read the rename table and the blind read's four guesses. Two
stand as they are: `ChooseOtherObjectsToMoveAsObjectEnters` and
`trigger_tier`. Three changes are open, and **nothing is renamed yet**.

- **12.1, `only_legal_order`** (the owner: "if `only_legal_order` is *only*
  for 1-length orderings it should say so"). It is for one option or none,
  and no asker sends either: each of the four askers of an order refuses
  fewer than two options. So in a game the function answers "no" every
  time, and is there so an order is handled as the other three kinds of
  answer are. The page offers the condition in the name, or dropping the
  function, which leaves a bare `false` and a bare `None` at its two calls.
- **28.1, `AbilityNumberAndText(None)`** (the owner: "is that for vanilla
  creatures"). `None` means two things. The engine makes it for an ability
  its object no longer has, as a granted "when this dies" on a card now in
  a graveyard, and never writes the word. Three test lines write `(None)`
  to leave the label out of an option they build to compare, since no
  comparison reads it. The page offers a named constant for the tests'.
- **45, the two `player` fields**, put again from a game. The fifth
  answers' question named the fields and showed no line, and the owner
  asked "What player fields?".
- **What is left for `decision/`**, since the owner asked where the sweep
  goes from here: the owner's answers to these three; the renames as one
  commit, the reshapes (3, 13, 42, and 45 if it is taken) each as its own,
  and the doc sentences as another; the full gates; then **the owner names
  a seed** and reads 60 names drawn by it, as **When a unit is done** says.
  No miss passes the unit, and the PR goes to `/pr-handover`. The authoring
  unit's draw under seed 1861 is still unread.

### `decision/`'s words, the owner's seventh answers, 2026-12-11

Two of the three are settled, and **nothing is renamed yet**.

- **12.1, settled**: `only_legal_order` keeps its name ("makes sense with
  the context, and these other options don't seem any more
  understandable"). Its doc sentence takes what the sixth answers found.
- **45, settled by letter**: both questions stop holding the player they
  are asked of, a commit of its own.
- **28.1, open, put again as a shape.** The session had offered a named
  constant for the `None` a test writes. The owner: "it's generally a code
  smell to be stretching an engine component for the sake of a test, that
  seems flatly wrong", and the test's meaning had not come across. The
  stretch is two things in the engine's type: `None` standing for "the test
  left it out", and a hand-written `eq` that returns `true` for any two
  labels, which is what lets a test's option with no label equal the
  engine's. Four builders in tests lean on it, one in
  `test_support/answers.rs` and one in each of three integration tests.
  The page offers taking both out: two named cases, `==` as for any other
  field, and each builder writing the number and text. A search finds one
  place that compares these options, `index_of_option`, where a script's
  option is looked for; a build has not yet proved there is no other.
- **For every unit, the session's reading of that sentence and not yet the
  owner's rule**: a value, an arm or an `impl` in an engine type that only
  a test needs is a finding for the unit's first page. The census's count
  of test fillers already points at one kind.

### `decision/`'s words, the owner's eighth answers, 2026-12-11

Every change on the page is ruled: 49 settled and 2 withdrawn. The renames
follow.

- **28.1, settled by letter**: two named cases, `ObjectHasIt { number,
  text }` and `ObjectNoLongerHasIt`, the hand-written `eq` goes, and the
  four test builders write the number and text. A commit of its own.
- **A guard, asked for with it** (the owner: "we need some kind of
  structural guard against this kind of this, this isn't the first time
  this has happened"). Queued in `plans/handoffs/process-pr.md` that day,
  and built in this PR the next round, below.

### `decision/`'s renames and reshapes, as applied, 2026-12-11

Every rename the page settled is one commit, with the old → new table in its
message. Each reshape of a type is a commit of its own after it, and the doc
sentences and these docs are the last two:

- **An answer helper takes no asker's name** (change 3). A malformed
  answer's panic names the question from the context it already holds,
  `ChoosePriorityAction: DP returned index 99 but only 2 options available`,
  where it named the asking function. One GUI snapshot shows that text and
  was redrawn with it (`engine_panic.png`).
- **`DecisionContext` is `FirstAsk` or `AskedAgain`** (changes 13 and 13.1).
- **`SelectRecipients` is `ChooseTargets` and `ChooseWithoutTargeting`**
  (change 42), each holding its `source` alone, so no question carries an
  `EffectRecipient` (`codebase-state.md` items 141 and 434 say what that
  leaves). A scripted provider matches a question by its variant and reads
  no field, so every scripted line had to name which of the two it answers.
  A temporary instrument sorted them: each expectation kept the line that
  scripted it, and a mismatch between the two variants was logged and let
  through. One run of the suite named the lines, 35 in five test files
  answer `ChooseWithoutTargeting`, and a last instrumented run logged no
  mismatch. The instrument is not in the tree.
- **Two ordering questions stop holding the player** (change 45):
  `OrderTriggers { trigger_tier }`, and `OrderSimultaneousTimestamps` with
  no field.
- **An ability's number and text are two named cases** (change 28.1), and
  `==` is derived. With the real number in every test builder, a wrong one
  planted in each of the three test files' builders failed four tests
  between them, and was taken out.

**What a saved log or trace shows of it**: the decision log's word for an
answer not asked is `only_legal`, a trace record's keys are
`referenced_object` and `rejection_reason`, and a question is spelled by
its new variant name. None of it weighs on a name before v1.

**Docs.** The live docs name the code as it stands. Three kinds keep their
words: `plans/archive/`, this file's earlier sections, and the dated
records under `plans/atomic-tests/supplemental-docs/` and
`plans/references/` (the cast census and its script already disagreed with
the enum on `main`, 16 variants with no row, so nothing new stopped
running).

### The guard against an engine type stretched for a test, 2026-12-11

The owner's ninth answer, on #346: build it now, since "that guard directly
affects the changes we're doing right now, waiting defeats the purpose of
adding it in the first place", and while the sweep runs every process
change goes in at once (`plans/spine-phase-audit.md#the-ci-review`). Three
parts, each a commit:

- **The gate.** `check_invariants.py` reads two more shapes under
  `mtgsim/src`, test code apart. *compared*: a hand-written `impl` of
  `PartialEq`, `Eq`, `Hash`, `PartialOrd` or `Ord` carries
  `// COMPARED BY RULE:` and its rule. *one-sided*: a comparison method
  that never reads `self` or its other parameter, which no tag admits.
  `Subtypes` is the tree's one hand-written comparison and is tagged. Run
  over `main`'s `question.rs`, the same function reports the `eq` that
  prompted it on both counts. Five plants hold it in `check_gates_bite.py`.
- **The census.** `name_sweep_field_readers.py` flags *a filler only tests
  write*: the value tests most often give a payload, twice or more, when it
  says nothing and no code writes it anywhere. Over the tree before the
  renames it prints `AbilityUiLabel(None)`. Compared against the same
  payload's code sites alone it flagged 33 of the unit's 143 payloads,
  every optional one filled from a local, so it asks the whole tree.
- **What the census found on its first run.** Four options in
  `question.rs`'s own tests wrote a label as `ObjectHasIt { number: 1,
  text: "" }`, the filler 28.1 left behind. They take the engine's label
  now.

The rule is one line of `engineering-practices.md`, under what a new type
must express. What nothing reads: a function shaped so a test can reach it.

### `decision/`'s third draw, read 2026-12-11: seed corvo, 5 of 60 and three more raised

The owner read all 60 and marked five misses, with three more raised that
are not counted as misses here until the owner rules on them: "Better but
still well above the 2 limit". Each in the owner's words, and what it traces
to in the code.

| | Name | The owner | What it is |
|---|---|---|---|
| 12 | `AbilityNumberAndText::ObjectHasIt` | "What is 'it'?" | a pronoun with no antecedent in the name; five names of the unit hold one |
| 13 | `DecisionOption::BlockerAttacker` | "should be `BlockerAttackerPair` or something reads inscrutable" | a variant named by listing its two positional payloads; `AttackerTarget` is the other |
| 39 | `DecisionOption::attacker` | "too vague, couldn't tell if I was choosing who to attack, which of a set of attackers, or something else" | a one-word accessor that is `Some` for one variant |
| 46 | `Question::PayAsItResolves::offer` | "too vague, what is this offer?" | a `Vec<Cost>`; `AcceptAsObjectEnters::offer` is the other field of that name |
| 47 | `DecisionOption::ManaType` | "Read this as 'choose a mana type', but doc says it's a mana type for generic allocation" | the doc named one asker in brackets, as five of `DecisionOption`'s did |
| 11 | `only_legal_order` | "having `None` mean 'more than one' is really strange", and the name does not say it returns an `Option` | the four `only_legal_` finders share the shape, and `only_legal_allocation`'s `None` is also every ill-formed request |
| 44 | `RunStop::SetupRefused` | "I thought all `setup` got replaced/prefixed with `scenario`" | change 40 renamed the variant's two fields and left its name |
| 53 | `DecisionContext` | "did we really keep that stupid `None` hanger on?" | the type is the two cases; its doc sentence still read as the old struct, and `DecisionContext::asked` takes an `Option` |

- **What the rate says.** Five marked in 60 of 361: as likely as not 28 or
  fewer poor names are left in the unit, and 52 or fewer at 19 chances in
  20 (`poor_names_left`). The bar's 5% is 18 names. The three draws read
  3 of 10, 16 of 60 and 5 of 60.
- **What a redraw would say.** A class fix has to leave 8 or fewer poor
  names among the 301 unread for a new sample to pass about one time in
  two (`chance_of_so_few`: two or fewer marked in 102). With 16 left it
  passes one time in twenty, and with 28 never.
- **The strict cold read, measured on these 60** (the `blind-reader`
  agent, one run, the uses alone, asked "would you open another file" with
  any hesitation a yes). It said yes on 33 of the 60. Those held four of
  the five misses and six of the eight raised; it passed `BlockerAttacker`
  and `SetupRefused` at high confidence. At its usual bar, a low
  confidence reading, it flagged six names, which held one of the five and
  two of the eight. It cannot stand in for the owner's read: the strict
  question halves the reading and loses one miss in five. The same result
  as the ten names of 2026-12-07.
- **What every earlier instrument had in common.** The class tables, the
  word page and a candidate at a call site each show a name beside its
  declaration, its sentence or the line it replaces. `ObjectHasIt` was
  approved in a sketch with the old line above it. The sample is the one
  read that is cold.
- **Fixed in this round, no name chosen**: the four doc sentences
  (`NormalCost`, `Number`, `ManaType`, `DecisionContext`), and the script.
- **The script** (item 43, "the code snippet just coincidentally is the
  field definition"): a field filled from a path that names its type,
  `effect: CounterEffectKind::Replacement`, now ranks after a use that
  binds the field or fills it from a local. Seed corvo draws the same 60 in
  the same order, and items 9, 18 and 43 move to such a use.

### `decision/`'s third draw, the owner's rulings, 2026-12-12

The owner picked each name from candidates at a real call site, and chose to
read the rest of the unit once in place of a fourth draw.

| | The owner | Applied |
|---|---|---|
| 11 | "b, but maybe `MustAskDP` because `MustAsk` invites the 'ask who?' problem" | the four finders return `LegalAnswers<T>`, which is `OnlyOne(answer)` or `MustAskDP`, and are `legal_picks`, `legal_numbers`, `legal_orders` and `legal_allocations` (`caa7319e`) |
| 12 | "a, and it should be a part of the naming sweep to evaluate 'what is it/this/etc?', since the vast majority of the time that means it should be renamed" | `ObjectHasAbility` and `ObjectNoLongerHasAbility` (`dc0ea0e3`); the rule is **A pronoun in a name is asked what it stands for**, in the method (`cde685f7`) |
| 13, 39 | "b" | `DecisionOption::Attack { attacker, target }` and `Block { blocker, attacker }`; the method `attacker()` is gone and its two callers bind the field (`b865b354`) |
| 44 | "a" | `RunStop::ScenarioLineRefused` (`dc0ea0e3`) |
| 46 | "a" | `Question::PayAsItResolves::costs` (`dc0ea0e3`) |

- **Not ruled, and left as they are**: 47's name, `DecisionOption::ManaType`,
  whose doc sentence `fd3fcd9b` rewrote; 53's `Option` parameter of
  `DecisionContext::asked`; the other field named `offer`,
  `AcceptAsObjectEnters::offer`, for which the session proposed
  `entry_offer`; and whether 11, 44 and 53 count as misses. `asked` and
  that `offer` are in the whole read, at 231 and 194; `ManaType` was read in
  the corvo draw and is not.
- **The pronouns left in the unit**, by the new check:
  `Question::PayAsItResolves` with `ask_pay_as_it_resolves`, and
  `ChosenPlayerWill::ControlIt` with `PutCountersOnIt`. The owner read
  `PutCountersOnIt` in the corvo draw and did not mark it. The other three
  are in the whole read at 151, 52 and 225, and no name changes while it is
  being read, so they are ruled with its marks.
- **The round's names, read blind** (the `blind-reader` agent, one run, the
  uses alone, no tool used). None read wrong. High: `OnlyOne`, `Attack`,
  `Block`, `ScenarioLineRefused`. Medium: the four finders, whose return
  type is not at the use; `MustAskDP` ("an abbreviation I read as decision
  provider from context, and nothing shown defines it"); the two
  `Object…Ability` variants; and `costs`, one cost or several. It noted that
  `attacker` is the creature attacking in `Attack` and the creature blocked
  in `Block`. Asked whether it would open another file, it said yes on 8 of
  the 12 names, the rate **The strict cold read** above measured.
- **The whole read.** With these renames the unit holds 367 names: 120
  fields, 105 variants, 117 functions and 25 types and constants. 54 of the
  corvo draw's 60 still have the name they were read with, and the other 313
  are the read: 103 fields, 90 variants, 99 functions and 21 types and
  constants. It was 301 before this round: the reshapes added six names net,
  and six that had been read were renamed or removed. Six sittings, cut at a
  file's or a type's edge: 1 to 64, `decision/ask/`; 65 to 108,
  `provider.rs`; 109 to 158 and 159 to 210, `Question` and its fields; 211 to
  248, the small types beside it and `DecisionContext`; 249 to 313,
  `DecisionOption` and its parts. 22 of the fields are `source` and 8 are
  `metadata`. The script was unsure of no site; a second script found every
  name on its use's line, none shown at its declaration, and ten shown in a
  test. A sitting is written by, with its own `--skip` and `--count`,

      python plans/name_sweep_sample.py decision --seed corvo --whole --read-already plans/handoffs/name-sweep-read-decision.txt --skip 0 --count 64 --html

  and the six pages are `plans/handoffs/name-sweep-whole-read-decision-1.html`
  to `-6.html`, which git ignores.

### `decision/`'s whole read, page 1, read 2026-12-12

Names 1 to 64, `decision/ask/`: 61 functions, a type and its two variants.
The owner read from 12:26 to 12:59 with a five-minute break, 28 minutes of
reading, which is 26 seconds a name. 24 names drew a note. 13 of them, from
10 causes, were read wrong or stopped the owner; 4 were "got it, but"; 7
were questions. No name is ruled yet: each goes back with candidates at a
real call site.

Ruled the same day, before the page: `DecisionOption::ManaType` is named
for the generic split it is a bucket of (the method's **A name claims what
the thing does**), and `DecisionContext::asked` keeps its `Option`: "`None`
reads better as an answer to 'What was the rejection reason?'".

| | Name | The owner |
|---|---|---|
| 1, 4, 9, 17 | `LegalAnswers`, `legal_allocations`, `legal_picks`, `legal_orders` | "Reads like it's a set of legal answers, not one of two paths the engine takes" |
| 7 | `count_and_log` | "Count what? Should have been asked and fixed before getting to me" |
| 8 | `check_pick_is_within_bounds_and_options` | "what does it mean to be 'within one or more options'?" |
| 10 | `validate_pick_number` | asked whether it follows 8 and 11's scheme; the word page's change 34 kept `validate_` |
| 16 | `check_order_names_each_option_once` | "Name makes sense", and asked about a mode chosen twice (CR 700.2d) |
| 21 | `pick_number_from_offered_numbers` | the name reads; `OfferedNumbers`' doc in `oracle/` said it was only for X |
| 25 | `ask_choose_objects_or_players` | "Reads like you're being asked to choose either 'objects' or 'players'" |
| 27 | `ask_divide_among` | reads; its argument `&chosen` should answer "Among what?" |
| 28 | `recipient_options` | "Miss. Reads like it returns a set of options that apply to `targets` or the `recipient`" |
| 30 to 32 | the three `ask_order_` functions | read fine; asked for the pros and cons of one function with the order's kind as a parameter |
| 33 | `most_each_type_pays_toward_generic` | "it should be `mana_type`, not plain `_type_`"; asked for a category "interpretable but could be even better" |
| 34 | `ask_choose_mana_to_pay_generic` | got it; `ask_choose_mana_types_to_pay_generic` "removes even more ambiguity" |
| 40 | `ask_choose_entering_defender` | got it; `ask_choose_defender_for_entering_creature` "feels more explicit" |
| 43 | `ask_allocate_prevention_among_damage_sources` | "Ambiguous if this is about amounts or shields" |
| 44 | `ask_choose_player_as_object_enters` | asked whether 40's case is one more `ChosenPlayerWill` |
| 45 | `ask_accept_as_object_enters` | "Hesitated, 'accept what'?", and why not combine it with 48 |
| 48 | `ask_take_or_leave` | "a little too generic to grok immediately" |
| 52 | `ask_pay_as_it_resolves` | "Hesitated, what is 'it'?", and asked for a general answer to two-word ideas such as "spell or ability" |
| 53 | `ask_choose_amount_to_pay` | "Miss--it's not clear from the name that this is only about mana" |

- **What the pace says.** The 249 names left in the unit are about an hour
  and fifty minutes at 26 seconds a name. The units to come hold 6,047
  names by `name_sweep_coverage.py`, which is about 44 hours read whole at
  that pace. Both are the page's pace multiplied out; neither is measured.
- **`OfferedNumbers`' doc sentence** is fixed with this record: this PR
  renamed the type from `XOffer` and left the sentence saying it was what
  `ChooseXValue` offers.
- **The session's own read of names 65 to 313**, by the method's questions.
  A verb or question word with no object: `ScriptedAnswer::Choose` (93),
  `ScriptedDecisionProvider::asked` and `asked_of` (102, 103, and
  `DecisionContext::asked` at 231 is another meaning of the word),
  `pop_and_validate` (106), `remaining` (108), `ChooseAmountToPay::of`
  (157), `how_many` bare three times beside `how_many_votes` and
  `how_many_piles` (184, 206, 220), `earlier_chosen` (185). A word the
  renames retired: `role` for a `ChosenPlayerWill` (189),
  `GameState::replacement_option` (306), `ui_label_in_list` (308). An
  accessor that answers for one variant, as `attacker()` did:
  `DecisionOption::modes` and `effect_source` (312, 313). A name that claims
  more than its use: `DecisionOption::Replacement` (272). Eight more follow
  a page 1 name: 132, 133, 151, 155, 159, 190, 191 and 221.

### `decision/`'s whole read, page 1: the owner's picks, 2026-12-12

Each name went back with candidates at a real call site, and the owner
picked or reworded. What was picked is applied; pages 2 to 6 are written
again from the tree it left.

| | The owner | Applied |
|---|---|---|
| 1, 4, 9, 12, 17 | shown two candidates at one line: "why is everything not `WhoAnswers`?" | `WhoAnswers<T>`, which is `Engine { only_legal_answer }` or `DecisionProvider`, and `who_answers_pick_n`, `_pick_number`, `_ordering`, `_allocation` (`67bdbf7c`) |
| 7 | "b" | `record_decision_and_log_answer` |
| 25 | "b" | `ask_choose_set_of_objects_and_or_players` |
| 27 | "b" | `ask_divide_among_recipients`, its parameter `recipients`, and `Question::DivideAmongRecipients` |
| 33 | "`most_each_mana_type_can_pay_to_generic`, makes it clear the return vec is a vec of potential maximums, not an actual payment" | that name; `available_mana_types`, `mana_type` and `amount` for `available_types`, `mt` and `amt` |
| 34, 53 | the owner's own wording | `ask_choose_mana_types_to_pay_generic` and `ask_choose_amount_of_mana_to_pay`, each with its question |
| 40 | "a" | `ask_choose_what_entering_creature_attacks` and `Question::ChooseWhatEnteringCreatureAttacks` |
| 45, 48, 30 to 32 | "a, but can the question be the first argument? Feels weird to not get the answer to 'yes or no to what' immediately" | four wrappers folded into `ask_yes_or_no` and `ask_order_of_objects`, each taking the `Question` first; `Question::AcceptOfferAsObjectEnters` (`e5eab382`) |
| 52 | "b" | `Question::PayCostsAsSpellOrAbilityResolves`; its asker is one of the four folded |

The renames are `16ba90aa`, with the table in its message, and the live
docs follow in the commit after the reshapes.

- **Still open**, each back with the owner:
  - 8 and 16. Both candidates said "distinct" or "no option twice", and the
    owner: they "don't grok to a human reader because the cards like Moment
    of Reckoning literally say in their text 'You may choose the same mode
    more than once'".
  - 10. The owner leans to one scheme for the four `validate_` functions
    and the four `check_` functions under them, and asked what it costs.
  - 28. `recipient_options` "is a purely translational function (convert
    `ObjectOrPlayerId` into an equivalent `DecisionOption`), that might need
    to be part of the name".
  - 43. The owner asked for a card that asks it before choosing.
  - `DecisionOption::ManaType`, between `ManaTypeToPayGeneric` and the
    owner's `GenericManaAllocation`.
  - 52's word: the owner asked why not `StackObject`. The code has two
    words for a spell or ability on the stack, `StackEntry` and
    `stack_object`.
  - Two followers of 45 and 48 the owner has not seen: the scripted
    provider's `expect_take` and `ScriptedAnswer::TakeTheOnlyOption` still
    say "take" for a yes. Their doc comments say yes or no already.
- **Checked on the tree these left** (measured, 2026-12-12): both crates
  build with no warnings, `cargo test` passes 3,259 in `mtgsim` and 129 in
  `devgui`, and clippy with `-D warnings` is clean in both.
- **Raised and not this unit's**: the owner on a modal choice, "pre-
  enumerating every valid answer feels like overkill and a performance
  concern". `choices-architecture.md`'s decision 2 chose it and gives the
  sizes: 126 options at the widest printed card, and for a count of X the
  sets of that X only. Nothing caps a custom card's list. And item 40's
  asker, `decide_entry_attacks`, does not itself check that what enters is
  a creature (CR 506.3a); read, not run on a board.
- **The names, read blind before the push** (the `blind-reader` agent, one
  run, 23 names, the uses alone, no tool used). None read wrong. Low:
  `who_answers_allocation`, whose three arguments the use does not explain,
  and `most_each_mana_type_can_pay_to_generic`, read right and held as a
  guess for the caller's local `buckets`. It called `and_or` "clumsy but
  understandable" and the question-first argument order "odd".
- **The pages after it.** The unit holds 364 names: 121 fields, 105
  variants, 113 functions and 25 types and constants. 51 of the corvo
  draw's 60 keep the name they were read with and 313 are the read, the
  same count by chance: four functions left, one field came, and three
  questions read in the draw were renamed. Page 1 is 1 to 61 and is read;
  2 is 62 to 105, 3 is 106 to 157, 4 is 158 to 210, 5 is 211 to 248 and 6
  is 249 to 313. The session's own flags on page 2 are 88, 90, 99, 100,
  103 and 105.

### `decision/`'s whole read, page 1: the owner's second round, 2026-12-12

The owner answered what the first round left open, and holds page 2 until
page 1 is settled: each pick on page 1 renames or removes a name on a later
page and moves its numbers.

| | The owner | Applied |
|---|---|---|
| 8, 10, 16 | "a", of three spellings for the four checks under the validators | `try_validate_pick_n`, `_pick_number`, `_allocation`, `_ordering`, and combat's `try_validate_no_creature_attacks_twice`, which was the unit's one other `check_` (`51d4a2eb`) |
| 28 | "b" | `impl From<ObjectOrPlayerId> for DecisionOption`; `recipient_options` is gone, and the scenario loader's hand-written copy of the match reads through the impl (`a1ad29ae`) |
| 43 | had read it as one prevention divided among the objects it protects, which is Remedy's division as it is cast: "the name should be `ask_allocate_prevention_amount_among_incoming_damage_sources` or something, it needs to impart that the question is about 'which of the multiple damage sources should the prevention apply to'" | that name, and `Question::AllocatePreventionAmountAmongIncomingDamageSources` |
| the mana-type option | "a" | `DecisionOption::ManaTypeToPayGeneric` |
| the scripted yes | "Yes, update everything from `take` to `yes` and similarly with `no`" | `expect_yes`, `ScriptedAnswer::Yes`; and, the session's reading of "similarly with `no`", `expect_no` with `ScriptedAnswer::No` in 27 test lines that wrote `expect_choice(question, vec![])` (`b45f2b45`, a commit of its own so it can go alone) |

- **The modal list is written down**: `backlog.md`, "A modal choice's
  list — an option for every legal group of modes, and no cap". The owner,
  told it was engine design: "that shouldn't then mean 'therefore we drop
  it' ... at the **very** least we need to write it down somewhere", and of
  the design doc's reasons recited back: it "doesn't engage with my concerns
  at all". What the entry adds to the design doc: a mode's legality is read
  once a mode, so what grows is the list handed out, and the doc weighed a
  list against a pick per mode at the printed sizes only.
- **Two rules went into the method**, above: the pre-read's seventh
  question, and that what goes to the owner stands on its own.
- **The seventh question, asked of this unit.** On page 1, `WhoAnswers<T>`
  has `Option<T>`'s shape; the session would keep it, since `None` would not
  say the decision provider answers. On later pages: `get_dp_for` (78),
  `queue_is_empty` and `remaining` (107, 108), `into_question` (236), and
  `DecisionOption::modes` and `effect_source` (316, 317), each to go with
  its page.
- **The names, read blind before the push** (one run, 13 names and three
  doc sentences, no tool used). None read wrong and none below medium. Of
  `Question::AllocatePreventionAmountAmongIncomingDamageSources { source }`
  it said the field "could be the prevention source or a damage source",
  which is a flag for the field's own page (162).
- **Checked on the code these left** (measured, 2026-12-12, at `4dfc8d3c`,
  the last commit to touch a source file): both crates build with no
  warnings, `cargo test` passes 3,260 in `mtgsim` and 129 in `devgui`, and
  clippy with `-D warnings` is clean in both.
- **Still open on page 1**: item 10, opened again by the owner the same
  day, who took the rest: "I think the rest looks good so this is the only
  outstanding thing for page 1". Of `validate_pick_n` beside
  `try_validate_pick_n`: "I don't like the only separator being the `try_`
  prefix because as a reader you'd have no idea which one is the inner
  function vs the outer one without looking it up. Are the (original)
  `validate_` family just too broad of functions to have a name that makes
  sense?"
  - **Read for it.** Each of the four validators an asker calls writes the
    trace record, panics on a malformed answer, counts the decision and
    logs it, so "validate" names one job of four. They are one function on
    purpose: it runs once a prompt, so the count and the log cannot drift
    from what was checked.
  - **Put to the owner, not applied**: `assert_valid_and_record_pick_n` and
    `validate_and_record_pick_n` for the four, the check under each keeping
    `try_validate_`.
  - **Read blind**, one run a pair, the asker's two lines and the replay's
    one, no tool used. Every run that kept the pair said which function
    calls the other, today's names included. Of what the outer one does:
    today's `validate_pick_n` low, neither the panic nor the record read;
    `assert_valid_and_record_pick_n` medium, both read;
    `validate_and_record_pick_n` low, the record read and the failure
    "panic, error, or a silent fix".
  - **The owner, in reply**: the trace, the count and the log are
    "background tasks ... I'm not sure they're even worth mentioning in a
    function, my comment was more like 'should this functionality get split
    across multiple functions that can have more specific names?'", and
    "the `assert_` prefix has some legs but I still don't see a direction
    to go that feels good".
  - **Put back**: the split, with the background work on the asking and
    not on the check. One function a kind asks the provider, traces,
    panics on a malformed answer, counts and logs, each a step with its
    own name, and an asker calls that one function; then one function a
    kind says "validate", the check. The steps keep one order, which is why
    an asker is not handed them one by one: the log names each picked
    option by its index (`AnswerLine::of`, `state/decision_log/text.rs`),
    so a bad index is refused before the log is written.
  - **Read blind for it**, one run a pair, no tool used. Asked whether a
    game runs differently once the validator's line is deleted and every
    answer is well formed, the reader of `validate_pick_n` and the reader
    of `assert_valid_pick_n` each said "cannot tell, leaning no"; the
    decision stops being traced, counted and logged. Of the two functions
    an asker would call: `ask_provider_pick_n` beside `answer_pick_n`, both
    low, "near-synonymous"; `prompt_pick_n_even_if_forced` beside
    `prompt_pick_n_unless_forced`, both medium, "forced" read as one legal
    answer.
  - **The owner, on that**: the parent function stands ("I like this
    method better than before ... I can't think of a way that keeps the
    engine correct and safe that doesn't have a parent function that
    manages the order of all these disparate tasks that bundle together at
    these engine-DP crossover points"), `_forced` does not (the method's
    pre-read list, above), the deletion question was the wrong instrument
    (the method, **A blind reader is asked what a name says**), and of the
    parent's name: "there's so many disparate things that happen as a part
    of the engine flow at these points, almost feels intractable and the
    name should just explicitly state its ambiguity or something".
  - **Put back, not applied**: the parent named for the place and not for
    its jobs. The code's comments, the glossary's **emit point** and
    `CLAUDE.md` already call that place the decision boundary, so
    `pick_n_at_decision_boundary`, and its three siblings by the
    provider's own method names; or in the owner's words,
    `pick_n_at_engine_dp_crossover`. `answer_pick_n` keeps its name and
    calls the parent from its `WhoAnswers::DecisionProvider` arm.
  - **A retired word that survives**: the test
    `test_forced_allocation_answers_only_a_feasible_unique_split`, put to
    the owner with the parent's name.
  - **Applied, on the owner's pick** ("I like a, I think that's good
    enough. Yes on the test rename."), `575b1227` and `a5eb9ab3`: the four
    parents, `pick_n_at_decision_boundary`,
    `pick_number_at_decision_boundary`, `allocate_at_decision_boundary` and
    `choose_ordering_at_decision_boundary`, each asking the provider
    itself, so the nineteen pairs in the askers and the two in
    `answer_pick_n` and `answer_allocate` are single calls. The trace and
    the panic stay written out in each parent: the allocation's panic is
    worded apart from the other three, and a helper each would be a
    function of one use. The test is
    `the_engine_answers_an_allocation_only_when_one_split_is_legal`. Read
    blind, no tool used: each parent read right at medium, "decision
    boundary" being the term the reader would open a file for, and the
    test's name read right at medium. The test file's provider of a fixed
    answer was `HandsBack`, read "vague", and is `FixedAnswer` in the
    reader's own words, not read again. **Page 1 is settled.**
- **Found reading it, and built with the split.** The engine asks a provider at 21
  places (counted 2026-12-12), all in `decision/ask/`, and each is the
  provider's call with its validator on the next line, the options, the
  bounds, the game, the player and the question passed twice by hand.
  Nothing fails an asker that leaves the second line out. One function a
  kind that asks, checks and records makes the pair one line. It does not
  settle item 10: tried as `prompt_pick_n` and read blind beside
  `answer_pick_n`, which sixteen askers call and which lets the engine
  answer where one answer is legal, the reader could not tell the two
  apart and read both low. Offered to the owner as a commit of its own,
  and put back as the split above once the owner called the records
  background.
- **The pages after it, numbered again.** 317 names are unread, four more
  than before: one function left the list (`recipient_options`), three
  names read in the draw were renamed and so are unread again, and two are
  new (`expect_no`, `ScriptedAnswer::No`). Page 1 is 1 to 60; 2 is 61 to 108, 3
  is 109 to 160, 4 is 161 to 213, 5 is 214 to 251 and 6 is 252 to 317. The
  session's flags on page 2 are now 78, 87, 89, 100, 101, 106, 107 and 108.

### `decision/`'s whole read, page 2: the owner's marks, 2026-12-12

Names 61 to 108, all of `decision/provider.rs`, read from the page generated
at `9c203c5e`. The owner marked thirteen (61, 63, 65, 67, 72, 83, 84, 85, 95,
98, 99, 100, 101) and two things above the page: `next` and `Next`, which the
page's snippets showed from `state/decision_log/replay.rs`, "far too generic
for me to understand what it does"; and `ScriptedDecisionProvider` as a
whole, "might need a comprehensive change there ... it's not clear
mechanically what is happening here, and the plethora of single line
functions doesn't help interpretability".

- **Applied, the names the owner gave** (`21ee97c6`, docs `a86cc0d5`):

  | # | Was | Is |
  |---|---|---|
  | 61 | `SeatPreferences` | `ClientPreferences` |
  | 83 | `DecisionProvider::seat_preferences` | `client_preferences` |
  | 98 | `ScriptedDecisionProvider::with_seat_preferences` | `with_client_preferences` |
  | 95 | `indices_of_options` | `indices_of_chosen_options` |
  | 65 | `RunStop::LogSpent::answers_replayed` | `total_answers_replayed` |

  65 was offered as `total_answers_replayed` or `answer_replay_count`; the
  first keeps the words the stop's message prints. Read blind, no tool
  used: all five read right, four high and `indices_of_chosen_options`
  medium.
- **The class, by search.** Three places held a `ClientPreferences` under
  the name `mode`: the scripted provider's field, `RecordingDecisionProvider`'s
  field and a local in `autopilot/full_control.rs`. The two fields are
  `client_preferences_to_report`, since a field named as its method is what
  made 99 read as a function calling itself. A seat stays a player's place
  at the table, and no other name with the word moved.
- **Found by running, and fixed** (`3a491996`). The owner asked what
  `AsksNobody` does and why it is an empty struct. It is the provider of an
  action that asks nothing, CR 104.4b's draw, and it kept its doc's promise
  ("every answer it would give is one its validator refuses") by answering
  out of range. The test written to show the four answers refused failed on
  the fourth: a number with no maximum has no out-of-range answer, so it
  answered `u64::MAX` and the game went on. Each method now panics itself.
  Four more `panic!` sites in engine code, 22 to 26 by
  `plans/panic_surface.py`; `plans/fails_before_fix.py` showed the test
  failing before and passing after. No game reaches it today.
- **Checked for 85, and the numbers run.** The owner read `FirstLegalAnswer`'s
  `pick_number`, which answers `min`, as assuming a sorted list, with Wheel
  of Misfortune's numbers as the case. A `pick_number` is never a list: the
  engine asks a number as an interval, as a number with no top, or as a
  `pick_n` over the numbers listed where a rule cuts a gap
  (`pick_number_from_offered_numbers`, `decision/ask/casting.rs`). The
  provider answers the interval's least, and of a list the one listed
  first, whatever its value. Wheel of Misfortune is not a card the engine
  has. What the name does overclaim: "legal" is what the boundary checks, a
  pick's count and a number's range, so a question whose asker adds a rule
  of its own (no creature attacking twice) could get an answer that asker
  refuses. Its one user, the audit of CR 601.2h's payment order, asks no
  such question. The three forms of a number are run, by
  `first_legal_answer_takes_an_intervals_least_and_a_lists_first_number`;
  the overclaim is read in the code.
- **Put to the owner, not applied.** Each at its call site, with what a
  blind reader made of it (two runs, no tool used):

  | # | Today | Candidates | Read blind |
  |---|---|---|---|
  | above | `Next`, `fn next` (`state/decision_log/replay.rs`) | `AnswerSource` and `answer_source`; `AnswerComesFrom` and `where_answer_comes_from` | both medium, "Seats" the word neither reader could place |
  | 63 | `RunStop` | `RunStopReason`; `EngineStopReason`; `StopReason` | high; medium; not read |
  | 67 | `RunStop::ReplayDiverged::log_line` | the owner's `stopped_at_line`; `diverged_at_answer_number` | medium, read as a line of the log; medium |
  | 72 | `RunStop::end_run` | written out at its six callers as `resume_unwind(Box::new(..))`; `unwind_to_until_stopped`; `unwind_out_of_engine` | both names low, the mechanism guessed right |
  | 84 | `AsksNobody` | `NeverAskedProvider`; `PanicsIfAsked` | high; high |
  | 85 | `FirstLegalAnswer` | `FirstLegalAnswerProvider`; `AnswersFirstLegal` | high; high |
  | 99 | `allocation_mins()` | `per_bucket_mins_of_each_allocation_asked()`; `minimums_each_allocation_carried()` | medium; low |
  | 100 | `asked()` | `questions_asked()` | high |
  | 101 | `asked_of()` | `players_and_questions_asked()`; `questions_asked_with_player()` | high; high |

  67's number is the answer's place among the log's answers, from 1
  (`AnswerLine::number`), and a log opens with header lines, so it is not a
  line of the file. `devgui/src/bridge.rs` binds it to a local `at`, which
  the owner could not place; the rename binds it under the field's name.
- **The scripted provider, put as one proposal.** Named around one word, the
  script a test writes: `ScriptedExpectation { expected_kind, answer }` to
  `ScriptLine { question, answer }`, `ScriptedAnswer::Choose` to `Picks`,
  the field `queue` to `script_lines_left`, `pop_and_validate` to
  `take_next_script_line`, `queue_is_empty()` to `script_is_spent()`,
  `remaining()` deleted for its two uses, and the three readers as in the
  table above. Its one-line functions are eleven and would be ten: six
  write one script line each, three copy a private list out, one says
  whether the script is spent. The session's flags on this page (87, 89,
  106, 107, 108) are in it; 78, `get_dp_for`, is a one-line getter whose
  five callers can index the list themselves, offered. Read blind with
  the table's names: `script_is_spent` high, `ScriptLine` and
  `take_next_script_line` medium, `expect_picks` medium. Counted
  2026-12-12: `queue_is_empty` 101 uses, `asked()` 41 with other
  providers' own, `asked_of()` 10, `expect_choice` 437 if its word follows
  `Picks`.
- **Still to do on page 2**: the owner's picks, then one rename commit, a
  reshape commit where a pick is one, and the pages after it numbered
  again.

### `decision/`'s whole read, page 2: the owner's second round, 2026-12-12

- **Picked and applied** (`5b29233f`; `remaining()` deleted in `cc13bef5`;
  the provider's doc and the plans in `3d2cafd7`):

  | # | Was | Is | The owner |
  |---|---|---|---|
  | 63 | `RunStop` | `RunStopReason` | "a" |
  | 67 | `RunStop::ReplayDiverged::log_line` | `diverged_at_answer_number` | "Either way I like b" |
  | 99 | `allocation_mins()` | `get_allocation_mins()` | "why not just prefix with `get_`?" |
  | 100 | `asked()` | `questions_asked()` | "a" |
  | 101 | `asked_of()` | `questions_asked_with_player()` | "b" |
  | the table | `queue_is_empty()` | `answer_queue_is_empty()` | "what the script is is ambiguous to a reader" |
  | the table | field `queue` | `answer_queue` | "I like `answer_queue` over `script_lines_left`" |
  | the table | `ScriptedAnswer::Choose` | `ScriptedAnswer::Picks` | if it is not the CR's "choose" |
  | the table | `expect_choice` | `expect_picks` | the same condition |

  The condition, measured: tests answer 23 kinds of question through
  `expect_choice`, `ChoosePriorityAction` most (71 of the 211 that name
  their question on the call's line), then targets, a replacement effect to
  apply, attackers and blockers. It was the answer to any `pick_n` and never
  the CR's "choose". With them: the helper `questions_asked(&dp)`, which
  held the method's new name, is `names_of_questions_asked(&dp)`;
  `expect_choice_among_alike` is `expect_picks_among_alike`; and the private
  field `asked` is `questions_asked_so_far`, first tried as `prompts_asked`
  and read "a small mismatch" with its readers.
- **On `get_`** (99). The pre-read flags a getter spelled `get_` because
  Rust's naming guideline drops the prefix. Dropping it is what made a
  method share its field's name and read as calling itself. The engine has
  19 functions spelled `get_`, `get_object` and the owner's own `get_dp_for`
  among them, so the prefix is the house's where a field of the same name
  sits beside the method. The session's offer to fold `get_dp_for` away is
  withdrawn: the name was the owner's.
- **Locals are read** (the owner asked, on 67's `at`). Each unit's locals
  and parameters are read with their function (**Order**, above, added at
  #342's design stop). The `at` the page showed is the dev GUI's, the
  sweep's last unit, on the page only as the one real use of the field.
  The owner's reason, "I can't tell if it's a number or a location", covers
  the word: 22 lines of `decision/` named an index `at`, and each names
  what it indexes now (`option_index`, `pile_index`, `bucket_index`,
  `bucket_indices`).
- **Read blind**, three runs, no tool used. Applied names: all read right;
  `names_of_questions_asked`, `expect_picks`, `answer_queue_is_empty`,
  `answer_queue`, `questions_asked_so_far` and the index locals high,
  `get_allocation_mins`, `ScriptedAnswer::Picks`, `RunStopReason` and
  `diverged_at_answer_number` medium. The provider's new first doc sentence
  read right.
- **`Next` waits for `state/`'s unit** (the owner: "we should probably wait
  for the `state/` sweep"), filed under **Raised in review, waiting for the
  sweep**.
- **Answered, and still the owner's to pick:**
  - **72, `end_run`.** The owner asked what "unwind" means and whether this
    is the engine-drives question. It is: a provider is called from inside
    the rules code and must return an answer, so it can only stop the
    engine by abandoning the calls in flight, which is what a panic does,
    and `Game::until_stopped` catches it. Why the engine drives is
    `setup-architecture.md`'s **7e. Pausing at a decision**, decision 2,
    taken by the owner 2026-11-01 and amended 2026-11-28: a paused game
    around the engine as it is, on a coroutine, over an explicit state
    machine, which was sized at 150 functions in 29 files, five to ten
    band-sized PRs, for a fork about half a percent of a rollout cheaper.
    Candidates in words the owner has: written out at its six callers;
    `stop_run_with_silent_panic` (read high on the idea);
    `throw_to_until_stopped` (read low).
  - **84, `AsksNobody`**, and the owner's `Option`. Sized 2026-12-12: an
    `ActionContext`'s provider is read at 22 places in 10 files, each
    handing it to an `ask_*` function or on down. As an `Option`, each of
    those says what happens on `None`, or `Option` goes through the
    functions that pass a provider down. The stand-in keeps that answer in
    one place. One call site passes it. Candidates: `NeverAskedProvider`,
    `PanicsIfAsked`, `NoDecisionProvider` (read medium, "probably panics
    or has no answers if asked").
  - **85, `FirstLegalAnswer`**, which the owner took to be the same
    question. It is the opposite case: its clone's payment does ask, and
    needs answers that draw on no random stream. Candidates as before.
  - **`ScriptedExpectation` and `pop_and_validate`.** The session's table
    renamed them `ScriptLine` and `take_next_script_line`. The owner's
    reason against `script_lines_left` covers the word, and the owner also
    liked "most of the `script` renames", so neither is applied and they
    are put back three ways: the table's two; the queue's word,
    `QueuedAnswer` and `take_next_queued_answer` (read medium-high and
    medium); or the names as they are with `DecisionKind`'s old word out of
    their field and parameters (`expected_question`, `question_asked`,
    `provider_method`), which read high.

### `decision/`'s whole read, page 2: the owner's third round, 2026-12-12

- **Picked and applied** (`a737497f`; the docs in `e1546ece`):

  | # | Was | Is | The owner |
  |---|---|---|---|
  | 72 | `RunStopReason::end_run` | `stop_run_with_silent_panic` | "a works" |
  | 84 | `AsksNobody` | `AsksNoDP` | the owner's name, "to make it clear what 'nobody' is really referring to" |
  | the scripted pair | `pop_and_validate` | `take_next_queued_answer` | "Let's do `take_next_queued_answer`" |
  | the scripted pair | `ScriptedExpectation { expected_kind }` | `QueuedAnswer { expected_question }` | not named; applied as the pair the function was put with, and flagged |

  With them, as one class: `kind` was `DecisionKind`'s word, so the
  function's parameter `actual_kind` is `question_asked` and its local
  `expectation` is `queued_answer`. The three messages the provider panics
  with keep their words, since three tests match them.
- **84 stays a stand-in** and not an `Option` (the owner: "Let's keep it as
  is"). `AsksNoDP` is the first type to spell the provider `DP`; comments
  did already, and one method, the owner's `get_dp_for`. Read blind at
  medium: taken for a provider that asks nothing, where it is what stands in
  when there is no provider to ask.
- **85, why `FirstLegalAnswer` exists: measured.** The owner asked why it is
  not the scripted provider or `autopilot/`'s. A probe put the stand-in that
  panics when asked in its place. The unit's five payment-order tests, the 28
  of `phase_orders_the_cr_hands_a_player_integration_test` and 60 audited
  stress games (seed 7) all passed, and in those games the audit paid on a
  copy 84 times. So nothing in the tree asks an audit's copy a question
  today. What can: `plan_payment` puts the player's own choices in the plan
  before the audit runs, and `pay_costs` then asks only through the
  replacement pipeline, where one event meets two replacement effects or an
  optional one. No board here builds that with the audit on. The answer to
  "why its own thing" is the one property the audit needs and the others
  lack: its answer depends on the question alone, where a script's and the
  random agent's depend on how many questions came before, and the audit's
  copies ask in different orders. `autopilot/`'s four decorators answer some
  kinds of question and hand the rest to a provider beneath them. Its doc
  says so now. The name is still the owner's to pick, and a test that builds
  the two-replacement board is offered and not written.
- **99, whether `get_` is a smell: counted.** Of the 19 functions spelled
  `get_`, one hands back a field, the one the owner named this round. Nine
  compute a characteristic through the layers (`get_effective_*`), five look
  a thing up by its id and can fail, three are the standard library's own
  names on a container (`get_mut`, `get_or_insert_with`) and one computes a
  list. The Rust guideline that drops the prefix is about the first kind.
  `oracle/`'s and `state/`'s units flag theirs for one ruling each.
- **Read blind**, one run, no tool used: `queued_answer` and the entry's
  `answer` high, `AsksNoDP` and its test's name medium, the entry's and
  `FirstLegalAnswer`'s first doc sentences high. The stop method's first
  sentence read as a provider's method and left "the run" and who catches
  the panic open, so it was rewritten to say both.

### `decision/`'s whole read, page 2: the owner's fourth round, 2026-12-12

Page 2 is settled.

- **85 is `FirstLegalAnswerProvider`**, the owner's pick, "to show it's a
  DP". Two explanations of why it exists had not landed, and the third did:
  the audit's own loop sets each payment order (`plan.pay_in(order)`), so
  the provider never picks one. It answers what performing the payment
  raises, the same in every copy, so that the order is the one thing
  varied. The two before it spoke of the order of payments and the order of
  answers in one breath.
- **`QueuedAnswer` is confirmed.**
- **Flagged, the owner's to rule on.** `provider.rs` now spells one word
  three ways: `ScriptedDecisionProvider`, `FirstLegalAnswerProvider` and
  `AsksNoDP`.
- **Page 3 is 112 to 163**, `Question` through `ChooseAmountOfManaToPay`.
  `provider.rs` holds three more names than when page 2 was cut, and no
  number the owner has read is given to another name, so 109 to 111 are
  not used. The session's read before the owner's: `ManaAbilityWindow`'s
  doc sentence did not say what is asked and is rewritten. Flagged with
  candidates: 119 `defending_target` (an attacked player or permanent is
  not a target, CR 115), 139 `mana_cost` (it holds the mana part of the
  total cost, CR 601.2f, where CR 202's mana cost is the printed one) and
  162 `of`. Ruled already, or another unit's: 116 and 118 (`attacker_id`
  stays until the tree's `_id` rule), 152 (`trigger_tier`) and 159
  (`any_amount_of`).
- **Read blind**, one run, no tool used: `FirstLegalAnswerProvider` at its
  call site and `ManaAbilityWindow`'s first doc sentence, both read right
  at medium. The reader could not tell whether stopping abandons the
  payment, so the sentence says "to stop activating them".
- **Raised in this round, and not this unit's.** The owner asked whether an
  explicit state machine is a better design than the paused game that
  `setup-architecture.md`'s "Pausing at a decision" chose. Counted for the
  answer, by scripts kept outside the tree: the functions outside tests
  that take a provider or an `ActionContext` were 160 in 30 files on
  2026-11-01 (the design counted 150 that day by its own method) and are
  196 in 39; the places the engine calls an `ask_*` function were 36 and
  are 58, and 17 of the 22 new ones are in `engine/resolve.rs`. Whether
  the decision is reopened is the owner's, and unanswered.

### `decision/`'s whole read, page 3: the owner's first round, 2026-12-12

Ten marks. Two are applied, one is answered in a doc, and seven wait on
the owner with candidates.

- **156 is `PayCostsAsStackObjectResolves`**, the owner's pick, from
  `PayCostsAsSpellOrAbilityResolves`. Read blind at a match arm, medium,
  read right.
- **152: `Question::OrderTriggers` lost `trigger_tier`**, its own commit.
  The owner asked whether anything needs the tier on the variant. Nothing
  read it: the prompt's words and its why matched it with `..`, the
  scripted provider compares by variant, the dev GUI never named it. The
  placement pass still walks CR 603.3b's two parts, and every player's
  first-tier abilities are on the stack before a second tier is ordered.
- **139, the owner's question: why carry the mana cost and not the amount
  of generic mana.** The amount is the total every allocation is asked
  with, so no field holds it. The cost is read twice: the prompt prints it,
  and `words::why::generic_split_refusals` names the colored pips that cap
  a type's share, which a number cannot give. The variant's doc says so
  now. Its name still waits: `mana_cost` or `mana_to_pay`.
- **147 `remaining_cost`.** The owner leans to `remaining_mana_cost`. The
  value is `remaining_cost_after_pool`'s, the mana the pool does not cover
  yet, and page 2's doc sentence had called it "not yet paid", which it is
  not; corrected. Candidates beside the owner's: `mana_pool_does_not_cover`,
  `mana_still_needed`.
- **119 `defending_target`: no word yet.** The CR has no noun for "the
  player, planeswalker, or battle the creature is attacking" (702.19b,
  508.1b) and spells the three out each time. `attacked` and
  `what_it_attacks` were passed over. Brought now:
  `attacked_player_or_permanent` and `attackee`. The word the owner takes
  covers `AttackTarget` (`state/battlefield.rs`, written 205 times in 38
  files) and `DecisionOption::Attack::target` when their pages come.
- **125 and its class: `source` on a question, counted site by site.** The
  owner is weighing `for_stack_object_id`. What each field is filled with:
  - always the object on the stack, a spell or an ability's own object:
    `ChooseModes`, `ChooseXValue` (a cast is its one asker today),
    `ChooseAlternativeCost`, `ChooseAdditionalCosts`, `ChooseTargets`,
    `DivideAmongRecipients`, `ApplyOptionalEffect`, the pay-as-it-resolves
    question and `ChooseAmountOfManaToPay`: nine variants, 167 lines that
    write or bind the field, 62 of them `ChooseTargets`;
  - something else at some site: `ChooseWithoutTargeting` (an Aura
    entering without being cast, `engine/returns.rs`), and
    `ApplyOptionalReplacement` (the object whose replacement effect it is):
    25 lines;
  - `paying_for`: the spell, the resolving stack object, or, for an
    activation, the permanent, where the same activation's targets name
    the ability's object on the stack. Two ids for one activation, noted
    as a thing about the engine and not changed.
  For an ability the CR's "source" is the permanent that has it (113.7a),
  so on the nine the word says the wrong object. `ResolutionContext::source`
  holds the same stack object under the same word, in the engine's unit.
  The variants of pages 4 to 6 are counted when their pages are cut.
- **135: is `Recipient` the word for "players and/or objects".** No: the
  union's word in the engine is `ObjectOrPlayerId`, and `recipient` is a
  role, what a thing is done to or divided among (`EffectRecipient`,
  `DamageRecipient`; CR 601.2d's targets "receive", 120.3's "recipient of
  the damage"). `DivideAmongRecipients` uses it in that sense and stands.
  It cannot name 119's field, as the owner said: every option of the
  trample question receives damage.
- **159: why `any_amount_of` is a field beside the costs.** It is debt
  already written down. `Primitive::Pay`'s shape was cut to Leyline
  Tyrant's {R} in #324 (`backlog.md`, "A shape cut to one card";
  `codebase-state.md`, "An amount paid as an effect resolves is paid in
  mana alone"), and the fix recorded there is that the unit becomes a
  `Cost`. (This line first said that fix takes the field off
  `Primitive::Pay`, this question and `payment_words`. It does not; the
  second round's record below has what was built.) Slotted with
  `breadth-features`.
- **162 `of` and 163 `offered_numbers`: misses.** 162 had been seen twice
  by the session and left because its type sits beside it, which is no
  reason; the pre-read asks it now and `name_sweep_classes.py` lists the
  class: 2 in this unit (the other a zone move's `to`), 86 in the units to
  come, `of` and `by` 23 each. Candidates: `amount_to_choose` or
  `chosen_amount_means` for 162, `payable_amounts` or
  `amounts_payer_can_pay` for 163.
- **Read blind**, three runs so no run saw two candidates for one field,
  none used a tool. High: `attacked_player_or_permanent`. Medium:
  `PayCostsAsStackObjectResolves`, `attackee`, `for_stack_object_id`,
  `for_stack_object`, `stack_object`, `mana_to_pay`, `remaining_mana_cost`
  (read as "still unpaid", which the value is not),
  `mana_pool_does_not_cover`, `mana_still_needed`, `amount_to_choose`,
  `chosen_amount_means`, `payable_amounts`, `amounts_payer_can_pay`. Low:
  `mana_in_total_cost`, dropped. The generic split's new doc sentence read
  low for "a why" and "the allocation's total" and was rewritten.
- **The pausing design's direction changed**, the owner's, in this round:
  the top-level procedures as explicit steps are the starting point, and
  the steps go further down only when a performance floor fails ("like
  valve we can tighten"). Recorded at the head of
  `setup-architecture.md`'s "Pausing at a decision"; the design that
  replaces Decision 2's text is not written, and where its design stop
  goes on the route is not decided.

### `decision/`'s whole read, page 3: the owner's second round, 2026-12-12

- **119: `attacked_player_or_permanent`**, the owner's pick, applied to the
  trample question's field, `ask_assign_trample_damage`'s parameter and the
  combat locals that fill it. `DecisionOption::Attack::target` holds the same
  thing and keeps its word until `state/`'s unit, where its type
  `AttackTarget` changes with it (the owner's earlier note).
- **`for_stack_object` is on five questions, not nine.** The first round's
  census said nine `source` fields always hold the object on the stack. Four
  of them do not: `DivideAmongRecipients`, `ApplyOptionalEffect`, the
  pay-as-it-resolves question and `ChooseAmountOfManaToPay` are asked as an
  effect resolves, and the rest of a replacement effect (CR 615.5) resolves
  with the replacement effect's permanent as its source. **Shown by a run**:
  a probe test, a creature with "if a creature would die, exile it instead"
  whose follow-up was "you may draw a card" and then "you may pay 1 life",
  asked both questions naming the creature on the battlefield with the
  stack empty. The census had read the three `resolve.rs` sites and not who
  else builds a `ResolutionContext`; the pre-read's third new question
  ("what does every site that fills it pass") is answered from the callers
  of the caller too. Renamed: `ChooseModes`, `ChooseXValue`,
  `ChooseAlternativeCost`, `ChooseAdditionalCosts`, `ChooseTargets`, asked
  only as a spell is cast or an ability is put on the stack. The other four
  keep `source`, and `Question`'s header and each variant's doc say what it
  holds.
- **The owner's note on `for_x`:** a field named `for_x` or `paying_for`
  holds an id with nothing in the name saying so, which "makes sense for
  now but it's something to watch, could get to a point where a cratewide
  suffix rule needs to be implemented". It joins the `_id` suffix question
  already open for the tree (`attacker_id`, `player_id`).
- **`ChooseWithoutTargeting` is not the Aura's alone.** The first round's
  record said it "is also asked for an Aura entering", which read as if
  that were its one use. It is asked at four sites: three as a spell or
  ability resolves and one for an Aura entering without being cast. Its
  doc says so now. The owner's rule from this round: a name or a sentence
  that claims more than the thing does is worse than one that says
  nothing, since a claim that makes sense is passed over in review.
- **156's name claims more than the question does**, by the same probe:
  `PayCostsAsStackObjectResolves` is asked with nothing on the stack when a
  replacement effect's follow-up offers a payment. Not renamed: the name
  was the owner's pick, and the candidates are theirs to choose from
  (`PayCostsAsEffectResolves` read medium and right, `PayCostsEffectAsksFor`
  medium and "clumsy").
- **139: is the cost on the generic split a smell.** No: the question is
  about one cost, and nothing on the board holds a cost being paid, so the
  question carries it for the prompt's words and for the explanation of a
  capped share. The name `mana_cost` does not say it is the whole cost;
  candidates `mana_cost_to_pay` (the owner's word, from 147) and
  `total_mana_cost` both read medium, each leaving open whether the cost is
  whole.
- **147: why not `mana_cost_to_pay`.** The window's value is the cost less
  what the pool covers: for {2}{R}{R} with {R}{R} in the pool, 139 holds
  {2}{R}{R} and 147 holds {2}. Candidates for 147: `mana_cost_beyond_pool`
  (medium, read exactly), `mana_still_needed` (medium, "still" relative to
  what), `mana_pool_does_not_cover` (right in the first round, low in the
  second for its negated phrase), the owner's `remaining_mana_cost` (read
  as "still unpaid"). Not renamed.
- **159: the open amount is a cost.** The first round's record above
  overstated the debt's recorded fix: `codebase-state.md` says only that
  the unit becomes a `Cost`, so life and energy fit, and that keeps the
  field beside the costs. The owner asked for the field gone now. Built:
  `Cost::AnyAmountOfMana(ManaCost)`, a variable cost whose amount is chosen
  before anything is paid. `Primitive::Pay` and the payment's question lose
  `any_amount_of`, `payment_words` loses its second parameter, and the
  authoring word `may_pay_any_amount_of` goes, since `may_pay` writes it
  among the other costs. Each exhaustive match on `Cost` gained an arm with
  a true answer (mana's rank and footprint, payable at none, no object
  used), and `pay_single_cost` refuses one whose amount was never chosen.
  One prompt's words moved: "pay {U} and any amount of {1}" is now "pay {U}
  and pay any amount of {1}", each cost with its verb as the others have.
  Named for the mana it holds; the recorded debt widens the unit.
- **162: `amount_kind`**, the owner's word, for the role `total_kind` has on
  `ChooseObjectsWithATotal`: which kind of amount the number is. **163:
  `payable_amounts`**, the owner's pick.
- **Read blind**, six runs, none used a tool, no run saw two candidates for
  one field. High: `attacked_player_or_permanent`. Medium and right:
  `for_stack_object`, `amount_kind`, `Cost::AnyAmountOfMana`,
  `others_to_pay`, `amounts_to_choose`, `mana_cost_beyond_pool`,
  `PayCostsAsEffectResolves`. `payable_amounts` read low at the ask
  function's call, where nothing says the amounts are of mana, after
  medium in the first round. Three locals for the any amount's mana in
  `offer_payment` read low bare (`any_amounts`, `unit_of_any_amount`,
  `any_amount_of_mana`); the last is kept, the variant's own name with its
  definition ten lines above its one use, as the first round's record of
  `any_amount_of` found: no name for it reads without the cost beside it.
- **The pausing design's place on the route**: put to the owner with its
  options in this round's reply; not decided here.

### `decision/`'s whole read, page 3: the owner's third round, 2026-12-13

- **156: `PayCostsAsEffectResolves`** and **139: `total_mana_cost`**, the
  owner's picks.
- **147 stays `remaining_cost`, the owner's to pick.** The owner asked why
  a reading of `remaining_mana_cost` as "still unpaid" is a problem. With
  {2}{R}{R} to pay and {R}{R} in the pool, the {2} is unpaid and so is the
  {R}{R}: nothing leaves the pool while the window is open. The field holds
  {2}, the pool already taken off. A reader who takes it as what is unpaid
  takes the pool off a second time and stops tapping when the pool covers
  the field; `ManaWindowStop` stops when the field is empty. A blind reader
  given that board could not say which of {2}{R}{R} and {2} the name holds.
  Beside 139's `total_mana_cost` the pair reads total and remaining.
- **`for_stack_object`, read from the rules and not from the sites.** The
  owner asked that the split not rest on the one card that broke the first
  census. What uses the stack: a spell, an activated ability, a triggered
  ability. What does not: the rest of a replacement or prevention effect, a
  mana ability, an "as this enters" choice, a state-based or turn-based
  action. Targets are announced only for the first list (CR 115.1; a mana
  ability has none, 605.1a), and an alternative cost is a spell's (118.9).
  Modes, an X and optional additional costs are CR 601.2b's, which CR
  605.3 runs for a mana ability with nothing on the stack (605.3b): Kyren
  Toy's "{T}, Remove X charge counters from this artifact: Add an amount
  of {C} equal to X plus one." What an effect asks as it resolves can come
  from either list, and those five fields say `source`. The engine asks
  none of the three for a mana ability: the five questions have five ask
  sites, all in `engine/put_on_stack.rs`, reached from a cast, an
  activation and a trigger's placement, each after its object is on the
  stack. A check in
  the five ask functions that the object is on the stack, run and not
  kept, passed 3,256 tests and 100 games on each `fuzz_games` pool; the 8
  tests it failed each hand an ask function a card still in hand
  (`decision/ask/tests.rs`, six; `tests/phase_a6h_integration_test.rs`,
  two). `Question`'s header says what a mana ability cannot be asked
  through, and `codebase-state.md` has the item. Put to the owner: the
  three keep `for_stack_object` with the exception written down, or go
  back to a word that claims less.
- **159: one symbol, and the authoring word back.** The owner: the unit "is
  only ever going to be one symbol", "'Pay any amount of {2}{B}' doesn't
  really make grammatical sense, it would be 'You may pay {2}{B} any
  number of times'", and "an author should rarely if ever have to manually
  write a vec". `Cost::AnyAmountOfMana` and `AmountOf::AnyAmountOf` hold a
  `ManaSymbol`, `Generic` for "any amount of mana", and
  `may_pay_any_amount_of(symbol)` is back. A unit of several symbols went
  with it, and the test that paid {2} three times out of six mana. The
  other sentence, a cost paid any number of times (7 cards on Scryfall), is
  in `codebase-state.md`'s item on amounts paid as an effect resolves; its
  arithmetic is the code this round narrowed, so whether one cost serves
  both sentences is put to the owner.
- **The spellings of "provider".** The owner: "I like `DP` when the name is
  already long/has multiple previous words, but it can be nice to
  occasionally see it spelled out as with `ScriptedDecisionProvider`",
  and "If there has to be only one, I think `DP` is the most flexible".
  Applied where both halves agree: `FirstLegalAnswerProvider` is
  `FirstLegalAnswerDP`. Not touched: `ScriptedDecisionProvider`,
  `RandomDecisionProvider` and `RecordingDecisionProvider`, spelled out;
  `BorrowedProvider` in `test_support/`, for that unit; and the sixteen
  implementors in `mtgsim/src` and `devgui/src` with no suffix. Whether
  there has to be only one is the owner's.
- **The pausing design.** The owner asked whether it can go at the end of
  `decision/`'s sweep, and what in this module it touches. It can, as a
  design-only stop once #346 merges. Under the direction recorded at
  `setup-architecture.md`'s "Pausing at a decision", it reworks
  `provider.rs`'s trait, which the engine calls from inside its own call
  stack, and the `ask_*` functions the top-level procedures call; it keeps
  `question.rs`'s questions and options, which are what a paused game
  holds. Pages 4 to 6 of this read are nearly all `question.rs`. Its
  place on the route is written when the owner confirms it.
- **Read blind**, one run, no tool use. High: `may_pay_any_amount_of`,
  `Cost::AnyAmountOfMana`. Medium and right: `FirstLegalAnswerDP` (`DP`
  taken as "decision provider" from its use, with "decision point" and
  "default policy" as other guesses), `AmountOf::AnyAmountOf`,
  `plus_amount_of`, `PayCostsAsEffectResolves`, `total_mana_cost` (open:
  the printed cost or the cost after increases and reductions).

### `decision/`'s whole read, page 3: the owner's fourth round, 2026-12-13

- **The `source` fields: the owner picked the narrow split.**
  `for_stack_object` stays on `ChooseTargets` and `ChooseAlternativeCost`,
  the two the rules ask only of an object on the stack. `ChooseModes`,
  `ChooseXValue` and `ChooseAdditionalCosts` say `source` again, with
  their ask functions' parameters, and `Question`'s header says which is
  which and why. The check that the object is on the stack was offered
  and not taken up, so it is not kept.
- **147: `mana_cost_beyond_pool`**, the owner's pick, which a blind reader
  read exactly in the second round.
- **159: no decision.** The owner asked what "a test paid a unit of {2}
  three times out of six mana" meant; answered in the round's reply. The
  cost that pays several symbols a chosen number of times stays where the
  third round recorded it.
- **The pausing design stop is placed**, the owner's yes: the next PR
  after #346 merges, a design only. Written under "Order" below and at
  the head of `setup-architecture.md`'s "Pausing at a decision".
- **Found beside 147, fixed in its own commit**: `ManaAbilityWindow`'s doc
  said the question is asked again until the pool covers the cost. The
  window closes only on an empty pick or with no ability left (CR
  605.3a); read in the code, not run.
- **Not answered, so not done**: one spelling for every provider.
- No name is new this round, so nothing was read blind: `source` and
  `mana_cost_beyond_pool` were both read in earlier rounds.
- **Page 3 is settled.** Page 4 starts at 164.

### `decision/`'s whole read, page 4, read by the session 2026-12-13

Names 164 to 216, the rest of `Question`'s variants and fields, written by

    python plans/name_sweep_sample.py decision --seed corvo --whole --read-already plans/handoffs/name-sweep-read-decision.txt --skip 161 --count 53 --first-number 164 --html

`--first-number` is new: page 3's rounds changed how many names sit before
this page, and the name the owner was told is 164 is at position 162.

Read with the pre-read's questions, then blind, three runs, none used a
tool, no run saw two candidates for one field. With the owner, nothing
renamed:

- **165, 168: `source` on the two questions whose names say "damage
  source".** `ChooseDamageSource { source }` and the prevention
  allocation's `source` are the object whose effect asks, and each doc has
  to say it is not a damage source. Read low both times ("could be read as
  the chosen damage source; I can't tell which"). Candidates:
  `effect_source` and `for_effect_of`, each medium and read right.
- **171 and seven more: `metadata`**, on every question a choose step
  asks. Read low twice ("the name is generic"). `choose_step` read medium
  then low ("step" is a turn's step in Magic), `choice` low twice (the
  selected option). Two candidates that read no better point at the shape:
  the struct bundles the asking object, whether the answer is secret and
  whom it is for, and the three as fields of the variant need no word.
  Its type, `ChoiceMetadata`, is on page 5.
- **190 `earlier_chosen`**: low. `piles_already_chosen` and
  `earlier_chosen_piles` each medium and right. Its twin on
  `SeparateIntoPiles`, `earlier_piles`, read low too and was passed in a
  draw.
- **194 `role`**: low, and so did `chosen_player_will` ("a half-sentence")
  and `chosen_to`. The field follows its type, `ChosenPlayerWill`, on
  page 5.
- **204 `to`**: low ("a player or a zone"), `to_zone` medium. It stands by
  the owner's ruling that a zone's field is `from`, `to` or `zone`.
- **211, 213: `Scry::source` and `OrderLibraryCards::source` are
  `Option`s that only a test fills with `None`.** For a scry no rule has
  one with no spell or ability behind it, so the `Option` is the type
  stretched for tests that perform the action bare. For the order the
  rules have three with no object behind them (CR 103.5, 712.21a, 729.3a),
  none asked yet, so its `Option` is the rules'. A shape question.
- **183 `how_many_votes` and 178 `offered_numbers`: no code reads
  either**, by `name_sweep_field_readers.py`. Every site writes the votes
  as the literal 1; several votes are recorded debt (`codebase-state.md`,
  CR 701.38d).
- **Checked and standing**: `ChoosePile::how_many` beside
  `how_many_piles` (medium and right bare; `how_many_to_choose` and
  `how_many_piles_to_choose` the same), `Scry::how_many`, `object`,
  `commander`, `legend_name`, `offered_numbers`, `how_many_piles` (each
  high); `to_bottom`, `prevention_amount_left`, `offer`, `how_many_votes`
  (medium, right). Two variant names read low for the rule behind them and
  right in what they say: `ChooseWhichEventTriggersDelayedAbility` and
  `ChooseOtherObjectsToMoveAsObjectEnters`.
- **Fixed, its own commit**: five doc sentences that said more or less
  than their sites pass, each read in the code and not run.

### `decision/`'s whole read, page 4: the owner's first round, 2026-12-13

The owner marked 164 to 206. Five names were theirs and went in as one
commit; the rest are questions answered in the round's reply, and each
waits on the owner's pick. Seven blind runs, none using a tool. The first
three showed a candidate for `DecisionContext` beside the old name on
other lines, so that one item was read again alone, a candidate a run.

- **Applied, the owner's names**:
  - 169: `ChooseWhichSimultaneousEventTriggersDelayedAbility`, with its
    ask function. Read medium twice and low once; CR 603.7b's word is
    "simultaneously".
  - 170: `ability_source` on it, the word CR 603.7d–g use for a delayed
    triggered ability. Medium twice, read right.
  - 192, 196, 198, 202: `entering_object` on the four questions asked as a
    permanent enters, the owner's word on three and the fourth by the
    word. Medium or high in every run.
  - 194: `chosen_player_role`. Low three times, and each reader took the
    role as the chosen player's, which is what the owner asked of it.
  - 204: `to_zone`. High twice, medium once. This one field only: it sits
    beside two object ids with no `from`. The owner's ruling that a zone's
    field is `from`, `to` or `zone` stands elsewhere.
- **`source`, flagged on 165, 168, 170, 199, 203 and 206, and the owner's
  `effect_` prefix.** What was found:
  - The CR has no "source of an effect": searched, `tmnt.txt` says source
    of an ability, of damage, of mana and of a delayed triggered ability.
    CR 614.12 says an entry's replacement effects "may also come from
    other sources".
  - `ResolutionContext::effect_source()` is already the engine's word for
    the object a resolution's effects are attributed to, the permanent for
    an ability. A question asked as an effect resolves is handed the
    ability's object on the stack instead (`ctx.source`), so
    `effect_source` on such a question puts the word on two objects in one
    file.
  - `source` beside `entering_object` still read low twice ("can't be told
    apart from `entering_object`"). `effect_source` read medium and right
    at each of seven places. `replacement_effect_source`,
    `prevention_effect_source` and `copy_effect_source` each read medium
    and right. The owner's `object_with_prevention` read medium,
    `allocating_for` low, and `copier_id` medium, though for Cytoshape the
    field holds the spell and the copier is its target.
  - Every one of the 32 test literals for the questions asked as a
    permanent enters passes one id for `entering_object` and `source`.
- **167: the owner asked for `ChooseDamageSourceToPrevent`.** CR 609.7b
  has these effects "prevent or replace damage from sources", and a
  redirection is a replacement (CR 614.9: Jade Monolith, Harm's Way), so
  that name says less than the rule. It,
  `ChooseDamageSourceToPreventOrReplace` and `ChooseDamageSourceForEffect`
  each read high.
- **171: the owner asked whether each `Choose…` variant should write out
  what it needs.** The session's answer is yes. The bundle is not on every
  question a choose step asks: a choice of objects goes out as
  `ChooseWithoutTargeting { source }`, and `choose_and_keep` refuses a
  secret choice of objects and a choice of objects for each player because
  that question cannot say either. Flat, `is_secret` read medium or high;
  `choosing_for` read low in four spellings (`choosing_for`,
  `answering_for_player`, `chosen_for_player`, `for_player`), each reader
  unable to tell it from the chooser. Its type and fields are on page 5.
- **183: how several votes work.** Answered in the reply; the field stays
  (the owner, 2026-12-11: rules data no client shows yet stays).
  `codebase-state.md`'s item on one vote a voter gained what the answer
  found: Ballot Broker's extra vote is optional, and where the 1 is
  written.
- **The piles' fields, to be named alike on both variants.** The same two
  words on both read wrong on `ChoosePile`: `how_many_piles` as the piles
  to choose from, `earlier_piles` and `piles_so_far` as the whole set. The
  pair that differs only by the variant's verb read right:
  `how_many_piles_to_make` (high) and `piles_already_made` (medium),
  `how_many_piles_to_choose` and `piles_already_chosen` (medium each).
  `earlier_piles` has no number on page 4 because the owner passed it in a
  draw.
- **197, 200: `AcceptOfferAsObjectEnters` and `EntryOffer`.** The owner
  asked why it is not a nested `Question`. No variant asks either thing it
  offers: a cost is asked only as an effect resolves, and putting counters
  is asked nowhere. Two flat variants read high
  (`PayCostAsObjectEnters`, and `MayPayCostAsObjectEnters` with
  `MayPutCountersAsObjectEnters`) or medium
  (`PutCountersAsObjectEnters`); the owner's
  `AnswerQuestionAsObjectEnters` read medium. `cost_words` reaches every
  cost's words through `EntryOffer::PayCost` today.
- **164: `DecisionContext`'s own name.** Alone, it read medium ("the
  circumstances in which a decision is being asked", "vague");
  `AskedQuestion` medium and right, `Ask` medium, `QuestionAsk` low. The
  type's name is on 439 lines in 68 files, and its variants and methods
  are on page 5.
- **For `engine/`'s unit, read in the code and not run**:
  `player_the_instruction_names` hands `ChoosePlayer` the permanent an
  ability came from (`ctx.effect_source()`), where every other question
  asked as an effect resolves holds the ability's object on the stack,
  which is what `Question`'s header says they hold.

### `decision/`'s whole read, page 4: the owner's second round, 2026-12-13

The owner picked among the first round's candidates and asked three
questions. The picks are two commits, the renames and the reshape; the
questions were answered in the round's reply and wait on the owner. Six
blind runs, none using a tool, each candidate for `DecisionContext`'s name
in a run of its own with the old name on no line.

- **The `source` group, the owner's pick: the kind of effect in the
  name.** `prevention_effect_source` on the allocation,
  `replacement_effect_source` on the three questions asked as a permanent
  enters that held a `source`, `copy_effect_source` on
  `ChooseObjectToCopy`. `ApplyOptionalReplacement::source` was not among
  the owner's numbers and holds the same object, a replacement effect's
  source, so it took the word; said to the owner as the one name past
  their numbers. Everywhere else `source` stays. Read this round:
  `replacement_effect_source` medium and high, `prevention_effect_source`
  medium and high, `copy_effect_source` high twice.
- **167: `ChooseDamageSourceToPreventOrReplace`**, the owner's pick, with
  its ask function. Its field stays `source`, as the first round's reply
  said it would: read medium and right, one reader noting that the line
  still holds two senses of the word.
- **The piles' fields, the owner's pick**: `how_many_piles_to_make` and
  `piles_already_made`, `how_many_piles_to_choose` and
  `piles_already_chosen`. Read this round: the first pair medium twice,
  the second medium and low. One reader took `piles_already_made` for a
  count and one could not tell a count from a list for either; the owner
  asked the same of `earlier_piles`. Both hold each pile by its objects.
- **171: the three facts are written out**, the owner's yes.
  `ChoiceMetadata` is gone. The ten questions it was on each hold `source`,
  `is_secret` and `choosing_for`, the ask functions take the three, and
  the choose step's `AnsweringHow::Asked` holds the two that vary.
  `Question`'s header says what `is_secret` and `choosing_for` are. Done
  now and not with page 5's names, so that page 5 shows the fields where
  they sit. Three things follow:
  - `choosing_for` keeps its name until the owner reads it on page 5. It
    read medium once and low once this round, low four times in the first.
  - `metadata_words`, a private function of `words/display.rs`, lost its
    word with the struct and is `secretly_and_answering_for`, read medium
    twice and right. The handover read it as a guess beside its call, and
    it is `ending_if_secret_or_for_another_player`.
  - 45 test lines that expect a question by its kind alone now write
    three placeholder fields
    (`source: ObjectId::UNASSIGNED, is_secret: false, choosing_for: 0`)
    where they wrote one call. That is `test_support/`'s to look at, with
    the filler it already has listed.
- **Page 5 is cut by what is unread, not by `--skip`.** Writing the facts
  out and the renames changed how many unread names sit ahead of page 4,
  so `--skip 214` no longer lands on page 5's first name. Mark pages 1 to
  4 read first. Page 5 starts at 217, and `is_secret` and `choosing_for`
  go on it once each, as fields of ten variants.
- **164: `DecisionContext`'s name, talked through, not decided.** The
  owner found `AskedQuestion`'s past tense wrong on a parameter. Read this
  round: `Ask` with variants `First` and `Again`, medium twice, each reader
  unsure whether it is the question or a wrapper around one; `Asking`,
  medium, "unusual"; and the shape with no type, `question` and
  `rejection_reason` as two parameters, medium and right, where a reader
  could not say what a bare `None` at a call stood for. `Prompt` is the
  dev GUI's type and was not offered.
- **183: when a voter's count is built.** `codebase-state.md`'s item on
  one vote a voter is slotted to `player-scoped-values`. Nothing changes
  in this PR.
- **197, 200: the owner asked why putting counters is not a cost.** Found:
  - `Cost::AddCounters` exists, for counters put on the permanent whose
    cost it is, and paying it is not built.
  - What tribute writes is not a cost in the engine. It is a row of the
    entry's "enters with counters" list marked as the putter's choice, and
    a yes pays nothing: the permanent enters with the counters in the one
    event. A cost chosen as a permanent enters is paid as its own event
    just before.
  - CR 702.104b's own words are "if tribute wasn't paid".
  - Unleash's and riot's optional counter is not this question. It is the
    whole effect's "may", asked as `ApplyOptionalReplacement`.
  - `PayCostAsObjectEnters` holding `Cost::AddCounters` read medium twice:
    each reader placed the counters on the entering object and said the
    cost's own name does not say where they go.
- **For `types/costs.rs`'s unit, found beside 197**: `Cost` has no way to
  say counters a player gets as a cost (The Serpent Society's "Ward—Get
  five poison counters"). `Cost::AddCounters` puts them on a permanent.
  Not sized.
- **`codebase-state.md`'s item on a choice of objects** names the two
  shapes that err until `ChooseWithoutTargeting` can say them, in the
  fields' own words now that the struct is gone.

### `decision/`'s whole read, page 4: the owner's third round, 2026-12-13

Two questions from the owner, on the two names the second round left
open. Nothing is applied; each waits on the owner's pick. Six blind runs,
none using a tool, one candidate for a name in each: four for the
parameter, two for the question.

**164, the type every provider method is handed.** The owner asked whether
it could be a boolean, `is_first_ask`, since the candidate names give the
thing more weight than it has, and said an optional parameter named
`rejection_reason` reads as if it always holds one.

- **A boolean cannot carry what its readers use.** Read in the code, not
  run: the dev GUI words the reason for the player (`devgui/src/prompt.rs`),
  the random agent keeps each action the engine could not complete so that
  it does not choose it again, and the engine errs after `REJECTION_LIMIT`
  refusals in one priority window (`engine/priority.rs`), the trace writes
  it on the ask's record, and `words/why.rs` says "offered, then
  reversed" from it.
- **The owner's read of its weight is right.** Four question kinds are ever
  asked again, each for one reason of its own: `ChoosePriorityAction` with
  `CouldNotComplete`, `DeclareBlockers` with `IllegalBlocks`,
  `OrderCostPayments` with `OrderLeavesACostUnpaid`,
  `ChooseObjectsWithATotal` with `TotalOutsideTheBound`. Three source
  files hold a provider that reads the reason (the random agent, the dev
  GUI's, and a recorder in `test_support/`), and two tests' own providers
  do; there are 53 implementations.
- **Each reason on its own question was sized and not offered**:
  `Question::ChoosePriorityAction` is written 118 times, and each would
  gain a field that is empty at all but one site.
- **The shape the owner leans to**: no type, the question and the reason as
  two parameters, the second named so that it shows it may be absent. Read
  blind: `rejection_of_last_answer` medium, and as something that may be
  absent; `reason_for_asking_again` medium, where the reader said the name
  alone "sounds mandatory"; `if_asked_again` reads as a condition, so as
  absent on a first ask, and does not say what it holds ("could also be
  misread as a boolean"); `rejection_if_asked_again` medium, as absent on
  a first ask, "odd for a parameter".
- **What that shape costs, counted**: 227 signatures name the type today,
  35 of them to ignore it, and each of those would ignore two parameters. 84
  sites build a first ask and would pass a bare `None`; the 22 that go
  through `answer_pick_n`, `answer_allocate` and `answer_pick_number` need
  not, since none of the four sites that ask again uses those three.
- **The reason kept on the game, read by the providers that want it, was
  weighed and not offered**: every ask function holds the game as
  `&GameState`, so a stored reason needs a cell to be cleared through, and
  a reason left set is a wrong answer the parameter cannot give. Where a
  pending question's facts live is the pausing design stop's subject.
- The four ask functions that can ask again already take a parameter named
  `rejection_reason: Option<RejectionReason>`; the owner's reading of that
  name covers them.

**197 and 200, the question an entry asks yes or no.** The owner did not
follow the second round's answer, asked whether every cost paid as an
object enters is a replacement effect, custom cards included, and asked
why the counters are not among the costs.

- **Every "as this enters" is a replacement effect by its wording** (CR
  614.1c, and 614.1d for one object's effect on others), and CR 614.12b
  calls what a player pays for one its "costs". In the engine the question
  is built at two sites, both in `engine/replacement/pipeline.rs`, both
  from the replacement effect being applied. A card that says "when this
  enters, you may pay" is a triggered ability and asks
  `PayCostsAsEffectResolves`.
- **The division is the card data's own.** `EnterModsTemplate`, what an
  entry replacement adds, holds `counters`, a row for each "enters with"
  (CR 122.6a: the kind, how many, who puts them, and whether that player
  may decline), and `unless_paid`, the cost of "you may pay [cost]. If you
  don't". The question's `EntryOffer::PutCounters` is asked for a row a
  player may decline and `PayCost` for `unless_paid`. That is the owner's
  "enters with" against "cost as entering"; "offer" and the doc's "gift"
  hid it, and the second round's answer led with when each happens, which
  is true and is not the reason.
- **A yes means opposite things.** A cost paid, and nothing else of the
  effect applies (the land is not tapped). A row accepted, and the row
  applies (the creature has the counters).
- **The second round's option a is withdrawn as the recommendation.** It
  built a `Cost::AddCounters` at one line, from a `counters` row, so that
  the question could say "cost" where the card data says "enters with".
  The owner asked why that cost was not in `cost.clone()` with the rest;
  it was not a cost anywhere else.
- **A card that words counters as a price** ("as this enters, you may put a
  -1/-1 counter on it. If you don't, it enters tapped") writes
  `unless_paid: Cost::AddCounters` and is asked the cost question.
  `pays_as_object_enters` pays life alone and refuses every other cost, as
  `codebase-state.md`'s item on an entry choice's cost records; paying that
  one would be entering with the counters (CR 122.2).
- **No card writes a row a player may decline.** One test file builds the
  tribute creature it enters, and `codebase-state.md`'s item on tribute
  records that nothing remembers whether it was paid.
- **Candidates read blind**, each beside `PayCostAsObjectEnters { cost }`:
  `HaveObjectEnterWithCounters` medium to high, "have" a guess that was
  right, the words CR 702.104b uses; `PutCountersAsObjectEnters` medium.
  Both readers told the two questions apart and said the first is no
  payment. `PayCostAsObjectEnters` read medium twice. `EntryOffer` goes
  with either.

### `decision/`'s whole read, page 4: the owner's fourth round, 2026-12-13

The same two names. Nothing is applied. Two blind runs, neither using a
tool.

**164.** The owner rejected the third round's four names for the optional
parameter, each for a reason that is now a test for any other:

- `rejection_of_last_answer` names a "last answer" the reader has no
  context for;
- `rejection_if_asked_again` reads as what will happen if this ask fails;
- `reason_for_asking_again: None` reads as "there is no reason to ask
  again", not as a first ask;
- `if_asked_again` does not say what it holds.

The owner's own: `reask_data`.

- **Why each name failed the same way**: an `Option` asks one word to say
  both that this may be a first ask and what an ask again carries.
- **An ask again as a provider method of its own**, where the reason is
  never optional, was sized and not offered: 31 providers hand a question
  on to another provider (13 in source, 18 in tests), and each would have
  to hand the new method on too or drop the reason without a word. A
  parameter the compiler forces through cannot be dropped.
- **Read blind.** `reask_data: Option<&RejectionReason>`: what it holds,
  medium; `reask_data: None` as a first ask, medium; "reask" a guess at
  low, and "data" called vague; a bare `None` at a call "unreadable"
  without the signature. `reask: &Reask`, an enum of `No` and
  `Because(RejectionReason)`: medium, and its two cases medium to high;
  `&Reask::No` read as a first ask at the call that passes it.
- No identifier holds "reask" today; the engine's comments write "re-ask".

**197 and 200.** The owner asked whether tribute is an `unless_paid`, or
whether its "if tribute wasn't paid" effects are triggered after the
entry, and said the two questions' separation still made no sense.

- **A tribute card has two abilities** (Fanatic of Xenagos, Scryfall,
  2026-12-13): the keyword, a replacement effect as it enters, and "When
  this creature enters, if tribute wasn't paid, ...", a triggered ability
  after it has entered. Its ruling of 2014-02-01 says a paid tribute is
  the creature entering with the counters.
- **`unless_paid` is the other shape**: what happens unpaid is part of the
  entry itself (Steam Vents enters tapped). An unpaid tribute changes
  nothing about the entry.
- **The game tells counters put as a cost from counters put by an
  effect.** Doubling Season's ruling of 2024-11-08 says so, and its card
  file quotes it; another of its rulings, that it affects a permanent
  entering with counters, is
  `doubling_season_doubles_the_counters_a_permanent_enters_with`. Derived
  from those and tribute's ruling, with no ruling that names both cards:
  tribute's counters are doubled, and counters paid as a cost would not
  be.
- **A resolving spell is already asked two questions for the same
  split**: `ApplyOptionalEffect`, "you may [do it]", and
  `PayCostsAsEffectResolves`, "you may pay [costs]".

### `decision/`'s whole read, page 4: the owner's fifth round, 2026-12-13

**164, applied.** The owner picked the shape with no wrapper type, on how
badly a bare `None` reads in the other. `DecisionContext` is gone: a
provider method takes `question: &Question` and, beside it,
`reask: &Reask`, an enum of `No` and `Because(RejectionReason)`. One
commit, 72 files; its message holds the old-to-new table.

- **The loops that ask again** (a priority action that could not
  complete, illegal blocks, a payment order that leaves a cost unpaid, a
  total outside its bound) hold a `reask` that starts at `Reask::No`.
- **Helpers that never read the re-ask take the question alone**:
  `fuzz_games`' census, `can_resume_turn_from`, four test helpers and
  `pick_number_from_offered_numbers`.
- **`OpenQuestion`** holds `question` and `reask` where it held `context`,
  and a local of that type is `open`.
- **The dev GUI's four `Prompt` constructors take the `OpenQuestion`**
  their caller had built: split in two, the context gave
  `Prompt::allocate` eight parameters against clippy's seven there.
- **Read blind**, three runs, none using a tool: `Reask`, `Reask::No`,
  `Reask::Because`, `reask`, `reasks_at`, `open` and `open.reask` each
  read right at medium or better. Two doc sentences were reworded after a
  reader needed two passes.
- **Not ported**: the probes under `plans/references/pausing-probes/` and
  the two notes under `plans/atomic-tests/supplemental-docs/` still write
  `DecisionContext`. Each is a record of what was run or written then; a
  probe is ported when it is next run.
- `plans/parallel-bodies.md` lost two rows whose functions are gone.

**197 and 200, nothing applied.** The owner asked to see last round's
pair at real sites, named what is wrong with it (one question is named
for counters, one member, and the other for a cost, a whole category),
asked whether "enter with" could be generic with counters as one kind,
and said the names around entry still feel messy. **The owner's rule,
from this round on: that the tree already does something a certain way
is no evidence for a name or a shape; at best it is neutral.**

- **What a printed card asks yes or no as a permanent enters** (Scryfall,
  full oracle text by regex, 2026-12-13):
  - pay or do something, or it enters tapped: 26 "may pay" and 22 "may
    reveal" lands;
  - do something, and then it enters with counters: 4 (Dragon's Disciple,
    Rescuer Sphinx, Ulamog's Despoiler, Arsenal Thresher);
  - have it enter with counters, at no cost: tribute 11, riot 13,
    unleash 15;
  - have it enter tapped, at no cost: 1, Mariposa Military Base.
  Devour's 25 choose objects, which is another question.
- **Put to the owner**, each at the two build sites, a reader and a test:
  last round's pair, and the generic one, `PayCostAsObjectEnters { cost }`
  beside `HaveObjectEnterWith { enters_with: EntersWith }` with one case
  today, `EntersWith::Counters { counter, how_many }`. Recommended: the
  generic one, since both names then say the act and both payloads say
  the particular thing, and print has a second kind waiting.
- **Carrying the engine's whole `EnterMods` as the payload** was sized
  and not recommended: it also holds a copy, an attachment and an attack,
  none of which is a yes or no, and it brings two unread field names
  (`n`, `by`) into the question.
- **The names around entry, for `types/replacement.rs`'s unit**: two
  stems for one idea, and a part named with the other stem from its
  whole. `EnterMods` (265 uses) holds `EntryCounters` (23);
  `EnterModsTemplate` (128) holds `EntryCountersTemplate` (12);
  `Rewrite::EnterWith` (55) holds a template that also says what the
  permanent enters as and what cost switches it off.
- **For its slot, not done**: an optional replacement whose whole effect
  is "you may have this enter with" (unleash, Mariposa Military Base) is
  asked as `ApplyOptionalReplacement`, which says nothing of what is
  offered. Read in `engine/replacement/pipeline.rs`, not run with such a
  card: none is registered.

### `decision/`'s whole read, page 4: the owner's sixth round, 2026-12-13

**197 and 200, nothing applied.** The owner called the generic shape the
best so far and asked whether it fits every case before moving on: a
census of every "may have" at entry, whether "enters prepared" (Secrets
of Strixhaven, CR 723, after the frozen rules) is a case of
`EntersWith`, why unleash would be a case of its own, how Callidus
Assassin looks, and whether "may have this enter as a copy" belongs
here.

- **The census, widened** (Scryfall, full oracle text by regex,
  2026-12-13, seven searches). "May have ... enter": 82 cards, of which
  66 enter as a copy (3 of them "tapped as a copy": Vesuva, Echoing
  Deeps, Callidus Assassin), 15 are unleash and 1 is Mariposa Military
  Base. "Enters with your choice of": 24, of which riot's reminder text
  and 8 that pick one counter of several. "Enters prepared": 41, none
  with a "may". Beyond those: Shoe Tree ("with up to two"), Mox Diamond
  ("would enter, you may ... instead").
- **So every printed yes or no about an addition offers one kind**:
  counters on 39 cards (unleash 15, riot 13 by CR 702.136a, tribute 11)
  and tapped on 1. A case per kind of addition fits all 40.
- **What the engine asks today, run** in a probe crate outside the tree,
  each shape entering once answered yes and once no:
  - "you may have it enter with a +1/+1 counter" (unleash's shape) and
    "you may have it enter tapped" (Mariposa's): the whole effect's
    `ApplyOptionalReplacement`, which carries nothing of what is offered;
  - tribute: `AcceptOfferAsObjectEnters` with `PutCounters`, asked of
    the opponent;
  - "you may pay 2 life, or it enters tapped": the same question with
    `PayCost`;
  - "you may have it enter tapped as a copy of a creature" (Vesuva's and
    Callidus Assassin's shape, written as `EnterAsCopy` with the
    exception `Additionally(EnterModsTemplate::tapped())`):
    `ChooseObjectToCopy`, tapped when a creature is picked and untapped
    when none is, as Vesuva's ruling of 2021-03-19 says.
- **A correction to the fifth round.** It said Mariposa Military Base
  would add a second case. It would only once an optional "enters with"
  asks the entry question in place of `ApplyOptionalReplacement`, which
  is an engine change. No card or test in the tree has an optional
  replacement whose rewrite is `EnterWith` (by search: the optional
  definitions found are all copies), so no fixture would move.
- **Answers given.** Unleash is no case of its own: its offer is
  `Counters` with one counter, and its "can't block" is a second static
  ability. "Enters prepared" is never asked, so it is no case of the
  question's `EntersWith`; it is something the card's replacement says
  the permanent enters with, on the engine's side. A copy is not an
  addition: its "may" is answered by picking the permanent to copy or
  none, which a yes or no cannot carry.
- **Why the question's type and the card's cannot be one type**: a card
  writes an amount as an expression, and a question carries the number
  it came to.

### `decision/`'s whole read, page 4: the owner's seventh round, 2026-12-13

**197 and 200, the shape not yet confirmed.** The owner asked how
Invigorate fits, and a made-up creature ("As this creature enters, you
may have an opponent gain 5 life", or create a 1/1, or put a card of
their choice from their graveyard into their hand; "If you do, this
creature enters prepared"); ruled that a reroute or other "flow not
function" change the sweep uncovers is done as it is found; and said
`HaveObjectEnterWith` reads too narrow for a variety of additions and
overlaps `EnterMods` and `ApplyOptionalReplacement`.

- **Invigorate is a cost paid while casting**, an alternative cost (CR
  118.9), and CR 119.7 calls a player gaining life a cost in so many
  words. It is asked as `ChooseAlternativeCost` and reaches no entry
  question. Printed (Scryfall, 2026-12-13): 3 cards with "rather than
  pay ..., you may have" (Invigorate, Reverent Silence, Skyshroud
  Cutter), and 3 cumulative upkeep costs an opponent gets something
  from (Wall of Shards, Varchild's War-Riders, Sheltering Ancient).
  **For `types/costs.rs`'s unit:** `Cost` has no arm for a player
  gaining life or creating a token, so none of the six can be written.
- **The made-up creature is a cost paid as it enters**, the printed
  family "as this enters, you may [cost]. If you do, it enters with
  ..." (Rescuer Sphinx, Ulamog's Despoiler). Its question is the pay
  question, unchanged. Three things keep it from being written today,
  read in the types and not run: those `Cost` arms;
  `EnterModsTemplate::unless_paid` says only "if you don't"; and
  prepared is after the frozen rules.
- **Found: the pay question carries what is paid and not what paying
  changes** (a shockland's "or it enters tapped" is on the card alone).
  Put to the owner as an offer.
- **The reroute, done in this PR** ("An optional 'enters with' is asked
  by what it offers"). A whole effect's "may" that would add one kind
  of counter to one entering permanent, or have it enter tapped, asks
  the entry question carrying that, where it asked
  `ApplyOptionalReplacement`. An effect applying to several entries at
  once, offering more than one thing, or with a part that asks for
  itself keeps the plain question. Five tests, one of them that limit.
  **One existing test moved**, which the sixth round's search had said
  none would: `a_token_whose_proposal_differs_is_not_served_its_runs_frame`
  builds its optional effect through a helper the search did not match.
  Three Goblins entering were each asked a question naming no Goblin;
  each is now asked by name.
- **Three pairs of names read blind, one reader a pair, no tools.** Each
  question was read right at medium. Asked what else would fit the
  payload's type by its name alone:

  | Question, payload | "prepared" | "an artifact in addition" | "as a copy" |
  |---|---|---|---|
  | `HaveObjectEnterWith`, `EntersWith` | yes | unsure | no |
  | `ModifyHowObjectEnters`, `EntryModification` | unsure | yes | unsure, leaning yes |
  | `ApplyEntryModification`, `EntryModification` | unsure | yes | unsure, leaning yes |

  A copy must stay out: its "may" is answered by a pick. Put to the
  owner with the first pair recommended.
- **A candidate for its page, no verdict:** three of the four readers
  took `expect_no` two ways, the answer is no or the question is not
  asked.
- **For `types/replacement.rs`'s unit:** `EnterMods`, everything one
  entry carries, and `EntersWith`, one thing a player is offered, read
  as one word; the first is the one to rename.

### `decision/`'s whole read, page 4: the owner's eighth round, 2026-12-13

**197 and 200, settled: "a, apply g".** The yes-or-no question an entry
asks is two questions, applied as one reshape ("An entry asks two yes or
no questions: pay a cost, or have it enter with something"). Page 4 is
settled with it.

| Was | Is |
|---|---|
| `AcceptOfferAsObjectEnters { offer: EntryOffer::PayCost(cost) }` | `PayCostAsObjectEnters { cost }` |
| `AcceptOfferAsObjectEnters { offer: EntryOffer::PutCounters { .. } }` | `HaveObjectEnterWith { enters_with: EntersWith::Counters { .. } }` |
| `EntryOffer::EnterTapped` | `EntersWith::Tapped` |

- **Names that followed the type's, mine and shown to the owner after
  being applied**, since "apply g" came before they were shown:
  `sole_entry_offer` to `sole_enters_with`; `entry_offer_words` to
  `enters_with_words`, its cost half now the body of `cost_words`,
  which had reached every cost's words by wrapping the cost in an
  offer; and four test helpers (`the_two_life_payment`,
  `the_one_counter`, `entering_tapped`, `the_counter_for`).
- **Read blind, one run, no tools.** `PayCostAsObjectEnters`,
  `HaveObjectEnterWith`, `EntersWith` and its two cases, and
  `enters_with_words` high; `sole_enters_with`, `enters_with` and the
  four test helpers medium, each read right. Two doc sentences took two
  reads and were rewritten and reread.
- **The question's name as text changes** with the variant
  (`Question::as_str`), and the list of every kind in two tests gains a
  place.
- **Open with the owner:** whether the pay question also carries what
  paying changes.
- **Next:** page 5, from the owner's number 217.

### `decision/`'s whole read, page 4: the owner's ninth round, 2026-12-13

The helper names of the eighth round stand ("names are fine"). Two
questions from the owner, nothing applied.

- **Both entry questions can be asked about one entry, run** in a probe
  crate outside the tree. A creature with a shockland's payment and a
  separate "you may have it enter with a +1/+1 counter" asked its
  controller which effect applies first, then `PayCostAsObjectEnters`,
  then `HaveObjectEnterWith`. One effect whose unpaid half holds counters
  an opponent may put on asked the controller to pay and, after a no, the
  opponent about the counters.
- **The owner's example, "an opponent may pay {2}. If they do, this
  creature enters tapped", is one question**, the payment, asked of the
  opponent; "enters tapped" is what paying changes. Read in the code and
  not run: the payer is the effect's controller, only life has a payment
  there, and the card data has "if you don't" alone. No printed card has
  an opponent pay as a permanent enters (Scryfall, one regex, 2026-12-13).
- **The pay question carrying what a no changes, built as a throwaway and
  run, then held.** The owner leans to the field name `if_not_paid` and
  ruled that it waits for a card that needs it: no registered card has an
  entry choice with a cost. `codebase-state.md` holds it as a deferred
  migration with the shape and the card counts. Read blind, one candidate
  a run, none using a tool: `enters_with_if_not_paid` medium to high,
  `otherwise_enters_with` medium ("otherwise than what"), `if_not_paid`
  high in a literal and, bound bare, "a bool, a count, a cost".
- **Page 4 is settled.** Pages 1 to 4 are marked read in
  `plans/handoffs/name-sweep-read-decision.txt`.

### `decision/`'s whole read, page 5, read by the session 2026-12-13

Names 217 to 264: `is_secret` and `choosing_for` once each, the small
types beside `Question`, why an answer is refused, and `DecisionOption`'s
variants. Page 6 is 265 to 305, `DecisionOption`'s payload types and the
functions under them. Written by, page 6 with `--skip 48 --first-number
265` and no `--count`,

    python plans/name_sweep_sample.py decision --seed corvo --whole --read-already plans/handoffs/name-sweep-read-decision.txt --skip 0 --count 48 --first-number 217 --html

- **Cut by what is unread.** `name-sweep-read-decision.txt` gained the
  names of pages 1 to 4, all but one `is_secret` and one `choosing_for`,
  and the eight the owner picked in a round (`EntersWith` and its cases,
  `Reask` and its cases). 89 names are left.
- **The page shows an enum's doc for a field no variant's doc names.**
  `is_secret` and `choosing_for` are said once, in `Question`'s own doc,
  and the page had printed "none" for both.

Read with the pre-read's questions, then blind, six runs, none using a
tool, no run with two candidates for one name or a type's candidate
beside its old name. Nothing is renamed; each goes to the owner beside
the page.

- **218 `choosing_for`: five names read low, so the shape.** A reader
  takes the player for a count (a player's id is a bare integer) or
  cannot tell them from the chooser; `answer_is_about` was the fifth.
  Read medium and right, the first reading above low: an enum that says
  both cases, `answer_for: AnswerFor::AskedPlayer` and
  `AnswerFor::AnotherPlayer(player)`. `for_each_player: Option` and
  `about_other_player: Option` read low. The field is on 210 lines.
- **222, 223: `ChosenPlayerWill` and its pronoun.** The field is
  `chosen_player_role`, and both variants end in `It`. Read medium with a
  doubt ("control of the object or of the choice").
  `ChosenPlayerRole::ControlsEnteringObject` read high and
  `MayPutCountersOnEnteringObject` medium.
- **219 `AmountOf`**: the field that holds one is `amount_kind`, the
  owner's word. `AmountOf` and `AmountKind` each read medium and right.
- **225 `Question::as_str`** returns the variant's name and none of its
  fields. Medium ("may be a debug label rather than the prompt text");
  `variant_name` high, `kind_name` medium.
- **242 `LastKnown`**, an adjective with no noun beside its twin
  `Object`: low with its payload out of sight. `LastKnownObject` and
  `ObjectThatLeft` each medium and right.
- **247 `Attack::target`.** The frozen rules never call what a creature
  attacks a target (CR 508.1b: "which player, planeswalker, or battle"),
  and the owner's word for the role on `AssignTrampleDamage` is
  `attacked_player_or_permanent`, read high here too. `target` read high
  as well: the finding is the rules' word and one role under two names.
  Its type, `AttackTarget`, is another unit's.
- **251 `NormalCost`**: medium, "normal compared with what?". Its doc and
  CR 118.9 say "mana cost". `ManaCost` read medium ("could also mean pay
  a mana cost as one step").
- **264 `Replacement`**: the unit writes "replacement effect" everywhere
  else. Both read medium.
- **254 `Number`, a finding and no candidate.** One site offers an event
  as its record's sequence number where no object tells two events apart
  (`engine/triggers/delayed.rs`, CR 603.7b's choice), and
  `words::display` prints an option's number alone. Read in the code and
  not run. The doc says a number is one of a list of legal numbers.
- **244 `Action`** holds only a `PriorityAction` and read high as it is
  and as `PriorityAction`; on 152 lines.
- **239**: `contributions_in_option_order`'s closure is `number_of` and
  its doc says "number" where the name says contribution.
- **Standing**, each medium or better and right: `is_secret`,
  `XInCost`, `AnyAmountOf`, `referenced_object`, `RejectionReason` and
  its variants and fields, `TotalBound`, `AtMost`, `allows_pick`,
  `contributions_in_option_order`, and `DecisionOption`'s other variants.
  `total_kind` read low and right; it is the owner's word. `CostPart` and
  `Word` read low on what the word means and right on what the option is.
- **No field of the page is unread by code** (`name_sweep_field_readers.py`).

### `decision/`'s whole read, page 5: the owner's first round, 2026-12-13

The owner's marks on the page, each answered. Read blind in six runs,
none using a tool, no run with two candidates for one name; 222, 223 and
244 keep their readings from the page's own read above.

**Renamed, one commit, each the owner's name:**

| Number | Old | New | Read |
|---|---|---|---|
| 217 | `is_secret` | `is_secret_choice` | medium alone, low once beside `choosing_for_seat`; `is_secret` on the same lines read medium and could not tell "the question, the answer or both" |
| 222 | `ChosenPlayerWill` | `ChosenPlayerRole` | medium |
| 223 | `ControlIt`, `PutCountersOnIt` | `ControlsEnteringObject`, `MayPutCountersOnEnteringObject` | high, medium |
| 230 | `OrderLeavesACostUnpaid` | `PaymentOrderLeavesACostUnpaid` | medium |
| 231 | `TotalOutsideTheBound` | `TotalOutsideItsBound` | medium |
| 244 | `DecisionOption::Action` | `DecisionOption::PriorityAction` | high |

`is_secret_choice` is one role under one word: the question's field, the
card-side `Primitive::ChooseValue`'s field that sets it, and every
parameter between them, so no site writes `is_secret_choice: is_secret`.

**Open, each waiting on the owner's pick:**

- **218 `choosing_for`.** The owner's two: `choosing_for_player` read
  medium and right ("the player on whose behalf the choice is being
  made"), the first plain name above low; `choosing_for_seat` read low
  ("seat is not defined here").
- **219 `AmountOf`: the owner asked whether it can go.** It can: its two
  cases are two arms of `Cost` with the same payloads, `XInCost(ManaCost)`
  beside `Cost::Mana(ManaCost)` and `AnyAmountOf(ManaSymbol)` beside
  `Cost::AnyAmountOfMana(ManaSymbol)`. The question would hold the cost
  whose amount is chosen, `variable_cost: Cost` (CR 601.2b's word; read
  medium and right), and "pay {1}{W} any number of times" would be a
  third arm of `Cost` with its first card. `costs`, the whole list the
  yes or no before it carried, read low. Not built.
- **239 `contributions_in_option_order`.** `contribution_of_each_option`
  read medium and right; `option_contributions_to_total`,
  `contributions_by_option_index` and a one-option `contribution_of_option`
  each read low. Four candidates so far.
- **242 `LastKnown`.** `LastKnownInformation` read high, `ObjectLki` and
  `Lki` medium, all three right.
- **245 to 250, the attack and the block options.** Three pairs each read
  high: `AttackWith` and `BlockWith`, `CreatureAttacks` and
  `CreatureBlocks`, `AttackDeclaration` and `BlockDeclaration`. Their
  fields `attacked_player_or_permanent` and `blocked_attacker` read high
  in all three. The owner's `AttackProposal` and `BlockProposal` read
  medium ("declares the attack or only suggests it"), and `victim` low:
  a reader takes it for what damage or removal is aimed at.
- **251 `NormalCost`: the owner asked why it is an option.** It is the
  "none of these" of a pick of exactly one. Dropped, the question takes
  at most one alternative cost and no pick is the mana cost, as
  `ChooseAdditionalCosts` takes any number; CR 601.2b has the player
  announce an alternative cost and never the mana cost. It changes what
  a provider answers, so a random game draws differently there. Not
  built.
- **253 `CostPart`.** `CostToOrder`, `CostPayment` and `PartOfTotalCost`
  each read medium and right.
- **254, 255: singular and plural.** `Modes` is the one plural variant:
  one option is a whole set of modes. `SetOfModes` and `ModeSet` each
  read medium.
- **225 `as_str`**, answered and left: Rust has no built-in name for a
  variant with fields, and `to_string` is `Display`'s.

### `decision/`'s whole read, page 5: the owner's second round, 2026-12-13

Six more blind runs, none using a tool.

**Renamed, one commit, each the owner's pick:**

| Number | Old | New | Read |
|---|---|---|---|
| 218 | `choosing_for` | `choosing_for_player` | medium |
| 242 | `DecisionOption::LastKnown` | `DecisionOption::ObjectLKI` | medium |
| 245, 247 | `Attack { attacker, target }` | `SingleAttackDeclaration { attacker, attacked_player_or_permanent }` | high |
| 248 to 250 | `Block { blocker, attacker }` | `SingleBlockDeclaration { blocker, blocked_attacker }` | high |
| 255 | `DecisionOption::Modes` | `DecisionOption::ModeSet` | medium |

- **`Single` went in.** The owner picked `AttackDeclaration` and asked
  whether to prefix it. The rules call the whole act "the declaration of
  attackers" (CR 508.1, 509.1), so the bare name reads as all of it.
- **`ObjectLKI` is the tree's first upper-case `LKI` in a name.** The
  owner's rule is the abbreviation in capitals; `LkiStore`, `LkiCapture`,
  `LkiCaptures`, `LkiKeeper`, `LkiBody`, `WithLki` and `WithoutLki` are
  other units' and wait for the owner's word.
- **`choosing_for_player` is also on `AnsweringHow::AtRandom`**, where it
  is an `Option`. That type is the engine's unit's, and an optional's
  name is its question there.

**Reshaped, its own commit: 219.** `AmountOf` is deleted and the amount
question holds `variable_cost: Cost`. `words::display` and `words::why`
each gained one arm for a cost with no sentence of its own.

**Open, each waiting on the owner:**

- **239, every name refused, so the shape.** The owner: none says what
  `&options` is or why it goes with `object_contributions_to_total`.
  Proposed: the free function goes, and the question answers for one of
  its own options, `question.contribution_to_total_if_any(option)`
  (medium and right, as `contribution_to_total` was). The dev GUI's own
  copy of the lookup becomes the same call, and the asker builds its
  options and their numbers from the one list in one pass. Not built.
- **251 `NormalCost`.** The owner's two, `PrintedManaCost` and
  `BaseManaCost`, then `SpellsManaCost`, `OwnManaCost` and a bare
  `ManaCost` each read medium and right, which is five. "Printed" is
  loose for a spell with nothing printed on it: a copy that is cast for
  its mana cost (God-Eternal Kefnet). "Base" read as "before cost
  changes", which is as true of the alternative beside it. The bare one
  is the rules' own pair (CR 118.9, 601.2f) and shares its spelling with
  the type `ManaCost`, which it does not hold.
- **253 `CostPart`.** The owner asked about `CostKind`: it read low, a
  category where the option is one cost and what pays it, and one total
  can hold two costs of one kind. `SingleCost` read low too.
  `CostToOrder`, `CostPayment` and `PartOfTotalCost` stand at medium.

**Asked and answered:** a blocker that can block more than one attacker
(Hundred-Handed One) is one `SingleBlockDeclaration` for each attacker it
blocks, all with the same blocker. The question already takes any number
of options; a second block by one creature is refused after the answer
and asked again (`test_declare_blockers_retries_on_invalid_proposal`),
and the check passes it under a limit of two
(`test_block_same_creature_twice_allowed_with_limit`). No effect raises
a creature's limit until `combat-restrictions`: every caller passes
`BlockConstraints::none()`.

### `decision/`'s whole read, page 5: the owner's third round, 2026-12-13

One more blind run, no tool used. The page is settled and its names are
in the read list, `name-sweep-read-decision.txt`.

**239, built as its own commit.** The owner agreed to the shape.
`contributions_in_option_order` is gone, and
`Question::contribution_to_total_if_any(option)` answers for one option.
The random provider maps its options through it, the dev GUI's
hand-written lookup calls it, and the ask function takes each option and
its number from the one list in one pass.

**Renamed, one commit, each the owner's name:**

| Number | Old | New | Read |
|---|---|---|---|
| 251 | `DecisionOption::NormalCost` | `DecisionOption::PrintedManaCost` | medium |
| 253 | `CostPart`, `DecisionOption::CostPart` | `CostComponent`, `DecisionOption::CostComponent` | medium |
| 253 | `ask_order_cost_payments`'s parameter `parts` | `cost_components` | medium |

- **`CostComponent` is the owner's own**, given after refusing the
  session's candidates: "feels a little better just because `Part` reads
  so loose".
- **The word went with it inside the unit**: the parameter, and the doc
  sentences that said "part" for one cost of a total cost. "The generic
  part" of a mana cost stays.

**242, the choice saved for other units.** The owner kept the sweep to
the unit in hand, and asked for "some way to save this choice so that
when we reach those we don't have to rediscover this--or worse, decide on
a different solution". `plans/name_sweep_classes.py` gained `RULED_WORDS`
and a class that lists every identifier of a unit holding one, and the
list of what the session asks of every name gained the question (**The
method, each PR**, above). `Lki` and `part` are in it.

### `decision/`'s whole read, page 6, read by the session 2026-12-13

Names 265 to 305, the unit's last 41: the cost component's struct, the
trigger and replacement options' types, and the functions that build and
find options. Read with the list of questions above, then blind, five
runs, none using a tool. **Nothing is renamed**; each row is the owner's.

**Two fixes before the owner's read, each its own commit:**

- **305's page showed another type's method.** `ctx.effect_source()` is
  `ResolutionContext`'s. `name_sweep_sample.py` now puts a call whose
  receiver is declared as the name's own type first, where the tree
  declares the method name twice.
- **305's doc left an arm out**: a game rule's object, which is the
  object the rule would move and no source. The sentence now lists all
  four replacement arms.

**For the owner, with a candidate read blind:**

| Number | Name | What the questions found | Candidate | Read, now and candidate |
|---|---|---|---|---|
| 267 | `CostComponent::paid_with` | a past participle for objects chosen before anything is paid | `objects_to_pay_with` | medium, medium |
| 294 | `ReplacementEffectFrom::GameRule::object` | `object` on its two sibling arms is the permanent the effect comes from, and here it is what the rule would move | `affected_object` | medium, medium |
| 296 | `DecisionOption::as_logged` | Rust's `as_` is a borrowed view at no cost, and this builds a `String` with the game in hand, which Rust spells `to_`; "logged" read as the log's text or a log entry | `logged_text`, beside `index_of_logged_text` | medium, medium |
| 299 | `GameState::granted_by` | a getter named as the field it fills: `granted_by: game.granted_by(ability)` | `object_that_granted` | medium, medium |
| 300 | `ui_label_in_list` | holds `label`, which the owner did not know the meaning of on the first draw; the type it returns has been `AbilityNumberAndText` since | `number_and_text_among` | medium, medium |
| 302 | `index_of_option` | one of two twins, bare beside `index_of_logged_text` | `index_of_option_named_by_script` | medium, medium |
| 303 | `named_by_script` | no noun says what comes back | `indices_of_options_named_by_script` | **low**, medium |
| 304 | `DecisionOption::modes` | builds a `DecisionOption::ModeSet` since page 5 | `mode_set` | medium, medium |

**Flagged with no better name found:**

- **274, 291 `number_and_text`**: low at 274's use, where nothing names
  its type, and high at 291's, where `AbilityNumberAndText` is in view.
  `ability_number_and_text` read low on 274's line too.
- **298 `GameState::replacement_option`**: flagged on page 1 for
  `ReplacementOption`'s word, a type since renamed. It read medium and
  right, and `replacement_effect_from`, its type's name as 297's is,
  read low.
- **305 `DecisionOption::effect_source`**: medium and right. For a game
  rule the object is no source, and the word is also
  `ResolutionContext::effect_source()`'s, for another object (page 4's
  finding). `trigger_or_replacement_of` read low.
- **282, 299, 305 return an `Option`** under a name that does not say
  so. `Question::referenced_object` on page 5 is the same and went
  unmarked, so no name is proposed.

**Read and left:** 265 and 266 are the struct behind 253's option, under
the owner's name; the use the page shows them at still says `part`,
which is the engine's unit's. 277 `AbilityNumberAndText` has `Option`'s
shape on purpose: its two named cases replaced a `None` in the owner's
sixth answers on the unit's words. 273 and 288, `ability`, hold an
ability's definition and not the instance, which each use shows by
`.definition()`.

**A finding, read in the code and not run.** `index_of_logged_text`'s
doc says two options whose words are the same are one choice twice. Two
triggers of one source, both abilities it no longer has and both granted
by one object, write the same words and are two choices; a replay would
take them in the order listed, whatever order the log holds. No board
was built for it. It is the replay's, in `state/`'s unit.

### `decision/`'s whole read, page 6: the owner's first round, 2026-12-13

Four more blind runs, none using a tool.

**Renamed, one commit, each the owner's name:**

| Number | Old | New | Read |
|---|---|---|---|
| 268 | `TriggerToOrder::source` | `trigger_source` | medium |
| 293 | `ReplacementEffectFrom::Counters::counter` | `counter_type` | high |
| 293 | `EntersWith::Counters::counter` | `counter_type` | high |
| 294 | `ReplacementEffectFrom::GameRule::object` | `affected_object` | medium |

- **293 reached a second field.** The owner's reason, "we're repeating
  ourselves with the plain `counter`", is as true of
  `EntersWith::Counters`, read on an earlier page, so it took the word.

**Moved, a commit each, no name changed:**

- **302 and 303**, `index_of_option` and `named_by_script`, to
  `decision/provider.rs` above the scripted provider's own use of them
  (the owner: "better coupled with the scripted dp stuff").
- **301**, `index_of_logged_text`, to `state/decision_log/replay.rs`
  with its test, private there. The owner read it and 300 as "pure UI
  functions". It is the replay's lookup, and the replay is its one
  caller. The session moved it by the same reasoning as the two above;
  the owner did not ask for it.

**270, the word saved for other units.** The owner: "CR uses 'trigger
event' for this, we should mirror". The CR writes "trigger event" 22
times and "triggering event" never; "triggering" is in it only as a
verb. `RULED_WORDS` gained the word, which 40 identifiers of the units
to come hold (`TriggeringEventObjects`, `triggering_events`). The one in
`decision/` is `trigger.binding.triggering_events`, a read of
`types/triggers.rs`'s field, which that unit renames.

**Put to the owner, unanswered. Nothing here is built.**

- **The trigger option's shape**, on 271 ("this thing is MESSY"), 270,
  277 to 279 and 288 together, since they are one type's fields. What
  the code shows: a delayed triggered ability has no definition an
  option may hold, because the engine's id for one is its registry's
  counter, so the definition cannot sit at the top level without being
  an `Option` that is `None` for exactly one kind. The mess is `ability`
  holding an enum whose first arm has a field `ability`. Proposed:
  `TriggerKind { AbilityOfSource { ability_definition, granted_by, .. },
  DelayedAbility { objects_referred_to } }` under a field
  `trigger_kind`, and `objects_of_trigger_events` for `triggered_by`.
- **277 to 279, the third name for the usual case that did not read**
  (`None`, `ObjectHasIt`, `ObjectHasAbility`). The value is a place in a
  list and a text, or neither. Two shapes read medium and right:
  `AbilityOnObjectNow::{AtIndex { ability_index, rules_text },
  NoLongerOnObject}`, which keeps change 28.1's two named cases, and an
  `Option<AbilityIndexAndText>` under
  `index_and_text_if_source_has_ability`. Either holds an index counted
  from 0, as `effect_index` beside it is, with the log adding 1 where it
  writes "ability 2", so the log's words stay.
- **Why it is in `decision/`** (the owner: "feels like pure UI"). The
  place is the log's and a scenario's word for the ability, which a
  replay matches on, and only the text is drawn. Both ride on the option
  because an entering object has its abilities only on the board the
  engine checked (CR 614.12). 300 and `ability_ui_label` are the
  functions that fill the field, and "UI label" in their names is the
  miss: with the type reshaped they are `index_and_text_among` and
  `index_and_text_of_effective_ability`, both medium.
- **288, `_def` or `_definition`.** The session's answer:
  `ability_definition`, the word of the method that makes the value
  (`ability.definition()`), where `_def` is the tree's suffix for types
  that hold a whole definition and this holds an id. Read medium, as did
  `ability_definition_id`. 273 is the same field.
- **285 and 286.** The owner asked for `ability_source` and
  `affected_stack_object`, "to make clear which is which". What they
  hold: `source` is the permanent an ability came from, or the spell
  itself, so `ability_source` is wrong for a spell's effect; and
  `stack_object` is the spell or ability whose resolution made the
  effect, which the effect does not affect. Read blind:
  `spell_or_ability_source` and `created_by_stack_object` medium and
  right, the reader unsure how the two differ; `effect_source` medium
  and `created_by_spell_or_ability` low, read as a flag.

**Read low and not offered:** `trigger_event_objects` (mistaken for the
objects a delayed ability refers to), `index_and_text_while_on_source`.

**Passed over by the owner, so they stay:** the session's candidates for
267, 296, 299 and 304.

### `decision/`'s whole read, page 6: the owner's second round, 2026-12-15

Two more blind runs, none using a tool.

**Renamed, one commit:**

| Number | Old | New | Read |
|---|---|---|---|
| 286 | `ReplacementEffectFrom::Resolution::stack_object` | `created_by_stack_object` | high |
| 271 | `AbilityThatTriggered` | `TriggerKind` | medium |
| 269 | `TriggerToOrder::ability` | `trigger_kind` | medium |
| 273, 288 | `ability`, on both arms that hold a definition | `ability_definition` | medium |

- **285 stays `source`** (the owner: "that clarifies enough I think we
  can leave `source` unchanged"). It read low beside its twin, so the doc
  now says what the pair holds, the spell twice when a spell made it.
- **271 took only the owner's name.** `AbilityOfSource` and
  `DelayedAbility` are withdrawn: `PrintedOrGranted` and `Delayed` are the
  owner's from an earlier round and read as well under `TriggerKind`.
- **288's argument was refused.** The session had argued against `_def`
  from the tree's `…Def` types. The owner: "how something currently exists
  in an unswept module should have zero bearing on how we name things. The
  fact that there are both `Definition` and `Def` types is itself a
  problem." No type ends in `Definition`; the full word is the method
  `AbilityId::definition` and this field. The two spellings are in
  `RULED_WORDS`. What is left of the argument is the word itself: the
  field holds the ability as written, spelled out.

**Two names wait for the owner's pick, and nothing else of the page:**

- **270, `triggered_by`.** The owner: "Why is it
  `objects_of_trigger_events` with both plural? Isn't this information
  about one trigger?" It is, and a trigger has one trigger event (CR
  603.2c). The plural was the engine's: for "whenever one or more", it
  keeps a record for each creature. The objects stay plural, since one
  event can hold several. Candidate `objects_in_trigger_event`, medium.
- **277 to 279 and 300.** The owner asked why `AbilityOnObjectNow` needs
  `_now`. It does not: the whole option is as of when it is asked.
  Candidate `AbilityOnObject::{AtIndex { ability_index, rules_text },
  NoLongerOnObject}`, both medium; `Gone` for the second is medium too,
  its reader unsure whether the ability or the object went. The index
  counts from 0 and the log adds 1. The functions that fill it are
  `index_and_text_among` and `index_and_text_of_effective_ability`.

### `decision/`'s whole read, page 6: the owner's third round, 2026-12-15

**Page 6 is read, and with it every name of the unit that
`name_sweep_sample.py` lists.** The owner took
both candidates: `objects_in_trigger_event`, and `AbilityOnObject` with
the names listed under it. One more blind run, no tool used: the field
`ability_on_object` and the method `rules_text` read medium and right.
`index_and_text_of_effective_ability`, medium in the round before, came
back right and marked a guess, its reader not knowing "effective". It
stays as the owner took it.

**The owner's question:** "why is the engine writing *any* text for a
GUI? Shouldn't that be stuff DPs and the devGUI handle? Same deal with
`AbilityNumberAndText` and the rest of these UI functions". What was
found:

- **The rules write none.** Run, at `2f2b818b`: 200 four-player games of
  the stress pool with no window and no trace called none of
  `words::display`'s `question`, `option_label`, `ability_words` and
  `format_event`, nor `DecisionOption::as_logged`. One game with
  `--trace`, the control, called `format_event` 3,525 times.
- **`words/` is a client's formatter that sits in the engine crate.**
  Whether it should is `backlog.md` "2.38"'s open question 6, the
  owner's, set for Phase 10's design.
- **`AbilityOnObject` is not text for a GUI, though its name and doc
  said so.** The rules text in it is the card's, and a client can't
  always look it up. Run: each replacement ability of an entering object
  was looked up again on the live board, over the whole test suite. A
  Clone entering as a copy of Thunder-Thrash Elder has "Devour 3" where
  the engine checked, and no such ability on the live board; the same
  for Spark Double's copied loyalty and for a granted devour. The doc
  now says that.
- **`as_logged` is the one thing left in `decision/` that writes
  sentences**, with `modes_as_logged` and `AbilityOnObject`'s `Display`:
  the decision log's words, which the replay matches on. Put to the
  owner, who said yes: they and their test are in
  `state/decision_log/text.rs`, no name changed.

### `decision/`, read for where each thing sits, 2026-12-16

The first step of **The method, each PR**, tried here last. The readers were
given the tree before page 6's moves, so part of what they found had moved.

- **Moved, a commit each, no name changed**, both readers naming each:
  - the scripted provider's seven tests, from `question.rs` to
    `provider.rs`: they stayed behind when the lookup they test moved;
  - `answer_pick_number` and the helper it alone calls, from
    `ask/casting.rs` to `ask/answer_checking.rs`, beside the two siblings
    `ask/mod.rs` names it with;
  - `ask_choose_without_targeting` and `ask_choose_objects_with_a_total`,
    from `ask/casting.rs` to `ask/resolution.rs`: neither is asked as a
    spell is cast;
  - `PriorityAction`, from `provider.rs` to `question.rs`, where the
    contents of every other option are declared.
- **Waits**, both under **Raised in review**: `GameState::granted_by` and
  `most_each_mana_type_can_pay_to_generic`.
- **Stays.** `ask_yes_or_no` and `ask_order_of_objects`: the readers gave
  them two different homes, and `ask/mod.rs` names both.
  `DecisionOption::modes`: it is how a script names a choice of modes, and
  the scripted provider is this folder's. `trigger_to_order` and
  `replacement_option`: they build an option, which is the folder's job.

## Before `types/effects.rs`'s renames

Two things about names that one unit cannot settle alone, counted 2026-12-06
over the units to come.

- **The inventory lists no private type.** `name_sweep_coverage.py` reads
  public names and private functions. It skips a private struct or enum with
  its variants and fields, a public struct's private fields, and private
  constants, statics, aliases and traits: about 960 names in the units to
  come, 159 of them the members of the engine's 34 private types. The two
  swept units hold almost none (3 private types, 31 private fields), so the
  gap did not show. The inventory lists them before the unit's names are
  read, and its counts replace these.
  **Landed in unit 2's first PR, #350.** `name_sweep_coverage.py` lists
  them as "other private names" beside each unit's public names and private
  functions, and the closing sample and `name_sweep_classes.py` draw from
  every name it lists. Counted at the PR's close: 918 in the units to come,
  none of them in `types/effects.rs`. (The pre-review found the inventory
  listing a constant twice when its value is a braced literal, 18 of them and
  15 since before this PR, and `const _` as a name three times; both are
  fixed, and `types/effects.rs` holds 555 public names, where 558 was
  printed.) The two swept units hold 5 (`decision/`, the
  private fields of two providers) and 37 (the authoring words and test
  helpers) that no draw read; whether they are read as a catch-up is the
  owner's.
  **A second gap, found moving `CounterType`:** the inventory did not read
  an enum declared through `counted_enum!`, so neither the enum nor a
  variant of it could be drawn. Five sit in the units to come, 107 names:
  `CounterType`, `EventKind` and `TurnFact` in the rest of `types/`,
  `RowKind` in game state, `GameActionKind` in the engine. It reads through
  the macro now. The swept units declare none.
- **Names read as a set** (`python plans/name_sweep_sets.py`).
  The blind read takes one name at a time, and two kinds of name are only
  wrong beside another:
  - *An enum that mirrors another in a different unit.* The census lists the
    pairs of enums that share three or more variant names: `GameAction` and
    `GameActionKind`, `GameEvent` and `EventKind`, `Primitive` and
    `EventPattern`, and `ChoiceKind`, `ValueChoice` and `ChosenValue` beside
    the swept `DecisionOption`. A sweep of one unit a PR has no rule for a
    variant whose mirror is swept later, or was already. The pairs go to the
    owner as one table before the first rename in `types/`, with the rule
    for each: renamed together, or the reason they differ.
  - *One role under several words, and one word holding several roles.* The
    owner's rule (2026-12-08): **one role, one word, and never one word per
    type.** A `Zone` is a `from`, a `to` or a `zone`: three roles, three
    words, and that is right. What is wrong is one role under two words:
    `cast_from` and `went_to` beside `from` and `to`, an `ObjectId` that is
    `source` in one function and `source_id` in the next, and `kind` and
    `source` each holding many types (`source` beside `paying_for` was the
    pilot's case). The instrument is the code map's Words tab
    (`python plans/code_map.py`), which reads the locals, parameters and
    fields two ways: a type's by the word that names each and by folder,
    with the words of that type that share a part, and a word's by the type
    each holds. It has one gap: the compiler reads a type alias as what it
    stands for, so `player` beside `player_id` is read from parameters,
    fields and annotated locals, where the source writes `PlayerId`. The
    owner settles each role's word once, before eight units each choose, and
    `ObjectId`'s words ending `_id` are the first row to bring.
    **Where a settled word is recorded is decided with the first one.** The
    settled-words row of **What holds each fix afterward** names
    `plans/glossary.md`, and the owner doubts that file as it stands
    (2026-12-07).

### `types/effects.rs`'s split, drawn 2026-12-17 and held

Held by the owner's ruling of 2026-12-18 (**Order**, the files over 1,500
lines): the unit's renames come first. This is what the drawing found, for
the word page and for whoever draws the split again. **It is not a layout
to apply**: the files follow the names the unit ends with.

- **The placement read's verdicts**, two fresh readers on the sheet and each
  checked in the code. *Moved*, in unit 2's first PR: `KeptChoice` to
  `state/kept_choices.rs`, its only user, and `CounterType` to
  `types/counters.rs`, re-exported from `types/effects.rs` for the 114 files
  that name it there. *Deleted*: `ZoneFilter`, which nothing named.
  *Waits*, each under **Raised in review**. *Stays*: the rest, and each
  enum's own classifications (`moves_into`, `reads_entry_state`,
  `names_a_casting_choice`, `adds`, `holds_a_resolutions_word`) because
  each is an exhaustive match that belongs beside its enum.
- **The drawing.** `effect`, `primitive` with the six words one verb alone
  takes, `recipients`, `selection`, `amounts`, `objects`, `players`,
  `affected_set`, `conditions`, `duration`, `choose_steps`, `modes`,
  `tokens`, `characteristic_changes` and `copies`, the largest 692 lines.
  Built in a throwaway copy: both crates compiled on every target with no
  warning, and all but the `use`, `mod` and file-doc lines read as moved.
  One path needed rewriting, `super::mana::ManaCost` in `Primitive`, and 20
  doc links stopped resolving beside the 308 that already do not.
- **A blind read of the fifteen file names** read `recipients`,
  `affected_set` and `selection` low, and said those three with `objects`
  and `players` all sound like "which things the effect hits". Each is its
  type's own word (`EffectRecipient`, `AffectedSet`, `SelectionFilter`), so
  the finding is about five families of type and goes to the word page.
- **"Step" is a doc word, and one private function's.** 76 lines of doc
  comment say "choose step" for one `Primitive::ChooseValue`, and ten
  messages do. No type carries the word. One function does: the private
  `choose_step` in `cards/authoring/instructions.rs`, called 14 times
  there, in a unit already swept. The word page reads it with the comments,
  and a new word for "step" renames it, which is a miss found after a unit
  passed and reopens nothing (**When a unit is done**). The owner on the
  file `choose_steps`: "what are 'steps'?". The
  owner's word for that file was `resolution_choices`, a choice made as an
  object resolves (CR 608.2d) beside the modes and targets chosen at cast.
  By that name `Choice`, `ChoiceScope`, `ChoiceSide`, `Pick` and `PickCount`
  belong with it: they are an edict's pick, made at resolution too, and the
  drawing had them with `EffectRecipient`. A card says "a player chooses
  objects as this resolves" two ways, `Choice` and `ValueChoice::Objects`,
  which the word page reads side by side.
- **The unit's count of PRs.** With the split last, the unit is this PR, its
  renames and the split, which is a fourth PR if the renames take two. The
  count in **Order** is the owner's to change.

### The two tables, counted 2026-12-17 for the owner's page

Written in unit 2's first PR, #350, before `types/effects.rs`'s first rename.
Counted that day. Each row's last column is the session's proposal. **The
owner first met them on the word page**, as its last group's two changes,
and answered there on 2026-12-23: the first table's rule is settled with a
second half, and the second is open (**`types/effects.rs`'s words, the
owner's first answers**, below).

**1. Enums that mirror each other.** `name_sweep_sets.py --mirrors` lists 71
pairs that share three variant names or more, 55 of them across two units
(68 and 51 at the PR's close, with `ZoneFilter` deleted and `CounterType` in
unit 3).
They fall into 19 families, and one rule is proposed for all of them: **a
name two enums share for one thing is settled once, on the word page of the
first unit to reach either enum, and renamed in both in that commit. The
later unit takes it as read.** A family follows that rule unless its row
gives the reason its enums differ. The number after an enum is its unit in
**Order**'s list, and `decision/` is the pilot.

| Family | Pairs | The enums | Proposed |
|---|---|---|---|
| A proposed action and its kinds | 6 | `GameAction`, `GameActionKind` (7), `EventPattern`, `GameActionTemplate` (3) | Together. Their docs say it already: "one variant per variant there", "one arm per variant". Unit 3 reaches them first, so its word page reads `GameAction`'s 27 names |
| A card's verb and the action it proposes | 4 | `Primitive` (2) beside the four above | Together where one verb proposes one action, 14 names, so unit 2's page settles those for units 3 and 7. Three are one thing under two words and go on that page: `CreateToken` and `CreateTokens`, `LoseGame` and `PlayerLoses`, `WinGame` and `PlayerWins`. They differ where several verbs are one action: `Exile`, `Mill`, `Sacrifice`, `Discard` and the returns are each a `ZoneChange` |
| `KeywordAction` | 5 | `KeywordAction` (3) beside `Primitive`, the action enums and the editor's `EditorInput` | No rule: nothing outside its own file names it, so unit 3 deletes it |
| A record and its kinds | 9 | `GameEvent`, `GameRule` (4), `EventKind`, `TriggerEvent` (3), `RowFact`, `RowKind` (5), `HistoryUpdate` (7) | `GameEvent` and `EventKind` together, 31 names, as `EventKind`'s doc says; one is two words today, `PermanentEnteredBattlefield` and `EnteredBattlefield`. `TriggerEvent` differs on purpose: a trigger's condition is in the card's present tense (`BecomesTapped`), a record in the past (`Tapped`). Five of its arms are not in its own tense (`ZoneChange`, `ManaAdded`, `DamageDealt`, `CountersPutOn`, `CountersRemovedFrom`), for unit 3's page. The rest together |
| A choose step | 6 | `ChoiceKind`, `ValueChoice`, `ChosenValue` (2), `DecisionOption` (the pilot, swept) | The three together: `ValueChoice::kind` maps them arm for arm. `DecisionOption` shares seven (`Color`, `CreatureType`, `CardType`, `Number`, `Player`, `Word`, `Pile`) and is swept, so unit 2 keeps those seven. Changing one reopens the pilot, which is the owner's |
| An answer | 15 | `ScriptedAnswer` (the pilot, swept), `UnaskedAnswer` (4), `LoggedAnswer`, `Chosen` (5), the dev GUI's `Answer` and `Selection` (9) | Together: `Picks`, `Number`, `Allocation`, `Order`, as the pilot settled them. Whether six enums of one shape are one type is consolidation's question, not a name's |
| A keyword counter | 1 | `CounterType` (3, moved there in unit 2's first PR), `KeywordFlag` (3) | Together, 12 names: CR 122.1b names the counter for its keyword, and `CounterType::keyword_granted` maps them |
| A layer modification | 1 | `Primitive` (2), `EffectModification` (6) | Together, 8 names (`GrantAbility`, `SetPowerToughness`): the verb writes the modification of its name |
| An act that is also a cost | 1 | `Primitive` (2), `Cost` (3) | Together: `AddCounters`, `Discard`, `RemoveCounters`, `Sacrifice` |
| A zone | 6 | `Zone` (3), `LineKind` (8), the editor's `Zone` (9), `ZoneFilter` (2) | Together, CR 400.1's names. Nothing named `ZoneFilter`, and unit 2's first PR deleted it, which leaves 68 pairs |
| A color | 1 | `Color`, `ManaType` (3) | Together, CR 105.1's five |
| A span and a comparison | 2 | `Condition` (2) and `HistorySpan` (3); `ValueIs` (2) and `CountIs` (3) | A shape, not a name, for unit 2's page: `Condition` has four arms (`ThisTurn`, `LastTurn`, `SinceYourLastTurn`, `ThisGame`) for what `HistorySpan` holds as one value, and `ValueIs` and `CountIs` are one comparison, over an amount and over a number |
| A reference | 1 | `EffectRecipient` (2), `TriggerSubject` (3) | Together: `ThisObject`, `Host`, `Referred` |
| A combinator | 1 | `ObjectFilter`, `Condition` (2) | `All` and `Not` together. `ThisTurn` is one word in two roles, an object's fact in one and a count in the other, for unit 2's page |
| A layer walk's records | 3 | `OwnApplication`, `AppliedBy`, `PassMembership`, the layers' `Outcome`, `Resolved` (6), `WalkKind` (7) | Together. Unit 6 reaches them first |
| A step and its turn-based action | 1 | `TurnBasedAction` (4), `StepType` (5) | Together, five names: each is the turn-based action of the step it is named for (CR 703.4) |
| A refusal | 1 | `CannotCast`, `CannotActivate` (4) | Together, one file |
| A scenario's words and the editor's | 4 | `CardWord`, `PlayerWord` (8), `Flag`, `BoardNumber`, `Reference`, `EditorInput` (9) | Together: the editor writes the scenario's words |
| The rest | 3 | The dev GUI's `Reply` and `Input` (9); its `Outcome` and the decision log's (5); `PlayerWord` (8) and `RowKind` (5) | The first two together. The third shares `Cast`, `LeftTheGame` and `Life` by chance: no rule |

**2. One role under several words.** From the code map's Words tab: every
field, parameter and local outside test code, in `mtgsim/src` and
`devgui/src`, that holds one value of the type. Locals are counted here, so
these are larger than 2026-12-11's (**The `_id` suffix**, under **Raised in
review**). `PlayerId` is an alias, so only its annotated locals are read.

*The first row: an id whose name ends `_id`.*

| Type | Names | The bare `id` | A role, no suffix | A role ending `_id` |
|---|---|---|---|---|
| `ObjectId` | 1,528 | 593 | 842: `source` 255, `object` 148, `paying_for` 36, `attacker` 34, `host` 26, `blocker` 23 | 93, under 14 words |
| `PlayerId` | 602 | 5 | 546: `player` 276, `controller` 102, `you` 28, `chooser` 24, `owner` 22 | 51, all `player_id` |

The 14 are `object_id` 21, `source_id` 20, `attacker_id` 15, `card_id` 13,
`blocker_id` 5, `exclude_id` 4, `creature_id` 4, `permanent_id` 3, `perm_id`
2, `ability_obj_id` 2, and `host_id`, `spell_or_ability_id`, `attachment_id`
and `spell_id` once each. Eleven of the 14 are also written without the
suffix, which is the case the owner's rule calls wrong: `source` 255 beside
`source_id` 20. Of the 144 suffixed names, 11 are fields. Most of the rest
are the parameters of `oracle/`'s and `engine/`'s older signatures:
`can_cast(game, player_id, card_id)`.

What the suffix would tell apart is the owner's worry on `attacker_id`, that
the bare word could be the whole object. A whole `GameObject` is held 104
times: 73 as `obj` or `o`, 21 as `object`, and once each under ten words,
`attacker`, `host`, `spell` and `source` among them. So one word holds both
today, `object`: 148 ids, 120 `ObjectRef`s and 21 whole objects.

| Rule | Names that change | What a reader is told |
|---|---|---|
| No id says `_id` | 144, 11 of them fields | An id by its type; nothing in the name |
| Every id says `_id` | 1,388 in `mtgsim/src` and `devgui/src`, and the tests' beside them (460 without the suffix on 2026-12-11) | Always, in the name. `source` becomes `source_id` 255 times |
| No id says `_id`, and a whole object says it is one (the session's pick) | The 144, and the 31 whole objects not held as `obj` or `o` | The rare case is the marked one. Its other half is the whole object's word: `obj` 59, `object` 21, `o` 14 today |

The second axis stands whichever is chosen: a suffix that says *which* id
(`_definition`, the owner's on page 6's number 288).

*The rows after it*, the unit's own first. Each is one role under two words
or more, or one word in several roles.

| Type or word | Held as | Proposed |
|---|---|---|
| `CounterType` | `kind` 51 (4 fields), `counter` 44 (9 fields), `counter_type` 29 (8 fields), `k` 10, `c` 4 | One word. `counter` to `counter_type` is raised in review already; `kind` is the third |
| `kind` | 132 names of 19 types: `CounterType` 51, `ChoiceKind` 32, then `TokenKind`, `GameActionKind`, `RowKind`, `EventKind` and `RecordKind` at 5 or 6 each | Right where the type's own name ends `Kind`, the owner's "never one word per type". `CounterType` is the one that does not |
| `AmountExpr` | `amount` 32 (4 fields), `expr` 10, `amount_expr` 10, `n` 5 | `amount` |
| `PlayerRef` | `player` 24 (9 fields), `p` 23, `who` 19, `by` 17 (6 fields), `whose` 15 (3 fields), `to` 9, `player_ref` 9 | `by`, `whose` and `to` are roles of their own. `player`, `who`, `p` and `player_ref` are one |
| `TokenDef` | `definition` 7, `def` 5 (1 field), `d` 4, `token` 3, `token_def` 1 | One word |
| `Condition` and `clause` | `condition` 46, `clause` 12; `clause` also holds an `EffectRecipient` 7 times (2 fields) | `condition` for the first; what `clause` means is the page's question |
| `among` | 41 names of 9 types: `ObjectFilter` 16, `SelectionFilter` 8, `Among` 5, `TargetCount` 3, `PlayerSet` 3 | Beside `filter` 147. Whether the two are two roles is the page's question |
| `Zone` | `from` 85, `zone` 63, `to` 44, and five strays: `to_zone` 4 (1 field), `cast_from` 2 (1 field), `went_to`, `source_zone`, `moved_from` | The three stand, as the owner ruled. The strays are later units' |
| `GameState` | `game` 664, `state` 22 (3 fields) | `game` |

### `types/effects.rs`'s walkthrough and words, 2026-12-18: with the owner

**The split waits for the unit's names** (the owner, 2026-12-18: "there
shouldn't be any auxiliary constraints on the renames, everything flows from
those names"). #350 is a draft and becomes the unit's rename PR. **Nothing is
renamed until the owner answers the page.**

- *The walkthrough* is the `//!` at the top of `types/effects.rs`.
- *The word page* is built from `plans/handoffs/name-sweep-words-effects.txt`
  (`python plans/name_sweep_words.py types/effects --groups` that file
  `--page mtgsim/target/name-sweep/words-effects.html`). Its first group is
  the unit's shape questions and its last is **The two tables** above, each
  table one numbered change, so either is answered as the names are.
- *Shape, on the page.* `EffectRecipient::Choose` is `codebase-state.md`'s
  item of that name, and the page asks whether it goes in this unit.
  `Condition`'s four arms for a span of history are asked as one arm that
  holds a `HistorySpan`. The field-readers census flags four payloads and
  all four stay.
- *Left for `types/`'s page, the next unit:* whether `ValueIs` and `CountIs`
  are one comparison. `CountIs` is declared there, and one type would let a
  count be compared with an amount, which is engine work and no rename.
- *The blind read ran before the page went out*, on the session's picks and
  on the names as they stand, one line each. Three picks moved on it:
  `ModeNumber` over `ModePlace`, `ThisObject` over `Source` for the object
  whose ability it is, and `EffectRecipient::Group` staying if `PlayerGroup`
  is renamed. Each pick on the page says what the reader made of it. It
  runs again on the names the owner picks.
- *The numbers are fixed from here.* A change a round adds goes at the end
  of its group.

### `types/effects.rs`'s words, the owner's first answers, 2026-12-23

The owner answered all 40 changes, by group and number, from the laptop
(the main PC is off until about 2027-01-02). The groups file holds each
answer in the owner's words (`said:`), each change's state and, for an open
one, its candidates and the session's pick. The page is rebuilt from it and
has 47 changes: 26 settled, 1 withdrawn, 20 open. **Nothing is renamed
yet.** The laptop has no Rust toolchain, no git identity and no `gh`
sign-in, each asked of the owner and not answered, so no rename can be
built there. A change is written here as its group and number, 7.2.1 being
group 7, change 2, part 1.

- **Settled as proposed**: 1.1 (`EffectRecipient::Choose` goes in this
  unit), 1.2 (`Condition::History`), 2.1 (`Effect::Instruction`), 2.3.1
  (`TakeExtraTurn`), 2.6, 3.1 (`NoneNamed`), 3.2 (the trigger-event names),
  3.3 (`ObjectOrPlayerFilter`), 4.3 (`ObjectAntecedent`), 5.2 (`ThisObject`
  in the eight names), 8.2 (one word for a field that holds a
  `CounterType`), 8.3, 8.4, 9.1, 9.2 (`ModeList`), 9.4, 10.1 (`Definition`
  in full, now in `RULED_WORDS`, as is 5.2), 10.2, 10.3, 11.1, 11.2.1
  (`CreateTokens`), 12.1.
- **Settled against the session's pick**: 3.4 (`TargetCount` stays), 3.5
  (`FilteredPermanents` and `FilteredObjectsIn` stay), 9.3 (`ModeIndex`
  stays: "what's wrong with `Index`?", which is only that it counts from 1).
- **Settled in part**: 7.2. The verb is `Primitive::Choose` (7.2.1). The
  type `ValueChoice` and the step's field `value` wait for 7.1 (7.2.2).
- **Withdrawn**: 11.2.2. `GameAction::PlayerLoses` and `PlayerWins` keep
  their names, and so do `Primitive::LoseGame` and `WinGame`. The owner:
  "`GameAction::LoseGame` reads like it's only about you". A verb is an
  order with its subject beside it and an action carries its subject, and
  four other enums share `PlayerLoses` or `PlayerWins`. The page's "three"
  was the count of mismatches among 17 pairs and did not say so.
- **Open, with candidates on the page**: 1.1.1 (a gate for an arm no card
  can be written with), 2.2 (`EffectPrimitive`, the owner's, or `Primitive`
  stays; `Verb` and `Action` withdrawn), 2.3.2 (`AddPhases`), 2.4
  (`Remember` and `Referred`), 2.5 (`target_instances`: the owner asked why
  not `mode_instances`), 3.6 (`EffectRecipient::Group`), 4.1 (`PlayerRef`'s
  arms), 4.2 (`TurnOrderStart`), 4.4 (one way to point), 5.1
  (`PlayerGroup`), 6.1 (`AmountExpr`; `Amount` withdrawn), 7.1 (the fold),
  7.2.2, 7.3 (`Choosers`: the owner said a and asked to see the exception),
  7.4 (`PickTotal`), 8.1 (`ends_with_its_source`), 8.2.1 (`CounterKind`,
  the owner's question), 10.3.1 (`EffectModification::RemoveKeywordFlag`
  with its verb), 11.3 (`CounterSpellOrAbility`: "I lean a"), 12.2 (`_id`).
- **The fold is not a pure merge** (7.1). The owner asked for the fold of
  `EffectRecipient::ChosenBy` into the choose step in this PR "if it's a
  pure fold/merge". Both ask `Question::ChooseWithoutTargeting`, and they
  differ in four places. An edict's candidates drop what a "can't" forbids
  the verb (`choose_as_it_applies`, CR 701.21a); a choose step offers what
  its filter matches. `PickCount::All` asks nobody. `Primitive::Sacrifice`
  checks that the effect's controller controls a named permanent and skips
  the check for a `ChosenBy` pick. A choose step keeps its answer and an
  edict keeps nothing. The fold would delete `ChosenBy`, `Choice`,
  `ChoiceScope`, `ChoiceSide`, `Pick` and `PickCount`. The page asks: the
  fold in this unit after a short design (the pick), a phase of its own, or
  two mechanisms for good.
- **How the dead arm came about, and the count behind the gate** (1.1 and
  1.1.1). `98cb9e2d` (2026-11-15) took the last card off
  `EffectRecipient::Choose` and left the arm because the resolver builds it
  to word five error messages; it went into `codebase-state.md` as a debt.
  `rustc` cannot warn on a public enum's arm, and this one is constructed.
  A text census (an upper bound: it takes a unit test inside an engine file
  for the engine) finds at most 15 of the file's 295 arms that no card,
  fixture, authoring word or integration test names and that are no answer
  the engine builds: `EffectRecipient::Choose`, `ExtraPhasesAfter::ThisPhase`,
  `Duration::WhileEnchanted` and `WhileEquipped`, `Primitive::Fight`,
  `Surveil`, `PutOnTopOfLibrary` and `PutOnBottomOfLibrary`,
  `AmountExpr::TargetPower` and `TargetToughness`, `ObjectFilter::ThisCombat`
  and `OneOf`, `Effect::ForEach`, `Repeat` and `TriggerMultiplier`. None but
  the first has been read to say whether it is owed a test or is dead.
- **Three of the owner's answers are one finding** (4.4). `PlayerRef::NamedBy`
  "might need a deeper rework", `TurnOrderStart` is "such a weird type" and
  `Antecedent` is "somewhat suspect". Each is a way to point at one player
  or one object: an enum that copies two of `EffectRecipient`'s arms, an
  arm that wraps a whole `EffectRecipient` and trusts it to name one
  player, and a type that wraps one and adds the active player.
  `PlayerRef::NamedBy` also means two things, which `player_named_by`
  decides as it resolves: the player a recipient names, or the controller
  of the object it names. The page asks whether one way to point is
  designed after this unit (the pick), first, or not at all.
- **The blind reads, four runs, one candidate for a name in a run.** A run
  cost about 11,000 tokens and ten seconds.

  | Name | Read | What the reader said |
  |---|---|---|
  | `EffectPrimitive` / `Primitive` | medium / medium, a guess | right both times; the rules have no "primitive" |
  | `Effect::ReferencedLater` / `ReferredToLater` / `Remember` / `ReferredToByDelayedTrigger` | low / medium / medium / low | "Later" read twice as the effect being delayed; no name says what is kept |
  | `referenced_object_or_player()` / `referred_to()` / `remembered()` | medium each | |
  | `EffectRecipient::Set` / `AllOf` | medium / high | `Set` "reads first as the verb" |
  | `PlayerRef::ControllerOf` | high, four runs | |
  | `PlayerRef::NamedBy` / `SamePlayerAs` / `Recipient` | low, twice / low / low | "named" is a card's name (CR 201); why does a player wrap a player |
  | `PlayerRef::They` / `ThatPlayer` | medium, three runs / medium | |
  | `starting_with: PlayerRef::ActivePlayer` | high, twice | |
  | `Players` / `ResolutionPlayers` / `EffectPlayers` / `PlayerGroup` today | medium / medium / low / medium | "Group" and "Set" are synonyms |
  | `AmountExpression` / `AmountExpr` today | high / high | the same words for both |
  | `ChoiceLimit` / `ChoiceTotalBound` | medium / high | "limit" suggested a cap on how many, "yet it allows AtLeast" |
  | `ends_with_its_source`, `ends_with_control_of_its_source` today | high / high | no question |
  | `is_tied_to_its_source` / `is_tied_to_control_of_its_source` | medium / high | tied to what about the source |
  | `Duration::WhileThisObject(Stays::UnderYourControl)` | medium / high | the arm reads only with its value |

- **What the owner asked that is no rename**, and the session's answers, each
  on its change. *How did the arm end up dead, and can it be prevented?*
  Above, and 1.1.1. *Is a plural `Phases` wrong for one phase?* The arm
  holds a `Vec<PhaseType>`, and Relentless Assault adds two in one
  instruction (2.3.2). *Why `target_instances` and not `mode_instances`?*
  It lists the instances of the word "target" inside one mode (CR 700.2c),
  and `mode_instances` would read as CR 700.2d's a mode chosen more than
  once. *What did the blind reader confuse `ThisObject` with?* Nothing: its
  doubt was of candidate b's `Source`, the one the owner turned down. *Is
  "gains keyword" only for flag keywords?* Yes; a keyword with a cost or a
  number is a whole ability and goes through `GainsAbility` or
  `GrantAbility`. *What does "a whole object says it is one" mean?*
  `engine/actions.rs:2170`, `let token = self.get_object(object)?`: `object`
  is an id and `token` the whole `GameObject`.
- **The session's own corrections.** The first page's contention on
  `ends_with_its_source` is withdrawn: "its source" reads as the owner read
  it, and so did the blind reader. `Amount` is withdrawn on the owner's
  worry: backlog §2.28's `GameNumber` is the value an `AmountExpr` evaluates
  to, and `evaluate_amount` would return it.
- **Still unasked or unanswered from before this round**: the ceiling gate
  for `STILL_TO_SPLIT`, the catch-up of the 42 private names, whether the
  carried commits `1434ddf6` and `c4455e9c` ride in #350, and a 60-name
  sample against a whole read.

### `types/effects.rs`'s words, the owner's second answers, 2026-12-28

The owner answered the page's open changes by group and number, and five new
changes came out of the owner's questions. The page has 52 changes: 42
settled, 1 withdrawn, 9 open. **Nothing is
renamed yet**, and nothing is committed: the session believed the laptop still had no Rust, no
git identity and no `gh` sign-in. A change is written here as "group 7,
change 5", and a part the owner has already seen as "group 2, change 3.2".

- **Settled as proposed**: group 2, changes 3.2 (`AddPhases`) and 5
  (`target_instances`, `SameTargetInstanceAs`); group 3, change 6
  (`EffectRecipient::AllOf`); group 4, change 2 (`PlayerRef::ActivePlayer`,
  `TurnOrderStart` goes); group 5, change 1 (`Players`); group 6, change 1
  (`AmountExpr` stays, a local is `amount`); group 7, changes 1 (the fold,
  in this unit), 2.2 (`Choice` once the fold frees the word, field `choice`)
  and 3 (`Choosers`); group 8, changes 1 (`ends_with_its_source` and its
  twin stay) and 2.1 (`CounterKind` now, its fields `kind`); group 10,
  change 3.1 (`LoseKeywordFlag`); group 11, change 3
  (`CounterSpellOrAbility`).
- **Settled against the session's pick**: group 12, change 2. Every id says
  `_id`. The rule and the owner's reason are in the method above.
- **Settled in part**: group 4, change 1. `PlayerRef::ControllerOf` is in
  ("I like `ControllerOf`"). The "they" arm became group 4, change 5, and
  the leftover arm, a recipient that names a player, keeps `NamedBy` until
  the design.
- **Settled on a question**: group 4, change 4. The owner asked for "a
  universal `calculate_referents` function or something" and whether that
  aligns with candidate a. It does: a is a design note for one way to point,
  after this unit, and one function is what it would design.
- **Unanswered, and not taken as said**: group 2, change 2 (`Primitive` or
  the owner's `EffectPrimitive`). The owner's list reads "1. a" for group 2,
  where change 1 was settled in the first round. Asked in chat whether that
  a was for change 2.
- **Open, with candidates on the page**: group 1, change 1.1 (the check for
  an unwritten arm, now a fifth check inside `check_invariants.py`); group
  2, change 4 (the word, waiting for change 7) and change 7 (whether
  `Effect::Remember` exists); group 4, change 5 (`PlayerRef::Named`: wait
  for the design, or `They` now); group 7, change 4 (`ChoiceConstraint`, the
  owner's, or `ChoiceTotalBound`), change 5 (what an edict is once its five
  types go) and change 6 (`Primitive::Sacrifice` says who sacrifices);
  group 10, change 4 (`KeywordFlag`, `FlagKeyword` or `BooleanKeyword`).
- **Clippy cannot be the check** (group 1, change 1.1), read from how the
  lints work and not run. `rustc`'s "variant is never constructed" skips a
  library's public items and counts any construction, and the resolver
  builds `EffectRecipient::Choose` once. Clippy's lints read one crate, and
  its configurable ones forbid a use; none can require that a file outside
  the engine builds an arm. The check proposed is a fifth one inside
  `plans/check_invariants.py`, with a plant in `check_gates_bite.py`: no new
  file and no new CI step. A Rust test over the registered cards cannot see
  the integration tests and needs a hand-kept list of arms.
- **`Effect::Remember` stores nothing** (group 2, change 7). The owner asked
  why "the statement that something will be referred to later needs a type
  at all, why not just store it in a table/registry". The delayed trigger's
  own entry already holds what it refers to. The wrapper is a mark that says
  which instruction the reference means, and it exists because
  `Primitive::CreateDelayedTrigger` has an empty recipient. It works by
  reading the event history since the mark (`remembered_since`), so the
  instruction that makes the trigger could say what it refers to and read
  the same records: `.referring_to(the_card_exiled_this_way())` for
  Flickerwisp and `.referring_to(the_target())` for Ray of Command, the only
  two registered cards that use the mark. The names are placeholders. It
  would take out the arm, `ResolutionWalk`'s `remembering` and `remembered`,
  and the rule of one remembered instruction per resolution. Read, not
  built.
- **One piece of data, four words** (group 2, change 4). `Effect::Remember`
  on the card, `ResolutionWalk::remembered` in the resolver, `Referred` and
  `binding.referred` on the delayed trigger, and `objects_referred_to` on
  `decision/`'s `TriggerKind::Delayed`, which a player ordering triggers is
  shown. `Question::referenced_object()` is another thing, the one object
  any question is about.
- **Who answers "which player does this word mean"** (group 4, change 4). A
  text search over signatures, a floor: nine functions in five files take a
  `&PlayerRef` and answer with a player (`resolve_player_ref`,
  `player_the_instruction_names`, `draw_recipient`, `entering_controller`,
  `player_putting_counters`, `named_for_an_entry`, `player_ref_names`,
  `player_ref_is`, `admits`), and seven more take an `&EffectRecipient`
  (`chooser_named_by`, `player_named_by`, `named_player`,
  `players_named_by`, `each_player_acted_on`, `player_acted_on`,
  `triggered_mana_recipient`). They differ by what "you" and "they" are
  bound to where each runs. The design note starts from this list.
- **The fold's design, as two questions** (group 7, changes 5 and 6). Five
  of the ten edicts written choose nothing: `sacrifice_all` rides the
  choice arm with `PickCount::All` only so that `Primitive::Sacrifice`
  skips its check that the effect's controller controls the permanent
  (`resolve.rs`, `let named = ..`). So the fold is two changes. The verb
  holds who sacrifices (change 6, pick a, `sacrificed_by`), and
  `sacrifice_all` then needs no choice. The edicts that do choose keep one
  instruction whose recipient is a choice in the choose step's own type
  (change 5, pick b), which changes no game; the other candidate is two
  instructions, which needs a new word telling the step which verb it
  chooses for and makes the picks a kept answer. Five test files build an
  edict by hand, not three as the last page said.
- **The blind reads, three runs**, each read given with its confidence:

  | Name shown | Read | What it said |
  |---|---|---|
  | `ChoiceConstraint`, fields `value` and `constraint` (two runs) | medium, medium | "could cover any restriction on a choice (count, filter, distinctness)"; `constraint` "repeats the type's word"; `value` read first as the bound's own number |
  | `FlagKeyword` / `BooleanKeyword` / `KeywordFlag` today | medium each | all right; `FlagKeyword` outright, the other two as a guess; "flag" and "Boolean" are programmer's words |
  | `PlayerRef::from(starting)` / `PlayerRef::the_player(starting)` / `starting.into()` | low each | nothing says how a recipient becomes one player; two runs read `starting` as CR 103.1's starting player |
  | `.about(..)` / `.referring_to(..)` | low / medium | the second matched CR 603.7c's "refers to" |
  | `exiled_this_way()` / `the_card_exiled_this_way()` | high / high | asked whether it is found as the trigger is made or as it resolves |
  | `Primitive::Sacrifice { by }` | high | "the player who performs the sacrifice"; could not tell one player from several |
  | `EffectRecipient::Chosen { choice, choosers }` | medium, high, high | the arm "reads as already chosen" |

- **The session's own corrections.** Candidate a of group 2's change 4 was
  singular where the data is plural: it showed the owner's first phrase as
  written and said the plural in a sentence. The part numbers are answered
  in the method above. The last page's "three test files" is five.
- **Still unasked or unanswered**: the laptop's git identity and the commit
  of this record, the Rust and build-tools install, and the four older
  questions listed at the end of the first answers.

### `types/effects.rs`'s words, the owner's third answers, 2026-12-28

The owner answered the nine open changes the same day. The page has 53
changes: 48 settled, 1 withdrawn, 4 open. **Nothing is renamed or
committed.** The second answers' paragraph above was wrong about the laptop
when it was written: Rust 1.100.1 and a signed-in `gh` were there that day,
found only after the page was sent. The git identity is still unset, asked
three times and not answered. The laptop's baseline at `757feaff`:
`cargo build --all-targets` exit 0 with no warning, and `cargo test` exit 0
with 3,272 passed and 10 ignored. Clippy and the release build are not run
there yet.

- **Settled as proposed**: group 2, change 7 (`Effect::Remember` goes, the
  instruction that makes the delayed trigger says what it refers to); group
  4, change 5 (`PlayerRef::Named` keeps its name until the design: "Don't
  like `They` either"); group 7, change 4 (`ChoiceTotalBound`, field
  `value`, `is` stays); group 7, change 5, the shape only (an edict stays
  one instruction whose recipient is a choice in the choose step's type);
  group 10, change 4 (`FlagKeyword`, `flag_keywords`, `flag_keyword`).
- **Settled on the owner's word**: group 2, change 2. `Primitive` becomes
  `EffectPrimitive`: "My a from before was for this, let's go with
  `EffectPrimitive` so it can stand on its own".
- **Two settled changes follow a later one.** Group 10's changes 3 and 3.1
  were settled as `LoseKeywordFlag` and `GainsKeywordFlag`. With change 4
  they are `LoseFlagKeyword` and `GainsFlagKeyword`, and the verb
  `GrantKeywordFlag` becomes `GrantFlagKeyword`, so that no arm is renamed
  twice. The type is declared in the next unit's file and is renamed in
  this one, in one commit across the tree, for the same reason.
- **Open, with candidates on the page**: group 1, change 1.1 (the check for
  an unwritten arm; the owner gave no letter, stopped by the stale
  sentence); group 2, change 4 (narrowed to the word a delayed trigger
  reads its reference by); group 7, change 6 (`sacrificed_by`: "I like a
  but I need a little more context on how it will look", which is a
  question and not taken as the answer); group 7, change 7 (new: the name
  of the arm change 5 leaves, `OfTheirChoice` being "a pretty bad name").
- **The lint probe** (group 1, change 1.1), run in a crate outside the tree
  with every clippy group on, `all`, `pedantic`, `nursery`, `restriction`
  and `cargo`. A public enum's arm that no code builds: no warning. The
  same enum private, the control: `rustc` warns "variant `Choose` is never
  constructed". A private enum's arm built once: no warning. So neither
  `rustc` nor clippy can see an arm of a public enum that only the engine
  builds, and the proposal stands as a fifth check in
  `check_invariants.py`.
- **What is left of group 2's change 4.** The mark's name is moot. The two
  ends of the link take one word: the new `.referring_to(..)` on
  `create_delayed_trigger`, and what the trigger's effect reads,
  `referred()`, `EffectRecipient::Referred` and `TriggerSubject::Referred`.
  The recipient `the_card_exiled_this_way()` comes back to the owner with
  its real lines when the reshape is built.
- **The fold's second question, as the owner needed it** (group 7, change
  6). "Pick" and "choice" were two words of the session's for one thing.
  The three cards that show it: Grafted Wargear ("sacrifice that
  permanent", sacrificed by you, and its third ruling that you cannot
  sacrifice an opponent's creature), Diabolic Edict (the target player
  sacrifices, so the control check is skipped, by the recipient's shape),
  and Slaughter the Strong (each player sacrifices all, written as a choice
  with a count of "all" to get the skip). Under a the check is one rule: a
  permanent is sacrificed when its controller is one of `sacrificed_by`.
  Demonic Hordes, "sacrifice a land of an opponent's choice", is the
  printed card where the chooser and the sacrificer are different players,
  which is why an edict holds both.
- **`EffectRecipient::Choose` may come back** (group 7, change 7). Group 1's
  change 1 removes the dead arm of that name, whose doc calls it "a choice
  of objects without targeting them". The session's pick for the new arm is
  the same name on the new fields, `Choose { choice, choosers }`, the pair
  `EffectPrimitive::Choose` holds. If the owner picks it, group 1's change
  1 is the arm changing its fields and gaining its first card, not a
  removal.
- **The blind reads, five runs**, one candidate per name in each:

  | Name shown | Read | What it said |
  |---|---|---|
  | `EffectRecipient::Choose { choice, choosers }` | high | "objects that the listed choosers pick under a stated choice, without targeting"; "the two `Choose`s read alike" |
  | `EffectRecipient::ChosenBy { choosers, choice }` | high | "whatever the named choosers choose"; it and `TheChosen` "differ by little more than a preposition and article" |
  | `EffectRecipient::ToBeChosen` | medium | when they pick; whether "recipient" is the things or the choosers |
  | `EffectRecipient::ResolutionChoice` | medium, a guess | "reads as the choice itself, not a recipient" |
  | `sacrificed_by` | medium | "the players who are allowed or told to sacrifice the recipient objects"; names the actor or filters; "redundant" beside `choosers` |
  | `referred()` / `TriggerSubject::Referred` today | low | "doesn't say by whom or to what" |
  | `referenced_objects_or_players()` / `TriggerSubject::Referenced` | medium, a guess / low | who sets them; one or many |
  | `objects_or_players_referred_to()` / `TriggerSubject::ReferredTo` | medium / low | referred to by whom |
  | `.referring_to(..)` / `.referencing(..)` | high, high, medium / high | the third run read it high alone and medium beside the reading end |

- **The session's own corrections.** The page said "the laptop has no
  Rust" on a day it had Rust, and argued from reading what it could have
  run: the owner, "So I'm confused". The probe above replaced the argument.
  The sketch arm `OfTheirChoice` was a stand-in put on the page without
  candidates.

### `types/effects.rs`'s words, the owner's fourth answers, 2026-12-28

The owner answered the last four the same day, and **the page is settled**:
53 changes, 52 settled, 1 withdrawn, none open. Nothing is renamed or
committed. The git identity is still unset, asked four times and not
answered, and it is all that keeps the renames from being committed.

- **Group 1, change 1.1: a.** The check for an arm nothing a card is
  written with builds is a fifth check inside `check_invariants.py`, a
  commit of its own in this PR, with a plant in `check_gates_bite.py`. The
  arms it finds on its first day go on a list that may only shrink.
- **Group 2, change 4: the owner's mix**, "Can we do `.referring_to` but a
  for the rest?". The link is written `.referring_to(..)` and read as
  `referenced_objects_or_players()`, and both arms named `Referred`,
  `EffectRecipient`'s and `TriggerSubject`'s, become `Referenced`. **What
  keeps the old word:** the struct `Referred` and the fields `referred` in
  `types/triggers.rs` and `types/zones.rs`, and `TriggerBindingReads::REFERRED`
  and the delayed trigger's field in `engine/triggers/`. They are declared
  in units still to come, a unit is swept alone, and `RULED_WORDS` now holds
  `referred` with this ruling, so each meets it on its own unit's page. The
  session's first record of the answer said the struct and a field follow
  in this unit's commit; that was written before the tree was read and is
  corrected on the page. `decision/`'s `objects_referred_to` and
  `referenced_object()` keep the names the owner settled there.
- **Group 7, change 6: a.** `EffectPrimitive::Sacrifice { sacrificed_by }`.
  One rule replaces the check and its skip: a permanent is sacrificed when
  its controller is one of the players the verb names (CR 701.21a).
  "Sacrifices all" acts on `EffectRecipient::FilteredPermanents(filter)`,
  and the count of "all" goes. Designed from the code as read; built with
  the fold, after the renames.
- **Group 7, change 7: a.** The edict's arm is
  `EffectRecipient::Choose { choice, choosers }`. So group 1's change 1 is
  the arm changing its fields and gaining its first cards, and its title on
  the page says so: the dead shape `Choose(filter, count)` goes and the name
  stays.

**What the unit does next, in order.** The renames are one commit, the
old → new table in its message, as `decision/`'s were. A rename whose type
is declared in a later unit's file and was settled here (`CounterKind`,
`FlagKeyword`, `TriggerSubject::Referenced`, the trigger-event names) is in
it. Then each change of shape is a commit of its own:

1. `Condition::History(HistorySpan, HistoryCount, CountIs)` (group 1, change 2).
   **Done 2026-12-28.** Each span's sentence went from the four arms to
   `HistorySpan`'s variants in `types/history.rs`, which had none. The count
   is not boxed here as `AmountExpr::History` boxes it: the four arms held
   it inline, so the leaf's size does not move. `triggers-architecture.md`
   and one page in `plans/traces/` still write the four arms, for the docs
   commit.
2. `PlayerRef::ControllerOf`, split off `NamedBy` (group 4, change 1).
   **Done 2026-12-28.** `its_controller(..)` builds `ControllerOf`, and
   `controlled_by(..)` and the conversion behind `.unless(that_player(), ..)`
   still build `NamedBy`. Every card site was read: `ControllerOf` is Mana
   Leak, Clash of Wills and one test fixture, each over a target spell;
   `NamedBy` is Do or Die and two fixtures over a target player, Rhystic
   Study and one test over "that player", and a fixture and a test over the
   chosen player. So no card resolves differently. What changed is the two
   crossings, each loud now where it was quiet: a recipient that names an
   object under `NamedBy` (it meant the object's controller) and one that
   names a player under `ControllerOf` (it meant that player). Two tests
   state them, and `fails_before_fix.py` showed both failing on the tree
   before. A filter takes `ControllerOf` as it takes `NamedBy`, written in
   by the resolution, though no card writes "creatures its controller
   controls" through it yet.
3. `TurnOrderStart` goes and `starting_with` holds a `PlayerRef`, with
   `PlayerRef::ActivePlayer` (group 4, change 2). **Done 2026-12-28.**
   `PlayerRef` is read where no resolution reaches, so the new arm has an
   answer at each reader, the real one (CR 102.1) and never a quiet nobody:
   the resolver, a filter's "controlled by" and "owned by", Layer 2's new
   controller, and an entering object's. The two inside the layer walk note
   the memo's `TurnNumber` input, which `begin_turn` bumps as it writes the
   active player; two tests in `filter_controller_test.rs` read across a
   turn's start, and with the two notes taken out as a probe both stopped at
   the memo audit's panic. `end_control_given_to` names no beneficiary for
   it: control that follows the turn is given to no one player. No card
   writes the arm outside `starting_with` yet. `each_player_starting_with`
   keeps `PlayerRef::from(starting)`, as the page settled, until the design
   note for one way to point at a player. One reading changed where no card
   reaches: "starting with [a recipient other than you]" is now read by
   `resolve_player_ref`, so it names a player as `NamedBy` does and its
   choice dependency asks for exactly one answer.
4. The fold of the two ways a player chooses objects (group 7, changes 1,
   2.2, 5, 6 and 7, and group 1, change 1): `ValueChoice` becomes `Choice`
   as the edict's `Choice` goes, the edict's recipient is
   `EffectRecipient::Choose { choice, choosers }`, and `Sacrifice` holds
   `sacrificed_by`. Before it is called pure, the places the two paths
   differ are listed, and one that changes what a card does goes back to
   the owner.
   **Read 2026-12-28, not built.** The two paths were read side by side
   (`choose_as_it_applies` and `pick_objects`, both in `engine/resolve.rs`).
   No difference changes one of the thirteen cards and fixtures that
   sacrifice, given four things the build keeps: the recipient's arm drops
   a candidate the verb's "can't" forbids, as the edict does and
   `pick_objects` does not; it keeps nothing; a target instance that holds
   several players has each of them choose, where a choose step's one
   named chooser refuses several; and "sacrifices all" keeps its batch in
   APNAP order and then id order, which is the order the edict's loop
   gives and a filter's walk would not. `pick_objects` leaves out only the
   resolving stack object, never a permanent, so it offers what the edict
   offers. The ten edicts: `sacrifice(count, filter)` at `tmp.rs:55`,
   `zen.rs:148`, `c17.rs:153`, `vow.rs:35` and `mkm.rs:67`, and
   `sacrifice_all(filter)` at `sok.rs:43`, `bng.rs:48`, `rix.rs:105`,
   `ncc.rs:46` and `fixtures/choices.rs:796`; the three plain ones are
   `usg.rs:141`, `uds.rs:97` and `5dn.rs:182`.
   **One question the page's sketch got wrong, asked in chat the same day
   as group 7, change 8, and not answered:** the sketch wrote
   `target_player()` twice in one instruction, as `sacrificed_by` and as
   `choosers`, and a `Target` written twice announces two targets
   (`Effect::for_each_target_instance`). A card word cannot write the
   second as `that_target(ix)`: it does not know the instance's index. The
   two candidates: (a) both fields hold the `Target` and the engine reads
   them as one instance; (b) `sacrificed_by` holds it, and the recipient's
   `choosers` say each sacrificer chooses for themselves. The fold waits
   for the answer.
   **The owner on (b), the same day:** `EachPlayerForThemselves` for one
   target player "is very confusing though, implies more than one player
   is doing it, needs a better name, a different arm, or a different
   approach". Four shapes were read blind on the edict's line and on "each
   player sacrifices a creature". Three keep (b)'s structure under another
   arm name (`ThePlayerItIsFor`, `Themselves`, `WhoeverSacrifices`), and
   each read at medium with one doubt: the choosers take their meaning
   from `sacrificed_by`, a field on another part of the line. The fourth
   flips it, the recipient naming who chooses as a choose step does
   (`choosers: target_player().into()`) and the verb saying the chooser
   sacrifices (`sacrificed_by: SacrificedBy::ItsChooser`), and read at
   high on every line. Its other arm, for a card that says who sacrifices,
   read as `Named(..)` (taken first as "a creature named X"), `Players(..)`
   (medium, "slightly odd but not wrong" around one player) and
   `EachOf(..)` (worse: "each" read as ranging over the objects). Put to
   the owner in chat as candidates c, d and e of the same change, with e
   and `Players` recommended. The owner on that: "I don't conceptually
   understand `SacrificedBy::ItsChooser`, players can only sacrifice their
   own permanents and I don't get why a `SacrificedBy::Players` call
   wouldn't be sufficient?" It was sufficient. `ItsChooser` said nothing
   about the game and existed to keep a target from being written twice.
   The owner then: "What about a function like `the_targeted_player()` or
   something?" That word exists, `the_target()`, Mana Leak's.
   **Answered 2026-12-28: "h with the existing `the_target()`, build the
   fold".** The verb's field holds plain players and announces a target;
   the chooser refers back to it. Recorded as group 7, change 8 in the
   page's file. The word page no longer builds from the tree, its rows
   naming words the renames took away, so it is the record it was on
   2026-12-28 and a new change is asked in chat and added to its file once
   answered.
   **Built 2026-12-28, two commits.** The fold: `EffectRecipient::Choose
   { choice, choosers }` holds the choose step's own types, each boxed
   since `Choosers` holds a recipient; `EffectPrimitive::Sacrifice {
   sacrificed_by }`; "sacrifices all" is `FilteredPermanents`; the edict's
   five types, `chosen_by` and the dead arm are gone. The step's picker
   takes the verb (`acted_on_by`) for the "can't" check, and its error
   names the choice itself where it named the dead arm. Then the rename,
   `ValueChoice` to `Choice` and the step's field `value` to `choice`.
   Three tests are new in `phase_tr2b_integration_test.rs`, for the four
   things kept. What stayed behind, each for its file's unit: a parameter
   named `value` that holds a `Choice` in `engine/resolve.rs`,
   `engine/choice_dependencies.rs` and `engine/triggers/binding_reads.rs`.
   One thing a later card will meet: the card word writes the chooser as
   `the_target()`, the card's first target, so an edict that is a card's
   second target writes its instruction by hand with `that_target(n)`.
   A lesson for the method: a sketch on the page that writes one player in
   two fields is checked against how targets are counted before it is
   shown, and when a candidate needs a new name to work, the words the
   authoring layer already has for the same job are read first.
5. `Effect::Remember` goes and `create_delayed_trigger(..).referring_to(..)`
   says what the trigger refers to (group 2, changes 4 and 7). The
   recipient `the_card_exiled_this_way()` goes back to the owner once, with
   its real lines.
   **Built 2026-12-28, one commit, under working names. Answered the same
   day: "a works for the Flickerwisp question", so the working names stand,
   `objects_moved_or_made_this_way()` and `EffectRecipient::MovedOrMadeThisWay`.**
   `EffectPrimitive::CreateDelayedTrigger`'s
   recipient is what the trigger refers to, and `Effect::referring_to`
   writes it. The mark did two jobs, split by `EffectPrimitive::moves_into`,
   and they are two recipients now. A thing the effect targeted and did not
   move is `the_target()` (Ray of Command; in tests the haste totem, "that
   player", the divided shield). A thing the instruction before it moved
   or made is the new arm, working name `EffectRecipient::MovedOrMadeThisWay`,
   card word `objects_moved_or_made_this_way()` (Flickerwisp; in tests a
   token, a doubled token, a destroyed creature Rest in Peace exiled). It
   reads `walk.last_action`'s records, the range a reflexive trigger's
   "when you do" asks about, so "this way" is one thing in both. Gone: the
   walk's `remembering` and `remembered`, `note_acted_on`, `remembered_since`,
   `moves_into`, and the one-instruction-per-resolution rule.
   What the build showed the recipient has to cover, which the placeholder
   `the_card_exiled_this_way()` does not say: a token is no card, a doubled
   creation is two, and a destroyed creature a replacement sent to exile
   was not "exiled this way" by its instruction's word. Three spellings
   read blind, one a run, each on Flickerwisp's line, a token line and Ray
   of Command's: `objects_moved_or_made_this_way()` (what it is: high; which
   instruction "this way" means: medium; a replaced move still found: yes,
   right; doubts: "moved" could be counters, "made" is the rules' "create");
   `the_card_exiled_this_way()` with `the_token_created_this_way()` (what:
   high; which instruction: medium; a replaced move: guessed not found,
   wrong; a doubled token: both, low, "the singular is surprising"; "card"
   wrong for a token); `what_the_last_instruction_moved_or_made()` (what:
   high; which instruction: medium, "last" also reads as "final"; a
   replaced move: yes, low). Two behaviors to say with the question: an
   instruction between the mover and the trigger makes "this way" read that
   instruction (tested: two creations, the second is "it"), and a `Pay`
   whose cost sacrifices would count as having moved what it sacrificed,
   where the mark did not look (read off the code, not tested; no card
   writes it).
6. The fifth check in `check_invariants.py` and its plant (group 1, change
   1.1).
   **Built 2026-12-28, one commit.** The check is `unwritten`. It reads
   the arms of every enum `types/effects.rs` declares (287) and fails one
   that no file under `cards/sets/`, `cards/fixtures/`, `cards/authoring/`
   or `cards/tokens.rs`, and no test, names as `Enum::Arm`. One rule the
   page did not have, found on the first run: an arm built by a `pub fn`
   of the declaring file that a writer calls by name is written
   (`NamedPlayers::ReplacedEventsPlayer`, through
   `Players::you_and_that_player()`). The tag was built as `// NO CARD WRITES:`, a
   name the owner has not seen, on `ChosenValue` whole: six of its arms
   are answers only the resolver builds. `UNWRITTEN` holds the eleven arms
   of the first day: `AmountExpr::TargetPower` and `TargetToughness`,
   `Duration::WhileEnchanted` and `WhileEquipped`, the verbs `Fight`,
   `Surveil`, `PutOnTopOfLibrary` and `PutOnBottomOfLibrary`,
   `ExtraPhasesAfter::ThisPhase`, `ObjectFilter::OneOf` and `ThisCombat`.
   **They stay** (the owner, 2026-12-28, when the session wrote that each
   "gets a test or is removed": "if they're valid arms there's no reason
   to remove them, this is a different situation than the code that became
   dead due to a refactor"). The check is for the arm a refactor leaves
   behind; a listed arm leaves the list when a card or a test writes it.
   **The tag's word is not settled**: the owner on `NO CARD WRITES`,
   "doesn't tell a reader that it's a tag to skip a check, just seems like
   an aggressive comment". **Settled the same day: `// ALLOW(unwritten):`**
   (the owner: "tag word let's do c"). Three candidates were read blind on
   `ChosenValue`'s line, one a run. `ENGINE-BUILT:` and `NOT CARD TEXT:`
   each read as a marker with the right meaning, and neither as an
   exemption from a check. `ALLOW(unwritten):` was the one its reader
   called an exemption unprompted, by its likeness to `#[allow(..)]`; its
   caveat is that "unwritten" first read as "not written yet". All three
   readers tripped on the reason after the colon, which was rewritten.
   **Asked as a rule and answered 2026-12-28:** the gate's other seven
   tags stated a fact and did not say they skip a check either. The owner
   picked "check then the reason": `ALLOW(write, not replaceable):`,
   `ALLOW(printed, as printed):`. Applied to 120 lines in 49 files
   (`23-allow-tags.edits`). The two tags whose old word repeated the
   check's name are `ALLOW(unordered, order-free)` and `ALLOW(compared,
   by rule)`, which the owner has not seen spelled out. `AUXILIARY-MOVE:`
   is no exemption and no gate reads it, so it keeps its form. Two more
   plants: a check named without its reason, and one named with another
   check's reason.
   Six plants in
   `check_gates_bite.py`. The practices page's section took a bullet and
   a tag row inside its line budget, by rewrapping two bullets.
7. This unit's ids say `_id` (group 12, change 2).
   **Half built 2026-12-28.** Seven parameters of five functions and two
   locals took the suffix in one commit, with no call site changed:
   `ObjectSet::named_objects`, `ObjectSet` and `AffectedSet`'s `refers_to`
   and `remove_reference_to`, `PlayerSet::contains`. **Asked in chat, not
   answered:** the file's one field that holds an id,
   `ChoiceAnswer.choosing_for_player` (about a dozen lines in six files), is the
   answer's half of a word `decision/`'s `Question` arms hold too (about
   190 lines, 20 files with it), and `decision/` is a swept unit whose ids
   wait for the consolidation step. The two rules of group 12 pull apart
   on it: change 2 says the unit does its own now, change 1 says a name
   two types share is renamed in both in one commit. Candidates put to the
   owner: the answer's half now; both now; both at consolidation
   (recommended). No saved format writes the field's name (grepped).

**The comment pass is done, 2026-12-28.** The file has 537 public names,
417 with a doc comment of their own. Three blind reads, each given only a
name, its kind and its doc's first sentence, flagged 110 of the 417 (25 of
140, 45 of 140, 40 of 137). Each flagged sentence is rewritten to say what
the item is, holds or returns, with the detail moved to a second paragraph;
the sentences the sample script cut short at an "e.g." are rewritten without
one; every plans pointer is out of the file's comments; and the two doc
lints (`clippy::too_long_first_doc_paragraph`, `clippy::doc_markdown`,
neither on in CI) report nothing in the file. The edit files are
`mtgsim/target/name-sweep/renames/22a` through `22h`, 149 blocks.

Three things the rewrite corrected rather than reworded, each a doc that
said something the code does not do: `Effect::Conditional` was documented
as the intervening "if" of CR 603.4, which is `TriggerDef::intervening_if`
(the arm is a resolving "if", CR 608.2c, and a static "as long as", CR
604.2); `PlayerRef::Opponent` as "a targeted or otherwise identified
opponent"; and `EffectPrimitive`'s head as one-shot effects only, though
its last group starts continuous ones.

Seven names tripped a reader on the doc alone. All seven are on the word
page the owner answered, so none is renamed and none is reopened by this
pass: `Players::set` (read as a setter), `EffectPrimitive::GetCounters`
(read as a query), `ChoiceKind::Pile`, `ChosenBefore`,
`CopyRoles::FilteredCopyRecipient`, `CharacteristicChange::has_entry_placement`
and `EffectRecipient::NoneNamed`. They were told to the owner in chat.

**The wider docs sweep is done, 2026-12-28.** Two mechanical passes over
every live doc under `plans/`, then the removed names by hand:
- `24-wide-docs.edits`: the whole type and arm names the gated docs took
  at the renames, 537 lines in 18 docs (`codebase-state.md` 138, the
  architecture docs, `backlog.md`, the ledger, two design handoffs). The
  review caught one line: "Primitive Justice" is a card.
- `25-wide-docs-methods.edits`: `Effect::target_instances` and its walk,
  `Choice` for `ValueChoice`, and the bare arms `AllOf`,
  `TriggerEventObject`, `CreateTokens`, 88 lines in 9 docs.
- By hand (`26`, `27` and single edits), the names the shapes removed:
  `Effect::Remember`, `ChoiceScope`, `ChoiceSide`, `PickCount`,
  `TurnOrderStart`, `EffectRecipient::ChosenBy` and the four
  `Condition` history arms. A dated as-built line keeps the old name
  beside what replaced it; the two design handoffs
  (`values-chosen-at-resolution.md`,
  `resolution-recipients-and-amounts.md`) carry a note at their head
  instead, since their passages on the edict's types are history.
- Not swept, on purpose: `plans/archive/`, `plans/traces/` (each page is
  its phase as it landed), the spec corpus, the measurements, and this
  file. The glossary's **edit**, **def** and **antecedent** stay keyed as
  they are: each is still the prose word (`EnterModsTemplate::edits`, the
  `Def` types, `ObjectAntecedent`) and its entry names today's types.

Two things the sweep found that are more than a name:
- `cr-coverage-audit.md`'s vocabulary register still listed three types
  the edict's fold removed and the arm `ChosenBy`; no gate reads that
  register (`check_type_surface.py` reads the field list and the concept
  register). Fixed by hand.
- `backlog.md` §2.59's verdict said a spell cannot name what it just
  moved. `EffectRecipient::MovedOrMadeThisWay` is that word in any
  resolution since shape 5, so the entry's first half is answered and its
  second (a card chosen from a hand) stands. The entry says so now; its
  size and what it blocks were not re-counted.

**The closing sample is drawn, 2026-12-28, at `39854af8`.** The owner's
seed is `jesse69`:

    python plans/name_sweep_sample.py "types/effects.rs" --seed jesse69 --html > plans/handoffs/name-sweep-sample-effects.html

60 of the unit's 537 names: 14 fields, 32 variants, 8 functions, 6 types
and constants, every one at a use (four of them in a test). The drawn
names are `plans/handoffs/name-sweep-read-effects.txt`. With none marked,
as likely as not 5 or fewer poor names are left and 24 or fewer at 19 in
20; a 5% bar asks for none marked in 56. **From the draw on, no drawn
name changes and only the script may.**

**The owner read it 2026-12-29: six of 60, so the unit does not pass.**
Nothing is renamed yet; every pick below is the owner's to make, and the
questions went to the owner in chat.

| # | Name | The owner | Counted |
|---|---|---|---|
| 15 | `ModeRules` | "Miss", and asked again why a struct shows no definition | a miss |
| 33 | `ObjectSet::filter_in` | "Hesitated, should probably be `filter_in_zones`"; the doc read as if it and `battlefield_filter` were separate things | a miss |
| 39 | `PlayerAntecedent::ChoosingFor` | "`Antecedent` just doesn't feel clear enough" | a miss, the pointing words |
| 40 | `ObjectAntecedent::PaidWith` | the same | a miss, the pointing words |
| 45 | `EffectPrimitive::CreateReplacement` | "Hesitated, should probably be `CreateReplacementEffect`" | a miss |
| 48 | `PlayerRef::Named` | "Same problem here as 39-40, the backend is all tied up in knots about how to handle back references like this" | a miss, the pointing words |
| 11 | `Effect::for_each_ability_def_mut` | "a signal of a deeper problem": why it exists, and a second function of its name in the file "feels like a huuuuge no-no" | a design objection, beside the count |
| 19 | `TokenDefinition::with_keywords` | "should be an authoring function, not in `types/effects`? A lot of the token definition stuff feels this way" | placement, beside the count |
| 22 | `PlayerSet::Everyone` | why `Players::who_chose` takes a group and a filter | a design question, beside the count |

What the session found on each, read in the tree:
- **11.** One caller outside tests, `CardDataBuilder::build`
  (`objects/card_data.rs`), which gives every ability nested in a card's
  effects its id and its instances of "target". The page showed a registry
  test because of the script (below). The second function is
  `CopyException`'s piece of the same walk, called only from the walk. Five
  method names in the file sit on two types (`kind`, `refers_to`,
  `remove_reference_to`, `modifications` and this one), and by a text count
  50 in the crate sit on two types of one file and 142 on two types
  anywhere, `new` and `len` among them. **The hole under the worry**: nothing checks that the walk
  reaches every nested ability. Its seven registry tests use the same walk,
  and an arm it forgets leaves an ability at `AbilityId::UNASSIGNED` with
  no failure. Every nesting place is reached today (a token's abilities in
  two places, a granted ability, a copy's exceptions in three; an entry
  edit that gains an ability is refused at the door). Offered, not built.
- **15.** Four blind reads of the same line, one spelling each:
  `ModeRules` medium, `ModeChoiceRules` medium, `ModeChoiceRiders` medium,
  `PrintedModeConditions` low. All four said the same thing: `count` and
  `chooser` beside it are rules too, and `NONE` reads as "no rules at
  all". So the candidates include the shape: the struct's three fields on
  `ModeList` itself, which is 15 mentions and 7 reads of `node.rules.x`.
- **19.** `cards/authoring/instructions.rs` already holds fifteen `impl`
  blocks of words on this file's types (`impl EffectRecipient`, `impl
  Effect`, `impl PlayersInTurnOrder`), and an inherent method moved there
  changes no call site. Eleven of the unit's 73 functions are written only
  by cards, authoring words and
  tests, by a text count of callers: `TokenDefinition::creature`, `with_keywords` and
  `tapped_and_attacking`, `Mode::new`, `with_cost` and `with_pawprints`,
  `Players::who_chose` and `you_and_that_player`, `Choosers::at_random`,
  `TypeChange::adding`, `ObjectSet::hand`. Asked as a rule, for the split.
- **22.** The first argument is the group the card's noun names ("each
  opponent", "each player") and the second keeps those of it whose answer
  matches: `Players { relation, named, answer_filter }`, read by
  `players_in` (`engine/resolve.rs`). Three authoring words call it.
- **33.** `battlefield_filter(f)` is `filter_in(f, ZoneSet::BATTLEFIELD)`:
  both build `ObjectSet::Filter`. The doc sentence said what the function
  is used for, and is rewritten to say what it builds.
- **39, 40, 48.** The names that already wait for the design of one way to
  point at a player or an object (group 4, changes 4 and 5).
  `PlayerAntecedent` has one arm. `ObjectAntecedent`'s `ThisObject` and
  `TriggerEventObject` are spelled again as arms of `EffectRecipient`.
  "Named" is in six of the unit's names with three meanings
  (`PlayerRef::Named`, `PlayerRef::NamedBy`, `NamedPlayers`,
  `Players::named`, `EffectRecipient::NoneNamed`,
  `ObjectSet::named_objects`).
- **45.** 37 mentions of the arm, and three authoring words of the swept
  authoring unit begin `create_replacement` (41 mentions).

**The script, fixed in this round** (`071cc312`). Every drawn name now
folds its own declaration: a type its definition, a variant what it
carries, a field its type. The owner asked for a type's definition on
`decision/`'s first draw (item 22 there), it was filed as the script's, and
it was never built. And a name shown in a test says how many lines outside
tests may use it: item 11's test was first only because a `check(what,
effect: &Effect)` forty lines up made its receiver provable. The page is
written again from the same draw, the same 60 names at the same 60 lines.

Then the owner's picks, the class search and a second draw under a new
seed (**Three misses mean a class was missed**), or the whole read; the
gates, the
close-out, the lessons and `/pr-handover`. The file's split is the unit's
last PR. The design note for one way to point at a player or an object
(group 4, change 4) follows the unit, unless the owner moves it ahead of
the second draw.

### `types/effects.rs`'s renames, as applied, 2026-12-28

The pure renames are applied and **committed** (`2ee6063d`), the owner
having said to set the clone's author, commit and push. They are 4,347
lines in 288 Rust files, each line swapped for one line, 307 of them in
`types/effects.rs`. No type changed shape; the seven shape commits above
are all still to do.

**What was run on the renamed tree, on the laptop,** each judged by its
exit code. `cargo build --all-targets --locked`: exit 0, no warnings.
`cargo test --locked`: exit 0, 3,272 passed and 10 ignored, the counts of
the tip before the renames. `cargo clippy --all-targets --locked -- -D
warnings`: exit 0. The dev GUI, once the owner said to download its
dependencies: build with no warnings, clippy, its 119 headless tests and
the review boards with `SKIP_SNAPSHOTS`, each exit 0. The release steps as
CI runs them: the clone, history and scenario bounds, `fuzz_games` at 200
games on the performance pool and on the stress pool with no error and no
panic, the three determinism runs under three hasher seeds with no
difference, and 50 games each on the stress and fixture pools under
`release-checked`. The fifteen Python gates and `check_gates_bite.py`:
each exit 0. This was CI's list and not the close-out, which still closes
the unit.

**How.** Each batch is an edit file for `plans/replace_exact.py`, kept in
`mtgsim/target/name-sweep/renames/` (ignored by git, on the laptop only),
numbered in the order applied. Two scripts wrote them and are kept beside
them in `mtgsim/target/name-sweep/tools/`: `gen_rename.py` turns a list of
patterns into whole-line blocks with their counts and replays them to prove
the file reproduces the patterns; `fix_from_diagnostics.py` renames a
field's uses from the compiler's errors after its declaration is renamed by
hand. Neither is in `plans/`: whether the next unit wants them there is the
owner's.

**The table, old to new, for the commit's message.**

- Types: `SelectionFilter` `ObjectOrPlayerFilter` · `PlayerGroup` `Players`
  · `CounterType` `CounterKind` · `KeywordFlag` `FlagKeyword`, with
  `keyword_flag(s)` `flag_keyword(s)` wherever a field, a local or a
  function holds the word · `TokenDef` `TokenDefinition` ·
  `CharacteristicEdit` `CharacteristicChange` · `ModalNode` `ModeList` ·
  `ChosenHow` `Choosers` · `PickTotal` `ChoiceTotalBound` · `Antecedent`
  `ObjectAntecedent` · `Primitive` `EffectPrimitive` · `ModeRules::DEFAULT`
  `ModeRules::NONE`.
- The leaf: `Effect::Atom` `Effect::Instruction`, and "atom" in the file's
  comments "instruction".
- `EffectPrimitive`'s arms: `ExtraTurn` `TakeExtraTurn` · `ExtraPhases`
  `AddPhases` · `ChooseValue` `Choose` · `CreateToken` `CreateTokens` ·
  `Counter` `CounterSpellOrAbility` · `GrantKeywordFlag` `GrantFlagKeyword`,
  on `EffectModification` and `ManaGrant` too · `RemoveKeywordFlag`
  `LoseFlagKeyword`, on `EffectModification` too.
- `CharacteristicChange::GainsKeyword` `GainsFlagKeyword` ·
  `ChosenBefore::WhileItExists` `WhileTheObjectExists` · `Condition::All`
  `Condition::AllOf`.
- `EffectRecipient`'s arms: `Implicit` `NoneNamed` · `Group` `AllOf` ·
  `SameInstanceAs` `SameTargetInstanceAs` · `Triggering`
  `TriggerEventObject`, on `ObjectAntecedent` too · `TriggeringPlayer`
  `TriggerEventPlayer` · `Referred` `Referenced`, on `TriggerSubject` too.
- `AmountExpr`'s arms: `TriggeringAmount`, `TriggeringPower` and
  `TriggeringToughness` take `TriggerEvent` · `SourcePower`
  `ThisObjectsPower` · `SourceCounters` `ThisObjectsCounters`.
- The other six `Source` names: `ObjectSet::SourceOnly` `ThisObjectOnly` ·
  `ObjectFilter::NotSource` `NotThisObject` · `Condition::SourceTapped` and
  `SourceUntapped` `ThisObjectTapped` and `ThisObjectUntapped` ·
  `Duration::WhileSourceOnBattlefield` `WhileThisObjectOnBattlefield` ·
  `Duration::WhileYouControlSource` `WhileYouControlThisObject`.
- Methods: `Effect::instances()` `target_instances()` · `Effect::instance()`
  `target_instance()` · `Mode::instances` and `AbilityDef::instances`, field
  and method, `target_instances` · `with_its_condition`
  `condition_and_body`.
- Card words: `triggering_object()` `trigger_event_object()` · `referred()`
  `referenced_objects_or_players()`.
- Fields: `ChoiceTotalBound.of` and `ObjectFilter::WithValue.of` `value` ·
  `Condition::DefendingPlayer.of` `attacker` ·
  `Condition::CounterCountReached.counter_type` `kind` · `AddCounters` and
  `GetCounters`, `counter` `kind` and `by` `put_by` · `GainControl.to`
  `new_controller` · `Choose.how` `choosers`.
- Locals: one that holds an `AmountExpr` is `amount`, where it was `expr`,
  `amount_expr` or `n` (78 lines in 8 files); one that holds a `Condition`
  is `condition`, where it was `clause`, `all` or `c` (23 lines in 7
  files).

**Renamed with them and not shown to the owner by name.** Each follows a
name the owner settled; none is a new word.

- `DecisionOption::CounterType`, the swept unit `decision/`'s arm named for
  the type it holds, is `DecisionOption::CounterKind`.
- The private `Effect::for_each_instance` is `for_each_target_instance`.
- The parameter `counter` of the three card words `put_counters`,
  `remove_counters` and `gets_counters` is `kind`; the page showed the first.
- The resolver's `choose_and_keep` takes `choosers`, where its parameter
  was `how`; the local bound off `CreateTokens(TokenDefinition, ..)` in the
  resolver is `definition`, where it was `token_def`.
- Eight test names that spelled a type or an arm that is gone
  (`every_modal_node_..`, `a_modal_node_..`, `a_token_def_..`,
  `the_registered_token_defs_..`, `test_multiple_counter_types`, and three
  in `tests/` that said `atom`), and the test helper `on_referred`, now
  `on_referenced`. A test file belongs to no unit, so no later unit would
  have met them.
- "a `EffectPrimitive`" and its like are "an", on 32 lines.
- **One choice the session made.** In the resolver's arms for
  `DealDamage`, `GainLife` and `LoseLife` the amount's text and the number
  it evaluates to were `amount_expr` and `amount`. Both are `amount` now,
  the second shadowing the first on the next line (`let amount =
  self.evaluate_amount(amount, ctx, None)?;`). The other way is to leave
  `amount_expr` at those three. Put to the owner with the lines the same
  day, as group 6's change 2: "fine".

**What keeps an old word, and why.**

- `GameAction::CreateTokens.defs` and `GameActionTemplate::CreateTokens.def`
  hold `TokenDefinition`s and are declared in later units' files, so they
  and the locals bound off them (`def`, `defs`, `d`) wait. **The page
  showed one of them changing:** group 10, change 1's line
  `engine/replacement/pipeline.rs:2839`, `def.clone() -> definition.clone()`,
  is the template's field. It did not change. `RULED_WORDS` holds `def` and
  `defs` in lowercase now, so a field or a local meets the ruling on its
  unit's page, as a type did before. The owner was shown the line and that
  the two fields wait (2026-12-28): "fine". The 40 `def` in `types/effects.rs`
  itself hold an `AbilityDef` or one of the other five, and come with them.
- Functions and locals that say `atom` in later units' files
  (`for_each_atom`, `atom_reads`, `static_ability_atoms`, `anthem_atom`,
  `cda.rs`'s `atoms`, four test names in `state/game_state.rs` and one in
  `cards/registry.rs`): `RULED_WORDS` holds `atom` now.
- `player_group_reads` in `engine/choice_dependencies.rs`, and the fields
  and locals named `counter_type` or `counter` that hold a `CounterKind`
  on types of later units (`GameEvent::CountersPutOn`,
  `GameAction::AddCounters`): two-word names and a word too common to rule
  on (`group`), so they are listed here and nowhere else.
- `ExtraPhasesAfter`, declared in this file, keeps its name: the page
  settled the arm's verb, `AddPhases`, and proposed nothing for the type.
- The resolver's function `choose_value` reads a `ValueChoice` and is
  renamed with it, in the fold.
- In `TargetCount::bounds` a local `x` holds an `AmountExpr`: the function
  that reads it is the parameter named `amount`. The operand of `Plus` and
  `Multiply` is `inner` and a pick's count is `count`; each names its role.
- Four test names say `source_power` or `source_untapped`: the engine's
  word for the object is still `source`, by the ruling.

**Where the page was wrong.** The card word `triggering_player` does not
exist; the trigger event's player is `that_player()`, which stays. The
reach of `triggering_object` was the card word's 12 lines, not 26 in 14
files: the rest are the engine's methods, a later unit's. `Primitive` was
1,171 lines in 143 files of `mtgsim/`, not 1,233 in 145: the dev GUI has a
type of its own named `Primitive`, which stays. Of the three lines shown
for group 6, change 1, only the resolver's held an `expr`.

**A gate the rename would have blinded.** `check_invariants.py`'s list of
printed fields names `keyword_flags`. With the field renamed and the list
left alone the gate still exits 0, and an untagged read of
`card_data.flag_keywords` passes it. The list says `flag_keywords` now, and
the gate counts what it counted at the tip: 10 printed sites, 10 tagged.
`check_gates_bite.py` plants a read of `types` and one of `colors`, so it
would not have noticed; a plant for each field of the list is a small
addition nobody has asked for.

**Docs.** Three gates read docs and failed on the old names, so the five
docs they read follow the renames now: `glossary.md`, `engine-map.md`,
`cr-coverage-audit.md` (its concept register and its vocabulary register's
bullets), `engineering-practices.md` and three lines of `CLAUDE.md`. Every
other doc still writes the old names, `codebase-state.md` on 138 lines and
the architecture docs on about 250 between them; they are the docs commit,
after the shapes, so each is read once. The glossary's entries **edit**,
**def** and **antecedent** point at the new types and are still keyed on
the old words: that is the docs commit's too.

**The unit's closing read is the 60-name sample** (the owner, 2026-12-28,
shown an hour for the sample beside about four for a whole read of the
unit's 560 names: "Let's do the 60-name sample"). It is drawn by a seed the
owner names after the last commit that touches a name, which is after the
shapes and the `_id` commit, and the whole read stays what a failed redraw
leads to. This answers the question left open since the first answers.

**The commits.** Three, split from the one working tree. The record of the
owner's answers (`ae785260`), staged from a patch of the three `plans/`
files as they stood before a line of Rust changed. Then the renames, with
the table above in the message (`2ee6063d`): `mtgsim/`, `devgui/` and
`plans/check_invariants.py`. Then the docs the gates read and this section.

## Consolidation, the four swept units

**Added at #344** (the owner, 2026-12-06), when seven cast helpers in
`test_support/` and four test files' own `fn cast` turned out to be one
operation with optional parts: "I can't do another backtrack", so the
process has to find these, not the owner's review.

**Out of the rename PRs from the next unit on** (the owner, 2026-12-06,
before #344's merge). #344 consolidated `decision/`, `cards/authoring/`,
`cards/fixtures/` and `test_support/`, and the gate below holds them. A unit
still to come is not consolidated in its rename PR and does not join `UNITS`:

- **The family reading was shaped by test helpers.** It roots on a method
  call to a function outside the unit, which is what a helper makes. With
  `types` in `UNITS` the check roots no family. With `engine`, it joins none
  of the `*_reads` walks `process-pr.md` names as a known copy: thirteen
  function names that two or more of `choice_dependencies.rs`,
  `triggers/binding_reads.rs`, `payment_order.rs` and `layers/board.rs` each
  define, free functions that match on a variant and call each other. A
  reading that misses the copy already known does not gate a unit's close.
- **A fold in the engine is not a sweep PR's.** A sweep PR may pass the band
  because it adds no behavior and its review is lighter (**The method, each
  PR**). A fold in the engine changes what the engine runs.
- **Where the engine's copies are read.** `plans/similar_functions.py` lists
  them, and was calibrated blind on engine code
  (`plans/references/duplicate-inventory.md`). `close_out.py` prints what a
  branch adds at every close. The whole report is read at the hygiene pass
  (`plans/spine-phase-audit.md`, **The hygiene pass at a long item's
  midpoint**), due the PR after step 9 and again at v0.5's close, and each
  fold it finds is an engine PR with the close-out's comparison behind it.
- **No unit is read again for a fold.** A fold deletes a swept name or adds
  one, and the blind read at that PR's handover reads what it adds. The cost
  is a name read on a function a later fold removes: #344's folds took the
  four units' 42 families and copies to 30.

**Why it slipped.** Every instrument the sweep ran reads one name or one
body at a time. The blind read reads a name. `similar_functions` compares
bodies two at a time, leaves out `test_support/`, and lists only pairs in
different files. #343's census keyed copies by name. The reading that would
have seen a family, the copy census, was queued in `process-pr.md` behind
the sweep. Then #343's family table wrote the twins' suffixes
(`*_answering`, `*_then_place_triggers`) down as the convention, so seven
spellings of one cast read as the layout working.

- **A unit to come: split, names, comments.** The four units' folds came
  after their names, as a catch-up.
- **The family reading**, as built in `check_parallel_bodies.py` (#344). A
  family is two or more of a unit's functions that each make one rare
  method call themselves, to a function the crate defines other than a
  method of the unit's own; rare is at most `RARE` (7) of the unit's
  functions. A copy is two functions with one body from the brace. A
  struct literal or an enum variant roots nothing, for precision: nearly
  every function builds one, so a literal's type would make families that
  say nothing, and two literals holding the same values in different
  bodies are the fresh reader's to find. Fixtures, and functions that return a
  card, are read for copies only. Test files are not gated: joined to
  `test_support/`'s families, nearly every new helper that scripts a choice
  would change one, so `--test-helpers` lists them for the test folder's
  own pass, and a helper copied word for word stays `check_test_helpers.py`'s
  (the owner's option (a), 2026-12-06).
- **Two verdicts.** *Spellings over one body*: several names, one body
  doing the work, the rest reaching it through that body. Kept by design,
  and the reading never flags one, since a spelling makes the call through
  its sibling. In the authoring words and the test helpers a second
  spelling is often the clearer one at its call site, and folding words
  obscures more than it saves (the owner). *Parallel bodies*: two or more
  members each do the work themselves. Folded where they are one
  operation. In `cards/authoring/` and `test_support/` the fold is the body
  under the words, never the words: each spelling stays and calls the one
  body. Removing a word needs the owner's yes.
- **A verdict ledger and its gate.** Every family and copy the check finds
  is folded, or has a row in `plans/parallel-bodies.md`: its unit, its
  call, its members, and why it stays (the owner, 2026-12-06: every
  flagged family a verdict). The check fails a family or copy with no row,
  a row whose members changed, a row with no reason and a row whose family
  is gone, so a body that joins a family fails the PR that writes it.
- **Calibrated with a control before it gates.** Held at #344, each control
  the tree before its fold. At 14f0f780 the three cast helpers that cast
  themselves are a family (the other four of the seven reached the cast
  through them), and `--test-helpers` adds 29 test files' casts. At
  6fa72448 `--test-helpers` lists every copy #343's review found by hand
  (**The test helpers, measured 2026-12-06**) but the `is_resumable` pair,
  whose call no `test_support/` function makes. In `cards/authoring/`,
  `check_gates_bite.py` plants a copied word and a second word calling
  `other_than`, and both are caught: its words make six calls the rule
  reads, each once today.
- **The catch-up** is #344's (**The swept units' catch-up**). `UNITS` stays
  these four folders: the gate holds what was consolidated, in the code its
  rule was calibrated on.
- **A fresh reader of the units' surface.** A general reader is given the
  unit's public signatures and doc first sentences, not the bodies, and
  lists what looks like one operation spelled twice. It checks the
  instrument's rule from where a user of the unit stands. At #344 it found
  five folds the check cannot see, each for a reason the rule names: two
  engine calls that differ (`execute_action` and `execute_actions`), card
  factories (read for copies only), a free function's call
  (`fill_library`) and an associated function's (`AbilityDef::new`), which
  root nothing, and one body split across two files. The check is the gate;
  the read was #344's, and for the units to come it is the hygiene pass's
  model pass.
- **A comparison run for each helper fold that changes what a call site runs.**
  Old and new each get the same throwaway instrument in a worktree: a dump
  of the board (`debug_without_bookkeeping`) and the event window at each
  top-level call. The test binaries that make the call run single-threaded
  in each arm, since ability ids come from one counter per process, and
  the dumps are compared call by call after every map and set literal is
  sorted, since std prints those in a per-process order. It needs a
  control, the old arm against itself, and a plant the suite does not
  catch. The owner asked whether a Lean step (an algorithm proved against
  a spec) would do this. A fold of helpers has no spec but the old code,
  so the comparison against the old code is the check that fits. A fold
  that only extracts, each call site running the same work, argues that in
  its commit instead, as each of #344's does.

### Calibrated so far, 2026-12-06 (a prototype, not kept)

- **Body length misses the control.** The first rule called a family
  parallel when two or more members made the root call in a body longer
  than a wrapper's. It filed the cast family under spellings:
  `cast_blue_instant`, `cast_paying_answering` and `cast_from_pool` each did
  the whole cast in three to six lines.
- **Direct callers catch it, and flag almost everything.** Counting the
  members that make the root call themselves, at any length, flags the cast
  family before the fold and not after. It also flags 25 of the 27 families
  in the four units after the fold (`decision/` 3 of 3, `cards/fixtures/`
  9 of 9, `test_support/` 13 of 15), so its precision is measured by
  triage before it gates.
- **`cards/authoring/` roots no family under either rule.** Its words build
  values (`Effect::Destroy { .. }`) rather than call a method, so the
  reading finds nothing to group. That silence is not a count until the
  planted control is found there; #344's is (**Calibrated with a control**).
- **The cast fold's comparison run.** Control: none of 453 calls differed,
  in 206 tests. Old against new: none. The plant, an extra {C} in the
  caster's pool at every cast: 84 tests failed, and the run flagged all 156
  tests that reached a cast, 122 of them passing.

## Order

By who reads the code: what clients see first (`decision/`, the question and
option types), then the authoring words (`cards/authoring/`), then engine
internals a subsystem at a time. The units, each a run of PRs in the order
the owner set on 2026-12-05:

1. the authoring words and test helpers (`cards/authoring/`,
   `cards/fixtures/`, `test_support/`), with `decision/`'s private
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

**The engine map's first version came next** (the owner, 2026-12-16): after
#346, `decision/`'s unit, and before the pausing design stop, while
`decision/` was fresh. It landed as #348, `plans/card-paths/cards.html`:
that folder and three recorded cards, so the owner can judge the map before
more goes into it.

**The pausing design stop sits in this order** (the owner, 2026-12-13):
after the map's first version merges, a design only
(`/design-note`), and unit 2 after it. Its direction is at the head of
`setup-architecture.md`'s "Pausing at a decision". **Moved 2026-12-17** (the
owner): the design stop is draft PR #349 and waits there for its review, and
unit 2 goes on ahead of it.

`plans/name_sweep_coverage.py` holds the map from file to unit and each
unit's state, inventories the names each has to read, and lists any file no
unit owns. The files the order above does not name sit with what they
are read beside: `cards/registry.rs`, `printings.rs`, `tokens.rs`,
`random_deck.rs`, `cards/mod.rs` and `bin/fuzz_games.rs` with the
autopilots, and `lib.rs` with the engine's top-level files.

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
  below: landed in #343 (**The test helpers, measured 2026-12-06**).
- **Each unit's files over 1,500 lines of their own code** (the owner,
  #342's review, round 2), split where the file holds more than one job: a
  split is its own PR of moved lines, read with `git diff --color-moved`.
  The unit-test move does not do this: of the 19 files outside the card
  sets over 1,500 lines on 2026-12-05, 14 stay over with their tests gone
  (`engine/resolve.rs` and `types/effects.rs` the largest).
  **After the unit's renames, never ahead of them** (the owner, 2026-12-18,
  reversing round 2's "at the unit's start"). `types/effects.rs`'s split
  was drawn as fifteen files and put to the owner before a line moved, and
  the session argued for moving first: a rename after it costs a `git mv`,
  a fold a few moved lines. The owner: "there shouldn't be any auxiliary
  constraints on the renames, everything flows from those names", and a
  type merge cannot be ruled out. Fifteen files whose names the owner has
  ruled on make a merge across two of them cost a reshuffle and a second
  ruling, which is a reason against a clearer name that is no part of the
  name: "the type of reasoning that sounds good now and bites months down
  the road". So a unit's names and shapes are settled in its files as they
  stand, and the split is the unit's last PR, drawn from the names it then
  has. What is another unit's still moves first (**The method, each PR**):
  that changes who reads the name and draws no line inside the unit.

Not taken: crashes (`expect`, `panic!`) in engine code, where the owner saw
no value, and the doc-link placeholders (held to the release cleanup,
`roadmap-v2.md`'s `names-and-hygiene-sweeps`).

## What holds each fix afterward

The sweep fixes code written before the blind read. This section is what
keeps each fix from coming undone in code written after it (the owner,
2026-12-06: "so we don't have to do another of these sweeps ever"). **This
file is not deleted while a row below is still planned**: each row ends as a
check, a lint or a named review step, and the PR that lands it says which.

| What the sweep fixes | What holds it | State |
|---|---|---|
| Names, locals, a doc comment's first sentence | `blind-reader`, run by `/pr-handover`, `/design-note` and `/review-round` | exists |
| Test helpers copied between test files | a check over `mtgsim/tests`: no helper body in two files, and no helper named for a `test_support` function or an authoring word | exists: `check_test_helpers.py`, #343 |
| One operation done by parallel bodies | in the four units #344 consolidated, the family reading as a check, each family's verdict in `plans/parallel-bodies.md` (**Consolidation, the four swept units**); in the rest, `similar_functions.py`, printed for a branch at every close and read whole at the hygiene pass | exists: `check_parallel_bodies.py`, #344; `close_out.py` |
| CR citations | a check that each cited rule is in `tmnt.txt`; #342's pairing script, committed; a reader over a PR's new citations at `/pr-handover` | planned; the check has nothing to fix in either crate (0 of 8,653 citations, 2026-12-06) |
| Functions with one caller | a `/pr-handover` step listing the ones a PR adds, from `clippy::single_call_fn` over its files (224 in the library, too many of them right for a lint) | planned |
| Public functions no other file names | `name_sweep_coverage.py`'s inventory kept as a check, where the sweep's close would delete it | planned, the last sweep PR |
| Files over 1,500 lines of their own code | a ceiling in `check_module_layout.py`, the files still to split listed until each split lands | exists: `check_module_layout.py`'s `STILL_TO_SPLIT`, landed in unit 2's first PR, #350, with 13 files listed, `types/effects.rs` among them until its split, the unit's last PR (#344 split `decision/ask.rs` without it) |
| Log, trace and scenario text a rename moves | each such word written out where it is printed, so no `{:?}` on a type's name reaches a line; then `clippy::use_debug` on those modules | planned, with the units that own the writers |
| Comments that name a plans doc | **Comments never name plans**, below | planned, `types/effects.rs`'s rename PR |
| Words the owner settled (`paying_for` beside `mana_source`, first) | open: where one is recorded is decided with the first word settled (**Before `types/effects.rs`'s renames**). The plan was a `plans/glossary.md` entry each, read by `owner-review`'s naming check | planned |
| Invented cards named for printed ones | a check of fixture and test card names against Scryfall's list of names, fetched by `check_rulings.py --fetch` | planned (found at the test-helper PRs' design stop) |
| Unit tests inline in their module | `check_module_layout.py`, with the unit-test move | queued in `process-pr.md` |
| Code in a file or folder whose job it does not do | `owner-review`'s check that new code sits where its job is, run by `/pr-handover` | exists |

### Comments never name plans

Plans name code; code never names plans (`engineering-practices.md#comments`,
the owner, 2026-12-06), so the rewrite of `plans/` after v1 touches no
source. Counted that day by a script that was not kept: 1,572 comment lines
name a plans doc, a section, an item, a decision, a phase code or a PR. In
1,048 the pointer is a tail (in parentheses, after an arrow, a "See"
sentence) and the sentence stands without it. In 524 it is the sentence's
noun ("item 33's restricted units") and the sentence is reworded.

Pointer lines by unit, with those to reword: `decision/` 30 (13); the
authoring words and test helpers 48 (18); `types/effects.rs` 38 (10); the
rest of `types/` 107 (27); events, objects and oracle 91 (16); game state
109 (31); layers 98 (25); the engine 271 (73); display words, scenario, the
registry and the autopilots 111 (34); the dev GUI 52 (2). Outside the sweep:
the card sets 135 (74) and the test files 482 (201).

- **Each unit's PR carries a comments commit.** The tails are deleted by a
  counted sweep (`plans/replace_exact.py`) and the rest reworded by the
  session that has read the files. The same commit splits the unit's first
  doc paragraphs after their first sentence and puts its loose identifiers
  in backticks; `clippy::too_long_first_doc_paragraph` and
  `clippy::doc_markdown` list them, 233 and 95 in the library.
- **The two units already swept are not read again.** What they lacked was
  mechanical, and it landed in #344 (**The swept units' catch-up, measured
  2026-12-06**).
- **The card sets go with the registry's unit.** The test files go with
  the move of the test folder into one program per subsystem
  (`process-pr.md`, the owner, 2026-12-06), which reads each of them whole.
- **The check** joins the family with the next unit's PR. It holds a list
  of the folders swept and refuses a pointer in a comment under one,
  `Cargo.toml`'s and `clippy.toml`'s comments included; the list becomes the
  whole tree with the last unit. Until a folder is on the list,
  `owner-review`'s comments check holds the rule for the lines a PR adds.
- About one more PR's worth of lines across the units, most of it the
  engine's, estimated from the counts above.

### Lints

Raised 2026-12-06 with no site, in both crates' `[lints.clippy]` tables:
`dbg_macro`, `todo`, `unimplemented`, and in the engine `allow_attributes`
(the dev GUI's tests hold six `#[allow(dead_code)]` on shared support, where
`#[expect]` cannot stand). `#![forbid(unsafe_code)]` is on both libraries. A
plant of each failed the clippy step.

Raised by the unit that owns the sites, once it has fixed them (the
library's counts that day):

- `used_underscore_binding`, 36: 35 are `_ctx` in `engine/resolve.rs`, which
  is used.
- `print_stderr` and `print_stdout` on the library, 2 and 6.
- `let_underscore_must_use`, 2: the trace writer drops a write's error.
- `enum_glob_use` and `wildcard_imports`, 8.
- `cast_sign_loss`, 14: 12 are guarded on the line or just above it,
  `engine/sba.rs`'s lethal-damage test was not traced, and the cleanup
  step's `max_hand_size as usize` is unguarded on an `i32` that only setup
  writes today.

Reading lists for a unit, never gates: `single_call_fn` (224),
`wildcard_enum_match_arm` (229, the `_ =>` arms that swallow a variant the
route adds later), `too_long_first_doc_paragraph` and `doc_markdown`. Not
taken: `use_self`, which writes `Self::Draw` where a search looks for
`Effect::Draw`; `must_use_candidate`; `missing_docs`; and a lint on
single-letter names, which the blind read covers.
`unused_crate_dependencies` reported nothing where 95 test files never name
`rand`, so its silence is not a count, and it was not raised.

### Rustfmt

Decided 2026-12-06: one reformat of both crates, a PR of its own right after
the last rename PR, so that no rename commit carries reflow hunks. The
reformat commit's hash goes in `.git-blame-ignore-revs` in a second commit
of that PR, which merges with a merge commit so the hash holds. GitHub's
blame view reads the file, and a clone sets `blame.ignoreRevsFile` once.
CI's step is then `cargo fmt --check`. Measured that day: 406 files and
9,947 hunks at the default settings; the engine alone 381 and 9,161, or 356
and 4,678 with `max_width = 120` and `use_small_heuristics = "Max"`, or 370
and 7,372 with the width alone. **The width is 120** (the owner,
2026-12-06); whether `use_small_heuristics = "Max"` goes with it is settled
at that PR.

### The reader's context

A `blind-reader` call started with `CLAUDE.md`, the memory index and every
MCP tool in its context: five names cost 125,406 tokens with no tool use
(2026-12-05). That is the floor per call the pilot measured, and it is why
the method batches. From 2026-12-06 the agent's file sets `omitClaudeMd`
and disallows `mcp__*`. Measured that day at the test-helper PRs' design
stop, in a session started before the change, so the edit reaches a running
session: a call reading 27 names cost 13,200 tokens, and six calls reading
one name each cost 9,507 to 9,589. The floor is about 9,500 a call and a
name adds about 140, so one candidate a call replaces the batch, which the
pilot's last finding asks for. Without `CLAUDE.md` the reader meets the
project's own words cold: every candidate built on "the save" or the audit
read low at that stop, where the plain words beside them read medium.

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

## The two swept units, rechecked 2026-12-06 (#343's build review, round 3)

The owner asked whether the `decision/` and authoring passes hold, once
#343's copy census turned out to key on names. Each claim, by what
measured it:

- **No copy claim was made.** Neither #341 nor #342 counted copies; the
  name-keyed census was #343's alone.
- **Every public name read, every doc first sentence read, every file in a
  unit, every CR citation paired with its rule.** Inventories by parsing
  declarations and paths (`name_sweep_coverage.py`) and a regex over
  citations, none of them by matching one name against another.
- **No dead public function in the authoring unit.** #342 recorded no
  instrument. Rechecked by the compiler: every `pub fn` in `decision/`,
  `cards/authoring/`, `cards/fixtures/` and `test_support/` (576) renamed
  at its definition in a throwaway worktree, each restored when a build of
  both crates named it, until both built. Left uncalled: the planted
  control and `and_becomes_color`, the vocabulary #342 kept. The probe can
  keep a dead function whose name an unrelated error happens to contain; it
  cannot call a used one dead. Private functions are rustc's `dead_code`,
  under the zero-warnings bar.
- **The blind reads.** Their snippets were not kept, and #343's round 3
  showed a neighboring line can hand the reader a name's subject
  (`lines_the_answer_says_under`, high with `let answer = why(…)` above
  it, low without). A sample of 30 public names from the two units, seeded
  draw, each shown as one bare call line: 6 read low. `chooses_modes`, kept
  by the owner. Three fixtures (`chosen_champion`, `exiled_ancestor`,
  `immortal_coils_state_trigger`), whose name says which card and not what
  it does, which a call cannot show. And two whose subject noun names
  nothing: `not_asked_lines` ("lines of what") and
  `ask_select_recipients` ("recipients of what"), the class the owner
  caught at #343. Two of 30 puts that class somewhere from about 1% to
  22% of the units' names. The sample cannot narrow it further.

## The test helpers, measured 2026-12-06 (#343)

- **Counted.** At the design stop, a census of `mtgsim/tests`, helpers
  under an attribute or nested in a function included, found 276 bodies
  copied word for word (81 names in 82 files), 232 near-copies under 64
  names, 21 helpers named for an authoring word and 6 for a `test_support`
  function. At the close, none of any among helpers sharing a name, and
  `check_test_helpers.py` holds the copies and the names. The census keyed
  copies and near-copies alike by name, so it never saw one under another
  name. The pre-review found two that stay, each kept for a reason the PR
  records (cv2a's `worms_of_the_earth`, a printed card's, beside
  `lands_cant_enter`; tr5g's `creature_with_trigger`, which takes a whole
  `TriggerDef`, beside `watcher`). At build review, round 2, a probe of
  shared line runs across helpers of any name, triaged by hand from the
  strongest down, found more. Word for word: su8's `lines` and tr6's
  `why_lines` (folded; the gate caught tr6's once the lookup was shared),
  and re4's `entered` (`entered_since`, a parameter renamed, which the
  gate's exact comparison misses). Near-copies of a `test_support` helper:
  su7's `question_lines` (folded), rd's `bolt`, tr4b's `saprolings`, and
  pay-as-an-effect's `pool_of` and tr3c's `cast_and_resolve`
  (`cast_from_pool`'s pool reset). And four pairs across two test files:
  `is_resumable`/`resumable`, `activate_at`/`thaumaturgist_at`,
  `resolve_at_player`/`resolve_spell_at`, and
  `stage_spell_with`/`stack_object_with`. The seed pin in three counting
  tests was the same miss inside test bodies (folded at round 1). The probe
  listed 356 pairs, most of them card builders sharing builder calls;
  `similar_functions` reading `mtgsim/tests` (`process-pr.md`) is the
  instrument that counts them.
- **Read.** 13 `blind-reader` calls through the design stop, at the cost
  **The reader's context** records. Every name in the design stop's table
  read medium or better, except two the owner chose
  (`game_with_audit_enabled`, `record_the_game`), where every candidate
  built on the project's own words read low. At the handover, the 102
  names the PR adds or renames, in three calls: four renamed and two first
  sentences rewritten, and `why_says`, low under five names, went to the
  owner, who split it: a lookup, `engine_reasoning_in_section` (the owner's pick, shown in context), and
  each test's own `.contains`.
- **Lines.** 6,010 inserted and 8,644 deleted in 148 files, 5,776 and 8,609
  of them Rust. The split, moved only, is 1,469 and 1,426 of that. Without
  it, 4,541 inserted against about 3,500 estimated (1.3×), and 7,218
  deleted against about 5,000 (1.4×). The near-copies were most of the
  difference: 2,638 and 4,711 in their one commit.
- **What the suite decided.** Where a merge changed what a test does, the
  suite judged it. `steal` first absorbed its callers' state-based check,
  which four tr4d tests read past, so that is a twin,
  `steal_then_place_triggers`. One tr5h test counts the card still in its
  caster's hand, so tr5h keeps its own copy, named for it. And the uncast
  resolvers first read a card's first ability, which missed Hallowed
  Moonlight's draw until re4's test of it failed.

## The swept units' catch-up, measured 2026-12-06 (#344)

Each commit's message holds its table; the counts, by what measured them:

- **`decision/ask.rs`'s split.** 2,532 lines and six jobs became eight
  files by when the question is asked, plus the test module, moved whole.
  Moves only, read with `--color-moved`.
- **The comment debt**, by `clippy::too_long_first_doc_paragraph`,
  `clippy::doc_markdown` and `clippy::wildcard_enum_match_arm` as `-W`
  flags, with and without `test-support`, and a grep for plans pointers,
  every match edited. Pointer lines 103 in 24 files, where #343's close
  counted 78; a dozen of the difference are route rows in backticks,
  which that count missed. First paragraphs 100 (84 counted then). Loose
  identifiers 19. Catch-all arms 24, of which 23 stay as a real
  "everything else" and one is written out by variant. 16 `ATOM-` ids in
  prose stay: they are the spec database's keys.
- **The nine copies** #343's round 2 found: four folded into a helper that
  existed, five became shared helpers. `check_test_helpers.py` finds none.
  Two of the folds change the board a call builds, and each changes no
  assertion, argued here, not run (the pre-review asked which):
  - The resolve copies in re8, rh1 and instead_keeps_the_act put the
    spell's card in its caster's graveyard; `resolve_uncast_on_the_stack`
    makes it a stack object in no zone's list. Every graveyard those files
    read is player 1's, and the two re8 tests whose caster is player 1 read
    a `contains` and a hand, never a count. rh1 reads the moved card's
    zone, the triggers counted and its move's cause, which is the
    resolution's source and controller either way, and none of its
    watchers watches where the spell is. The effect is the one spell
    ability's either way: `spell_effect` and `abilities[0].effect` agree on
    Mind Rot and Diabolic Edict.
  - re6's and re7's stack placements go through `create_in_zone`, which is
    `add_object` and `stack.push` plus CR 113.6's registration of what
    functions on the stack. No placed card has such an ability (Stunning
    Reversal, a draw spell built in the test, a bare fixture), and the
    targets, read before the push rather than after, are players and
    permanents the push does not touch.
- **Two renames** (`not_asked_log_lines`, `steal_with_ray_of_command`),
  the owner's picks; `ask_select_recipients` kept.
- **The cast fold**: seven helpers and four test files' casts became
  `cast(card)` and its parts, 193 calls in 22 test files, with the comparison
  run in **Calibrated so far** behind it. The seven words went with the
  owner's yes: the owner asked for one cast with its parts optional in
  their place, `bolt_at`'s among them, and picked its words (#344). A cast that names no pool pays from the pool as the
  board has it (the pre-review, #344).
- **The family reading**, by `check_parallel_bodies.py`: 42 families and
  copies in the four units before the rest of the folds, 30 after, each a
  row in `parallel-bodies.md`. Folded in `decision/`: the X value's forced
  answer (`number_unless_forced`) and the validators' count and log
  (`count_and_log`). In `test_support/`: resolving an effect, placing
  triggers, resolving the top object, a permanent's entry, a card created
  off the battlefield, the turn walks, the stack placements and nine
  smaller pairs, each named in its commit. Kept: the forced answers of
  five question shapes (one row), the validators' trace records (four),
  three groups of authoring words that each print one literal or one set,
  nineteen families of distinct operations that share one call (one in
  `decision/`, eighteen in `test_support/`), and three `DecisionProvider`
  methods each implementation writes.
- **The fresh reader**, a `general-purpose` agent given the three units'
  public signatures and first doc sentences (506 functions) and no code:
  25 groups. Nine were folds this PR had made, eleven are spellings over
  one body or different operations, and five were new folds: `destroy_directly`
  through `destroy_all_directly`, `replacement_enchantment` through
  `enchantment_with`, the textless abilities through their authoring
  words, every library filled by one loop, and `number_unless_forced`
  moved beside the X asker it calls.
- **The test folder's reading list**: `--test-helpers` lists 305 helpers
  in 107 test files, across 41 of `test_support/`'s families, for the test
  folder's own pass.

## Raised in review, waiting for the sweep

- **`ending_if_secret_or_for_another_player`, open with the owner**
  (2026-12-16: it "makes no sense to me"). In `words/display.rs`, it returns
  what ten prompts add to their end: ", secretly", ", answering for Player 2",
  or nothing. #346 merged with the name. Two shapes were shown and neither
  picked: one function that takes the whole prompt and returns it with the
  note, `mark_if_secret_or_for_another_player` (read blind at medium, right),
  or two small ones, `secretly_if` (medium) and `for_whom_unless` (low).
- **A word ruled in one unit and still written in others is not listed
  here.** `plans/name_sweep_classes.py` holds each in `RULED_WORDS` with
  its ruling, and `--to-come -v` lists every identifier that still holds
  one, so the list cannot fall behind the tree. The first two, both from
  `decision/`'s whole read, page 5: `Lki` in a `CamelCase` name, which is
  `LKI`, and `part` where one cost of a total cost is meant, which is a
  component.
- **`Next` and `fn next`, for `state/`'s unit** (the owner, on `decision/`'s
  whole read, page 2, 2026-12-12: "far too generic for me to understand
  what it does"). In `state/decision_log/replay.rs`, on the provider that
  answers from a recorded log, it says where one question's answer comes
  from: the log's next line, the engine where one answer is legal and no
  line records it, or the providers that play on once the log is spent.
  Candidates the owner saw and set aside until the unit: `AnswerSource`
  with `answer_source`, and `AnswerComesFrom` with
  `where_answer_comes_from`, both read medium blind. The field `next`, the
  place of the next unanswered line, and the variant `Seats`, which neither
  blind reader could place, are the unit's too.
- **A question written whole to name its variant, for `test_support/`'s
  unit** (the census's filler flag, 2026-12-11). Tests write
  `ChoiceMetadata::non_secret(ObjectId::UNASSIGNED, 0)` for seven choose
  questions, 41 times of 66, and no code writes it. `ScriptedDecisionProvider`
  matches a question by its variant and reads no field, so a test that
  scripts an answer must make up the rest of the question. The unit that
  reshapes the scripted provider decides what a script names instead.
- **`EffectRecipient::Choose`, for `types/effects.rs`'s unit** (found
  splitting `SelectRecipients`, 2026-12-11). No card writes the variant and
  no question carries it now. One site builds it, `pick_objects`' caller in
  `engine/resolve.rs`, to word an error, and every other mention is a match
  arm that refuses it. `codebase-state.md` item 434 owns removing it; the
  unit decides whether its renames wait for that.
- **`TriggerTier`'s word, for `types/triggers.rs`'s unit** (the blind read
  of `decision/`'s settled names, 2026-12-11). The reader on the field
  `trigger_tier`: "'tier' is not a CR term and its meaning is not shown".
  CR 603.3b's own words are "a two-part process", "First" and "Second".
  The field follows its type's word, so the type's unit rules on both.
- **The `_id` suffix, one rule for the whole tree** (the owner, #346's word
  page, 2026-12-11). On `AssignCombatDamage { attacker_id }` the session
  proposed dropping the suffix to match the rest of `decision/`. The owner
  leaned the other way, "the unsuffixed `attacker` could be the entire
  object, we need to make it clear we're passing an identifier/reference to
  the object", and then ruled that the field stays and the suffix is decided
  once for the tree. Counted that day from the declarations of `ObjectId`
  and `PlayerId` fields and parameters, locals not counted: `mtgsim/src` has
  1,277, of which 230 are the bare `id`; of the 1,047 named for a role, 934
  have no suffix (`player` 267, `source` 157, `controller` 102, `object` 78)
  and 113 have one (`player_id` 55, `source_id` 19, `object_id` 13).
  `mtgsim/tests` has 460 without and 57 with, `devgui/src` 60 and 8, and
  `decision/` 155 and 8. A whole object is a field or a parameter 15 times.
  It is a row of its own: the rule goes to the owner with both costs before
  any unit renames an id either way.
  **A second axis, the owner's on page 6's number 288 (2026-12-13):** a
  suffix can also say *which* id. `ReplacementEffectFrom::StaticAbility`'s
  `ability` holds an `AbilityId` with its grant dropped, an ability's
  definition, where `ability` elsewhere holds one instance's id, and the
  type is the same for both. That field needs `_definition` whatever the
  tree decides about `_id`.
- **`GameState::granted_by` is not a question's** (the placement read of
  `decision/`, 2026-12-16). It finds the object whose effect gave an ability
  to the object that has it, by looking the ability's row up in the
  continuous effects. It sits in `decision/question.rs` beside its two
  callers. The layers' unit owns the store it reads and `oracle/`'s the
  read-only queries, so the first of the two to be swept places it.
  `index_and_text_of_effective_ability`, which reads an object's effective
  abilities and which `engine/resolve.rs` also calls, goes with it.
- **`most_each_mana_type_can_pay_to_generic` asks nobody anything** (the
  same read). It is arithmetic on a mana cost and the mana in a pool, in
  `decision/ask/casting.rs`, and `words/why.rs` uses it too. Both readers
  gave it `oracle/mana_supply.rs`, whose doc says it answers whether a
  payment exists and never which, so a method on `ManaCost` in
  `types/mana.rs` is the other home. The rest of `types/` is swept before
  `oracle/`, so that unit places it.
- **`ability_words`, for `words/`'s unit** (the owner, 2026-12-15, on
  `ability_words(game, *number_and_text, *granted_by)`: "I don't know what
  the non-`game` arguments are or what they do"). It writes the ability's
  text and, when an effect gave it, ", granted by" and the granter's name.
  Three functions in `words/` have the name, in `display.rs`,
  `what_happened.rs` and `why.rs`, each taking different things.
- **A field named `counter` that holds a `CounterType` is `counter_type`**
  (the owner, page 6's number 293: "we're repeating ourselves with the
  plain `counter`"). Applied in `decision/`. Waiting in their units,
  among others: `EntryCounters::counter` (`types/replacement.rs`), the
  counter actions' fields (`engine/actions.rs`) and the authoring words'
  `counter` parameters. Not in `RULED_WORDS`, since the word is right in
  every other name.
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
- **The test helpers' layout** (the owner, #342's design stop, 2026-12-05):
  landed in #343. `test_support/` is a folder of twelve files that
  `mod.rs` re-exports, and its module doc's table names each family and
  what the engine sees of it. A test file's helper that performs an
  authoring word's action is `<word>_directly`.
- **What a card's walk showed** (the owner, 2026-12-16, reading the first
  Lightning Bolt page of `plans/card_paths.py`). Each waits for the unit that
  reads its file.
  - *Unit 5, `ObjectTable` and what it promises.* "Why does
    `ObjectTable::iter` care about ID order, the battlefield is an unordered
    set." The session's first answer, that choices and logs would come out
    differently, is a client's reason, and the standing rule strikes those.
    What is left: nothing sorts, since the order falls out of filing by id;
    the one place found where the order reaches the game itself is a graveyard
    several cards enter at once, whose owner CR 404.3 lets arrange them and
    whom nothing asks yet (`ATOM-404.3-001`, `-002`). Nobody has looked for
    others. So the unit's first page asks what
    the docs of `ObjectTable` and `ObjectId` should promise: one order in
    every process, or id order as they say now.
  - *Unit 3, `ObjectId::from_table_slot`'s `raw`.* "What is the `raw` value
    being passed here and why?" The parameter names neither the slot nor the
    id's number.
  - *Unit 7, `check_state_based_actions`.* One function of about 390 lines
    holds every state-based action's check, so it is the one large part of the
    walk the page can't break down, and it walks the battlefield eight times a
    check. Splitting it is a question of shape; its cost is measured before
    anyone calls it one.
  - *`decision/`, with the next PR that edits `question.rs`.* The section
    comments inside `enum Question` no longer sort it: 22 of the 48 questions
    are under "Triggered abilities (CR 603.3b)", votes, colors and piles among
    them. The page's tab groups them by the file of `ask/` that puts each
    together, which needs no comment. (Found building the tab, not by the
    owner.)
  - *When a unit lands*, `python plans/card_paths.py --write` refreshes the
    committed page, so its line about whether a file has been read is true.
- **What `types/effects.rs`'s placement read left for later units**
  (2026-12-17, two readers on the sheet and each checked in the code). Each
  does another unit's job from this unit's file, and moving it is a reroute
  for the PR that reads where it goes.
  - *Unit 4 or 7, `ObjectSet::named_objects`.* The one function of the file
    that reads the board: it takes the game and finds what its source is
    attached to through `oracle::board::host_of`. Whether it belongs with
    the oracle's board reads or with `engine/object_filter.rs` is for
    whichever is read first.
  - *Unit 4, `TokenDef::card_data` and `effective_name`.* They build a
    `CardData` through `objects::card_data::CardDataBuilder`, which is
    `objects/`'s work.
  - *Unit 6, `TypeChange::modifications` and
    `CharacteristicEdit::modifications`.* They return the layer system's
    `EffectModification`, so `types/` names an engine type to say how the
    layers apply one of its words.
  - *Unit 8, `CounterType::name` and `named`.* A table of printed spellings,
    read by the dev GUI and the scenario format, in `types/counters.rs`
    since the move. `named` has the body of `RecordKind::named` in
    `state/trace.rs`, a variant found by its `name` over `ALL`, which the
    close-out's copies read listed once the function was in a new file.
  - *Unit 3, `CounterType`'s path.* 114 files name it as
    `types::effects::CounterType`, 108 in a `use` line and 6 only inline, and
    24 of them are set files (`a38d5d9f`'s message says 107, a miscount).
    `types/effects.rs` re-exports it until those are swept to
    `types::counters`.
  - *Unit 3, `types/counters.rs`'s comments.* They moved as written: one
    names `CLAUDE.md`, one a phase code ("RB's census"), and four say what
    is "not built yet" or "today". **Comments never name plans** homes that
    fix in `types/effects.rs`'s rename PR, and these lines have left that
    file, so they are unit 3's.
  - *The ceiling does not hold a listed file* (the pre-review of unit 2's
    first PR). A file on `STILL_TO_SPLIT` fails only when it drops to the
    ceiling, so the 13 listed, from 1,531 lines to 4,544, can grow. Whether
    a listed file is also held at the size it was listed at is the owner's.
  - *Unit 3, `KeywordAction`.* Nothing outside `types/keyword_actions.rs`
    names it (the mirrors table), so that unit deletes it.
  - *Unit 5, `KeptChoice` is public.* It and its two fields are `pub` and
    one file names them, `state/kept_choices.rs`, where it sits since the
    move.
