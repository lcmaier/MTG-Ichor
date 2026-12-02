//! `secret-choices-and-words` (`choices-architecture.md`), the first of
//! `secret-choices-and-votes`' two: a choice kept secret and revealed by a
//! step of its own, the label every choose question carries, a word with no
//! rules meaning, and the readers of several answers that no vote needs.

use std::sync::Arc;

#[path = "support/watching.rs"]
mod watching;
use watching::Watching;

use mtgsim::autopilot::mana_window_stop::ManaWindowStop;
use mtgsim::cards::authoring::{
    choose_color, choose_number, choose_objects, choose_word, creature, draw_cards, each_opponent, each_player, each_player_who_chose, lose_life,
    reveal_choices, spell_ability, target_opponent, that_number, the_highest_number, you, you_chose,
};
use mtgsim::decision::provider::ScriptedDecisionProvider;
use mtgsim::decision::question::{ChoiceLabel, DecisionKind, DecisionOption};
use mtgsim::engine::actions::GameAction;
use mtgsim::events::event::GameEvent;
use mtgsim::objects::card_data::{CardData, CardDataBuilder};
use mtgsim::oracle::x_values::XOffer;
use mtgsim::state::game_state::GameState;
use mtgsim::test_support::{fill_library, pass_turn, put_in_hand, setup_game, test_ctx};
use mtgsim::types::card_types::CardType;
use mtgsim::types::colors::Color;
use mtgsim::types::effects::{ChoiceAnswer, ChoiceKind, ChosenValue, Effect, TargetCount};
use mtgsim::types::ids::{ObjectId, PlayerId};
use mtgsim::types::mana::{ManaCost, ManaType};

// ---------------------------------------------------------------------------
// The boards' tools
// ---------------------------------------------------------------------------

/// A one-mana instant whose text is `text` and whose steps are `steps`: an
/// invented spell for a rule's board, cast at any player's turn.
fn instant(name: &str, text: &'static str, steps: Vec<Effect>) -> Arc<CardData> {
    CardDataBuilder::new(name)
        .mana_cost(ManaCost::build(&[ManaType::Blue], 0))
        .color(Color::Blue)
        .card_type(CardType::Instant)
        .rules_text(text)
        .ability(spell_ability(text, Effect::Sequence(steps)))
        .build()
}

/// `card` in player 0's hand, cast for {U}; the script answers its targets.
fn cast(game: &mut GameState, card: Arc<CardData>, targets: ScriptedDecisionProvider) -> ObjectId {
    let id = put_in_hand(game, card, 0);
    game.players[0].mana_pool.add(ManaType::Blue, 1);
    game.cast_spell(0, id, &ManaWindowStop::new(targets)).expect("castable for {U}");
    id
}

/// A game of `seats` players, each with cards to draw, at `active`'s turn.
fn at_the_turn_of(active: PlayerId, seats: usize) -> GameState {
    let mut game = setup_game(seats);
    for seat in 0..seats {
        fill_library(&mut game, seat, 20);
    }
    for _ in 0..active {
        pass_turn(&mut game);
    }
    game.record_events();
    game
}

/// The answers each reveal showed, in the order revealed.
fn revealed(game: &GameState) -> Vec<Vec<ChoiceAnswer>> {
    game.recorded_events()
        .records()
        .iter()
        .filter_map(|record| match &record.event {
            GameEvent::ChoicesRevealed { answers } => Some(answers.clone()),
            _ => None,
        })
        .collect()
}

fn a_number(player: PlayerId, number: u64) -> ChoiceAnswer {
    ChoiceAnswer { for_player: Some(player), value: ChosenValue::Number(number) }
}

/// "Each player secretly chooses a number between 0 and 3. Then those
/// numbers are revealed."
fn secret_numbers() -> Arc<CardData> {
    instant(
        "Secret Numbers",
        "Each player secretly chooses a number between 0 and 3. Then those numbers are revealed.",
        vec![choose_number(each_player(), 0, 3).secretly(), reveal_choices(ChoiceKind::Number)],
    )
}

// ---------------------------------------------------------------------------
// The secret mark and the reveal
// ---------------------------------------------------------------------------

