# Pausing at a decision: a primer

> **What this is.** An explainer for a reader who has not held the whole
> design in their head: what "pausing", "forking", "anchor" and "coroutine"
> mean in this engine, and why the design chose what it chose. Written
> 2026-11-26 from a fresh read of the design and the code.
>
> **Authority.** None. The design is
> `setup-architecture.md#7e-pausing-at-a-decision`, and where this page
> disagrees with it, this page is wrong. Every measurement below is that
> section's, dated 2026-11-01, quoted so the argument can be followed, and is
> not re-measured here.

## The short version

Today the engine runs a game from start to finish and *calls the player*
whenever a rule needs a choice. Three future customers need the opposite: a
game that stops at a question, hands the question to whoever is driving, and
continues when it is given an answer. That is **pausing**. One of those
customers, an AI search, also needs to **fork**: copy the game at a question
and try a different answer in each copy.

The design keeps the engine's code exactly as it is. It pauses by running the
game on a stack of its own (a thread first, a coroutine later). It forks by
copying the game at the last moment where nothing was half-done (an
**anchor**) and replaying the answers given since. One rule falls out of that
for all new engine code, and one test checks it.

## 1. How the engine asks a question today

A player, a bot, a script and the dev GUI's window are all the same thing to
the engine: a `DecisionProvider` (`mtgsim/src/decision/provider.rs`), an
object with four methods (`pick_n`, `pick_number`, `allocate`,
`choose_ordering`). `Game::run` is handed one and plays the whole game. When a
rule needs a choice, the rules code calls a function in `decision/ask.rs`,
which calls the provider's method and **waits for it to return**.

So at the moment a question is open, the program looks like this:

```
Game::run
└─ a turn, a step, a priority round
   └─ cast_spell                  CR 601.2a to 601.2i, top to bottom
      └─ ask for the spell's targets
         └─ provider.pick_n(...)  ← the engine is stopped here, mid-function
```

The engine is the caller and the player is a function it calls. The design
calls this **"the engine drives"**. It is the simplest shape there is, and it
is why `cast_spell` can read like the rule it implements. For a random bot or
a script, which answer at once, nothing more is needed.

## 2. Who needs something else

| Customer | What it needs | Why "the engine drives" does not give it |
|---|---|---|
| A person, at a GUI or over a network | A game that waits minutes for an answer | The engine sits blocked inside `pick_n` the whole time, so each game needs a thread of its own to block. The dev GUI does exactly this today (`GuiSeat` in `devgui/src/bridge.rs`) |
| Many AI games at once | Thousands of games advanced a step at a time on a few threads, so their questions can be answered in batches | One thread per game does not scale to thousands |
| A search (the family MCTS belongs to) | "What happens if I answer A? And B?", which means copying the game *at the question* and playing each copy on | See section 3: a game stopped mid-function cannot simply be copied |

All three want the client to drive instead:

```
let mut progress = paused_game.start();
loop {
    match progress {
        Asking(question) => progress = paused_game.answer(choose(question)),
        Ended(result)    => break,
        Halted(why)      => break,
    }
}
```

A game that can be used this way is a **paused game**. None of v0.5 needs
one: the dev GUI already has its thread, and a save reloads by replaying its
decision log.

## 3. The catch: where the engine keeps its place

While a question is open, what the engine knows is in two places.

- **`GameState`**: the board, the zones, the stack, life totals. Plain data.
  Copying it is cheap and is how a game is forked.
- **The call stack**: the local variables of every function that is in the
  middle of running. Which step of the cast comes next, which costs were
  announced, which replacement effects have already applied to this event.
  The design calls this **in-flight state**.

The design's example: you cast Lightning Bolt. The engine moves it to the
stack, asks about an alternative cost, then asks for a target. While it waits
for the target, `GameState` shows a Bolt on the stack that nothing describes
yet. Everything about the cast in progress is in `cast_spell`'s local
variables. Copy `GameState` at that instant and you get a board nobody can
continue: a spell on the stack that no code is in the middle of casting.

There are two ways out.

