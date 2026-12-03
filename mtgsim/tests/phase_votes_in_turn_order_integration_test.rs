//! `votes-in-turn-order` (`choices-architecture.md`), the second of
//! `secret-choices-and-votes`' two: asking in turn order from a player
//! the card names, one player answering for each player, the vote (CR
//! 701.38), and the readers only a vote needs.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

#[path = "support/watching.rs"]
mod watching;
use watching::{Asked, Watching};

use mtgsim::autopilot::mana_window_stop::ManaWindowStop;
use mtgsim::autopilot::random::RandomDecisionProvider;
use mtgsim::cards::authoring::{
    choose_color, choose_objects, choose_word, creature, destroy, each, each_player_starting_with, gain_life,
    choose_player, gets_more_votes, lose_life, non, objects_with_the_most_votes, the_chosen_player, the_number_of_answers, the_word,
    vote_for_a_word, vote_for_an_object, you, you_answering_for_each_player, you_control,
};
use mtgsim::cards::fixtures::{council_out_of_turn, foes_lose_two};
use mtgsim::cards::printings::{
    councils_judgment, druid_of_purification, grizzly_bears, lieutenants_of_the_guard, plea_for_power, truth_or_consequences,
};
use mtgsim::decision::provider::ScriptedDecisionProvider;
use mtgsim::decision::question::{ChoiceMetadata, DecisionContext, DecisionKind, DecisionOption};
use mtgsim::engine::actions::GameAction;
use mtgsim::events::event::GameEvent;
use mtgsim::objects::card_data::{CardData, CardDataBuilder};
use mtgsim::state::game_state::GameState;
use mtgsim::test_support::{
    blue_instant, cast_blue_instant, cast_paying, forest, game_of_seats_at_the_turn_of, put_in_hand, put_on_battlefield,
    put_on_battlefield_this_turn, test_ctx, vanilla_creature, AtEachPrompt,
};
use mtgsim::types::keywords::KeywordFlag;
use mtgsim::types::card_types::CardType;
use mtgsim::types::colors::Color;
use mtgsim::types::effects::{
    AnsweredBy, ChosenHow, CounterType, Effect, EffectRecipient, PlayerGroup, PlayerSet, PlayersInTurnOrder, TargetCount, TurnOrderStart,
};
use mtgsim::types::mana::ManaType;
use mtgsim::types::ids::{ObjectId, PlayerId};

// ---------------------------------------------------------------------------
// The boards' tools
// ---------------------------------------------------------------------------

/// Each question asked, as who was asked and whom the answer is for.
fn asked_and_answering_for(asked: &Asked) -> Vec<(PlayerId, PlayerId)> {
    let metadata_of = |kind: &DecisionKind| match kind {
        DecisionKind::ChooseColor { metadata } | DecisionKind::ChooseWord { metadata } => Some(*metadata),
        _ => None,
    };
    asked.of_options.borrow().iter().filter_map(|(player, kind, _)| Some((*player, metadata_of(kind)?.choosing_for))).collect()
}

/// A script answering `colors` in order, each a color question.
fn answering_colors(colors: &[Color]) -> ScriptedDecisionProvider {
    let answers = ScriptedDecisionProvider::new();
    for color in colors {
        answers.expect_choice(DecisionKind::ChooseColor { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED, 0) }, vec![DecisionOption::Color(*color)]);
    }
    answers
}

/// A script answering `words` in order, each a word question.
fn answering_words(words: &[&'static str]) -> ScriptedDecisionProvider {
    let answers = ScriptedDecisionProvider::new();
    for word in words {
        answers.expect_choice(DecisionKind::ChooseWord { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED, 0) }, vec![DecisionOption::Word(word)]);
    }
    answers
}


fn life_totals(game: &GameState) -> Vec<i64> {
    game.players.iter().map(|player| player.life_total).collect()
}

// ---------------------------------------------------------------------------
// Turn order from a named player
// ---------------------------------------------------------------------------

/// "Starting with you, each player chooses": cast on another player's turn,
/// the asking begins with its controller and goes on in turn order, never with
/// the active player first; each answer is for the player asked.
#[test]
fn starting_with_you_asks_you_first_on_another_players_turn() {
    let mut game = game_of_seats_at_the_turn_of(4, 2);
    let card = blue_instant("Colors From You", "Starting with you, each player chooses a color.", choose_color(each_player_starting_with(you())));
    cast_blue_instant(&mut game, card, ScriptedDecisionProvider::new());

    let (seat, asked) = Watching::new(answering_colors(&[Color::Red, Color::Blue, Color::Green, Color::White]));
    game.resolve_top_of_stack(&seat).expect("it resolves");
    assert_eq!(asked_and_answering_for(&asked), [(0, 0), (1, 1), (2, 2), (3, 3)], "from its controller, in turn order");
}

/// A group without the starting player begins with the next player after
/// them who is in it: each opponent, starting with you, on player 2's turn
/// asks players 1, 2 and 3.
#[test]
fn starting_from_a_player_outside_its_group_asks_the_next_one_in_it_first() {
    let mut game = game_of_seats_at_the_turn_of(4, 2);
    let in_turn_order =
        PlayersInTurnOrder { players: PlayerGroup::set(PlayerSet::Opponents), starting_with: TurnOrderStart::Named(you()), is_a_vote: false };
    let each_opponent_from_you = ChosenHow { in_turn_order: Some(in_turn_order), answered_by: AnsweredBy::EachPlayerForThemselves };
    let card = blue_instant("Colors After You", "Starting with you, each opponent chooses a color.", choose_color(each_opponent_from_you));
    cast_blue_instant(&mut game, card, ScriptedDecisionProvider::new());

    let (seat, asked) = Watching::new(answering_colors(&[Color::Red, Color::Blue, Color::Green]));
    game.resolve_top_of_stack(&seat).expect("it resolves");
    let players: Vec<PlayerId> = asked_and_answering_for(&asked).into_iter().map(|(player, _)| player).collect();
    assert_eq!(players, [1, 2, 3]);
}

