# choices-architecture.md — landed phases, evicted

**A record of finished work, not a plan.** Every section here sat in
`plans/choices-architecture.md` and was moved out when its phase shipped,
leaving the ✅ heading and a stub in the live doc. Nothing here is owed and
nothing here should be acted on; what each section is *for* is the
reasoning — the build as sized, what the building changed. Later phases are
appended by the PR that lands them.

#### `mode-rules-and-costs` — the node's rules, its other choosers and a mode's own cost — ✅ landed 2026-11-07

*Evicted 2026-11-07 from `plans/choices-architecture.md` §5, where the heading
and a stub stay.*

**The intake** (2026-11-07, against `354270f6`). The slotted list read items
81, 154, 158's modal half, 412 and 413, and all five were taken. Each card's
clauses read against the tree:
- **Arc Trail**'s "any other target" is item 154's first half, and nothing more.
- **Demonic Pact**'s "target opponent" is item 345, pulled forward from
  `multiplayer-rules`: `SelectionFilter::Player` takes a `PlayerSet`, whose
  `Opponents` already reads "every other player", and the targeted opponent is
  the one who discards, so nothing reads "an opponent" two ways (item 342 stays
  where it is). "Choose one that hasn't been chosen" is the record.
- **Shadrix Silverquill**'s third mode, "puts a +1/+1 counter on each creature
  they control", was sized as a `PlayerRef` arm for "the player an instance of
  target chose", about 80–150 lines. Building it found the larger half: "target
  player" is the sentence's subject, which no atom acts on, so nothing declares
  the instance. That is a recipient's shape, not an arm, so the brief's
  fallback held: the card moved to `multiplayer-rules` (item 415), Divided
  Envoy carrying its node's rules, and Vindictive Lich, whose three modes are
  written today, "each mode must target a different player" as printed.