1. **Move everything in flight into `GameState`.** Then a copy at any
   question is complete. But every function that can lead to a question has
   to be rewritten as a series of resumable steps that save and restore their
   own variables. This is the **explicit state machine**, the design's
   option D.
2. **Leave the stack alone**, and find other ways to pause and to fork. This
   is what the design took (its option B).

## 4. Pausing without a rewrite: threads and coroutines

If the engine's stack must stay, then pausing means *setting that stack aside
while someone else runs*, and picking it up again later.

**A thread** is the operating system's way to do that. The game runs on its
own thread. When it needs an answer, a small provider hands the question to
the client's thread and blocks. The client answers, and the game's thread
wakes and continues from inside `pick_n` as if nothing had happened. From the
client's side the game "returned a question". The first build of the paused
game works this way, with nothing but the standard library.

Its cost is the switch between threads, which goes through the operating
system. The design measured it at 1.1 to 1.7 microseconds per question on
Windows and 12 to 13 on a Linux virtual machine, against about 65
microseconds of engine work per decision in a Commander game. It is also one
operating-system thread per game: fine for a GUI, poor for thousands of games.

**A coroutine** is the same idea without the operating system. It is a
function that can stop in the middle, hand control back to whoever started
it, and later continue from the line where it stopped, with all its local
variables intact. Switching is an ordinary jump inside one thread: tens of
nanoseconds, the same on every machine, and thousands of them fit on one
thread. Two kinds exist.

- **Stackful**: the coroutine has a small call stack of its own, so a
  function many calls deep can pause. That is what this engine needs, because
  questions are asked deep inside the rules code. Rust's standard library
  does not have them. Getting one means a small dependency, or a little
  platform-specific code with `unsafe` at the switch.
- **Stackless**: Rust's built-in `async`. The compiler turns each function
  into a small state machine, which is option D written by the compiler. It
  requires marking every function between the turn loop and a question as
  `async`, which is why the project set it aside (`codebase-state.md`
  item 140, the item that weighs the ways to suspend a game).

So the plan is: a thread now, because it is simple and needs nothing new; a
stackful coroutine later, chosen by a small experiment (item 140's "spike")
when the AI harness is built.

## 5. Forking: an anchor, a copy and a replay

A paused game's stack cannot be copied, whether it is a thread's or a
coroutine's. So a fork cannot be "copy everything where it stands". The
design's answer has three parts.

**An anchor** is a moment when nothing is in flight: the call stack holds
nothing that matters, so `GameState` alone is the whole game. In this engine
that is a priority prompt asked for the first time in its window. A player is
about to receive priority, so no cast is half-announced and no event is
half-decided. A copy taken at an anchor can be played on by itself.

**The paused game remembers** a copy of `GameState` from the last anchor (a
copy costs under two microseconds, because copies share most of their
storage: `clone-architecture.md`), and the answers given since then.

**To fork at any question**, copy the anchor's state, run it forward, and
feed it the same answers. Because the engine is deterministic, it arrives at
exactly the same question, now with a fresh stack of its own. Give that copy
a different answer and it is an independent game.

```
anchor ── a1 ── a2 ── a3 ──▶ question Q      the original, paused
  │
  └ copy ─ a1 ── a2 ── a3 ──▶ question Q      the fork: answer it differently
```

At an anchor a fork is just the copy. Elsewhere it is the copy plus a replay
of, on average, about three answers. The design measured that replay at 35 to
79 microseconds, roughly the cost of one decision.

**Why not use replay for everything**, and skip threads and coroutines? That
is the design's option C: after every answer, re-run from the last anchor to
the next question. It was measured at 71 to 83 percent more engine time per
game. Replay is cheap for an occasional fork and too slow for every step.

## 6. The rule this puts on new engine code

This is the part that matters day to day. "Copy at the anchor and replay the
answers" only reproduces the game exactly if three things hold for every
question the engine ever asks. They are the design's decision 3, and
`CLAUDE.md` carries the third as an invariant.

1. **Every question goes through `decision::ask`.** One door, so the paused
   game can hand every question out, and record every answer, in one place.
2. **An answer is recorded as what was chosen, not its position in a list.**
   "This Bridge from Below trigger", not "the second option". A replayed
   answer can then be matched even if the list is built in another order.
3. **What a question offers depends only on `GameState` and the answers
   since the last anchor.** Local variables are fine while a cast or an event
   is in progress. What is not allowed is keeping something off `GameState`
   *past the next anchor*, because the copy taken there would not have it.

The engine's determinism rules (no hash-map order where it can be observed,
no randomness from outside `GameState`) are the other half: a replay that
could take a different path would not be a replay.