// ---------------------------------------------------------------------------
// One player answering for each
// ---------------------------------------------------------------------------

/// "For each player, choose friend or foe": its controller is asked once for
/// each player, from the active player in turn order, and each question says
/// whom its answer is for; "each foe" reads the players answered for, not the
/// one who answered.
#[test]
fn one_player_answers_for_each_player_and_each_answer_is_that_players() {
    let mut game = game_of_seats_at_the_turn_of(3, 1);
    cast_blue_instant(&mut game, foes_lose_two(), ScriptedDecisionProvider::new());

    let (seat, asked) = Watching::new(answering_words(&["foe", "friend", "foe"]));
    game.resolve_top_of_stack(&seat).expect("it resolves");
    assert_eq!(asked_and_answering_for(&asked), [(0, 1), (0, 2), (0, 0)], "its controller, for each player from the active one");
    assert_eq!(life_totals(&game), [18, 18, 20], "players 1 and 0 are foes");
}

/// The question's words say whom the answer is for where that is not the
/// player asked, and say nothing more where it is.
#[test]
fn a_question_answered_for_another_player_says_so() {
    let mut game = game_of_seats_at_the_turn_of(3, 1);
    cast_blue_instant(&mut game, foes_lose_two(), ScriptedDecisionProvider::new());
    let (seat, asked) = Watching::new(answering_words(&["foe", "friend", "foe"]));
    game.resolve_top_of_stack(&seat).expect("it resolves");

    let words: Vec<String> =
        asked.of_options.borrow().iter().map(|(player, kind, _)| mtgsim::words::display::question(&game, kind, *player)).collect();
    assert!(words[0].ends_with(", answering for Player 1"), "{}", words[0]);
    assert!(words[1].ends_with(", answering for Player 2"), "{}", words[1]);
    assert!(!words[2].contains("answering for"), "its own answer: {}", words[2]);
}

/// A choice of objects is asked as a question that cannot say whom its
/// answer is for, so one player choosing objects for each player is refused
/// as the step resolves, loudly.
#[test]
fn objects_chosen_by_one_player_for_each_are_refused() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    let card = blue_instant(
        "Creatures For Each",
        "For each player, choose a creature.",
        choose_objects(you_answering_for_each_player(), creature(), TargetCount::Exactly(1)),
    );
    cast_blue_instant(&mut game, card, ScriptedDecisionProvider::new());
    let refused = game.resolve_top_of_stack(&ScriptedDecisionProvider::new()).expect_err("not built");
    assert!(refused.contains("whom each answer is for"), "{refused}");
}

// ---------------------------------------------------------------------------
// The vote
// ---------------------------------------------------------------------------

/// Each vote asked: who was asked, and among what.
fn votes(asked: &Asked) -> Vec<(PlayerId, Vec<DecisionOption>)> {
    let of_options = asked.of_options.borrow();
    let votes = of_options.iter().filter(|(_, kind, _)| matches!(kind, DecisionKind::Vote { .. }));
    votes.map(|(player, _, options)| (*player, options.clone())).collect()
}

/// A script casting each of `voted_for` as a vote, in order.
fn voting_for(voted_for: &[DecisionOption]) -> ScriptedDecisionProvider {
    let answers = ScriptedDecisionProvider::new();
    for option in voted_for {
        let vote = DecisionKind::Vote { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED, 0), vote_count: 1 };
        answers.expect_choice(vote, vec![option.clone()]);
    }
    answers
}

/// A script casting `words` as votes, in order.
fn voting_words(words: &[&'static str]) -> ScriptedDecisionProvider {
    voting_for(&words.iter().map(|word| DecisionOption::Word(word)).collect::<Vec<_>>())
}

// COVERS: ATOM-701.38a-001
//
/// Cast from a hand on player 1's turn, "starting with you, each player
/// votes for time or knowledge" asks its controller first and the rest in
/// turn order, never the active player first: each player once, as a vote,
/// offered both words, with one to pick and none to decline.
#[test]
fn a_vote_cast_off_its_controllers_turn_starts_from_them() {
    let mut game = game_of_seats_at_the_turn_of(4, 1);
    cast_blue_instant(&mut game, council_out_of_turn(), ScriptedDecisionProvider::new());

    let (seat, asked) = Watching::new(voting_words(&["time", "knowledge", "knowledge", "time"]));
    game.resolve_top_of_stack(&seat).expect("it resolves");
    let both = || vec![DecisionOption::Word("time"), DecisionOption::Word("knowledge")];
    assert_eq!(votes(&asked), [(0, both()), (1, both()), (2, both()), (3, both())], "from its controller, in turn order");
    assert_eq!(*asked.picks_allowed.borrow(), [(1, 1); 4], "one vote each, and none declined");
}

/// A vote starts from any player its card names, since its start is the
/// turn order's and not the vote's: "choose an opponent; starting with that
/// player", cast on player 0's turn at four seats choosing player 2, asks
/// players 2, 3, 0 and 1, each a vote.
#[test]
fn a_vote_starts_from_any_player_its_card_names() {
    let mut game = game_of_seats_at_the_turn_of(4, 0);
    let card = blue_instant(
        "Council From an Opponent",
        "Choose an opponent. Starting with that player, each player votes for time or knowledge.",
        Effect::Sequence(vec![
            choose_player(you(), PlayerSet::Opponents),
            vote_for_a_word(each_player_starting_with(the_chosen_player()), &["time", "knowledge"]),
        ]),
    );
    cast_blue_instant(&mut game, card, ScriptedDecisionProvider::new());

    let answers = ScriptedDecisionProvider::new();
    answers.expect_choice(DecisionKind::ChoosePlayer { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED, 0) }, vec![DecisionOption::Player(2)]);
    for word in ["time", "knowledge", "knowledge", "time"] {
        let vote = DecisionKind::Vote { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED, 0), vote_count: 1 };
        answers.expect_choice(vote, vec![DecisionOption::Word(word)]);
    }
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("it resolves");
    let voters: Vec<PlayerId> = votes(&asked).into_iter().map(|(voter, _)| voter).collect();
    assert_eq!(voters, [2, 3, 0, 1], "from the chosen opponent, in turn order");
}

