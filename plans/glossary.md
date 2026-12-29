# Glossary — the words this codebase invented

Every phase that coined a word defined it wherever that phase was standing: a
doc comment on the type that uses it, a commit message, one architecture doc's
§9. A reader meets *subject group* in `pipeline.rs`, *leg* in
`cost_determination/gather.rs` and *rider* in `types/replacement.rs`, and until
this file existed there was nowhere to look any of them up.

**Definitions point; they do not restate.** An entry says what the word means
here and names the file or section that owns the reasoning — the same budget
`CLAUDE.md` keeps for invariants. An entry that re-argues its owner's case is a
second copy, and the second copy is the one that goes stale. It also **defines
without renaming**: where this pass found a name genuinely wrong, the finding is
a `codebase-state.md` line and its own PR.

**It is checked.** `python plans/check_glossary.py` asserts that every term and
every code anchor here still resolves in `mtgsim/src`, that every word on its
watch-list is defined, and that a word it lists as polysemous carries **all** of
its senses, numbered.

**And a phase does not close until it has run `--suggest`.** The watch-list is
the gate's *input*, so it catches a coinage you remembered to add and is blind
to one you forgot — which is how `lineage`, `decomposition` and `containment`
reached a merged branch undefined, and were caught by a reviewer rather than by
the check. `python plans/check_glossary.py --suggest` reads the doc-comment
prose the branch added, drops what the CR itself says and what this file already
mentions, and prints the rest: 17 words for the PR that prompted it, against 587
for the same signal run over the whole crate. It reports and never fails, on
purpose — the residue is ordinary English, and a gate over a heuristic is a gate
people learn to silence. Triage it, and add what is a term of art to
`WATCHLIST`, which is what makes the gate keep it. The last is the one with a scar: `Rewrite::Retarget`'s
arms reached the build as `ToSource` and `ToSourceController` — two *different*
sources, adjacent in one enum — and both had to be renamed mid-PR.

## Words that mean more than one thing

**source** — **(1)** CR 609.7's source of damage or of an effect: the object
that dealt or produced it, carried by `GameAction::DealDamage` and matched by
`EventPattern`. **(2)** The object whose ability an effect *is* —
`ReplacementInstance`'s `source` field, `RegisteredReplacementEffect`'s,
`ContinuousEffect`'s. Also CR 609.7, and in a damage event it is a different
object from sense 1. **(3)** A *gather source*: one of the numbered places
`gather` looks to find the replacement effects that could apply to a proposed
event — a permanent's static abilities, a registry row, a counter. Not an object
at all, and the list being wrong is the failure that shows up as a card silently
doing nothing. → senses 1 and 2 are adjacent in `RetargetSpec`, which is why its
arms are `ToEffectSource` and `ToDamageSourceController`; sense 3 is
`replacement-architecture.md` §3.3's five and `cost-architecture.md` §4's two.

**member** — two, and they are one word for a reason: each names the unit its
subsystem *iterates*. **(1)** `BatchMember`: one proposal inside a batch, from
its proposal to its performance, as one record — its place in batch order, its
cause, its event as the replacement pipeline rewrites it, and the applied set
its subject group's loop ended with, and a destruction's decided move as its
`inner_move`. The event becomes `None` when a replacement drops the proposal
outright (CR 614.6, 614.7a, 614.17); the member itself stays, and phase 2
performs the members sorted by place. **(2)** One object in the layer walk's
**working set** — what `Board::members` holds and what a pass computes a frame
for. Its opposite is a *non-member*, an object no row can reach, which gets
`compute_non_member`: a solo walk of its own CDAs, exact precisely because
nothing can reach it. `PassMembership` is the four-way answer the top-level
entry dispatches on — `Member`, `NonMember`, `ZoneOnly` for an object in the
battlefield *zone* with no entity yet (a token mid-creation), which is a member
of the one pass that asks about it and of no other, and `LeftOut` for a card
in a library or a hand a row reaches, which the pass leaves out and the same
solo walk answers with the pass's notes on each row reaching it
(`layers-architecture.md` §13e). Added at LI-1's review (2026-09-06), renamed
from `Query`, because the question is not "what is being asked" but "is this
thing in the set"; renamed from Membership at LL's review (2026-09-26),
because the name alone did not say membership in what. → sense 1 is
`engine/replacement/pipeline.rs`; sense 2 is
`engine/layers/board.rs::pass_membership` and `layers-architecture.md` §13b
decision 2.

**instance** — two, and they never meet: each subsystem counts a different
thing. **(1)** CR 115.3's *instance* of the word "target": one clause of a
spell or ability that asks for a choice — "target creature", printed once,
however many atoms act on what was chosen for it. It is the unit CR 601.2c
announces, CR 608.2b re-checks, and CR 115.3's "the same object can be chosen
once for each instance" counts. `TargetInstance` is one with its choice;
`AbilityDef::target_instances` and `CardData::spell_instances` are the printed-order
list `Effect::target_instances` derives once, at `CardDataBuilder::build`;
`EffectRecipient::SameTargetInstanceAs` refers back to one by its position in that
list; `DeclaredInstances` is where a resolution reads them from. Neither a
*target* (CR 115.1's word for what was chosen) nor an *atom* (an effect, which
may act on one instance twice — Act of Treason — or once each on three —
Seeds of Strength). Added at A4i (2026-09-17), numbered at A4n's review.
**(2)** `ReplacementInstance`, keyed by `ReplacementInstanceId`: one
replacement *effect*, which is the granularity CR 614.5's "affects an event
only once" is about. Not the object that generated it and not the card. →
sense 1 is `engine/targeting.rs` and `types/effects.rs`; sense 2 is
`engine/replacement/instance.rs`.

**cursor** — two, and each is a place in a sequence being walked. **(1)** The
turn drainer's: the last unit **considered**, which is not the last that
happened. CR 500.11's "proceed past it as though it didn't exist" is the
whole difference — a skipped phase advances the cursor and begins nothing.
Since RE-10 it is an **index** into `GameState.turn_plan` and not a phase
*type*, because CR 500.8 lets one turn hold two combat phases and a type
cannot say which of them is meant. Distinct from the **position**
(`GameState.phase`), which is where the drainer *stopped*: the two agree at a
drain boundary and diverge inside one, which is why
`GameState::set_turn_position` writes both and `advance_turn` asserts they
still match. **(2)** A resolution's place among the instances of "target"
its effect declares (*instance* sense 1): how many the walk has passed, which
`instance_of` reads and advances as each declaring atom is reached, so an
atom finds its own instance's targets in CR 601.2c's printed order.
`resolve_effect_at` carries it; TR-2b's walk keeps it beside CR 118.12's
answer and names it for the instances (`triggers-architecture.md` §12). →
sense 1 is `replacement-architecture.md` §9's RE-1 and RE-10; sense 2 is
`engine/targeting.rs` and `engine/resolve.rs`.