**The check is the fork test.** It forks a seeded game at its decisions,
plays each fork with the original's answers, and requires the fork's event
log to match the original's exactly. `mtgsim/tests/priority_fork_test.rs`
does this today at the start of each priority round, the only place the
engine can resume from now. The roadmap row `fork-test-at-every-decision`
widens it to every decision. Until then, a new kind of question that breaks
rule 3 fails nothing.

## 7. The four options, side by side

| | What it is | Engine code | A fork | Many games per thread | Verdict in the design |
|---|---|---|---|---|---|
| A | As today: the engine drives, each client brings a thread | unchanged | only at an anchor | no | each client rewrites the same bridge |
| B | The engine ships a paused game that keeps its stack: a thread, later a coroutine | unchanged, plus one new module | anywhere: a copy, plus a short replay away from an anchor | with the coroutine | **taken** |
| C | No kept stack: replay from the anchor after every answer | unchanged | anywhere | yes | measured too slow to step a game |
| D | Explicit state machine: all in-flight state on `GameState` | about 150 functions rewritten as resumable steps | anywhere, one copy | yes | a rewrite of the code every card resolves through, paid again by every later kind of question |

B and D look the same to a client: start, read the question, answer, fork.
They differ only in how the engine keeps its place while it waits, which is
why moving from B to D later stays possible. The design names the one
workload that would make B the wrong call: a search that spends most of its
time forking at questions away from anchors, with no playing-on in between.
There each fork costs about two decisions of engine time where D's costs one.

## 8. Would a perfect world pick D?

The owner's question, twice now: is B a way to avoid doing it properly?

**B and D are one program in two notations.** The rules are procedures with
pauses in them: cast a spell (CR 601.2a to 601.2i), stopping several times to
ask. A procedure that pauses is what a coroutine *is*. An explicit state
machine is the same procedure with the pausing written out by hand: every
local variable becomes a field, every "wait here" becomes a named state, and
every nested procedure becomes a frame on a stack kept in `GameState`. B
leaves the engine's place in a stack the machine manages. D writes that
place down as data.

**What D's notation buys.** The engine's place is data, so it can be copied
(a fork anywhere, for the price of a copy), written to disk in the middle of
a cast, read by a debugging tool, hashed and compared. Nothing needs a
thread, a coroutine or `unsafe`, and the engine runs anywhere, a browser's
one thread included.

**What it costs.** `cast_spell` reads 601.2a to 601.2i from top to bottom
today, each step under a comment naming its rule. Under D it is a `match`
over a step, each arm restoring its variables, doing a little, and saving
them again. The rule's order is then spread across the transitions. Machines
written by hand are also where two kinds of bug live that a compiler cannot
see: a variable that was not saved, and a resume at the wrong step. And every
later kind of question is written as states and transitions, where under B it
is one call.

**So a perfect world wants D's properties with B's source code**: procedures
written straight down, and the engine's place kept as data without anyone
writing it by hand. Two things would give that.

- **A compiler that turns straight-line code into a state machine that can
  be copied and saved.** Stable Rust's `async` does the first half only: the
  machines it builds can be neither. Nightly Rust's coroutines can be
  copied, though not saved (section 10).
- **An engine that interprets its procedures from data**, so the
  interpreter's own stack is the data. The engine already works this way for
  card effects, which are trees that `resolve.rs` walks. It does not for the
  CR's own procedures (casting, combat, state-based actions), which are Rust.

Neither exists on the stable Rust this project pins, so D means writing by
hand what a compiler should write,
in the code where reading against the CR matters most. That is a principled
reason for B, beside the cost of the rewrite.

