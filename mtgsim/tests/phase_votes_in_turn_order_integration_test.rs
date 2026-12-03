//! `votes-in-turn-order` (`choices-architecture.md`), the second of
//! `secret-choices-and-votes`' two: a walk around the table from a player
//! the card names, one player answering for each player, the vote (CR
//! 701.38), and the readers only a vote needs.

use std::sync::Arc;

#[path = "support/watching.rs"]
mod watching;
use watching::{Asked, Watching};

use mtgsim::autopilot::random::RandomDecisionProvider;
use mtgsim::cards::authoring::{
    choose_color, choose_objects, choose_word, creature, destroy, each, each_player_starting_with, each_player_who_chose, gain_life,
    gets_more_votes, lose_life, non, objects_with_the_most_votes, the_number_of_answers, the_word, vote_for_a_word, vote_for_an_object, you,
    you_choose_for_each_player, you_control,
};
use mtgsim::cards::printings::grizzly_bears;
use mtgsim::decision::provider::ScriptedDecisionProvider;
use mtgsim::decision::question::{ChoiceMetadata, DecisionKind, DecisionOption};
use mtgsim::objects::card_data::CardData;
use mtgsim::state::game_state::GameState;
use mtgsim::test_support::{blue_instant, cast_blue_instant, game_of_seats_at_the_turn_of, put_on_battlefield};
use mtgsim::types::colors::Color;
use mtgsim::types::effects::{
    AnsweredBy, ChoiceWalk, ChosenHow, Effect, PlayerGroup, PlayerSet, StartingPlayer, TargetCount,
};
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

/// "For each player, choose friend or foe. Each foe loses 2 life."
fn friend_or_foe_spell() -> Arc<CardData> {
    blue_instant(
        "Friend or Foe Instant",
        "For each player, choose friend or foe. Each foe loses 2 life.",
        Effect::Sequence(vec![choose_word(you_choose_for_each_player(), &["friend", "foe"]), lose_life(each_player_who_chose(the_word("foe")), 2)]),
    )
}

fn life_totals(game: &GameState) -> Vec<i64> {
    game.players.iter().map(|player| player.life_total).collect()
}

// ---------------------------------------------------------------------------
// A walk from a named player
// ---------------------------------------------------------------------------

/// "Starting with you, each player chooses": cast on another player's turn,
/// the walk begins with its controller and goes on in turn order, never with
/// the active player first; each answer is for the player asked.
#[test]
fn a_walk_starting_with_you_begins_with_you_on_another_players_turn() {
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
fn a_walk_from_a_player_outside_its_group_begins_with_the_next_one_in_it() {
    let mut game = game_of_seats_at_the_turn_of(4, 2);
    let walk = ChoiceWalk { players: PlayerGroup::set(PlayerSet::Opponents), starting_with: StartingPlayer::Named(you()), is_a_vote: false };
    let each_opponent_from_you = ChosenHow { walk: Some(walk), answered_by: AnsweredBy::EachPlayerForThemselves };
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
    cast_blue_instant(&mut game, friend_or_foe_spell(), ScriptedDecisionProvider::new());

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
    cast_blue_instant(&mut game, friend_or_foe_spell(), ScriptedDecisionProvider::new());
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
        choose_objects(you_choose_for_each_player(), creature(), TargetCount::Exactly(1)),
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

/// A script casting `words` as votes, in order.
fn voting_words(words: &[&'static str]) -> ScriptedDecisionProvider {
    let answers = ScriptedDecisionProvider::new();
    for word in words {
        let vote = DecisionKind::Vote { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED, 0), vote_count: 1 };
        answers.expect_choice(vote, vec![DecisionOption::Word(word)]);
    }
    answers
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
    cast_blue_instant(&mut game, mtgsim::cards::fixtures::council_out_of_turn(), ScriptedDecisionProvider::new());

    let (seat, asked) = Watching::new(voting_words(&["time", "knowledge", "knowledge", "time"]));
    game.resolve_top_of_stack(&seat).expect("it resolves");
    let both = || vec![DecisionOption::Word("time"), DecisionOption::Word("knowledge")];
    assert_eq!(votes(&asked), [(0, both()), (1, both()), (2, both()), (3, both())], "from its controller, in turn order");
    assert_eq!(*asked.pick_bounds.borrow(), [(1, 1); 4], "one vote each, and none declined");
}

// COVERS-PARTIAL: ATOM-701.38c-001
// COVERS-PARTIAL: ATOM-701.38c-002
//
/// A walk that never says "vote" is no vote: each player is asked for a
/// word and nobody votes, so what reads only a vote (an additional vote, a
/// trigger on players finishing voting) has nothing to read.
#[test]
fn a_walk_that_never_says_vote_asks_no_vote() {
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

    let answers = ScriptedDecisionProvider::new();
    for voted_for in [first, second, first, second, third] {
        let vote = DecisionKind::Vote { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED, 0), vote_count: 1 };
        answers.expect_choice(vote, vec![DecisionOption::Object(voted_for)]);
    }
    game.resolve_top_of_stack(&answers).expect("it resolves");
    let on_the_battlefield = |id: ObjectId| game.battlefield.contains_key(&id);
    assert_eq!([first, second, third].map(on_the_battlefield), [false, false, true]);
}