/// Each player is asked in turn order (CR 101.4) with a question whose label
/// names the spell and says the answer is secret, and the reveal is one
/// record holding every answer with its player, in the order given.
#[test]
fn a_secret_choice_is_asked_as_secret_and_revealed_by_its_own_step() {
    let mut game = at_the_turn_of(0, 3);
    let spell = cast(&mut game, secret_numbers(), ScriptedDecisionProvider::new());

    let answers = ScriptedDecisionProvider::new();
    for number in [2, 0, 3] {
        answers.expect_number(DecisionKind::ChooseNumber { label: ChoiceLabel::open(ObjectId::UNASSIGNED), values: Box::new(XOffer::Interval { at_least: 0, at_most: 3 }) }, number);
    }
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("it resolves");

    let asked: Vec<(PlayerId, Option<ChoiceLabel>)> = asked
        .of_numbers
        .borrow()
        .iter()
        .map(|(player, kind, _, _)| match kind {
            DecisionKind::ChooseNumber { label, .. } => (*player, Some(*label)),
            _ => (*player, None),
        })
        .collect();
    let secret = Some(ChoiceLabel { source: spell, is_secret: true });
    assert_eq!(asked, [(0, secret), (1, secret), (2, secret)], "each player, in turn order, asked a secret question from the spell");
    assert_eq!(revealed(&game), [vec![a_number(0, 2), a_number(1, 0), a_number(2, 3)]], "one reveal of every answer");
}

/// A choose step not marked secret asks with an open label, and reveals
/// nothing by itself.
#[test]
fn an_open_choice_is_asked_with_an_open_label() {
    let mut game = at_the_turn_of(0, 2);
    let spell = cast(&mut game, instant("A Color", "Choose a color.", vec![choose_color(you())]), ScriptedDecisionProvider::new());

    let answers = ScriptedDecisionProvider::new();
    answers.expect_choice(DecisionKind::ChooseColor { label: ChoiceLabel::open(ObjectId::UNASSIGNED) }, vec![DecisionOption::Color(Color::Red)]);
    game.resolve_top_of_stack(&answers).expect("it resolves");

    assert!(matches!(answers.asked().as_slice(), [DecisionKind::ChooseColor { label }] if *label == ChoiceLabel::open(spell)));
    assert!(revealed(&game).is_empty());
}

/// CR 608.2b — a reveal of a choice never made reveals nothing: the number's
/// chooser is a target who has left, so no number is chosen, no question is
/// asked, and the reveal that reads it does not happen.
#[test]
fn a_reveal_of_a_choice_never_made_writes_no_record() {
    let mut game = at_the_turn_of(0, 3);
    let card = instant(
        "A Secret Kept",
        "Target opponent secretly chooses a number between 1 and 3, then it is revealed.",
        vec![choose_number(target_opponent(), 1, 3).secretly(), reveal_choices(ChoiceKind::Number)],
    );
    let targeting = ScriptedDecisionProvider::new();
    targeting.expect_choice(
        DecisionKind::SelectRecipients { recipient: mtgsim::types::effects::EffectRecipient::Implicit, spell_id: ObjectId::UNASSIGNED },
        vec![DecisionOption::Player(1)],
    );
    cast(&mut game, card, targeting);
    game.execute_action(GameAction::PlayerLoses { player: 1 }, &test_ctx()).expect("player 1 leaves");

    let answers = ScriptedDecisionProvider::new();
    game.resolve_top_of_stack(&answers).expect("it resolves, choosing nothing");
    assert!(answers.asked().is_empty());
    assert!(revealed(&game).is_empty());
}

// ---------------------------------------------------------------------------
// A word with no rules meaning, and the answers a later step picks out
// ---------------------------------------------------------------------------

/// "Each opponent chooses silence or snitch": each opponent is asked
/// `ChooseWord`, its options the card's words in printed order, and the
/// answers are words, each for the player who gave it.
#[test]
fn a_word_is_chosen_from_the_cards_few() {
    let mut game = at_the_turn_of(0, 3);
    let card = instant("Two Words", "Each opponent chooses silence or snitch.", vec![choose_word(each_opponent(), &["silence", "snitch"])]);
    let spell = cast(&mut game, card, ScriptedDecisionProvider::new());

    let answers = ScriptedDecisionProvider::new();
    answers.expect_choice(DecisionKind::ChooseWord { label: ChoiceLabel::open(ObjectId::UNASSIGNED) }, vec![DecisionOption::Word("snitch")]);
    answers.expect_choice(DecisionKind::ChooseWord { label: ChoiceLabel::open(ObjectId::UNASSIGNED) }, vec![DecisionOption::Word("silence")]);
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("it resolves");

    let asked: Vec<(PlayerId, DecisionKind, Vec<DecisionOption>)> = asked.of_options.borrow().clone();
    let words = vec![DecisionOption::Word("silence"), DecisionOption::Word("snitch")];
    let kind = |player: PlayerId| (player, format!("{:?}", DecisionKind::ChooseWord { label: ChoiceLabel::open(spell) }), words.clone());
    let asked: Vec<(PlayerId, String, Vec<DecisionOption>)> = asked.into_iter().map(|(player, kind, options)| (player, format!("{kind:?}"), options)).collect();
    assert_eq!(asked, [kind(1), kind(2)], "each opponent, among the card's two words");
}