**What B gives up, plainly.** A game cannot be copied or saved in the middle
of a cast or an event, only at an anchor, plus a replay. A tool cannot read
where the engine is. Determinism stops being a convenience and becomes
something a fork's and a save's correctness depend on. Running many games on
one thread needs the coroutine.

**What would reopen it.** The design names one workload: a search that mostly
forks at questions away from anchors. It also says "a one-subsystem spike
should size" D before it is ever chosen, since its estimate of five to ten
PRs is one it calls uncalibrated, and nothing in `plans/` records that spike
being run. The cost of changing course grows
with each new kind of question, so the time to run it is while the doubt is
live. One smaller question is worth asking when the designs for what a
resolution remembers are made (`linked-abilities` and its neighbors): a
resolving effect is already walked from data, so if what it has chosen so far
is kept as data too, "this instruction, with these results" is close to a
place a game could resume from.

## 9. A measurement: where the questions are asked (2026-11-26)

Option D was sized as every function between the turn loop and any
question. This asks a narrower thing: which code asks the questions?

**The probe.** A patched copy of `fuzz_games` outside the tree, not
committed. For each question that reached the random agent it recorded where
the engine was: in a top-level procedure (the priority round, casting and
paying, combat's declarations, trigger placement, cleanup), inside a
resolving effect, or inside an event's batch. Twenty games a board from seed
12345, `performance` pool, three runs, on the tree at #333.

| Board | Questions a game | From a top-level procedure | As an effect resolves | Inside an event |
|---|---:|---:|---:|---:|
| 2 seats, 60 cards | 205 | 202.4 | 1.3 | 1.0 |
| 4 seats, 60 cards | 488 | 477.3 | 3.9 | 7.0 |
| Commander scale | 550 | 540.5 | 4.2 | 5.1 |

**What stepping a game by replay (option C) would then cost**, as a share of
engine time, by which questions count as anchors:

| Anchors | 2 seats | 4 seats | Commander |
|---|---:|---:|---:|
| priority prompts only, as in the design | +64% | +76% | +72% |
| every question a top-level procedure asks | +1.0% | +4.1% | +2.1% |
| and every question asked as an effect resolves | +0.4% | +3.0% | +1.3% |

The first row is the design's own measurement taken again (it read +71, +79
and +77 on its tree), which is the evidence the probe measures the same
thing. Runs agreed within a point and a half.

**What it suggests.** About 98 questions in 100 come from a handful of
procedures the CR itself writes as lettered steps. If only those kept their
place as data, and anything asked below them was replayed from the nearest
one, a game would be plain data at nearly every question, with no thread and
no coroutine, for a few percent of engine time and a copy at each anchor.
That is option D for the top of the engine and option C beneath it, and it
is not among the four options the design weighed.

**What it does not show.** This is random play on the `performance` pool:
real decks ask more as effects resolve. The cost of a copy at every such
anchor was not measured. Neither was the size of those procedures written as
steps, nor how they read. And the route is about to rebuild three of them
anyway: the cast path (`permission-design`), payment (`mana-provenance`) and
the declaration (`combat-requirements`).

## 10. Cloneable coroutines, tested on nightly Rust (2026-11-26)

**What was tried.** On `rustc 1.102.0-nightly`, built 2026-11-25, a small
engine-shaped program outside the tree: a priority round that calls a cast
written as CR 601.2's steps, which calls a recursive effect walk. Each is a
coroutine written straight down, with two macros: `ask!` pauses with a
question, and `call!` runs a procedure that may itself ask. The game is kept
outside the procedures and reached through a handle the driver sets for each
resume.

**What it showed.**

- **One mechanism.** Paused at a modal choice four procedures deep, the
  place was copied with `.clone()` and the game with it, each copy was given
  a different answer, and both ran on to different ends. A pause is a
  `yield` and a fork is a clone: no anchor, no replay, no thread.
- **The compiler enforces what D asks of its authors.** A reference into the
  game held across a question does not compile, and neither does cloning a
  procedure that holds the game's handle across one.
- **A call that could ask and does not is free, unless it is recursive.** It
  costs what a plain call costs. A recursive procedure is boxed, a heap
  allocation a call, about 20 nanoseconds each in the toy; the effect walk
  and a batch inside a batch are recursive.