/// A vote for a color (Council Guardian's) is asked as a vote or not at
/// all, never as a plain choice of a color, which a card that reads voting
/// would not see (CR 701.38c). Unbuilt, it errs as it resolves before
/// anyone is asked; built, each voter is asked a vote. Either holds here.
#[test]
fn a_vote_for_a_color_is_asked_as_a_vote_or_not_at_all() {
    let as_a_vote =
        |how: ChosenHow| ChosenHow { in_turn_order: how.in_turn_order.map(|players| PlayersInTurnOrder { is_a_vote: true, ..players }), ..how };
    let color_vote = blue_instant("Color Vote", "Starting with you, each player votes for a color.", choose_color(as_a_vote(each_player_starting_with(you()))));
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    cast_blue_instant(&mut game, color_vote, ScriptedDecisionProvider::new());
    let (seat, asked) = Watching::new(RandomDecisionProvider::seeded(0));
    let resolved = game.resolve_top_of_stack(&seat);
    let kinds: Vec<DecisionKind> = asked.of_options.borrow().iter().map(|(_, kind, _)| kind.clone()).collect();
    assert!(kinds.iter().all(|kind| matches!(kind, DecisionKind::Vote { .. })), "only votes are asked: {kinds:?}");
    assert!(resolved.is_ok() || kinds.is_empty(), "erring, it asks nobody: {resolved:?}");
}