**shield** — three, and RD-2 is where they meet. **(1)** CR 614.1's metaphor:
every replacement and prevention effect "act[s] like a shield" around what it
affects. That is `ReplacementDef`, and nothing in code borrows the word for it.
**(2)** CR 615.7's prevention shield and CR 701.19a's regeneration shield: a
resolution-created registry row with a `Uses`. Regeneration is `Uses::Once`;
615.7's amount-bearing one is `Uses::NextDamage`, named for the rule's own "the
next 3 damage" because it counts damage and never uses. Neither takes the word
"shield" in code. **(3)** CR 122.1c's shield **counter**, `CounterKind::Shield`:
a counter that *creates* one replacement and one prevention effect, synthesized
by `gather`. It is not a sense-2 shield — no amount, a whole-event `Prevent`,
and its "use" is the rider removing a counter. → `replacement-architecture.md`
§9, whose RD decision 3 is the one place senses 2 and 3 meet.

**pool** — **(1)** a mana pool, CR 106.4: `ManaPool`, one per player, emptied at
the end of each step and phase. **(2)** a *card* pool — which registered cards the fuzz
harness plays. `PERFORMANCE_POOL` is **representative, not frozen** (it was
frozen for a year; revised 2026-09-01, and a phase that opens a new engine path
adds one card to it); `--pool stress` is every registered card. →
`engineering-practices.md#cards-and-pools`.

**step** — **(1)** CR 500's turn step: `StepType`, an untap step, a combat
damage step. **(2)** a rung of CR 616.1a–e's choice ladder — `ReplacementClass`,
returned by `must_choose_among`. Sense 2 is the newest collision in this file:
`codebase-state.md` item 65 renamed the class to the rule's own word, which was
right for that name and made this pair.

**blocked** — **(1)** combat: a creature a blocker blocked, CR 509.
`AttackingInfo`'s `is_blocked`. **(2)** prose only: an event a CR 614.17 "can't"
forbids, checked ahead of the replacement pipeline and winning over it
(CR 101.2). Sense 2 had a function — RB's `engine::replacement::is_blocked`,
which RS-1 deleted; the mechanism is `engine::restriction::is_prohibited` asked
with a `Query::EventHappens`. Four pointers outlived the name, and a grep after one
lands on sense 1.

**window** — **(1)** the records one dispatch matches over: every record one
batch stamped, read at the close of the outermost `execute_actions`, or the
one record of an unbatched emission — `EventWindow::records_since(mark)`
filtered by the batch's id. `GameState.events` holds the records until the
outermost dispatch returns and flushes them. CR 603.2c's "one or more" is one trigger per window; CR
603.6a's "all permanents ... are checked" is why the window is the event and
not the record (`triggers-architecture.md` §4.1). **(2)** CR 601.2g's mana
ability window, `run_mana_ability_window`: the chance to activate mana
abilities while a cost is being paid — the older sense, and the one "inside
the mana window" means.

**flush** — **(1)** `EventWindow::flush`: the window hands every record it
holds to the recorder, or drops them when none is attached, once the outermost
dispatch has returned with no batch open. Nothing reads a record after that,
so no priority prompt finds one held (`triggers-architecture.md` §4.1;
`codebase-state.md` item 42). Not *drain*, which is the turn drainer's word.
**(2)** `TraceSink::flush`: the writer's ordinary sense, putting buffered
lines into the trace file.

**tier** — **(1)** CR 603.3b's two-part placement, `TriggerTier::First` and
`TriggerTier::Second`: a trigger whose condition is another ability triggering goes
on the stack after the ones that are not, whatever APNAP says
(`TriggerCondition::tier`). **(2)** the trace practice's three tiers
(`engineering-practices.md#trace-pages` and `trace-pages.md#the-trace-sink-and-the-engine-map`): hand-authored pages, the engine's
sink, the codebase map.

**probe** — **(1)** one read of a gate — a hash-set `is_empty` or `contains`,
nanoseconds and no allocation — as in "a dispatch on today's pools is four
probes and nothing else" (`triggers-architecture.md` §11). **(2)** a
throwaway build or test that measures a claim before the claim is trusted —
the panic-on-gate-pass binary TR-1's A/B ran first, the thread-local counters
A4n and 7a were sized with — and is never merged.

**gate** — **(1)** a cheap precondition deciding whether to do expensive work:
"a gate, not an answer". It may over-approximate and cost a walk; it may never
under-approximate, or the answer it guards is silently lost —
`replacement_ability_sources`, `cost_modification_ability_sources`.
**(2)** a process checkpoint a pull request must pass: "a gate, not a report"
— the `check_*.py` scripts, which CI runs. `specdb.py`'s `owed` was one until
2026-11-06 and is a report. → `engineering-practices.md#invariant-gates`.

**census** — **(1)** a *card* census: a Scryfall query partitioning printed
cards by mechanism, to size a phase before designing it.
`plans/references/*-census.py`, one per subsystem, re-runnable.
**(2)** a *call-site* census: counting the sites a change will touch before
writing it, and recording the number so the prediction can be scored afterwards.
Sense 2 is what missed lifelink's first helper — it censused `emit` sites, and
the helper wrote `life_total` by hand while emitting loudly.

**history** — `GameState.history`: the history log, a row for each event a
card can ask about later, kept for the whole game, each holding its object's
frame then (`state::history_log`, `triggers-architecture.md` §3.10); beside it,
each player's own turns and draw-step count, and each ability's "this turn"
gates. "This turn", "last turn", "since your last turn" and "this game" are
spans of the log. A clone copies one pointer for it, however long the game;
what a game holds grows with its events. The dispatcher is its one writer:
`advance_history` writes each record's rows as its event ends. **Not the event
stream**: the stream is flushed from `EventWindow` once dispatched, a recorder
keeps it only for whoever reads it, and no rule reads a past turn from it; the
log keeps only what a card can ask, as rows.