- **The game cannot be handed in as `&mut` with each answer**; that is
  refused today as it always was. So every function that may ask would
  change from a `&mut self` method to a procedure reaching the game through
  the handle: all of option D's functions, changed in signature and not in
  shape.
- **One rough edge met.** The first natural way to box a recursive procedure
  failed with "higher-ranked lifetime error" and needed a workaround.

**Where the feature stands.** It needs three unstable features
(`coroutines`, `coroutine_trait`, `coroutine_clone`). The tracking issue for
cloning (rust-lang/rust #95360) is open and labeled implementation
incomplete, its last activity a label in February 2026, with no plan to
stabilize and an open question about what cloning a resumed coroutine means.
General coroutines (#43122) are labeled experimental and need an RFC before
any stabilization. `gen` blocks, the part with an accepted RFC, make
iterators and take no answers back in, so they do not serve. And the paused
place still cannot be written to disk.

**The same source on stable Rust.** The same procedure bodies, with `ask!`
and `call!` defined over `async`, ran on stable 1.97 and paused at the same
question with no thread and no dependency. What stable lacks is the clone,
so a fork there is the design's copy at an anchor and a replay. Procedures
written against those two macros therefore choose their mechanism in one
place: `async` on stable, cloneable coroutines if the project ever takes a
nightly.

**What it does not show.** The engine's real speed as procedures, how the
rewrite reads across 150 functions, or how many more rough edges a feature
marked incomplete has at that size.

## 11. What exists and what is still to build

| Piece | State |
|---|---|
| The engine drives a `DecisionProvider` | built; how every game runs |
| The dev GUI's game on its own thread, blocked at each question | built |
| A save is a start plus every answer, reloaded by replay | built |
| A fork at a priority round's start that replays its original, and its test | built |
| Answers recorded as what was chosen | built, in `modes-plus-choice-kinds`' first PR |
| An anchor at every first-asked priority prompt, not only a round's start | to build (item 140: the count of passes worked out from the state) |
| The fork test at every decision | its own roadmap row, `fork-test-at-every-decision` |
| The paused game, on a thread, and a fork anywhere by copy and replay | to build after v0.5, with the AI harness |
| The coroutine | chosen by item 140's experiment, with the AI harness |

## 12. Questions raised by a fresh read (2026-11-26)

Not part of the design; recorded so they are not lost.

- **The coroutine is the only piece that has not been tried.** Everything
  else in B is a known technique or already in the tree. On a virtual
  machine the thread's switch is a large share of a decision, so the AI use
  case leans on the coroutine working out.
- **Rule 3 has no check until the fork test is widened**, and new kinds of
  question are being added in the meantime.
- **A fork needs somewhere to run.** A copy of `GameState` is cheap; the
  thread or coroutine the fork then runs on is a second cost the design's
  "a fork" figures do not include.
- **Hidden information and forking are designed in two places.** The
  information model blinds a search's fork (it hides what the searching seat
  cannot know). How that composes with "copy the anchor and replay the
  answers" is written down in neither design.

## Words

- **Provider**: whatever answers the engine's questions for a seat: a
  person's GUI, a bot, a script.
- **The engine drives / the client drives**: which side calls the other. The
  engine calling the provider is the first; a client calling `start` and
  `answer` on a paused game is the second.
- **In-flight state**: what the engine knows that is in local variables on
  its call stack and not in `GameState`.
- **Paused game**: a game that stops at a question and returns it, and
  continues when given an answer.
- **Fork**: an independent copy of a game that can be played on, used to try
  a different answer.
- **Anchor**: a moment when nothing is in flight, so `GameState` alone is the
  whole game: a priority prompt asked for the first time in its window.
- **Replay**: running a copy forward by feeding it answers already given.
- **Thread**: a call stack the operating system schedules. Switching between
  threads costs microseconds and goes through the operating system.
- **Coroutine**: a function that can stop mid-way and continue later.
  Stackful ones keep a call stack of their own; stackless ones (`async`) are
  rewritten by the compiler into state machines.
- **Explicit state machine**: code that keeps its own place as data and is
  re-entered step by step, with no call stack to remember for it.