/// A vote for a word not voted for before offers each voter only the words
/// the earlier voters left: the third has one left and is not asked, and
/// the fourth has none and casts no vote.
#[test]
fn a_vote_past_earlier_votes_offers_only_the_words_left() {
    let excluding_vote = blue_instant(
        "Vote Past Earlier Votes",
        "Starting with you, each player votes for time, knowledge or money that hasn't been voted for.",
        vote_for_a_word(each_player_starting_with(you()), &["time", "knowledge", "money"]).excluding_previous_choices(),
    );
    let mut game = game_of_seats_at_the_turn_of(4, 0);
    cast_blue_instant(&mut game, excluding_vote, ScriptedDecisionProvider::new());
    let (seat, asked) = Watching::new(voting_for(&[DecisionOption::Word("knowledge"), DecisionOption::Word("money")]));
    game.resolve_top_of_stack(&seat).expect("it resolves");
    let words = |words: &[&'static str]| words.iter().map(|word| DecisionOption::Word(word)).collect::<Vec<_>>();
    assert_eq!(votes(&asked), [(0, words(&["time", "knowledge", "money"])), (1, words(&["time", "money"]))]);
}

/// A vote for an object not voted for before: the second voter has one
/// creature left and votes for it unasked, so the two creatures tie for
/// the most votes and both are destroyed.
#[test]
fn a_vote_past_earlier_votes_offers_only_the_objects_left() {
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    let [first, second] = [1, 2].map(|player| put_on_battlefield(&mut game, grizzly_bears(), player));
    let card = blue_instant(
        "Creatures Voted For Once",
        "Starting with you, each player votes for a creature you don't control that hasn't been voted for. Destroy each creature with \
         the most votes or tied for most votes.",
        Effect::Sequence(vec![
            vote_for_an_object(each_player_starting_with(you()), creature().and(non(you_control()))).excluding_previous_choices(),
            destroy(each(creature().and(objects_with_the_most_votes()))),
        ]),
    );
    cast_blue_instant(&mut game, card, ScriptedDecisionProvider::new());
    let (seat, asked) = Watching::new(voting_for(&[DecisionOption::Object(first)]));
    game.resolve_top_of_stack(&seat).expect("it resolves");
    assert_eq!(votes(&asked), [(0, vec![DecisionOption::Object(first), DecisionOption::Object(second)])], "only the first voter has a choice");
    let on_the_battlefield = |id: ObjectId| game.battlefield.contains_key(&id);
    assert_eq!([first, second].map(on_the_battlefield), [false, false]);
}

// COVERS-PARTIAL: ATOM-701.38c-001
// COVERS-PARTIAL: ATOM-701.38c-002
//
/// A choice that never says "vote" is no vote: each player is asked for a
/// word and nobody votes, so what reads only a vote (an additional vote, a
/// trigger on players finishing voting) has nothing to read.
#[test]
fn a_choice_that_never_says_vote_asks_no_vote() {
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    let card = blue_instant(
        "Words From You",
        "Starting with you, each player chooses time or knowledge.",
        choose_word(each_player_starting_with(you()), &["time", "knowledge"]),
    );
    cast_blue_instant(&mut game, card, ScriptedDecisionProvider::new());

    let (seat, asked) = Watching::new(answering_words(&["time", "time", "knowledge"]));
    game.resolve_top_of_stack(&seat).expect("it resolves");
    assert!(votes(&asked).is_empty(), "no vote");
    assert_eq!(asked_and_answering_for(&asked), [(0, 0), (1, 1), (2, 2)], "a word from each player");
}

/// A vote for an object offers each voter the objects its filter describes
/// as its controller reads it, so "you don't control" is the caster's for
/// every voter and an opponent may vote for their own creature.
#[test]
fn a_vote_for_an_object_offers_what_its_controller_reads() {
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    let own = put_on_battlefield(&mut game, grizzly_bears(), 0);
    let first = put_on_battlefield(&mut game, grizzly_bears(), 1);
    let second = put_on_battlefield(&mut game, grizzly_bears(), 2);
    let card = blue_instant(
        "Creatures Voted For",
        "Starting with you, each player votes for a creature you don't control.",
        vote_for_an_object(each_player_starting_with(you()), creature().and(non(you_control()))),
    );
    cast_blue_instant(&mut game, card, ScriptedDecisionProvider::new());

    let (seat, asked) = Watching::new(RandomDecisionProvider::seeded(0));
    game.resolve_top_of_stack(&seat).expect("it resolves");
    let offered = || vec![DecisionOption::Object(first), DecisionOption::Object(second)];
    assert_eq!(votes(&asked), [(0, offered()), (1, offered()), (2, offered())], "never {own:?}, the caster's own");
}

// ---------------------------------------------------------------------------
// What reads a vote
// ---------------------------------------------------------------------------

/// "Starting with you, each player votes for time or knowledge", then `after`.
fn time_or_knowledge_then(name: &str, text: &'static str, after: Vec<Effect>) -> Arc<CardData> {
    let mut steps = vec![vote_for_a_word(each_player_starting_with(you()), &["time", "knowledge"])];
    steps.extend(after);
    blue_instant(name, text, Effect::Sequence(steps))
}

/// "You gain 1 life for each knowledge vote": the count is of the votes
/// that are the word, whoever cast them.
#[test]
fn the_number_of_answers_counts_each_vote_for_the_word() {
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    let card = time_or_knowledge_then(
        "Knowledge Counted",
        "Starting with you, each player votes for time or knowledge. You gain 1 life for each knowledge vote.",
        vec![gain_life(you(), the_number_of_answers(the_word("knowledge")))],
    );
    cast_blue_instant(&mut game, card, ScriptedDecisionProvider::new());
    game.resolve_top_of_stack(&voting_words(&["time", "knowledge", "knowledge"])).expect("it resolves");
    assert_eq!(life_totals(&game), [22, 20, 20]);
}

/// "If time gets more votes, you gain 3 life. If knowledge gets more votes,
/// you lose 3 life": two votes each is a tie, which no word gets more votes
/// in, and three to one is time's.
#[test]
fn a_word_gets_more_votes_than_each_other_and_a_tie_is_no_words() {
    let gain_or_lose = || {
        time_or_knowledge_then(
            "Time Against Knowledge",
            "Starting with you, each player votes for time or knowledge. If time gets more votes, you gain 3 life. If knowledge \
             gets more votes, you lose 3 life.",
            vec![
                Effect::Conditional(gets_more_votes("time"), Box::new(gain_life(you(), 3))),
                Effect::Conditional(gets_more_votes("knowledge"), Box::new(lose_life(you(), 3))),
            ],
        )
    };
    let mut game = game_of_seats_at_the_turn_of(4, 0);
    cast_blue_instant(&mut game, gain_or_lose(), ScriptedDecisionProvider::new());
    game.resolve_top_of_stack(&voting_words(&["time", "knowledge", "knowledge", "time"])).expect("it resolves");
    assert_eq!(game.players[0].life_total, 20, "tied, two votes each");

    cast_blue_instant(&mut game, gain_or_lose(), ScriptedDecisionProvider::new());
    game.resolve_top_of_stack(&voting_words(&["time", "knowledge", "time", "time"])).expect("it resolves");
    assert_eq!(game.players[0].life_total, 23, "time, three votes to one");
}

/// "Destroy each creature with the most votes or tied for most votes": the
/// two creatures with two votes each are destroyed, and the one with a
/// single vote stays.
#[test]
fn every_object_tied_for_the_most_votes_has_the_most() {
    let mut game = game_of_seats_at_the_turn_of(5, 0);
    let [first, second, third] = [1, 2, 3].map(|player| put_on_battlefield(&mut game, grizzly_bears(), player));
    let card = blue_instant(
        "Creatures Judged",
        "Starting with you, each player votes for a creature you don't control. Destroy each creature with the most votes or tied for \
         most votes.",
        Effect::Sequence(vec![
            vote_for_an_object(each_player_starting_with(you()), creature().and(non(you_control()))),
            destroy(each(creature().and(objects_with_the_most_votes()))),
        ]),
    );
    cast_blue_instant(&mut game, card, ScriptedDecisionProvider::new());

    let answers = voting_for(&[first, second, first, second, third].map(DecisionOption::Object));
    game.resolve_top_of_stack(&answers).expect("it resolves");
    let on_the_battlefield = |id: ObjectId| game.battlefield.contains_key(&id);
    assert_eq!([first, second, third].map(on_the_battlefield), [false, false, true]);
}

/// A player who may choose and chooses nothing tallies for no object: one
/// creature chosen once is the most chosen however many chose nothing, and
/// with nothing chosen nothing is.
#[test]
fn a_player_who_chose_nothing_tallies_for_no_object() {
    for (each_chooses, destroyed) in [([false, true, false, false], [true, false]), ([false; 4], [false, false])] {
        let mut game = game_of_seats_at_the_turn_of(4, 0);
        let [chosen, unchosen] = [1, 2].map(|player| put_on_battlefield(&mut game, grizzly_bears(), player));
        let card = blue_instant(
            "Creatures Most Chosen",
            "Starting with you, each player may choose a creature you don't control. Destroy each creature chosen most often or tied.",
            Effect::Sequence(vec![
                choose_objects(each_player_starting_with(you()), creature().and(non(you_control())), TargetCount::UpTo(1)),
                destroy(each(creature().and(objects_with_the_most_votes()))),
            ]),
        );
        cast_blue_instant(&mut game, card, ScriptedDecisionProvider::new());

        let answers = ScriptedDecisionProvider::new();
        for chooses in each_chooses {
            let picked = if chooses { vec![DecisionOption::Object(chosen)] } else { vec![] };
            answers.expect_choice(DecisionKind::SelectRecipients { recipient: EffectRecipient::Implicit, spell_id: ObjectId::UNASSIGNED }, picked);
        }
        game.resolve_top_of_stack(&answers).expect("it resolves");
        assert_eq!([chosen, unchosen].map(|id| !game.battlefield.contains_key(&id)), destroyed, "chosen: {each_chooses:?}");
    }
}

// ---------------------------------------------------------------------------
// The cards
// ---------------------------------------------------------------------------

/// The kind of each question asked, in order.
fn kinds_asked(asked: &Asked) -> Vec<&'static str> {
    asked.of_options.borrow().iter().map(|(_, kind, _)| kind.as_str()).collect()
}