**registry** — three tables wear the name and only two are game state.
**(1)** `CardRegistry`: card name → constructor, the definitions themselves,
nothing to do with a game in progress. **(2)** `ContinuousEffectRegistry`:
CR 613 continuous effects created by a resolution, each with a `Duration`.
**(3)** `ReplacementEffectRegistry`: CR 614.3 / 615.7 / 701.19a rows, with a
`Duration` and a `Uses`. Senses 2 and 3 are both `DurationRegistry` instances,
and for both, **membership is not effect existence** — CR 305.7 or Layer 6 can
take the ability away without touching the row. → `CLAUDE.md`;
`layers-architecture.md` §5.2.

**queue** — three, and only one is a queue. **(1)** `GameState`'s `turn_queue`:
CR 500.7's extra turns, and it is a **stack** — "the most recently created turn
will be taken first" is `Vec::pop`, so the name says FIFO and the rule is LIFO.
**(2)** `ScriptedDecisionProvider`'s expectation queue, which really is one:
enqueued in test order, popped per decision. **(3)** a *queued* rider — CR 615.5's
"and" clause, pushed during the CR 616.1 loop and resolved after the event
(`Rider`, `execute_batch_inner`'s phase 3). →
`replacement-architecture.md` §9's RE-1, §4.1a.

**unit** — **(1)** one of CR 614.10's three replaceable pieces of turn
structure: a turn, a phase or a step. `TurnUnit`, returned by `next_turn_unit`,
and the thing a skip replaces with nothing. **(2)** a unit of *work* — one
branch, one PR (`CLAUDE.md`'s Git workflow). Sense 2 predates sense 1 and is
prose only; nothing in the crate is named for it.

**plan** — two, and the older one is not a type at all.
**(1)** a *payment* plan — `plan_payment`, `pay_with_plan`, `plan_and_pay` and
`planned_sacrifices`: the cost system working out what to tap and sacrifice
before it does either (CR 601.2f–h). A local idiom, and a verb. **(2)** a
**turn** plan — `GameState.turn_plan`, `TurnPlan`, `PlannedPhase`: CR 500.1's
phase sequence as data the drainer indexes, so CR 500.8 can splice into it. A
noun, and a stored fact. The collision was caught by RE-1's glossary pass
*before* sense 2 was written rather than mid-PR, which is what this gate is
for — `planned_sacrifices` sits one letter from `PlannedPhase`. Sense 2 keeps
the name because it is the one the pre-RE-1 phase chain's own TODO used,
before RE-10 made the turn's phases data. → `replacement-architecture.md` §9's
RE-10; `cost-architecture.md`.

**splice** — **(1)** CR 702.47's keyword ability: adding a card's rules text to
an Arcane spell as it is cast (CR 612.10). **Unimplemented, and the name is
taken by sense 2 before the mechanic arrives**, which is the collision this
entry exists to record. **(2)** inserting phases into `GameState.turn_plan` at
the cursor — CR 500.8, `EffectPrimitive::AddPhases`, literally `Vec::splice`. Sense
2 keeps the word because it is the standard-library method's, and the CR's own
sense is a keyword ability that will be spelled `FlagKeyword` when it lands and
so cannot be confused with a call. **Found by `--suggest` only because the
prose says "splices"**: the filter drops words the CR uses and the CR uses the
singular, which is one thing that report cannot see. →
`replacement-architecture.md` §9's RE-10.

**schedule** — **(1)** what the turn machinery will propose next: `turn_queue`
and `turn_rotation` together, read and **consumed** by `advance_turn` as it
builds a proposal. Naming it is load-bearing — the schedule is an *input* to
CR 614 rather than state a replacement effect or a trigger can see, which is
why writing it outside `perform_action` is not a chokepoint violation. **(2)**
an ordering of work over time, which `backlog.md` is explicitly **not** ("an
inventory, not a schedule") and which a `T##` label in
`cards-unlocked-ledger.md` never is. → `engine::turns`; `backlog.md` §0.

**multiplier** — three, each a thing that makes a count larger by a factor.
**(1)** A *trigger multiplier*: CR 603.2d's effect that has a triggered ability
trigger additional times (Panharmonicon), found by
`trigger_multiplier_sources_now` and counted on the board the window was
performed on. **(2)** A *pool multiplier*: an ability that multiplies the mana a
pool holds (Doubling Cube), which the random agent activates once nothing else
is offered (`autopilot/random.rs`). **(3)** A commutation class of CR 616.1's ordering
table, `Commuting::Multiplier`: an amount rewrite by n ≥ 1, which commutes with
another on any kind. → `triggers-architecture.md` §4.4; `replacement-architecture.md`
§4.1.

**audit** — three. **(1)** The *dispatch audit*: every dispatch answered twice,
by the dispatcher and again with its shortcuts off, and the two asserted equal,
in a game that asks for it (`fuzz_games --audit`). → `engine/triggers/audit.rs`,
`triggers-architecture.md` §4.10. **(2)** A *debug audit*: a guard a release
build compiles out that re-derives a kept answer the slow way and asserts it —
the layer memo's, which re-walks every hit fresh, the mana watcher's and the
pipeline's; CI's checked sitting is what plays them
(`engineering-practices.md#the-checked-sitting`). **(3)** In `plans/`, a *spine-phase audit*: the passes that read,
measure and disposition a critical-path item at its close
(`spine-phase-audit.md`).

## The action pipeline (CR 614–616)

**proposal** — a `GameAction` handed to `execute_action` or `execute_actions`,
before anything has mutated. The pipeline reads the proposal, not the event,
which is why a direct write is invisible to CR 614 no matter how loudly it is
emitted. → `CLAUDE.md`, the chokepoint invariant.

**batch** — the proposals `execute_actions` decides against one board and then
performs, CR 704.3's single event. A loop is not a batch: 704.7's collapse and
615.7's allocation are unreachable from one. → `replacement-architecture.md` §2.

**chokepoint** — `perform_action`'s own match arms, the only place observable
game state is mutated. Everything else proposes. → `CLAUDE.md`.

**act** — what a zone change did, in the CR's word for it: destroyed,
sacrificed, discarded, milled, countered, cast, drawn, played as a land (CR
701, 601.2, 121.1, 305.1), or only put somewhere (`ZoneChangeAct::Put`). A
**redirect** keeps it (CR 614.6), so a reader asks the act for an act word
("sacrifices", "discards") and the destination for a destination word ("is
exiled", "dies"). → `ZoneChangeAct`, `replacement-architecture.md` §2b.2.
Not the **cause**.

**cause** — who or what caused an event, in CR 400.7j's sense, which sets "an
effect causes" beside "the cost of a spell or ability causes": an effect ("a
spell or ability an opponent controls causes"), a cost (CR 118), a cast or an
activation, a special action (CR 116), a turn-based or state-based action (CR
703, 704), or a rule. One value on every proposal (`ActionContext::cause`) and
every record (`EventStamp::cause`), which its emitter names.
Which of its player's draws a draw is, is a count, not a cause (`DrawFilter`).
→ `EventCause`, `replacement-architecture.md` §2b.3. Not the **performer**,
which is the function that performs an action, and not the **act**.

**redirect** — a replacement that changes only where a move goes (CR 614.6):
Rest in Peace's exile in place of a graveyard, CR 903.9b's command zone in
place of a hand. The move keeps its **act**, so a card discarded into exile
was still discarded (Fiery Temper's ruling). `GameActionTemplate::ZoneChangeTo`
is its template, and a zone-change record keeps what applied as its **applied
set** (`replacement-architecture.md` §2b.4).

**performer** / **emitter** — one function performs, a different one announces.
`move_object` moves and says nothing; `announce_zone_change` is the only emitter
of `GameEvent::ZoneChange`, and each of its callers performed the move it
announces. Performers are loud about failure; callers check legality.

**subject** — the one object or player an event is *about*, read by `subject_of`
as an `ObjectOrPlayerId`, and none for an event about the game itself. A damage
event has a subject and a source, and they are not the same field.

**cell** — one pair of commutation classes in `pipeline::commutes`, the table
`ordering_cannot_change_outcome` reads: two members whose applications reach
one outcome in either order, on the counter kinds both touch. A pair with no
cell is asked (CR 616.1). "The exit cell", "the substitute cell" name the
class a chosen member fell in, which is what `check_order_invariance`
dispatches on. → `backlog.md` §2.29, graduated at RE-5's review.

**customer** — what a facility exists for. The *customer* of an arm, a field
or a rule-stated facility is the CR rule that states it; a *printed customer*
is a card in print that exercises it, and it is the facility's **test**, not
the reason it is owed — a facility with none gets a fixture test and a
reachability line that says "no printed producer"
(`engineering-practices.md#gaps-a-phase-finds`, adopted at RE-5's review). "An arm the pipeline cannot apply is worse
than a missing one" is about an arm with no customer of either kind.

**putter** — the player putting counters on an object or player: CR 122.6a's
"which player puts those counters on it", carried as `AddCounters::by` and
asked by `EventPattern::AddCounters`'s `by`. For counters a permanent enters
with it is the player the effect named, else the rule's default, the
controller it enters under (`EntryCounters::putter`). Vorinclex, Monstrous
Raider is the reader; a removal has none.

**subject group** — the members of one batch that share a subject — two
blockers' damage to one attacker. CR 616.1's unit is the group, not the member:
one pass of the rule, one chooser, one applied set — so an effect applies to the
pair once, not once each. → `engine/actions.rs`'s phase-1 comment;
`replacement-architecture.md` §9.

**candidate** — `Candidate`: one applicable effect in a group's iteration, with
the members it applies to. A candidate is not yet applied; `must_choose_among`
narrows candidates to the ladder's first non-empty step.

**def** — a *definition*: the data a card author writes and the engine
reads — `TokenDefinition`, `ReplacementDef`, `RestrictionDef`, `AbilityDef`. Not
an **instance** (sense 2: a def on a board, with a source and a controller) and not
an object; a `TokenDefinition` in particular is the description a token is created
*from*, which is why a creation's kind is asked of the def and never of an
object (`EventPattern::CreateTokens`). → `types/effects.rs`,
`types/replacement.rs`.

**applied set** — the `ReplacementInstanceId`s already applied to this group,
CR 614.5's memory for one event. Declining an optional effect is tracked
**separately**: CR 903.9b is exempt *and* optional, so a decline recorded in the
applied set is a hang. A **decomposition** inherits this set and so does a
**rider** — the rest of a replacement's effect is "a modified event that may
replace that event" — while a *contained* event starts a fresh one. See
**lineage**; a rider given a fresh set was RE-4's loop.

**retype** — to change the type of every unit a mana production carries and
nothing else about it: CR 106.12b's "tapped for mana of a specific type"
replacement, `GameActionTemplate::ProduceMana` with `ReplacedAmount`, and
`pipeline::substitute`'s leg for it. Deep Water's "produces {U} instead of any
other type" retypes; Contamination's "instead of any other type *and amount*"
does more than retype, and is the same template with a `Fixed` amount. A
retyped restricted unit keeps its restriction (CR 106.6).

**ladder** — CR 616.1a–e's ordered classes, walked top-down: the first non-empty
step decides the whole question and everything below it is not a choice the
player has yet. `ReplacementClass` derives `Ord` in the rule's order, so the
minimum present class *is* the first non-empty step.

**outer event** / **inner event** — a pair, and only where the CR names both.
CR 121.2a's "instruction to draw multiple cards" is the outer, `DrawCards`; the
individual draw it is carried out as is the inner, `DrawCard`. Different cards
watch each — Alms Collector the instruction, Thought Reflection the draw — and
the rule that keeps them apart is the printed one: *count how many times the
word "draw" is used*. CR 701.8's destruction and the graveyard move it proposes
are the same shape and the older instance; the move is decided with the
destruction, against the batch's one board (item 248). Not a general layer of the design:
an outer exists when a rule gives the instruction its own replaceable identity,
and `EffectPrimitive::Mill` deliberately has none. → `engine::actions::GameAction`.

**lineage** — which CR 614.5 applied set a proposed event starts from. An event
derived from another either **continues** its parent's set or starts a fresh
one, and §3.2d's discriminator is whether the derived event is *the original
in modified form* — a decomposition is, a rider's proposals are, an event the
replacement merely *causes* to be nested (an entry inside a creation) is not.
Answered at the call — `perform_action`'s `lineage` argument, threaded by
`execute_actions_decomposing`; `Rider::lineage`, handed to a rider's proposals
by `resolve_rider` — never inferred from the event. → `replacement-architecture.md`
§3.2d, §4.1a.

**decomposition** — one event expressed at finer grain, which **continues** the
lineage: CR 121.2's "draw N" carried out as N individual draws. The engine's
only instance, and the reason there is one is that CR 121.2 says draws happen
one at a time and no other rule says it of its own plural. Without the
continuation, Teferi's Ageless Insight re-applies to its own output and the
recursion does not stop. → `GameState::execute_actions_decomposing`.

**containment** — a *different* event that a performed event caused, which
starts a **fresh** lineage: CR 120.3a's life loss inside damage, an entry caused
by a token creation, anything a **rider** proposes. The common case, and what
plain `execute_action` gives. The card-authoring rule that follows: whatever a
printed "instead X and Y" needs CR 614.5 to cover belongs in the rewrite, not in
the rider — §3.2d, corrected twice.

**rider** — CR 615.5's "and" clause on a replacement effect — Reverse Damage's
"you gain life equal to the damage prevented this way". `Rider`. Riders resolve
after the performed event, never mid-loop, and are unconditional once queued
(CR 615.12).

**bucket** — **(1)** a recipient slot in an `allocate` decision: one blocker in
a damage assignment, one color in a generic mana payment, one member across
which a 615.7 shield's remaining amount is split. **(2)** The replacement effects
one **step** of CR 616.1's ladder offers together, among which the affected
object's controller or the affected player chooses: RE-5's "a bucket of
commuting multipliers", and what `ordering_cannot_change_outcome` asks about,
whether their order can matter. A bucket over an entry is the effects offered
for an entering object, and `EntryWrites` is what they can write on it. The
CR never uses the word; its ladder's rungs are steps, and a bucket is what one
step offers. A note here once said the word was retired from the ladder; the
code kept it, so it is defined instead.

**acid test** — the one board in a phase whose failure mode is a **hang or a
crash rather than a wrong number**, written first and named in full so it cannot
be quietly deleted. Two Thought Reflections (RE-2) and the CR 614.5 lineage are
the original: get the applied set wrong and the engine does not answer badly, it
recurses until the stack ends. So the test carries a derived bound as well as an
assertion — `execute_actions_decomposing`'s depth check — because a test that
cannot fail is not a test. **Not a synonym for "the important test"**: a board
that fails as a wrong number, or as an unexpected prompt, is an ordinary
regression however much the phase turned on it.

**frame** — a computed `EffectiveCharacteristics` snapshot of one object. Two
scopes, one meaning: the layer walk's frame for an object on the board, cached
per `layer_epoch` under a descending layer **ceiling**; and `EntryFrame`, CR
614.12's look-ahead — the object *as it would exist* on the battlefield, built
at most once per pipeline iteration. → `engine/layers/board.rs`,
`engine/replacement/lookahead.rs`.

**existence** — one object from the zone change that made it until the next,
which ends it: a moved object is a new object (CR 400.7). An `ObjectRef` names
one, the object's id, which every existence shares, with its
`zone_change_epoch` (**epoch** (2)). "The existence it is now" is the object's
current one, `object_ref`. A record names the existence its event was about,
the one a performer gives it (`existence_for_record`), so a trigger on the
record remembers that one, even when the object moved again later in the same
event; an existence that has ended is read through its **LKI**. →
`types/ids.rs`; `cr-coverage-audit.md` §4c, "An object's existence".

**LKI** — an object's last known information (CR 113.7a, 608.2h): the
existence that left its zone (CR 400.7) together with its **frame** as it last
existed there, the type `Lki`. The **LKI store** (`GameState.lki_store`)
holds one per existence that ended with its move framed, for the game; a
departure record carries the same one, and so does damage a source deals
after it left (`source_lki`). `lki` reads the store.
A frame alone has no identity, so it is not an LKI; and an LKI is never
"departed", which is a player. → `types/triggers.rs`;
`triggers-architecture.md` §6.1, and §3.11 for what TR-4a adds.

**keeper** — anything that reads an object later: a triggered ability
waiting to be put on the stack, a stack entry, the resolving object, or a
delayed trigger waiting for its event. Each reads its source, and a trigger
the objects of its one triggering event too, so a batch frames one of them
that leaves for the LKI store, where the keeper reads it (CR 113.7a,
608.2h). The project's word, from the field it once held. → `LkiKeeper`,
`engine::triggers::dispatch`.

**entity** — a permanent's state on the battlefield, `PermanentState`: what the
battlefield map holds for an object there. Its controller, tapped status,
counters, timestamp and `entered_as`, everything that belongs to the permanent
rather than to its characteristics, which are its **frame**. The *would-be
entity* is the one the CR 614.12 look-ahead builds for an object still
entering. `PermanentState::entering` builds both, so the look-ahead cannot
predict a permanent the performer would not place
(`replacement-architecture.md` §3.5).

**edit** — one change to one characteristic, `CharacteristicChange`, made at
one of two placements: as a permanent enters ("enters as", held in
`PermanentState::entered_as` and not copiable, CR 707.2's last sentence), or
inside a copy, where CR 707.9b makes it part of the copiable values
(`CopyException::Modifies`). Where it is made decides whether it is
copiable, never the edit. → `replacement-architecture.md` §3.5;
`copy-effects-architecture.md` §4.1a.

**placement** — where an **edit** is made, which decides whether it is
copiable: the entry placement or the copy placement. An arm lands with its
first placement's card, and `CharacteristicChange::has_entry_placement` says
which arms an entry may make. → `replacement-architecture.md` §3.5.

## The layer system (CR 613)

**walk** — one run of `compute_characteristics` over CR 613's layers for one
object, producing that object's frame. A *walk input* is anything that would
change its answer, which is what bumps the epoch.

**epoch** — **(1)** `GameState`'s `layer_epoch`, bumped by anything that changes a walk
input. A frame computed at the current epoch is a hit; anything older is
recomputed. It is the cache key, not a clock. **(2)** An object's
`zone_change_epoch` (`ZoneChangeEpoch`): which existence of it this is (CR
400.7). `arrive_in_zone` stamps a fresh one at every move, so an `ObjectRef`,
an id and an epoch, finds the object only until it moves again. A zone-change
record names the existence the move made by it
(`replacement-architecture.md` §2b.5).

**memo** — the frame cache itself, and what `fuzz_games`' `memo_hits` counts.
One walk fills every member's frame at its epoch, so the next object asked is a
hit. → `engine/layers/compute.rs`.

**working set** — written **W** where the docs reason about it. The objects
one layer pass computes frames for,
and the unit `Board::members` holds. Not "everything in the game" and not "the
battlefield": it is *every object some registered row can reach*, derived from
the rows rather than listed — the battlefield in CR 613.7 timestamp order,
then the entering object, then whatever a `Fixed` row names, then (since LJ)
the objects in the zones `RegistryScopeSummary::reachable_zones` names. An
object outside it is a **non-member** and gets its printed characteristics plus
its own CDAs, which is exact precisely because no row can reach it.
→ `engine/layers/board.rs::Board::seed`, `layers-architecture.md` §13b
decision 2 and §13c.

**seed** — two related things, and the walk does both at layer 0. To *seed the
working set* is `Board::seed`: decide which objects the pass computes frames
for at all, before any layer runs (see **working set**). To *seed a frame* is
`seed_frame`: fill one object's frame with its **printed** characteristics —
the card's own types, colors, P/T, abilities and keyword flags — which is what
every layer then modifies. The noun is the value before any effect has touched
it, which is why "the seed" and "layer 0" name the same moment.
→ `engine/layers/board.rs`, `layers-architecture.md` §13b decision 2.

**ceiling** — the layer a frame was computed *up to*, and the termination
argument for `compute_characteristics` re-checking ability existence at every
layer: each re-check reads a strictly lower ceiling, so the recursion descends
and cannot oscillate. Not an optimization. → `layers-architecture.md` §5.2.

**attachment** — an Aura, Equipment or Fortification, as the object that is
attached (CR 701.3a); the CR has no noun for it. The `attachment` of
`GameAction::Attach`, `GameAction::Unattach` and the `Attached` and
`Unattached` records, beside its **host**. → `triggers-architecture.md` §3.3.

**host** — the object an Aura or Equipment is attached to; as an `ObjectSet`
arm, `ObjectSet::Host` resolves `attached_to` during the walk. Named `Host`
rather than `AttachedTo`, whose longer form read as "the things attached to me"
— the wrong direction — and because "host" is what every attach site already
called it. → `layers-architecture.md` §13a decision 4.

**reach** — the zones a row's `ObjectSet` can name an object in, as a
`ZoneSet` read off the row without touching the board. The union over the
registry is `RegistryScopeSummary::reachable_zones`, and what makes it a union
of *syntax* rather than a search is why the zone lives on `ObjectSet::Filter`
and not as an `ObjectFilter` leaf. → `types/zones.rs`, `layers-architecture.md`
§13c decision 3.

**donor** — in a copy effect, the object whose copiable values are copied *from*
— Mirrorweave's target, Cytoshape's chosen permanent. The word exists because
`exclude_donor` needed a noun for the thing a copy must not also be applied to.
→ `copy-effects-architecture.md`.

## The turn structure (CR 500, 614.10)

**drain** — the **verb**, and `engine::turns::drain` is the loop that does it:
propose the next unit of turn structure, and if it does not begin, propose the
one after it, until one does. Named for what it consumes rather than for what
it produces — each pass spends something that cannot be spent twice (a queued
extra turn, a place in the rotation, a plan entry), which is also the
termination argument. One call to `advance_turn` is one drain and ends at one
**position**. → `engine::turns::drain`.

**drainer** — the **thing** that drains: `advance_turn`, as opposed to a step
function. The distinction is CR 614.1b's — "skip" is a replacement effect, so
the next unit in CR 500.1's sequence is not necessarily the one that happens,
and a function that returned "the next step" would be answering a question the
rules do not have. → `replacement-architecture.md` §9's RE-1.

**position** — where the drainer *stops*: a step, or a main phase, which has
none. Not a synonym for unit — a phase with steps is a unit and never a
position, since it is entered together with its first step. The word is load-
bearing in fixtures, which count positions to walk a turn: with no attackers
a turn is **ten** of them, because CR 508.8 refuses three combat steps. →
`engine::turns`.

## Words that are not about one subsystem

**referents** — what a text's words for itself mean where it is read: "you"
(CR 109.5), "this" (CR 113.7a) and its owner, and the instances of "target"
announced so far. The one `ObjectFilter` table reads them through
`FilterReferents`, which each asker implements: `FilterPlayers` in the layer
walk, `TextReferents` for a selection or an effect, `TriggerReferents` for a
trigger. → `layers-architecture.md` §3.4.

**demand** — what a cost asks of mana: its pips, by the one type that pays
each, and its generic mana (`ManaDemand`, from `ManaCost::demand`). A pool or
the inventory meets it; `ManaDemand::less` is what is left once some mana has
paid. → `types/mana.rs`.

**spelled** — how a fact is *written* in the tree, as opposed to what it means.
"CR 113.6 was spelled as which function calls it" says the rule was real and
enforced and had no name: `register_static_effects` ran only from
`place_on_battlefield`, so "a static ability functions on the battlefield" was
true by construction and appeared nowhere as a statement. The word is doing
work a reviewer needs, because the two are not the same defect — a rule spelled
somewhere odd is *correct and unfindable*, where a missing rule is wrong. Most
of this project's refactors are re-spellings: the behaviour is already right
and the change is where a reader would look for it.

**person** / **agent** — who plays a seat, which the engine does not ask:
since `codebase-state.md` item 193 it offers both the same list and tells
both what it rejected (`Reask::Because`). An *agent* is a program
(the random provider, a harness's policy, a test's script), and not choosing
a rejected action again is its own policy. A *person* plays through a client,
may take a canceled action again (CR 732.2), and is the seat full control
and auto-yield are for. Not *player*, the CR's word for whoever plays.
→ `decision::question::RejectionReason`, `autopilot::random`.

**yield** — a person's standing pass, Arena's word and not the CR's: until
the turn ends, until the stack changes, or until their own next turn. Set at a
priority prompt, with that prompt's pass, and answered by `AutoYield` at the
seat's priority prompts while it holds; under full control the seat's prompts
never reach it. → `autopilot::auto_yield`.

**dispatch** — CR 603.2's first instant, run once over a window of records:
when the outermost batch closes, or at an emission outside any batch. It finds
the objects whose triggered abilities read any of the window's record kinds,
asks each of those abilities about each record (the *matcher*), queues a
`PendingTrigger` for every match with one `AbilityTriggered` record, and
resolves a mana ability's trigger at once (CR 605.4a). Placement is the second
instant. → `engine::triggers::dispatch`.

**matcher** — the question dispatch asks one triggered ability about one
record: does the record fit the ability's trigger event (the arm, its subject,
its players), and do its once-each-turn limits and its intervening "if" (CR
603.4) let it trigger? Yes queues a trigger. One of the few readers that may
branch on a zone change's `act`, with the replacement pipeline, the history
writer and a resolution's "discarded this way" count.
→ `match_def` in `engine::triggers::dispatch`.

**multiplicity** — CR 603.2c's question about one arm: does it trigger once
per matching record, or once per window in which any record matched? The rule
is "an ability triggers only once each time its trigger event occurs. However,
it can trigger repeatedly if one event contains multiple occurrences", so a
wipe of three lands is three triggers for "whenever a land is put into a
graveyard" (`PerOccurrence`) and one for "whenever one or more lands are put"
(`OncePerEvent`). A third answer, `OncePerSubject`, is "one or more ... on a
creature": one trigger for each object or player the window's records are
about, which only the counter arms can carry (TR-5b). Distinct from the
**occurrence** it counts, which is what the
arm says one of its events is (one **triggering event** that
`triggering_events_in` returns: a record for most kinds, an attacker for
the attack arm, a blocker, a block or a blocked creature for the block
arm, a counter for the counter arms).
The CR gives the occurrence a name and the choice between the two none, so this
one is the project's. → `Multiplicity`, `triggers-architecture.md` §4.4.

**trigger condition** / **condition** — CR 603.1's phrase and the engine's
word are not the same thing. A **trigger condition** is a triggered ability's
when-clause — "whenever a creature dies", the thing the dispatcher matches a
record against (`TriggerCondition`, whose arms are `TriggerEvent`s). A
**condition** is the engine's generic predicate over game state (`Condition`),
which meets a trigger at exactly one place, CR 603.4's intervening "if". The
two types keep their names: the clash is with the generic one, at 149
occurrences in `mtgsim/src`, so the rename that would settle it is *that*
type's to *Predicate* and its own PR. → `types/triggers.rs`,
`types/effects.rs`; `triggers-architecture.md` §3.2.

**diagnostics rows** — the counts `Diagnostics` keeps, when they are being
written about rather than printed. *Row* and never *counter*, because CR 122's
counter is an object on a permanent or a player and the struct was renamed out
of that collision in `9486ccf` — which deliberately left the printed row names
alone. So `fuzz-record.md`'s printed names and the "every counter" cells in
its tables stay as they are, the record being keyed on them, and prose about
the struct says rows. → `state/diagnostics.rs`.

**binding** — what a pending or stacked trigger remembers about its event:
the def, which of the condition's events matched, and its **triggering
events**, each the record that holds it, copied whole, with its
**participants** as `ObjectRef`s (id and epoch). "That creature", "that player" and "that many" are read back
through that event's projections at resolution, so there is one copy of every
fact and the frame comes with the record. → `TriggerBinding`,
`engine::triggers::binding`.

**event role** — the part an object played in a triggering event: a damage
record's source and recipient, an attack's attacker and what it attacks, a
block's blocker and attacker, a targeting's target and the spell or ability
that chose it, an attach's attachment and host, or the one object of a record
about one. On an arm that reads either side of a block, the **other
combatant** is the creature across it from this one (TR-5c). Each
instruction that reads a triggering object names the event role it means,
since CR 608.2c leaves the antecedent of "that creature" to the text. The
project's words, always both: a bare "role" is the Role tokens' (CR 111.10),
and "party" is CR 700.8's. Called *participant* until TR-5e's review
(2026-10-16). → `EventRole`, `TriggeringEventObjects`,
`triggers-architecture.md` §12 (TR-5a).

**antecedent** — which object a word in an ability's text means: "this", the
object whose ability it is, or the object with an event role in the
triggering event. A condition, a recipient and "defending player" each name
one, read as CR 608.2h reads the object. Called *ConditionObject* until
TR-5e's review (2026-10-16). → `ObjectAntecedent`,
`ConditionReferents::object_for`.

**triggering event** — one event that triggered an ability: one occurrence of
its trigger event (CR 603.2c), with the record that holds it and the objects
it is about. Not the **trigger event**, CR 603.2's name for what an ability
watches for, which the engine spells `TriggerEvent`: the trigger event is the
condition, the triggering event is what happened. A trigger on each event
binds one; a "one or more" trigger binds every one in its window. →
`TriggeringEvent`, `TriggerBinding::triggering_events`.

**elision** — the engine declining to ask a prompt whose every legal answer
leaves the same game, with the conditions under which that stops being true
written beside it. The project's word, from `cost-architecture.md` §3.4 and
`codebase-state.md` item 47 — `pipeline::ordering_cannot_change_outcome`
skips CR 616.1's prompt when no order can change the outcome — and not
Rust's, where it names the compiler filling in omitted lifetimes. Two things
it is not: a *forced* prompt, which has one legal answer and which `decision::ask`
declines under the same rule (A4e); and a decorator *answering* such a
prompt, which is a second home for one fact (`backlog.md` §2.22, rule 1).
An elision always carries its expiry conditions, because the theorem that
licenses it is about the symbols the engine pays or the fields a filter
reads today, and the phase that widens either owes the prompt back.

**quadrant** — one of the four buckets CR 702's 189 keyword abilities fall
into, on two axes: does the engine **branch** on the keyword or **execute** it,
and does it take a **parameter**? The map decides what a keyword *is* in this
codebase, and the four answers are four different types:

| | no parameter | parameter |
|---|---|---|
| **branch** | ① a `FlagKeyword` — flying, trample, vigilance | ② a set of *values* on the frame — protection from [quality], [type]walk |
| **execute** | ③ a plain `AbilityDef` — storm, prowess, devoid | ④ an `AbilityDef` with arguments — equip [cost], ward [cost], cycling [cost] |

Quadrant ① is `types::keywords::FlagKeyword`, 16 variants, every one consumed
by combat, SBA, casting or damage; it is a **characteristic**, so `seed_frame`
seeds it from the card and Layer 6 writes it through
`EffectModification::GrantFlagKeyword`. Quadrants ③ and ④ are ordinary
abilities on `CardData::abilities`, granted through
`EffectModification::GrantAbility`. **Quadrant ② has no representation yet** —
it lands with the first card that needs one.

Why the split is load-bearing rather than taxonomy: a fieldless variant cannot
hold what a ②/④ keyword is *made of* (CR 702.6d lets one permanent have
several equip abilities at different costs), and a quadrant-① keyword is not
an `AbilityDef`, so **anything that reasons over abilities does not see it** —
which is `codebase-state.md` item 237, CR 113.6 not reaching a graveyard card's
printed flying. → `types/keywords.rs`, whose doc comment has the per-keyword
detail and the five variants that were removed; `codebase-state.md` "Before
Layers" item 10.

**arm** — a variant of a closed enum, and by extension the `match` arm that
handles it. `Rewrite` and `EventPattern` grow by arms, each needing the CR rule
that permits it; **an arm the pipeline cannot apply is worse than a missing
one**, which is why `RetargetSpec` shipped three and not four. →
`replacement-architecture.md` §3.2a.

**leg** — one of the alternative routes a gate has to cover. Discovery off an
object's effective ability list has three — printed, granted, copied — and a
gate that grows a new route without growing a leg on every gate is dead code
that looks live.

**sweep** — an iteration over a zone, usually the battlefield, performed for one
rule. Routing a sweep through the chokepoint makes its order observable, so it
needs a deterministic one even where the old direct-write loop did not: the
battlefield table's walk, in id order.

**departed** / **departing** — a player who has left the game (CR 104.5), and
the objects and effects that were theirs. The CR's own phrase is "a player who
has left the game"; this is the adjective form, and it is the word `fuzz_games`
already prints in "Departed-owned permanents". **It says nothing about *why***
— every loss is a departure, and so is a concession — and it is scoped by
CR 800.1: at two seats a departure ends the game, so nothing is ever *about* a
departed player there. → `engine/leaving.rs`; `GameState::is_multiplayer`.

**atom** — one atomic test in the spec corpus: a single checkable claim read off
the CR, with an id like `ATOM-614.9-001`. Tests claim atoms with `// COVERS:` at
write time, and a phase reads its rules' atoms when it starts (`specdb.py next
--rule`). → `engineering-practices.md#the-spec-database`.

**trace** — one game's records from the trace sink, a JSON object per line,
and the file that holds them; a *trace page* is tier 1's hand-authored walk
and a trace is what tier 2 writes. The two meet at the spine. →
`engineering-practices.md#trace-pages` and `trace-pages.md#the-trace-sink-and-the-engine-map`; `state::trace`.

**sink** — the trace sink, `TraceSink`: the one writer every emit point's
record goes to, shared by every branch of a game and off by default. An
observer and never a participant — it draws from no rng, asks no provider and
changes no control flow, and the check is `IDENTICAL` counters with it off
and on. → `state::trace`'s module doc.

**emit point** — a site where the engine hands the sink a record: the batch
(`execute_batch_inner`), the CR 616.1 iteration (`apply_replacements`), the
layer walk (`compute_characteristics` and its entering and LKI forms), the
decision boundary (the four `*_at_decision_boundary` functions, and the priority loop's
rejection) and the performed event (`emit_event`). Not an *emitter*: an
emitter announces a performed event to the log and there is one per event
(`announce_zone_change`); an emit point observes and announces nothing. →
`state::trace`.

**spine** — a trace page's step rows, one per read, each labelled by what it
consulted: what the sink generates and `plans/trace_spine.py` renders. Not the
page — the map's questions, the comparison table and the closing section are
the *argument*, and stay authored. → `trace-pages.md#the-trace-sink-and-the-engine-map`.

**fork** — a clone of `GameState` taken so that one game can go two ways from the
same point: a search forks at a decision and plays an answer on the fork, and
from then on neither side sees what the other does. A search takes one per
decision, so most of a fork is shared rather than copied: each card's data and
ability list, each registry row until one side writes it (`Arc::make_mut`), the
object store, the battlefield and the stack a chunk at a time, and
the event recorder's stream up to the fork, after which each side records its
own. `Game::resume_turn_at_priority` finishes the turn a fork was taken in. What a
fork may cost is floors 2 and 3 (`engineering-practices.md#the-floors`), which the
clone tests hold in CI at every decision. → `events::recorder`, `DurationRegistry`,
`shared_stores`.

**chunk** — of a store a fork shares (`state::shared_stores`): 32 consecutive
ids of an `ObjectTable`, or 32 items of a `SharedList`, behind one `Arc`. A
clone copies a pointer per chunk; a fork's first write into one copies it,
and an item in it held as `CopiedAlone` is copied only when written. Not
the history log's chunk of rows, which is the same idea over a log of events.
→ `clone-architecture.md`.

**branch** — of a trace, which fork of a game a record was written by, the
number every record carries beside `seq`. `TraceHandle`'s hand-written `Clone`
is the fork marker: a `GameState` clone takes a fresh branch and writes one
`fork` record naming both. Not *lineage*, which is which CR 614.5 applied set
a proposed event starts from, and not the verb the quadrant map uses for what
the engine does with a keyword. → `state::trace`.

**newcomer** — an object a window brought to where it is: somewhere else
immediately before the window's event, since a window is one event
(`window_newcomers`). One off the battlefield whose every functioning trigger
is on itself moving is filed in `newcomer_trigger_sources`, since only the
window that brought it can trigger it, so the dispatch gate asks it then and
not after. → `triggers-architecture.md` §4.2.

**settlement** — of the layers: what their output changed since the last one,
announced — each change of control (CR 603.10d), then each combatant removed
that can no longer be in combat (CR 506.4) — at an outermost batch's head and
close, at each pass of the state-based check and in the cleanup step, gated on
the layer epoch. Not `settled_holds`, a condition asked of the finished board
outside the walk, and not `settle_game_result`. → `engine/layer_settlement.rs`.

**scenario** — a board written as text, a `.scenario` file: the loader builds a
game from one (`scenario::build`), the save writes a game as one
(`scenario::write`), and `fuzz_games --scenario` starts every game from one.
→ `setup-architecture.md`.

**replay** — a game played again from its decision log, every seat stopping at
every priority point and asked each line's question in turn. A line names what
it chose rather than where the option sat, so a later build replays a record
until the game itself differs. → `state/decision_log/mod.rs`,
`setup-architecture.md` §7.2.

**outlet** / **fodder** — a mana ability whose cost sacrifices ("Sacrifice a
[filter]: Add mana"), and the permanents its filter matches: the mana check
uses an outlet once for each piece of its fodder (CR 701.21a), and outlets of
one ability share theirs. → `oracle/mana_supply.rs`.
