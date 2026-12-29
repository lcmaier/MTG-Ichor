# Handoff — `values-chosen-at-resolution`, the design note (first of three)

**Names, since the name sweep of `types/effects.rs` (#350, 2026-12-28).**
The renames are applied below: the choose step is `EffectPrimitive::Choose`
holding a `Choice` (`ChooseValue` and `ValueChoice` when this note was
written), asked of its `Choosers`. Five things this note still describes are
gone, and a passage on one reads as history:
- the edict's own types (`EffectRecipient::ChosenBy`, the struct then named
  `Choice`, `ChoiceScope`, `ChoiceSide`, `Pick`, `PickCount`): an edict is
  `EffectRecipient::Choose { choice: Choice::Objects { .. }, choosers }`
  under `Sacrifice { sacrificed_by }`, and "sacrifices all" is `Sacrifice`
  over `FilteredPermanents`;
- `Effect::Remember`: the instruction that makes a delayed trigger says
  what it refers to, as its recipient (`.referring_to(..)`), and
  `EffectRecipient::MovedOrMadeThisWay` is what the instruction before it
  moved or made;
- `TurnOrderStart`: `PlayersInTurnOrder::starting_with` is a `PlayerRef`;
- the choose step's fields `what` and `how`: `choice` and `choosers`;
- "its controller" as `PlayerRef::NamedBy`: `PlayerRef::ControllerOf`.

**Opened 2026-11-14** on `choices/value-chosen-as-an-effect-resolves` off
`7f0e97ef` (#328's merge), as `roadmap-v2.md` §3a step 5, row
`values-chosen-at-resolution`: the last design in `choices-architecture.md`.
This file is the design note, reviewed before the build; the row's last PR
deletes it. Every count and line below was read against `7f0e97ef`.

**Revised after the design stop's fresh read** (the `owner-review` agent,
2026-11-14), and **at #330's first review round (2026-11-15)**:

- **Decisions 4 and 5 are settled, both A** (the owner): item 292 comes
  forward, and the row is three PRs.
- **Decisions 1 to 3 are rewritten.** The first draft sorted its shapes by
  how a card's sentences are built: a choice "in a sentence of its own" was
  one type and a choice "inside the verb's clause" another. The review asked
  for what the game piece does instead. There is one shape now: a step
  chooses, the answer is kept, later steps use it.
- **The number comparison is one generic leaf**, where the first draft added
  `PowerAtLeast` alone.
- **At the second round (2026-11-15), decision 1 is settled: A**, a name the
  card gives.
- **At the third round (2026-11-15), decision 2 is settled: A**, every
  choice is a choose step. The owner asked why a name is text and not an
  enum, and decision 1 proposed an enum for the name's type.
- **At the fourth round (2026-11-15), the name is an enum** (the owner).
- **At the fifth round (2026-11-15), decision 3 is settled: A**, looked up
  where the step runs.
- **At the sixth round (2026-11-15), the number comparison is one filter
  with a labelled comparison.** Every decision is taken, and the build
  starts.