/// `card` cast from player 0's hand from exactly `pool`, watched: what
/// casting it asked.
fn cast_watched(game: &mut GameState, card: Arc<CardData>, pool: &[(ManaType, u64)]) -> Rc<Asked> {
    let id = put_in_hand(game, card, 0);
    for (mana, amount) in pool {
        game.players[0].mana_pool.add(*mana, *amount);
    }
    let (seat, asked) = Watching::new(ScriptedDecisionProvider::new());
    game.cast_spell(0, id, &ManaWindowStop::new(seat)).expect("castable from exactly its cost");
    asked
}

// RULING: Council's Judgment #1 - "Because the votes are cast in turn order,
//   each player will know the votes of players who voted beforehand."
// RULING: Council's Judgment #2 - "Each player must vote for one of the
//   candidate permanents. They can't abstain."
// COVERS: ATOM-701.38b-001
//
/// Cast from a hand at three seats: each player, from its controller in turn
/// order, each vote kept before the next is asked, is offered the two
/// nonland permanents its controller doesn't control and never its own, one
/// vote each and none declined, so player 1 may vote for their own. The
/// permanent with two votes is exiled, and the one with a single vote stays.
#[test]
fn councils_judgment_exiles_the_permanent_with_the_most_votes() {
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    let own = put_on_battlefield(&mut game, grizzly_bears(), 0);
    let first = put_on_battlefield(&mut game, grizzly_bears(), 1);
    let second = put_on_battlefield(&mut game, grizzly_bears(), 2);
    put_on_battlefield(&mut game, forest(), 1);
    cast_paying(&mut game, councils_judgment(), &[(ManaType::White, 3)]);

    let (seat, asked) = Watching::new(voting_for(&[first, second, second].map(DecisionOption::Object)));
    game.resolve_top_of_stack(&seat).expect("it resolves");
    let offered = || vec![DecisionOption::Object(first), DecisionOption::Object(second)];
    assert_eq!(votes(&asked), [(0, offered()), (1, offered()), (2, offered())], "never its controller's own, nor a land");
    assert_eq!(*asked.picks_allowed.borrow(), [(1, 1); 3], "one vote each, and none declined");
    assert_eq!([own, first, second].map(|id| game.battlefield.contains_key(&id)), [true, true, false]);
}

// RULING: Council's Judgment #3 - "No player votes until the spell or
//   ability resolves. Any responses to that spell or ability must be made
//   without knowing the outcome of the vote."
// RULING: Council's Judgment #4 - "None of the candidate permanents are
//   targeted. Players may vote for a permanent with protection from white,
//   for example."
// RULING: Council's Judgment #5 - "Players can't do anything after they
//   finishing voting but before the "winning" permanent or permanents are
//   exiled."
//
/// Casting it asks nothing, a target least of all, so a response is made
/// with no vote cast. Resolving it asks the votes and nothing else, and the
/// exile follows the last vote with no question between. The creature voted
/// for has hexproof, which keeps nothing from a vote, since no candidate is
/// a target; protection from white is not checked anywhere yet, so hexproof
/// stands in for it.
#[test]
fn councils_judgment_votes_only_as_it_resolves() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    let voted_for = put_on_battlefield(&mut game, vanilla_creature(2, 2, &[KeywordFlag::Hexproof]), 1);
    let other = put_on_battlefield(&mut game, grizzly_bears(), 1);
    let casting = cast_watched(&mut game, councils_judgment(), &[(ManaType::White, 3)]);
    assert!(kinds_asked(&casting).is_empty(), "nothing is asked as it is cast: {:?}", kinds_asked(&casting));

    let (seat, asked) = Watching::new(voting_for(&[voted_for, voted_for].map(DecisionOption::Object)));
    game.resolve_top_of_stack(&seat).expect("it resolves");
    assert_eq!(kinds_asked(&asked), ["Vote", "Vote"], "the votes and nothing else");
    assert_eq!([voted_for, other].map(|id| game.battlefield.contains_key(&id)), [false, true]);
}