/// A marked step of words is offered none chosen before it, its own walk's
/// earlier answers among them, as any marked step is.
#[test]
fn a_marked_word_step_leaves_out_the_words_chosen() {
    let mut game = at_the_turn_of(0, 3);
    let card = instant(
        "Three Words",
        "Each player chooses red, blue or green that hasn't been chosen this way.",
        vec![choose_word(each_player(), &["red", "blue", "green"]).other_than_those_chosen()],
    );
    cast(&mut game, card, ScriptedDecisionProvider::new());

    let answers = ScriptedDecisionProvider::new();
    for word in ["blue", "red"] {
        answers.expect_choice(DecisionKind::ChooseWord { label: ChoiceLabel::open(ObjectId::UNASSIGNED) }, vec![DecisionOption::Word(word)]);
    }
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("it resolves; the last player's one word is not asked");

    let offered: Vec<Vec<DecisionOption>> = asked.of_options.borrow().iter().map(|(_, _, options)| options.clone()).collect();
    let words = |words: &[&'static str]| words.iter().copied().map(DecisionOption::Word).collect::<Vec<_>>();
    assert_eq!(offered, [words(&["red", "blue", "green"]), words(&["red", "green"])], "one fewer for each word chosen before");
}

/// "Each player chooses a number between 0 and 9. Each player with the
/// highest number loses that much life. If you are one of those players,
/// you draw a card."
fn the_highest_pays() -> Arc<CardData> {
    instant(
        "The Highest Pays",
        "Each player chooses a number between 0 and 9. Each player with the highest number loses that much life. \
         If you are one of those players, you draw a card.",
        vec![
            choose_number(each_player(), 0, 9),
            lose_life(each_player_who_chose(the_highest_number()), that_number(the_highest_number())),
            Effect::Conditional(you_chose(the_highest_number()), Box::new(draw_cards(you(), 1))),
        ],
    )
}

/// Resolves [`the_highest_pays`] at three seats with each player's number,
/// and gives back each player's life lost and the cards its caster drew.
fn resolve_the_highest_pays(numbers: [u64; 3]) -> ([i64; 3], usize) {
    let mut game = at_the_turn_of(0, 3);
    cast(&mut game, the_highest_pays(), ScriptedDecisionProvider::new());
    let (lives, hand) = ([0, 1, 2].map(|seat: usize| game.players[seat].life_total), game.players[0].hand.len());
    let answers = ScriptedDecisionProvider::new();
    for number in numbers {
        answers.expect_number(DecisionKind::ChooseNumber { label: ChoiceLabel::open(ObjectId::UNASSIGNED), values: Box::new(XOffer::Interval { at_least: 0, at_most: 9 }) }, number);
    }
    game.resolve_top_of_stack(&answers).expect("it resolves");
    ([0, 1, 2].map(|seat: usize| lives[seat] - game.players[seat].life_total), game.players[0].hand.len() - hand)
}

/// Two players tie for the highest number and both lose it; the caster's is
/// not the highest, so the caster draws nothing.
#[test]
fn each_player_with_the_highest_number_loses_that_much_life() {
    assert_eq!(resolve_the_highest_pays([2, 5, 5]), ([0, 5, 5], 0));
}

/// The caster is one of those players, alone or tied, and draws; a highest
/// number of zero is still the highest, and loses nothing.
#[test]
fn if_you_are_one_of_those_players_you_are_among_the_highest() {
    assert_eq!(resolve_the_highest_pays([7, 3, 7]), ([7, 0, 7], 1));
    assert_eq!(resolve_the_highest_pays([0, 0, 0]), ([0, 0, 0], 1));
}

/// A choice of objects is asked as `SelectRecipients`, whose question
/// carries no label to say it is secret, so a secret one errs as it
/// resolves rather than asking a question that shows its answer.
#[test]
fn a_secret_choice_of_objects_is_not_built() {
    let mut game = at_the_turn_of(0, 2);
    mtgsim::test_support::put_on_battlefield(&mut game, mtgsim::test_support::vanilla_creature(2, 2, &[]), 1);
    let card = instant(
        "A Secret Creature",
        "Each player secretly chooses a creature.",
        vec![choose_objects(each_player(), creature(), TargetCount::Exactly(1)).secretly()],
    );
    cast(&mut game, card, ScriptedDecisionProvider::new());
    let refused = game.resolve_top_of_stack(&ScriptedDecisionProvider::new()).expect_err("not built");
    assert!(refused.contains("secretly"), "{refused}");
}