- **Spree** (item 81): Explosive Derailment, the first `keyword:spree` card by
  mana value whose modes are both written today (Abrade's two), cast from hand
  at {R} plus {2} a mode.

**The re-count**, code and tests touched: item 413, 250–400 (its 150–250 plus
the 43 test reads of `chosen_targets`); item 154's two halves, 220–360; 700.2d
with item 412, 120–200; pawprints, 60–120; 700.2e, 60–120; the record of modes
chosen before, 150–250 (a scenario save line among them); a mode's own cost
with spree, 200–350; item 345, 120–180; Shadrix's player word, 80–150; the four
cards and their rulings, 150–250. **About 1,410–2,380 without the picker, and
1,710–2,980 with it**, whose 300–600 was a guess from #312. So the picker was
the last commit and the split point: if the engine half passed about 2,000 by
the cards, the picker would go to a PR of its own, as the design first had it.

**As measured**, at each commit: item 413, 599 touched, its renames through
every test's reads; item 154's first half 328, item 345 167, the node's rules
with item 412 968 (about 400 of it tests and four fixtures), the record 169, a
mode's own cost 195: the engine half 2,426, past the split point, so the picker
went to its own PR. The cards and their rulings 628, 2,970 in all, past the
band's top, and the pre-review's fixes 121 more, 3,091. The save word was not
built (item 414), nor Shadrix's player word.

#### `value-chosen-as-an-effect-resolves` — a value or objects chosen as an effect resolves, kept, and used — ✅ landed 2026-11-15

*Evicted 2026-11-15 from `plans/choices-architecture.md` §5, where the heading
and a stub stay.*

PR #330, the first of `values-chosen-at-resolution`'s three: every kind of decision 7 a printed
card can use as the effect resolves, items 425, 426 and 292, and most of item 394. Its design
note, with the six review rounds that settled it, is `handoffs/values-chosen-at-resolution.md`.
- **The model**: choose, keep, use. `Primitive::ChooseValue { name, what, how }` chooses and does
  nothing else. The answer is kept on `ResolvingObject::choices` under a `ChoiceName`, beside the X
  chosen as the object resolves, and is gone with the object (CR 608.2n). A name is a kind
  (`Color`, `CreatureType`, `CardType`, `Number`, `Player`, `Objects`); a card that keeps two of a
  kind at once adds a second name with that card.
- **What is chosen** (`ValueChoice`): a color (the five, CR 105.4), a creature type (CR 205.3m's
  316, `CreatureType::ALL`, fifteen added and a test reading the rule's list off the rules file), a
  card type or one of a printed few, a number between printed bounds, a player in a `PlayerSet`,
  and objects by a filter and a count: #326's choice and division, now behind the step.
- **Who chooses** (`ChosenHow`): a recipient naming one player (you, a target as its instance,
  "that player" an earlier target or step named), or at random from `GameState::rng`, nobody
  asked: a player or objects, which cards print; a color, a type or a number at random is refused.
- **A choice never made** (its chooser not there) leaves nothing under the name, never an earlier
  answer: a verb on it acts on nothing, a filter naming it describes no object, a later choose
  step chooses nothing (CR 608.2b). An amount or a player word that reads it errs (item 435).
- **How a step reads it**: `EffectRecipient::ChosenAs` (objects by existence, CR 400.7, each with
  its share for a verb that reads one, `resolve_divided`'s arms the one list; a player while in
  the game), `AmountExpr::ChosenAs`, and
  `ObjectFilter::ChosenAs`, which the resolution writes into the filter just before it matches it
  (`filter_as_read_now`: a color, a type, or `OneOf` the chosen objects, and an amount read once,
  CR 608.2h). The filter table and its referents are untouched: the table refuses a name nobody
  read (`ChoiceNotRead`), loudly.
- **One filter for a number compared**: `ObjectFilter::WithValue { of, is }` over power and
  toughness, at least, at most, exactly or less than an amount; `PowerLE` folded in.
- **One shape for a choice of objects**: Final Showdown and Feast of the Victorious Dead are two
  steps each, asking what they asked. `EffectRecipient::Choose` is a question's label, refused as
  what a verb acts on (item 434); the builder's refusal of a chain on a choice went with it.
- **A player verb with no player does nothing** (`player_acted_on`; CR 608.2b, 800.4a): it fell to
  the controller, which Vindictive Lich showed at three seats.
- **The kinds**: `ChoosePlayer`, widened from `ChooseOpponent`, and `ChooseColor`,
  `ChooseCreatureType`, `ChooseCardType`, `ChooseNumber`, each with its words, why, setup line
  and replay, and each naming the object resolving. The dev GUI needed no case: buttons, a seat,
  the number field. A creature type is 316 buttons, which nobody has looked at (item 436).
- **The registry's checks**: a kept name is read after the step that keeps it, never from another
  mode, from outside the "may" that kept it, or by anything that outlasts the resolution; a verb
  acts on a chosen player or objects and a chooser can be found; a player verb is written on a
  recipient that can name a player. Each has a test that it refuses. The card words refuse a
  name where its kind cannot be read (an amount, a filter).
- **The cards**: Expel the Interlopers (pooled, 128 → 129); ten castable fixtures, six the text
  of a printed card (Wash Out, Kindred Dominance, World Queller, By Invitation Only, The Nipton
  Lottery, Duneblast).

Where it differs from the note's words:
- **A choose word takes its chooser first** (`choose_number(you(), 0, 10)`), as every verb takes
  its recipient, where the note's sketch left "you" out; `at_random()` goes in the same place.
- **Three fixtures are invented cards**: Gluntch's and Truth or Consequences' sentences are not
  those cards' text alone, and a target opponent's number (on Choice of Damnations) was not listed.
- **A divided choice's verb prints the total** its choose step divides, as a targeted division's
  atom does, kept one number by the registry's test.
- **A divided choice is kept as pairs**, an object and its share (`ChosenValue::Divided`), where
  the note drew two lists side by side.
- **"At random" is narrower than the note's `ChosenHow`**: a player and objects, the two a card
  prints.
- **`Effect::Remember` does not see a choose step**: a later trigger naming a chosen object is
  the third row's (item 428).
- Filed with their homes: items 428 to 437, and a line on item 396.

#### `several-choosers-at-one-step` — a choice each player makes, and its answers — ✅ landed 2026-11-18

*Evicted 2026-11-18 from `plans/choices-architecture.md` §5, where the heading
and a stub stay.*

PR #334, the second of `values-chosen-at-resolution`'s three and the first of the three PRs it
split into at its design stop: the walk and what it keeps. Items 435 and 14 closed, 429 and 437
narrowed to `secret-choices-and-votes`. Its design note, with the three review rounds that
settled its thirteen decisions, is the second row's section of
`handoffs/values-chosen-at-resolution.md`.
- **Every choice made is a list of answers, each with its player** (decision 1):
  `ChoiceMade { kind, answers }` of `ChoiceAnswer { for_player, value }`, on
  `ResolvingObject::choices`. One chooser leaves one answer. A filter reads any answer ("of a
  type chosen this way" is an `Or` of them, "the rest" every answer's objects); a verb acts on
  every answer's objects, each once, and a draw or a life loss on each player chosen; an amount,
  a player word and a verb that takes one player read exactly one answer.
- **The walk** (decision 2): `ChosenHow { walk, answered_by }`. `ChoiceWalk { players }` asks each
  player of a group still in the game, the active player first and then in turn order (CR 101.4,
  608.2e); one order, no `WalkOrder`. `AnsweredBy` is one player, each player for themselves, or
  at random. The choice is opened empty before the first question and each answer added as it is
  given, so a later player's question reads the answers before theirs (CR 101.4b). A walk that
  reaches nobody chose nothing, so "the rest" is everything. Built here: the active player
  starting, one player, each for themselves. A walk answered by one player for each, or at random
  for each, is refused by the registry until `secret-choices-and-votes` and `separate-into-piles`.
- **"They"** (decision 3): `PlayerRef::Named(PlayerAntecedent::ChoosingFor)`, the player an
  answer is for: each player in turn under a walk, the one chooser without one. Written into a
  choice's filter as the question is asked; anywhere else it errs.
- **An open number** (decision 8): `ValueChoice::Number { least, most: Option }`, asked as
  `XOffer::NoTop { at_least }` through `pick_number(least, u64::MAX)`. The random agent draws
  within 20 of the least; the dev GUI's field has no top.
- **A second name for a second choice of one kind**: `ChoiceKind::SecondPlayer`, `ThirdPlayer`
  and `ObjectsTheOthersChose`, and `ValueChoice::Player { among, other_than }`, the players no
  earlier name kept.
- **Each step's list of what it reads** (item 435): `engine/choices_read.rs` (since #336's review
  `engine/choice_dependencies.rs`), every match
  exhaustive, asked before a step acts. A step reading a choice never made does not happen (CR
  608.2b): an "if you do" after a passed-over instruction reads `Cant`; a "may" on one, or on a
  player never chosen, is not offered; and an "if" that cannot be read is false, leaving the
  answer before it. A choose step reads its own count and total. Each read says whether it needs
  the one answer, and one that follows a walk is refused by the registry's test and, for a card
  it never saw, by the resolution before the verb acts. The registry reads the same list; a
  definition that outlasts the resolution (a granted ability, a token's, a copy's exceptions) is
  scanned in its printed form.
- **A pick limited by a total** (decision 12): `ValueChoice::Objects { among, count, total }`
  with `PickTotal { of, is }`. The question is `DecisionKind::SelectWithinATotal { source, of,
  limit, numbers }`: the limit read (`TotalLimit::AtMost` or `AtLeast`), and each option's number
  as the layers give it, by object. The engine refuses an answer outside the limit
  (`Rejection::TotalOutsideTheLimit`, naming the total) and asks again. `TotalLimit` decides
  whether it allows any pick by trying one, the lowest total there is under "or less" and the
  highest under "or greater" (`an_allowed_pick`): none is a choice never made (CR
  608.2d), none but the empty pick is not asked. The random agent keeps each option unless it
  moves the pick outside the limit; the dev GUI shows each option's number and the running total
  and offers Done only inside the limit.
- **Each player's own, all of them**: `PickCount::All` on the edict's pick, written `all_their`.
  "Sacrifice [those]" is the effect's controller's (CR 701.21a), so "each player sacrifices all
  other creatures they control" is an edict with nothing to choose, in its one batch.
- **"It can't be regenerated"** (decision 13, item 14): `Primitive::Destroy { cant_be_regenerated
  }`, carried on `GameAction::Destroy`, where a regeneration shield is passed over for that
  destruction only. Written `.cant_be_regenerated()`; a registry test holds every card printing
  the clause to a marked destroy.
- **The cards**: Slaughter the Strong (a Tarkir: Dragonstorm Commander deck card), Harsh Mercy,
  Fortunate Few and Choice of Damnations registered with their rulings; Plague Spores moved onto
  the mark. Slaughter the Strong is pooled (129 → 130), in Divine Reckoning's place.

Where it differs from the note's words:
- **Divine Reckoning and Gluntch, the Bestower are not registered** (item 438). The note called
  flashback built, and it is an arm no cast reads; Gluntch's Treasure tokens need any-color mana.
  Each one's rule is on an invented instant that cites its rulings.
- **"Each player sacrifices all other creatures they control" was not in the note**, which wrote
  "the rest" as a filter on a sacrifice. A sacrifice of a named permanent is the controller's
  alone, so `PickCount::All` was added at the build, on the edict, where who sacrifices already
  lives.
- **The total's question shows `TotalLimit`, two arms**, where the note put `ValueIs` on it.
  "Less than" is at most one fewer; "exactly" is refused (item 439). It is a question kind of its
  own, which the note left open.
- **`chosen_this_way()`** and its two siblings are words for the same placeholder
  `one_of_the_chosen()` writes, as the note said; Fortunate Few's "hasn't been chosen this way"
  is `one_of_the_chosen()` and `one_the_others_chose()` together, not one word.
- **The prompt walk's fourth window** was re-picked (0xA4_0004): the registrations moved every
  window of the sorted registry.
- **The pre-review's fixes**, each with a board that failed first: a life total takes an amount
  past its range as its edge (Choice of Damnations' number has no top); the read list's gaps
  above; a pick with nothing inside its limit; and a draw for each player chosen, where it drew
  for one.
- Filed with their homes: items 438 to 441; 429 and 437 to `secret-choices-and-votes`.

#### `secret-choices-and-words` — a second choice of one kind, a secret choice, and a word — ✅ landed 2026-12-01

PR #336, the first of `secret-choices-and-votes`' two, which its design stop split (the third
stop of `handoffs/values-chosen-at-resolution.md`). Item 442 whole, the second row's decisions 6
and 7, and decision 4's readers that no vote needs.
- **The renames, a commit each**: `ChosenAs` → `TheChosen` on the recipient, the filter, the
  amount and `PrintedOrChosen`'s arm; `ChooseValue`'s `what` → `value`; `ChoiceMade` →
  `KeptChoice`; `chosen_this_way()` → `objects_chosen_this_way()`; `one_of_the_chosen()` →
  `one_of_the_chosen_objects()`.
- **The kept list** (item 442): `state::kept_choices::KeptChoices`, in a module of its own so its
  vector is private to the five rules. Every step that runs keeps a record (`KeptChoice::answers`
  is `None` for a choice never made, CR 608.2b); a step that does not exclude previous choices
  replaces the earlier records of its kind (`add_choice_replacing_earlier_choices`), one that
  does goes beside them (`add_choice_beside_earlier_choices`) and is offered none of what
  "chosen this way" reads; "the chosen" reads the latest record and "chosen this way" every
  record (`answers(kind, AnswerScope)`). `ChooseValue`'s `kind` field went, always its value's
  kind. The probe is ported as the type's unit test (`kept_choices/tests.rs`), two kinds to
  three steps and one to four (0.86 s in debug), the rules as first written its failing control.
- **Two answer scopes**: `EffectRecipient::ChosenThisWay` and `ObjectFilter::ChosenThisWay`
  beside `TheChosen`; `choice_dependencies::ChoiceDependency` says which earlier choices each
  word uses and in which `AnswerScope` (`LatestChoice` for "the chosen", `AllChoices` for
  "chosen this way"). "The chosen" always needs exactly one answer, so "the chosen type" after
  a walk is refused as "the chosen number" is. A draw and a life loss act on each player chosen
  this way; any other player verb acts on one. The registry's walk models the list (a step
  that excludes previous choices after the earlier records), and its scan for a use inside
  what outlasts the resolution takes each card word's printed name (`READS_BY_PRINTED_NAME`).
- **Excluding previous choices**, `ChooseValue::excludes_previous_choices`, written
  `.excluding_previous_choices()` on any choose step (a debug assertion on anything else):
  built for a player, objects (the filter less `OneOf` what was chosen), a color, the two types
  and a word; on a number it errs as the step resolves (item 445). It replaced
  `ValueChoice::Player`'s `other_than` and a walk's filter reading its own kind. The six
  authoring words of the second names went, and `each_player_chosen_this_way()` arrived.
- **Secret choices**: `ChooseValue::is_secret`, `.secretly()` (a debug assertion on anything
  but a choose step). `Primitive::RevealChoices(kind)`, `reveal_choices(kind)`, writes
  `GameEvent::ChoicesRevealed { answers }`, every answer chosen this way with its player; no
  trigger reads it, the log prints it. A secret choice of objects errs as it resolves
  (`SelectRecipients` carries no `ChoiceMetadata`, item 434).
- **The metadata**: `ChoiceMetadata { source, is_secret }`, the field `metadata`, in place of
  `source` on `ChoosePlayer`, `ChooseColor`, `ChooseCreatureType`, `ChooseCardType`,
  `ChooseNumber` and `SelectWithinATotal`, `ChoiceMetadata::open` where no choose step asks. The
  question's words add ", secretly". No step's words (decision 6, C).
- **The word**: `ChoiceKind::Word`, `ValueChoice::Word`, `ChosenValue::Word`, `ChooseWord` and
  `DecisionOption::Word`, through the log, the words, the why and the dev GUI.
- **The answer filters**: `AnswerFilter::{Word, HighestNumber}`, read by a group's
  `answer_filter` (`PlayerGroup::who_chose`, and `Condition::PlayerIsAmong` through it) and
  `Condition::EachPlayerChose(group, filter)`, true when every player of the group still in the
  game gave an answer the filter keeps, and there is one; `AmountExpr::HighestNumberChosen` is
  the highest number chosen this way. `players_in` and a resolution's condition return a
  `Result`; the resolution reads `Not` itself.
- **The cards**: Menacing Ogre registered, not pooled; "Prisoner's Dilemma Fixture", "Three
  Favors" and "Named Apiece" on the castable list.
- **Renamed in review round 1**, a commit each, so an old name is found here:
  `ChoiceLabel` → `ChoiceMetadata` (`label` → `metadata`); `one_unless_forced` →
  `pick_one_unless_forced`; `other_than_those_chosen` → `excludes_previous_choices`
  (`left_out_of_a_marked_step` → `previously_chosen_values`); `ChoicesRead` and `ChoiceRead` →
  `ChoiceDependencies` and `ChoiceDependency`, `engine/choices_read.rs` →
  `engine/choice_dependencies.rs`, `needs_one_answer` → `needs_exactly_one_answer`,
  `group_reads` → `player_group_reads`; `KeptRead { TheChosen, ChosenThisWay }` →
  `AnswerScope { LatestChoice, AllChoices }`, moved to `state::kept_choices`, with
  `kept_answers` → `answers_for` and `the_one_answer` → `the_single_answer`; `keep_as` → the
  two `add_choice_*` writers, `add_answer` → `add_answer_to_latest_choice`, `last_kept_as` and
  `all_kept_as` → `answers(kind, scope)`; `AnswerSelection { kind, which: AnswerIs }` →
  `AnswerFilter`, `PlayerGroup::answered` → `answer_filter`, `NumberAnswered` →
  `HighestNumberChosen`, `IsAmong` → `PlayerIsAmong`, `EveryAnswer` → `EachPlayerChose`,
  `that_number` → `the_highest_number_chosen`, `each_answer_is` → `each_opponent_chose`,
  `who_answered` → `who_chose`. The blind read after them renamed `any_answer_as_a_filter` →
  `object_filter_matching_any_answer` and the two filters on a dependency list apart
  (`those_needing_exactly_one_answer`, `made_to_need_exactly_one_answer`); two copied board
  helpers moved to `test_support` (`blue_instant`, `game_of_seats_at_the_turn_of`).

Where it differs from the note's words:
- **The kept list is `state/kept_choices.rs`**, not `state/game_state.rs`: a module of its own is
  what makes its three writers and one reader the only ones.
- **The registry's word check was not built**: decision 1 put authoring checks after the engine,
  so the second row's planned check of a misspelled word joined item 447.
- **The registry's scan names each card word that uses a choice by its printed form**
  (`READS_BY_PRINTED_NAME`): the two scopes' words, a group's `answer_filter: Some(`,
  `HighestNumberChosen` and `EachPlayerChose(`.
- Filed with their homes at the first build commit: items 444 to 449; 437 to
  `information-model`; 429's walk to `votes-in-turn-order`.

#### `votes-in-turn-order` — the vote, from a named player — ✅ landed 2026-12-03

PR #337, the second of `secret-choices-and-votes`' two (the third stop of
`handoffs/values-chosen-at-resolution.md`): the second row's decision 2's rest, its decision 5
with (a) for the count, and decision 4's vote readers. Item 429 closed; item 437's "whom a
question's answer is for" landed, the item open at `information-model`.
- **A walk from a named player**: `PlayersInTurnOrder::starting_with: TurnOrderStart`, the active player
  (CR 101.4, 608.2e, what "each player chooses" means) or a player the card names ("starting with
  you", CR 701.38a), read as the step runs. The walk is the group in turn order from that
  player's seat, so a group without them begins with the next player after them who is in it,
  and a player who has left keeps their seat. `GameState::turn_order_index_from` is the sort,
  and `apnap_index` is it from the active player. Written `each_player_starting_with(you())`.
- **One player answering for each** (`AnsweredBy::Player` on a walk, "for each player, choose
  friend or foe"): that player is found once and asked once for each player reached, and each
  answer is kept for the player reached. Written `you_answering_for_each_player()`. Objects chosen
  for each player are refused as the step resolves, since `SelectRecipients` cannot say whom an
  answer is for (item 434); at random for each is item 452.
- **Whom an answer is for**: `ChoiceMetadata::choosing_for`, the player asked except where one
  answers for each, and the player "they" means in what the question offers
  (`PlayerAntecedent::ChoosingFor`). `words::display::question` takes the player asked and adds
  ", answering for Player 2" where the two differ; the dev GUI's prompt and the why panel show it.
- **The vote**: players in turn order marked `PlayersInTurnOrder::is_a_vote` (CR 701.38) asks each voter
  `DecisionKind::Vote { metadata, vote_count }`, one kind whatever is voted for, so what reads only
  a vote can tell one from a choice (701.38c), its options typed by what that is (701.38b).
  `vote_count` is 1 and the pick is one option, never none
  (`ask_to_vote`); a voter's count of votes is item 450. Built for a word the card prints and for
  one object its filter describes, read from its controller as any choose step's filter is
  (`GameState::cast_vote`); a vote for anything else errs as the step resolves (item 451), and
  the registry does not refuse it. A vote excluding previous choices offers only what no earlier step
  of its kind and no earlier voter chose, as a choice does (`other_than_chosen_before`, the one
  filter both read): a voter with one option left votes for it unasked, and one with none casts
  no vote. Written `vote_for_a_word(voters, words)` and `vote_for_an_object(voters, filter)`,
  whose voters are `PlayersInTurnOrder` itself, so a vote with one chooser does not compile:
  `each_player_in_turn_order()` from the active player, `each_player_starting_with(you())` from you.
- **The readers**: `AnswerFilter::MostChosen(kind)`, every answer given the most times, a tie
  keeping each, a player who chose nothing tallying for nothing (an answer of several objects or
  a division errs); `AmountExpr::CountOfAnswers(filter)`,
  how many answers the filter keeps; `ObjectFilter::AnsweredObject(filter)`, an object some kept
  answer is, built for objects alone; and `Condition::GetsMoreVotes(word)`, true when the word was
  chosen more often than every other value. Both count through one `state::tally::Tally`: its
  `most_chosen` is every value tied for most, and `chosen_more_than_any_other` the one value alone
  at most, none on a tie. Written `objects_with_the_most_votes()`,
  `the_number_of_answers(the_word(..))` and `gets_more_votes(..)`. Each is a choice dependency in
  `AllChoices`, refused by the static evaluator, and named by its printed form in
  `READS_BY_PRINTED_NAME`.
- **The cards**: Council's Judgment (`cns`, pooled), Plea for Power (`cns`), Lieutenants of the
  Guard (`cn2`), Druid of Purification (`afc`) and Truth or Consequences (`who`), each set file
  new; "Council Out of Turn" on the castable list, the board of `ATOM-701.38a-001`, and beside it
  "Foes Lose Two", one player answering friend or foe for each.
- **Tests' helpers**: `test_support::cast_paying` and `cast_blue_instant`, each moved there when
  a second test file needed it; the watching provider notes each prompt's bounds
  (`picks_allowed`).

Where it differs from the note's words:
- **Three names changed from the approved design**, each after a blind read guessed at it:
  `ChoiceMetadata::for_player` → `choosing_for`, and `ChoiceAnswer::for_player` with it at the
  handover, one word for the player an answer is for; `for_each_player_chosen_by(you())` →
  `you_choose_for_each_player()`, then at the handover's blind read
  `you_answering_for_each_player()`, the words a question asked this way shows ("answering for
  Player 2"); `Condition::WinsTheVote(ChoiceKind, word)` →
  `GetsMoreVotes(word)`: the 14 printed cards that read "gets more votes" each vote for one of
  two words (Scryfall, 2026-12-03), so the kind was always `Word`, and "or the vote is tied" is
  its `Not` beside two words. And `StartingPlayer` → `TurnOrderStart` in the owner's review round
  1, since CR 103.1's starting player is the one who takes the game's first turn; and in round 2,
  `ChoiceWalk` → `PlayersInTurnOrder`, `ChosenHow::walk` → `in_turn_order` and `walk_start` →
  `first_player_asked`, since "walk" already named the layer walk and the resolution walk; and in
  round 3, `NamedPlayers::FirstInstance` → `ReplacedEventsPlayer`, which said where its player is
  read rather than who it is (item 351 stands: the reader still picks by position).
- **A vote is built for two of its kinds**, a word and one object, the two its first cards
  print; the note's other kinds are item 451.
- **The registry refuses none of it.** The build refused a named start that names no player and
  a vote for an unbuilt kind; the handover's pre-review took both out, since an unbuilt shape
  errs as it resolves and authoring checks come after the engine (item 447). A test pins the
  errors and that nobody is asked first.
- **The off-turn vote has a printed board**: Lieutenants of the Guard entering under one player
  on another's turn votes from its controller, tested at four seats. "Council Out of Turn" stays
  the instant the atom names.

#### `separate-into-piles` — piles — ✅ landed 2026-12-03

PR #338, the last of `several-choosers-at-one-step`'s three (the second row of
`handoffs/values-chosen-at-resolution.md`): decision 9 settled as A, decision 2's at random for
each player, and decision 3's pile cards. Items 448 and 452 closed.
- **Two kinds, two steps** (CR 700.3): `ChoiceKind::PileSeparation` and `ChoiceKind::Pile`, each a
  `ValueChoice` arm a choose step asks. Item 448's re-read kept decision 9's shape and named the
  pile's kind for the thing chosen, as item 442's rule names every kind; a pile is not
  `Objects`, so choosing one never replaces an earlier choice of objects.
- **A separation**, `ValueChoice::PileSeparation { among, pile_count }`: the objects `among` selects as
  the step runs, none a target, each put in exactly one pile (700.3a), any pile possibly empty
  (700.3d), nothing moved (700.3c). Asked as `DecisionKind::SeparateIntoPiles { metadata,
  pile_count, earlier_piles }` a pile at a time, the objects for each pile but the last among
  those not yet in one, any number of them (`ask_separate_into_piles`); the last pile holds the
  rest. Piles are told apart by their objects alone, so with fewer than two objects left every
  answer makes one separation, which goes unasked (`Unasked::OneLegalAnswer`). Each later pile's
  question lists the piles made. Kept as `ChosenValue::PileSeparation`, each pile its objects as the
  existences separated (CR 400.7). Only the resolving spell or ability is left out of what it
  separates, never the permanent whose ability it is. Fewer than two piles errs (CR 700.3's "two
  or more"), and so does a separation drawn at random, which no card prints. Written
  `separate_into_piles(separator, filter, pile_count)`.
- **A pile, or several**, `ValueChoice::Pile { how_many }`: `how_many` of the piles of the latest separation step's answer for
  the player the answer is for, or else of its one answer, where one player separates and another
  chooses (`piles_to_choose_among`; Do or Die's target player chooses among its controller's);
  several answers and none for that player errs. Asked as `DecisionKind::ChoosePile { metadata,
  how_many, earlier_chosen }` over `DecisionOption::Pile` a pile at a time, among the piles not
  yet chosen, each pile by its objects in id order and never by its place, two alike offered
  once (`ask_choose_piles`). A pile at a time, because one question choosing two options would
  offer two empty piles once, and choosing both of them is how two of three piles spare every
  object (review round 1 added the count, on the owner's "a custom card could ask this"). Drawn
  at random over the piles by place, so each pile is as likely as each other (Whims of the Fates'
  rulings). Kept as one `ChosenValue::Objects` under `ChoiceKind::Pile`, the chosen piles'
  objects together in id order, as the note said. Written `choose_one_of_the_piles(chooser)` or
  `choose_piles(chooser, how_many)` (the fixture Two Piles Fall); read as
  `the_chosen_pile()`, the latest pile step's pile, which the registry holds to one answer;
  `in_a_pile_chosen_this_way()`, a filter over every pile chosen; and
  `in_a_pile_not_chosen_this_way()`, "the other pile", a separation's objects in no pile chosen.
- **Drawn at random for each player** (item 452): a step asking players in turn order with
  `AnsweredBy::AtRandom` draws each answer from the game's rng, each that player's (resolution's
  private `AnsweringHow`); the registry's refusal is gone. A pile is the value drawn on a board, the
  only one a card prints; a player or objects drawn for each player resolve by the same arm, and
  a vote drawn at random errs (CR 701.38a). Written `at_random_for_each_player()`, beside
  `at_random_once()` and `you_answering_for_each_opponent()`, one player answering for each
  opponent.
- **A filter naming a resolution's player**: `ObjectFilter::ByController` or `ByOwner` of
  `PlayerRef::NamedBy` is read as the instruction applies ("creatures target player controls"),
  written `controlled_by(that_target(0))`. A target is announced only where a recipient or a
  chooser goes, never from inside a filter (`Effect::for_each_instance`), so Do or Die declares
  its target on the pile step's chooser, "that player", and the separation reads it back; a
  target inside a filter with no later step naming its player is item 454.
- **The cards**: Make an Example (`ncc`, pooled), Do or Die (`inv`) and Whims of the Fates
  (`bng`), two set files new; `ATOM-700.3d-001` authored for an empty pile. On the castable
  list, "Partition Reliquary", a permanent separating its controller's permanents, itself among
  them (Liliana of the Veil's last ability, on a permanent nothing needs to activate), and "Bend
  the Other Pile", Do or Die with Bend or Break's "tap all lands in the other piles".
- **The dev GUI**: a separation's objects light on the board; a pile is a button and lights
  nothing, since a pile of two would read as an attack's pair. `piles.scenario` and two pictures.

Where it differs from the note's words:
- **The note's names, as built**: `ValueChoice::Piles { of, count }` → `PileSeparation { among,
  pile_count }`; `OneOfThePiles` → `Pile`; `ChosenValue::Piles` → `PileSeparation`;
  `ChoiceKind::ChosenPile` → `Pile`, the note's being a role's name (item 448); and
  `SeparateIntoPiles { label, pile }` → `{ metadata, pile_count, earlier_piles }`, the metadata
  every choose question carries since #336 and the piles made in place of the pile's number.
- **The pre-review's changes**: a `ChosenValue::Pile` arm built beside `Objects` went, the note's
  shape restored; "the other pile" was built, which the note promised and the build had left out;
  the bare `at_random()` became `at_random_once()` beside its new twin; and the separation ask's
  `left` became `not_yet_in_a_pile`.
- The copies test in `fuzz_games` counted Soul Wardens dealt from a pool that deals Soul Warden,
  so pooling Make an Example broke it; it requires Menacing Ogre, which the pool never deals.