// RULING: Council's Judgment #6 - "In the unusual case that no permanents
//   have any votes, nothing is exiled."
//
/// With no nonland permanent its controller doesn't control, nobody votes and
/// nothing is exiled: not its controller's creature, nor an opponent's land.
#[test]
fn councils_judgment_with_nothing_to_vote_for_exiles_nothing() {
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    let own = put_on_battlefield(&mut game, grizzly_bears(), 0);
    let land = put_on_battlefield(&mut game, forest(), 1);
    cast_paying(&mut game, councils_judgment(), &[(ManaType::White, 3)]);

    let (seat, asked) = Watching::new(ScriptedDecisionProvider::new());
    game.resolve_top_of_stack(&seat).expect("it resolves");
    assert!(votes(&asked).is_empty(), "no vote");
    assert!(game.battlefield.contains_key(&own) && game.battlefield.contains_key(&land));
}

/// What player 0 had when player 2 was asked to vote: cards in hand, and
/// extra turns to take.
type AtTheLastVote = Rc<Cell<Option<(usize, usize)>>>;

/// Plea for Power cast from a hand at three seats and resolved with `words`,
/// noting what player 0 had when player 2 was asked.
fn plea_for_power_voted(words: &[&'static str]) -> (GameState, Rc<Asked>, AtTheLastVote) {
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    let casting = cast_watched(&mut game, plea_for_power(), &[(ManaType::Blue, 4)]);
    assert!(kinds_asked(&casting).is_empty(), "nothing is asked as it is cast");

    let at_the_last_vote: AtTheLastVote = Rc::default();
    let noted = Rc::clone(&at_the_last_vote);
    let note_the_last_voters_board = move |game: &GameState, context: &DecisionContext| {
        if let DecisionKind::Vote { metadata, .. } = &context.kind
            && metadata.choosing_for == 2
        {
            noted.set(Some((game.players[0].hand.len(), game.turn_queue.len())));
        }
    };
    let (seat, asked) = Watching::new(AtEachPrompt::new(voting_words(words), note_the_last_voters_board));
    game.resolve_top_of_stack(&seat).expect("it resolves");
    (game, asked, at_the_last_vote)
}

// RULING: Plea for Power #1 - "Because the votes are cast in turn order,
//   each player will know the votes of players who voted beforehand."
// RULING: Plea for Power #2 - "You must vote for one of the available
//   options. You can't abstain."
// RULING: Plea for Power #3 - "No player votes until the spell or ability
//   resolves. Any responses to that spell or ability must be made without
//   knowing the outcome of the vote."
// RULING: Plea for Power #4 - "Players can't do anything after they finish
//   voting but before the spell or ability that included the vote finishes
//   resolving."
// COVERS: ATOM-701.38a-002
//
/// Cast from a hand at three seats, which asks nothing: two votes for time
/// do not end the vote. Player 2 is still asked, one vote and none declined,
/// with nothing drawn and no turn added yet; and whichever word they vote
/// for, time gets more votes, so its controller takes an extra turn after
/// this one and draws nothing. Resolving it asks the votes and nothing else.
#[test]
fn plea_for_power_counts_the_vote_after_its_last_voter() {
    for last in ["knowledge", "time"] {
        let (game, asked, at_the_last_vote) = plea_for_power_voted(&["time", "time", last]);
        let hand = 0;
        assert_eq!(at_the_last_vote.get(), Some((hand, 0)), "nothing drawn and no turn added before player 2 votes {last}");
        assert_eq!(votes(&asked).iter().map(|(player, _)| *player).collect::<Vec<_>>(), [0, 1, 2], "player 2 still asked");
        assert_eq!(*asked.picks_allowed.borrow(), [(1, 1); 3], "one vote each, and none declined");
        assert_eq!(kinds_asked(&asked), ["Vote"; 3], "the votes and nothing else");
        assert_eq!((game.players[0].hand.len(), game.turn_queue.len()), (hand, 1), "time, after player 2 votes {last}");
    }
}

// RULING: Plea for Power #5 - "The phrase "the vote is tied" refers only to
//   when there is more than one choice that received the most votes. ..."
//
/// One vote each is a tie, more than one word with the most: its controller
/// draws three cards and takes no extra turn. Knowledge with more votes
/// draws them too.
#[test]
fn plea_for_power_draws_three_on_a_tie_or_more_knowledge() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    cast_paying(&mut game, plea_for_power(), &[(ManaType::Blue, 4)]);
    game.resolve_top_of_stack(&voting_words(&["time", "knowledge"])).expect("it resolves");
    assert_eq!((game.players[0].hand.len(), game.turn_queue.len()), (3, 0), "tied, one vote each");

    let (game, _, _) = plea_for_power_voted(&["knowledge", "time", "knowledge"]);
    assert_eq!((game.players[0].hand.len(), game.turn_queue.len()), (3, 0), "knowledge, two votes to one");
}

/// Lieutenants of the Guard cast from a hand and entered under player 0, and
/// its trigger placed: the creature, and what casting it asked.
fn lieutenants_entered(game: &mut GameState) -> (ObjectId, Rc<Asked>) {
    let asked = cast_watched(game, lieutenants_of_the_guard(), &[(ManaType::White, 5)]);
    let lieutenants = *game.stack.last().expect("on the stack");
    game.resolve_top_of_stack(&ScriptedDecisionProvider::new()).expect("it resolves and enters");
    game.place_pending_triggers(&ScriptedDecisionProvider::new()).expect("its trigger is placed");
    (lieutenants, asked)
}

/// Player 0's tokens on the battlefield, each a Soldier Lieutenants of the
/// Guard made.
fn soldiers(game: &GameState) -> usize {
    game.battlefield.keys().filter(|id| game.objects[id].is_token && game.objects[id].owner == 0).count()
}

