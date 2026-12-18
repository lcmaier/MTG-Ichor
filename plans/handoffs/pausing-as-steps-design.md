# Pausing at a question: the turn's procedures as steps

> **Status:** design stop, 2026-12-17, against `origin/main` at #348. Nothing
> is built. **It replaces decisions 2 and 3 of the 2026-11-01 design**
> (`setup-architecture.md#7e-pausing-at-a-decision`), under the direction the
> owner set on 2026-12-12 and recorded at that section's head. That design's
> decision 1 (a scenario starts at a turn's beginning), 2b (a client's answer
> names what it chose) and 4 (every option named by what it is, built in #307)
> stand. The coroutine and the fork by replay from a priority prompt are not
> designed here and not defended.
> **Authority:** this note, until its decisions are answered; then
> `setup-architecture.md` takes them and this file is deleted.

Six decisions, numbered from 1. Each says what it costs to change later, what
its options share, each option's code, performance and upkeep, and a
recommendation. Under each claim: **measured** (a probe read it, named),
**argued** (reasoning, no reading) or **open** (with the probe that closes it).

## 1. Where it sits

A question reaches a player from one of three depths of the engine:

```
                                           questions a game, Commander scale
                                              performance      stress
a procedure of the turn asks                   604.4 (97.3%)   921.8 (93.1%)   the round, a cast, a declaration
  └─ a stack object resolves and asks            9.5            60.5           resolve.rs, 23 asking sites
       └─ an event is decided and asks           7.2             8.1           the pipeline, performers and dispatch, 16 sites
```

Today all three call down through `decision::ask` into the seat's provider and
wait there, on the Rust call stack. So a game stops only by blocking a thread
(the dev GUI runs the engine on one, `devgui/src/bridge.rs::spawn_game`), and a
copy of it can be played on only where no frame holds anything: a priority
round's first ask.

**The direction** (the owner, 2026-12-12): the turn's top-level procedures are
written as explicit steps that keep their place as data, so the game stops at
their questions with nothing on the call stack. A question asked beneath them
is reached by running again from the nearest one. The steps go deeper, into
the resolver and then the event pipeline, only when a measured floor fails:
a valve to tighten.

Two words, used throughout. A **procedure** is one of those top-level
procedures; the question it asks is **a procedure's question**. Every other
question is asked **beneath a procedure**.

## 2. Counted and measured

### The tree

`python plans/references/pausing-probes/ask_site_count.py`, 2026-12-17:

| | Today | At the 2026-11-01 design |
|---|---:|---:|
| Calls to an `ask_*` function outside `decision/` | 60, in 17 files | not counted |
| …made by a procedure | 21 | |
| …made beneath one: `resolve.rs` 23, `replacement/pipeline.rs` 11, `actions.rs` 2, `returns.rs`, `simultaneous_timestamps.rs` and `triggers/delayed.rs` 1 each | 39 | |
| Public `ask_*` functions | 42 | 29 |
| `Question` arms | 48 | 31 |
| `DecisionProvider` implementors (`mtgsim/src` 20, `mtgsim/tests` 29, the dev GUI 4) | 53 | 47 |
| …that hand a question on to another provider | 30 | |
| Definitions of the provider's four methods; calls that name one | 219; 193 | |
| Functions whose signature takes a provider or an `ActionContext` | 142, in 30 files | 150 in 29, another reading |
| The suite's calls straight into a procedure (`cast_spell` 180, `run_priority_round` 78, `activate_ability` 60, `run_turn` 31) | 349 | |
| Lines in the procedures' bodies as they stand | 1,537 | |

### The rules

The CR writes each of these procedures as lettered steps and says where the
game returns when one cannot finish, which is the affirmative reason they can
be steps: the place the engine keeps is a place the rules name.

| Procedure | Its steps | The rules that watch it |
|---|---|---|
| The priority round | CR 117.3–117.4 | 117.3c (a player who acts receives priority afterward), 732.2 (a reversed action leaves the player with priority) |
| CR 117.5's loop: the state-based check, then triggers | 704.3, 603.3b–d | 704.3 (one event a check), 603.3d (a trigger with no legal target is removed) |
| Casting and activating | 601.2a–i, 602.2a–b | 601.2 ("returns to the moment before"), 732.1 (the reversal), 601.2f (the total cost is "locked in"), 700.2h (a mode's cost is in the total) |
| Activating a mana ability, as a cost is paid or with priority | 601.2g, 605.3a | 605.3b (no stack: it resolves at once), 732.1 (which mana abilities reverse) |
| Declaring attackers, blockers; assigning combat damage | 508.1a–m, 509.1a–i, 510.1a–e | 508.1's and 509.1's "illegal … the game returns", 510.1e (a player's whole assignment is checked, and the game returns to before that player began), 510.2 (dealt at once) |
| Cleanup's discard | 514.1 | 514.3a (the step runs again with priority) |

Three rules watch all of them. **CR 104.3a**: a player concedes "at any time",
so a paused game takes an input that answers nothing (`backlog.md` §2.53).
**CR 800.4f–h** say who chooses when the player asked has left. **CR 722.5**:
a controlled player's choices are made from another seat, and 722.6 keeps
conceding with the controlled player; the question names the player asked,
and who answers for them is `multiplayer-rules`'s.

**No printed family is counted**, because no decision here adds a type a card
is written in. What cards add is a question *inside* a procedure, and those
are the route's rows this design is judged against. The direction names
three: `permission-design`, `mana-provenance` and `combat-requirements`. The
others are `mana-ability-costs`, `any-color-plus-painlands-plus-signets`,
`command-zone-casting`, `cant-cast-play-or-activate`, `combat-restrictions`,
`cant-pay-costs`, `convoke-delve-improvise`, `hybrid-and-phyrexian-payment`,
`remaining-costs`, `casting-from-other-zones` and `mana-payment-solver`.

### Measured

`step_probe_patch.py` and `step_probe_report.py`
(`plans/references/pausing-probes/`, with the README's commands), in a scratch
clone of #348: 200 seeded games a board, one thread, three runs (at most 0.21
points apart on every row), and a fourth timing a clone at each question.
Commander scale (`--players 4 --deck-size 100 --life 40`); the two- and
four-seat rows are in the report and read lower. A row with three readings
gives them with a copy of the game kept at every procedure's question; also
as each stack object begins to resolve; also as the resolver begins each
instruction of an effect.

| | `performance` | `stress` |
|---|---:|---:|
| Questions a game | 621.1 | 990.4 |
| Engine time a game; the mean stretch of it that ends at a question | 33.2 ms; 52.8 µs | 42.7 ms; 42.8 µs |
| Beneath a procedure | 16.7 (2.69%) | 68.7 (6.93%) |
| Stack objects resolved; instructions walked | 118.5; 153.4 | 223.5; 300.2 |
| **Engine time run again**, a copy kept at priority prompts only (the 2026-11-01 anchors: the control) | +74.3% | +64.7% |
| …at the three places | **+3.92%, +2.35%, +2.02%** | **+12.02%, +2.87%, +2.41%** |
| Run again before one question beneath a procedure, mean | 78.4, 46.9, 40.2 µs | 74.5, 17.9, 15.1 µs |
| …its p95; its max | 221, 121, 118; 2,225, 1,137, 1,137 | 286, 58.5, 51.6; 2,097, 1,485, 1,485 |
| …the mean where an effect resolving asked | 74.5, 33.3, 21.8 | 73.9, 11.8, 8.7 |
| …the mean where an event asked | 83.7, 64.8, 64.4 | 78.7, 63.6, 62.4 |
| One clone and its drop: mean, p95 | 2.0, 2.9 µs | 2.2, 3.9 µs |
| A clone at every answer; as each resolution begins; as each instruction begins | +3.66%; +0.70%; +0.90% | +5.02%; +1.13%; +1.52% |
| **A copy played one question on** (a clone, the run again, the run to the next question), mean over every question | 57.3, 56.4, 56.2 µs | 50.3, 46.4, 46.2 µs |
| …over the questions beneath a procedure | 151.2, 119.6, 112.9 | 141.6, 85.0, 82.2 |
| …over those an event asked | 167.9, 149.0, 148.6 | 152.2, 137.1, 135.9 |
| Playing on to the next procedure's question where the run cannot stop | +5.37% | +21.44% |

`unwind_cost.rs`, the same machine: stopping a run by unwinding costs 3.9, 8.0
and 14.7 µs through 10, 30 and 60 frames, where returning an `Err` through the
same frames costs nothing a clock can see.

**What moved since 2026-11-26.** That sitting read 9.3 of 550 questions beneath
a procedure at Commander scale; this one reads 16.7 of 621, and the kinds
built since (votes, piles, a chosen total) are 5.4 of them. **A wider card
pool asks more beneath a procedure**: `stress`, random play over every
registered card, reads 6.9%, of which the source of damage to prevent (CR
615) is 29.6 a game. What a tuned deck asks is **open** until the five decks
play (`decks-in-fuzz-games`); the probe is read again on them.

**The floors** (`engineering-practices.md#the-floors`,
`fuzz-record.md#the-latest-floor-readings`). Floor 1, decisions per loaded
physical core-second on `performance` at Commander scale: limit 10,000, read
12,465. Floor 2, a clone: limit 64 allocations and 10 µs, read 39 and 5.6 (the
8,000-trigger fixture; a decision's clone reads 2.0–2.2 here). Floor 2's
limit comes from a budget (`references/ai-performance-floors.md`): a search's
iteration is one clone and one decision step, in 100 µs, for 10,000 a second,
where a step read 64 µs on one thread.

## 3. What the direction settles

**Which procedures are steps.** The owner's list, read against the 21 calls:

| Procedure | Asks | The place it keeps |
|---|---|---|
| The priority round | `ChoosePriorityAction` | the passes in succession |
| Putting triggers on the stack | `OrderTriggers` | which trigger is being announced; `pending_triggers`' queue is the rest, as today |
| Casting; activating | the alternative cost, the additional costs, X (CR 601.2b); `OrderCostReductions` | the lettered step that runs next |
| Announcing modes and targets: one procedure, used by a cast, an activation (602.2b) and a trigger (603.3c–d) | which opponent chooses the modes, the modes, one question an instance of "target", each division (601.2b–d) | the mode and the instance asked next |
| Paying a total cost (601.2g–h): one procedure, used by a cast, an activation, a mana ability and a resolution's "unless you pay" | `ManaAbilityWindow`, `ChooseManaTypesToPayGeneric`, `ChooseSacrificeForCost`, `OrderCostPayments` | which choice is next, the plan so far, the abilities that failed in this window |
| Activating a mana ability (605.3), in that window or with priority | its cost's choices, through paying a total cost, which `mana-ability-costs` brings; its effect's are asked as it resolves, beneath it | the ability, and the step that runs next |
| Declaring attackers; blockers | `DeclareAttackers`; `DeclareBlockers` | the next defending player |
| Assigning combat damage | `AssignCombatDamage`, `AssignTrampleDamage` | the player assigning and the assignments so far (CR 510.2 deals them at once) |
| Cleanup's discard | `Discard` | nothing |
| The turn's walk | nothing | `turn_plan`'s cursor, there today |
| **Added here: the state-based check** | `ChooseLegendToKeep`, `PutCommanderInCommandZone` | this check's answers so far, until its one event (CR 704.3) |

**The addition is the owner's to strike.** The direction's list does not name
the state-based check. It asks 0.11 and 0.13 times a game, so leaving it
beneath a procedure costs nothing a clock reads. It is here because it runs
in CR 117.5's loop, which PR 2b rewrites, with no resolution or event above
it. Struck, its two calls stay as they are.

**Which are not**: the resolver, the event pipeline, the performers and the
trigger dispatch, the 39 calls. They ask as today, down the call stack.

**One procedure, two depths.** Paying a cost is a procedure when a cast runs
it and is beneath one when a resolution does ("unless you pay", 0.2 and 6.8
questions a game). It is written once, as steps, and one function runs the
innermost procedure's next step. Two loops call that function. The top one
hands a question back to its driver (decision 2). The other runs on the call
stack: it pushes a procedure, asks each of its questions of the provider,
and returns when the list is as long as it found it. That second loop is
what `cast_spell` and `activate_ability` stay as, for a cast begun inside a
resolution (Panglacial Wurm, `roadmap-v2.md`'s reentrant casting) and for
the suite's 349 direct calls. **Both loops use the one list.** It goes on
meaning "the game goes on from here" because the second loop never returns
with its own procedures on it, and a run stopped inside it is a copy nobody
runs on (decision 3). Tightening the valve retires a use of the second loop:
once the resolver keeps its place, "unless you pay" is driven from the top.

**The rule every later choice kind follows** (this replaces the 2026-11-01
decision 3). A question a procedure asks adds a step to it, and what the step
decided goes on `GameState`: the decision-site rule `CLAUDE.md` states, back
in force for procedures. A question beneath one is a call to its `ask_*`
function and may keep locals across it, because it is reached by running
again. The valve moves that line, and nothing else. PR 2b restates
`CLAUDE.md`'s bullet in those words.

**What is bound, and where** ("Stored" names decision 1's arm under option A):

| State | Bound | Live or latched | Stored | Read by | Ends |
|---|---|---|---|---|---|
| The passes in succession (CR 117.4) | at each pass | latched | `PriorityRound` | the round | a player acts (117.3c), or all have passed |
| Why a question is asked again (CR 732.2) | at a reversed action | not stored | the next question's own `reask`. The count of rejections in a row is `Game::run`'s local: a guard against an agent, not rules state | the seat | the question is answered |
| Which step runs next | as each step ends | latched | the arm itself, and its `resumes_at` where a procedure has more than one step that asks | `run_to_next_question` | the procedure ends or is reversed |
| What a spell or ability announced (601.2b–d): its costs, X, modes, each instance's targets, each division | as each is announced | latched | its `StackEntry`, made at 601.2a, 602.2a or 603.3b | the next instance's legal targets ("another target", a different player a mode), 601.2e–i, cost effects, a client drawing the stack | the object leaves the stack, or CR 732.1 reverses it |
| The trigger being announced (603.3b–d) | as it leaves `pending_triggers` | latched | its `StackEntry`, with its binding; `PutTriggersOnStack` names it | its announcement | it is on the stack, or removed (603.3c–d) |
| The total cost (601.2f) | at 601.2f | latched, "locked in" | `PayTotalCost`, shared (an `Arc`) | 601.2g's offer, 601.2h | 601.2i, or the reversal |
| The payment's choices (601.2h) | at each choice | latched | `PayTotalCost` | `pay_costs` | paid, or the reversal |
| The mana abilities that failed in this window | at a refusal | not rules state | `PayTotalCost`, so a fork offers what the original did | the window's next offer, by membership only | the window closes |
| This check's state-based choices: a legend kept, a commander's owner's yes or no | at each answer | latched | `StateBasedCheck` | the check's one event | performed |
| Combat damage assigned so far (510.1) | as each creature assigns | latched | `AssignCombatDamage` | CR 510.1e's check of a player's whole assignment; 510.2's event | dealt, or 510.1e returns to before that player began |

The last five rows have no record the CR names. Under option B each needs a
field of its own on `GameState`, and so do the passes in succession.
`PaymentPlan` holds two `HashMap`s today (`engine/costs.rs`); on `GameState`
their order is one a choice can observe, so PR 3b keeps them ordered. It
also holds the costs a second time, as `ordered`; in the arm that becomes an
order over `total_cost`.

## 4. The decisions

### Decision 1: the form a procedure keeps its place in

**To change later:** this is the form every question a procedure asks is
written in, by each of the route rows above. Changing it afterward
rewrites the procedures again and each row built on them.

**What the options share.** A procedure that asks returns to its driver with
nothing on the call stack and goes on from the answer. To go on it needs
which of its steps is next, and what the earlier ones decided. What a spell
or ability announced goes on its `StackEntry` under both; they differ in
where "which step is next" and the five rows with no rules record live.

**A. A list of the procedures in progress, on `GameState`.**

```rust
/// A procedure of the turn that has begun and not ended, and the step it
/// goes on from. Innermost last in `GameState::procedures_in_progress`.
pub enum ProcedureInProgress {
    PriorityRound { consecutive_passes: u8 },                                          // CR 117.4
    StateBasedCheck { choices_so_far: Vec<StateBasedChoice> },                         // CR 704.3
    PutTriggersOnStack { resumes_at: TriggerPlacementStep },                           // CR 603.3b–d
    Cast { spell: ObjectId, resumes_at: CastStep },                                    // CR 601.2
    Activate { ability: ObjectId, resumes_at: ActivateStep },                          // CR 602.2
    ActivateManaAbility { source: ObjectId, ability: AbilityId, resumes_at: ManaAbilityStep }, // CR 605.3b: no stack object
    AnnounceModesAndTargets { stack_object: ObjectId, resumes_at: AnnouncementStep },  // CR 601.2b–d
    PayTotalCost {                                                                     // CR 601.2g–h
        payer: PlayerId, paid_for: PaidFor, total_cost: Arc<[Cost]>,
        payment_so_far: PaymentPlan, failed_mana_abilities: IdSet<(ObjectId, AbilityId)>, resumes_at: PayStep,
    },
    DeclareAttackers,                                                                  // CR 508.1
    DeclareBlockers { declaring_player: PlayerId },                                    // CR 509.1
    AssignCombatDamage { assigning_player: PlayerId, assigned_so_far: Vec<AssignedDamage> }, // CR 510.1; 510.1e drops that player's
    CleanupDiscard,                                                                    // CR 514.1
}
pub enum PaidFor {
    StackObject(ObjectId),                                       // a spell being cast, an ability being activated
    ManaAbility { source: ObjectId, ability: AbilityId },
    CostInAnEffect { resolving: ObjectId },                      // "unless you pay"
}
pub enum TriggerPlacementStep { OrderNextPlayersTriggers, Announce { trigger: ObjectId } }
pub enum CastStep {
    ChooseAlternativeCost, ChooseAdditionalCosts,                // 601.2b
    ChooseModesThatCarryCosts,                                   // 700.2h: ahead of X, whose payable values read the total
    ChooseXValue,                                                // 601.2b
    StartAnnouncingModesAndTargets,                              // begins the shared procedure
    LockInTotalCost,                                             // 601.2f: asks the order of cost reductions where it matters
    StartPayingTotalCost,                                        // begins the shared procedure
    BecomeCast,                                                  // 601.2i
}
pub enum AnnouncementStep {
    ChooseWhichOpponentChoosesModes,                             // 700.2e
    ChooseModes,                                                 // 601.2b
    ChooseTargets { nth_chosen_mode: usize, nth_instance_of_target: usize },         // 601.2c: one question an instance, in printed order
    DivideAmongRecipients { nth_chosen_mode: usize, nth_instance_of_target: usize }, // 601.2d: after every target
}
/// What a step hands back to `run_to_next_question`'s loop.
enum StepRan { GoesOn, Asks(OpenQuestion), Ended(ProcedureOutcome) }
enum ProcedureOutcome { Done, Reversed }                         // CR 732.1; 603.3c–d for a trigger
```

A procedure that ends is popped, and the one beneath it reads the outcome in
its next step, in the same call: a cast or an activation is reversed in turn,
and a trigger is removed. The outcome never crosses a question, so it is a
local of the loop and nothing stored. `AssignedDamage`, `StateBasedChoice`
and the three step enums not shown are the build's.

The first row built on this, walked through it: Ashnod's Altar ("Sacrifice a
creature: Add {C}{C}") activated in a cast's window. The list reads
`PriorityRound`, `Cast`, `PayTotalCost` at its window; then
`ActivateManaAbility`, and a second `PayTotalCost` whose `paid_for` is that
mana ability. Which creature to sacrifice is a procedure's question. Both
pop, the ability resolves at once (CR 605.3b), and the first payment's
window offers again.

The targets loop is the hardest of these to write as steps. Today
`announce_targets` carries two locals from one question to the next: the
targets of the instances before this one, which "another target" reads, and
the players an earlier mode took, which "each mode must target a different
player" reads. Both are on the `StackEntry` once it is filled as each
instance is announced, so the step keeps two small numbers. **Argued.**

CR 601.2b's X. `legal_x_values` is today's; `choose_x_value_question` and
`reverse_cast` are the halves of today's `ask_choose_x_value` and
`rollback_cast_to_hand`; `total_in_x` and `most_modes` are derived in this
arm from the stack entry's cost choices and the effect. The step before sets
`resumes_at` to this one only where the cost has an X, so a spell without
one keeps `x_value: None`, as today:

```rust
CastStep::ChooseXValue => {
    let x = match last_question_answered.take() {
        Some(answered) => answered.number(),          // checked against its question before this step ran
        None => {
            let values = legal_x_values(self, player, &total_in_x, x_cant_be_zero)
                .and_then(|values| match most_modes { Some(most) => values.capped_at_modes(most), None => Some(values) });
            match values {
                None => return self.reverse_cast(spell),  // CR 732.1: Ended(Reversed), and the round asks again
                Some(values) => match choose_x_value_question(self, player, spell, values) {
                    WhoAnswers::Engine { only_legal_answer } => only_legal_answer,
                    WhoAnswers::DecisionProvider(open_question) => return Ok(StepRan::Asks(open_question)),
                },
            }
        }
    };
    stack_entry.x_value = Some(x);
    *resumes_at = CastStep::StartAnnouncingModesAndTargets;
    Ok(StepRan::GoesOn)
}
```

`WhoAnswers::DecisionProvider` carries the question it built, where today it
is a unit: PR 1's change.

- *Code.* The enums above and the 1,537 lines of bodies written as arms,
  every asking step in two halves: build the question and return it, then
  take its answer. The `StackEntry` is made at CR 601.2a and filled as each
  step announces, where today it is assembled after 601.2d.
- *Performance.* The list is non-empty at every question: one allocation a
  clone if it is a `Vec` (39 becomes 40 of floor 2's 64 at a priority prompt
  with only the round in progress), none if its first entries are held
  inline. `PayTotalCost`, `StateBasedCheck` and `AssignCombatDamage` hold
  vectors a clone copies. **Open**: the allocations of a clone taken inside
  a payment or a damage assignment, closed by floor 2's counter read there
  in PRs 3b and 4.
- *Upkeep.* A new question in casting is an arm and a `CastStep`. Two prices.
  `cast_spell` stops reading top to bottom as one function, which the
  2026-11-01 note charged option D. And a stack entry is readable half
  filled, from 601.2a where today it appears after 601.2d: `x_value: None`
  is "no X" or "not asked yet", and `resumes_at` says which, so a client
  drawing the stack and the targets' enumeration read both. What it buys:
  the place is one value a test, the trace and a client can read; a test
  starts a board mid-cast by writing it; nesting to any depth is the list
  growing; and the valve tightens by adding arms to the same list.

**B. No list: a procedure is entered again from its top and skips what its
record already holds**, each asking site an `if stack_entry.x_value.is_not_announced()`.
- *Code.* `cast_spell` keeps its top-to-bottom shape. Each announced field
  gains a third state, "not announced yet", so a half-filled entry says so
  itself. The five rows with no rules record, and the round's passes, each
  become a field on `GameState`, live only while their procedure runs.
- *Performance.* No allocation a clone. Each answer walks from the round down
  to the step that asked, and what is computed between two steps and not
  stored (`total_in_x`, the offered costs) is computed again.
- *Upkeep.* Every statement between two questions must be safe to run twice,
  which no gate checks. No one value says where the game is, and each level
  the valve adds makes the walk longer.

**Measured out, the control.** Keeping no place and running a procedure again
from the priority prompt costs +64.7% to +74.3% of engine time, against +2.0%
to +12.0% with the place kept, across the valve's first three settings. An
`async fn` keeps its place as data nobody can copy, and is out with the
coroutine.

**Recommendation: A.** The place is one value, the enum follows the CR's
lettered steps (601.2b's announcements in the order the engine asks them),
and it is one mechanism at every depth the valve can reach. **Argued**, not
measured: how the procedures read as arms, and that the targets loop's two
locals come off the stack entry. **Open**, closed by PR 2a:
`AnnounceModesAndTargets` written in form A with trigger placement driving
it, its fuzz A/B `IDENTICAL` against `main`, read by the owner before the
rest. It is the hardest procedure, so it is the proof.

### Decision 2: which drives which, and what a paused game holds

**To change later:** the engine's way in, the 53 implementors' caller and
every client's surface. Decided once.

**What the options share.** One function runs the game to its next question,
and takes that question back with its answer on the next call. Questions
beneath a procedure are asked of a provider handed in with it:

```rust
pub enum RanUntil { Question(OpenQuestion), StackObjectAboutToResolve, GameEnded(GameResult) }
pub struct AnsweredQuestion { pub question: OpenQuestion, pub answer: Answer }

pub(crate) fn run_to_next_question(
    &mut self,
    last_question_answered: Option<AnsweredQuestion>,
    asked_during_the_run_dp: &dyn DecisionProvider,
) -> Result<RanUntil, Halt>
```

`OpenQuestion` is `words::why`'s name for the question a seat was handed; it
becomes the owned value, and `Answer` is decision 4's.
- **The question comes back with its answer**, so a step reads what was
  chosen out of the options it built, and nothing is enumerated twice.
- **It trusts its driver**, so it is the crate's and no client's. The open
  question is held by whoever drives, and the engine cannot tell one a
  driver altered from its own. Both drivers are the crate's; a client is
  handed a provider's seat or a `PausedGame`, and gives back only an answer.
- **Checking, the log and the count** are this function's: it checks the
  answer against the question before any step sees it (the four
  `*_at_decision_boundary` checks, as one), writes the log line and counts
  the decision. A question with one legal answer is answered where it is
  built and logged `only_legal`, as today, and never leaves the engine.
- **Asking again** (CR 732.2): the round reads `Reversed` and returns a new
  question, built over the board as it stands, whose `reask` says why.
- **A seat's `ClientPreferences`** are read from the provider, live, as today
  (`priority.rs` reads whether a seat is asked when only a pass is legal, and
  full control turns that on mid-game).
- **`StackObjectAboutToResolve`** is the other place the game stands between
  two steps with nothing on the call stack (CR 608.1). A driver that keeps a
  copy there takes it, and the other calls again.

A paused game is the second driver of that function:

```rust
pub enum PausedGame {
    /// A procedure asked. The game is whole: the one to show, and the one an answer is played on.
    AtAProceduresQuestion { game: Arc<Game>, open_question: Arc<OpenQuestion> },
    /// Asked beneath a procedure. An answer is played on an earlier game, run again with what
    /// was answered since; the one to show is the board this question was asked against.
    AtAQuestionAskedDuringTheRun {
        game_to_run_again_from: Arc<Game>,
        answered_since: Vec<AnsweredQuestion>,
        client_preferences_of_that_run: Arc<[ClientPreferences]>,
        game_to_show: Arc<GameState>,
        open_question: Arc<OpenQuestion>,
    },
}
pub enum GameAfterAnswer { Paused(PausedGame), Ended(Arc<Game>) }
// A refusal is an enum (the wrong form, an option not offered, a count or a total out of bounds), so a client branches on it.
pub enum AfterAnswerError { AnswerRefused(AnswerRefusal), RunFailed(String) }

impl PausedGame {
    pub fn open_question(&self) -> &OpenQuestion;
    pub fn game_to_show(&self) -> &GameState;
    pub fn after_answer(&self, answer: Answer, client_preferences: &[ClientPreferences]) -> Result<GameAfterAnswer, AfterAnswerError>;
    pub fn play_to_the_end(&self, dp: &dyn DecisionProvider) -> Result<Game, Halt>;
}
```

`after_answer` leaves the paused game as it was and returns the next one, so
a fork is calling it twice. It refuses an answer that does not fit the open
question and runs nothing. Otherwise it copies the game, gives again what was
answered since, then the new answer, and runs. Each question the run made
again asks is compared with the one held, and one that differs stops the run
as a replay that diverges does today: a number or a declined "you may" names
nothing, so the question is what is matched. If the next question is a
procedure's, the copy is the next paused game's `game`. If it is beneath one,
the run stops there (decision 3) and the stopped copy's board is
`game_to_show`. A run made again is made under the preferences its first run
had, so it asks what it asked; new ones take hold at the next procedure's
question. `play_to_the_end` hands the rest to a provider on one copy, which
is what a search's rollout uses.

**Two games are held at a question beneath a procedure**, because the one
that can be run on is not the one the player must see: Fact or Fiction's five
revealed cards are on the board the question was asked against.

**A. One function, two drivers.** `Game::run(&provider)` is a loop over it
that asks the provider each procedure's question and passes the same provider
in; `PausedGame` is the other driver.
- *Code.* `Game::run` keeps its signature. The two drivers differ in who
  answers a procedure's question and whether a copy is kept: tens of lines.
- *Performance.* The direct driver takes no copy, and a question beneath a
  procedure is asked down the stack as today. **Open**: what the trip out of
  the function and back costs at each procedure's question, closed by floor
  1 read before and after PR 2b.
- *Upkeep.* Two drivers can drift. What holds them together is one test: every
  seeded game played on both, event for event, which is
  `fork-test-at-every-decision`'s body, a row already on the route. The loop
  on the call stack is a third caller of the same step function, held by the
  suite's direct calls.

**B. One driver: every game is a paused game**, and a provider is called by a
loop over it.
- *Performance.* **Measured** on `performance` and `stress`: a clone at every
  answer +3.66% and +5.02%, the run again +2.35% and +2.87% with its copies
  +0.70% and +1.13%, and the stops, at 16.7 and 68.7 a game and 3.9–14.7 µs
  each, +0.2–0.7% and +0.6–2.4%. In all about +7% and +10–11%. **By
  arithmetic**, floor 1's 12,465 reads about 11,600 through it. **Open**
  until the build reads it with `fuzz_games --census` on that driver.
- *Upkeep.* One path, so nothing can pass on one driver and fail on the other.

**Recommendation: A**, with `fuzz_games` able to play any seed through the
paused game. For a search, B's clone at each answer is the clone the search
makes anyway; for a game played straight through it is 7–11% spent on a
property a test can hold.


**The clients.** `PausedGame`: a person at the players' GUI and an AI
client's search, neither of which exists (Phase 10), and the dev GUI's
bridge, which exists and would drop its thread. Until one is built on it its
callers are the fork test and `fuzz_games`, a test and the random agent;
decision 6 asks when it lands and where it sits meanwhile. Conceding (CR
104.3a) is an input beside `after_answer` that answers nothing, added when
`backlog.md` §2.53 is built. A seat's view of hidden cards is
`information-model`'s; `game_to_show` is the whole game.

**The log and the trace**, both PR 5's. A copy carries no decision log
(`DecisionLogHandle`'s `Clone`), so the paused game owns the log and lends it
to the copy it runs, told how many lines are written, so a run made again
writes none twice. A run made again writes a trace branch (`TraceHandle`'s
`Clone` forks one); the kept line becomes the one a reader follows.

### Decision 3: how a run stops at a question beneath a procedure

**To change later:** A and B are two settings of one provider, the one that
gives again what was answered, and B adds a clone a stop. C is a change to
the 39 calls and the functions above them.

**What the options share.** The run made again reaches a question nobody has
answered. Its copy cannot be kept, since the call stack holds its place. The
provider the paused game passed in keeps that question, in its own state, and
the paused game takes it from there.

**A. Unwind**, as `RunStopReason` stops a replay whose log is spent, with a
new reason, `NoAnswerYet`; the function returns `Err(Halt::Stopped(NoAnswerYet))`.
- *Performance.* **Measured**: 3.9–14.7 µs a stop at 10–60 frames, so
  +0.2–0.7% on `performance` and +0.6–2.4% on `stress`. **Open**: how deep the
  engine's stack is at a stop, closed by timing the stop in the fork test.
- *Upkeep.* Rules code beneath a procedure sees what it sees today, an answer
  or the end of the run, so no rule can mishandle a third outcome. It needs a
  build that unwinds: one with `panic = "abort"` cannot run a paused game, and
  `wasm32-unknown-unknown` aborts on stable Rust. That is **typed from the
  toolchain's documentation, not run**; the probe, in PR 5, is the crate
  built for that target and one stop taken. No route row names a browser
  build.

**B. Run on with throwaway answers**: the provider answers every later
question with its first legal answer, and the copy is dropped when the
function returns. The board to show is no longer that copy's, which has
played past the question, so the provider clones the game at the ask.
- *Performance.* **Measured as an upper bound** (the probe reads to the next
  procedure's question, past the step's own end): +5.37% and +21.44%, and by
  arithmetic one more clone a stop, +0.1% and +0.4%.
- *Upkeep.* No unwinding in any build, and no engine change. A long
  resolution is played to its end for nothing, and an effect that repeats
  for as long as its player says yes needs an answer that ends it:
  **argued**, and no registered card was checked for one.

**C. "No answer yet" as a return value**: each `ask_*` returns it, and every
function between a procedure and the call passes it up: the 39 calls and the
functions above them, of the 142 that take a provider or a context.
- *Performance.* Nothing wasted, and no unwind.
- *Upkeep.* Every function that handles an error (a cast's reversal, CR
  608.2b's "as much as possible") must tell "no answer yet" from "cannot" at
  each site. It is also the first half of making that code steps.

**Recommendation: A**, with B as the same provider's other setting for a
build that cannot unwind. C is what tightening the valve does to the code it
reaches, and is done then.

### Decision 4: the provider's contract, and the shape of an answer

**To change later:** 53 implementors, the 42 `ask_*` functions, and every
answer a log or a client holds.

**What the options share.** A procedure's question leaves the engine as a
value and its answer comes back as one, so both types exist either way:

```rust
pub struct OpenQuestion { pub player: PlayerId, pub question: Question, pub reask: Reask, pub answer_form: AnswerForm }
pub enum AnswerForm {
    PickN { options: Vec<DecisionOption>, min_picks: usize, max_picks: usize },
    PickNumber { min: u64, max: u64 },
    Allocate { total: u64, parts: Vec<AllocationPart> },         // AllocationPart { option, min, max: Option<u64> }, none for no maximum
    ChooseOrdering { options_to_order: Vec<DecisionOption> },
}
/// An answer to an open question: what was chosen, never where that stood in a list.
pub enum Answer {
    Picks(Vec<DecisionOption>),
    Number(u64),
    Allocation(Vec<(DecisionOption, u64)>),
    Order(Vec<DecisionOption>),
}
```

`Answer` is by identity because of what holds one. A paused game gives its
held answers to a second run, and a client is assumed to cheat: an answer
that names an option is checked to be one of this question's, where a place
into a list is checked only against the list's length. **The engine has this
type today** for the answers it gives itself, `UnaskedAnswer`
(`events/unasked.rs`), with these four arms; a seat's answer is the same
value, so it is one type, named for both givers. It also replaces the log's
borrowed `LoggedAnswer` and the dev GUI's `Answer`, both by place, and
`AnswerForm` replaces the dev GUI's `Primitive`. A test's `ScriptedAnswer`
keeps `Yes` and `No` as a script's shorthand and turns into it. The name is
the owner's call: bare `Answer` sits beside `AnswerFilter` and `AnsweredBy`,
a card's words for what an effect's choice recorded, and two private
`Answer`s by place (the dev GUI's, and `plans/card-paths/recorder.rs`'s). A
pending question's facts, which `decision/`'s sweep left for this stop, live
in the question's own value, held by whoever drives, never on `GameState`.

**A. The four methods stay** (`pick_n`, `pick_number`, `allocate`,
`choose_ordering`), answering by place, and a driver holding an
`OpenQuestion` calls the one its form names and turns the places into an
`Answer`.
- *Code.* The implementors do not change. Asking has two spellings: a value
  where a procedure asks, four argument lists beneath one. An answer has two
  shapes, by place in process and by identity past the driver.
- *Upkeep.* The compiler checks an answer's form a method. Each site the valve
  later reaches moves from one spelling to the other.

**B. One method**, a question in and an answer out, beside
`client_preferences`:
`fn answer(&self, game: &GameState, open: &OpenQuestion) -> Answer`.
- *Code.* 53 implementors rewritten: the four methods' 219 definitions
  become one method an implementor, and 193 calls change. 30 implementors
  only hand a question on to another provider, and forward four methods to
  change one. The 42 `ask_*` functions each build an `OpenQuestion`, and the
  four `*_at_decision_boundary` checks become one.
- *Performance.* An equality search a pick and a clone of each option picked,
  where a place is free. **Open**: floor 1 read before and after PR 1.
- *Upkeep.* One spelling of a question and one shape of an answer at every
  depth: the valve changes where the value goes, never how it is built. A
  provider, the log and a paused game speak the same two values. An answer
  of the wrong form is refused at run time, by the check that refuses a wrong
  index today.

**Recommendation: B.** A question is spelled one way and an answer has one
shape at every depth, so tightening the valve never rewrites how a site
asks, and the provider, the log and a paused game hold the same two values.
What A keeps is the implementors as they are, and a compile-time check of an
answer's form that B makes at run time.

### Decision 5: the reading that tightens the valve

**To change later:** a limit in `engineering-practices.md#the-floors` and one
row of the close-out. Cheap to move; what it demands is not.

**What the options share.** "Deeper only when a floor fails" needs a floor
that reads the thing the valve changes, and none does: floor 1 reads whole
games through the direct driver, floor 2 a clone alone. What the valve
changes is the price of a copy that can be played on, so the reading is
floor 2's own iteration, **a copy played one question on**: a clone, the run
again, and the run to the next question, on one thread as floor 2's
microseconds are read. The valve's settings, each a superset of the one
before, `performance` / `stress` in µs:

| Setting | What keeps its place | Engine change | Mean over every question | Mean over those beneath a procedure |
|---|---|---|---:|---:|
| 0 | the procedures; a copy at each of their questions | the build below | 57.3 / 50.3 | 151.2 / 141.6 |
| 1 | and a copy as each resolution begins | none: a setting of the paused game, +0.70% and +1.13% in copies | 56.4 / 46.4 | 119.6 / 85.0 |
| 2 | and the resolver between an effect's instructions (CR 608.2c) | `resolve.rs`: the walk's place goes on `ResolvingObject` | 56.2 / 46.2 | 112.9 / 82.2 |
| 3 | and each asking site in the resolver | its 23 calls | by arithmetic, under setting 2's | by arithmetic 100.5 / 74.5 |
| 4 | and the event pipeline and the performers | 16 more calls: the 2026-11-01 option D whole | by arithmetic 55.2 / 45.1 | by arithmetic 72.8 / 67.1 |

Settings 0 to 2 are **measured**. The whole valve is worth 2 and 5 µs of the
mean over every question, because 2.7% and 6.9% of questions are beneath a
procedure. Over those questions alone the run to the next question is 71 and
65 µs of the 100, so the budget leaves 27 and 33 µs for running again.

**A. Floor 1, read through the paused game.** Tighten when decisions per
loaded core-second through `PausedGame` fall under 10,000.
- An existing floor, hard, with its instrument. Lenient: by arithmetic it
  reads about 11,500 at setting 0, and the share of questions beneath a
  procedure would have to grow more than fourfold before it fails.

**B. Floor 2's budget over every question.** A new row: a copy played one
question on, mean over a pool's questions, in at most 100 µs on the reference
machine, portably 1.5 decisions' engine time in the same sitting (100 ÷ 64,
as the clone's 1/6 is 10 ÷ 64).
- **Derived**: it is the budget floor 2's limit comes from, read through the
  paused game, with forks falling where a game's questions do.
- Lenient. Setting 0 reads 1.09 and 1.18 decisions. By arithmetic on the
  table's means, the portable form fails at setting 0 when about a quarter
  of `performance`'s questions, or a fifth of `stress`'s, are beneath a
  procedure, and at setting 1 at about 38% and a half, against 2.7% and 6.9%
  today. By this row the valve does not tighten on a pool like today's; a
  rule tightens it (the first of "Found while designing"), or the five
  decks' reading does.

**C. Floor 2's budget over the questions beneath a procedure.** The same 100
µs, read where a fork is dearest.
- **Derived** from the same budget, applied to the 2.7% and 6.9%. Strict: on
  `performance` settings 0 to 2 fail it (151, 120, 113), setting 3 reads 100.5
  by arithmetic, and only setting 4 has room. Choosing it is choosing the
  2026-11-01 option D now, by another route.
- It answers for any search, one rooted wherever a client likes. It has no
  portable form: on `stress` the run to the next question alone is 1.5
  decisions there, so as a ratio no setting holds it.

**D. A ratio: the mean run again, over the questions beneath a procedure, is
at most one decision's engine time.**
- **Picked**, not derived from a budget: it lets a fork there cost about 125
  µs. **Measured**: setting 0 fails it on both pools (78.4 against 52.8 µs;
  74.5 against 42.8) and setting 1 holds it (46.9 against 52.8; 17.9 against
  42.8), so it is the one option that fails the first setting and passes the
  second.

**Recommendation: B as the hard row, with C's reading printed beside it at
every close-out and no limit on it.** B is the budget the project already
holds, read through the thing this design adds. It passes at setting 0, so
it is no reason for setting 1: **the build starts at setting 1 because it is
free**, a setting of the paused game, +0.70% and +1.13% in copies, for 151
down to 120 µs and 142 down to 85 at a question beneath a procedure. Nothing
in B bites on a pool like today's, and that is what the owner is asked to
accept; D is the row that would. C's reading is the one that moves when a
resolution grows long, and the owner sets a limit on it the day one is
wanted; the table says what each limit demands. Whatever tightens it, the
next setting is a design stop of its own.

### Decision 6: where the build goes on the route

**To change later:** each row built first on procedures in today's form is
rewritten when they change.

**What the options share.** The direction names three rows that rebuild a
procedure: `permission-design`, `mana-provenance` and `combat-requirements`.
PRs 1 to 4 below, six pieces, write the procedures as steps; PR 5 is the
paused game; PR 6 is the dev GUI's bridge on it.

**A. Where the 2026-11-01 note left it**, after v0.5 with the AI harness.
The rows of section 2 each add questions to `cast_spell`, the payment
or the declarations as they stand, and the build then reshapes all of them.

**B. PRs 1 to 4 ahead of `mana-ability-costs`**, the first row that rebuilds
one of the three. `fork-test-at-every-decision` becomes a test at every
procedure's question, 97.3% and 93.1% of them, its driver in the tests.
`PausedGame` waits for its first client.

**C. PRs 1 to 5 ahead of it.** The fork test covers every question, on both
drivers, which is the route's row as named. Until the bridge, after v0.5,
`PausedGame`'s only callers are a test and the random agent, and the
project's rule for such a surface puts it outside the engine: it sits beside
the random agent (`autopilot/`) and moves in with its first client. **C2** is
C with it in the engine (`state/`) from the start.

**D. PRs 1 to 6 ahead of it.** `PausedGame` lands in the engine with the one
client that exists, and the dev GUI's thread and its unwind on a closed
window go.

**Recommendation: C.** Every open point in section 7 that the paused game
closes is closed before those rows are built on the procedures, and the
route's fork test is the one it names. What C leaves is a surface no person
has used; D is the choice if that should not wait for v0.5. The ordering is
the owner's: `CLAUDE.md`'s critical path is not touched by this PR.

## 5. The build, sized

Nothing here is built without the owner's yes. Sized from the bodies as they
stand (`ask_site_count.py`'s last tables), at 1.5 to 2 times their lines for
code, since the arms carry what the locals carried. The project's sums of
estimates have run two to three times low; PR 2a is the calibration, and a
PR that crosses 2,500 is flagged at once.

| PR | Piece | Bodies today | Code | Tests |
|---|---|---:|---:|---:|
| 1 | Decision 4: `OpenQuestion`, `AnswerForm`, `Answer` with `UnaskedAnswer` folded in; one method; the 42 `ask_*` functions and `WhoAnswers`; the 53 implementors, the dev GUI's four and its `Primitive` and `Answer` among them | | ~400–600 in `decision/` | a sweep: 219 definitions, 193 calls |
| 2a | Decision 1: the list, the function that runs one step, the loop on the call stack; announcing modes and targets, with trigger placement driving it. The proof | 258 | ~500–700 | ~200–300 |
| 2b | Decision 2's function: `run_to_next_question`, `Game::run` as its loop; the round, CR 117.5's loop, the state-based check, cleanup's discard, the turn's walk; `CLAUDE.md`'s bullet | 397 | ~700–950 | ~200–400 |
| 3a | Casting and activating; the `StackEntry` made at CR 601.2a | 416 | ~620–830 | ~250–400 |
| 3b | Paying a total cost, the mana ability window, activating a mana ability; `PaymentPlan` ordered, its costs held once | 93, and `activate_mana_ability`'s body, which the count leaves out | ~250–400 | ~150–250 |
| 4 | Combat's declarations and damage assignment | 373 | ~550–750 | ~200–400 |
| 5 | Decisions 2, 3 and 5: `PausedGame`, the provider that gives again what was answered, the stop, the log and the trace, `fuzz_games` through it; the fork test at every decision on both drivers; floor 2's new row and its instrument | | ~350–500 | ~400–600 |
| 6 | The dev GUI's bridge drives a paused game (`devgui/src/bridge.rs`, 771 lines today) | | not sized: a GUI PR's own stop | |
| after v0.5 | The 2026-11-01 decision 1's turn's-beginning save | | as that note sized it | |

PR 1 is a sweep and is read as one. PRs 2 and 3 are split here, not in the
moment. At twice these estimates every piece fits the band but 2b at its
upper end; at three times 2b and 3a cross it even at their lower ends, and
only 3b fits at its upper. 2a's actual says which multiple holds before 2b
starts, and 2b then splits at CR 117.5's loop: the
round on one side; the state-based check, cleanup and the turn's walk on the
other. A procedure not yet written as steps asks the provider handed in, as
a question beneath a procedure does, so each PR is whole on its own. **No
fixture moves**: the suite's 349 direct calls keep their functions, which
become the loop on the call stack. Those tests exercise the arms;
`run_to_next_question`'s own loop is exercised by `Game::run`, `fuzz_games`
and the fork test. Fuzz A/B: `IDENTICAL` predicted for PRs 1 to 4, which ask
the same questions in the same order with the same options through the
direct driver. Each PR carries a consumer; PR 5's is the fork test.

## 6. The items it takes

- **Item 40** (`codebase-state.md`: the decision-site invariant and its two
  violators). Restated by the rule in section 3. Violator 2, the `StackEntry`
  held in `cast_spell`'s frame, closes in PR 3a. Violator 1, CR 614.5's sets in
  the pipeline's frame, is beneath a procedure and stops being one.
- **Item 140** (a prompt mid-round cannot be resumed). Closes in PR 2b: the
  round's place is in the list, and CR 514.3a's second priority loop is the
  turn's walk.
- **Item 233** (three trigger-code prompts hold decided state off
  `GameState`). The trigger's targets close in PR 2a with its `StackEntry`.
  CR 603.7b's choice and CR 303.4f's host are beneath a procedure.
- **Item 365** (after a non-active player acts, the active player gets
  priority, against CR 117.3c). It is in the loop PR 2b rewrites. PR 2b keeps
  today's order, to stay `IDENTICAL`; the fix becomes one line of the round's
  arm and stays `multiplayer-rules`'s, with its fixture migration.
- **Items 287 and 414** (the scenario counts what it does not name; the save
  has no word for modes chosen before). The 2026-11-01 decision 1's, which
  stands; they stay slotted to its build.
- **`backlog.md` §2.53, conceding.** Not built here. At a procedure's question
  the player leaves at once and the question is derived again; beneath one,
  the concession joins what is given again, at its place. **Open, and
  `multiplayer-rules`'s**: where inside a resolution or an event
  "immediately" falls, and CR 800.4f–h's who chooses instead.

## 7. Measured, argued, open

| Claim | Standing | What closes it |
|---|---|---|
| 2.7% and 6.9% of questions are beneath a procedure | measured, random play | the probe on the five decks, at `decks-in-fuzz-games` |
| Running again costs +2.35% and +2.87% at setting 1; a copy played one question on, decision 5's table | measured, derived from timings of the direct driver | the paused game itself timed, PR 5 |
| Floor 1 holds through the paused game, about 11,600 | arithmetic on those readings | `fuzz_games --census` through it, PR 5 |
| The direct driver pays nothing for the trip out and back at each question | open | floor 1 before and after PR 2b |
| A stop costs 3.9–14.7 µs | measured in a scratch program | the engine's own stop timed, PR 5 |
| A paused game cannot run where panics abort | typed, not run | the crate built for `wasm32-unknown-unknown`, one stop, PR 5 |
| Form A reads well enough to review; the targets loop's locals come off the stack entry | argued | announcing modes and targets in form A, PR 2a |
| An answer by identity costs floor 1 nothing that matters | open | floor 1 before and after PR 1 |
| A clone inside a payment stays under 64 allocations | open | floor 2's counter there, PRs 3b and 4 |
| Running on with throwaway answers ends where an effect repeats | argued | the registered cards checked for one, if decision 3's B is ever built |
| Settings 3 and 4 in decision 5's table | arithmetic on settings 0 to 2 | not closed until a setting is designed |
| The estimates above | bodies' lines times 1.5–2 | PR 2a's actual |

## 8. Found while designing

1. **A subgame (CR 728) tightens the valve by a rule, not a floor.** Every
   question of Shahrazad's subgame is beneath the main game's resolution, so
   reaching one by running again replays the subgame from its start. The
   instruction that starts a subgame has to keep its place, which is setting 2
   at that one instruction. `roadmap-v2.md`'s tail says so from this PR.
2. **Tightening pays at the pipeline before the resolver.** At setting 2 a
   question an effect asked runs 21.8 and 8.7 µs again, and one an event
   asked 64.4 and 62.4. The settings are in the order the direction named
   them; the readings say the pipeline's place is worth more than the
   resolver's asking sites. For the design stop that first tightens it.
3. **Mulligans** (CR 103.5, `backlog.md` §2.32) are not asked today. When
   they are, they are a procedure, and an arm of decision 1's list.

## 9. Names read blind

Nine runs of the `blind-reader` agent, no tool use, each name in a line that
uses it; a name read low was renamed and read again. "Beneath a procedure" is
this note's prose and is in no name: read cold it said nothing. **Read right,
but at low confidence**, and left to the build's doc comments:
`nth_chosen_mode` beside `nth_instance_of_target`, the two arms of
`PausedGame`, `game_to_show` beside `game_to_run_again_from`,
`client_preferences_of_that_run`, `ProcedureOutcome::Reversed` and
`failed_mana_abilities`. **Still read low, and the owner's to name**: the
provider `run_to_next_question` asks what it cannot hand back, read low at a
call site as `asked_during_the_run` and again with the tree's `_dp` on it.
`RanUntil` and `StepRan` were read right, and say what happened where a type
name says what kind of thing it is. **Not read**: `ActivateStep`, `PayStep`,
`ManaAbilityStep` and `AssignedDamage`, which are the build's.