**The first row is built** (PR #330, 2026-11-15), as
`choices-architecture.md`'s stub records under
`value-chosen-as-an-effect-resolves`, with where it differs from this note.
What is left for this file's two other rows:

- **`several-choosers-at-one-step`** (item 429): its design note is
  [the second row](#the-second-row--several-choosers-at-one-step-the-design-note),
  opened 2026-11-17. Its first PR landed as #334.
- **`secret-choices-and-votes`**, that row's second PR, split at
  [the third stop](#the-third-stop--secret-choices-and-votes-the-note-amended)
  into two: `secret-choices-and-words` landed as #336 and
  `votes-in-turn-order` as #337. Its last PR, `separate-into-piles`,
  landed as #338, which filed what was left of the second row's "Filed
  at the close-out" (each bullet there says where).
- **`values-kept-past-the-resolution`** (item 428): its design note is
  [the fourth stop](#the-fourth-stop--values-kept-past-the-resolution-the-design-note),
  opened 2026-12-04, at its design stop.

The shapes below are the note's. As built, each choose word is a method
on its chooser (`you().choose_a_number(0, 10)`, since #342), a kept choice is read with
`the_chosen_number()`, `color(the_chosen_color())`, `the_chosen_objects()`
and their siblings, and the enum the note calls `ChoiceName` is `ChoiceKind`
(the question types became `Decision*` in #331).

## The model: choose, keep, use

A resolving spell or ability is a short list of steps, run in the order
printed (CR 608.2c). This PR adds one kind of step and one small store.

- **Choose.** A step asks a player for something, or draws it at random,
  and does nothing else.
- **Keep.** The answer goes into the resolution's list of choices, under a
  name the card gives it. The list is empty when the spell or ability starts
  to resolve, and is thrown away when it finishes.
- **Use.** A later step reads a name wherever it would otherwise hold a
  plain value: what it acts on, a number, or a filter's color, type or set
  of objects.

| Card | Its steps |
|---|---|
| Expel the Interlopers | choose a number from 0 to 10, kept as `number` → destroy each creature with power at least `number` |
| Duneblast | choose up to one creature, kept as `spared` → destroy each creature not in `spared` |
| Feast of the Victorious Dead, its counters | choose any number of creatures you control and split the counters among them, kept as `fed` → put each one's share on it |
| Gluntch, the Bestower, its draw | choose a player, kept as `drawer` → `drawer` draws a card |

**What of a card's English still reaches the engine**, each because a rule
turns on it:

- the order of the steps (CR 608.2c);
- "target" against "choose": a target is announced as the spell is cast and
  checked again as it resolves (CR 115, 608.2b), a choice is made as its
  step runs (608.2d). That split is #326's;
- who chooses: you, another player the card names, or no one, at random.

Nothing else does. Whether the card says "it", "that creature", "the chosen
creature" or "the rest", and whether it chooses in a sentence of its own or
inside the verb's ("distribute … among"), the steps are the same.

## Where the work sits

All of it is inside one stack object's resolution, the RESOLVE step of
`engine-map.md#11-the-path-in-one-sketch`: `resolve_top_of_stack` →
`resolve_effect` → each step in turn. Today a step can choose objects as it
applies (decision 8, landed in #326: `EffectRecipient::Choose`, asked
through `ChooseWithoutTargeting`), and nothing after it can name what it chose.

Off that step, the filter table (`engine/object_filter.rs`) gains the
generic number comparison and a plain "one of these objects" leaf, and
every client reads the new kinds: the dev GUI's words, the decision log,
setup lines, the why panel and the random agent.

## The intake

`python plans/check_state_of_play.py --slotted values-chosen-at-resolution`
lists two items and no backlog entries:

- **Item 425, "a player chosen as an effect applies is refused"**
  (`codebase-state.md`, Deferred Migrations). `chosen_by_the_controller`
  (`engine/resolve.rs:662`) refuses a `Choose` over players, and no choice
  reaches `resolve_player_for_self` (`engine/resolve.rs:3461`). Taken:
  decisions 1 and 4. Sized ~40–80; inside decision 4's 60–100.
- **Item 426, "'it' after a choice made as the effect applies has no
  word"**, which makes the registry refuse a chained change on a choice
  (`cards/authoring/instructions.rs:382`). Taken: decision 1. Sized ~80–150;
  re-counted at 70–120.

Two more come in:

- **Item 394, most of it.** Item 394 ("a filter compares only power, and
  only to a fixed number") is slotted to step 9's cheap gaps. Expel needs
  power compared to the chosen number. Decision 3 builds that as the one
  leaf every such comparison is, so power and toughness, each three ways and
  against any amount, land here; mana value follows when the type that says
  which number is read gains it (step 7), and "tapped" stays slotted.
- **Item 292, settled (decision 4).** "A one-player instruction whose
  player is gone acts on its controller instead", slotted to step 7's
  `resolution-recipients-and-amounts`, its second PR. Its verdict of
  2026-10-22 says unreachable because every registered card that targets a
  player has that one target. Vindictive Lich (#319, 2026-11-07) changed
  that.

## Counted

### The cards

Every number here is `plans/references/chosen-value-readers-census.py`
(committed with this note) over `cast-census.py`'s cache of the
Commander-legal paper corpus, fetched 2026-10-05, 32,115 cards; read
2026-11-14. Its population is `choice-kinds-census.py`'s "value at
resolution" rows with piles and votes left out: **223 cards**. Every row
under 40 was read by hand, and so were the 37 player cards.

| Kind | Cards | In `tdc` | Example |
|---|---:|---:|---|
| a creature type | 54 | 0 | Kindred Dominance |
| a card name | 46 | 0 | Cabal Therapy |
| a player, not targeted | 38 | 1 (at random) | Gluntch, the Bestower; Territorial Hellkite |
| a color | 26 | 0 | Wash Out |
| a word with no rules meaning | 17 | 0 | Extinction Event's "odd or even" |
| a basic land type | 15 | 0 | Terraformer |
| a number | 12 | 1 | Expel the Interlopers |
| a type, keyword or color out of a printed few | 9 | 0 | Linvala, Shield of Sea Gate's "hexproof or indestructible" |
| a card type | 7 | 0 | World Queller |

**Who chooses.** The controller on 188; another player the text names on 6
("target player chooses a card name", Petra Sphinx; "target opponent chooses
a number", Choice of Damnations); no one, at random, on 13 (12 players,
Blitzwing's keyword); each player or each opponent in turn on 16 (CR 608.2e:
Patriarch's Bidding, friend or foe, Seize the Spotlight). The last are
several choosers at one step, a vote's walk without its count.

**What reads the value afterwards.** A card can sit in several rows;
"lasting" is a duration or a later event in the same clause.

| Reader | Cards | Lasting | Example |
|---|---:|---:|---|
| a filter over cards in a zone (a hand, a library, a graveyard, what was revealed) | 62 | — | Cabal Therapy's "all cards with that name" |
| a filter over permanents or spells, read as the step applies | 67 | 39 | Expel's "power greater than or equal to the chosen number"; Kindred Dominance |
| …of those, a "can't", a requirement or a later trigger that reads the filter after the resolution (CR 611.2c's second sentence) | about 10, by hand | all | The Black Gate, Conjurer's Ban, Twins of Discord, Zombie Boa |
| the verb's player: "that player draws", "you and that player each" | 49 (37 of the 38 players) | 26 | Gluntch's "choose a second player to draw a card" |
| a condition: "if that card has the chosen name", "for each player who chose" | 27 | 10 | Predict |
| an amount: "that many", "that much" | 10 | 3 | By Invitation Only |
| a change's own parameter: "protection from the chosen color", "becomes that type", "gains that ability" | 47 | 44 | Akroma's Blessing; Terraformer; Linvala |
| inline: chosen inside the instruction that uses it | 34 | — | Mistform Dreamer's "becomes the creature type of your choice"; Wash Out's "permanents of the color of your choice" |

Three kinds have no reader this PR can build with a printed card:

- **A basic land type**: every one of the 15 is read by a change ("each land
  you control becomes that type", "landwalk of the chosen type"), and the
  six other printed "choose a basic land type" choose as a permanent enters
  (Scryfall, `o:"choose a basic land type" -o:"becomes"`, 6, 2026-11-14).
- **A keyword out of a printed few**: Linvala's and Blitzwing's "gains that
  ability", a change's parameter.
- **A card name**: 38 of the 46 read a hidden zone (`information-model`'s),
  and the other 8 are lasting ("spells with the chosen name can't be cast",
  Conjurer's Ban) or linked (step 6). None is writable with this PR's steps.

And the word: 12 of the 17 sort each player by a word (friend or foe) or ask
each opponent, which is the several-choosers walk; "odd or even" (5) reads
mana value or power by parity, a predicate of its own.

### The objects, by what the next step does with them

Of the 75 cards whose controller chooses a permanent as an effect applies
(#326's census), 68 name the chosen object again. Read by hand for what the
card then does with it (`choice-kinds-census.py --names` on the family,
2026-11-14):

| The chosen object, after the choice | About | Example |
|---|---:|---|
| is what the next step acts on: "it gains", "put … on it", "untap it" | 13 | Final Showdown, The Elderspell, The Nipton Lottery |
| is what the next step spares: "destroy the rest", "each creature not chosen" | 11 | Duneblast, Last One Standing, Celestial Judgment |
| is copied: "a copy of it", "becomes a copy of that creature" | 8 | Cytoshape, Season of Weaving, Polymorphous Rush |
| is named by a lasting effect or a later trigger: "is dealt to that creature instead" | 4 | Gideon's Sacrifice, Azra Oddsmaker |
| deals damage, or has its power read | 2 | Crush Underfoot, Benthic Anomaly |
| the rest: a card in a hand, each player choosing, a choice with a payment | ~30 | Despise, Tunnel of Love, Mudslide |

So most object choices are used for something other than "the next verb
acts on it". The brief's chain ("choose a creature you control; it gets
+2/+2 and gains trample") is printed nowhere in that phrasing (Scryfall,
`o:/choose (a|an|another) [a-z ]*creature[^.]*\. (it|that creature) (gets|gains)[^.]* and (gains|gets)/`,
0, 2026-11-14); The Nipton Lottery's run of steps on its chosen creature is
the printed form.

### A number read off an object, and compared

Scryfall, `game:paper -is:funny`, `total_cards` for each phrase, read
2026-11-15. By phrase, so a condition's "if its power is 4 or greater" is
counted beside a filter's; the grid's shape is the point, not a cell.

| | N or less | N or greater | exactly N | against an amount ("less than", "greater than", "equal to" something read) |
|---|---:|---:|---:|---:|
| power | 176 | 250 | — | 53 |
| toughness | 25 | 24 | — | 15 |
| mana value | 406 | 107 | 76 | 110 |

Queries: `o:/power [0-9x]+ or less/`, `o:/power [0-9x]+ or greater/`, the
same two for `toughness` and `mana value`, `o:/with mana value [0-9x]+[ ,.](?!or)/`,
`o:/power (less than|greater than)/`, `o:/toughness (less than|greater than)/`,
`o:/mana value (less than|greater than|equal to)/`. Beside them:
`o:/with (lesser|greater) (power|toughness|mana value)/`, 30 (another
object's number as the amount, Legion Warboss's mentor), and
`o:/(mana value|power) of the chosen quality/`, 7 (odd or even, a different
predicate).

### The rulings read

- Expel the Interlopers (2023-09-01): "The numbers you may choose include 0
  and 10."
- Territorial Hellkite (2017-08-25): "If a player can't be attacked, that
  player can still be chosen at random."
- The Black Gate (2023-06-16): the chosen player "needs only to have the
  most life … as The Black Gate's last ability resolves", and the creature
  "can't be blocked by any creature the chosen player controls, including
  creatures that weren't on the battlefield when The Black Gate's ability
  resolved". A value is fixed as it is chosen, and an effect that outlasts
  the resolution reads the value it was made with.
- Gluntch, the Bestower (2022-06-10): "All three players must be different
  players, although any one of them can be you." A choice excluding an
  earlier one's pick, as Fortunate Few's does.

### The rules

- **CR 608.2d**: choices not made while casting are announced "while
  applying the effect", and no illegal or impossible option may be chosen.
- **CR 608.2c**: instructions are followed in the order written.
- **CR 608.2h** and **CR 611.2c**: information is determined once, as the
  effect is applied; a continuous effect from a resolution that changes
  characteristics fixes its set then, and one that changes the rules keeps
  reading. 611.2c is the rule that *watches* this one: it is why a "can't"
  made from a chosen value must carry the value itself.
- **CR 607.2d**: on a permanent, "the chosen [value]" names the choice its
  linked ability made. That is step 6's, `linked-abilities`; "Linked
  abilities" below says what this note fixes for it.
- **CR 603.7c**: a delayed trigger refers to what the step that created it
  named, players included: Faramir, Prince of Ithilien's "that player"
  reaches its delayed trigger through `Effect::Remember`, once a choose step
  notes what it chose.
- **CR 105.4** (one of the five colors), **205.3m** (the creature types,
  Time Lord the one of two words), **205.2a** (the card types), **700.2e**
  (another player choosing a mode, which `ChoosePlayer` also asks).
- **CR 400.7**: an object chosen and then moved is a new object, which a
  later step does not find unless a rule says so; chosen objects are kept by
  existence (`ObjectRef`), as step 7's decision 1 keeps targets.

## The shapes

What the decisions below recommend, in one place.

```rust
// types/effects.rs

/// The name a choice is kept under, so a later step can read it. Local to
/// one spell or ability. Nearly every card keeps one thing of a kind, so
/// the names are the kinds; a card that keeps two of a kind gets a second
/// name here, with that card (Gluntch's second and third players).
pub enum ChoiceKind { Color, CreatureType, CardType, Number, Player, Objects }

enum EffectPrimitive {
    // …
    /// Choose something as this step runs (CR 608.2d) and keep it under
    /// `name`. Nothing else happens.
    Choose { name: ChoiceKind, what: Choice, how: Choosers },
}

/// What a choose step asks for.
pub enum Choice {
    Color,                                  // one of the five colors
    CreatureType,                           // one creature type
    CardType(Option<Vec<CardType>>),        // one card type, or one of a printed few ("artifact or enchantment")
    Number { least: u64, most: u64 },       // "a number between 0 and 10"
    Player(PlayerSet),                      // "a player", "an opponent"
    Objects(ObjectOrPlayerFilter, TargetCount),  // "up to one creature"; a divided count also splits an amount among them
}

/// Who makes the choice.
pub enum Choosers {
    By(EffectRecipient),  // you, or a target player
    AtRandom,             // drawn from the game's seeded rng; nobody is asked
}

/// What a choose step kept: the answer to a `Choice`, arm for arm.
pub enum ChosenValue {
    Color(Color),
    CreatureType(CreatureType),
    CardType(CardType),
    Number(u64),
    Player(PlayerId),
    Objects { chosen: Vec<ObjectRef>, shares: Vec<u64> },  // `shares` is empty unless an amount was split
}

// A later step reads a name where it would otherwise hold a plain value.
EffectRecipient::ChosenAs(ChoiceKind)  // act on the objects, or the player, kept under the name
AmountExpr::ChosenAs(ChoiceKind)       // the number kept under the name
ObjectFilter::ChosenAs(ChoiceKind)     // an object of the chosen color or type, or one of the chosen objects

// "Creatures with power 3 or greater", "toughness 2 or less": one filter
// for every number read off an object and compared with another number,
// shaped as the counter filter is (`WithCounters { kind, count }`).
ObjectFilter::WithValue { of: ObjectValue, is: ValueIs }
pub enum ValueIs { AtLeast(AmountExpr), AtMost(AmountExpr), Exactly(AmountExpr), LessThan(AmountExpr) }

// state/game_state.rs, on the record of the spell or ability now resolving,
// beside the X chosen as it resolves
pub choices: Vec<(ChoiceKind, ChosenValue)>,
```

Two cards written with them, in the helpers cards use today (`each(filter)`
is "each permanent the filter describes"; `.and` joins two conditions on
one object, as `creature().and(you_control())` is "creature you control"):

```rust
// Expel the Interlopers
sequence([
    choose_number(0, 10),                                                // kept as Number
    destroy(each(creature().and(power_at_least(chosen(Number))))),      // each creature with power at least that
])

// Duneblast
sequence([
    choose_objects(creature(), up_to(1)),                                // kept as Objects
    destroy(each(creature().other_than(chosen(Objects)))),              // each creature other than the one kept
])
```

`other_than` is a new two-line helper for "not one of these", so the
second step reads as the card does; it builds the same filter `.and(non(…))`
would.

## Decisions

### Decision 1 — what a later step names a choice by (item 426)

**Retrofit cost if chosen wrong.** Every card that chooses and then uses
the choice is written against the key. Changing it later is a sweep over
those cards and their tests; no game, log or saved decision moves, since a
key never leaves the card's definition.

**What happens, start to finish.**

1. A spell or ability starts to resolve. The engine already keeps one
   record for whatever is resolving right now (`ResolvingObject`,
   `state/game_state.rs:181`); it holds, among other things, the X chosen as
   an effect resolves (`x_value`, `:201`). The record gains an empty list of
   choices.
2. A choose step asks its question and adds one entry: a key and what was
   picked.
3. A later step that names the key reads the entry.
4. The spell or ability finishes resolving, and the record goes, the list
   with it (CR 608.2n).

It lives on that record because every step is already handed the
resolution's context, which finds the record: nothing new is passed around.
(Kept as a local of the resolver's walk instead, the list would be handed
down to 28 call sites of the amount reader alone.) A spell that makes no
choice pays nothing: an empty list allocates nothing, at resolution or when
a fork copies the game. A CR 615.5 rider and a mana ability resolve no stack
object, so a choice in one is refused, loudly, as an X chosen there is
today: no printed rider chooses, and the 12 mana abilities that choose a
color are `chosen-color-plus-could-produce`'s (step 14).

**The one real choice is the key.** Three cards show the difference:

| | Expel the Interlopers | Gluntch: three players, each used by the next sentence, all different | Cultural Exchange: two sets of creatures, then swapped |
|---|---|---|---|
| **A. a name the card gives** | `number` | `first`, `second`, `third`; the second choice excludes `first` | `theirs`, `ours` |
| **B. the kind of thing, latest wins** | "the number" | "the player" works sentence by sentence; "different" needs every player chosen so far | needs "the first objects" and "the second", a position after all |
| **C. a counted place** | choice 0 | choices 0, 1, 2 | choices 0 and 1 |

- **A. A name the card gives**, `ChoiceName(&'static str)`. A choose step
  writes its name; a step that runs again replaces its own entry (Season of
  Weaving's mode chosen twice). A name nothing wrote this time, because its
  step sat in a branch not taken, reads as nothing: a step acting on it does
  nothing and a filter matches nothing; an amount with no value is a card
  bug and an error. `cards::registry`'s test, which builds every card,
  checks that each name read is written earlier in the same ability, by one
  step, of a kind its reader takes. *Code*: 70–120. *Performance*: a list of
  a few entries, searched by name; nothing when empty. *Upkeep*: a name is a
  string, so a typo fails that test, not the compiler; inserting or
  reordering steps never re-points a reader.
- **B. The kind of thing chosen, the latest winning.** No names, and the
  compiler checks the kind. Two picks of one kind alive at once need a
  second selector, "all so far" or "the nth", which is a position again
  (Cultural Exchange, Tunnel of Love's "the chosen creatures", Gluntch's
  three different players). *Upkeep*: a card that inserts a choice of the
  same kind between a choice and its reader changes what the reader finds.
- **C. A counted place.** The first draft's `ChoiceSite`: the engine numbers
  an ability's choose steps in printed order from 0, and a reader gives the
  number, as `SameTargetInstanceAs(usize)` names a target today. No strings.
  *Upkeep*: a number the author counts; a branch not taken must still
  advance the count; and a step inserted later re-points every reader after
  it, silently where two choices are of one kind.

**Settled: A, a name the card gives** (the owner, at #330's second review
round, 2026-11-15). It is the cache the first round pictured: a key, a
value, a short life. It reads at the call site (`chosen("spared")`), and it
is the answer step 7's decision 3 took for "the sacrificed creature", named
by its act and not by its cost's place, for the reason C fails here.

**The name's type: settled, a closed enum** (the owner, at #330's fourth
review round, 2026-11-15). The owner asked at the third round why the name
is text and not an enum: a text key passed around feels brittle.

- **Text**, `ChoiceName(&'static str)`, as A was first written. Each card
  makes up its own word (`"spared"`), with no engine change per card. A
  misspelled name is caught by the registry's test, not the compiler, and
  no tool finds a name's uses.
- **A closed enum** (taken), as under "The shapes". The names are the
  engine's list, starting with one per kind of thing chosen, which covers
  every card that keeps one thing of a kind. A card that keeps two of a
  kind at once gets a second named variant, added with that card; it is
  still a name, never a position. The compiler checks the spelling, and a
  name's uses can be found. The registry's test still checks that a name is
  written before it is read, by a choice of the kind its reader takes. What
  is given up: the name says the kind ("Objects"), not the card's reason
  for it ("spared").

*Retrofit cost*: none now; after the build, a sweep over each card that
keeps a choice.

### Decision 2 — one shape for a choice of objects

**Retrofit cost if chosen wrong.** The 75 object cards are written one way
or the other. Two registered cards and #326's fixtures move under A.

**What the game piece does.** Duneblast: the player picks up to one
creature; every other creature is destroyed. Final Showdown's second mode:
the player picks a creature they control; it gains indestructible. Feast of
the Victorious Dead: the player picks creatures they control and splits the
counters among them; each gets its share. Each is "choose, then use".

**What #326 built.** The choosing is done by the recipient of the step that
acts on what is chosen (`EffectRecipient::Choose`): Final Showdown is
`gains_keyword(chosen_permanent(…))`, one step that both asks and acts. That
fits only the 13 cards whose next step acts on the chosen object; Duneblast
has no step that acts on its creature at all.

- **A. One shape: every choice is a choose step.** `Choose` with
  `Choice::Objects` asks through #326's `ChooseWithoutTargeting` and its
  division, unchanged, and keeps the objects with their shares; the steps
  after read the name. Final Showdown and Feast become two steps each. No
  card writes `EffectRecipient::Choose` again: it stays only as the
  question's label on `ChooseWithoutTargeting`, as the edict's prompt already uses
  it (`engine/resolve.rs:2486`), until that payload's own cleanup. Objects
  chosen at random come free (Last One Standing, The Nipton Lottery).
  *Code*: 60–110: `recipients_for`'s `Choose` arm and
  `chosen_by_the_controller` move behind the step, the two cards and #326's
  fixtures are rewritten. *Upkeep*: one way to write a choice.
- **B. Two shapes, by the card's sentence** (the first draft's
  recommendation): a choice in a sentence of its own is a choose step, a
  choice inside the verb's sentence stays the recipient. *Code*: 20–40.
  *Upkeep*: two ways to write one thing, picked by reading grammar, which no
  check can see.
- **C. Objects wait.** Only today's recipient, plus a way to name it again.
  *Upkeep*: "the rest", copies and sources stay unwritable after the
  subsystem closes.

**Settled: A** (the owner, at #330's third review round, 2026-11-15). A
copy effect's donor keeps its own question (`ChooseObjectToCopy`, Cytoshape
as built), and an edict's "a creature of their choice" stays as built: its
pick is the sacrifice (CR 701.21a).

### Decision 3 — how a step reads a kept value

**Retrofit cost if chosen wrong.** Confined to the resolver and the filter
table; no card changes, since a card writes `chosen("number")` either way.

**The direct way.** A step that names a choice looks it up as it runs, and
everything downstream gets a plain value:

| Where the name sits | What the step does with it | Cards |
|---|---|---:|
| as what the step acts on (`EffectRecipient::ChosenAs`) | hands the verb the kept objects, or the kept player | the 13 objects; 37 players |
| as a number (`AmountExpr::ChosenAs`) | the amount reader returns the kept number | 10 |
| inside a filter (`ObjectFilter::ChosenAs`, or an amount in a comparison) | just before the resolution matches the filter, it writes the kept values in: "of the chosen color" becomes "red", "not chosen" becomes "not one of these three objects", "power at least the chosen number" becomes "power at least 7" | ~57, the 11 "the rest" among them |

- **A. Looked up where the step runs.** Two lookups (what a step acts on,
  an amount) and one small function over `ObjectFilter` that returns the
  filter with its names filled, called at the four places a resolution
  matches a filter: a sweep (`permanents_matching`, `engine/resolve.rs:2676`),
  a count, a choice's candidates and an edict's. The filter table never
  hears about choices. It gains one plain leaf, "one of these objects", for
  a filled set. Amounts in a comparison are read at the same moment, which
  is CR 608.2h's "determined only once, when the effect is applied". An
  effect that outlasts the resolution (a "can't", a replacement) gets its
  filter filled the same way as it is made, so it holds the value it was
  made with: that is the third row's work, and the function is this one.
  *Code*: 110–180 with the comparison below. *Upkeep*: a new place a name can
  sit is one arm of the fill.
- **B. Asked through the filter table** (the first draft's recommendation).
  The table's leaves ask their asker for "the chosen value", so the bundle
  the table is asked with gains two methods and a field marking a
  resolution's reads, and the other askers a refusal. *Upkeep*: every asker
  of the table learns about choices in order to refuse them.

**Settled: A** (the owner, at #330's fifth review round, 2026-11-15). The
first draft priced A as a rewrite of every instruction; that was wrong. Only
a filter needs writing into, because only a filter is handed to code the
resolution does not own.

**Why `TextReferents` exists**, since the first draft leaned on it. A
filter is stored as the card wrote it: "creatures you control", "another
creature". "You" and "this" are not fixed: on a static ability "you" is
whoever controls the permanent now (CR 109.5), on a spell it is the caster.
So whoever asks "does this object match?" must also say who "you" is and
which object "this" is, and `TextReferents` (`engine/object_filter.rs:69`)
is that small bundle. It is what lets one table of leaves serve targeting,
costs, "can't" effects, replacements and resolution. Under A this PR does
not touch it.

**The comparison: settled, one filter with a labelled comparison** (the
owner, at #330's sixth review round, 2026-11-15, on how each spelling read
over six cards). The first draft added `PowerAtLeast` beside the existing
`PowerLE(i32)`. The grid above is one question, a number read off an object
compared with another number, so it is one filter,
`WithValue { of, is }`, shaped as the counter filter already is. `of` is
the type amounts already use for "its power" (`ObjectValue`: power and
toughness today; step 7 adds mana value and counters, and the filter takes
them with no change). `is` says how it is compared and with what: at least,
at most, exactly or less than, each carrying any amount, a printed number,
X or the chosen number. Exact matches are printed (Void's "mana value equal
to that number") and so is a strict one (mentor's "power less than this
creature's power"), which is why a pair of at-least and at-most filters,
the review's first suggestion, would have grown to four. Built here: power
and toughness, all four comparisons, and `PowerLE` folded in (its five
readers in the engine and 24 lines that name it). The table compares plain
numbers; an asker that can read amounts fills them first, as above. Cards
write it through helpers: `power_at_least(3)`, `toughness_at_most(2)`.

### Decision 4 — a player verb's player: item 292 with item 425

**Settled: A** (the owner, at #330's first review round, 2026-11-15).

**What is wrong today.** `resolve_player_for_self` (`engine/resolve.rs:3461`)
finds the one player for the 13 verbs item 292 lists: a mill, the top cards
put into a hand, a discard, a scry, a life gain, a life total set, a loss
and a win of the game, an extra turn, a token's controller and counters a
player gets, and, through `each_player_acted_on` for one player, a draw and
a life loss. For "target player", "that player" and "defending player" it
returns the first player its slice holds, and the controller when the slice
is empty; every other recipient falls to the controller too.

**It is reachable now.** Vindictive Lich (`cards/sets/2017/08_25_c17.rs:114`,
in the stress pool) has three modes, each targeting a different opponent.
At three seats or more, if one targeted opponent leaves the game before the
trigger resolves, that mode resolves with an empty instance (CR 608.2b,
`engine/targeting.rs:777`), and "target opponent loses 5 life" costs the
Lich's controller 5 life. Derived from the code path; the build's first
test shows it failing first (`plans/fails_before_fix.py`), with its twin:
the surviving opponent's mode still resolves.

**How it fits step 7's settled words.** Step 7's decision 4
(`handoffs/resolution-recipients-and-amounts.md`, settled at #295,
2026-10-26) makes every player word one reader, with "nobody" an answer
that does nothing, which is item 292's fix. A chosen player as what a step
acts on is `ChosenAs`, read as a target player is. Its other two places, a
filter's "that player controls" and a group's "you and that player", are
that design's player words, not built yet: they get a chosen arm there.

- **A. Item 292 comes forward, whole.** One reader returns the player the
  step was handed, for every recipient that names one (a target, a chosen
  player, a trigger's player, a remembered one, defending player), the
  controller only for "you", and nobody otherwise: each of the 13 verbs
  does nothing for nobody, as `DealDamage` already does (CR 608.2b's "won't
  affect", 603.6's "unable to be found"). Row 39's two sites, `named_player`
  and `EntersAttacking::Player`, answer nobody the same way.
  `cards::registry` gains a check that no player verb has a recipient naming
  only objects. Step 7's second PR changes which recipients feed the reader,
  as it would have anyway, and loses item 292's 60–80. *Code*: 60–100.
- **B. The chosen player's arm only**; item 292 stays with step 7, its
  verdict changed to "reachable, wrong today". *Code*: ~10.

`player_the_instruction_names` (`engine/resolve.rs:2961`) keeps asking
Akroan Horse's "an opponent gains control" as the step applies, under
`ChoosePlayer`: a choice the rules imply inside one step, with nothing kept.

### Decision 5 — the split, and where the rest goes

**Settled: A, three rows** (the owner, at #330's first review round,
2026-11-15). The intake writes the split into `choices-architecture.md`'s
"The build, sized" table before the build, which also moves Selvala's
Stampede, a vote, off this row.

The design's table gives the row 560–870 code and 450–700 tests, plus item
426's 80–150 and item 394's leaf; at the table's 1.7× that is 1,700–2,700
for the row. Re-counted piece by piece for this PR. A count set at a design
stop is read with its top as the expected size
(`references/sizing-calibration.md#set-at-a-design-stop`: 20 rows, a mean
of 1.06 times the top, 0.53–1.70), so no ratio goes on these.

| Piece | Code | Tests |
|---|---:|---:|
| The kinds: `ChooseColor`, `ChooseCreatureType`, `ChooseCardType`, `ChooseNumber`, and `ChooseOpponent` widened to `ChoosePlayer`; `DecisionOption::CreatureType` and `CardType`; each with its subject, `as_str`, question, option label, why, setup line, decision-log text and replay; `decision::ask`; the random agent | 140–220 | 50–90 |
| The choose step: `Choose`, `Choice`, `Choosers`; each kind's options (the five colors, CR 205.3m's list with its missing fifteen, the card types or a printed few, a number's range, a player set, an object filter) and at random | 170–260 | 100–170 |
| Decision 1: the list on the resolving record, names, the lookups, `Remember`'s note, the chain, the registry's checks | 70–120 | 60–100 |
| Decision 2: the object choice behind the step; Final Showdown, Feast and #326's fixtures rewritten | 60–110 | 40–80 |
| Decision 3: the fill, the "one of these objects" leaf, `WithValue` with `PowerLE` folded in | 110–180 | 80–130 |
| Decision 4: item 292 and item 425, the Lich and its twin, item 292's two boards | 60–100 | 60–100 |
| Expel the Interlopers registered and pooled; the fixtures below | 130–190 | 130–210 |
| The dev GUI's words and tests | 15–40 | 15–30 |
| **This PR** | **755–1,220** | **535–910** |

**1,290–2,130.** `CreatureType` goes under `counted_enum!` for its list,
which re-indents its ~300 variants: a whitespace-only change, read with
`git diff -w` and counted apart.

- **A. Three rows.** *This PR*: a color, a creature type, a card type, a
  number, a player and objects, chosen by you, by a player the text names,
  or at random, with decisions 1 to 4. *The second* (the brief's): several
  choosers at one step — votes (701.38, 33 cards, the per-player walk's
  starting seat), piles (700.3, 21), the 16 "each player chooses" values and
  their readers ("a type chosen this way"), the word kind (12 of its 17 sort
  or ask each player; "odd or even"'s predicate), a choice excluding an
  earlier one's pick (Gluntch, Fortunate Few), and an open "choose a number"
  (Void, Squee's Revenge), whose unbounded pick needs a policy for the
  random agent and the GUI; a guess of 1,000–1,600. *A third, new*,
  `values-kept-past-the-resolution`: an effect that outlasts the resolution
  holding the value it was made with (~10), a change's parameter from a
  choice (47) and the inline ones (34), with the two kinds read only that
  way (a basic land type, a keyword) and the card name (its catalog, and
  whether its names are the process's registry or the game's, since a game
  is built from a `CardRegistry` passed in, `scenario/build.rs`); a guess of
  1,200–2,000, which may split at its brief. The subsystem closes with the
  third.
- **B. Two rows, as the brief.** Every one-chooser kind here, four of them
  shown only by a fixture no printed card backs: about 1,620–2,640, past
  the band's top.

## Linked abilities: what this note fixes for step 6, and what it leaves

The review asked whether `linked-abilities` should come into this design.
**No, with one thing fixed here.**

*What it is.* CR 607: "As this enters, choose a color" on one ability and
"creatures of the chosen color get +1/+1" on another of the same permanent
(202 cards choose as a permanent enters). The choice is kept on the
permanent, for as long as it stays, and belongs to that pair of abilities.
It is a row of its own, a design and three builds, and holds more than
chosen values: the cards exiled with a permanent, the cost paid as it
entered.

*Why it stays out.* Its questions are about where a permanent keeps a
record and how long, which this PR never meets: this list lives for one
resolution. Under decision 3's A the two share little: what a kept value is
(`ChosenValue`) and the function that writes kept values into a filter.

*What is fixed here for it.* Both are written against "a list of kept
choices", never against the resolution, so step 6 can hand the same
function a permanent's list. And a name may turn out to be the link CR
607.2d describes, the same name written by one ability and read by another
of the same card; that is step 6's decision, and nothing here forecloses it.

## The binding table

| State | Bound | Live or latched | Stored | Read by | Ends |
|---|---|---|---|---|---|
| what a choose step kept | as the step runs (CR 608.2d) | latched: determined once (608.2h); objects kept by existence (`ObjectRef`, CR 400.7) and found only while each is the same object | the resolving record's `choices`, by name | a step acting on it, an amount, a filter as it is filled | with the resolving record (CR 608.2n) |
| a value an effect keeps past the resolution | — | — | not built: refused | — | the third row |

## The kinds, as decision 7 settled them

Each is asked through `decision::ask`, names its subject (`source`, the resolving
object), and is answered unasked when one option is legal. Clients: a
person at the four-seat GUI and an AI client, both reading the typed
options; the dev GUI words each now.

| Kind | Options | Asked by |
|---|---|---|
| `ChooseColor { source }` | `DecisionOption::Color`, the five (CR 105.4) | `pick_n` |
| `ChooseCreatureType { source }` | `DecisionOption::CreatureType`, CR 205.3m's list | `pick_n` |
| `ChooseCardType { source }` | `DecisionOption::CardType`, CR 205.2a's or a printed few | `pick_n` |
| `ChooseNumber { source, values }` | `values` an `OfferedNumbers::Interval`, as `ChooseXValue` and `ChooseAmountToPay` spell a range (`oracle/x_values.rs:87`) | `pick_number` |
| `ChoosePlayer { source }`, widened from `ChooseOpponent` | `DecisionOption::Player`, the players the choice admits: Akroan Horse's opponent, CR 700.2e's chooser of a mode, and "choose a player" | `pick_n` |
| objects | decision 8's `ChooseWithoutTargeting`, unchanged | `pick_n` |

## What builds without a decision

- **`CreatureType` gains CR 205.3m's missing fifteen** (Bison, Drix,
  Echidna, Hedgehog, Hero, Kangaroo, Lemur, Lobster, Moogle, Platypus, Qu,
  Sorcerer, Symbiote, Utrom, Villain): `tmnt.txt` lists 316 and the enum
  301, and a choice offers the rule's list. `CreatureType` goes under
  `counted_enum!` for `ALL`.
- **Expel the Interlopers** in a new `cards/sets/2023/09_08_woe.rs`, its
  first printing (Wilds of Eldraine), registered and pooled, its ruling in
  `rulings-ledger.json`, written as under "The shapes".
- **The fixtures**, in `cards::fixtures::choices`, each naming the printed
  card it models:
  - a color: Wash Out, "Return all permanents of the color of your choice
    to their owners' hands";
  - a creature type: Kindred Dominance, "Choose a creature type. Destroy all
    creatures that aren't of the chosen type";
  - a card type: World Queller, "you may choose a card type. If you do, each
    player sacrifices a permanent of their choice of that type", the edict's
    candidates filled from the kept type;
  - a player you choose: Gluntch's "Choose a second player to draw a card"
    and "choose a third player to create two Treasure tokens", a draw and a
    token's controller (its rule that the three differ goes to the second
    row);
  - a player at random: Truth or Consequences' last sentence, "choose an
    opponent at random. [It] deals 3 damage to that player", without its
    vote;
  - objects at random, then several steps on them: The Nipton Lottery,
    "Choose a creature at random. You gain control of that creature until
    end of turn. Untap it. It gains haste until end of turn. Then destroy
    all other creatures";
  - objects you choose, and the rest: Duneblast, "Choose up to one
    creature. Destroy the rest";
  - the brief's chain, "choose a creature you control; it gets +2/+2 and
    gains trample until end of turn", which no card prints in that phrasing:
    one choose step and a two-change `ContinuousChange` reading its name.

## Atoms and their boards

`python plans/specdb.py next --rule` for each rule the brief names, read
2026-11-14.

| Atom | What it asks | Planned test |
|---|---|---|
| `ATOM-608.2d-001` (partly covered) | choices not made while casting are announced as the effect applies, and no illegal option is chosen | Expel's board: the number asked as it resolves, 0 through 10 offered (its ruling); stays `COVERS-PARTIAL`, its own board being a "you may sacrifice" |
| `ATOM-608.2d-002` (partly covered) | an untargeted division gives each at least one | #326's tests, moved with Feast to the choose step (decision 2) |
| `ATOM-608.2e-001` | several players' choices in APNAP order, then the action at once | the second row's: several choosers at one step |
| `ATOM-105.4-001` | a color choice offers the five, and refuses "colorless" | the Wash Out board: the offer equals the five colors. A sixth answer cannot be written (`Color` has five arms and no colorless), which the test's comment says rather than claiming a refusal it never reaches |
| `ATOM-205.3m-001` | Human is a creature type, Forest is not | the Kindred Dominance board: the offer equals CR 205.3m's list as `tmnt.txt` prints it, read by the test, Human and Time Lord among it; Forest is a `LandType` and cannot be offered, said the same way |
| 201.4, 700.2e | — | covered already |

And the boards the binding table and decision 4 owe:

- **Chosen objects are kept by existence (CR 400.7)**: a chosen creature
  moved between the choice and the step that names it is not found, and
  that step does nothing. A rule test, no printed card.
- **The player boards run at three seats**, so "choose an opponent" has two
  candidates: one asked, one drawn from the seeded `rng`.
- **Vindictive Lich at three seats**, failing first, and its twin.

## Gates and predictions

The gates that can fail: `cargo build --all-targets` with zero warnings;
`cargo test`; `cargo clippy --all-targets -- -D warnings` on both crates;
the dev GUI's tests, since `Question` gains arms the window words; every
`check_*.py`, `check_rulings.py` for Expel included.

**The A/B, three arms** (`fuzz_ab --require`): `main`; the branch with Expel
unregistered; the branch. The middle arm asks no new question, so it is
predicted `IDENTICAL` to `main` except in a game where a player verb's
player is gone (decision 4, at three seats or more), which its dumps will
name game by game; the branch moves with Expel alone. Final Showdown and
Feast ask the same questions in the same order under decision 2's A, so
they move nothing.

## Filed at the close-out, if the decisions stand

Each with its home:

- The second row (several choosers): the 16 "each player chooses" values,
  the word kind, a choice excluding an earlier pick (Gluntch, Fortunate
  Few), an open "choose a number" (Void, Squee's Revenge).
- The third row, `values-kept-past-the-resolution`: an effect that outlasts
  the resolution and reads a chosen value (The Black Gate, Conjurer's Ban,
  Twins of Discord, Zombie Boa); a change's parameter from a choice
  (Akroma's Blessing, Terraformer, Linvala) and the inline ones (Mistform
  Dreamer); a chosen object a lasting effect or a later trigger names
  (Gideon's Sacrifice, Azra Oddsmaker); the basic land type and keyword
  kinds; the card name, its catalog's question, and Garth One-Eye's "a card
  name that hasn't been chosen", decision 7's record of what an ability
  chose before.
- Step 7's notes (`resolution-recipients-and-amounts`): its player words'
  chosen arm, for "that player controls" and "you and that player"; and the
  chosen object as the thing a number is read off or the thing that deals
  damage, for Crush Underfoot's "it deals damage equal to its power".
- `token-copies`: a token copy of a chosen object (Season of Weaving,
  Calamity, Galloping Inferno).
- `information-model`: a chosen value read over a hidden zone (62 filters,
  most of the card names), and The Toymaker's Trap's secret number.
- Step 9's cheap gaps, item 396: "a player with the most life" as a choice's
  admission (The Black Gate).
- `chosen-color-plus-could-produce`: a choice in a mana ability, which
  resolves no stack object.
- Item 394 narrowed to mana value, which arrives with step 7's amounts, and
  "tapped"; items 425 and 426 closed; item 292 closed.

---

# The second row — `several-choosers-at-one-step`, the design note

**Opened 2026-11-17** on `choices/several-choosers-at-one-step` off
`6f1f13f1` (#333's merge), as `roadmap-v2.md` §3a step 5's row
`several-choosers-at-one-step`, the second of this file's three. Every line
cited below was read against `6f1f13f1`, and every Scryfall count on
2026-11-17 under `game:paper -is:funny`, `total_cards`, unique cards.

**Revised after the design stop's fresh read** (the `owner-review` agent,
2026-11-17). Fixed in place:

- a walk opens its kept choice empty, so Fortunate Few's first chooser is
  offered every candidate, and an amount reads exactly one answer
  (decision 1);
- `Choosers` is a walk plus who answers, the vote a mark on the walk, so
  no case is spelled twice, and each order is built in the PR of its first
  card (decision 2);
- "they" is the player an answer is for, which also covers Gluntch's and
  Choice of Damnations' single chooser (decision 3);
- the players who gave an answer are a narrowing of `Players`, which
  only a resolution reads, not a `PlayerSet` arm (decision 4);
- every vote asks `Vote`, as `choices-architecture.md`'s decision 7
  settled, and a voter's count of votes waits for `player-scoped-values`
  (decision 5);
- a choose step's words are written on the step and checked against its
  rules text, since Gluntch's cannot be cut by line (decision 7);
- item 435's exhaustive list replaces the registry's scan of a step's
  printed form, which could not see the new readers;
- CR 800.4g, the rule that watches a chooser who has left the game, is
  decision 11;
- names, the census lines and the filings the fresh read corrected.

Put to the owner: decision 10's option D (the piles off the route, since
no deck card is a pile), and whether each one-card arm is the right general
shape (decisions 2 and 4, and Gluntch's exclusion).

**At design review round 1 (the owner, 2026-11-18):**

- **Settled:** decisions 1 (A), 3 (A), 6 (**B, the card's own text**,
  against the note's recommendation), 7 (A, the field `is_secret`), 8 (A),
  9 (A) and 10 (A: three PRs, parity at step 7).
- **There is one walk order.** The owner asked why a walk needs an order
  type; it does not. Every instruction's choices go in turn order from one
  first player, the active player unless the card names another, so
  `WalkOrder` is gone and the walk carries who starts. Fortunate Few was
  misread as a third order and is two instructions (decision 2).
- **A one-card arm stays.** One printed card is no reason to leave an arm
  out when a custom card can want it, so those questions are withdrawn.
- **Names:** `ChoiceMade` and `ChoiceAnswer` for the vague `Kept…`
  (decision 1 says why not `ConfirmedChoice`), `EachPlayerForThemselves`,
  `is_secret`, and `Players`'s three fields each typed and glossed.
- **One placeholder, two card words** for a chosen type: `the_chosen_…`
  after one chooser, `a_…_chosen_this_way` after a walk ("The shapes").
- **Decision 11 is rewritten** as a walk through CR 800.4f–h, which
  `codebase-state.md`'s "Before Commander" item 4 already owns.
- **The deck lists hold three cards in these families**, not one
  (decision 10).
- **Open:** decision 2 as simplified, to confirm; decision 4, told again
  in plain terms; decision 5's count of votes, (a) or (b); decision 11,
  here or with `multiplayer-rules`; Slaughter the Strong in the first PR;
  and "can't be regenerated" as a mark on the destroy.

**At design review round 2 (the owner, 2026-11-18):**

- **Settled:** decision 2 (A, as simplified), decision 4 (A: "the
  modularity will help with custom cards too"), decision 11 (A: CR
  800.4f–h with `multiplayer-rules`), and decision 6 stays the card's own
  text.
- **Slaughter the Strong comes into the first PR**, with
  `codebase-state.md` item 404's clause for it. Its one new piece, a pick
  limited by a total, is decision 12.
- **Menacing Ogre joins v0.5's requirements**, as the transforming card
  did: no deck card chooses secretly, and `linked-abilities` and
  `information-model` both build on the secret mark
  (`roadmap-v2.md`'s `information-model` row).
- **Open:** decision 5's count of votes (the owner leans (a)); decision
  12; and decision 13, "can't be regenerated" as an effect before the
  destroy or a mark on it.

**At design review round 3 (the owner, 2026-11-18): every decision is
taken, and the build starts.**

- **Decision 5: (a).** A voter's count of votes, and Brago's
  Representative with it, wait for `player-scoped-values` at step 10.
- **Decision 12: A.** The pick carries its limit and the question shows
  it.
- **Decision 13: A, in the first PR.** "It's definitely that destruction
  only": the other reading "wouldn't be 'Rules as Intended' anyway". The
  clause is a mark on its destroy.

## Where this row sits

Still inside one stack object's resolution, the RESOLVE step of
`engine-map.md#11-the-path-in-one-sketch`: `resolve_top_of_stack` →
`resolve_effect` → each step in turn. The first row built the choose step:
it asks one player (`Choosers::By`, read by `chooser_named_by`,
`engine/resolve.rs:780`, which errs at `:804` when its recipient names
several), or draws at random, and keeps one value under a name
(`ResolvingObject::choices`, `state/game_state.rs:205`; `keep_under`,
`engine/resolve.rs:820`). This row lets that step ask several players, in
the order the CR names, keeps each answer with its player, and lets a later
step read the answers together or by a selection.

Three neighbors bound it:

- **The edict** (`EffectRecipient::ChosenBy`, `choose_as_it_applies`,
  `engine/resolve.rs:2698`) already walks a group in APNAP order, "each
  player sacrifices a creature of their choice", and stays as built: its pick
  is the sacrifice (CR 701.21a; the first row's decision 2).
- **Step 7, `resolution-recipients-and-amounts`**, settled
  `Effect::ForEach(Over::Players(..), body)` and `PlayerAntecedent` (its
  note's decisions 4 and 5) and has built neither: `Effect::ForEach` is
  refused at `engine/resolve.rs:521`. A reader that runs a body once per
  answer ("for each player who chose money, you and that player each create
  a Treasure token") is that construct's, and waits for it.
- **Step 8, `information-model`**, hides a secret answer from the other
  seats. This row writes the mark and the reveal its decision 7 took
  (`handoffs/information-model-design.md#decision-7--a-choice-kept-from-the-other-players`).

## The intake

`python plans/check_state_of_play.py --slotted several-choosers-at-one-step`
lists three items, and no backlog entry names this row as its owner:

- **Item 429, "one choose step has one chooser"**: a value each player or
  each opponent chooses, a word from a printed few, a choice excluding an
  earlier one's pick (Gluntch, the Bestower; Fortunate Few), and an open
  "choose a number" (Void, Squee's Revenge, Choice of Damnations). Taken:
  decisions 1, 2, 3, 6 and 8, and "What builds without a decision".
- **Item 435, "an amount or a player word that reads a choice never made is
  an error"**: CR 608.2b's "any part of the effect that requires that
  information won't happen" holds today where a verb, a filter or a later
  choose step can tell, and an amount or a player word errs. Taken: "What
  builds without a decision", each step's list of the names it reads. Sized
  ~120–200; re-counted below.
- **Item 437, "two choices of one kind from one source are one question to
  a client"**: a choose step's question carries its kind and its source,
  so Gluntch's three player choices read alike to an AI client. Taken:
  decision 7's label. Sized ~40–80; re-counted with the label.

`backlog.md#24-voting-and-the-decisionprovider-choice-shapes`' finding, that
the per-player walk has no starting seat, is decision 2's. Its owner line
names `modes-plus-choice-kinds`, this row's parent.

**One disagreement between the plans, settled here.** Step 7's decision 5
filed friend or foe at `multiplayer-rules`, as a body of its per-player
`ForEach`; the first row's note slotted the word kind here. Both hold: the
word, the walk that asks it and "each friend" as a group are this row's,
and a friend's own action that reads their own player ("each friend puts a
+1/+1 counter on each creature they control") is a `ForEach` body, filed
with step 7.

## The rules' atoms

`python plans/specdb.py next --rule` for each rule the brief names, read
2026-11-17.

| Atom | What it asks | Planned test |
|---|---|---|
| `ATOM-608.2e-001` | each step's choices in APNAP order, then that step processed at once | Divine Reckoning at four seats on another player's turn: the active player is asked first, then turn order, and every creature not chosen is destroyed in one event. `COVERS-PARTIAL`: its board is "each player discards a card, then each player draws", whose discard asks through `DiscardChooser`, not a choose step |
| `ATOM-101.4-001` | APNAP choices for "each player sacrifices a creature", then one event | the edict's walk, which already does this (`choose_as_it_applies`): a two-seat board that records the order asked and reads one `CreatureDied` batch. `COVERS` |
| `ATOM-101.4c-001` | Smallpox's four steps, each asked APNAP, never batched across steps | `COVERS-PARTIAL` on Harsh Mercy beside an edict fixture: the type walk finishes before any creature is destroyed; Smallpox's discard and its land sacrifice are the discard chooser's |
| `ATOM-700.3a-001` | each object in exactly one pile | the third PR's (decision 9): Do or Die's separation, its answer refused when an object is in both piles or neither. As built, no answer can do either: each pile is picked from the objects not yet in one and the last holds the rest, so the board reads the piles offered. `COVERS-PARTIAL`: its board is Fact or Fiction, whose cards sit in a library (filed below) |
| `ATOM-700.3c-001` | objects in piles do not change zones while the piles are made | the third PR's: Do or Die's board asserts no zone change between the separation and the destroy. `COVERS-PARTIAL`, as above |
| CR 701.38 | nothing uncovered | the second PR's boards name CR 701.38a–c directly: Plea for Power's walk from a player who is not active, its tie (the ruling's "more than one choice received the most votes"), Council's Judgment asked as a vote and not a pick. 701.38d's two votes at once are step 10's, with Brago's Representative (decision 5) |

## Counted

### What several choosers look like on the cards

Grouped by what the shapes must do. Queries under the table.

| What the cards do | Cards | Example | Holds today |
|---|---:|---|---|
| each player or each opponent chooses, each for themselves | 59 | Harsh Mercy, Divine Reckoning | one chooser (`engine/resolve.rs:804`) |
| …of those, objects relative to the chooser ("a creature they control", "they don't control") | 32 | Divine Reckoning, Call to the Void | `ChoiceScope::ChoosersPermanents` on the edict only |
| …read back as "the rest" | 18 | Divine Reckoning, Cataclysm | `other_than(the_chosen_objects())` over one chooser's |
| starting with a named player, in turn order | 41: 25 votes, 16 others | Council's Judgment; Whims of the Fates, Thieves' Auction | nothing |
| a named player first, then each other player in APNAP order | 1 | Fortunate Few | nothing |
| one player answers for each player ("for each player, choose", "for each player, you choose") | 16: friend or foe 5, an object of that player's 10, piles 1 | Pir's Whim; The Eternal Wanderer; Make an Example | nothing |
| a vote (CR 701.38) | 33: open 27, secret 6 | Plea for Power; Mob Verdict | nothing |
| …what is voted for: a word, objects, a player, a color | 26, 4, 2, 1 | Tyrant's Choice; Council's Judgment; Círdan the Shipwright; Council Guardian | — |
| a card that changes voting: an additional vote, "whenever players finish voting", choosing how each player votes | 3, 3, 1 | Brago's Representative; Grudge Keeper; Illusion of Choice | — |
| piles (CR 700.3) | 27 printing "piles", 3 more "a face-down pile and a face-up pile" | Fact or Fiction, Do or Die | nothing |
| …each player's own piles | 3 | Make an Example, Bend or Break, Whims of the Fates | — |
| …three piles; piles in combat | 1; 2 | Whims of the Fates; Camouflage, Raging River | — |
| …one pile face down | 9 | Curator of Destinies | — |
| a choice made secretly | 18: 12 revealed in the same step | Menacing Ogre, Prisoner's Dilemma | nothing |
| "choose a number" with no top printed | 10 | Void, Choice of Damnations, Wheel of Misfortune's "0 or greater" | `OfferedNumbers::Interval` has a top |
| a choice excluding what this resolution chose before | 3 | Gluntch, the Bestower; Dack Fayden, Helping Hand; Fortunate Few | nothing |

**What reads several answers afterwards.** By hand over the cards above; a
card can sit in two rows.

| Reader | Cards | Example | Holds today |
|---|---:|---|---|
| any answer: "a type chosen this way", "each creature chosen this way", "the rest" | about 40 | Harsh Mercy, Divine Reckoning, Call to the Void | `ChosenAs` over one answer |
| the players who gave one answer: "each friend", "each foe", "each player who chose silence", "each player with the highest number" | 11 | Regna's Sanction, Prisoner's Dilemma, Menacing Ogre | nothing |
| a count of answers: "for each strength vote", "the number of truth votes" | 11 | Lieutenants of the Guard, Capital Punishment | nothing |
| the answer that wins: "if time gets more votes", "or the vote is tied", "with the most votes or tied" | 18 | Plea for Power, Council's Judgment | nothing |
| a number picked out: "the highest number", "that much" | 3 | Menacing Ogre, Wheel of Misfortune, Itazura, Lingering Wick | nothing |
| whether every answer is one: "if each opponent chose silence" | 1 | Prisoner's Dilemma | nothing |
| a player's own answer, read inside a later choice: "for each opponent, you choose one of their piles" | 3 | Make an Example, Bend or Break, Whims of the Fates | nothing |
| a player's own answer, read by a step acting on that player or their object: "returns cards of that type", "the color its controller chose", "the creature they chose" | 3 | Grave Sifter, Selective Obliteration, Order of Succession | nothing; step 7's `ForEach` and `PlayerAntecedent` |
| each answer with its player, one at a time: "for each money vote, … owned by the voter", "for each player who chose fame" | 6 | Expropriate, Elrond of the White Council, Master of Ceremonies, Seize the Spotlight, Mob Verdict, Círdan | `Effect::ForEach`, step 7's |

Queries: `o:/each (player|opponent) (secretly )?chooses/` (59);
`o:/each (player|opponent) (secretly )?(chooses|votes for) [^.]*\bthey (control|don.t control)\b/`
(32); `o:/(destroy|exile|sacrifices?|return)[^.]* the rest\b/ o:/each (player|opponent) chooses/`
(18); `o:"starting with you, each player"` (41) and `o:/starting with you/ -o:vote`
(16); `o:"for each player, choose"` (13) and
`o:/for each (player|opponent), you choose/` (3); `o:"each friend"` (5);
`o:"votes for"` (33), `o:"secretly votes"` (6), `o:"gets more votes"` (14),
`o:/for each [a-z ]+ vote\b/` (11), `o:"most votes"` (4),
`o:/votes? (they|you) received/` (2), `o:"the voter"` (2),
`o:vote -o:"votes for"` (8, Basri's Aegis a false hit on "Devoted");
`o:piles` (27), `o:"two piles"` (19), `o:"three piles"` (1),
`o:pile -o:piles` (12, of which Atris, Fortune's Favor and Sauron's Ransom
make piles); `o:secretly` (18),
`o:/then (those|the) (votes|choices|numbers|cards) are revealed/` (12);
`o:/choose[s]? a number(\.| or greater| greater than 0)/` (7) with Wheel of
Misfortune, Itazura and Mindblaze read by hand;
`o:/(each player|each opponent|for each player|each friend|each foe|player) (who|with the) (chose|highest|lowest|voted)/`
(10, of which 5 read an answer and the rest a life total or a finished
vote); `o:/(its controller|their controller|that player|they) chose\b/` (3).
The vote, pile and value populations are
`choice-kinds-census.py`'s too: 33, 21 and 16, the census missing the
piles a card makes from a face-down and a face-up half.

### The rulings read

- **Council's Judgment** (2020-08-07): "Because the votes are cast in turn
  order, each player will know the votes of players who voted beforehand";
  each player must vote and can't abstain; "None of the candidate permanents
  are targeted"; "In the unusual case that no permanents have any votes,
  nothing is exiled."
- **Plea for Power** (2014-05-29): "'the vote is tied' refers only to when
  there is more than one choice that received the most votes … 3 votes to 1
  vote to 1 vote, the vote isn't tied."
- **Brago's Representative** (2014-05-29): cumulative, "you'll vote three
  times per vote" with two; "You make all your votes at the same time"; only
  spells and abilities that use the word "vote".
- **Fortunate Few** (2017-08-25): "After you choose …, each other player
  does so in turn order starting from the player whose turn it is. Each
  player will know the choice made by previous players."
- **Divine Reckoning** (2011-09-22): "Starting with the player whose turn it
  is, each player chooses a creature in turn order."
- **Pir's Whim** (2018-06-08): you choose for yourself too; friends act
  before foes, each group's choices in turn order from the active player,
  and nothing happens between.
- **Make an Example** (2022-04-29): "'Their chosen pile' means the pile of
  their permanents that you chose."
- **Liliana of the Veil** (2022-09-09): "A pile can be empty. If the player
  chooses an empty pile, no permanents will be sacrificed."
- **Call to the Void** (2022-06-10): each player writes their choices down
  and all reveal at once; "If a creature is chosen more than once, it is
  destroyed only once."
- **Wheel of Misfortune** (2020-11-10): the numbers kept secret until all
  are revealed; "if the four players … reveal 4, 7, 7, and 7, Wheel of
  Misfortune will deal 7 damage to each of the last three players".
- **Menacing Ogre** (2004-10-04): "You have to choose zero or a positive
  number."
- **Choice of Damnations** (2005-06-01): the opponent chooses that many
  permanents and sacrifices the rest; a number greater than what they
  control sacrifices nothing.

### The rules

- **CR 608.2e**: each step's choices are made in APNAP order, then that step
  is processed at once, then the next step's. **CR 101.4**, with 101.4b (a
  player knows the earlier players' choices) and 101.4c (one player's
  several choices are made in the order written).
- **CR 701.38a–d**: a vote starts with a specified player and goes in turn
  order (a); its options are objects, words with no rules meaning, or other
  values (b); "voting" means only an actual vote (c); a player's several
  votes all happen at once (d).
- **CR 700.3a–d**: each object is in exactly one pile; a pile is not an
  object; objects in piles do not change zones, a graveyard keeping its
  order; a pile may be empty.
- **CR 107.1, 107.1b**: numbers are integers, and no player chooses a
  negative one. That is the whole bound on an open "choose a number".
- **CR 608.2b** and **608.2h**, as the first row read them: a choice never
  made is information that cannot be found, and an answer is fixed when
  given.
- **The rules that watch these**: CR 603.2 and 603.3b, since "whenever
  players finish voting" triggers on the vote as one event (Grudge Keeper,
  filed below); CR 616.1's and 101.4's own order for a batch's replacement
  choices, which a walk's single event then meets unchanged; CR 406.3, an
  exiled face-down card, which the face-down pile cards lean on.

## The shapes

What the decisions below recommend, in one place. Helpers in the cards'
style follow.

```rust
// state/game_state.rs, on ResolvingObject (decision 1)
pub choices: Vec<ChoiceMade>,

// types/effects.rs

/// A choice one choose step made as its object resolves (CR 608.2d): an
/// answer for each player it asked, in the order they answered (CR 101.4).
/// Opened empty as the step starts, so its own later questions read the
/// answers so far; one chooser gives one answer.
pub struct ChoiceMade { pub kind: ChoiceKind, pub answers: Vec<ChoiceAnswer> }

/// One answer and the player it is for: the walk's player, or the one
/// chooser. `None` for a draw at random that is for nobody.
pub struct ChoiceAnswer { pub for_player: Option<PlayerId>, pub value: ChosenValue }

/// Decision 2. Who answers, and over which players. `walk: None` is one
/// answer, as every first-row step is.
pub struct Choosers { pub walk: Option<ChoiceWalk>, pub answered_by: AnsweredBy }

/// "Each player", "each opponent", "starting with you, each player": an
/// answer for each player of the group, in turn order from the starting
/// player, or from the next player after them who is in the group.
/// `is_a_vote` marks CR 701.38's vote, which only a vote's readers and
/// changers see (701.38c).
pub struct ChoiceWalk { pub players: Players, pub starting_with: StartingPlayer, pub is_a_vote: bool }

pub enum StartingPlayer {
    ActivePlayer,            // CR 101.4, 608.2e: what "each player chooses" means
    Named(EffectRecipient),  // "starting with you" (CR 701.38a)
}

pub enum AnsweredBy {
    Player(EffectRecipient),  // "choose", "target opponent chooses", "for each player, choose"
    EachPlayerForThemselves,  // "each player chooses"; a walk only
    AtRandom,                 // "at random"; nobody is asked
}

// Decision 3: "they" in "a creature they control", the player the answer
// is for: the walk's player, or the one chooser. A first arm on step 7's
// settled antecedent type.
PlayerRef::Named(PlayerAntecedent::ChoosingFor)

// Decision 4: a later step reads any answer through today's `ChosenAs`,
// or a selection of them:
pub struct AnswerSelection { pub kind: ChoiceKind, pub which: AnswerIs }
pub enum AnswerIs {
    Word(&'static str),  // "each friend", "for each strength vote"
    Highest,             // "the highest number"
    MostChosen,          // "the most votes or tied for most votes"
}
/// The existing struct with one new field. "Each friend" is everyone,
/// narrowed to the players whose answer was "friend".
pub struct Players {
    pub relation: PlayerSet,     // existing: who they are to "you": everyone, your opponents, you
    pub named: NamedPlayers,     // existing: a player the text adds by pointing, "you and that player"
    pub answered: Option<AnswerSelection>,  // new: only those whose answer is the one selected
}
AmountExpr::CountOfAnswers(AnswerSelection)       // "for each strength vote"
AmountExpr::NumberAnswered(AnswerSelection)       // "the highest number", "that much"
ObjectFilter::AnsweredObject(AnswerSelection)     // "each permanent with the most votes"
Condition::IsAmong(PlayerRef, Players)        // "if you are one of those players"
Condition::EveryAnswer(AnswerSelection)           // "if each opponent chose silence"
Condition::WinsTheVote(ChoiceKind, &'static str)  // "if time gets more votes"

// Decision 6: a word with no rules meaning is the card's own text, kept as
// `ChoiceKind::Word`. The registry's test checks each word a reader names
// against the words its step offers.
Choice::Word(&'static [&'static str])
ChosenValue::Word(&'static str)
Question::ChooseWord { label }, DecisionOption::Word(&'static str)

// Decision 5: every vote is one question kind, whatever is voted for.
Question::Vote { label: ChoiceLabel, how_many_votes: u32 }

// Decision 7: the mark, the reveal, and the question's label.
EffectPrimitive::Choose { kind, what, how, is_secret: bool }
EffectPrimitive::RevealChoices(ChoiceKind)  // "then those choices are revealed"
GameEvent::ChoicesRevealed { source: ObjectId, kind: ChoiceKind, answers: Vec<ChoiceAnswer> }
pub struct ChoiceLabel { pub source: ObjectId, pub words: &'static str, pub is_secret: bool }
Question::ChooseColor { label: ChoiceLabel }  // and each choose kind, in place of `source`

// Decision 8: an open "choose a number".
Choice::Number { least: u64, most: Option<u64> }
OfferedNumbers::NoTop { at_least: u64 }

// Decision 12: "with total power 4 or less", a limit on the sum over the
// whole pick, beside the count that limits how many.
Choice::Objects { among: ObjectOrPlayerFilter, count: TargetCount, total: Option<ChoiceTotalBound> }
pub struct ChoiceTotalBound { pub of: ObjectValue, pub is: ValueIs }

// Decision 9: piles.
Choice::Piles { of: ObjectFilter, count: u32 }   // "separate … into two piles"
Choice::OneOfThePiles                            // "the pile of that player's choice"
ChosenValue::Piles(Vec<Vec<ObjectRef>>)               // kept as `ChoiceKind::Separation`
// the pile chosen is kept as `ChosenValue::Objects` under `ChoiceKind::ChosenPile`
Question::SeparateIntoPiles { label, pile: u32 }, Question::ChoosePile { label },
DecisionOption::Pile(Vec<ObjectId>)
```

Four cards written with them:

```rust
// Harsh Mercy, its "can't be regenerated" a mark on the destroy
// (decision 13)
sequence([
    choose_creature_type(each_player()),                      // the active player first, an answer each
    destroy(each(creature().and(non(creature_type(a_creature_type_chosen_this_way()))))).cant_be_regenerated(),
])

// Divine Reckoning
sequence([
    choose_objects(each_player(), creature().and(they_control()), exactly(1)),
    destroy(each(creature().and(non(chosen_this_way())))),            // the rest: every answer's
])

// Menacing Ogre's trigger
sequence([
    choose_number_at_least(each_player(), 0).secretly(),
    reveal_the_choices(ChoiceKind::Number),
    lose_life(each_player_who_answered(Number, Highest), the_highest_number_chosen()),
    Effect::Conditional(you_are_among(each_player_who_answered(Number, Highest)), Box::new(put_counters(this_object(), PlusOnePlusOne, 2))),
])

// Plea for Power: "if knowledge gets more votes or the vote is tied" is
// "time does not win", with two options
sequence([
    vote(starting_with(you()), ["time", "knowledge"]),
    Effect::Conditional(wins_the_vote("time"), Box::new(take_an_extra_turn_after_this_one(you()))),
    Effect::Conditional(Condition::Not(Box::new(wins_the_vote("time"))), Box::new(draw_cards(you(), 3))),
])
```

**One placeholder, two card words** (the owner's question at round 1, on
Kindred Judgment's one type against Harsh Mercy's several). The word a
card writes holds no type: it is a placeholder (`ChosenAs(CreatureType)`)
that the resolution replaces, just before it matches the filter, with what
was chosen. One answer makes it "is a Goblin"; four make it "is a Goblin,
an Elf, a Zombie or a Wall". Either way the question asked of each
creature is "is it of a chosen type?", which is why one placeholder serves
both. The card should still read as printed, so there are two words for
it: `the_chosen_creature_type()` after one chooser (Kindred Judgment,
Kindred Dominance) and `a_creature_type_chosen_this_way()` after a walk
(Harsh Mercy), with `a_color_chosen_this_way()` and `chosen_this_way()`
for objects beside them. `the_chosen_number()` has no such pair: an amount
reads exactly one answer (decision 1), and "the highest number" says
which.

## Decisions

Each in `/review-round`'s format. Retrofit cost first, then the options,
then the recommendation.

### Decision 1 — how a step with several choosers keeps its answers

**Retrofit cost if chosen wrong.** The kept list is read in four places the
first row built (`kept_under`, `kept_as_recipients`, `filter_as_read_now`,
the amount reader) and every reader this note adds. Changing the shape
after the build is a sweep over those readers; no card, log or save
moves, since nothing outside one resolution sees the list.

**What the keep must hold.** From the census table: one answer from each
of several players (59 choosing, 33 voting); several answers from one
player at once, a voter's several votes (CR 701.38d) or one player's two
picks (Call to the Void's "a creature they control and a creature they
don't control", CR 101.4c); an answer for each player made by one player
(13, friend or foe); and who gave or got each answer, which every
"players who" reader needs and which step 8 stamps (each secret answer
"seen by its chooser alone").

- **A. Every kept choice is a list of answers, each with its player.**
  `ChoiceMade { kind, answers }`, `ChoiceAnswer { for_player, value }`, as
  under "The shapes". One chooser keeps a list of one, so the first row's
  choices are a special case and not a second shape. A reader of "the
  chosen color" reads every answer: one answer is today's behavior, several
  is "a color chosen this way". A voter's two votes are two answers with one
  player. Two edges are fixed here, from the fresh read:
  - **A walk opens its kept choice, empty, before its first question**, and
    adds each answer as it is given. So its own filter and options read the
    answers so far (CR 101.4b): Fortunate Few's "that hasn't been chosen
    this way" offers you every candidate, then leaves your pick out for the
    next player. "Kept, no answers yet" is the empty set, so "the rest" over
    a walk nobody answered is everything; "never made" (CR 608.2b: that part
    won't happen) stays what a one-chooser step leaves when it has no one to
    ask (decision 11). The registry's walk records a step's name before it
    reads that step's own filter.
  - **An amount reads exactly one answer.** "The chosen number", "that
    many" read the one answer a one-chooser step keeps; after a walk or a
    vote the registry's test refuses it, and the card says which number
    (`NumberAnswered`, decision 4).

  *Code*: 80–130, the four readers moved to the list. *Performance*:
  one more `Vec` per kept choice, empty unless a step ran; a clone copies
  the same entries plus their players. *Upkeep*: one shape for every choose
  step.
- **B. A per-player arm on the value.** `ChosenValue::Each(Vec<(PlayerId,
  ChosenValue)>)` for a step with several choosers; one chooser stays as
  today. *Code*: 60–100. *Upkeep*: every reader matches the new arm beside
  the old ones, and the type admits an `Each` inside an `Each`, which a
  constructor has to refuse.
- **C. One entry per answer**, keyed by name and player:
  `Vec<(ChoiceKind, Option<PlayerId>, ChosenValue)>`. *Code*: 60–100.
  *Upkeep*: "a step that runs again replaces its own entry" becomes "drop
  every entry of the name", and nothing keeps a step's answers together for
  the reveal that names them.

**Settled: A** (the owner, design review round 1, 2026-11-18). It is
decision 2's "one shape" of the first row again: the step keeps answers,
and one answer is the common case of many. It is also what step 8 needs:
the player each answer belongs to is the stamp.

**The names.** The owner found `KeptChoice` vague and offered
`ConfirmedChoice`. The note now writes `ChoiceMade` and `ChoiceAnswer`:
CR 608.2d's own word for a choice is that it is "made", "confirmed" is the
dev GUI's word for pressing Confirm on a prompt, and a walk's record
exists while its answers are still coming in. `ConfirmedChoice` is a
one-word change if the owner prefers it.

### Decision 2 — who answers, for whom, and in what order

**Retrofit cost if chosen wrong.** Every card with several choosers writes
its chooser through it, and the dev GUI's prompt tests read the order.
After the build, a sweep over those cards and their tests.

**The walks the cards print** (the census table): each player or each
opponent for themselves (CR 101.4, 608.2e, Divine Reckoning's ruling);
from a named player (CR 701.38a, and 16 cards that are not votes: Whims of
the Fates, join forces, Thieves' Auction); one player answering for each
player (16: 13 "for each player, choose" and 3 "for each player, you
choose", Make an Example among them); and a chosen direction (Order of
Succession, one card, filed below).

**There is one order** (the owner, design review round 1, on the note's
`WalkOrder`). APNAP is turn order from the active player, and "starting
with you" is turn order from you: the same walk with a different first
player. Abyssal Gatekeeper's ruling ("the player whose turn it is chooses
…, then each other player in turn order") and Explosion of Riches' ("each
other player in turn order chooses") say so. So the walk carries who
starts, `StartingPlayer` (the active player, or a named one), and no order
type; a group that does not hold the starting player begins with the next
player after them who is in it. The note's third order, for Fortunate Few,
was a misreading: its text is two instructions ("Choose …, then each other
player chooses …"), each an ordinary one, you and then the others from the
active player, which is what its ruling describes. It is written as two
choose steps, the second kept under a second name with the card
(`ChoiceKind::ObjectsTheOthersChose`, as the first row's decision 1 gives
a card keeping two of a kind) and its filter leaving out both. The one
printed effect that does walk differently is Order of Succession's
"proceeding in the chosen direction", which may run against turn order; a
direction is a field with that card.

- **A. Two parts: which players are walked, and who answers.**
  `Choosers` becomes a struct, `{ walk, answered_by }`, as under "The
  shapes". `walk` is `None` for one answer (every first-row step, written
  as today through `From<EffectRecipient>`), or a `ChoiceWalk`: the group
  the cards already use (`Players`, "each player", "each opponent",
  "you and target opponent"), who starts, and whether it is a vote
  (decision 5). `answered_by` is a player (you; a target opponent; under a
  walk, one player for each, as friend or foe and Make an Example's "for
  each opponent, you choose"), each player for themselves (a walk only,
  the registry refusing it without one), or at random. A vote is a walk,
  so a later card that changes who answers a vote (Illusion of Choice's
  "you choose how each player votes") changes `answered_by` and nothing
  else. The registry's test refuses a walk over a group no player can be
  in. *Code*: 120–190, the first row's `Choosers::By` matches moved.
  *Upkeep*: nothing per card but the group and who starts.
- **B. Arms on the enum, as the note first drew it.** `ForEachPlayer {
  players, order, answered_by }` and `Vote { first }` beside `By` and
  `AtRandom`. *Upkeep*: the fresh read found each case spelled twice:
  `answered_by`'s player beside `By`, its random beside `AtRandom`, and the
  vote's `first: Option` beside the walk's order, its `None` silently
  APNAP.
- **C. The order on the group.** `By(EffectRecipient::EachOf(group))`, as
  the edict's chooser is written today, with a starting player on
  `Players`. *Upkeep*: `Players` is also what a draw, damage and a
  life loss read, unordered (CR 608.2f's APNAP is theirs); an order on it is
  a field every other reader ignores.

**Settled: A, as simplified above** (the owner, design review round 2,
2026-11-18). Each way of starting and of answering is built in the PR of its first card, so none
lands without one (the fresh read's point): the first PR builds the active
player starting, one player answering and each for themselves; the second
a named starting player (the votes) and one player answering for each (the
friend-or-foe fixture); the third at random for each (Whims of the Fates,
the one printed card: kept, since one card is no reason to leave an arm
out when a custom card can want it, the owner at this round).

The 16 cards where one player answers for each, read by hand: friend or
foe (5); an object of each player's, targeted (Kitesail Larcenist,
Afterlife from the Loam, Guff Rewrites History, Vaevictis Asmadi), which
are step 7's per-player targets; an object of each player's, not targeted
(6): The Eternal Wanderer and Unstable Glyphbridge behind a static or a
room this row does not build, Ghouls' Night Out and Breach the Multiverse
in a graveyard, Tragic Arrogance with four picks a player, and Winnowing
with a reader per player; and Make an Example's piles.

### Decision 3 — what "they" names in "a creature they control"

**Retrofit cost if chosen wrong.** The 32 cards choosing relative to the
chooser, the one-chooser cards that print "they" (Gluntch's "they put two
+1/+1 counters on a creature they control", Choice of Damnations' "that
player sacrifices all but that many permanents of their choice"), and the
untargeted "for each player, choose … that player controls" cards are
written against it.

**The problem.** A filter's "you" is the controller (CR 109.5). In "each
player chooses a creature they control", "they" is the player the walk is
on; in Gluntch, with no walk, it is the one chooser; in "for each player,
choose a creature that player controls" it is the walk's player while you
choose; and in Council's Judgment's "each player votes for a nonland
permanent you don't control" it stays "you". The same filter needs a
second referent, and in every case it is one player: the player the
answer is for, which is what `ChoiceAnswer::for_player` holds.

- **A. One antecedent, "the player the answer is for", on step 7's
  settled type.** `PlayerRef::Named(PlayerAntecedent::ChoosingFor)`:
  `filter_as_read_now` is handed the player each question is for and
  writes it in as `PlayerRef::Player`. `PlayerAntecedent` is step 7's
  settled type (its note's decision 4, (a)); this row builds it with this
  one arm, and step 7 adds `TheEventsPlayer`, `ControllerOf`, `OwnerOf` and
  `ForEachPlayer`, a body's player, beside it. *Code*: 40–70.
- **B. Step 7's `ForEachPlayer`**, with a one-chooser step read as a walk
  of one. *Upkeep*: Gluntch's chooser is not a "for each", and a body of
  step 7's `ForEach` that holds a choose step would have two players named
  by one word.
- **C. Spell it from what names the chooser**:
  `PlayerRef::NamedBy(ChosenAs(Player))` for Gluntch, a walk word for the
  rest. *Upkeep*: with the edict's `ChoiceScope::ChoosersPermanents`, three
  spellings of "the chooser's permanents".

**Settled: A** (the owner, design review round 1, 2026-11-18). The edict
keeps `ChoosersPermanents` as built; the three plans its doc comments
carry for it ("Cataclysm's four", "another
player's objects", "the rest") are reworded in the first PR to name the
choose step as their home (filed below). Beside the new arm,
`PlayerRef::NamedBy(Box<EffectRecipient>)` already exists, for Mana Leak's
"its controller" and ward's "that player"; step 7's fold of it is filed
there with both uses, and until then the two near names sit side by side.

### Decision 4 — how a later step reads several answers

**Retrofit cost if chosen wrong.** The readers are arms on four enums and
the cards that write them; after the build, a sweep over those cards.

**The readers the cards print** are the second census table: any answer;
the players who gave one answer; a count of answers; the winning answer; a
number picked out; whether every answer is one; and a player's own answer,
inside a later choice or by a step acting on that player.

**In plain terms** (rewritten at design review round 1, where the first
telling did not land). Once several players have answered, the rest of the
card points back at the answers in one of two ways.

*It means all of them.* "Destroy all creatures that aren't of a type
chosen this way", "destroy the rest". Nothing new is needed: the words the
first row built read every answer there is.

*It picks some of them out, and then wants one fact about the ones it
picked.* Which ones is always one of three: the answers that are a given
word ("friend", "time"), the highest number, or the most chosen. The fact
is one of five:

| The card says | Picks out | Wants | Written |
|---|---|---|---|
| "each foe sacrifices …", "each player with the highest number loses …" | "foe"; the highest | the players who gave it | a group narrowed by the selection |
| "for each strength vote" | "strength" | how many | an amount |
| "loses that much life" | the highest | the number itself | an amount |
| "each permanent with the most votes" | the most chosen | the objects | a filter |
| "if each opponent chose silence", "if time gets more votes" | "silence"; "time" | whether | a condition |

The decision is how those twelve or so phrases become types.

- **A. Any answer through today's `ChosenAs`, and one selection type for
  the rest.** `ChosenAs` on the three enums reads every answer, as the
  shapes' Harsh Mercy shows (an amount excepted, decision 1). Everything
  else names a selection, `AnswerSelection { kind, which: AnswerIs }` (a
  printed word, the highest, the most chosen), and the place that reads it
  says what it wants of it: the players who gave it, how many there are,
  the number it is, the objects, or a condition. The players go on
  `Players`, as a field `answered` that narrows the group to the
  players whose answer is the one selected, and not on `PlayerSet`: the
  fresh read found `PlayerSet::contains` answers from two ids with no board
  and no error path, and the replacement pipeline reads it, so an arm only a
  resolution can fill would be a silent `false` anywhere else. A group is
  read only by a resolution (`players_in`, `engine/resolve.rs:3467`), so the
  edict's chooser and the life loss's recipient take the narrowed group
  unchanged. A player's own answer is read inside a later choose step over
  the same group (Make an Example's pick of "one of their piles", a second
  step with its own walk, the third PR's) and nowhere else; read by a step
  acting on that player it is a `ForEach` body, filed with step 7. *Code*:
  90–150. *Upkeep*: a new selection is an arm of `AnswerIs`, read by every
  place at once.
- **B. An arm per printed phrase.** `Friends`, `Foes`, `VotesFor(word)`,
  `GetsMoreVotes(word)`, `HighestNumber`, each where it is read. *Code*:
  about the same. *Upkeep*: about a dozen arms over four enums, each with
  its own fill and its own registry check, and "the highest number" as a
  group and as an amount are two arms that must agree.

**Settled: A** (the owner, design review round 2, 2026-11-18: "the
modularity will help with custom cards too"). Under A the table's middle
two columns are two small types, "which
answers" and "what about them", and a new phrase is a new pairing. Under B
each row of the table is its own arm. The `Condition::WinsTheVote` arm is
the one vote word kept apart under either, since "gets more votes" is a
comparison between the options and not a selection of answers: one option
alone with the most votes (the ruling's tie), never a count.

Two of A's conditions have one printed card each: `EveryAnswer`
(Prisoner's Dilemma's "if each opponent chose silence",
`o:/if each (opponent|player) (chose|voted)/`, 1) and `IsAmong` (Menacing
Ogre's "if you are one of those players", `o:"one of those players"`, 2,
the other about who starts the game). Both stay: one printed card is no
reason to leave an arm out when a custom card can want it (the owner, at
this round).

### Decision 5 — the vote (CR 701.38)

**Retrofit cost if chosen wrong.** The 33 vote cards and the cards that
change voting are written against it. Low now: nothing votes.

**What the rules and cards ask.** A vote is asked of every player, from a
named player in turn order (a); its options are words, objects, players or
a color (b); it is distinguishable from a choice, since "voting" means
only a vote (c) and Brago's Representative, Grudge Keeper and Illusion of
Choice read only a vote; and a voter with several votes casts them at once
(d), repeats allowed, the later voters seeing all of them.

**Settled already**: every vote is asked as one kind, `Vote`, and a
voter's several votes are "one pick of that many, repeats allowed"
(`choices-architecture.md`'s decision 7, "Decided in review: A" and "What
both settle"). The note's first draft asked a single vote as the kind of
what it is for, which the fresh read caught: Council's Judgment's vote
would have been a plain `ChooseWithoutTargeting` pick, and the same vote a `Vote`
once its voter had two. It is `Vote` for every vote now.

- **A. A choose step whose walk is a vote.** `ChoiceWalk { is_a_vote:
  true, .. }` over every player in the game, each for themselves, starting
  with the player the card names ("starting with you"), or with the active
  player where it names none (the six secret councils). With decision 2's
  one order, that is all a vote's walk is: an ordinary walk, with the mark. What is voted for is the step's
  `Choice`, unchanged: a word, objects, a player, a color. Every vote
  asks `Question::Vote { label, how_many_votes }`, its options typed by what
  is voted for (`DecisionOption::Word`, `Object`, `Player`, `Color`). One
  vote is a pick of one; several are the provider's existing `allocate`
  over the options (the votes are the total, each option a bucket), which
  is "repeats allowed, all at once" (CR 701.38d). The answers are kept as
  any choose step's, one per vote. *Code*: 170–270 with the winner and the
  most chosen, under (a) below. *Upkeep*: a card that changes voting reads
  one field.
- **B. A primitive of its own**, `EffectPrimitive::Vote { options, first }`, its
  own kept value and readers. *Upkeep*: the walk, the keep, the reveal and
  every reader written twice.

**Recommended: A.** The owner asked at round 1 how this meets the
`WalkOrder` question: it removes the vote's only special part. A vote
needed its own order when "starting with you" was a different walk from
"each player chooses"; it is the same walk from a named player now, so
what is left of a vote is its mark and its one question kind.

**Where a voter's count of votes comes from** is the one open part. Brago's
Representative's "while voting, you get an additional vote" is a value a
permanent gives its controller, which is `player-scoped-values`' effective
value query (step 10, `backlog.md`'s "2.15"): the land count, maximum hand
size and player hexproof are its first readers.

- **(a) The count waits for step 10.** Every voter has one vote here; the
  question carries `how_many_votes` from the start, so no client changes when
  it grows. Step 10 answers the count from its query, builds the several
  votes' `allocate` ask with it, and registers Brago's Representative,
  Ballot Broker and The Valeyard, CR 701.38d's boards with them. A
  Deferred Migrations line records it. *Code*: as decision 10's table.
- **(b) Build the count now**, Brago's Representative's static read off the
  effective ability list by the walk alone: a reader of a player-scoped
  value written ahead of the query that owns them, which step 10 then
  moves. About 70–110 more in the second PR, with the `allocate` ask and
  Brago's Representative registered.

**Settled: A, with (a) for the count** (the owner, design review round 3,
2026-11-18: "fine with dividing and conquering, let's leave it for step
10").
"Whenever players finish voting" (three cards) is a trigger event, and Illusion of Choice's "you choose how each player votes"
is a change to `answered_by`; both are filed below.

### Decision 6 — a word with no rules meaning

**Retrofit cost if chosen wrong.** Every word a card prints is written
against it; a later change is a sweep over those cards. No log moves: a
word is offered and logged by its label.

**The words the cards print.** A vote's options (26 word votes, CR
701.38b's "words with no rules meaning that are each connected to a
different effect"); friend or foe (5); each opponent's "money, friends, or
secrets", "fame or fortune", "silence or snitch" (3). "Odd or even" (5) and
"left or right" (5) are printed the same way and have rules meaning: a
parity of a number, and a direction around the table (CR 101.4's "turn
order"). They are not this decision's (see decision 10).

- **A. A closed enum, `ChoiceWord`**, one variant per printed word, added
  with the card that prints it, as `CreatureType` holds CR 205.3m's list.
  `Choice::Word(&'static [ChoiceWord])` offers the card's few, and
  `DecisionOption::Word` names each. The compiler checks a reader's word,
  and a word's uses can be found. *Code*: 110–170 with `ChooseWord`
  through every client.
- **B. The card's own text**, `&'static str`, checked by the registry's
  test against the step's list. *Upkeep*: a misspelled reader fails a test,
  not the compiler.

**Settled: B, the card's own text** (the owner, design review round 1,
2026-11-18, against the note's A). A string says what these are: words
with no rules meaning, which the engine never interprets and only ever
compares with each other. A long enum of words that mean nothing in the
game would read as though each did. The first row's name is an enum
because the engine keys on it; a word is the card's. The registry's test
checks that each word a reader names is one its step offers, and that the
step's words are found in its ability's rules text. *Code*: 90–150 with
`ChooseWord` through every client.

**What that check is** (asked at round 2). A word appears in a card in
two places: where it is offered (`["friend", "foe"]`) and where a later
step points back at it ("each foe" is written with the word `"foe"`).
Being text, a misspelled second place (`"foee"`) compiles, and in a game
it would match no answer: no player would ever be a foe, silently.
`cards::registry`'s test is the test that builds every registered card
under `cargo test` and reads each for such mistakes; it gains one check,
that every word a later step names is among the words the choose step
offered, and fails naming the card and the word. That is the whole price
of text against an enum: the typo is caught by a test, not the compiler.

### Decision 7 — the secret mark, the reveal, and what a choose question carries

**Retrofit cost if chosen wrong.** The label replaces `source` on the five
choose kinds the first row built: 44 pattern sites in five test files, 37
in `mtgsim/src` and 4 in `devgui/src`, mechanical either way. The mark and
the reveal are new.

**Settled already**: the mark goes on the choose step, a vote included,
and the reveal is a step of its own that writes a record every player sees
(the information model's decision 7, taken A on 2026-11-17). Hiding waits
for step 8. What is open is the shape, and where item 437's words go.

- **A. A label on every choose question, the mark on the step, the reveal
  a step that writes an event.** `Choose` gains `is_secret`, a
  boolean; the question it asks carries `ChoiceLabel { source, words,
  is_secret }` in place of `source`: the step's own words, and the mark. The words are written on
  the step by the card (`.worded("Choose a second player to draw a
  card")`), and the registry's test checks that every choose step has
  words and that they are found in its ability's rules text. A cut by
  line, as a mode's words are (`ModeList::take_words_from`,
  `types/effects.rs:1298`), finds nothing for Gluntch, whose three choices
  share one line and one of which ("they put two +1/+1 counters on a
  creature they control") never says "choose", which is item 437's own
  case. `EffectPrimitive::RevealChoices(kind)` writes `GameEvent::ChoicesRevealed`
  with the answers and their players. The registry's test refuses a read
  of a secret answer that no reveal step comes before (Menacing Ogre's
  "each player with the highest number" after its reveal; The Toymaker's
  Trap's guess, which reads nothing, before it). A choose step over objects
  asks `ChooseWithoutTargeting`, whose label is item 434's, slotted to
  `card-and-object-model`; until it lands the registry refuses a secret
  choose step over objects (Call to the Void, Malik, none registered here),
  and that item can take this type. *Code*: 120–190, the mechanical sites
  counted apart.
- **B. The mark on the step only; the words a field on each kind.** The
  questions are unchanged until step 8 threads the mark through. *Upkeep*:
  step 8 then reshapes every choose question the way A does now, and a
  client meanwhile cannot tell a secret question from an open one.

**Settled: A, the field named `is_secret`** (the owner, design review
round 1, 2026-11-18). One place a client reads which step asks, what it
says and whether its answer is kept from the other seats.

### Decision 8 — an open "choose a number"

**Retrofit cost if chosen wrong.** Low: the offer's type and two clients.

**The problem.** Ten cards print "choose a number" with no top, and CR
107.1b bounds it below at zero only. Today the offer is
`OfferedNumbers::Interval { at_least, at_most }` (`oracle/x_values.rs:87`); the
random agent draws uniformly over what it is given, and draws 0 through 20
only when handed exactly `0..u64::MAX` (`autopilot/random.rs:362`); the dev
GUI's number field has a top (`NumberField`, `devgui/src/view_model.rs:1285`).
The clients are a person at the four-seat GUI and an AI client; the random
agent serves the fuzz runs.

- **A. The offer says it has no top.** `Choice::Number`'s `most`
  becomes an `Option`, and the offer `OfferedNumbers::NoTop { at_least }` (named
  apart from the `at_least()` method and `Interval`'s field beside it),
  asked as `pick_number(min, u64::MAX)`. The random agent's policy, which lives in
  `autopilot/random` and not in the engine, draws from `min` through
  `min + 20` for any open offer; the dev GUI's field takes any number typed
  and its "+" never stops. *Code*: 40–70.
- **B. The engine bounds it from the board** (Void's highest mana value on
  the battlefield, say). Squee's Revenge and Choice of Damnations have no
  board bound, and a policy per card in the engine is what decision 2 of
  the first row kept out.

**Settled: A** (the owner, design review round 1, 2026-11-18). A number
past 20 is for a client that knows why it wants one. No payment is
involved in "choose a number", so B was never a mana question (a chosen X
is bounded by what can be paid, which `oracle/x_values.rs` already
solves); it fails on its own terms, since no fact on the board bounds
Squee's Revenge's flips or Choice of Damnations' number.

### Decision 9 — piles (CR 700.3)

**Retrofit cost if chosen wrong.** The pile cards and the two questions
(`SeparateIntoPiles`, `ChoosePile`). Nothing separates today.

**Settled already**: a pile is asked as a pick of the objects for the
first pile, the rest the second (`choices-architecture.md`'s decision 7,
"What both settle"). Whims of the Fates' three piles are two such picks.
What is open is what is kept and how "that pile" and "the other" read.

- **A. Two steps: separate, then choose a pile.** `Choice::Piles { of,
  count }` keeps `ChosenValue::Piles`, the objects of each pile, each pile
  allowed to be empty (CR 700.3d) and every object in exactly one (CR
  700.3a), kept as `ChoiceKind::Separation`; `Choice::OneOfThePiles`
  asks among them, each pile offered by its objects (never by its place),
  and keeps the pile chosen as `ChoiceKind::ChosenPile`, the two names told
  apart by more than a letter. "That pile" is `ChosenAs(ChosenPile)`, "the
  other" is the separation's objects not in it. Under a walk the piles are
  each player's own (decision 2), so Make an Example's "for each opponent,
  you choose one of their piles", a second step walking the same group,
  offers that opponent's. Separating moves nothing (CR 700.3c). *Code*:
  180–280, and 40–70 more for its two questions through every client.
- **B. One step that separates and picks**, keeping `{ chosen, rest }`.
  *Upkeep*: Hostile Negotiations turns a pile face up between the two, and
  Make an Example's separators and chooser differ by player, so the one
  step needs every place a card can put something between them.

**Settled: A** (the owner, design review round 1, 2026-11-18). A face-down
pile (9 cards) is a pile whose objects one player has not seen, which is
step 8's record; all nine also read a library or exile, filed with Fact or
Fiction below.

### Decision 10 — the split

**Retrofit cost if chosen wrong.** None in code; a PR past the band costs
the review.

Re-counted piece by piece. A count set at a design stop is read with its
top as the expected size (`references/sizing-calibration.md#set-at-a-design-stop`),
and the first row came to 2,876 against 1,290–2,130.

| Piece | Code | Tests | PR |
|---|---:|---:|---|
| Decision 1: the keep, the first row's readers moved to read every answer, an amount reading one | 80–130 | 30–60 | 1 |
| Decision 2: `Choosers`'s two parts, the active player starting, one player and each for themselves, each answer kept as given | 110–180 | 80–130 | 1 |
| Decision 3: the player an answer is for, in a filter | 40–70 | 30–50 | 1 |
| Decision 8: the open number, the agent, the GUI field | 40–70 | 30–50 | 1 |
| Item 435: each step's list of what it reads, which replaces the registry's scan of a step's printed form; its board failing first | 100–160 | 50–80 | 1 |
| Gluntch's three different players, Fortunate Few's two steps and exclusion | 30–50 | 30–50 | 1 |
| Harsh Mercy, Divine Reckoning, Fortunate Few, Gluntch, Choice of Damnations registered | 150–250 | 200–300 | 1 |
| Decision 12: a pick limited by a total, shown on its question; Slaughter the Strong registered | 110–180 | 60–100 | 1 |
| Decision 13: "can't be regenerated" as a mark on its destroy, Plague Spores moved onto it | 40–70 | 30–50 | 1 |
| The dev GUI's tests | 20–40 | 10–30 | 1 |
| **The first PR** | **720–1,200** | **550–900** | **1,270–2,100** |
| Decision 7: the mark, the reveal, the label with item 437's words | 120–190 | 60–100 | 2 |
| Decision 6: the word as text, `ChooseWord` through every client | 90–150 | 60–100 | 2 |
| Decision 4: `AnswerSelection`, the group, the count, the number, the conditions | 90–150 | 70–120 | 2 |
| Decision 5: the vote, one each, the winner and the most chosen | 170–270 | 130–210 | 2 |
| Decision 2's named starting player and one player answering for each | 20–40 | 20–40 | 2 |
| Menacing Ogre, Prisoner's Dilemma, Plea for Power, Council's Judgment, Lieutenants of the Guard registered; the friend-or-foe fixture | 170–280 | 230–340 | 2 |
| `Vote` through every client; the dev GUI | 60–100 | 30–60 | 2 |
| **The second PR** | **720–1,180** | **600–970** | **1,320–2,150** |
| Decision 9: the piles, both questions through every client | 220–350 | 140–240 | 3 |
| Decision 2's at random for each player | 20–30 | 20–30 | 3 |
| Do or Die, Make an Example, Whims of the Fates registered | 90–150 | 120–180 | 3 |
| **The third PR** | **330–530** | **280–450** | **610–980** |

**3,200–5,230 for the row**, so about 5,200 read by its top, against the
brief's 1,160–1,880 (the Sizing row's 1,000–1,600 with items 435 and 437),
with the secret mark not counted there. The guess counted the 16 "each
player chooses" values; the census finds 59 such cards and 41 walks from a
named player, and the readers' table is new.

Where the line between the first two PRs falls is set by their consumers.
The word and every selection of answers (decisions 4 and 6) have no
printed card the first PR can write: each one that prints them either
chooses secretly (Menacing Ogre, Prisoner's Dilemma), votes, or acts per
player through step 7's `ForEach` (every friend-or-foe card, Master of
Ceremonies). So they ride with the mark and the vote.

- **A. Three PRs**, as the table: *the walk and its answers*
  (`several-choosers-at-one-step`, the name kept), then *secret choices,
  words and votes* (`secret-choices-and-votes`), then *piles*
  (`separate-into-piles`). The third is under the band (1,500–2,500,
  `engineering-practices.md#sizing-a-phase`); it is whole, and nothing
  else of the subsystem is ready to ride with it.
- **B. Two PRs, the piles with the walk**: 1,640–2,680 and 1,320–2,150.
  Each pile card needs only the walk, so the first can carry them; it is
  180 past the band's top as read.
- **C. Fold the parity predicate in.** "Odd or even" (5 cards) is a
  comparison of a number read off an object; four of the five read mana
  value, which `ObjectValue` gains at step 7. Filed there under A, B and D;
  folded into the second PR here it adds about 120, with Zimone's
  Hypothesis, which reads power.
- **D. The first two now, the piles off the route** (the fresh read's
  question). No pile card is in v0.5's five decks. The piles become a
  backlog entry with this note's decision 9 as its design, built with the
  wider card work after v0.5. The choices subsystem then closes with
  `values-kept-past-the-resolution` short of CR 700.3, which the plans
  record.

**Settled: A, with parity filed at step 7** (the owner, design review
round 1, 2026-11-18). The route's Sizing table and
`choices-architecture.md#5-the-build-sized` gain the new rows at the
build's first commit.

**The deck cards in these families**, corrected at round 1: the fresh
read and the note's first draft said one, and the lists
(`references/tdc-names.txt`, read against this note's own queries) hold
three.

| Deck card | Its family | What it still waits for |
|---|---|---|
| Selvala's Stampede | a vote, starting with you (the second PR) | `information-model`'s reveal until a creature card |
| Slaughter the Strong | "each player chooses any number of creatures they control with total power 4 or less, then sacrifices all other creatures they control": the walk, "they control" and "the rest" (the first PR) | a total over what is picked, `codebase-state.md` item 404's clause, slotted to `tarkir-dragonstorm-decks` |
| Afterlife from the Loam | "for each player, choose up to one target creature card in that player's graveyard" | step 7's per-player targets, and delve |

So the walk and the vote are deck needs. A secret choice and a pile are in
no deck.

**Settled: Slaughter the Strong comes into the first PR** (the owner,
design review round 2, 2026-11-18), with item 404's clause for it, so a
deck card proves the walk as it lands. Its one missing piece is the total
("with total power 4 or less"), a limit on the sum over the whole pick
where a count limits how many: decision 12. With it the first PR is
1,200–1,980.

### Decision 11 — what a player who has left the game still owes (CR 800.4f–h)

Rewritten at design review round 1, where the owner asked how "other than
whether to pay a cost" is handled and for a deeper walk through these
rules.

**This already has a home, which the first draft missed.**
`codebase-state.md`'s "Before Commander" item 4 (the multiplayer rules
left over after a player's leaving was built) holds CR 800.4f–i, "a cost a
departed player would pay (800.4f), a choice they would make (800.4g/h)
and the last known information about them (800.4i)", as one
choice-delegation facility of about 120 lines, slotted to
`multiplayer-rules` (step 9). Its verdict of 2026-09-13 calls them
unreachable because "the pool prints no cost or choice a player who is not
the object's controller makes". That stopped being true when a named
player began to pay (ward, Mana Leak's "its controller") and to choose
("target opponent chooses a number"); the item now carries a dated line
saying so.

**How a player comes to be gone while something still names them.** A
player leaves by losing or by conceding, which CR 104.3a allows at any
time, a resolution's middle included. Everything they own leaves with
them, and their own spells and abilities on the stack cease to exist (CR
800.4a). So what is left naming them is always another player's spell or
ability, and it names them one of three ways:

- as a target: they are now an illegal target (CR 608.2b,
  `engine/targeting.rs:777`). With no other target, nothing resolves.
- by pointing: "that player" of a trigger about something they did, a
  player chosen earlier, "its controller".
- as one of a group: "each player", "each opponent". These never name
  them: a player who has left is not a player in the game, and the walk
  reads its group as it reaches each player.

**What the object can still want of them, and the rule for each.**

| It wants them to | Rule | What happens | Example | The engine today |
|---|---|---|---|---|
| be acted on: draw, discard, lose life, get a token | CR 800.4a, 800.4b | nothing happens to them | "that player draws a card" | built: `player_acted_on` (the first row's decision 4) and the token refusal |
| pay a cost, or choose whether to pay one | CR 800.4f | the cost is not paid, nobody is asked, and "if they don't" follows | "counter it unless that player pays {2}": countered | not built: `resolve_player_ref` (`engine/resolve.rs:3271`) hands back the departed player unchecked to `Effect::Optional` (`:439`), so whether their seat is asked turns on whether the cost looks payable to it. Read from the code, not run |
| make any other choice | CR 800.4g | the object's controller chooses another player to make it; if the departed player was the controller's opponent, another opponent if there is one | "that player chooses a number" | not built: a choose step chooses nothing (`chooser_named_by`, `:780`) |
| make a choice a rule gives them, not an object | CR 800.4h | the next player in turn order makes it | a rule's own "that player chooses" | the turn rotation and the priority loop pass over them (CR 800.4j, 800.4k), built; nothing else asks |

**"Other than whether to pay a cost"** is the line between the second and
third rows, and it is CR 118.12's line. A cost paid as an effect resolves
is "may pay", "unless … pays", and also "[a player] may [do something]. If
they do, …": the action before an "if they do" is a cost. For those the
answer is fixed at "not paid" and no one stands in. Everything else a
player decides is a choice, and someone else makes it. The engine already
draws the line in the same place: `Effect::Optional` around a payment, or
read back by "if you do", leaves CR 118.12's answer (`CostAnswer`,
`engine/resolve.rs:439`–`:470`), and a choose step is everything else. So
800.4f lands where an `Optional` finds its player (a departed one answers
"doesn't", unasked) and 800.4g where a choose step finds its chooser, with
the plain "that player may draw a card", no "if they do" behind it, on
800.4g's side.

**A target who has left** meets two rules at once. CR 608.2b says an
illegal target is not affected and that a part needing its information
won't happen; CR 800.4f and 800.4g, read alone, would count the cost as
unpaid or hand the choice on. They differ only where another target keeps
the spell resolving. The reading recommended: 608.2b first, since once
that part won't happen the object no longer requires the player to choose.
No ruling was found either way.

**The choice left is where this is built**, since the round's default for
work beyond the PR's own change is the row that owns it.

- **A. With `multiplayer-rules`, all of it at once**, as item 4 slots it:
  one delegation rule for 800.4f, 800.4g and 800.4h, with the target
  reading above put to the owner at that row's design. This row changes
  nothing a departed chooser does today (a choose step chooses nothing),
  and builds only what is its own: the walk reads its group as it reaches
  each player. *Code here*: none.
- **B. 800.4g's choose-step half here**, in `chooser_named_by`, which the
  first PR reshapes anyway; 800.4f and an `Optional`'s chooser stay with
  item 4. *Code*: 30–60 and a fails-first board. *Upkeep*: half a rule
  built in the function this row happens to touch, and the delegation
  written twice if item 4's turns out a different shape.

**Settled: A** (the owner, design review round 2, 2026-11-18).

### Decision 12 — a pick limited by a total (Slaughter the Strong)

New at round 2, where the owner took Slaughter the Strong into the first
PR: "Each player chooses any number of creatures they control with total
power 4 or less, then sacrifices all other creatures they control." The
walk, "they control" and "the rest" are decisions 2, 3 and 1. The total is
the one piece nothing holds.

**Retrofit cost if chosen wrong.** The question's payload, which the dev
GUI and the random agent read, and the cards written against the limit:
two now, and the targets and costs below when their rows take them. After
the build, a change to both clients and those cards; no game moves.

| What a total limits | Cards | Example | Holds today |
|---|---:|---|---|
| a choice made as the effect resolves, each player's own | 2 | Slaughter the Strong, Destined Confrontation | a count only (`TargetCount`, `types/effects.rs:1679`) |
| targets, some with a count beside the total | 15 | The War in Heaven's "up to three target creature cards with total mana value 8 or less" | nothing |
| "or greater", mostly what is tapped for a cost | 16 | Mossbridge Troll's "with total power 10 or greater" | nothing |
| the rest: a search, cards put from a zone | about 11 | Protean Hulk | nothing |

Queries: `o:/with total (power|toughness|mana value) [0-9x]+ or (less|greater)/`
(44), with `target [^.]*` ahead of it (15), with `search [^.]*` (1), and
its `or greater` half (16).

**The rulings** (Slaughter the Strong, 2020-11-10; Destined
Confrontation's are the same words): the card "has each player choose any
number of creatures and then checks that the total power of creatures each
player chose this way is 4 or less"; and "If a creature's power is somehow
less than 0, it subtracts from the total power of the other creatures its
controller chooses. This can cause creatures with power 5 or greater to
survive" (CR 107.1b: a calculation uses a negative value as it is).

**What that makes the problem.** The legal answers are sets, not objects.
A 3/3 is a legal pick alone and an illegal one beside a 2/2; and with a
−1/−1'd creature in the pick, adding it can make an illegal set legal. So
the count's bounds cannot say it, and "grey out what no longer fits" is
wrong.

- **A. The pick carries the limit, and the question shows it.**
  `Choice::Objects` gains `total: Option<ChoiceTotalBound>`, with `ChoiceTotalBound
  { of: ObjectValue, is: ValueIs }`: the first row's two types for "which
  number" and "how it is compared" (`WithValue`'s pair), here over the sum
  of the pick, so "or greater" is already an arm. The question gains the
  limit and each candidate's number as the engine read it (its power
  through the layers, CR 608.2h), so a client can add a set up before it
  answers: the dev GUI shows the running total and offers Confirm while
  the set is legal; the random agent, in `autopilot/random`, adds
  candidates in a random order while the total stays legal; an AI client
  masks. The engine checks the answer all the same (CR 608.2d: no illegal
  option may be chosen), and one over the limit is refused and asked
  again, with a new `RejectionReason` arm naming the total
  (`decision/question.rs:587`). Each player's limit is their own, since
  each player's question is its own. *Code*: 80–130. *Upkeep*: the
  targets' and costs' totals reuse `ChoiceTotalBound` when their rows come.
- **B. Refuse and ask again, and nothing more.** The question is
  unchanged; an answer over the limit is refused. *Code*: 40–70. *Upkeep*:
  a client learns the limit only by being refused: the random agent can do
  no better than choose nothing after one refusal, and the GUI cannot show
  a total.
- **C. Offer each legal set as an option**, as a mode's sets are. Two to
  the power of the creatures a player controls.

**Settled: A** (the owner, design review round 3, 2026-11-18). Its
clients are a person at the four-seat GUI and an AI client; the dev GUI
and the random agent serve it now.

### Decision 13 — "can't be regenerated": an effect before the destroy, or a mark on it

Raised by the owner at round 1 as "would `.cant_be_regenerated()` make more
sense as a rider?", and told again here at round 2. Harsh Mercy and Do or
Die print it, so this row writes it twice.

**What a player sees.** Regeneration is a shield: "the next time this
creature would be destroyed this turn, instead tap it and remove all
damage from it" (CR 701.19a). "It can't be regenerated" means the shield
is not used (CR 701.19c).

**How it is built today, on Plague Spores.** Two steps. The first makes a
lasting effect on the creature, "regeneration shields can't be applied to
this, until end of turn". The second destroys it. As the destroy is
proposed the engine finds the shield, finds the effect forbidding it, and
passes the shield over (`engine/replacement/gather.rs:705`). The step is
first because the effect has to exist before the destroy is proposed.

**What "a mark on the destroy" means.** No separate effect. The destroy
instruction itself carries a yes-or-no: "regeneration can't replace this
destruction". `destroy(x).cant_be_regenerated()` sets it, the destroy event
carries it, and the same line of `gather.rs` passes a shield over when the
event it is looking at says so. Nothing exists before the destroy or
after it.

**Where the two differ in a game**: only when the creature lives through
that destroy and something tries to destroy it again the same turn. A
creature with a totem armor Aura and a regeneration ability is hit by
Terror: the Aura is destroyed in its place, either way. Later that turn
it is hit by Doom Blade, which has no such clause, and its controller
regenerates it. Today the first effect is still there until end of turn,
so the shield is passed over and the creature dies. With a mark, Terror's
clause ended with Terror's destroy, and the creature regenerates.

**Which the rules mean** is not settled by anything found:

- *That destruction only* (the mark). The clause is what "bury" became
  ("destroy; it can't be regenerated" as one act), and the 18 cards that
  want a lasting ban print "can't be regenerated this turn"; Incinerate's
  ruling stresses that its version holds "even if an effect other than
  Incinerate would … destroy it", which would go without saying if the
  plain clause lasted too.
- *Until end of turn* (today). A duration the card does not print.
- *For the rest of the game.* CR 611.2a's default for a continuous effect
  with no stated duration, if the clause makes one at all.

No ruling on Terror, Wrath of God, Putrefy or Damnation says. 152 cards
print the clause (`o:/can.t be regenerated/`), 120 as "It can't be
regenerated." or "They can't be regenerated." after a destroy.

**Retrofit cost.** Low either way: a field on `EffectPrimitive::Destroy` and
`GameAction::Destroy`, one line of `gather.rs`, and Plague Spores with its
tests. Later, the same plus each card written on the old shape meanwhile
(Harsh Mercy, Do or Die).

- **A. A mark on the destroy**, reading it as that destruction only. The
  18 "this turn" cards keep the lasting effect, which stays for them.
  Plague Spores is rewritten onto the mark. *Code*: 40–70, tests 30–50, in
  the first PR as its own commit, ahead of Harsh Mercy. A game changes
  only on the board above.
- **B. Today's lasting effect**, lifted from Plague Spores' closure into a
  shared helper. *Code*: about 10. The mark stays an open question on an
  item.

**Settled: A, in the first PR** (the owner, design review round 3,
2026-11-18): the clause belongs to its destroy, and the lasting readings
would not be the rules as intended.

## The binding table

| State | Bound | Live or latched | Stored | Read by | Ends |
|---|---|---|---|---|---|
| a step's answers, each with its player | the kept choice opened empty as the step starts; each answer as it is given, in the walk's order (CR 608.2d, 101.4) | latched (CR 608.2h); objects by existence (`ObjectRef`, CR 400.7) | `ResolvingObject::choices`, one `ChoiceMade` per name | later steps, by any answer or a selection; the same step's later questions (CR 101.4b) | with the resolving record (CR 608.2n) |
| the walk's group | as the walk reaches each player: the group read against the players still in the game then | live | not stored: `players_in` asked once as the walk starts, and each player's place in the game read again as the walk reaches them | the walk | at the step's end |
| the player an answer is for | as the walk reaches each player, or as a one-chooser step asks | live for that question only | the walk, a local of `choose_value` | the step's own filter ("they control") and options ("one of their piles") | at the next question |
| a voter's number of votes | as the walk reaches the voter | read then, never kept (CR 701.38d) | not stored: one, until step 10's effective-value query answers it (decision 5) | the vote's question | at the next voter |
| the secret mark | written on the card | fixed | the step, and each question it asks | step 8's stamp; the registry's test | — |
| a reveal | as the reveal step runs | latched: a record | the event stream, `ChoicesRevealed` | every seat (step 8), the log | never: history |
| the piles | as the separator answers | latched | `choices`, as `Separation` | the pick of a pile; "that pile" and "the other" | with the resolving record |
| a pick's total | each candidate's number as its question is asked (CR 608.2h); the sum as the answer is checked | read then, never kept | not stored: the question carries each candidate's number | the answer's check, and the client adding a set up | with the question |

## What builds without a decision

- **Item 435: each step's list of the names it reads.** One function per
  node, `choices_read`, each match exhaustive, built as
  `engine/triggers/binding_reads.rs` builds a trigger's facts, so a new
  reader arm does not compile until it says what it reads. Before an atom
  acts, its list is asked: a name read and not kept means that part of the
  effect won't happen (CR 608.2b), so the atom does nothing. The amount
  reader and the player word then never meet a missing name except on a
  card the registry refuses. The two-target board the item names: a spell
  whose second target keeps it resolving after the target player who was to
  choose left the game, written as a fixture (CR 608.2b, as decision 11
  reads a target who has left). **It
  replaces the registry's scan** (`chosen_name_problems`,
  `cards/registry.rs:1916`), which finds a read by matching `ChosenAs(` in a
  step's printed form and so could not see the second PR's readers; it
  lands in the first PR, before they arrive.
- **Gluntch's three different players.** `Choice::Player` gains the
  names whose answers it leaves out ("a second player", the ruling's "must
  be different players"), and `ChoiceKind` gains `SecondPlayer` and
  `ThirdPlayer` with the card, as the first row's decision 1 said a card
  keeping two of a kind would. One printed card wants the exclusion
  (`o:"choose a second player"`, 1; the census row's third, Dack Fayden,
  Helping Hand, is found by `o:/choose (a|an) (second|third|different)
  (player|opponent)/` and not read here); it stays, one card being no
  reason to leave it out (the owner, round 1).
- **"Can't be regenerated" is decision 13's mark**, settled at round 3.
  Before it, the clause was a closure inside Plague Spores' own card
  function (`cards/sets/2000/10_02_inv.rs:78`): a "can't" on the
  permanents until end of turn, written ahead of the destroy because the
  engine asks a "can't" before any replacement effect (CR 614.17,
  `engine/replacement/gather.rs:705`) and because the "can't" step was the
  one announcing the target.
- **Fortunate Few's "that hasn't been chosen this way"** is the second
  step's own filter: not your pick (the first step's name) and not one the
  walk has been given so far (`non(chosen_this_way())`), read each time the
  walk reaches a player, since each answer is kept as it is given.
- **Divine Reckoning's flashback** was called built here, and is not:
  `AlternativeCost::Flashback` is an arm no cast reads, and the cast from a
  graveyard is `casting-from-other-zones`'. Found at the build; see "The
  first PR as built".
- **Choice of Damnations' "all but that many"**: the target opponent
  chooses that many permanents they control and sacrifices the rest, its
  ruling's reading, with the open number (decision 8) and "if you don't".

## The cards

Each in its first printing's set file, registered with its rulings in
`rulings-ledger.json`; none is a fixture. Read against the tree for every
piece each needs.

| PR | Card | First printing | What it proves |
|---|---|---|---|
| 1 | Harsh Mercy | Onslaught, `2002/10_07_ons.rs` | a value from each player, read as any answer |
| not yet | Divine Reckoning | Innistrad, `2011/09_30_isd.rs`, with `casting-from-other-zones` (item 438) | objects relative to the chooser, "the rest": proven in the first PR on an invented instant that cites its ruling |
| 1 | Fortunate Few | Commander 2017, `2017/08_25_c17.rs` | two instructions, you and then each other player; an exclusion read from the walk's answers so far |
| not yet | Gluntch, the Bestower | Battle for Baldur's Gate, a new `2022/06_10_clb.rs`, with `any-color-plus-painlands-plus-signets` (item 438) | three different players chosen one at a time: proven in the first PR on an invented instant that cites its rulings |
| 1 | Choice of Damnations | Saviors of Kamigawa, a new `2005/06_03_sok.rs` | an open number, chosen by a target opponent |
| 1 | Slaughter the Strong | Rivals of Ixalan, `2018/01_19_rix.rs` (its promo printing, PRIX, is the same day) | a deck card: the walk, "they control", "the rest", and a pick limited by its total |
| 2 | Prisoner's Dilemma | Murders at Karlov Manor Commander, a new `2024/02_09_mkc.rs` | secret words from each opponent, the players who gave an answer, every answer one |
| 2 | Menacing Ogre | Onslaught | secret open numbers, the reveal, the highest |
| 2 | Plea for Power | Conspiracy, a new `2014/06_06_cns.rs` | a word vote from you, the winner, a tie |
| 2 | Council's Judgment | Conspiracy | an object vote, the most chosen |
| 2 | Lieutenants of the Guard | Conspiracy: Take the Crown, a new `2016/08_26_cn2.rs` | counted votes on an entering trigger |
| 3 | Do or Die | Invasion, `2000/10_02_inv.rs` | two piles, the other player's pick |
| 3 | Make an Example | New Capenna Commander, a new `2022/04_29_ncc.rs` (its promo printing, PNCC, is the same day) | each opponent's piles, you choosing for each |
| 3 | Whims of the Fates | Born of the Gods, a new `2014/02_07_bng.rs` | three piles, a pile each at random, from you in turn order |

The one fixture, in the second PR's `cards::fixtures::choices`, is
invented: "For each player, choose friend or foe. Each friend draws a
card. Each foe loses 2 life", the one-chooser-for-each walk on the verbs a
group already takes (a draw, a life loss). Every printed friend-or-foe
card gives a friend an action read per player, which is step 7's
`ForEach`. Brago's Representative registers at step 10 under decision 5's
(a), or in the second PR under its (b).

**What a new question moves.** No registered card asks a new question
or loses one, so the 50-game fixture rows move only with a card pooled
(`--fixtures`). The label (decision 7) changes 44 pattern sites in tests,
mechanically. One card per new engine path joins `PERFORMANCE_POOL`:
Divine Reckoning for the walk in the first PR, Council's Judgment for the
vote in the second, Make an Example for piles in the third, each measured
for its stress distortion before it is pooled.

## Gates and predictions

The gates that can fail: `cargo build --all-targets` with zero warnings;
`cargo clippy --all-targets -- -D warnings` on both crates; `cargo test`;
the dev GUI's build and tests, since `Question` gains arms and the
label; every `check_*.py` by exit code, `check_rulings.py` for each card;
`python plans/fails_before_fix.py` for item 435's board.

**The A/B, three arms per PR** (`fuzz_ab --require`): `main`; the branch
with its cards unregistered; the branch. The middle arm asks no new
question and moves no answer, so it is predicted `IDENTICAL` to `main`:
the keep's reshape and the walk change nothing for one chooser, item 435
changes only a step whose name was never kept, which no registered card
reaches, and the label adds no prompt. Decision 11's B, if taken, changes
a game only where a non-target chooser has left before its step, which the
dumps will name game by game. The branch moves with its cards.

## Filed at the close-out, if the decisions stand

- Step 7, `resolution-recipients-and-amounts`: a player's own answer read
  by a step acting on that player (Grave Sifter, Selective Obliteration,
  Order of Succession's "the creature they chose"); each answer with its
  player, one at a time (Expropriate, Elrond, Master of Ceremonies, Seize
  the Spotlight, Mob Verdict, Círdan); a friend's or foe's own action
  (Pir's Whim, Regna's Sanction, Virtus's Maneuver, Khorvath's Fury,
  Zndrsplt's Judgment); "odd or even" with mana value (Extinction Event,
  Mutinous Massacre, Thanos, Zimone's Hypothesis); Wheel of Misfortune's
  "each player who didn't choose the lowest number", a group's complement
  and `AnswerIs`'s lowest; `PlayerRef::NamedBy`'s fold, for both its uses
  (Mana Leak's "its controller", which is `ControllerOf`, and ward's "that
  player", the triggering player); and its decision 5's note that friend or
  foe's word and walk landed here.
- `player-scoped-values` (step 10): a voter's count of votes from its
  effective-value query, the several votes' `allocate` ask, and Brago's
  Representative, Ballot Broker and The Valeyard (decision 5's (a)).
- `information-model`: a pile one player has not seen (the face-down
  piles); Fact or Fiction and the 18 other pile cards whose objects sit in
  a library or exile, which wait for "the top N cards" as a set beside
  Selvala's Stampede's reveal; a secret choose step over objects, with
  item 434's label (Call to the Void, Malik).
- **Several picks by one answerer** ("an artifact, a creature, an
  enchantment, and a land"; "a creature they control and a creature they
  don't control", CR 101.4c): a choose step's arm with its first card
  (Cataclysm, Balance's lands, Tragic Arrogance, Call to the Void), filed
  as an item. The first PR rewords the three plans on the edict's `Choice`
  (`types/effects.rs:1504`, `:1511`, `:1519`: "Cataclysm's four", "another
  player's objects", "the rest") to name the choose step as their home.
- The backlog's voting entry (`backlog.md#24-voting-and-the-decisionprovider-choice-shapes`)
  rewritten to what is left: "whenever players finish voting" as a trigger
  event (Grudge Keeper, Erestor of the Council, Model of Unity), and
  Illusion of Choice's "you choose how each player votes", a change to a
  vote's `answered_by`.
- `combat-restrictions`: Fight or Flight, Stand or Fall and Raging River's
  piles, read by an attack or block restriction; Camouflage's blocking.
- The third row, `values-kept-past-the-resolution`: Council Guardian's
  color vote read by protection; Order of Succession and Aminatou's "left or
  right", a direction around the table; The Toymaker's Trap's "a number
  that hasn't been chosen", across resolutions.
- Item 429 closed by the second PR, which brings its word; item 435 by
  the first; item 437 by the second. Item 404 loses Slaughter the Strong's
  clause to the first PR and keeps its other five.
- A total on targets (15 cards) and on what is tapped or put from a zone
  (about 27), each reusing decision 12's `ChoiceTotalBound` on its own clause,
  filed as an item with its first card; a target's total is checked as it
  is announced (CR 601.2c), and how CR 608.2b reads it is that item's
  question.

**Where each went** (the row's last PR, #338, 2026-12-03), bullet by
bullet: step 7's clauses are item 455; `player-scoped-values`' votes are
item 450 (#337); the information model's piles are item 456, and its
secret choose step over objects item 434's; several picks are item 440
and the edict's plans were reworded (#334); the backlog's voting entry is
rewritten (`backlog.md#24-voting-and-the-decisionprovider-choice-shapes`);
`combat-restrictions`' piles are item 457; the third row's are in item
428, The Toymaker's Trap in item 445; items 429, 435 and 437 and item
404's clause went as planned; and the totals are item 439 (#334).

## The first PR as built, and where to resume

**`several-choosers-at-one-step` landed as #334** (2026-11-18): decisions 1,
2 (the active player starting; one player, and each player for themselves),
3, 8, 12 and 13, item 435, and the second names. Its stub is in
`choices-architecture.md` §5 and its record in
`archive/choices-architecture-landed.md`.

**Resume at `secret-choices-and-votes`**, the second PR: decisions 4, 5, 6
and 7, decision 2's named starting player and one player answering for
each, items 429 and 437, and Menacing Ogre for v0.5. Then
`separate-into-piles`, decision 9 and decision 2's at random for each. Read
this section first: four things in the note above were wrong or missing,
and each changes what the next two PRs can assume.

1. **Two of the six cards could not be registered** (item 438). The note's
   "read against the tree for every piece each needs" missed that Divine
   Reckoning's flashback is an arm no cast reads, and that Gluntch's
   Treasure tokens need "add one mana of any color". Each card's rule is on
   an invented instant in
   `phase_several_choosers_at_one_step_integration_test` that cites its
   rulings ("One Apiece", "Three Favors"). **Before the second PR names its
   cards, cast each from a hand in a scratch test**: Menacing Ogre,
   Prisoner's Dilemma, Plea for Power, Council's Judgment and Lieutenants
   of the Guard were checked the same way this note checked these six.
2. **"Each player sacrifices all other creatures they control" was not
   designed.** The note wrote "the rest" as a filter under a sacrifice, and
   a sacrifice of a named permanent is the effect's controller's alone (CR
   701.21a). Built as the edict's shape with nothing to choose:
   `PickCount::All`, written `players.sacrifice_all(filter)` (#342). A destroy needs
   none of this. Any "sacrifices the rest" in the next two PRs is written
   the same way until `resolution-recipients-and-amounts` builds a
   sacrifice done once for each player, where the two spellings meet
   (item 441, and a question put to the owner at #334's handover).
3. **Decision 12's question shows `TotalBound`, not `ValueIs`**: at most or
   at least a number, with its amount read. "Less than" is at most one
   fewer, and "exactly" is refused by the registry (item 439), since
   whether any pick adds up to one number is a search over subsets and the
   other two are decided by one pick, the lowest total there is or the
   highest. The
   question is its own kind, `ChooseObjectsWithATotal`: `ChooseWithoutTargeting` is
   built at 83 sites. A question whose one legal answer is the empty pick
   is not asked.
4. **Fortunate Few's "hasn't been chosen this way" is two words**,
   `one_of_the_chosen()` and `one_the_others_chose()`, since its two
   instructions keep under two names. `chosen_this_way()` is the word after
   a single walk, for the placeholder `one_of_the_chosen()` writes.
   **Refused at #334's review** (the owner, 2026-12-01), with
   `SecondPlayer`, `ThirdPlayer` and `is_a_player`: a name is the kind of
   thing chosen, for any number of choices of it. Item 442 holds the shape
   the owner took (2026-12-01) and the condition on it, that a single read's
   step is settled when the card is built, and **the second PR opens with
   it**, before a card of its own is written.

5. **The pre-review found what the note's sentences claimed and the build
   had not done**, each fixed with a board before handover. An amount with
   no top wrapped a life total. The read list missed a choose step's own
   count, produced mana, and a token's and a copy's definitions; a step
   passed over wrote an answer over the "may" before it; and a "may" on
   one instruction that won't happen was still offered. "The chosen
   number" after a walk was refused only as the spell resolved, so each
   read now says whether it needs the one answer and the registry refuses
   it. A pick with nothing inside its limit kept the empty pick, and is a
   choice never made. And "each player chosen this way draws" drew for one
   player: a draw and a life loss take each player chosen, and every
   other player verb, which takes one, is refused after a walk.

**Sizes.** Estimated 1,270–2,100; 3,027 added by the band's count
(`mtgsim/src` less the set files, and `mtgsim/tests`): code 1,655, tests
1,372, with 202 lines of cards and 122 of the dev GUI beside it. It was
2,555 before the pre-review, whose fixes and boards are the rest. About
150 is the destroy field's one-for-one edits at its sites, and 66 the
prompt watcher moved to the tests' shared support. Past the band's top by
527 lines, 1.44 times the estimate's top: the two unplanned pieces above
(item 2's count and the total's two clients), the rule boards for the two
cards that could not be registered, and item 5. The second PR's
1,320–2,150 was counted the same way and should be read with its top as
the floor.

**The pooled card** is Slaughter the Strong (129 → 130), in Divine
Reckoning's place: the walk, the total's question and each player's own
sacrifice in one card.

**What was filed.** Items 438 to 440 in `codebase-state.md`, and items 429
and 437 re-slotted to `secret-choices-and-votes`. The rest of "Filed at the
close-out" above names what the second and third PRs build or leave, so it
stays in this note until the row's last PR, which files what is left and
deletes the file.

# The third stop — `secret-choices-and-votes`, the note amended

**Opened 2026-12-01** on `choices/secret-choices-and-votes` off `59d6b4ad`
(#335's merge), for the second row's second PR. Decisions 4 to 7 of the
second row stand as settled. This stop settles the three things its brief
names: how item 442 is built and what holds the owner's condition on it
(decision 1); where the PR splits in two (decision 2); and which cards
each half names, each one cast from a hand first (decision 3). Item 442's
build raised two more, a name and an arm with no printed card (decisions
4 and 5). The owner's first review round answered all five, D for the
first and A for the rest, and raised a sixth: where a choose step's words
come from (decision 6, settled C in the third round: no words in this
row). The second round corrected the kept
list's rules, which a probe showed the first writing had wrong in three
cases ("The shapes after item 442"), took three names, approved the
vote's atoms and added Druid of Purification to the votes' PR. Every
line cited was read against `59d6b4ad`, and every
Scryfall count on 2026-12-01 under `game:paper -is:funny`, `total_cards`,
unique cards. The decisions of this stop are numbered from 1.

**Whose "decision 7"** (the owner asked in review, since this stop has
six). This file holds three stops, and each numbers its own decisions
from 1. "The second row's decision N" is the stop before this one, for
`several-choosers-at-one-step`, which the owner settled on 2026-11-18 and
#334 built the first half of. This stop cites six of its decisions:

| Cited as | What it settled | Its heading in this file |
|---|---|---|
| the second row's decision 2 | who starts a walk of players, and one player answering for each of them | "Decision 2 — who answers, for whom, and in what order" |
| its decision 4 | how a later step reads several answers: those who gave a word, the highest number, the most chosen | "Decision 4 — how a later step reads several answers" |
| its decision 5 | a vote is a mark on a walk, asked as one question kind | "Decision 5 — the vote (CR 701.38)" |
| its decision 6 | a printed word with no rules meaning is text, not an enum | "Decision 6 — a word with no rules meaning" |
| its decision 7 | a choice is marked secret on its step, revealed by a step of its own, and its question carries a label | "Decision 7 — the secret mark, the reveal, and what a choose question carries" |
| its decision 9 | a pile is kept as chosen objects | "Decision 9 — piles (CR 700.3)" |

**What the stop found, before any decision:**

- **Prisoner's Dilemma has flashback**, which nothing casts, so it cannot
  be registered in this row. Its rule goes on a half-card fixture now,
  and the card is filed for the row that casts from a graveyard
  (decision 3).
- **Item 442's two readings are one value today.** `chosen_this_way()` and
  `one_of_the_chosen()` build the same filter, as do
  `a_creature_type_chosen_this_way()` and `the_chosen_creature_type()`, and
  whether a recipient means one answer or every answer is decided by its
  verb (`acts_on_each_player`, `engine/choices_read.rs:108`). Once a second
  step's answers sit beside the first's, "that player" and "each player
  chosen this way" are different players, so they are two reads in the
  types ("The shapes after item 442").
- **A choose step's kind is what it chooses.** With the second names gone,
  `EffectPrimitive::Choose`'s `kind` field is always the kind of its
  `Choice`, so the field goes and no card can write the two apart.
  The `Choice` field is `what` today and is renamed `value` (the
  owner, design review round 1); the shapes below use the new name.
- **The label did not say who an answer is for.** Decision 7's
  `ChoiceLabel` tells two questions of one source apart by their words.
  "For each player, choose friend or foe" asks one player the same words
  once for each player, so the label gains the player the answer is for,
  in the second PR, where that walk is built. Of the 16 printed cards
  where one player answers for each (the second row's count), the five
  that choose friend or foe ask a question that carries the label; the
  ten that choose an object ask `ChooseWithoutTargeting`, whose label is item
  434's, and that item gains the same field.
- **"That hasn't been chosen this way" is written two ways today**: a
  walk's filter that reads its own name (`ChoicesRead::other_than`,
  `engine/choices_read.rs:63`) and `Choice::Player`'s `other_than`
  list. Item 442's mark says both, so both go.

## Where this stop sits

Still inside one stack object's resolution, the RESOLVE step of
`engine-map.md#11-the-path-in-one-sketch`. A choose step
(`choose_and_keep`, `engine/resolve.rs:857`) keeps what it chose on the
object resolving (`keep_as`, `:1043`), in place of what an earlier step
kept as that kind. A later step reads by kind: every answer
(`answers_kept_as`, `:1010`) or the one answer (`the_one_answer_kept_as`,
`:1018`). `engine/choices_read.rs` lists what each step reads, and the
registry's test walks every registered card with that list
(`chosen_name_problems`, `cards/registry.rs:1940`).

Item 442 changes what is kept as a kind, from one step's answers to the
answers of each step that chose another, and makes a read say which it
means. The mark, the reveal, the label, the word, the selections and the
vote then build on that list as decisions 4 to 7 settled them.

## The intake

`python plans/check_state_of_play.py --slotted secret-choices-and-votes`
lists three items, and no backlog entry names this row as its owner:

- **Item 442, a second choice of one kind kept under a name of its own.**
  Taken: decisions 1, 4 and 5, and "The shapes after item 442". Its count
  holds: the three arms and `is_a_player` are on 15 lines in five files,
  with six authoring words. Sized ~120–200 changed and ~40–80 for the
  refusals; re-counted at 165–255 of code and 205–310 of tests: the two
  reads are arms it did not count, the kept list becomes a type with the
  soundness probe ported as its unit test, and the refusals are not
  built (decision 1).
- **Item 429, a word chosen from a printed few.** Taken: decision 6 of the
  second row, and the walk answered by one player for each. Sized inside
  the row.
- **Item 437, two choices of one kind from one source are one question to
  a client.** Not closed here. Its label is taken, with who the answer
  is for; its words are not (decision 6 of this stop), and the item
  moves to `information-model` for them.
  Sized ~40–80; re-counted with the label, whose one-for-one edits over
  the six kinds that carry it (the five `Choose…` kinds and
  `ChooseObjectsWithATotal`; a seventh, `ChooseWithoutTargeting`, waits for item
  434) are 53 sites in `mtgsim/src`, 58 in the tests and 6 in the dev
  GUI.

**The deck lists** hold one card in these families, as the second row
found: Selvala's Stampede, a vote from you, which still waits for
`information-model`'s reveal until a creature card. Read by running this
stop's family queries over `plans/references/tdc-names.txt`.

**Rules another item owns.** CR 701.38 had no atom in the corpus: its
first read deferred all four subrules to Phase 9 in a line each
(`atomic-tests/sessions/session-7a.md`). Eight were drafted at this
stop's review and approved by the owner ("The rules' atoms"). It has one
backlog entry, `backlog.md#24-voting-and-the-decisionprovider-choice-shapes`,
which the votes' PR rewrites to what is left. Flashback is
`permission-design`'s and `casting-from-other-zones`' (item 438).

## The rules' atoms

`python plans/specdb.py next --rule` for 701.38, 101.4 and 608.2, read
2026-12-01. `next` lists the atoms no test covers whole, so an atom a
test already claims in full is not in it: `ATOM-101.4-001`, which #334's
edict board covers, and seven more under CR 608.2.

| Atom | What it asks | Planned test |
|---|---|---|
| `ATOM-701.38a-001` (drafted at this stop's review and approved by the owner in round 2, as are the seven below) | a vote walks from the player its effect names, never from the active player, and nobody declines | the votes' PR, whole: an invented instant's vote cast on another player's turn. The row's four vote cards are sorceries and creatures, so none starts a vote off its controller's turn |
| `ATOM-701.38a-002` | the vote runs to its last voter and is counted then | the votes' PR, whole: Plea for Power at three seats, two votes for time and the third still asked |
| `ATOM-701.38b-001` | a vote among objects, one list read from the effect's controller | the votes' PR, whole: Council's Judgment at three seats |
| `ATOM-701.38b-002` | a vote among words, each word's votes counted apart | the votes' PR, whole: Lieutenants of the Guard at four seats |
| `ATOM-701.38b-003` | a vote among colors (Council Guardian) | not this row's: its card gains protection from a color chosen as it resolves |
| `ATOM-701.38c-001`, `-002` | "voting" reads a vote only: Brago's Representative gives no second answer to a plain choice, and Grudge Keeper does not trigger on one | partial in the votes' PR: a walk of choices asks `ChooseWord` and a vote asks `Vote`. Whole with the first reader of "voting" |
| `ATOM-701.38d-001` | a voter's several votes are all made at that voter's place in the order | not this row's: a voter's count of votes waits for `player-scoped-values` (the second row's decision 5) |
| `ATOM-101.4c-001` | Smallpox's four steps, each asked in APNAP order, never batched across steps | stays `COVERS-PARTIAL` on Harsh Mercy. Menacing Ogre adds a second partial: every number is chosen before the reveal and the life loss |
| `ATOM-608.2e-001` | each step's choices in APNAP order, then that step at once | stays partial on #334's boards; Menacing Ogre at four seats on another player's turn asks the active player first |
| `ATOM-608.2d-001` | a choice not made while casting is made as the effect resolves, never an illegal option | partial already; "Three Favors" at two seats is its board for an option that is not there: no third player is offered |
| the other fifteen under CR 608.2 | targets gone illegal, last known information, a division among objects, the final move to the graveyard, mana abilities while paying, actions on several players at once | not this row's: none reads a choose step, and a life loss on several players is built |

## Counted: what reads a choice, and what chooses another

The sections from here to "Filed at the close-out" keep this stop's
names as decided. #336's first review round renamed most of them (the
mark is `excludes_previous_choices`, the label `ChoiceMetadata`, a
selection an `AnswerFilter`, the two reads `AnswerScope`): the old name,
each to its new one, is in `archive/choices-architecture-landed.md`, and
the last section of this file uses the new ones.

Grouped by what the shape must do.

| What the card says | Cards | Example | Holds today |
|---|---:|---|---|
| "the chosen player", "that player", "it", after the one choose step of its kind | the 223 the first row counted | Kindred Dominance, Expel the Interlopers | `ChosenAs(kind)` |
| "chosen this way": every answer so far | 23 | Harsh Mercy, Slaughter the Strong; Thunderwave's "each creature not chosen this way" after one chooser | the same `ChosenAs(kind)`: two card words build one value |
| a later step that chooses other than what was chosen, each pick read by its own "that player" | 1 | Gluntch, the Bestower | `SecondPlayer`, `ThirdPlayer` |
| a later choice other than what was chosen, all read as one set | 2 | Fortunate Few's two instructions; Rejoin the Fight's one walk | `ObjectsTheOthersChose`; a walk's filter reading its own name |
| "choose a different opponent" for each of several objects | 1 | Dack Fayden, Helping Hand | nothing: a body done once for each object, `resolution-recipients-and-amounts`' |
| two choices of one kind kept together, where the text forbids no repeat | 3 | Vision Charm's "a land type and a basic land type … the first chosen type becomes the second chosen type", Illusionary Terrain as it enters; Cultural Exchange's two sets of creatures | nothing: item 442 leaves the ordinal read for its card, and the mark's two halves come apart here (below) |
| "each … chosen this way" as what a verb acts on | 0 players; 2 objects off the battlefield | Rejoin the Fight, Hew the Entwood | `EffectRecipient::ChosenAs` on a draw or a life loss, built at #334's pre-review |

Queries: `o:"chosen this way"` (23); `o:/chooses? another/` (17, none of
them a second choose step: another target, another than the source, or a
color chosen while drafting);
`o:/choose (a|an) (second|third|different) (player|opponent|creature|permanent|card|color)/`
(2); `o:/hasn.t been chosen/` (27: 23 a mode and 2 a value not chosen at
an earlier resolution, Fortunate Few and Rejoin the Fight the two inside
one resolution); `o:/(first|second) chosen/` (2);
`o:/players? chosen this way/` (0). Cultural Exchange was found by name:
two phrasings for "choose …. Choose …" of one kind with no "another"
found Gluntch alone
(`o:/[Cc]hoose [^.]*creatures?[^.]*\. [Cc]hoose [^.]*creatures?[^.]*\./ -o:target`,
0; the same for a player, 1), so the row is a floor.

**The rulings**, as #334 read them: Gluntch's "all three players must be
different players … If there are only two players in the game, you won't
choose a third player, and no one will create Treasure tokens"; Fortunate
Few's "each other player does so in turn order starting from the player
whose turn it is. Each player will know the choice made by previous
players."

**The rules.** CR 608.2c: the instructions are followed in the order
written, which is what "the nearest choose step before it" is measured
in. CR 608.2d and 608.2h: a choice is made as the effect applies and is
fixed once made. CR 608.2b: a choice never made is information that
cannot be found. CR 101.4b: a later chooser knows the earlier answers.
No rule defines "chosen this way"; the 23 cards use it for everything
chosen by the instruction it follows.

## The shapes after item 442

```rust
// types/effects.rs

/// The kind of thing a choice chose, and nothing else, for any number of
/// choices of it.
pub enum ChoiceKind { Color, CreatureType, CardType, Number, Player, Objects }  // + Word, decision 6

EffectPrimitive::Choose {
    value: Choice,  // `what` today; its kind is `value.kind()`, so the `kind` field is gone
    how: Choosers,
    /// "A second player", "another", "that hasn't been chosen this way":
    /// the step is offered nothing an earlier choose step of its kind
    /// chose, nor an earlier player of its own walk, and keeps its answers
    /// after theirs.
    other_than_those_chosen: bool,
    is_secret: bool,       // decision 7 of the second row
    // No `words`: decision 6 of this stop took the step's sentence out of this row.
}
Choice::Player { among: PlayerSet }   // `other_than` is gone: the mark says it

// What a later step reads, one arm for each of the card's two phrases.
// Decision 4 of this stop asks whether `ChosenAs` is renamed `TheChosen`,
// and decision 5 whether the recipient's second arm is built now.
EffectRecipient::ChosenAs(ChoiceKind)        // "that player", "it", "those creatures"
EffectRecipient::ChosenThisWay(ChoiceKind)   // "each card chosen this way"
ObjectFilter::ChosenAs(ChoiceKind)           // "of the chosen type", "one of the chosen creatures"
ObjectFilter::ChosenThisWay(ChoiceKind)      // "of a type chosen this way", "chosen this way"
AmountExpr::ChosenAs(ChoiceKind)             // "the chosen number", "that many"

// cards/authoring/recipients.rs: what the filter words `color(…)`,
// `creature_type(…)` and `card_type(…)` take, so that one word is written
// with a printed value or with a chosen one: "red permanents" is
// `each(color(Color::Red))` and "permanents of the chosen color" is
// `each(color(the_chosen_color()))`. It is authoring only: the word turns
// it into an `ObjectFilter` arm, and the engine never holds one. It has
// two arms today, so `the_chosen_creature_type()` and
// `a_creature_type_chosen_this_way()` build the same filter; the third is
// how the word tells the two reads apart.
pub enum PrintedOrChosen<T> {
    Printed(T),      // color(Color::Red)                  -> ObjectFilter::ByColor(Red)
    Chosen,          // color(the_chosen_color())          -> ObjectFilter::ChosenAs(Color)
    ChosenThisWay,   // color(a_color_chosen_this_way())   -> ObjectFilter::ChosenThisWay(Color)
}

// decision/question.rs: decision 7's label, with who the answer is for.
// The second PR's, with the walk one player answers for each player of.
pub struct ChoiceLabel {
    pub source: ObjectId,
    pub is_secret: bool,
    /// The player the answer is for, as `ChoiceAnswer::for_player` keeps
    /// it: the player asked, except where one player answers for each
    /// ("for each player, choose friend or foe").
    pub for_player: PlayerId,
}
```

**A marked step** is a choose step with `other_than_those_chosen` set:
its card says "a second player", "another" or "that hasn't been chosen
this way". Every other choose step is not marked.

**The kept list** is `ResolvingObject::choices`, today a `Vec<ChoiceMade>`
with one record for each kind. It becomes one record for each choose step
that has run, in the order run, back to the last step of its kind that
was not marked. Each record says what its step chose, or that its choice
was never made. Five rules say all of it, as the second review round
left them:

1. **Every choose step that runs keeps one record**: the answers it was
   given, or that its choice was never made (CR 608.2b). "Never made" is
   what it is today (`choose_value`, `engine/resolve.rs:905`): no chooser,
   no player, color or type left to choose, no pick inside a total, or a
   read of a choice never made. Two things are answers and not "never
   made", as today: a walk that reaches nobody chose nothing, and so did
   one player choosing objects with none left to choose among. So "Choose
   a creature. Choose another creature. Destroy each creature other than
   it" with one creature in play destroys that creature, as Duneblast
   destroys everything when nothing is chosen.
2. **A step that is not marked first removes the earlier records of its
   kind**, as today. A marked step removes nothing: its record goes after
   them.
3. **"The chosen …"** reads the last record of its kind. No record, or a
   record whose choice was never made, is a choice never made, so the
   step reading it does not happen. One answer is the value. Any other
   count where one value is needed is the error #334 built.
4. **"Chosen this way"** reads every answer of every record of its kind.
   No record, or none whose choice was made, is a choice never made.
5. **A marked step's options** leave out every value rule 4 would read,
   its own walk's earlier answers among them. It is built wherever the
   question lists its options, since leaving one out is a line over the
   list: a player, objects, a color, the two types and a word. A number
   is asked as a range, and its one printed card chooses "a number that
   hasn't been chosen" across resolutions (The Toymaker's Trap), so the
   mark on a number is not built: the step errs as it resolves, and the
   third row, `values-kept-past-the-resolution`, builds it with that
   card.

**A record that says "never made" is finished, not waiting** (the owner
asked in review why one is kept, and whether they pile up). Nothing comes
back to fill it: the step is over, and the record is the fact that it
chose nobody. It is kept because the step after it has to find that
fact. Gluntch at two seats: the third step has no player left to choose,
and "that player creates two Treasure tokens" must read a choice never
made, as its ruling says ("you won't choose a third player, and no one
will create Treasure tokens"). With no record, rule 3 would hand that
step the second player. Such a record gives rule 4 no answers and rule 5
nothing to leave out. And none outlasts its resolution: the list is made
empty as an object starts to resolve and dropped as it finishes, so the
most one list ever holds is one record for each choose step its card
prints, three for Gluntch.

**Whether the rules hold** (the owner asked in review how they are known
to, and whether it can be proved). There are two claims, and one of them
can be proved.

*The bookkeeping can.* The list lives on the object resolving, made
empty at `engine/stack.rs:66` and dropped at `:88`. Three functions touch
it today, all in `engine/resolve.rs`: `keep_as` (`:1045`) and
`add_answer` (`:1053`) write and `answers_kept_as` (`:1011`) reads. The
vector goes private inside a type whose methods are the rules and nothing
else, so no fourth writer can appear:

```rust
// types/effects.rs: `ChoiceMade` today. The owner asked in review whether
// it should be `MadeChoice`; a record may now say its choice was never
// made, so neither order of "made" fits it, and it takes the list's name.
pub struct KeptChoice {
    pub kind: ChoiceKind,
    /// `None`: the step ran and its choice was never made (CR 608.2b).
    pub answers: Option<Vec<ChoiceAnswer>>,
}

// state/game_state.rs: what `ResolvingObject::choices` becomes.
pub struct KeptChoices(Vec<KeptChoice>);

impl KeptChoices {
    /// Rules 1 and 2. `answers` is `None` for a choice never made.
    pub fn keep_as(&mut self, kind: ChoiceKind, answers: Option<Vec<ChoiceAnswer>>, other_than_those_chosen: bool);
    /// One more answer to the record a walk opened last. An error when no
    /// walk opened one.
    pub fn add_answer(&mut self, kind: ChoiceKind, answer: ChoiceAnswer) -> Result<(), String>;
    /// Rule 3: the answers of the last record kept as `kind`. `None` when
    /// there is none, or its choice was never made.
    pub fn last_kept_as(&self, kind: ChoiceKind) -> Option<&[ChoiceAnswer]>;
    /// Rule 4: every answer of every record kept as `kind`. `None` when
    /// there is no record, or none whose choice was made.
    pub fn all_kept_as(&self, kind: ChoiceKind) -> Option<Vec<&ChoiceAnswer>>;
}
```

What the type must do can be said without it: keep every step that ever
ran, remove nothing, and work each read out from that whole history.
"The chosen" is what the most recent step of its kind chose. "Chosen this
way" is everything chosen by the steps of its kind since the last one not
marked. The list is right if it always gives those two answers, and it
does, by induction over its three writes:

- It starts empty, where both sides read "never made".
- A `keep_as` that is not marked leaves exactly its own record of the
  kind, and the history's steps since the last one not marked are exactly
  that step.
- A marked `keep_as` adds one record to the end of both.
- `add_answer` adds one answer to the last record of both.

No other write exists, so the two never part.

That argument was also run, since an argument can be wrong.
`plans/references/kept-choices-soundness-probe.py` builds the list and
the whole history side by side. After every step it compares both reads,
and before every question the options a marked step leaves out. It does
so for every sequence of choose steps up to a length, each step marked or
not and one of: never made, one value, an objects pick of none to two, a
walk of none to two players. Over 2,200,880 sequences, two kinds to four
steps and one kind to five, it found no difference.

Run with `--old` the probe checks the rules as this note first wrote
them, and fails at once on three cases that wording got wrong. A marked
step never made, with nothing before it, read as "chose nothing". A walk
that reached nobody, marked or not, read as "never made". Rules 1, 3 and
4 above are the corrected ones. The build ports the probe as a unit test
on the type.

*That the two reads are what a card means cannot be proved.* It is a
reading of English: the 23 printed cards that say "chosen this way", the
223 that say "the chosen", and their rulings. It is tested, a board for
each ruling. The places where a card's text does not force one reading
are named and not built: a read after a "may" or an "if" that chose again
(decision 1), an earlier pick named by its ordinal (Vision Charm), and a
loop, which nothing resolves yet. A card that needs a third read is a new
method here and a new arm, and the argument above is redone for it. The
owner, round 3: that is fine, since a card's author is responsible for
writing its English into card data correctly.

**Three more questions from the owner, round 3.**

*Can the probe be trusted while the choice kinds are not all built?* Yes,
for what it checks. The list never looks at what a value is. A kind is a
key it compares for equality (`choice.kind == kind`, in each of the three
functions), so a new kind, `Word` in this row, is one more key. The
probe's sweep over two kinds is what shows that a step of one kind leaves
another kind's records alone. What a later row can add that the probe
has not seen is a new write or a new read. Each would be a new method on
`KeptChoices`, the one place it can go, and the probe gains that
operation in the same commit. The selections the earlier stop settled
(those who gave a word, the highest number, the most chosen) are not new
reads: each filters what rule 4 returns.

*Is it kept in CI?* Yes, as the Rust unit test on the type, which `cargo
test` runs on every PR against the real code. The Python file checks the
rules as this note writes them and not the type, so it stays in
`plans/references/` as this stop's record, and CI does not run it. The
Rust sweep's depth is set at the build so that the debug run stays under
a second.

*Where Vision Charm and Illusionary Terrain fit.* Both name a pick by
its place: "each land of the first chosen type becomes the second chosen
type". Two things are missing for them, and nothing built here is in
their way.

- **A step that keeps its record beside the earlier one while a repeat is
  allowed.** Vision Charm's "choose a land type and a basic land type"
  may name one type twice. That is the first half of the mark without
  the second ("The mark is two facts in one flag", below).
- **A read by place.** "The first chosen type" is the first record since
  the last step not marked, and "the second" is the next. The list
  already keeps those records in the order run, so this is a third
  method, and the probe's reference gains "the n-th step since the last
  one not marked".

Vision Charm chooses as it resolves, so it would use this list.
Illusionary Terrain chooses "as this enchantment enters", and a static
ability reads the two types for as long as it stays: that is a value kept
on the permanent, which is `values-kept-past-the-resolution`'s store,
with the same read by place. Both also need a land type as a kind, which
no choose step has. They are the two printed cards with these words, and
they are filed ("Filed at the close-out").

**When a record joins the list.** One chooser is asked and then keeps
(`engine/resolve.rs:877`), so its own question reads the list as it stood
before the step: "that player chooses another player" reads the earlier
pick. A walk opens its record before its first question (`:886`), so that
each later player's options can leave out the earlier players' picks, and
while it walks the last record of the kind is its own. A walk's question
that read "the chosen creature" of its own kind would therefore read the
walk, never the step before it. The mark is how a walk's card says
something about earlier picks; the check for a question that reads its
own kind is in the item decision 1 files.

**A marked step beside a secret answer shows it**, since its option list
leaves the answer out. No printed card does this, and nothing refuses it
in this row (decision 1): the check is in the item decision 1 files, and
`information-model` decides what a seat's view does with such a list.

**The mark is two facts in one flag**: its answers are kept after the
earlier ones, and it is offered none of them. Both printed cards that
need it want both. Three printed cards want the first alone (the count
table's row): Vision Charm's two types may be the same type, and Cultural
Exchange's second set is not "another" set. None is this row's, and the
item filed for the ordinal read says that the flag splits in two when one
of them is written.

**The authoring words.** Six go: `choose_a_second_player`,
`choose_a_third_player`, `then_each_other_player_chooses_objects`,
`the_second_chosen_player`, `the_third_chosen_player` and
`one_the_others_chose`. Two arrive: `.other_than_those_chosen()` on any
choose step, and `each_player_chosen_this_way()` (decision 5). And the
words that stay now mean what they say: `the_chosen_player()`,
`the_chosen_objects()`, `one_of_the_chosen_objects()`,
`the_chosen_number()`, `the_chosen_color()`,
`the_chosen_creature_type()` and `the_chosen_card_type()` read the one
answer; `objects_chosen_this_way()`, `a_color_chosen_this_way()` and
`a_creature_type_chosen_this_way()` read every answer. The two filter
words for objects are `one_of_the_chosen()` and `chosen_this_way()`
today. Each takes "objects" so that it says what kind it reads beside
`each_player_chosen_this_way()` (the owner, design review rounds 2 and
3; twelve sites and three). Harsh Mercy's walk and Kindred Dominance's one chooser
build the same filter today; the registry then refuses "the chosen type"
after a walk, where either word passes now.

**Objects say "each … chosen this way" with the filter word** (the owner
asked in review why the new word is the players' alone).
`objects_chosen_this_way()` is a filter, and `each(…)` makes any filter
what a verb acts on, so Druid of Purification's "Destroy each permanent
chosen this way" is `destroy(each(objects_chosen_this_way()))`, "each
creature chosen this way" is
`each(creature().and(objects_chosen_this_way()))`, and "all other
creatures" is `each(creature().other_than(objects_chosen_this_way()))`:
one word for every type. No object filter matches a player, so the players' read
is a word of its own on the recipient. `EffectRecipient::ChosenThisWay`
takes a kind all the same, and over objects it runs the function
`the_chosen_objects()` runs today (`kept_as_recipients`,
`engine/resolve.rs:1068`), reading rule 4's records where that word reads
rule 3's. `each(…)` walks the battlefield only, so the recipient is what
reaches a chosen card in a graveyard, and its authoring word arrives
with the first card that chooses one (Rejoin the Fight, Hew the Entwood).

```rust
// Gluntch's three players, on "Three Favors"
sequence([
    choose_player(you(), Everyone),
    choose_objects(the_chosen_player(), creature().and(they_control()), exactly(1)),
    Effect::Instruction(they_put_two_counters, the_chosen_objects()),
    choose_player(you(), Everyone).other_than_those_chosen(),   // "a second player"
    draw_cards(the_chosen_player(), 1),
    choose_player(you(), Everyone).other_than_those_chosen(),   // "a third player"
    gain_life(the_chosen_player(), 2),
])

// Fortunate Few
sequence([
    choose_objects(you(), non(land()).other_than(you_control()), exactly(1)),
    choose_objects(each_opponent(), non(land()).other_than(they_control()), exactly(1)).other_than_those_chosen(),
    destroy(each(non(land()).other_than(objects_chosen_this_way()))),
])
```

**What the mark replaces.** A walk whose players may not repeat a pick
("each opponent chooses a creature card in your graveyard that hasn't
been chosen") is written with the mark. Today it is written as a filter
on the walk's own kind, which `ChoicesRead::other_than` lets pass; that
exception goes with the spelling it was for. One test board and three
lines of the registry's test move.

**The scan for what outlasts the resolution names every read.** A
granted ability, a delayed trigger, a token's ability or a replacement
outlasts the choices, and the registry finds a read inside one by
matching `"ChosenAs("` in its printed form (`names_read_in`,
`cards/registry.rs:1944`). The second arm, and each selection of the
second row's decision 4, is invisible to that match, so the scan takes
the list of every read's printed name, with a board for "chosen this
way" read by an ability that outlasts it.

## Each card, cast from a hand

Each card below was written in a scratch test with every word the tree
has and a stand-in for each word this row adds, put in a hand, cast from
a pool of exactly its cost through `cast_spell`, and resolved under the
random agent, on player 0's turn. The scratch file is not in the tree,
so the table is what it showed and cannot be run again from it; each
card's own board in the build casts it the same way.

| Card | Seats | What exists, as cast | What this row adds | As cast |
|---|---:|---|---|---|
| Menacing Ogre, {3}{R}{R}, 3/3 with trample and haste | 4 | an entering trigger; "each player chooses a number" with no most; a life loss on a group; counters on the source under an "if" | the secret mark, the reveal, the highest number as a group and as an amount, "if you are one of those players" | resolves; its trigger asks players 0 to 3 in turn order for a number of 0 or more |
| Prisoner's Dilemma, {3}{R}{R} | 3 | each opponent chooses from a printed few; damage to each opponent, under an "if" and not | the word, the secret mark, the reveal, "if each opponent chose", "each opponent who chose silence" | resolves less its last line, players 1 and 2 asked. **Flashback {5}{R}{R} is not castable**: `AlternativeCost::Flashback` is an arm no cast reads |
| Plea for Power, {3}{U} | 4 | each player chooses from a printed few; an extra turn and a draw under an "if" and its "not" | the vote from you, the word, "gets more votes" | resolves; players 0 to 3 asked |
| Council's Judgment, {1}{W}{W} | 3 | each player chooses "a nonland permanent you don't control", where "you" stays the caster; exile each of a filter | the vote, the most chosen | resolves; players 0 to 2 asked, each offered the two creatures the caster's opponents control and never the caster's own |
| Lieutenants of the Guard, {4}{W}, 2/2 | 4 | an entering trigger; counters on the source and 1/1 white Soldier tokens, each by an amount | the vote, the word, a count of answers | resolves; players 0 to 3 asked |
| Truth or Consequences, {2}{U}{R} (decision 3) | 4 | a draw by an amount; "choose an opponent at random"; damage to the chosen player of three times an amount | the secret vote, the word, a count of answers | resolves; players 0 to 3 asked, and one opponent takes the damage |
| Druid of Purification, {3}{G}, 2/3 (added in review round 2) | 4 | an entering trigger; each player chooses up to one "artifact or enchantment you don't control", where "you" stays its controller; a pick an earlier player made may be made again; destroy each permanent chosen | "starting with you", on a walk that is not a vote | resolves; players 0 to 3 asked; a permanent two players chose is destroyed once, a player who chooses nothing is allowed, and what nobody chose stays |

**Druid of Purification joins the votes' PR** (the owner asked in review
whether registering it helps the tests). It does, three ways. It is the
row's one registered card whose walk "starting with you" is not a vote,
so the starting player is shown to belong to the walk, with the vote one
of two users of it. It is the registered walk of plain choices that
`ATOM-701.38c-001` and `-002` need beside a vote: its question is a
choice of objects and never `Vote`. And it reads "each permanent chosen
this way" after a walk whose players may repeat a pick (its ruling),
where Fortunate Few's players may not, so rule 5 has a registered card on
each side. It waits for that PR because "starting with you" is built
there: cast on its controller's turn, as above, today's order is already
right, and entering on another player's turn it would not be. It is in no
Tarkir: Dragonstorm deck list, and its set file (Forgotten Realms
Commander, 2021-07-23) is new.

Menacing Ogre's number is read into a life loss, which takes any number
at its edge (item 443, the open number and the performers not read for
one). Lieutenants of the Guard's Oracle text now reads "Put a +1/+1
counter on this creature for each strength vote and create a 1/1 white
Soldier creature token for each numbers vote", one sentence where the
second row quoted two.

## Decisions

Each in `/review-round`'s format.

### Decision 1 — what settles which step "the chosen player" means

**Retrofit cost if chosen wrong.** Low. No game, log or save moves on
it: the question is what is checked about a card's text, and when.

**The condition, as the owner corrected it in review.** Item 442 records
it as "which step a single read means is never found out as the card
resolves", and this stop first read that as a rule to enforce. The
owner, design review round 1: "I don't think I ever made an assertion
this strong", and a read found as the card resolves is acceptable where
a card needs one. So the rule is rule 3 and no more: "the chosen" reads
the last record of its kind, whichever step kept it.

In text that runs straight through, the last record kept is the nearest
choose step before the read, so the card's text decides it (CR 608.2c).
Three shapes make it something else, and this is what the engine does
with each:

1. **A branch.** "Choose a player. You may choose another player. That
   player draws a card": the second player draws if one was chosen, and
   the first if not. "You may choose another creature. Destroy each
   creature chosen this way" destroys everything chosen on either path.
2. **Several answers.** "Each player chooses a number. You draw that many
   cards": an error as it resolves and a refusal in the registry's test,
   both built in #334.
3. **Two steps and no read of the one answer between.** "Choose a
   player. Choose another player. That player draws a card": the second
   player draws. A reader could take the word either way, where Gluntch
   reads each pick before the next is made.

**Whether a card needs the first** (the owner asked for printed or custom
cards that would). No printed card was found. Seven phrasings for a
second choice of one kind made under a "may" or an "if" found two cards
that choose once inside a branch and read inside it, Vesuvan
Shapeshifter and Goblin Festival, and none that chooses again and reads
after
(`o:/may choose (another|a different|a new|a second) (player|opponent|creature|permanent|color|creature type|card type|number|card)/`,
1; `o:/if [^.]*, (you |they )?(may )?choose (another|a different|a second|a new) /`,
0; `o:/[Oo]therwise, [^.]*chooses? (a|an|another) (player|opponent|creature|permanent|color|creature type|number)/`,
0; `o:/flip a coin\. [^.]*, choose /`, 1; and three for "choose …. …
may or if … choose", 0 beside Dack Fayden). A custom card can: "Choose a
player. Flip a coin. If you win the flip, choose another player. That
player draws three cards" is ordinary Magic with one meaning, the last
player chosen, and rule 3 is that meaning. A refusal of the first shape
would have kept it from being written.

A loop is a fourth: a read at the top of a body done once for each
player, or repeated, would read the record its last pass kept. No loop
resolves today (`Effect::ForEach` and `Effect::Repeat` are refused,
`engine/resolve.rs:597`–`:603`), so what it reads is
`resolution-recipients-and-amounts`', with the loops and Dack Fayden's
"a different opponent" for each.

**What the stop put.** Three options, each with the registry's test
refusing the first and third shapes and its check moved out of the test
module so the tests' invented spells pass through it:

- **A. The three refusals, and an error at resolution for the third**, as
  item 442 proposes. The second already errs there for free, since the
  read sees the count. The third needs each record to remember whether a
  single read has read it: a `bool` on `ChoiceMade`, written as a step
  that reads the one answer starts, and checked by the next such step.
  *Code*: 35–50 for the refusals with their boards, 25–40 more for the
  mark and its board. *Performance*: none to measure. *Upkeep*: one more
  piece of state on the resolving object, copied by a fork, whose only
  reader is an error no checked card can reach. It catches the first
  case only on the path where the "may" is taken with a marked step.
- **B. The three refusals, and nothing new at resolution.** A card that
  reached no check reads the last record, by rule 3. *Code*: 35–50.
  *Upkeep*: the check is one function over an effect, and each door a
  card comes through calls it: the registry's test, the tests' spell
  builder, and a custom card's door when there is one.
- **C. B, and the kept list is put back as a branch ends.** As a "may",
  an "if" or a mode finishes, the engine restores what was kept before
  it, so a choice made inside is gone outside, on every path and for
  every card. The registry's walk already models exactly this; the
  engine would then do what the test assumes. *Code*: B's, and about 25
  in `resolve_effect_step`'s three arms with a board. *Performance*: a
  copy of the kept list at each branch, which is empty in every
  resolution that has not chosen. *Upkeep*: a rule of the engine no card
  can write around, at a price: "you may choose another creature.
  Destroy each creature chosen this way" can no longer be written, since
  the pick made inside the "may" is gone by the destroy. Probed at this
  stop: with the three arms restoring the list, all 3,192 tests pass, so
  no board today reads after a branch what was chosen inside it.

The stop recommended B. The owner, round 1: a registry test that ensures
cards are authored correctly is added after the engine works, and this
is "splitting hairs" while the engine is half done.

**Taken: D, no new refusal in this row** (the owner, design review round
1, 2026-12-01).

- **The engine follows rule 3** for the first and third shapes, and
  nothing checks them.
- **What #334 built stays**, kept right against the new arms: the
  registry's walk of what each step keeps (`chosen_name_problems`), its
  refusal of a read of a kind nothing kept, and the second shape's
  refusal and error. With two reads the second shape now covers "the
  chosen type" after a walk, as it covers "the chosen number". Its scan
  for a read that outlasts the resolution matches a read by its printed
  name, so it is told the new arm's ("The shapes after item 442"); left
  alone it would stop seeing reads it sees today.
- **The check stays in its test module.** The row's invented spells reach
  it as fixtures on the castable list (decision 3), which the registry's
  test already walks.
- **A step that asks for what is not built errs as it resolves**, as
  every unbuilt arm does (`engine/resolve.rs:882` is the pattern). Here
  that is the mark on a number: a line in `choose_value`, an engine
  guard and no registry test.
- **The checks an author's mistake would want are one item**, filed at
  the close-out and slotted to `rulings-for-every-card`: the first and
  third shapes; a walk's question that reads its own kind; the mark on
  one chooser's step with nothing of its kind chosen before it, which
  leaves nothing out; the mark on a secret step or beside a secret
  answer not yet revealed, which shows the answer by leaving it out;
  and the door a card from outside the registry comes through. Sized
  ~100–165 with boards, from this stop's counts of each. The stop
  before this one, in its decision on the secret mark (the second row's
  decision 7, in the table at this stop's top), planned two registry
  checks of the same kind: that a secret answer is read only after its
  reveal, and that no secret step chooses objects until
  `ChooseWithoutTargeting` has a label (item 434). This stop applies the
  owner's rule to both: the first joins the item, and the second is an
  error as the step resolves. Put to the owner in rounds 1 and 2, who
  resolved the thread on it in round 3 with no objection.

### Decision 2 — where the PR splits, and the two names

**Retrofit cost if chosen wrong.** None in code; a PR past the band costs
its review.

Re-counted piece by piece. The sizes rest on #334's own commits, which
built the same kinds of piece: the second names were 315 lines, a new
question through every client 430 (the pick limited by a total, 18
files), a card with its ruling boards 100 to 220, and a new game event is
16 sites. The band counts code and tests; cards and the dev GUI sit
beside it.

| Piece | Code | Tests | PR |
|---|---:|---:|---|
| Item 442: the three names gone, the kept list as a type with a record for each step and a unit test for each rule, the two reads, the mark; the registry's scan naming every read; Fortunate Few and "Three Favors" moved onto it, the second as a fixture | 165–255 | 205–310 | 1 |
| Decision 7: the secret mark, the reveal and its event, the label on the six question kinds that carry it. Each step's words (item 437) are not in it: decision 6 of this stop | 175–275 | 95–145 | 1 |
| Decision 6: the word as text, `ChooseWord` through every client | 110–170 | 60–100 | 1 |
| Decision 4, less what only a vote reads: a selection by word or by the highest; the group narrowed to who gave it; the number; "if you are one of those players"; "if each opponent chose" | 110–170 | 80–130 | 1 |
| Menacing Ogre's boards; Prisoner's Dilemma's rule on its half-card fixture (decision 3) | — | 220–330 | 1 |
| **The first PR, `secret-choices-and-words`** | **560–870** | **660–1,015** | **1,220–1,885** |
| Decision 2's rest: a named starting player, and one player answering for each, whose question says who the answer is for; the friend-or-foe fixture's board | 60–100 | 55–90 | 2 |
| Decision 5: the vote's mark on the walk, `Vote` through every client, one vote each | 150–230 | 80–130 | 2 |
| Decision 4's vote readers: the most chosen as objects, a count of answers, "gets more votes" | 90–140 | 70–110 | 2 |
| The boards of Plea for Power (five rulings), Council's Judgment (six) and Lieutenants of the Guard (seven), 130–200 each, of Truth or Consequences (no rulings, decision 3), 80–120, and `ATOM-701.38a-001`'s vote from a player who is not active, on an invented instant, 40–60; of Druid of Purification (one ruling, added in review round 2), 80–130 | — | 590–910 | 2 |
| **The second PR, `votes-in-turn-order`** | **300–470** | **795–1,240** | **1,095–1,710** |

**2,315–3,595 for the two**, re-counted after design review rounds 1 to 3:
decision 1's refusals and the check's move left item 442's row; the kept
list's type joined it, with the soundness probe ported as its unit test,
120–160 lines; the check that a secret answer is read after its reveal
left decision 7's, and so did each step's words (decision 6); and the
vote's first atom and Druid of Purification each added a board to the
second PR. #334 grew 472 lines, 18%, in its pre-review, which no piece
above counts. With that the first PR reads 1,440–2,220 and the second
1,290–2,020, against the band's 1,500–2,500
(`engineering-practices.md#sizing-a-phase`). "Words" in the first PR's
name is the word a player chooses ("silence or snitch"), which it still
builds. The second row's table counted this PR at 1,320–2,150
before item 442, the label's sites after #334 and the rule board for a
card that cannot be registered.

- **A. Secret choices and words, then votes**, as the table. The first
  PR is everything a choice needs that is not a vote: item 442, the
  mark, the reveal, the label, the word and the readers Menacing Ogre and
  Prisoner's Dilemma print. The second is the two parts of the walk no
  card has asked for yet, who starts and who answers, and the vote on
  them. Every printed word card that can be registered is a vote, so the
  word's printed cards arrive in the second PR, and its first PR consumer
  is Prisoner's Dilemma's rule on its half-card fixture.
- **B. The word with the votes.** The first PR is item 442, decision 7,
  the number's readers and Menacing Ogre: 905–1,410, 1,070–1,660 with
  the pre-review. The second is everything worded: 1,320–2,060, and
  1,560–2,430 with it, at the band's top. Each PR's pieces then have a
  printed, registered consumer; the two are lopsided the other way.
- **C. One PR**: 2,225–3,470 before the pre-review, past the band.

B's and C's numbers are the stop's first count, before the review's
re-count above.

**Settled: A, named `secret-choices-and-words` and
`votes-in-turn-order`** (the owner, design review round 1, 2026-12-01;
CR 701.38a's words for a vote's walk). The
first half reads inside the band; the second starts under it and ends
inside it, and is whole. The first half is the one
the next rows build on: `linked-abilities` and `information-model` read
the mark and the label, and neither reads a vote.
`choices-architecture.md#5-the-build-sized` and the route's Sizing table
take the two rows at the first build commit.

### Decision 3 — Prisoner's Dilemma cannot be registered, and what proves a secret word

**Retrofit cost if chosen wrong.** A card function and its boards, about
80–120 lines of tests, added or left out.

**The finding.** Prisoner's Dilemma prints "Flashback {5}{R}{R}". Nothing
casts a card from a graveyard, which is why Divine Reckoning waits (item
438, the two cards #334 could not register). It is the one printed card
that reads "if each opponent chose" (`o:/if each (opponent|player) (chose|voted)/`,
1). Of the three others that read "each player who chose"
(`o:/each (player|opponent) who chose/`, 4 with it), Master of
Ceremonies and Seize the Spotlight act once for each such player, which
is `resolution-recipients-and-amounts`', and Wheel of Misfortune chose a
number. So no printed
card that can be registered proves a secret word outside a vote. One
proves it inside a vote: Truth or Consequences (Doctor Who, {2}{U}{R},
no rulings), "Each player secretly votes for truth or consequences, then
those votes are revealed. You draw cards equal to the number of truth
votes. Then choose an opponent at random. Truth or Consequences deals 3
damage to that player for each consequences vote." Everything in it
beside the secret vote exists and was cast.

- **A. Its rule on a fixture now, the card with
  `casting-from-other-zones`, and Truth or Consequences in the votes'
  PR.** The first PR adds "Prisoner's Dilemma Fixture": the card's text
  less its flashback, a half-card, with its one ruling tested on it;
  item 438 gains the card. The second PR registers Truth or
  Consequences, the first card where the secret mark and the vote's mark
  meet (six cards print "secretly votes"). It is in the table above at
  80–120 of the second PR's tests.
- **B. The fixture only.** A secret vote is then written by no card. The
  second PR is 80–120 lighter.

**Settled: A** (the owner, design review round 1, 2026-12-01). Two marks
that compose on one step land with a card that composes them.

**The owner's standing practice, set with it**: this was not a decision
to put. When a row's card cannot be registered for a reason another row
owns, the row looks for a simpler printed card that tests the same
thing, and failing that writes a fixture now and files the card where
its blocker is built; it does not go without. A design note states that
as a finding. Queued for the practices page
(`handoffs/process-pr.md`).

**Where this row's invented spells live.** In
`cards::fixtures::choices`, on the castable list (`CASTABLE`,
`cards/fixtures/triggers.rs:22`), and not inside a test file, where
#334 built its three. The fixture pool then plays each in CI's checked
sitting, and the registry's test walks each with every check it has.
That is Prisoner's Dilemma Fixture, decision 5's arm, the votes' PR's
instant for `ATOM-701.38a-001`, and "Three Favors" and "Named Apiece"
as item 442 and decision 5 rewrite them. "One Apiece", which nothing
here touches, stays where it is.

**Done means, as this makes it**: Menacing Ogre, Plea for Power,
Council's Judgment, Lieutenants of the Guard, Truth or Consequences and
Druid of Purification (added in review round 2, "Each card, cast from a
hand") registered with their rulings tested; Prisoner's Dilemma's rule on its
half-card fixture with its ruling tested, and the card filed on item
438.

### Decision 4 — the name of the read that takes one answer

**Retrofit cost if chosen wrong.** A rename on 51 lines of `mtgsim/src`,
one of them the text the registry's scan matches; no test or dev GUI
line names the arm.

**The problem.** The read is two arms now. `ChosenThisWay` is the card's
phrase. `ChosenAs(kind)` was named when it was the only read, "chosen as
a player", and beside its twin it does not say that it takes the one
answer of the nearest step. Twins name their case
(`engineering-practices.md#names`).

- **A. Rename it `TheChosen`**, on the recipient, the filter, the amount
  and `PrintedOrChosen`'s arm: `TheChosen(Player)` is "the chosen
  player", `ChosenThisWay(Player)` is "each player chosen this way". The
  authoring words do not change. *Code*: 51 lines edited in the first
  PR, as a commit of its own ahead of item 442's and beyond decision 2's
  table.
- **B. Keep `ChosenAs`.** No edit; its doc comment carries the meaning.

**Settled: A** (the owner, design review round 1, 2026-12-01). It is the
name the authoring words already use (`the_chosen_player()`), and item
442 edits the recipient's and the filter's sites in the same PR; the
amount's sites change for the name alone.

### Decision 5 — "each player chosen this way" as what a verb acts on: now, or with its card

**Retrofit cost if chosen wrong.** One arm on `EffectRecipient` with its
arms in the read list and the scan, about 15–25 lines, and one board;
added later or removed later at the same price.

**The problem.** #334's pre-review built "each player chosen this way
draws a card" on `ChosenAs`: a draw and a life loss take each player a
walk's answers chose (`acts_on_each_player`,
`engine/choices_read.rs:108`), and every other verb that takes one
player is refused there (item 441, the two spellings of "each player
sacrifices all"). Under item 442 `ChosenAs` on a recipient is the one
answer, so that reading needs `EffectRecipient::ChosenThisWay` or it is
gone. The count table has its row: no printed card chooses several
players and acts on each, and the two that act on "each card chosen this
way" choose in a graveyard or among revealed cards, which no choose step
reaches. Its one writer in the tree is an invented spell in a test
(`tests/phase_several_choosers_at_one_step_integration_test.rs:854`).

- **A. Build the arm now.** `each_player_chosen_this_way()` writes it;
  the verb rule stays as built: a draw and a life loss act on each player
  chosen, and any other one-player verb on it is refused by the check and
  errs at resolution, until item 441's row widens the list.
  `the_chosen_player()` after a walk is refused, as "the chosen number"
  is. *Upkeep*: an arm whose only writer is a test until Rejoin the
  Fight or a custom card.
- **B. Leave the arm to its card.** #334's board and its two lines of
  the registry's test go; after a walk no recipient reads the players
  chosen, and the registry says so. The arm arrives with a choose step
  over a graveyard, which the second row filed at `information-model`.
  *Upkeep*: nothing unbuilt is promised; what #334 built is taken out.

**Settled: A, with a fixture for the arm** (the owner, design review
round 1, 2026-12-01: "why not a fixture to exercise the new arm?"). The
arm's one writer was "Named Apiece", an invented instant inside #334's
test file. It becomes a fixture of that name in
`cards::fixtures::choices`, on the castable list, written with
`each_player_chosen_this_way()` (decision 3, "Where this row's invented
spells live").

### Decision 6 — where a choose step's words come from (raised in review)

Rewritten after design review round 2, where the owner said the first
writing could not be followed.

**Retrofit cost if chosen wrong.** Low. `ChoiceLabel` is a struct, so a
field added later touches no question's pattern sites again. A later
answer costs the field, the words of each choose step a card writes (18
steps in 12 card files today), and whatever fills them.

**The problem, on Gluntch, the Bestower.** As its trigger resolves, the
game asks four questions in a row:

1. choose a player, who will put counters on a creature;
2. that player chooses a creature they control;
3. choose a player, who will draw a card;
4. choose a player, who will create Treasure tokens.

Questions 1, 3 and 4 reach whoever answers as the same thing: "Gluntch
asks you to choose a player", and a list of players. A person at a GUI
sees three prompts alike, and an AI client three questions alike. Only
their order says which is which. That is item 437.

The stop before this one closed it by putting on each question the
sentence it comes from, so that the third prompt reads "Choose a second
player to draw a card" (its decision on the secret mark and the label,
settled A on 2026-11-18). This decision is where the engine gets that
sentence. The engine never reads it: it hands it to whoever is asked, so
the string goes from the card to the step to the question and no
further. A card's whole text is already written once in its file, as one
string.

- **A. The card writes the sentence again, on the step.** As settled.

  ```rust
  let text = "At the beginning of your end step, choose a player. They put two +1/+1 counters on a creature they control. \
              Choose a second player to draw a card. Then choose a third player to create two Treasure tokens.";
  // ... and further down, on the third question's step:
  choose_player(you(), Everyone).other_than_those_chosen().worded("Choose a second player to draw a card")
  ```

  The sentence is in the file twice, and a test checks that the second
  copy is found in the first. *Code*: 60–80, with 20–30 of tests, inside
  decision 2's table. *To live with*: every choose step on every card
  types its sentence a second time, 18 steps today. A wrong copy is
  caught only by that test, which is a registry check of the kind
  decision 1 put after the engine.

- **B. The card writes its text once, and says which steps come from
  which sentence.**

  ```rust
  // A sketch. This form does not exist.
  by_sentence(text, [
      vec![choose_player(you(), Everyone)],                                               // "... choose a player."
      vec![choose_objects(the_chosen_player(), ...), put_counters(...)],                  // "They put two +1/+1 counters ..."
      vec![choose_player(you(), Everyone).other_than_those_chosen(), draw_cards(...)],    // "Choose a second player to draw a card."
      vec![choose_player(you(), Everyone).other_than_those_chosen(), create_tokens(...)], // "Then choose a third player ..."
  ])
  ```

  The engine cuts the text where its sentences end and gives each choose
  step the sentence it sits under. Nothing is typed twice, and no test
  has copies to keep equal. A modal card's prompt gets each mode's words
  this way already: a mode is one line of the text, and the engine cuts
  by line (`ModeList::take_words_from`, `types/effects.rs:1405`). A
  choose step cannot be cut by line, since Gluntch's four questions share
  one. *Code*: not sized. It is a new way to write an ability, and it
  needs a rule for where a sentence ends and for a sentence that holds
  two choices. *To live with*: two ways to write an ability, the new one
  for a card that asks more than once.

- **C. Leave the prompts alike for now.** This PR still gives each
  question its label, since the secret mark needs one: which card asks,
  and whether the answer is secret. It does not add the sentence. Item
  437 stays open and moves to `information-model`, the row that designs
  everything a client is shown ("what a client is handed": the owner,
  #308; `backlog.md` §2.38), with the owner's condition written on it:
  the text is written once, which is B. *Code*: the first PR is 80–110
  lighter. *To live with*: until that row, Gluntch's three prompts are
  told apart by their order, as they are today. The card plays right
  under every option. What shows a prompt to anyone today is the dev
  GUI and the log.

**What each gives up.** A works now and types every sentence twice. B
types it once and is design this stop has not done. C types nothing
twice and leaves the three prompts alike until `information-model`.

The stop recommended C, and B when `information-model` takes the item.

**Settled: C, and B is refused** (the owner, design review round 3,
2026-12-01): "I worry about effects that span multiple sentences, and
linked effects for B so that's a no-go". So the label lands with
`source` and `is_secret`, and `for_player` in the second PR; no step
carries a sentence; and item 437 moves to `information-model` with two
conditions from the owner on whatever closes it: a card's rules text is
written once, and a step's words are not found by cutting that text into
sentences.

## The binding table, for what this stop adds

| State | Bound | Live or latched | Stored | Read by | Ends |
|---|---|---|---|---|---|
| a choose step's record among the others of its kind | as the step keeps it: after the earlier records if marked, in their place if not, so in the order the text is followed (CR 608.2c) | latched (CR 608.2h) | `ResolvingObject::choices`, in the order kept | "the chosen", the last of its kind; "chosen this way" and each selection, all of them; a marked step's own question | at the next step of its kind that is not marked; with the resolving record (CR 608.2n) |
| a marked step whose choice was never made | as the step finds no chooser, or no player, color, type or word left to choose | latched | a record that says its choice was never made | "the chosen": a choice never made (CR 608.2b) | as above |
| the mark, `other_than_those_chosen` | written on the card | fixed | the step | the step's question; the check | — |
| who an answer is for, on its question (the second PR) | as each question is asked | read then; the answer keeps the same player as `ChoiceAnswer::for_player` | `ChoiceLabel::for_player` | a person at the four-seat GUI and an AI client, each told "for player 2" beside the words; the dev GUI's prompt draws it now; the log | with the question |

Decision 1 was taken as D, so the table gains nothing from it: no mark
on a record for a read, and a record kept inside a "may", an "if" or a
mode outlasts it.

## The names

Each name a code block above proposes was read against
`engineering-practices.md#names` and grepped in `mtgsim/src` and
`devgui/src` at `59d6b4ad`. `ChosenThisWay`, `TheChosen`,
`other_than_those_chosen`, `each_player_chosen_this_way`,
`objects_chosen_this_way`, `KeptChoices`, `KeptChoice`, `last_kept_as`
and `all_kept_as` occur nowhere, and the type's methods keep the words of
the functions they replace (`keep_as`, `answers_kept_as`). Three names
are from the owner's review: `Choose`'s `value` in place of `what`;
`objects_chosen_this_way()` in place of `chosen_this_way()`, three sites,
and with it `one_of_the_chosen_objects()` in place of
`one_of_the_chosen()`, twelve;
and `KeptChoice` in place of `ChoiceMade`, four sites in three files,
where the owner asked for `MadeChoice` and the record can now say its
choice was not made. The nearest name taken is `other_than`, the filter
word and the field the mark replaces. The mark is named for what the step is offered, as
`unpreventable` is named on a damage; `is_another` would match
`is_secret` and say less where it is used. The label's `for_player` is
the name `ChoiceAnswer` already gives the same player, so the two are
one spelling; the resolution's own word for the player it is asking for,
`choosing_for`, stays a local of the step.
`EffectRecipient` then has three arms that start "Chosen": the two reads
and the edict's `ChosenBy`, a player's pick as the effect applies;
decision 4's A leaves two. The names decisions 4 to 7 of the second row
settled (`ChoiceLabel`, `RevealChoices`, `ChoicesRevealed`,
`AnswerSelection`, `AnswerIs`, `NumberAnswered`, `CountOfAnswers`,
`AnsweredObject`, `IsAmong`, `EveryAnswer`, `WinsTheVote`,
`StartingPlayer`, `is_a_vote`, `ChooseWord`, `is_secret`) are all still
free.

## Gates and predictions, for each of the two PRs

The gates are the second row's: `cargo test`; both crates building with
zero warnings; CI's clippy command; the 13 check scripts by exit code;
and `plans/close_out.py`'s measurement, run again after any review fix.

**The A/B, three arms each** (`fuzz_ab --require`): `main`; the branch
with its cards unregistered; the branch. The middle arm of the first PR
asks no new question and moves no answer: item 442 keeps the same
records for every registered card but Fortunate Few, whose questions,
one for each player, and their options are the same; the label changes what a
question carries, never whether it is asked; and the mark, the word and
the selections are written by no registered card. So it is predicted
`IDENTICAL` to `main`. The second PR's middle arm is the same claim for
the vote.

**Menacing Ogre is registered and may not be pooled.** The random agent
answers an open number from 0 to 10 (20 until #336's review), so at
four seats the highest of four is about 8, and the Ogre takes that much
life from one player or more each time it enters. Its stress distortion is measured before it is
pooled, as every card's is, and a v0.5 requirement needs it registered,
not pooled. Council's Judgment is the vote's pooled card, as the second
row said.

## Filed at the close-out, if the decisions stand

**Filed at `secret-choices-and-words`' first build commit** (2026-12-01),
as the owner's brief set: items 429, 434, 437, 438 and 442 rewritten, and
items 444 to 449 for the rest, in the order below. Item 442 and item
429's word close with that PR.

- Item 438 gains Prisoner's Dilemma, waiting for
  `casting-from-other-zones` beside Divine Reckoning.
- Item 442 closed by the first PR; its "not covered" paragraph becomes
  an item of its own slotted to `resolution-recipients-and-amounts`: an
  earlier pick named by its ordinal (Vision Charm; Illusionary Terrain
  reads the same way off its permanent, so it is named on
  `values-kept-past-the-resolution` too),
  and two choices of one kind kept together with no repeat forbidden
  (Cultural Exchange), for which the mark's flag splits into its two
  facts. The same item holds the two refusals this stop hands that row:
  a read at the top of a loop's body, and a walk's question that reads
  an earlier choice of its own kind.
- Item 429 closed by the first PR, less the walk answered by one player
  for each, which the second PR closes. Item 437 is not closed: the
  label lands, with `for_player` in the second PR, and the item is
  re-slotted to `information-model` for a question's words, with the
  owner's two conditions (decision 6). Item 434, `ChooseWithoutTargeting`'
  label, gains who the answer is for.
- `values-kept-past-the-resolution`: the mark on a number, with The
  Toymaker's Trap's "a number that hasn't been chosen". Until then the
  step errs as it resolves.
- `information-model`: the mark beside a secret answer, whose option
  list shows the answer by leaving it out, until a seat's view can leave
  one out of a list without showing it.
- A new item, slotted to `rulings-for-every-card`: the authoring checks
  for choose steps that decision 1 did not build. A single read after a
  branch that chose again, or after two steps with no read between; a
  walk's question that reads its own kind; the mark with nothing chosen
  before it; the mark on or beside a secret answer; a secret answer read
  before its reveal; and the door a card from outside the registry comes
  through. Sized ~100–165 with boards.
- `separate-into-piles`: the second row's decision 9 keeps a chosen pile
  as objects under a second name, `ChosenPile`, the pattern item 442
  retires; its design re-reads that against "The shapes after item 442".
- `EffectRecipient::ChosenThisWay` over objects that are not permanents
  (Rejoin the Fight, Hew the Entwood) waits for a choose step over a
  graveyard or revealed cards, which the second row filed at
  `information-model`.

## The first PR as built, and where to resume

**`secret-choices-and-words` landed as #336** (2026-12-01): the five
renames, item 442, secret choices and their reveal, `ChoiceMetadata`, the
word and the answer filters no vote reads, Menacing Ogre registered and
Prisoner's Dilemma's rule on a fixture. Its stub is in
`choices-architecture.md` §5 and its record, with review round 1's
renames, in `archive/choices-architecture-landed.md`.

**Resume at `votes-in-turn-order`**: the second row's decision 2's rest
(a walk from a named player, `ChoiceWalk`'s starting player, and one
player answering for each, with `ChoiceMetadata::for_player`), decision 5
(`ChoiceWalk::is_a_vote` and `Vote`, one vote each) and
decision 4's vote readers (`AnswerFilter::MostChosen`, a count of answers,
an answered object, "gets more votes"); item 429's walk; and the cards in
decision 3's table: Plea
for Power, Council's Judgment (pooled), Lieutenants of the Guard, Truth or
Consequences, Druid of Purification, and the instant fixture for
`ATOM-701.38a-001`. Four things the build settled that the next PR can
assume:

1. **The kept list is `state/kept_choices.rs`**, and a new read or write is
   a method there, with the sweep in `kept_choices/tests.rs` given the same
   operation in the same commit. A vote's answers are records like any
   walk's.
2. **"The chosen" always reads exactly one answer**, in a filter and on a
   verb as in an amount: after a walk a card writes the "chosen this way"
   word, and the registry refuses "the chosen" there. An `AnswerFilter`
   narrows what "chosen this way" reads, so the most chosen is one more
   arm, read by a group's `answer_filter` and `Condition::EachPlayerChose`;
   an amount it reads is an `AmountExpr` arm of its own, as
   `HighestNumberChosen` is.
3. **A resolution's "if" returns a `Result` and reads `Not` itself**, so a
   condition that reads a choice can err rather than read false. "Gets
   more votes" is a leaf of that match.
4. **No authoring check is built for choose steps** (decision 1): item 447
   holds them, the misspelled word among them, after the engine.

**Sizes.** Estimated 1,220–1,885 for the PR, 1,440–2,220 with #334's
pre-review growth; measured at handover at 2,012 added (code 1,411, tests
601) and 2,575 touched, with 73 lines of cards beside the band; 93 of it
the pre-review's boards and polish. The code count holds the kept list's
unit test (about 230 lines) and the registry test's new boards, which is
most of why code ran past its 560–870 and tests under their 660–1,015.

## The second PR as built, and where to resume

**`votes-in-turn-order` landed as #337** (2026-12-03): a walk from a named
player and one player answering for each, `ChoiceMetadata::choosing_for`,
the vote (`PlayersInTurnOrder::is_a_vote`, `Question::Vote`) and its four
readers; item 429 closed. Council's Judgment pooled; Plea for Power,
Lieutenants of the Guard, Truth or Consequences and Druid of Purification
registered. Its stub is in `choices-architecture.md` §5 and its record,
with the three names changed from the note, in
`archive/choices-architecture-landed.md`.

**Resume at `separate-into-piles`**: decision 9 (A, settled), decision 2's
at random for each player (item 452), and the cards in decision 3's table:
Do or Die, Make an Example and Whims of the Fates. Four things the build
settled that the piles PR can assume:

1. **A new question kind reaches six files besides its own**, each an
   exhaustive match: `decision/ask.rs`, `scenario/setup.rs`,
   `words/display.rs`, `words/why.rs` (two), and the su8 and
   `prompt_subject` tests. `SeparateIntoPiles` and `ChoosePile` each
   carry `ChoiceMetadata` from the start.
2. **One player answering for each is built** (`you_answering_for_each_player()`),
   each answer kept for the player reached, so Make an Example's "for each
   opponent, you choose one of their piles" is that walk over a second
   step. Objects chosen for each player are refused, since
   `ChooseWithoutTargeting` carries no `ChoiceMetadata` (item 434): a pile's
   question must not be one.
3. **A walk starts from the active player or a player the card names**
   (`TurnOrderStart`), and Whims of the Fates' "starting with you" is the
   second.
4. **Item 448's re-read is owed first**: `ChosenPile` as a second name is
   the pattern item 442 retired.

**Sizes.** Estimated code 300–470 and tests 795–1,240; measured at the
pool commit at code 517 and tests 772 added, and at handover at code 535
and tests 854 (the fixtures counted as code), with 267 lines of cards and
32 of the dev GUI beside the band. Code ran past its top by the vote's two
kinds in `cast_vote` and the readers' arms in `resolve.rs` (177 added
there alone); the pre-review's boards and Foes Lose Two are most of the
growth since, less the registry's two refusals taken out.

**The close-out's predictions, committed before any arm ran**
(2026-12-03): `main` `e783c3c9`, **engine** `bffaa202` (the last code
commit before the cards), **shipped** the branch's tip.
- **engine vs `main`**: every gameplay row `IDENTICAL` on both pools at
  both seats. A walk from the active player sorts as before
  (`apnap_index` is `turn_order_index_from` the active player);
  `choosing_for` changes what a question carries, never whether it is
  asked; and no card registered at that commit writes a named start, one
  answerer for each, a vote or a vote's reader. Instructions a decision
  within ±0.3%.
- **shipped vs `main`**: performance moves, since Council's Judgment is
  pooled, and by exactly the pooling measurement, 200 games at seed
  12345 being that sitting: two seats, turns 30.1 → 28.6, spells cast
  22.5 → 21.7, creatures died 7.6 → 6.9; four seats, 70.5 → 70.1,
  53.0 → 52.5 and 22.4 → 21.8. Stress moves at both seats where the five
  are dealt, its turns within two of `main`'s.
- **Every arm**: errors, panics and turn-limit games 0, no audit
  disagreement. With a copy required, each of the five cast in more than
  40% of games at both seats.

**The pre-review's rerun, predicted before its arms ran** (2026-12-03):
**shipped** `6d3763ff` against **reviewed**, the branch's tip, eleven
commits of renames, boards, polish, the registry's two refusals taken
out, Foes Lose Two on the castable list and the most-chosen tally
leaving out a player who chose nothing.
- **reviewed vs shipped**: every gameplay row `IDENTICAL` on both pools
  at both seats, and each audit's agreed dispatches shipped's to the
  one. A registered card passed both refusals, Council's Judgment's vote
  never keeps an empty answer (a voter with nothing to vote for keeps
  none), and neither pool deals a castable fixture. Instructions a
  decision within ±0.3%: `resolve.rs` changed, and the first sitting
  moved 0.69% on inlining alone.
- **The checked fixtures sitting**, CI's 50 games at seed 12345, which
  deals Foes Lose Two: errors and panics 0.

Every row `IDENTICAL` and every audit count shipped's held; errors and
panics 0 on the fixtures pool, with Foes Lose Two cast 37 times when
required. Instructions fell 0.62%, missing ±0.3% a second time on
inlining alone: a change to `resolve.rs` reshuffles what the compiler
inlines by more than the bar allows, so the bar for such a change wants
a reading first (`fuzz-record.md`).

**Review rounds 1 and 2's rerun, predicted before its arms ran**
(2026-12-03): **reviewed** `c4bd4e35` against **round 2**, the branch's
tip: round 1's renames and tests, round 2's one tally of votes
(`state::tally`), a vote excluding previous choices, and the
`PlayersInTurnOrder` rename.
- **round 2 vs reviewed**: every gameplay row `IDENTICAL` on both pools
  at both seats, and each audit's agreed dispatches reviewed's to the
  one. The tally keeps the same answers for the most chosen and is true
  for "gets more votes" exactly where the old count was (the one word
  most chosen is the word with a vote and more than each other's), and
  no registered card or castable fixture votes past earlier choices.
- **Instructions a decision within ±1%**: `resolve.rs` changed again,
  and both of this PR's sittings moved 0.6–0.7% on inlining alone; that
  reading is the bar's ground.
- **The checked fixtures sitting**: errors and panics 0.

Every prediction held: every row `IDENTICAL`, every audit count
reviewed's, instructions +0.13%, and the fixtures sitting clean
(`fuzz-record.md`).

**Review round 3's rerun, predicted before its arms ran** (2026-12-03):
**round 2** `63f95570` against **round 3**, the branch's tip: the vote
words take players in turn order, "gets more votes" reads
`chosen_more_than_any_other`, the tally's error text, and the
`ReplacedEventsPlayer` rename.
- **round 3 vs round 2**: every gameplay row `IDENTICAL` on both pools
  at both seats, and each audit's agreed dispatches round 2's to the one.
  Truth or Consequences' voters are each player from the active player,
  as `each_player()` made them; "gets more votes" is true for the same
  tallies (one word most chosen); the error text is reached by no pooled
  card; a rename moves nothing.
- **Instructions a decision within ±1%**, as round 2's bar: `resolve.rs`
  changed again.
- **The checked fixtures sitting**: errors and panics 0.

Every prediction held: every row `IDENTICAL`, every audit count round
2's, instructions +0.45%, and the fixtures sitting clean
(`fuzz-record.md`).

## The third PR as built, and where to resume

**`separate-into-piles` landed as #338** (2026-12-03): decision 9's two
kinds, `ChoiceKind::PileSeparation` and `ChoiceKind::Pile` (item 448's re-read
kept the shape and named the second for what it keeps), their questions
`SeparateIntoPiles`, asked a pile at a time, and `ChoosePile`; a walk drawn
at random for each player (item 452); and a filter naming a resolution's
player (`controlled_by(that_target(0))`). Make an Example pooled; Do or Die
and Whims of the Fates registered. Its stub is in `choices-architecture.md`
§5 and its record in `archive/choices-architecture-landed.md`.

**Resume at `values-kept-past-the-resolution`** (item 428): a value kept
past the resolution that chose it, a change's parameter from a choice,
and the three kinds no question asks yet (a basic land type, a keyword,
a card name). Three things this build settled that it can assume:

1. **A chosen pile reads as chosen objects do**: `ChosenValue::Pile`
   shares `ChosenValue::Objects`' arms as recipients and in a filter
   (`resolve.rs`), and `objects_to_choose_among` finds a vote's
   candidates and a separation's objects alike. A kept object value that
   outlives its resolution starts from those arms.
2. **A filter may name a resolution's player** (`PlayerRef::NamedBy`),
   rewritten at resolution by `player_named_by`; a lasting effect naming
   a chosen player is the next place that rewrite is owed.
3. **A walk drawn at random draws per player** (`AnsweringHow::AtRandom`),
   and a vote drawn at random errs (CR 701.38a); the registry no longer
   refuses a walk at random for each player.

**Sizes.** Estimated 610–980 by the note's count; measured at the last
build commit at code 332 and tests 287 added, 619 in the band, and at
handover, the pre-review's fixes and boards in it, at code 429 (two
fixtures among it) and tests 353, 782, with 153 lines of cards and 83 of
the dev GUI beside it. Code came in low against its 330–530 before the
fixes: both questions reuse `answer_pick_n`, and the walk drawn
at random is one more arm of `AnsweringHow`.

**The close-out's predictions, committed before any arm ran**
(2026-12-03): `main` `ee3b0d3f`, **engine** `f4f1ad75` (the last code
commit before the cards are registered), **shipped** the branch's tip.
- **engine vs `main`**: every gameplay row `IDENTICAL` on both pools at
  both seats. No card registered at that commit separates, chooses a
  pile, draws a walk's answers at random or names a resolution's player
  in a filter; a vote's candidates are found by the same call, moved into
  `objects_to_choose_among`; and the registry's refusal it drops refused
  no registered card. Instructions a decision within ±1%: `resolve.rs`
  changed again, the bar #337's sittings set.
- **shipped vs `main`**: performance moves, since Make an Example is
  pooled, to the rows read on the shipped tree before the arms, 200 games
  at seed 12345: two seats, turns 30.6, spells cast 22.9, creatures died
  7.7; four seats, 71.6, 53.5 and 22.2. Stress is a new baseline, moving
  where the three cards are dealt, its turns within two of `main`'s at two
  seats and five at four.
- **Every arm**: errors, panics and turn-limit games 0, no audit
  disagreement. With a copy required, each of the three cast in more than
  40% of stress games at both seats (read before the arms: 58%, 52% and
  44% at two seats, 54%, 49% and 48% at four).

Every prediction held: every engine row `IDENTICAL`, instructions
−0.01%, performance on the rows read before the arms to the tenth, stress
turns moving 1.0 and 1.5, errors, panics and turn-limit games 0, and
reachability the reading's to the game (`fuzz-record.md`).

**The pre-review's rerun, predicted before its arms ran** (2026-12-03):
**shipped** `6bda5d07` against **reviewed**, the branch's tip: a chosen
pile kept as `ChosenValue::Objects`, "the other pile"
(`in_a_pile_not_chosen_this_way()`), two fixtures on the castable list,
a pile step erring where it cannot tell which separation, a separation
into fewer than two piles erring, a later pile's question listing the
piles made, two renames, a stronger test and the docs.
- **reviewed vs shipped**: every gameplay row `IDENTICAL` on both pools
  at both seats, and each audit's agreed dispatches shipped's to the one.
  A pile's objects reach the same verbs through the same arm; no
  registered card reads a separation in a filter or separates into fewer
  than two piles; each registered pile step finds the separation it did
  before (Do or Die's one, and Make an Example's and Whims' each made for
  the player reached); the draw among piles takes the game's rng as
  before; and no registered card is a fixture.
- **Instructions a decision within ±1%**: `resolve.rs` changed, the bar
  #337's sittings set.
- **The checked fixtures sitting**, CI's 50 games at seed 12345, which
  now deals Partition Reliquary and Bend the Other Pile: errors and
  panics 0; with each required in every deck, each cast and resolved
  with errors and panics 0.

Every prediction held: every row `IDENTICAL`, every audit count
shipped's, instructions −0.61%, and the fixtures sitting clean with both
fixtures cast when required (`fuzz-record.md`).

**Review round 1's rerun, predicted before its arms ran** (2026-12-03):
**handed over** `5b6ccb64` against **round1**, the branch's tip: the
objects a vote or a separation is among read as existences from the
start, so the separation ask takes and returns them and a vote among
objects keeps the one it was asked; the pile ask's dedup as one filter;
four renames (`objects_to_choose_among`, `AnsweringHow`,
`PileSeparation`, two locals) and docs.
- **round1 vs handed over**: every gameplay row `IDENTICAL` on both
  pools at both seats, and each audit's agreed dispatches handed over's
  to the one. The same ids are offered in the same order, an object's
  existence cannot change between being found and being asked, and the
  dedup keeps the first of equal piles as before.
- **Instructions a decision within ±1%**: `resolve.rs` changed, the bar
  #337's sittings set.

Every prediction held: every row `IDENTICAL`, every audit count handed
over's, instructions −0.00% (`fuzz-record.md`).

**Review round 1's second rerun, predicted before its arms ran**
(2026-12-03), after the owner's "Do it here" on choosing more than one
pile: **round1** `3d98c089` against **piles**, the branch's tip: the pile
step takes `how_many`, asked a pile at a time, the chosen piles kept as
one answer in id order; the fixture Two Piles Fall on the castable list.
- **piles vs round1**: every gameplay row `IDENTICAL` on both pools at
  both seats, and each audit's agreed dispatches round1's to the one.
  Every registered pile step chooses one pile, which asks the same one
  question with the same options and keeps the same objects (a pile's
  objects were in id order already); the draw takes one place from the
  game's rng as before; and no registered card is a fixture.
- **Instructions a decision within ±1%**: `resolve.rs` changed.
- **The checked fixtures sitting**, CI's 50 games at seed 12345, which
  now deals Two Piles Fall: errors and panics 0; with it required in
  every deck, cast and resolved with errors and panics 0.

Every prediction held: every row `IDENTICAL`, every audit count round1's,
instructions +0.01%, and the fixtures sitting clean with Two Piles Fall
cast 26 times and resolved 26 when required (`fuzz-record.md`).

# The fourth stop — `values-kept-past-the-resolution`, the design note

**Opened 2026-12-04** on `choices/values-kept-past-the-resolution` off
`c31605b2` (#338's merge), as `roadmap-v2.md` §3a step 5's last row, the
third of this file's rows, and the last of the choices subsystem
(`choices-architecture.md`). Nothing here is built; every numbered decision
waits on the owner. Counts and lines were read against `c31605b2`; card
counts are Scryfall's, `game:paper -is:funny`, read 2026-12-03 and
2026-12-04.

**Revised after the design stop's fresh read** (the `owner-review` agent,
2026-12-04): decision 1 now names the two routes out of a resolution the
tree already has (CR 609.7a's write-in, CR 603.7c's `Referred`) and folds
a chosen object or player into the second; the redirect is item 106's
`ToFixed` under RD-4's rule; decision 3 weighs what a catalog drawn from
the game's own pool tells a player, and gains Garth One-Eye's printed
list and a narrowing a catalog entry can answer; the record of what an
ability chose is the architecture doc's one map; and "other than Wall",
an empty offer, a choose step as "when you do"'s action, Predict and every
query behind a count are in. The sizes rose with them.

**Revised at design review round 1** (the owner, 2026-12-04): decisions 3,
4 and 5 answered; decision 1 walked through, with decision 2 waiting on
it; the queries checked against the clause census and a broad net's
residue, which corrected four counts and found Walking Sponge, a
planeswalker type and Hall of Gemstone; and decision 6, one options shape
for every value kind, in place of each kind's own narrowing.

**What changes in a game.** A value chosen as a spell or ability resolves
can be held by what that resolution makes: Avacyn, Guardian Angel's
prevention watches sources of the color chosen, Gideon's Sacrifice sends
damage to the permanent chosen, Zombie Boa's "this turn" trigger watches
for a blocker of the color chosen. A change can take its value from a
choice: Terraformer's lands become the basic land type chosen, Mistform
Dreamer the creature type chosen, Quickchange's creature the colors
chosen, Butcher of the Horde gains the keyword chosen. Four questions are
new: a land type, a planeswalker type, a keyword, and a card name. And an
ability can refuse a
value it chose on an earlier resolution ("a number that hasn't been
chosen").

## Where this row sits

Still the RESOLVE step of `engine-map.md#11-the-path-in-one-sketch`, at
its end. Today a choose step keeps its answer on the object resolving
(`ResolvingObject.choices`, `state/game_state.rs:205`), every later step
reads it there through a fill (`filter_as_read_now`,
`engine/resolve.rs:1398`, settled as #330's decision 3: "a kept name is
looked up where the step runs"), and the list goes with the object when it
finishes (CR 608.2n). The registry's walk refuses a read of a kept choice anywhere that
outlasts the resolution (`chosen_name_problems`, `cards/registry.rs:1977`,
whose `READS_BY_PRINTED_NAME` scans each such definition's debug print).

This row lets a kept value leave the resolution inside what the resolution
makes: a layer row (CR 613, 611.2c), a replacement row (CR 614–615), a
restriction row (CR 101.2), a delayed or reflexive trigger (CR 603.7,
603.12). Each is read later by a reader that knows nothing of choices: the
layer walk, the replacement pipeline, `is_prohibited`, the trigger matcher.
Decision 1 keeps it that way. The one precedent is CR 609.7a's chosen
damage source, which a resolution already writes into the replacement
row's pattern before the row is registered (`fill_chosen_damage_source`,
`engine/resolve.rs:3234`, under `PatternFill::ChosenDamageSource`,
`types/effects.rs:1900`): "the shape is the card's and the object is the
resolution's".

## The intake

`python plans/check_state_of_play.py --slotted values-kept-past-the-resolution`
lists three items and no backlog entry:

- **Item 428, "a chosen value cannot outlive the resolution that chose
  it"**: taken, less five families another row holds, each re-slotted at
  the close-out (the census below has their counts):
  - protection from a chosen quality (Akroma's Blessing, Council
    Guardian's vote): item 402, "eight keywords can't be written", which
    holds protection's keyword and quality;
  - hexproof from a chosen color and landwalk of a chosen type: the same
    item, as keywords with a quality (`types/keywords.rs`'s "quadrant ②");
  - a "can't" holding a chosen value (The Black Gate, Conjurer's Ban,
    Academic Probation, Twins of Discord, Walking Desecration): the
    "can't" rows (`cant-cast-play-or-activate`, `combat-restrictions`,
    `combat-requirements`). Decision 1's write-in reaches a restriction
    in this row, so each card needs only its own "can't";
  - "left or right" (Order of Succession, Aminatou): `multiplayer-rules`,
    which owns the seats' order around the table (CR 103.1's clockwise);
  - a card name read over a hand or a library (Cabal Therapy, Brain Pry):
    item 432's, "a chosen value is never read over a hidden zone", at
    `information-model`.
- **Item 444, "an earlier pick named by its place"**, Illusionary
  Terrain's part: re-slotted to `linked-abilities` (decision 4). Its two
  types are chosen as the permanent enters and read by its static ability
  for as long as it stays, which is CR 607.2d's linked pair, not a
  resolution's. The rest of item 444 stays at
  `resolution-recipients-and-amounts`.
- **Item 445, "excluding previous choices of a number errs as it
  resolves"**: taken. The Toymaker's Trap stays unregistered: it chooses
  "secretly" and reads two numbers by their place (its guess against its
  choice), which is item 444's read by place, so its registration moves to
  `resolution-recipients-and-amounts` with that read. The record across
  resolutions is built here with a fixture, and Garth One-Eye's card name
  reads the same record (the card waits for casting a copy of a card,
  `spell-copies`).

Each re-slot is a finding, not a decision: a card blocked on another row
gets a fixture here where this row's half has no printed card to prove it.

## The rules' atoms

`python plans/specdb.py next --rule` for each rule the brief names:

| Atom | What it says | Planned test, or why none |
|---|---|---|
| ATOM-611.2c-001 (partial) | a characteristic-changing effect locks in its set | Standardize: a creature entering after it resolves keeps its own type; Terraformer: a land you gain control of later is not changed |
| ATOM-611.2c-002 (partial) | a rules-changing effect does not lock in | Avacyn, Guardian Angel: a source of the chosen color that enters after the ability resolves is still prevented |
| ATOM-611.2c-003 | a mixed effect's parts lock in separately | stays deferred: its "can't" half was re-filed to `combat-restrictions` |
| ATOM-611.2d-001 | X is determined once, at resolution | not this row's: no X is read here, and the write-in's chosen values are tested above |
| ATOM-608.2h-002 | a source that left its zone is read by its last known information | not this row's: nothing here changes how a resolution reads its source |
| ATOM-205.3e-001 | a creature type question offers no land type | the land type and creature type questions offer disjoint lists |
| ATOM-205.3i-001 | the basic land types are the five | "a basic land type" offers exactly those five, and "a land type" every land type (Vision Charm's wording) |
| ATOM-607.2d-001/002 | a choice and "the chosen" on one object are linked | `linked-abilities`' (decision 4) |
| ATOM-702.16a–f | protection | item 402's |
| ATOM-201.4-001 | a card name is a card's in the Oracle card reference, never a token's alone | the card name question offers the game's catalog, and a token's name is not in it unless a card has it |
| ATOM-201.4a-001 | a card name narrowed by characteristics is read off the named card's Oracle characteristics | "a nonland card name" offers Grizzly Bears and not Forest, read as printed |

**CR 201.4 and 201.4a have no atoms**: session 2 deferred both
(`atomic-tests/sessions/session-2.md`, under 201.4) and wrote none. The two
above were drafted here, approved by the owner at round 4, and added to
the session file in this PR. 201.3 and 201.4g (interchangeable names) are out of scope
there; 201.4b–f (a split card's half, a flip card's, a back face's, a meld
face's, an adventurer's name) are the card model's builds, so the catalog
lists a card's one name until they land. 201.4 is one of 445 rules the
first read deferred and wrote no atom for, and atoms cover 1,271 of the CR's
3,120 rules: `process-pr.md`'s "The spec database after the phases" holds the
measurement and the fixes.

## Counted

### What a kept value is held by, after its resolution

| What outlasts the resolution, and who reads it | Printed cards | Example | Today |
|---|---:|---|---|
| a replacement row's event (damage from sources of the chosen color), read by the pipeline | 2 at a resolution, 2 more as they enter (linked) | Avacyn, Guardian Angel; Prismatic Strands, which waits for flashback | refused in `CreateReplacement` |
| a replacement row's rewrite (mana of the chosen color instead) | 1 | Hall of Gemstone, whose rewrite of mana is `mana-provenance`'s | refused in `CreateReplacement` |
| a redirect to the chosen permanent | 2 | Gideon's Sacrifice; Ascent of the Worthy | no destination fixed at resolution (`RetargetSpec`, `types/replacement.rs:1079`) |
| a delayed trigger's event, read by the matcher | 3 | Zombie Boa ("becomes blocked by a creature of that color this turn"); Azra Oddsmaker ("whenever that creature deals combat damage"); Leori, Sparktouched Hunter (a planeswalker type; it copies an ability, `spell-copies`') | refused in `CreateDelayedTrigger` |
| a reflexive trigger's target, chosen as it is put on the stack | 1 | Strax, Sontaran Nurse ("another target creature that player controls") | refused |
| a "can't" or a requirement naming a chosen value | 8 | The Black Gate (a chosen player); Conjurer's Ban, Academic Probation, Failure // Comply (a name); Skrelv, Sungold Sentinel (a color); Twins of Discord (odd or even); Walking Desecration (a type, "attack if able") | refused in `Restrict`, and each card's "can't" is another row's |
| a cost change made by a resolution | about 53 by a loose query, 1 reading a kept value | Cheering Fanatic | no resolution-made cost change exists (`cost-architecture.md#310-activated-abilities-and-resolution-created-cost-effects--out-with-their-shapes`): a finding, filed at close-out |
| a granted ability, a token's definition, a copy's exceptions, an exile's "until" | 0 each | — | refused |

Queries: `o:/sources? of the (chosen color|color of your choice)/`;
`o:/(gains?|have|has) "[^"]*(the chosen|that color|that type|that name)/`
(one hit, Dementia Sliver, whose granted ability chooses for itself);
`o:/create[^.]*token[^.]*(of the chosen|of the (creature )?type of your choice|of the color of your choice|chosen (creature )?type|chosen color)/`
less "as it enters" (one hit, Fertile Imagination, which counts by the
chosen type and makes ordinary tokens); `o:/copy[^.]*except[^.]*(the chosen|that color|that type|of your choice)/`
(none); and the "can't" family read card by card at intake. Zero is no
reason to leave a place out (the owner, at #239's review): each gets a
fixture.

### A change whose value is chosen

| What the change does | Printed cards | Example | Today |
|---|---:|---|---|
| sets a creature type | 19 by query (1); about 16 read by hand, the rest land types | Mistform Dreamer; Standardize; Imagecrafter | no change reads a choice |
| …of a type "other than Wall" | 4 (2) | Imagecrafter; Standardize | the creature type question offers every type |
| adds a creature type | 1 (3) | Mistform Sliver's granted ability | the same |
| sets a basic land type (CR 305.7) | 20 name one (4), 8 of them as a permanent enters (linked); about 12 at a resolution | Terraformer; Shimmering Mirage | the same, and no land type question |
| adds a basic land type | 1 (3) | Navigator's Compass | the same |
| sets one color, or "the color or colors" | 24 (5), 8 of them "or colors" (6) | Wild Mongrel; Quickchange | the same, and a color question picks one |
| grants a keyword from a printed list | 31: 26 "gains your choice of" (7), 5 "choose X or Y" (8) | Butcher of the Horde; Alchemist's Gift; Linvala | no keyword question |
| removes a keyword from a printed list | 1, found by the residue below | Walking Sponge | the same |
| grants a keyword with a quality | 69: protection 61 (9, and 7 the residue found), hexproof from 3, landwalk 5 | Akroma's Blessing; Giver of Runes | item 402 |

Each "set" reads one answer and each list is printed on the card. No
printed card adds a chosen color at a resolution; the shape holds one
anyway, as the creature and land types need theirs.

**Queries** (Scryfall, `game:paper -is:funny`, 2026-12-04; the "as it
enters" filter is `-o:/as (this|~)[^.]* enters/` or `-o:/enters, (you may
)?choose/`):
1. `o:/becomes? (the creature type of your choice|that type|the chosen (creature )?type|that creature type)/`, less as it enters
2. `o:/creature type other than/`
3. `o:/in addition to its other (colors|types|creature types)/ o:/(chosen|of your choice|that type|that color)/`, less as it enters
4. `o:/basic land type of your choice|choose a basic land type/`
5. `o:/becomes? (the chosen color|that color|the color (or colors )?of your choice|the color(s)? of your choice)/`
6. `o:/colors? or colors of your choice/`
7. `o:/gains? your choice of/`
8. `o:/choose (flying|first strike|hexproof|indestructible|vigilance|lifelink|deathtouch|trample|haste|menace|reach|double strike)[^.]*( or |, )/`
9. `o:/protection from (the chosen color|that color|the color of your choice|the colors? of your choice|each color with|the chosen|the card type of your choice|the creature type of your choice)/`;
   hexproof `o:/hexproof from (the chosen|that color|the color of your choice)/`;
   landwalk `o:/landwalk of (the chosen|your choice|that)/`
10. A card name at a resolution `o:/choose a [a-z ]*card name/ -o:/enters, (you may )?(choose|look)/ -o:/before the game/` (42);
    as it enters `o:/(choose|chooses|name) (a|any) [a-z ]*card name/ o:/enters, (you may )?(choose|look|name)/` (17);
    over a hand or library `o:/choose a [a-z ]*card name/ o:/(hand|library)[^.]*(that name|chosen name)|(that name|chosen name)[^.]*(hand|library)/` less as it enters (23);
    milled or revealed this way `o:/choose (a|any) [a-z ]*card name[^.]*(mills|reveals?)/ o:/(chosen name|that name)/` (8);
    lasting `o:/choose (a|any) [a-z ]*card name/ o:/(chosen name|that name)[^.]*(can't|cost|this turn|until)/` less as it enters (6)

**How far the queries can be trusted** (the owner asked at round 1 how we
know they are exhaustive). They are not, and no regex over printed text
proves it: each finds the wordings someone thought to write. What bounds
the misses is a second instrument read against the first, with every
disagreement read by hand. The second is `choice-kinds-census.py`, which
reads each card's clauses for a choice and when it is made, with
`chosen-value-readers-census.py` sorting what reads the value. Then a broad
net over the same corpus ("of your choice", "your choice of", "the
chosen", "that color", "that name", "choose a … type", "guess": 998 cards),
less both instruments, leaves 538, of which 89 name a value, and each of
those was read. The corpus is every Commander-legal paper card, 32,115,
fetched 2026-10-05; `plans/references/value-queries-residue.py` reruns all
three. What it found:

- **Changes** (queries 1–9): the census holds 10 cards the queries miss.
  Eight choose inside a filter ("creatures of the creature type of your
  choice get +2/+2"), which the landed fill reads. Hall of Gemstone holds
  the chosen color in a replacement's *rewrite* until end of turn ("lands
  tapped for mana produce mana of the chosen color instead"), a row the
  table below now has and decision 1's walk reaches through `rewrite`.
  Radiant Lotus is a mana ability's, the mana model's. The other way, the
  queries find 23 color changes the census misses: its regex reads "a
  color of your choice", never "the color of your choice".
- **The net's residue**: Walking Sponge, "loses your choice of flying,
  first strike, or trample" (query 7 reads "gains" only), an arm for
  decision 2; seven protection cards query 9's wording skipped ("from
  artifacts or from the color of your choice", "of its controller's
  choice"), item 402's; a fourth kind, a planeswalker type (CR 205.3j),
  where Leori, Sparktouched Hunter's "until end of turn, whenever you
  activate an ability of a planeswalker of that type" is a delayed trigger
  holding the value; and two narrowings decision 6 counts, March from Velis
  Vel's "a nonbasic land type" and Alhammarret's "the name of a nonland card
  revealed this way".
- **Card names** (query 10): the census holds 46 at a resolution, the query
  42. The query missed six: four where another player "chooses a card
  name" (Conundrum Sphinx, Petra Sphinx, Sphinx Ambassador, Vexing
  Arcanix), Dispossess's "an artifact card name", and Petrified Hamlet,
  whose "when this land enters, choose" the as-it-enters filter dropped,
  though a trigger's choice is made at its resolution. It over-counted two
  (Null Chamber, as it enters; Psychic Paper, as it becomes attached). The
  count is 46. The same filter dropped no card from queries 1 and 3.

The bound that is left: a card that names a value in none of the net's
words is outside all three. The census's families were each read against
their hits at its design (2026-11-02), every family under 40 in full.

### The new kinds

| Kind | Printed cards (at a resolution / as it enters / read elsewhere) | Example | Holds it today |
|---|---|---|---|
| a basic land type (CR 205.3i) | about 12 / 8 / Vision Charm's read by place (query 4) | Terraformer | nothing: `LandType` exists (`types/card_types.rs:421`), no question asks one |
| any land type, or a nonbasic one | 4 (Vision Charm, March from Velis Vel, and two granting landwalk, item 402) / 2 (`o:/choose a land type/`, read by hand) | Vision Charm; Illusionary Presence | the same |
| a planeswalker type (CR 205.3j) | 1 / 1, both found by the residue | Leori, Sparktouched Hunter; Deification | `PlaneswalkerType` exists (`types/card_types.rs:779`), no question asks one |
| a keyword | 32, every one over a printed list (queries 7, 8, and Walking Sponge) | Butcher of the Horde | `FlagKeyword` exists, no question asks one |
| a card name (CR 201.4) | 46 / 17 / 23 over a hand or library (query 10, corrected above) | Predict; Meddling Mage; Cabal Therapy | nothing |
| a card name from a printed list | 1 | Garth One-Eye | nothing |

**One printed card name card registers in this row: Predict.** Of the 46 at
a resolution, 23 read a hand or a library (item 432) and about 6 are a
"can't" or a cost change (Conjurer's Ban, Cheering Fanatic). Of the 8 that
ask whether a card milled or revealed "this way" has the name, Predict
mills, and reads that with a count of the cards its resolution moved
(below); the others reveal a hand or a library's top. A fixture proves
the printed list, Garth One-Eye's shape, since Garth waits for casting a
copy of a card.

**Across resolutions** (item 445): The Toymaker's Trap's number and Garth
One-Eye's card name, both read off the ability's earlier resolutions, as
`history.modes_chosen` already is for a modal "that hasn't been chosen"
(`engine/triggers/history.rs:239`). `choices-architecture.md` designed one
map for both ("the modes, or the value"); the tree built it for modes
alone, and this row widens it.

**`tdc`'s decks**: the family regexes over `tdc-names.txt` find no deck card
this row unblocks. Each hit (Reflections of Littjara, Temple of the Dragon
Queen, Parapet Thrasher, Teval's Judgment, Transforming Flourish, Expel,
Territorial Hellkite) is linked, modal, a spell copy, or landed already
(`gap-census.md`).

### The rulings read

- **Gideon's Sacrifice**: if the chosen permanent has left the battlefield
  or is no longer a creature or planeswalker, the damage is dealt as it
  would have been; with several Sacrifices resolved, the damage goes to one
  chosen permanent of the player's choice, which is CR 616.1's order. So
  the destination is one existence (CR 400.7), checked at each event.
- **Garth One-Eye, The Toymaker's Trap**: the record belongs to the object
  and survives a change of control; the same card returning, or a second
  copy, has chosen nothing.
- **Quickchange**: any one or more colors, never colorless.
- **Gideon Blackblade**: the keyword is chosen as the ability resolves,
  not as it is activated.
- **Terraformer**: CR 305.7, so each land loses its other land types and
  the abilities from its rules text, and taps for the chosen type's mana.
- **Conjurer's Ban**: reaches cards only; a copy of a spell is not a card.

## Decisions

### Decision 1 — where a kept value lives once its resolution ends

**Retrofit cost: none.** No registered card holds a kept value past its
resolution: the registry refuses one.

**The problem.** What a resolution makes is read after the kept list is
gone (CR 608.2n), and by readers that know nothing of choices. CR 608.2h
fixes the value once ("determined only once, when the effect is applied"),
and CR 611.2c fixes the *set* only for a characteristic change: Avacyn's
prevention watches the chosen color at every event, so a source entering
later is prevented; Standardize's change covers the creatures there as it
resolved. So the value is fixed as the thing is made, and the set is
whatever the thing already does with a filter.

**Walked through** (the owner asked at round 1 why there are two routes out
of a resolution, and whether more are coming).

*In a game.* Avacyn, Guardian Angel's ability resolves: "prevent all damage
that would be dealt this turn by sources of the color of your choice." The
player picks green. The ability leaves the stack and its kept list goes
with it (CR 608.2n), but the prevention lasts the turn. When a green
creature deals damage in combat, the pipeline asks the row whether the
event matches, and the row must know "green" by itself. Everything lasting
a resolution makes is in that position: read after its maker has forgotten
its choices, by a reader that never saw them. So the answer goes *into*
the thing made, as it is made, and what goes in depends on what was
chosen:

- *A value*: a color, a type, a keyword, a name, a number. CR 608.2h fixes
  it once, so from then on "the chosen color" means green, and the row can
  say green where a printed card would. Nothing about green changes later.
- *An object or a player*: "that creature", "the chosen permanent". An
  object can leave and come back as a new object (CR 400.7) or change its
  characteristics, and the row must still mean that one existence (CR
  603.7c; Gideon's Sacrifice's ruling: once it has gone, the damage goes
  where it would have). No printed description says that, since no card
  prints an object, so the row holds the identity, an `ObjectRef` (the id
  and the zone change it is on, `types/ids.rs:460`), and each reader asks
  whether that existence is still there.

**It is one route, at one moment, into two kinds of slot.** The tree's two
mechanisms both write as the thing is made:
`PatternFill::ChosenDamageSource` (`types/effects.rs:1900`) writes an
`ObjectRef` into `SourcePattern.object` (`types/replacement.rs:655`), and
`Effect::Remember` writes `ObjectRef`s into a delayed trigger's `Referred`
(`types/triggers.rs`), read by the matcher as `TriggerSubject::Referenced`
and by its resolution as `EffectRecipient::Referenced`; its `x_value` (CR
107.3n) is a value written the same way. They differ in who asks (CR
609.7a's effect asks its own question, "the source is chosen when the
effect is created"; a `Remember` records what an earlier instruction acted
on) and in which slot they fill, not in when or how.

**More, down the line?** New identity slots, yes: each new kind of thing
made that names an object needs one, as item 106 adds
`RetargetSpec::ToFixed` for a redirect. No new route, since a resolution
has no later moment to write. A chosen value has two other homes, and
neither is a resolution's: on a *permanent*, read by its own abilities for
as long as it stays (Voice of All's color, CR 607.2d; `linked-abilities`,
decision 4), and on an *ability's record* across its resolutions (Garth
One-Eye's names, item 445). Three homes, each the CR's: in what the
resolution made (CR 608.2h), on the object (CR 607), and in the ability's
history (Garth's rulings).

**Walked through again, round 2.** The owner leans A, and asked three
things: why not borrow from delayed triggers, what round 1's
`object_filters_mut` is, and what A gives up against B and C.

*A is what a delayed trigger already does.* A delayed trigger copies in,
as it is created, everything it will read later: its controller, its
owner ("read as it was created, since the store may lose the source"),
its X (`x_value`, CR 107.3n) and the objects it refers to (`Referred`,
CR 603.7c), all on `DelayedTrigger` (`types/triggers.rs`). A copies
Avacyn's green in the same way and at the same moment. The two differ
only in *where* the copy goes:

- A delayed trigger keeps X in a field of its own beside the trigger.
  That works because only the trigger's own resolution reads X, and a
  resolution knows how to read one.
- Avacyn's green is read by the replacement pipeline, at every damage
  event for the rest of the turn, and the pipeline is not a resolution.
  The filter table refuses "the chosen color" outside a resolution
  (`FilterRefusal::ChoiceNotRead`, `engine/object_filter.rs:363`).
  Kept beside the row like X, green would need the pipeline, the
  trigger matcher, `is_prohibited` and the layer walk each to learn to
  read it at every event they ask about. That is option C.

So A borrows the delayed trigger's moment (copy at creation) and puts the
copy where a printed card's green would sit, inside the filter, so that
no reader changes. For a chosen object a delayed trigger names ("that
creature"), A borrows the delayed trigger's own slot, `Referred`, whole.

*What A gives up against C.* C keeps "the chosen color" as a question
asked again at each event. CR 608.2h fixes the answer once, so that
question returns green every time, and no rule can tell the two apart.
The places one might, each checked:

- A copy of what was made: a copy of a triggered ability copies it as it
  is (CR 707.10), and the green it holds is what the rules say it holds.
- A text-changing effect (CR 612): it changes an object's text, and a
  resolved effect is not an object.
- A later effect asking which color was chosen: only an object's linked
  abilities ask that (CR 607), and that is the `linked-abilities` row
  (decision 4).
- What a person sees: the row's text still reads "the color of your
  choice", the decision log records "green", and a client can show the
  row's filter, which now says green.

What C would have saved is A's walk, the upkeep below. *Against B*: A and
B differ only for an object a delayed trigger names. B writes it as a
one-object filter, and A puts it in `Referred`. Both follow the same
existence by `ObjectRef`, so nothing is lost either way. A keeps one
route for "that creature" into a trigger, where B would have two.

The options:

- **A. A chosen value is written in; a chosen object or player goes where
  the tree already sends one.** A color, a type, a keyword, a name or a
  number is written into the definition by one walk over what it holds,
  and the arm that makes it calls the same fill a step's filter calls,
  before it registers anything:

  ```rust
  // types/definition_walk.rs (new): one walk, a visitor per question asked of it
  pub(crate) trait DefinitionVisitorMut {
      fn visit_filter(&mut self, filter: &mut ObjectFilter);
      fn visit_amount(&mut self, amount: &mut AmountExpr);
      fn visit_primitive(&mut self, primitive: &mut EffectPrimitive);
  }
  // types/replacement.rs, types/triggers.rs, types/restriction.rs, …, one per type
  impl ReplacementDef {
      pub(crate) fn walk_mut(&mut self, visitor: &mut impl DefinitionVisitorMut) {
          // No `..`: a field added later does not compile until it is named here.
          let ReplacementDef { pattern, affected, by, rewrite, then,
              class: _, uses: _, is_regeneration: _, exempt_from_614_5: _, optional: _ } = self;
          pattern.walk_mut(visitor);
          affected.walk_mut(visitor);
          // … by, rewrite, then
      }
  }
  // engine/resolve.rs, at every arm that makes something that outlasts the resolution
  let Some(def) = self.definition_as_read_now(def, ctx)? else { return Ok(()) };
  // inside it, the first visitor: each leaf as this resolution reads it now
  def.walk_mut(&mut KeptChoiceFill { resolution: self, ctx, unanswered: false });
  ```

  *What `object_filters_mut` is* (round 2, by Avacyn). The card writes
  its row with a blank where a printed card would put a color:

  ```rust
  // as the card writes it, and as the resolution holds it
  ReplacementDef { pattern: EventPattern::DealDamage {
      source: Some(SourcePattern { object: None, filter: Some(ObjectFilter::TheChosen(ChoiceKind::Color)) }), .. }, .. }
  // as A registers it, the blank filled with the answer
  ReplacementDef { pattern: EventPattern::DealDamage {
      source: Some(SourcePattern { object: None, filter: Some(ObjectFilter::ByColor(Color::Green)) }), .. }, .. }
  ```

  Before registering, the resolution must find every blank in the row
  and fill it. In Avacyn's row the blank is three structs deep. In
  another card's row it could be in a different field: the affected
  object's filter, the zone-change pattern's object, or the rewrite.
  Rust has no built-in "visit every `ObjectFilter` inside this value", so
  each type gets a short function, written by hand, that names its own
  fields and asks each nested type for its blanks. Round 1 called that
  function `object_filters_mut`, and it is `walk_mut` above. The fill then runs `filter_as_read_now`
  (`engine/resolve.rs:1398`, which already does this for a step's own
  filter) on each blank. Filters are one kind of blank. A chosen number
  (an amount) and decision 2's change, inside an effect that resolves
  later, are the other two.

  *The engine has two of these walks already, read-only.*
  `engine/choice_dependencies.rs` walks the same tree to ask "which
  choices does this step read" (`filter_reads`, `amount_reads`,
  `recipient_reads`, `primitive_reads`, …, about 340 lines).
  `engine/triggers/binding_reads.rs` walks it to ask "what does this
  trigger read as it binds" (the same function names, about 320 lines).
  Two smaller walks ask the same of a filter alone:
  `engine/payment_order.rs:214` and `engine/layers/board.rs:753`, each
  also named `filter_reads`. The registry finds a kept-choice read by
  printing the definition with `{:?}` and searching the text (`reads_none`,
  `cards/registry.rs:2055`). A would add a third full walk, the first that
  writes. **So A's walk is built once, as a visitor, for every question
  asked of the tree**: one function per type lists its children, and each
  question is a visitor that says what to do at a leaf (a filter, an
  amount, a change). The fill is the first visitor, and the registry's
  check becomes the second, a dry run of the fill, which replaces the
  `{:?}` scan. Moving the four read-only walks onto it is a migration of
  its own; each has a wrinkle of its own
  (`choice_dependencies::atom_reads` marks a player verb's recipient as
  needing exactly one answer, and `board.rs` carries which "you" a filter
  is read against), so whether each moves whole is counted when it moves.
  That migration is a cleanup PR after this row (the owner, round 3).

  A chosen object or player a delayed or reflexive trigger names (Azra
  Oddsmaker's "that creature", Strax's "that player") is CR 603.7c's
  reference, so `Effect::Remember` around a choose step remembers what it
  chose, and the trigger reads it through `Referred` as it reads a
  remembered object today. A replacement row's chosen destination
  (Gideon's Sacrifice) is item 106's `RetargetSpec::ToFixed`, filled from
  the choice as item 90 fills it from a target. CR 609.7a's fill stays its
  own: its choice belongs to the effect being created and is asked by its
  own question, not by a choose step before it, and its doc's "only"
  becomes "the only one the effect asks for itself".

  The walk reaches every place a resolution makes something lasting:
  `CreateReplacement`'s row, `CreateDelayedTrigger`'s event and
  intervening "if", `Restrict`'s row, `GrantAbility`'s ability,
  `CreateTokens`'s token, `Copy`'s exceptions and `ExileUntil`'s "until".
  A delayed trigger's or a granted ability's *own effect* resolves later,
  with steps of its own; its reads of a kind one of its own steps keeps
  before them are its own (`Effect::Triggered` starts a fresh kept list
  in the registry's walk today), and the walk fills only the others,
  rewriting decision 2's change into its printed twin where the read is
  the creator's. That walk goes through the effect tree: 58 primitive
  arms, 19 recipient arms and the amounts, conditions and filters under
  them, which nothing walks mutably today (the registry scans a debug
  print). A filled definition holds no read of a kept choice, so the
  layer walk, the pipeline, the matcher and `is_prohibited` read plain
  values, and the registry's check becomes a dry run of the same walk:
  "the fill reaches it" replaces `reads_none`'s scan. A definition still
  holding such a read after its fill is an error at the arm.
  *Performance*: one walk per thing made, nothing per read. *Upkeep*:
  every new field of a definition, and every new primitive arm, answers
  in an exhaustive walk.
- **B. Everything written in, objects and players too**: a chosen creature
  becomes a one-object filter in the trigger's subject. *Upkeep*: two
  routes for "that creature" into a delayed trigger, `Referred` for what
  an instruction acted on and a filter for what a step chose, which the
  matcher and the resolution read differently.
- **C. Everything carried**: `Referred` grows into the creator's whole kept
  list, and each row, delayed trigger and granted ability holds an
  `Arc<KeptChoices>` its reader fills its filters off at every read.
  *Performance*: a fill at every event a row is asked about, in the
  pipeline's and the matcher's loops. *Upkeep*: four readers learn about
  choices (#330's decision 3's rejected B), and the layer walk's memo must
  key on the list.
- **D (round 3). Split by who reads it: what resolves later carries its
  creator's choices, and what is only applied has them written in.** See
  "Round 3" below.

**The owner, round 2: leans A**, pending the walk-through above (what A
gives up, and why not the delayed trigger's way). Round 2 reshapes A's
walk as a visitor the engine's read-only walks can share.

**Round 3: is the walk the best way, and is the delayed trigger asking for
an abstraction?** The owner found A's walk "a little hacky/inefficient",
and could not shake that the delayed trigger, beside a "delayed replacement
effect", is asking for an abstraction. Both point at the same thing.

*The abstraction is real, and the CR draws its line by reader, not by
kind.* Everything a resolution makes has two kinds of part:

- *Parts read by a resolution.* A delayed or reflexive trigger's effect
  (CR 603.7, 603.12), a replacement row's rider (`ReplacementDef.then`,
  an `Effect` run after the event, CR 615.5), and a granted, token's or
  copy's ability's effect. Each resolves later with a resolution context
  of its own, and a resolution can read kept choices.
- *Parts read by something that never resolves.* A replacement row's
  event, rewrite and affected set, read by the pipeline (CR 614.1). A
  trigger's event and intervening "if", read by the matcher (CR 603.2,
  603.4). A restriction, read by `is_prohibited` (CR 101.2). A token's or
  a copy's characteristics, and an exile's "until". None of these readers
  has a kept list, or should.

So the line is not "trigger vs. replacement". A delayed trigger has parts
of both kinds: its event is matched, and its effect resolves. A replacement
row has both too: its pattern is matched, and its rider resolves. The
delayed trigger already shows the first route, since its X (`x_value`,
CR 107.3n) is carried from creation to its resolution
(`engine/triggers/delayed.rs:465`, `placement.rs:247`). The engine's
storage half is already shared: `DurationRegistry` holds continuous
effects, replacement rows and restrictions under one expiry (CR 514.2),
and its module doc names delayed triggers as the next customer. That
merge is not this row's work; its `DelayedDuration` ends by firing, which
the other three rows don't.

*What D builds.*

- **Carried**, for every part a resolution reads. The arm that makes the
  thing wraps each effect it holds that will resolve later in one new
  `Effect` arm holding the creator's kept choices. Resolving that arm
  seeds the kept list before the inner effect runs:

  ```rust
  // types/effects.rs, beside Effect::Triggered
  Effect::InheritingChoices { kept: Arc<KeptChoices>, effect: Box<Effect> }
  // engine/resolve.rs, CreateDelayedTrigger's arm (and a rider's, a granted ability's)
  template.def.effect = Effect::InheritingChoices { kept: Arc::clone(&creators_kept), effect: Box::new(template.def.effect) };
  ```

  The wrap goes at a field the arm already knows (a trigger's `effect`, a
  row's `then`, an ability's effect), so it needs no walk. "The chosen
  color" in the inner effect reads the latest answer of its kind. An
  answer the inner effect's own steps choose comes after the seeded ones
  and wins, which is the scoping rule A's walk had to code by hand. A
  `ChosenChange` (decision 2) inside it reads the seeded list where it
  resolves, so no rewrite into a printed twin is needed. Any leaf kind
  works, a mana color included, with no new walk arm.
- **Written in**, for every part only a non-resolution reader reads: A's
  fill, unchanged in what it does. Its walk now stops at every `Effect`:
  it covers the patterns, filters, amounts and conditions of about ten
  types, and none of `EffectPrimitive`'s 58 arms or `EffectRecipient`'s 19.
- **Objects and players** as in A: `Referred` for a delayed trigger's
  "that creature", and a written-in `OneOf` or item 106's `ToFixed` for a
  row's.

*Against A*, D drops A's largest piece, the walk into a later
resolution's own effect (200–320 code, 100–160 tests), which served no
printed card. It adds one `Effect` arm, read by the interpreter and by
the four read-only walks. *Performance*: one `Arc` clone per thing made,
and one seed per later resolution. Nothing per event. *Upkeep*: a new
holder of a later-resolving effect wraps it at its arm. A new definition
field read outside a resolution answers in the smaller walk.

*Retrofit cost of choosing between A and D later*: none for cards, since
the registry refuses every card either serves today. After the build, a
switch would rewrite the second PR's arms.

**Recommendation, round 3: D.** It is A where A is right, the plain
values every non-resolution reader is handed. It is the delayed
trigger's own route where that is right: the effect a resolution reads,
which carries its creator's context as X already is carried.

**The owner's answer, round 4: D.**

*The walk itself (the owner's first question), for what D still walks.*

| Way | Shape | Upkeep | Cost |
|---|---|---|---|
| **Hand-written, a visitor** (round 2's) | `walk_mut` per type, an exhaustive destructure | a new field won't compile until it is named | about ten types under D, against 25 or more under A |
| A derive macro | `#[derive(DefinitionWalk)]` on each type; a proc-macro crate generates the walks | none per field | the workspace's first proc-macro crate and its first dependencies past `rand` (`syn`, `quote`, `proc-macro2`); generated code no review reads |
| Typed templates | `ReplacementDef<Blank>` as the card writes it, and `ReplacementDef<Filled>` as registered; only a filled one can register | the compiler proves no blank survives | a type parameter on every definition type, and a map per type, which is the walk again |
| No walk (C) | each reader fills at every read | none | four readers learn choices, and a fill per event |

The walk runs once per thing made, and borrows (does no work) when the
definition holds no blank, as `filter_as_read_now` does today. Its cost
is lines of code, not time. **Hand-written** for this row: under D it is
small. The derive macro is weighed at the cleanup PR that moves the four
read-only walks onto the visitor (the owner, round 3: "Let's do the walk
after"). There, one generated walk would serve five readers, and the
dependency would buy the most.

### Decision 2 — how a change names a chosen value

**Retrofit cost: none.** No change reads a choice today.

**The problem.** A change's parameter is a printed value in every type that
holds one: `ColorChange` (`types/effects.rs:2429`), `TypeChange`'s subtype
lists, `GrantFlagKeyword(FlagKeyword, Duration)`. `ColorChange` is read by a
CDA too (`engine/layers/cda.rs`), where no choice can exist.

- **A. A chosen arm on each change type**: `ColorChange::SetToTheChosen`,
  `TypeChange`'s subtype lists of `PrintedOrChosen<Subtype>`,
  `GrantFlagKeyword(PrintedOrChosen<FlagKeyword>, …)`, filled at the arm.
  *Upkeep*: every reader of those types, the CDA's included, meets an arm
  it cannot apply ("an arm the pipeline cannot apply is worse than a
  missing one").
- **B. One primitive for a change made with a chosen value**, whose arm
  reads the answer and makes the printed change through the same
  `add_resolution_effect` the printed arms call; the layer types never
  see a choice. Each arm is one change, with its printed count:

  ```rust
  EffectPrimitive::ChosenChange(ChosenChange, Duration)

  pub enum ChosenChange {
      /// "becomes the color (or colors) of your choice" (CR 105.3): about 24, Quickchange
      SetColors,
      /// "is the chosen color in addition to its other colors": none printed
      AddColor,
      /// "becomes the creature type of your choice" (CR 205.1a): about 16, Mistform Dreamer
      SetCreatureType,
      /// "… in addition to its other types": 1, Mistform Sliver's granted ability
      AddCreatureType,
      /// "becomes the basic land type of your choice" (CR 205.1a, 305.7): about 12, Terraformer
      SetLandType,
      /// "… in addition to its other types": 1, Navigator's Compass
      AddLandType,
      /// "gains your choice of flying, vigilance, …": 31, Butcher of the Horde
      GrantKeyword,
      /// "loses your choice of flying, first strike, or trample": 1, Walking Sponge
      RemoveKeyword,
      /// "… loses the chosen creature type": none printed
      RemoveCreatureType,
      /// "… loses the chosen land type": none printed
      RemoveLandType,
  }

  // a card, one authoring word per arm
  choose_creature_type(you()).then(becomes_the_chosen_creature_type(this()).until_end_of_turn())
  choose_basic_land_type(you()).then(is_also_the_chosen_land_type(target(0)).until_end_of_turn())
  ```

  The words are `becomes_the_chosen_colors`, `is_also_the_chosen_color`,
  `becomes_the_chosen_creature_type`, `is_also_the_chosen_creature_type`,
  `loses_the_chosen_creature_type`, `becomes_the_chosen_land_type`,
  `is_also_the_chosen_land_type`, `loses_the_chosen_land_type`,
  `gains_the_chosen_keyword` and `loses_the_chosen_keyword`. **The arms are
  every printed change that takes a value a question asks**, each with its
  chosen twin, whether or not a card prints it: `AddColor` and the two
  type removals have none, and are kept, since CR 105.3's "in addition to
  its other colors" is a change any card can print (the owner, at #239's
  review). Two have no twin because no printed change makes them:
  removing one color (`ColorChange` removes them all) and setting a
  keyword. A keyword with a quality (protection from the chosen color)
  joins as an arm with item 402's keyword. *Upkeep*: one primitive arm,
  and a new printed change that takes such a value brings its twin here.

**Recommendation: B.** It is decision 1's rule again: the choice is read
where it was made, and what is made holds a plain value.

**The owner's answer, round 2: B.**

**Whether it waits on decision 1** (the owner, round 1: "probably B", and
asked). B stands under each of decision 1's options. The change is made in
the resolution that chose its value, so `ChosenChange`'s arm reads the kept
list while it still exists, and CR 608.2h fixes the value there; the layer
types never hold a choice under any option. Decision 1 decides one case
only: a `ChosenChange` inside something that resolves later (a granted
ability's or a delayed trigger's own effect reading its creator's choice;
no printed card does). Under A or B the walk rewrites it into its printed
twin as the thing is made; under C it reads the carried list when it
resolves. One arm of the walk either way, so B can be settled with
decision 1 or before it.

### Decision 3 — where a card name's options come from

**Retrofit cost: none.** `choices-architecture.md`'s decision 7 settled
that the options are "the card registry's names that pass the card's
filter", read as printed (CR 201.4a), never the names in this game, which
would show a player what the hidden zones hold. It did not say which
registry, and `GameState` holds none: a game is built from the
`CardRegistry` passed to `Scenario::build` (`scenario/build.rs:47`), and
tests build games with `GameState::new` and no registry at all.

**The problem.** CR 201.4 offers "the name of a card in the Oracle card
reference": every card in the game, and every other. The engine knows the
cards it can make. Whatever the list is, it tells a player something: a
list drawn from the game's own cards says what the hidden zones may hold,
and an AI that names uniformly from it names cards likely to be there.

- **A. The registry the game was built from.** *Upkeep*: every place a
  game is built from a registry passes it on (`fuzz_games`, the dev GUI's
  session, editor, bridge and replay, the decision log). But in practice
  that registry is the game's pool: `fuzz_games` builds from
  `performance_pool()` or `fixture_pool()`, and a table built for the
  Tarkir decks would build from their union, which is decision 7's
  rejected "names in this game" by another road.
- **B. Every printed card the engine registers, whatever the game's
  pool**: the default registry's names, its cards in development among
  them (each is an Oracle name), sorted as `card_names()` sorts, and no
  fixture. A game built with a card outside it (a fixture, later a custom
  card) adds that card's name. Built once per process and held on
  `GameState` as an `Arc` (`GameState::new` takes it too, so a test asks
  the same list a game does). *Performance*: a clone bumps one count; the
  option list is built when asked. *Upkeep*: none past the builders that
  add a card. It tells a player only which cards the engine can play,
  and converges on C as the engine's card count grows.
- **C. A compiled list of every Oracle name**, about 30,000, with each
  one's printed types for CR 201.4a. *Performance*: a few hundred
  kilobytes in the binary. *Upkeep*: regenerated each set, and a custom
  card is still added by hand. CR 201.4 to the letter.

**Recommendation: B**, with C open for when the engine's list is no longer
a useful stand-in.

**The owner's answer, round 1: B, with a path to C as the registry
grows.** The path is the catalog's one builder: C replaces what it reads,
and nothing that asks the question changes.

Under any option (the options' shape is decision 6's; this is its A):

- **A printed list is its own case**: Garth One-Eye chooses "from among
  Disenchant, Braingeyser, Terror, Shivan Dragon, Regrowth, and Black
  Lotus", which `choices-architecture.md`'s decision 7 foresaw as "a pick
  over the list the card names". Those names need not be in any catalog.
- **"A nonland card name" is a narrowing by printed characteristics**
  (CR 201.4a): 24 of decision 7's 46 narrow by type words ("nonland" 17,
  "creature", "artifact", "other than a basic land"). It is an
  `ObjectFilter` whose type, subtype, supertype and color leaves, with
  `And`, `Or` and `Not`, are matched against each card's definition as
  printed by a matcher of its own (`// ALLOW(printed, as printed):`); nothing matches a
  filter against a card outside the game today. Any other leaf (a
  controller, counters, "tapped") means nothing on a card name and is an
  error as the question is asked.

  ```rust
  Choice::CardName(CardNameOptions)

  pub enum CardNameOptions {
      /// "a card name", "a nonland card name" (CR 201.4, 201.4a)
      Catalog(Option<ObjectFilter>),
      /// "from among Disenchant, Braingeyser, …"
      Printed(Vec<CardName>),
  }
  ```

- **The value is a `CardName`**, an `Arc<str>` (a name is open text, only
  compared, and cheap to clone into a kept list and a filter), kept as
  `ChosenValue::CardName`. "With the chosen name" is a filter leaf,
  `ObjectFilter::WithName(CardName)`, compared with the object's name as
  its characteristics give it (a `String`, `CardData.name`'s type, which
  stays); CR 201.2a: an object with no name has no name in common with
  any.
- **Who answers it at v1**: a person at the four-seat GUI, from a list
  with a search (the land type and keyword questions are short lists),
  and an AI client over the CLI, handed the options as structured data
  as every question is, and choosing among them. The list is public: it
  says nothing about any game.

### Decision 4 — the line between this row and `linked-abilities`

**The problem.** Both rows keep a chosen value past a resolution. A value
chosen as a permanent enters, or by one of its abilities, and read by
another of its abilities for as long as the permanent stays (CR 607.2d) is
kept on the *permanent*: 17 of the card name cards (Meddling Mage), 8
basic land type cards and Illusionary Terrain are such pairs, and so is
Medomai's Prophecy, whose chapter II chooses a name that chapter III reads.

- **A. This row is a value one resolution chose, written into what that
  resolution made; a value kept on a permanent and read by its other
  abilities is `linked-abilities`'**. Illusionary Terrain's part of item
  444 moves there.
- **B. This row also builds the permanent's store**, for the 202 values
  `choices-architecture.md`'s decision 7 counted as chosen as a permanent
  enters.

**Recommendation: A.** `linked-abilities` is designed beside the card and
object model, which decides what an object holds; a store built here would
be that design made early. What this row hands it: the fill reads a kept
list, so a permanent's store can be read by the same fill.

**The owner's answer, round 1: A.**

### Decision 5 — the split

**The pieces, counted below**, come to 1,645–2,740 in the band with the dev
GUI and the cards beside it. That includes decision 6's B, round 2's
visitor and round 3's D, which drops the walk into a later resolution's
effect (1,605–2,640 before them). Two of this row family's last five PRs ran at 1.35× and 1.44× their
tops (#330, #334) and three at 0.80–0.97× (#336–#338).

- **A. One PR**, 1,645–2,740: past the band's top at its own top, and at
  3,945 at 1.44×.
- **B. Two, at the line between a change and the write-in**, each with
  its cards:
  1. **`changes-made-with-a-chosen-value`**: decision 2's primitive,
     decision 6's options shape, the four new kinds with the catalog and
     the name leaf, "the color or colors", and Predict's "milled this way"
     (below), with their cards. 945–1,530.
  2. **`choices-written-into-lasting-effects`**: decision 1's walk into
     each definition, the choices a later resolution inherits (round 3), a
     choose step remembered for a delayed trigger, the fixed redirect, the
     registry's dry run, one record of what an ability chose and its
     exclusion, and a choose step as "when you do"'s action, with their
     cards and fixtures. 700–1,210.

  The first needs nothing from the second, and the second's record reads
  the first's card name. At 1.44× their tops, 2,205 and 1,745, both in
  the band; at their bottoms both are under its floor, as #338 was.

**Recommendation: B.** One PR is past the band at its own count, and each
half is reviewed for one thing: questions and a layer change, then what
four readers are handed.

**The owner's answer, round 1: B.** Round 3: the process PR (#340) comes
before either build, since this design stop is #339 and process changes
land at each multiple of 20. The cleanup PR that moves the four read-only
walks onto decision 1's visitor comes after this row.

### Decision 6 — what a value question offers, across every kind

**Retrofit cost: small now, larger with each kind this row adds.** Today
`Color` and `CreatureType` offer their whole list, and `CardType(Option<Vec<CardType>>)`
its whole list or a printed few: 18 `Choice::` sites in 5 files, and
the options builder (`engine/resolve.rs:1033`–`1052`). The authoring words
keep their signatures under every option, so no card changes, and each
question offers what it offers today, so no decision-log fixture moves.

**The problem** (the owner's comment at round 1, on Garth One-Eye's
printed list: exceptions "poke the general shape out to fit them"). The
draft narrowed each kind its own way: `CardNameOptions::{Catalog, Printed}`
(decision 3), `CreatureType { except }`, `CardType`'s `Option<Vec<…>>`. The
cards narrow a question in six ways, and every one crosses kinds:

| How the card narrows what is offered | Printed cards | Kinds it crosses | Example | Holds it today |
|---|---:|---|---|---|
| not at all: the kind's whole list | 333 | every kind | "choose a color"; "a creature type" | each kind's unit arm |
| a printed list | about 78 | keywords 32, card types, numbers, words, card names | Butcher of the Horde; Archon of Valor's Reach; Garth One-Eye | `CardType(Some(..))`, `Word(..)` |
| a sub-kind the rules name | 48 | land types (basic about 20, nonbasic 1), card names by printed characteristics (about 27, CR 201.4a) | Terraformer; March from Velis Vel; Cabal Therapy | nothing |
| the kind less a printed value, "other than" | 20 | colors 11, creature types 4, card names 3, card types 2 | the Thriving lands; Standardize; Necromentia; Stenn, Paranoid Partisan | nothing |
| the values some objects have | 3 (the regex's 4, less Garth One-Eye's "from among") | colors 2, card names 1 | Meteor Crater ("a color of a permanent you control"); Alhammarret, High Arbiter | nothing |
| less this resolution's earlier answers, "another" | 2, and the players | colors, players | Paliano, the High City; "a second player" | `excludes_previous_choices` |
| less the ability's earlier answers, "that hasn't been chosen" | 2 values (the regex's 31 are modes and objects besides) | card names, numbers | Garth One-Eye; The Toymaker's Trap | `PreviousChoices`, below |

Queries: the census corpus above, every timing (at a resolution, as it
enters, before the game), `value-queries-residue.py --narrowings`,
2026-12-04. Each row is a regex and approximate; each row's hits were
read. "Other than" alone reaches four kinds, and its 11 colors (the
Thriving lands and the Gates) are the route's own
`chosen-color-plus-could-produce` row.

- **A. Each kind narrows its own way, as drafted.** *Upkeep*: a pair of a
  kind and a narrowing is an arm when its first card arrives, up to 49
  for seven of each, and an unprinted pair ("a creature type among
  creatures you control") cannot be written until a card prints it.
- **B. One options shape that every kind with a listable set of values
  holds:**

  ```rust
  pub enum Choice {
      Color(ValueOptions<Color>),
      CreatureType(ValueOptions<CreatureType>),
      LandType(ValueOptions<LandType>),
      PlaneswalkerType(ValueOptions<PlaneswalkerType>),
      CardType(ValueOptions<CardType>),
      Keyword(ValueOptions<FlagKeyword>),
      CardName(ValueOptions<CardName>),
      // Number, Player, Objects, Word, PileSeparation and Pile as today
  }

  /// What a value question offers: the values `from` gives, less `except`.
  pub struct ValueOptions<T> {
      pub from: ValuesFrom<T>,
      /// "Other than Wall", "other than black", "other than creature or land".
      pub except: Vec<T>,
  }

  pub enum ValuesFrom<T> {
      /// Every value of the kind: CR 105.4's five colors, 205.3m's creature types, decision 3's names.
      All,
      /// The values the card prints: "flying, vigilance, or lifelink", Garth One-Eye's six names.
      /// "A basic land type" is CR 205.3i's five.
      Printed(Vec<T>),
      /// The values the objects a filter matches have as the question is asked:
      /// "a color of a permanent you control".
      OfObjects(ObjectOrPlayerFilter),
      /// The values of the catalog's cards a filter matches as printed (CR 201.4a):
      /// "a nonland card name".
      OfCatalogCards(ObjectFilter),
  }
  ```

  "A nonbasic land type" is `All` less the five. The earlier answers stay
  the step's `PreviousChoices`, since a player or an object question has
  them too. A number keeps `{ least, most }`: "a number" has no top (CR
  107.1b), so no `All` can list it, and the one printed set (Haktos the
  Unscarred's "2, 3, or 4", as it enters) joins as `Printed` with its
  card. A player keeps `PlayerSet`, a filter over players already.
  *Performance*: the options are built as the question is asked, as
  today; `OfObjects` reads its filter's matches once. *Upkeep*: a new kind
  is one variant, as the planeswalker type is here (a fixture: Leori waits
  for copying an ability, Deification for `linked-abilities`); a new
  narrowing is one `ValuesFrom` arm that every kind has at once, so "a
  creature type among creatures you control" needs no card to print it
  first.
- **C. One untyped shape**, `Choice::Value { kind: ChoiceKind,
  options: ValueOptions<ChosenValue> }`. *Upkeep*: a color in a creature
  type's printed list is caught by the registry at the earliest, where B's
  types refuse it at compile time.

**Recommendation: B.** Each of the six narrowings already crosses kinds,
and B writes each once. Under B, decision 3's `CardNameOptions` goes
(`Catalog(filter)` is `OfCatalogCards`, `Printed` the shared arm), and so
does the creature type's `except`, which is the shared field. Its size is
in the first PR's count below: 100–160 code and 60–100 tests for the shape
and one builder for all seven kinds, net of the per-kind exclusion it
replaces.

**The owner's answer, round 2: B**, with a question: should the process
PR guard against this, and consolidate patterns like it elsewhere in the
codebase? Two answers, one for each half:

- *Guard against it.* Queued in `plans/handoffs/process-pr.md` (with the
  owner's GitHub comment on undercounted card families, the same round):
  a design stop counts a category across every kind the type covers before
  any card gets an arm of its own, and every family count names its second
  instrument and its residue, as `value-queries-residue.py` does here.
- *Consolidate.* The one found in this round is decision 1's: four
  read-only walks over the definition tree (`choice_dependencies.rs`,
  `triggers/binding_reads.rs`, and the `filter_reads` in
  `payment_order.rs` and `layers/board.rs`) plus the registry's `{:?}`
  scan, each a hand copy of "visit every leaf". Round 2 builds A's walk
  as the visitor they can share. The second PR moves the registry's scan
  onto it, since its dry run replaces the scan. The other four are about
  700 lines of walk code today. Moving them is well past a review
  round's 50 lines. It goes in a cleanup PR of its own after this row
  (the owner, round 3: "Let's do the walk after"). Others like it across
  the codebase are found by a census, queued for the process PR: a search
  for a category that one kind or one module copied (twin arms differing
  only by the value kind, twin walks differing only by the leaf's answer).

## What builds without a decision

- **"The color or colors of your choice"** is the color question asked as a
  pick of one to five, as a pick of objects carries its count, and kept as
  one answer holding the colors, as `ChosenValue::Objects` holds its
  objects: `ChosenValue::Color(Color)` becomes `ChosenValue::Colors`
  (in WUBRG order), and a read of "the chosen color" takes a one-color
  answer.
- **The land type kind** is `Choice::LandType(Option<Vec<LandType>>)`,
  `CardType`'s shape: `None` every land type (Vision Charm), and the five
  basic ones for "a basic land type". **The keyword kind** is
  `Choice::Keyword(Vec<FlagKeyword>)`, always the printed list. The
  card name kind is decision 3's. Each answer is a `ChosenValue` arm of
  the same name (`LandType`, `Keyword`, `CardName`), and each reaches
  `Question` (`ChooseLandType`, `ChooseKeyword`, `ChooseCardName`),
  `DecisionOption`, the question words, the scenario loader's answers, the
  random agent and the dev GUI, as `ChooseCardType` does today (eleven
  files). `choices-architecture.md`'s decision 7 wrote
  `ChooseBasicLandType` and `ChooseCardName { source, filter }`: the first
  is `ChooseLandType` because "a land type" asks the same question over
  more options, and the second holds its own `source`, `is_secret` and
  `choosing_for`, as every choose question does; the doc is updated at
  close-out.
- **"A creature type other than Wall"** (4: Imagecrafter, Mistform Mutant,
  Standardize, Unnatural Selection; `o:/creature type other than/`):
  `Choice::CreatureType` gains the types it leaves out,
  `CreatureType { except: Vec<CreatureType> }`, empty for every card that
  writes one today. Under decision 6's B this is `ValueOptions`'s shared
  `except`, and the land type and card name kinds hold `ValueOptions` too.
- **"If a card with the chosen name was milled this way"** (Predict): a
  count of the cards the resolution moved, by how and matching a filter,
  as `AmountExpr::DiscardedThisWay` counts its discards, compared with
  one. Of the 8 cards that read a card milled or revealed "this way"
  (`o:/choose (a|any) [a-z ]*card name[^.]*(mills|reveals?)/ o:/(chosen name|that name)/`),
  Predict mills; the rest reveal a hand (item 432) or a library's top,
  each read at its card. It is this row's only printed card name card.
- **The redirect to a chosen permanent is item 106's `RetargetSpec::ToFixed`**,
  holding an object by identity (`ObjectRef`) or a player, filled from a
  chosen object here and from a target by item 90. It keeps RD-4's rule
  (`types/replacement.rs`, `Rewrite::Retarget`'s doc): a destination that
  has left, or is no longer a battle, creature or planeswalker (CR 614.9),
  is still gathered and offered for CR 616.1's choice, and then applies
  and does nothing. Two Gideon's Sacrifices, one chosen creature dead:
  both rows are offered.
- **One record of what an ability chose**, as `choices-architecture.md`
  settled it ("one map … the modes, or the value"): the tree's
  `modes_chosen` becomes `chosen_by_ability`, its entry holding the modes
  or the values as the kept list keeps them (`ChosenValue`; the doc wrote
  `DecisionOption`, the question's type, not the engine's), read through
  `chosen_before(ability)`. A choose step's `excludes_previous_choices:
  bool` becomes one enum, since a step leaves out one or the other and
  never both:

  ```rust
  pub enum PreviousChoices {
      /// Everything is offered.
      NotExcluded,
      /// "Another": what this resolution chose before the step.
      ExcludedThisResolution,
      /// "That hasn't been chosen": what this ability chose on its earlier resolutions.
      ExcludedChosenBefore(ChosenBefore),
  }
  ```

  A number's offer becomes the interval less the numbers chosen
  (`OfferedNumbers::Set`). **An offer left empty** (The Toymaker's Trap's sixth
  upkeep, Garth One-Eye's seventh activation) asks nothing, keeps no
  answer, and "if you do" reads false; the fixture resolves six times.
- **A choose step is the action "when you do" follows** (Strax): CR 603.12
  makes a reflexive trigger of an instruction "to take an action", and
  choosing a player at random is the instruction. A choose step records no
  event (`Choose`: "Nothing else happens"), so a reflexive trigger
  made right after one reads that step's record in the kept list: it
  triggers once if the step chose, and not if nothing could be chosen.
  One printed card (`o:/choose (a|an|one|two)[^.]*\. when you do/`).
- **The catalog** is built once per process and shared by every game and
  fork through its `Arc`.

## The binding table, for what this row adds

| Rules state | Bound | Live or latched | Stored | Read by | Ended by |
|---|---|---|---|---|---|
| a chosen value in a replacement row | as the row is made (CR 608.2h) | the value latched; the sources it watches read live at each event (CR 611.2c) | the row's `def` | the pipeline, at each proposal | the row's `Duration` |
| a chosen destination of a redirect | as the row is made | latched, one existence; whether it can still be dealt damage read live (CR 614.9) | `RetargetSpec::ToFixed` in the row's `def` | the pipeline, as the rewrite applies | the row's `Duration`; past CR 400.7 the row applies and does nothing |
| a chosen value in a delayed or reflexive trigger | as it is created | the value latched; the objects matched against it read live at each event (Zombie Boa's blocker's color at the block) | `DelayedTrigger.def` | the matcher; its own resolution | its `DelayedDuration`: once, this turn (Azra Oddsmaker's "whenever … this turn") or reflexive |
| a chosen object or player a delayed trigger names | as it is created | latched by identity (CR 603.7c) | `DelayedTrigger.referred` | the matcher (`TriggerSubject::Referenced`); its resolution | its `DelayedDuration`; an object gone and back is not it (CR 400.7) |
| a chosen value in a restriction | as it is made | the value latched, the set read live | the row's `def` | `is_prohibited` | its `Duration` |
| a change made with a chosen value | as the effect begins | the value and the set latched (CR 611.2c) | the layer row's `EffectModification` | the layer walk | its `Duration` |
| a chosen value in a granted ability, a token's definition, a copy's exceptions | as each is made | latched | the grant's ability; the token's and the copy's values | the ability's own resolution; the layer walk (copiable values, CR 707.2) | the grant's `Duration`; the object's existence |
| the creator's choices a later resolution inherits (round 3's D) | as the thing holding the effect is made | latched, one `Arc` shared by every later resolution of it | `Effect::InheritingChoices` around a trigger's effect, a row's rider, an ability's effect | that effect's resolution, seeded ahead of its own steps' answers | whatever ends the holder: its `Duration`, `DelayedDuration` or the object |
| what an ability chose on its resolutions | as its step chooses | accumulates; "this turn" starts over on a later turn | `history.chosen_by_ability`, by `AbilityRef` | that ability's later steps' options | never swept; a new existence is a new key (CR 400.7) |
| the card names a question offers | once per process; for a game built with a card outside it, as that game is built | latched | the catalog, an `Arc` on `GameState` | the card name question | the process, or that game |

## The names

Audited against `engineering-practices.md#names` and grepped in
`mtgsim/src` for the bare word and for near names (none taken):
`EffectPrimitive::ChosenChange` and `ChosenChange`'s seven arms, its seven
authoring words (decision 2), `object_filters_mut` (round 2: `walk_mut`),
`definition_as_read_now`, `CardNameCatalog`, `CardNameOptions::{Catalog,
Printed}`, `CardName`, `ObjectFilter::WithName`, `ChoiceKind`'s and
`ChosenValue`'s `LandType`, `Keyword` and `CardName`, `ChosenValue::Colors`,
`ChooseLandType`, `ChooseKeyword`, `ChooseCardName`, `CreatureType {
except }`, and `PreviousChoices` with its three arms. Added at round 1:
`ValueOptions { from, except }`, `ValuesFrom::{All, Printed, OfObjects,
OfCatalogCards}`, `Choice::PlaneswalkerType` (decision 6), and
`ChosenChange`'s `RemoveKeyword`, `RemoveCreatureType` and
`RemoveLandType` with their words `loses_the_chosen_keyword`,
`loses_the_chosen_creature_type` and `loses_the_chosen_land_type`
(decision 2). Two come from the
tree's own designs: `RetargetSpec::ToFixed` (item 106) and
`history.chosen_by_ability` (`choices-architecture.md`), read through
`chosen_before(ability)`. `PlayerRef::Named` is why the filter leaf is
`WithName`, not `Named`.

**Read blind twice** (the `blind-reader` agent, each name in a line of code
and nothing else), before and after the fresh read's renames. Every role
was guessed right. Kept at low confidence: `definition_as_read_now`, the
twin of `filter_as_read_now` (`engine/resolve.rs:1398`) for a whole
definition. Renamed: `ChangeToTheChosen { in_addition }`, whose
`Keyword` was no change "to" and whose `Colors { in_addition: true }` read
against itself, became `ChosenChange`'s seven arms; and
`PreviousChoices::Offered`, a guess, became `NotExcluded` beside its two
`Excluded…` twins. `RetargetSpec::ToFixed` was read as a spell's
retarget, the existing `Rewrite::Retarget`'s doubt, which its doc
answers ("where a `Rewrite::Retarget` sends the damage").

**Round 1's names, read blind once**: every role guessed right, all at
high confidence but `OfObjects` and `OfCatalogCards`, at medium, which
the reader told apart by their examples (the game's objects, the card
catalog). Kept: in the CR an object is in the game (CR 109.1), and
decision 3 names the catalog; each arm's doc says which it reads.

**Round 2's names, read blind once.** The names are `DefinitionVisitorMut`
and its `visit_filter`, `visit_amount` and `visit_primitive`, `walk_mut`,
and `KeptChoiceFill` with its `unanswered`. None is taken in `mtgsim/src`
or `devgui/src`. The nearest is a local `fn walk` in a registry test. The
reader guessed every role right:

- Each name was read at medium confidence, except `KeptChoiceFill`.
- `KeptChoiceFill` was read at low confidence, but correctly: a choice made
  at resolution, written into the lasting effect.
- The reader asked whether "definition" means more than `ReplacementDef`.
  It does: each type a resolution makes, and the walk's module doc lists
  them.

**Round 3's name, read blind once.** The arm was offered two ways:
`Effect::InheritingChoices { kept, effect }` and
`Effect::WithCreatorsChoices(Arc<KeptChoices>, Box<Effect>)`. The reader
read both roles right and preferred the first. Its named fields and its
resolving arm say what it does (high confidence). Whose choices it holds
comes from its creation site's `creators_kept`. Neither name is taken in
`mtgsim/src`.

## The cards, each cast from a hand

**The first PR**: Terraformer, Shimmering Mirage, Navigator's Compass
(basic land types, set and added); Mistform Dreamer, Imagecrafter,
Standardize, Unnatural Selection (creature types, "other than Wall",
ATOM-611.2c-001); Wild Mongrel, Distorting Lens, Quickchange (colors);
Butcher of the Horde, Alchemist's Gift, Walking Sponge (keywords, gained
and lost); Predict (a card name); Witch's Vengeance (a sweep's locked
set, which works today); a fixture naming a card from a printed list,
Garth One-Eye's shape; and a fixture choosing a planeswalker type. Linvala
waits for `cant-cast-play-or-activate` and `combat-restrictions` (its
first ability); Practiced Offense and Prismatic Strands for flashback, at
`casting-from-other-zones`.

**The second**: Avacyn, Guardian Angel (ATOM-611.2c-002); Gideon's
Sacrifice; Zombie Boa; Azra Oddsmaker; Strax, Sontaran Nurse; and
fixtures for a restriction, a granted ability, a token of the chosen type,
a copy's exception, an exile's "until", a delayed trigger's own effect
reading its creator's chosen change, and item 445's two exclusions over
six resolutions. Each card's rulings are read into its set file, and any
card that can hurt its caster has its stress distortion measured before
it is pooled.

## Sized, piece by piece

| Piece | Code | Tests |
|---|---:|---:|
| **First PR** | | |
| decision 2's primitive, its ten arms and ten authoring words | 95–155 | 105–165 |
| "the color or colors" | 30–50 | 30–50 |
| decision 6's options shape and one builder for every kind, net of the creature type's exclusion | 100–160 | 60–100 |
| the land type kind, through every reader | 50–80 | 40–60 |
| the planeswalker type kind, with a fixture | 20–40 | 20–30 |
| the keyword kind | 45–70 | 30–50 |
| the card name kind: the catalog, the narrowing's matcher, the leaf (decision 3) | 150–240 | 90–140 |
| Predict's "milled this way" | 40–80 | 40–60 |
| *first PR* | *530–875* | *415–655* |
| **Second PR** | | |
| the visitor trait (round 2), the fill and the dry run as its visitors; tests counted with the walk | 20–40 | — |
| the walk for a replacement row, a trigger's event and "if", a restriction, a token, a copy's exceptions, an exile's "until" | 130–210 | 110–170 |
| the choices a later resolution inherits (round 3's D): `Effect::InheritingChoices`, its seed, the wrap at a delayed or reflexive trigger, a rider and an ability, and its arm in the four read-only walks | 60–110 | 60–100 |
| a choose step remembered for a delayed trigger | 20–40 | 30–50 |
| item 106's `ToFixed`, filled from a choice | 30–60 | 40–70 |
| the registry's dry run, net of `reads_none` | 30–60 | 20–40 |
| one record per ability, the exclusion's enum (about 40 sites), an empty offer | 60–100 | 50–80 |
| a choose step as "when you do"'s action | 20–40 | 20–40 |
| *second PR* | *370–660* | *330–550* |

Beside the band: the dev GUI's four questions (35–80, the card name's a
list with a search), the cards above, and the fixtures.

## Gates and predictions, for each PR

The brief's gates, each run: zero warnings, clippy with `-D warnings`,
`cargo test --release`, the dev GUI's build, tests and snapshots, the 13
checks and `check_gates_bite.py`. The close-out's predictions are
committed before any arm runs:

- **engine vs `main`**: every gameplay row `IDENTICAL` on both pools at
  both seats. No registered card chooses a land type, a keyword or a card
  name, or holds a chosen value past its resolution; the record of what
  an ability chose keeps every mode it kept; the exclusion's enum leaves
  out what the flag did; and the registry's check changes only what it
  refuses.
- **shipped vs `main`**: performance moves, since cards are pooled; the
  rows are read on the shipped tree before the arms.
- **Every arm**: errors, panics and turn-limit games 0.

## Filed at the close-out, if the decisions stand

- Items 428 and 445 closed; item 444's Illusionary Terrain part moved to
  `linked-abilities`.
- The re-slots above, each on its row's item: protection, hexproof from
  and landwalk of a chosen quality on item 402; a "can't" holding a
  chosen value on each "can't" row; "left or right" on
  `multiplayer-rules`.
- New items: a cost change made by a resolution
  (`cost-architecture.md`'s shape, `EffectPrimitive::ModifyCost(def, Duration)`),
  with Cheering Fanatic and a census of the clause, proposed for
  `remaining-costs`; and The Toymaker's Trap's registration beside item
  444's read by place.
- ATOM-201.4-001 and ATOM-201.4a-001, added to session 2 at the design
  review: each test's `// COVERS:` line names them.
- The docs these decisions make stale: `PatternFill`'s ("the only thing in
  the CR that puts a resolution's choice inside a pattern"),
  `RetargetSpec`'s ("three arms", "a fourth … is not here"),
  `engine/choice_dependencies.rs`'s opening ("a definition a step creates
  is not walked here"), and `choices-architecture.md`'s decision 7 names.
- `choices-architecture.md`'s stub, its body evicted to
  `archive/choices-architecture-landed.md`, and this file deleted with the
  row's last PR.