// RULING: Lieutenants of the Guard #1 - "Unlike the will of the council
//   cards from the original Conspiracy set, where a majority of votes
//   determined what happened, each vote made for a council's dilemma card
//   adds to the ultimate effect."
// RULING: Lieutenants of the Guard #2 - "The effects of each council's
//   dilemma ability happen in the stated order. First the vote occurs, then
//   the first effect, and finally the second effect."
// RULING: Lieutenants of the Guard #3 - "Because the votes are made in turn
//   order, each player will know the votes of players who voted beforehand."
// RULING: Lieutenants of the Guard #4 - "You must vote for one of the
//   available options. You can't abstain."
// RULING: Lieutenants of the Guard #6 - "No player votes until the spell or
//   ability resolves. Any responses to that spell or ability must be made
//   without knowing the outcome of the vote."
// RULING: Lieutenants of the Guard #7 - "Players can't do anything between
//   voting and finishing the resolution of the spell or ability that
//   included the vote."
// COVERS: ATOM-701.38b-002
//
/// Cast from a hand at four seats, casting it and placing its trigger ask
/// nothing. Its trigger asks each player in turn order from its controller,
/// one vote each and nothing else, and every vote counts: two for strength
/// are two +1/+1 counters, and two for numbers two Soldier tokens, the
/// counters put on before the first token is made.
#[test]
fn lieutenants_of_the_guard_counts_each_vote_for_each_word() {
    let mut game = game_of_seats_at_the_turn_of(4, 0);
    let (lieutenants, casting) = lieutenants_entered(&mut game);
    assert!(kinds_asked(&casting).is_empty(), "nothing is asked as it is cast");
    game.record_events();

    let (seat, asked) = Watching::new(voting_words(&["strength", "numbers", "numbers", "strength"]));
    game.resolve_top_of_stack(&seat).expect("the trigger resolves");
    assert_eq!(votes(&asked).iter().map(|(player, _)| *player).collect::<Vec<_>>(), [0, 1, 2, 3]);
    assert_eq!(*asked.picks_allowed.borrow(), [(1, 1); 4], "one vote each, and none declined");
    assert_eq!(kinds_asked(&asked), ["Vote"; 4], "the votes and nothing else");
    assert_eq!(game.battlefield[&lieutenants].counter_count(CounterType::PlusOnePlusOne), 2);
    assert_eq!(soldiers(&game), 2);
    let events = game.recorded_events();
    let first = |what: fn(&GameEvent) -> bool| events.records().iter().position(|record| what(&record.event));
    let counters = first(|event| matches!(event, GameEvent::CountersPutOn { .. }));
    let token = first(|event| matches!(event, GameEvent::TokenCreated { .. }));
    assert!(counters.is_some() && counters < token, "the counters, then the tokens");
}

// RULING: Lieutenants of the Guard #5 - "If a creature with an
//   enters-the-battlefield council's dilemma ability leaves the battlefield
//   before that ability resolves, players can still vote for any option
//   that would put +1/+1 counters on that creature, even though—or perhaps
//   especially because—those votes won't generate an effect."
//
/// Destroyed with its trigger on the stack, it is still voted on: strength
/// is offered to every player and puts no counter anywhere, and numbers
/// still makes its token.
#[test]
fn lieutenants_of_the_guard_gone_is_still_voted_on() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    let (lieutenants, _) = lieutenants_entered(&mut game);
    game.execute_action(GameAction::Destroy { object: lieutenants, cant_be_regenerated: false }, &test_ctx()).expect("it is destroyed");
    game.record_events();

    let (seat, asked) = Watching::new(voting_words(&["strength", "numbers"]));
    game.resolve_top_of_stack(&seat).expect("the trigger resolves");
    let both = || vec![DecisionOption::Word("strength"), DecisionOption::Word("numbers")];
    assert_eq!(votes(&asked), [(0, both()), (1, both())], "strength still offered");
    let counters_put = game.recorded_events().records().iter().filter(|record| matches!(record.event, GameEvent::CountersPutOn { .. })).count();
    assert_eq!(counters_put, 0, "strength's vote puts no counter on anything, the card in the graveyard included");
    assert_eq!(soldiers(&game), 1, "numbers' token");
}

/// Entered under player 2 on player 1's turn at four seats, its vote
/// starts from its controller and goes on in turn order from that seat,
/// wrapping past the last: players 2, 3, 0 and 1, never the active player
/// first (CR 701.38a). A printed vote, put onto the battlefield on another
/// player's turn.
#[test]
fn lieutenants_of_the_guard_entering_on_another_players_turn_votes_from_its_controller() {
    let mut game = game_of_seats_at_the_turn_of(4, 1);
    let lieutenants = put_on_battlefield_this_turn(&mut game, lieutenants_of_the_guard(), 2);
    game.place_pending_triggers(&ScriptedDecisionProvider::new()).expect("its trigger is placed");
    let (seat, asked) = Watching::new(voting_words(&["strength", "strength", "numbers", "numbers"]));
    game.resolve_top_of_stack(&seat).expect("the trigger resolves");
    assert_eq!(votes(&asked).iter().map(|(player, _)| *player).collect::<Vec<_>>(), [2, 3, 0, 1], "from its controller's seat");
    assert_eq!(game.battlefield[&lieutenants].counter_count(CounterType::PlusOnePlusOne), 2);
}

/// The two secret votes, revealed, and each word's votes counted: player 0
/// draws one card for its one truth vote, and one opponent, drawn at
/// random, is dealt 3 damage for each of the two consequences votes. Cast
/// from a hand on its controller's turn, the vote starts from the active
/// player, as the card names no one to start with.
#[test]
fn truth_or_consequences_counts_each_secret_vote() {
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    game.record_events();
    let casting = cast_watched(&mut game, truth_or_consequences(), &[(ManaType::Blue, 1), (ManaType::Red, 1), (ManaType::Colorless, 2)]);
    assert!(kinds_asked(&casting).is_empty(), "nothing is asked as it is cast");

    let (seat, asked) = Watching::new(voting_words(&["truth", "consequences", "consequences"]));
    game.resolve_top_of_stack(&seat).expect("it resolves");
    let secretly: Vec<(PlayerId, bool)> = asked
        .of_options
        .borrow()
        .iter()
        .filter_map(|(player, kind, _)| match kind {
            DecisionKind::Vote { metadata, .. } => Some((*player, metadata.is_secret)),
            _ => None,
        })
        .collect();
    assert_eq!(secretly, [(0, true), (1, true), (2, true)], "secret votes, from the active player");
    let revealed = game.recorded_events().records().iter().filter(|record| matches!(record.event, GameEvent::ChoicesRevealed { .. })).count();
    assert_eq!(revealed, 1, "then revealed");
    assert_eq!(game.players[0].hand.len(), 1, "one truth vote");
    let mut damage_taken: Vec<i64> = life_totals(&game).iter().map(|life| 20 - life).collect();
    damage_taken[1..].sort_unstable();
    assert_eq!(damage_taken, [0, 0, 6], "6 to one opponent, two consequences votes");
}

// RULING: Druid of Purification #1 - "Players make their choices in turn
//   order and get to know what choices were made before theirs. They may
//   choose an artifact or an enchantment that was already chosen by another
//   player. Once all players have made their choices, the permanents are
//   destroyed simultaneously."
//
/// Cast from a hand at four seats: its trigger targets nothing, so nothing
/// is asked as it is put on the stack (CR 603.3d), and as it resolves each
/// player in turn order from its controller may choose an artifact or
/// enchantment its controller doesn't control, and is offered one already
/// chosen. Players 0 and 1 choose the same artifact, player 2 an
/// enchantment and player 3 nothing; once all have chosen, the two are
/// destroyed at once, in one batch, and the artifact no one chose stays.
#[test]
fn druid_of_purification_destroys_each_permanent_chosen_this_way() {
    let mut game = game_of_seats_at_the_turn_of(4, 0);
    let permanent = |name: &str, card_type: CardType| CardDataBuilder::new(name).card_type(card_type).build();
    let own = put_on_battlefield(&mut game, permanent("My Artifact", CardType::Artifact), 0);
    let artifact = put_on_battlefield(&mut game, permanent("Player 1's Artifact", CardType::Artifact), 1);
    let enchantment = put_on_battlefield(&mut game, permanent("Player 2's Enchantment", CardType::Enchantment), 2);
    let unchosen = put_on_battlefield(&mut game, permanent("Player 3's Artifact", CardType::Artifact), 3);
    cast_paying(&mut game, druid_of_purification(), &[(ManaType::Green, 4)]);
    game.resolve_top_of_stack(&ScriptedDecisionProvider::new()).expect("it resolves and enters");
    let (placing, asked_as_placed) = Watching::new(ScriptedDecisionProvider::new());
    game.place_pending_triggers(&placing).expect("its trigger is placed");
    assert!(asked_as_placed.of_options.borrow().is_empty(), "no target is announced: the choices are made as it resolves");
    game.record_events();

    let answers = ScriptedDecisionProvider::new();
    let choosing = [vec![DecisionOption::Object(artifact)], vec![DecisionOption::Object(artifact)], vec![DecisionOption::Object(enchantment)], vec![]];
    for chosen in choosing {
        answers.expect_choice(DecisionKind::SelectRecipients { recipient: EffectRecipient::Implicit, spell_id: ObjectId::UNASSIGNED }, chosen);
    }
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("the trigger resolves");
    let offered: Vec<(PlayerId, Vec<DecisionOption>)> = asked.of_options.borrow().iter().map(|(player, _, options)| (*player, options.clone())).collect();
    let all = || [artifact, enchantment, unchosen].map(DecisionOption::Object).to_vec();
    assert_eq!(offered, [(0, all()), (1, all()), (2, all()), (3, all())], "the chosen artifact still offered, and never the controller's own");
    assert_eq!(*asked.picks_allowed.borrow(), [(0, 1); 4], "each may choose one or none");
    assert_eq!([own, artifact, enchantment, unchosen].map(|id| game.battlefield.contains_key(&id)), [true, false, false, true]);
    let destroyed_in: Vec<_> = game
        .recorded_events()
        .records()
        .iter()
        .filter(|record| matches!(&record.event, GameEvent::ZoneChange { departed, .. } if [artifact, enchantment].contains(&departed.object().id)))
        .map(|record| record.stamp.batch)
        .collect();
    assert!(destroyed_in.len() == 2 && destroyed_in[0].is_some() && destroyed_in[0] == destroyed_in[1], "one batch: {destroyed_in:?}");
}

/// Entered under player 2 on player 1's turn at four seats, its choice
/// still starts with its controller and goes on in turn order from that
/// seat: players 2, 3, 0 and 1, not from the active player.
#[test]
fn druid_of_purification_asks_its_controller_first_on_another_players_turn() {
    let mut game = game_of_seats_at_the_turn_of(4, 1);
    put_on_battlefield(&mut game, CardDataBuilder::new("Player 1's Artifact").card_type(CardType::Artifact).build(), 1);
    put_on_battlefield_this_turn(&mut game, druid_of_purification(), 2);
    game.place_pending_triggers(&ScriptedDecisionProvider::new()).expect("its trigger is placed");
    let (seat, asked) = Watching::new(RandomDecisionProvider::seeded(0));
    game.resolve_top_of_stack(&seat).expect("the trigger resolves");
    let players: Vec<PlayerId> = asked.of_options.borrow().iter().map(|(player, _, _)| *player).collect();
    assert_eq!(players, [2, 3, 0, 1], "from its controller's seat");
}
