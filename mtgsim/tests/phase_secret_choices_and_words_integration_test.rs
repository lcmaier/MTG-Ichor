//! `secret-choices-and-words` (`choices-architecture.md`), the first of
//! `secret-choices-and-votes`' two: a choice kept secret and revealed by a
//! step of its own, the metadata every choose question carries, a word with no
//! rules meaning, and the readers of several answers that no vote needs.

use std::sync::Arc;

#[path = "support/watching.rs"]
mod watching;
use watching::Watching;

use mtgsim::autopilot::mana_window_stop::ManaWindowStop;
use mtgsim::cards::authoring::{
    card_type, choose_card_type_among, choose_color, choose_creature_type, choose_number, choose_objects, choose_word, creature, destroy,
    each, each_opponent, each_player, reveal_choices, target_creature, target_opponent, the_chosen_card_type, you,
};
use mtgsim::decision::provider::ScriptedDecisionProvider;
use mtgsim::decision::question::{ChoiceMetadata, DecisionKind, DecisionOption};
use mtgsim::engine::actions::GameAction;
use mtgsim::events::event::GameEvent;
use mtgsim::objects::card_data::{CardData, CardDataBuilder};
use mtgsim::oracle::x_values::XOffer;
use mtgsim::state::game_state::GameState;
use mtgsim::test_support::{blue_instant, game_of_seats_at_the_turn_of, put_in_hand, test_ctx};
use mtgsim::types::card_types::{CardType, CreatureType};
use mtgsim::types::colors::Color;
use mtgsim::types::effects::{ChoiceAnswer, ChoiceKind, ChosenValue, Effect, TargetCount};
use mtgsim::types::ids::{ObjectId, PlayerId};
use mtgsim::types::mana::ManaType;

// ---------------------------------------------------------------------------
// The boards' tools
// ---------------------------------------------------------------------------


/// `card` in player 0's hand, cast for {U}; the script answers its targets.
fn cast(game: &mut GameState, card: Arc<CardData>, targets: ScriptedDecisionProvider) -> ObjectId {
    let id = put_in_hand(game, card, 0);
    game.players[0].mana_pool.add(ManaType::Blue, 1);
    game.cast_spell(0, id, &ManaWindowStop::new(targets)).expect("castable for {U}");
    id
}

/// The answers each reveal showed, in the order revealed, since the game
/// began recording its events.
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
    blue_instant(
        "Secret Numbers",
        "Each player secretly chooses a number between 0 and 3. Then those numbers are revealed.",
        Effect::Sequence(vec![choose_number(each_player(), 0, 3).secretly(), reveal_choices(ChoiceKind::Number)]),
    )
}

// ---------------------------------------------------------------------------
// A secret choice and the reveal
// ---------------------------------------------------------------------------

/// Each player is asked in turn order (CR 101.4) with a question whose
/// metadata names the spell and says the answer is secret, and the reveal is one
/// record holding every answer with its player, in the order given.
#[test]
fn a_secret_choice_is_asked_as_secret_and_revealed_by_its_own_step() {
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    game.record_events();
    let spell = cast(&mut game, secret_numbers(), ScriptedDecisionProvider::new());

    let answers = ScriptedDecisionProvider::new();
    for number in [2, 0, 3] {
        answers.expect_number(DecisionKind::ChooseNumber { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED), values: Box::new(XOffer::Interval { at_least: 0, at_most: 3 }) }, number);
    }
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("it resolves");

    let asked: Vec<(PlayerId, Option<ChoiceMetadata>)> = asked
        .of_numbers
        .borrow()
        .iter()
        .map(|(player, kind, _, _)| match kind {
            DecisionKind::ChooseNumber { metadata, .. } => (*player, Some(*metadata)),
            _ => (*player, None),
        })
        .collect();
    let secret = Some(ChoiceMetadata { source: spell, is_secret: true });
    assert_eq!(asked, [(0, secret), (1, secret), (2, secret)], "each player, in turn order, asked a secret question from the spell");
    assert_eq!(revealed(&game), [vec![a_number(0, 2), a_number(1, 0), a_number(2, 3)]], "one reveal of every answer");
}

/// A choose step not marked secret asks a question whose metadata says the
/// answer is open, and reveals nothing by itself.
#[test]
fn an_open_choice_is_asked_as_open() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    game.record_events();
    let spell = cast(&mut game, blue_instant("A Color", "Choose a color.", choose_color(you())), ScriptedDecisionProvider::new());

    let answers = ScriptedDecisionProvider::new();
    answers.expect_choice(DecisionKind::ChooseColor { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED) }, vec![DecisionOption::Color(Color::Red)]);
    game.resolve_top_of_stack(&answers).expect("it resolves");

    assert!(matches!(answers.asked().as_slice(), [DecisionKind::ChooseColor { metadata }] if *metadata == ChoiceMetadata::open(spell)));
    assert!(revealed(&game).is_empty());
}

/// CR 608.2b — a reveal of a choice never made reveals nothing: the number's
/// chooser is a target who has left, so no number is chosen, no question is
/// asked, and the reveal that reads it does not happen. The creature, a
/// target still legal, keeps the spell resolving (CR 608.2b's "the spell
/// doesn't resolve" is for all of them), and its destruction after the
/// reveal is the proof that the resolution walked past it.
#[test]
fn a_reveal_of_a_choice_never_made_writes_no_record() {
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    game.record_events();
    let bear = mtgsim::test_support::put_on_battlefield(&mut game, mtgsim::test_support::vanilla_creature(2, 2, &[]), 2);
    let card = blue_instant(
        "A Secret Kept",
        "Target opponent secretly chooses a number between 1 and 3, then it is revealed. Destroy target creature.",
        Effect::Sequence(vec![choose_number(target_opponent(), 1, 3).secretly(), reveal_choices(ChoiceKind::Number), destroy(target_creature())]),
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
    assert!(!game.battlefield.contains_key(&bear), "the creature, a legal target, is destroyed after the reveal step");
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
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    let card = blue_instant("Two Words", "Each opponent chooses silence or snitch.", choose_word(each_opponent(), &["silence", "snitch"]));
    let spell = cast(&mut game, card, ScriptedDecisionProvider::new());

    let answers = ScriptedDecisionProvider::new();
    answers.expect_choice(DecisionKind::ChooseWord { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED) }, vec![DecisionOption::Word("snitch")]);
    answers.expect_choice(DecisionKind::ChooseWord { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED) }, vec![DecisionOption::Word("silence")]);
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("it resolves");

    let asked: Vec<(PlayerId, DecisionKind, Vec<DecisionOption>)> = asked.of_options.borrow().clone();
    let words = vec![DecisionOption::Word("silence"), DecisionOption::Word("snitch")];
    let kind = |player: PlayerId| (player, format!("{:?}", DecisionKind::ChooseWord { metadata: ChoiceMetadata::open(spell) }), words.clone());
    let asked: Vec<(PlayerId, String, Vec<DecisionOption>)> = asked.into_iter().map(|(player, kind, options)| (player, format!("{kind:?}"), options)).collect();
    assert_eq!(asked, [kind(1), kind(2)], "each opponent, among the card's two words");
}

/// A step choosing a word that excludes previous choices is not offered a
/// word chosen before it, its own walk's earlier answers among them, as any
/// such step is. No printed card excludes on a word step; the line over the
/// options is the word's own.
#[test]
fn a_word_step_excluding_previous_choices_offers_only_words_not_yet_chosen() {
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    let card = blue_instant(
        "Three Words",
        "Each player chooses red, blue or green that hasn't been chosen this way.",
        choose_word(each_player(), &["red", "blue", "green"]).excluding_previous_choices(),
    );
    cast(&mut game, card, ScriptedDecisionProvider::new());

    let answers = ScriptedDecisionProvider::new();
    for word in ["blue", "red"] {
        answers.expect_choice(DecisionKind::ChooseWord { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED) }, vec![DecisionOption::Word(word)]);
    }
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("it resolves; the last player's one word is not asked");

    let offered: Vec<Vec<DecisionOption>> = asked.of_options.borrow().iter().map(|(_, _, options)| options.clone()).collect();
    let words = |words: &[&'static str]| words.iter().copied().map(DecisionOption::Word).collect::<Vec<_>>();
    assert_eq!(offered, [words(&["red", "blue", "green"]), words(&["red", "green"])], "one fewer for each word chosen before");
}

// ---------------------------------------------------------------------------
// Excluding previous choices, on the kinds no printed card excludes on yet
// ---------------------------------------------------------------------------

/// "Choose a color. Choose another color." and the same for creature
/// types: the second step, which excludes previous choices, is offered
/// every color or type but the first step's answer. No printed card
/// excludes on a color or a type; the line over the options is each kind's
/// own.
#[test]
fn choosing_another_color_or_creature_type_does_not_offer_the_first_answer() {
    // What each of the two questions offered, answered `[first, second]`.
    let offered_each = |answered: [DecisionOption; 2], card: Arc<CardData>, kind: fn() -> DecisionKind| {
        let mut game = game_of_seats_at_the_turn_of(2, 0);
        cast(&mut game, card, ScriptedDecisionProvider::new());
        let answers = ScriptedDecisionProvider::new();
        for answer in answered {
            answers.expect_choice(kind(), vec![answer]);
        }
        let (seat, asked) = Watching::new(answers);
        game.resolve_top_of_stack(&seat).expect("it resolves");
        let offered: Vec<Vec<DecisionOption>> = asked.of_options.borrow().iter().map(|(_, _, options)| options.clone()).collect();
        offered
    };
    let two_colors = blue_instant(
        "Two Colors",
        "Choose a color. Choose another color.",
        Effect::Sequence(vec![choose_color(you()), choose_color(you()).excluding_previous_choices()]),
    );
    let red_then_blue = [DecisionOption::Color(Color::Red), DecisionOption::Color(Color::Blue)];
    let offered = offered_each(red_then_blue, two_colors, || DecisionKind::ChooseColor { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED) });
    assert_eq!(offered.iter().map(Vec::len).collect::<Vec<_>>(), [5, 4], "four colors the second time");
    assert!(!offered[1].contains(&DecisionOption::Color(Color::Red)), "not the color chosen first");

    let two_types = blue_instant(
        "Two Types",
        "Choose a creature type. Choose another creature type.",
        Effect::Sequence(vec![choose_creature_type(you()), choose_creature_type(you()).excluding_previous_choices()]),
    );
    let elf_then_goblin = [DecisionOption::CreatureType(CreatureType::Elf), DecisionOption::CreatureType(CreatureType::Goblin)];
    let offered = offered_each(elf_then_goblin, two_types, || DecisionKind::ChooseCreatureType { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED) });
    assert_eq!(offered[1].len(), offered[0].len() - 1, "one type fewer the second time");
    assert!(!offered[1].contains(&DecisionOption::CreatureType(CreatureType::Elf)), "not the type chosen first");
}

/// A card type among a printed two, where each later step excludes previous
/// choices: the second step has one left
/// and is answered unasked, and the third has none, so its choice is never
/// made (CR 608.2b) and "of the chosen card type" after it does not happen,
/// though the first two steps chose.
#[test]
fn a_step_excluding_previous_choices_with_nothing_left_is_a_choice_never_made() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    let relic = mtgsim::test_support::put_on_battlefield(
        &mut game,
        CardDataBuilder::new("A Relic").card_type(CardType::Artifact).build(),
        1,
    );
    let among = || [CardType::Artifact, CardType::Enchantment];
    let card = blue_instant(
        "Three Types of Two",
        "Choose artifact or enchantment. Choose another. Choose another. Destroy each permanent of the chosen card type.",
        Effect::Sequence(vec![
            choose_card_type_among(you(), among()),
            choose_card_type_among(you(), among()).excluding_previous_choices(),
            choose_card_type_among(you(), among()).excluding_previous_choices(),
            destroy(each(card_type(the_chosen_card_type()))),
        ]),
    );
    cast(&mut game, card, ScriptedDecisionProvider::new());
    let answers = ScriptedDecisionProvider::new();
    answers.expect_choice(DecisionKind::ChooseCardType { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED) }, vec![DecisionOption::CardType(CardType::Enchantment)]);
    game.resolve_top_of_stack(&answers).expect("it resolves");
    assert_eq!(answers.asked().len(), 1, "the second step has one type left, and the third none");
    assert!(game.battlefield.contains_key(&relic), "the third choice was never made, so nothing is destroyed");
}

/// A number is asked as a range, so one that excludes previous choices is
/// not built: it errs as
/// the step resolves rather than asking a range that holds the numbers
/// chosen before.
#[test]
fn a_number_excluding_previous_choices_is_not_built() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    let card = blue_instant(
        "Two Numbers",
        "Choose a number between 0 and 3. Choose another number between 0 and 3.",
        Effect::Sequence(vec![choose_number(you(), 0, 3), choose_number(you(), 0, 3).excluding_previous_choices()]),
    );
    cast(&mut game, card, ScriptedDecisionProvider::new());
    let answers = ScriptedDecisionProvider::new();
    answers.expect_number(DecisionKind::ChooseNumber { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED), values: Box::new(XOffer::Interval { at_least: 0, at_most: 3 }) }, 2);
    let refused = game.resolve_top_of_stack(&answers).expect_err("not built");
    assert!(refused.contains("a number other than those chosen"), "{refused}");
}

/// A choice of objects is asked as `SelectRecipients`, whose question
/// carries no `ChoiceMetadata` to say it is secret, so a secret one errs as it
/// resolves rather than asking a question that shows its answer.
#[test]
fn a_secret_choice_of_objects_is_not_built() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    mtgsim::test_support::put_on_battlefield(&mut game, mtgsim::test_support::vanilla_creature(2, 2, &[]), 1);
    let card = blue_instant(
        "A Secret Creature",
        "Each player secretly chooses a creature.",
        choose_objects(each_player(), creature(), TargetCount::Exactly(1)).secretly(),
    );
    cast(&mut game, card, ScriptedDecisionProvider::new());
    let refused = game.resolve_top_of_stack(&ScriptedDecisionProvider::new()).expect_err("not built");
    assert!(refused.contains("secretly"), "{refused}");
}

/// "Secretly" written on an instruction that is not a choose step is a card
/// mistake, and a debug build stops at it rather than dropping the word.
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "only a choose step can be secret")]
fn secretly_on_anything_but_a_choose_step_is_refused() {
    let _ = destroy(target_creature()).secretly();
}

/// The same for excluding previous choices.
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "only a choose step can exclude previous choices")]
fn excluding_previous_choices_on_anything_but_a_choose_step_is_refused() {
    let _ = destroy(target_creature()).excluding_previous_choices();
}

// ---------------------------------------------------------------------------
// Menacing Ogre
// ---------------------------------------------------------------------------

/// The script's next answer to a secret number with no top: `number`.
fn chooses_a_number(answers: &ScriptedDecisionProvider, number: u64) {
    let kind = DecisionKind::ChooseNumber { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED), values: Box::new(XOffer::NoTop { at_least: 0 }) };
    answers.expect_number(kind, number);
}

/// What the Ogre's trigger did at `seats` seats once it resolved with each
/// player's number in turn order: who was asked, each with the least it
/// offered and whether it was secret; the reveal; each player's life lost;
/// and the Ogre's +1/+1 counters.
struct OgreResolved {
    asked: Vec<(PlayerId, u64, bool)>,
    revealed: Vec<Vec<ChoiceAnswer>>,
    lost: Vec<i64>,
    counters: u32,
}

/// The Ogre, entered under player 0, its trigger placed and resolved with
/// `numbers` given in the order asked. Every question is asked before the
/// reveal and before any life is lost (CR 101.4c, 608.2e).
fn resolve_the_ogres_trigger(game: &mut GameState, ogre: ObjectId, numbers: &[u64]) -> OgreResolved {
    game.record_events();
    let seats = game.players.len();
    let lives: Vec<i64> = (0..seats).map(|seat| game.players[seat].life_total).collect();
    game.place_pending_triggers(&ScriptedDecisionProvider::new()).expect("the trigger is placed");
    let answers = ScriptedDecisionProvider::new();
    numbers.iter().for_each(|number| chooses_a_number(&answers, *number));
    let before_the_reveal = |game: &GameState, _: &mtgsim::decision::question::DecisionContext| {
        let after = game.recorded_events().records().iter().any(|record| {
            matches!(record.event, GameEvent::ChoicesRevealed { .. } | GameEvent::LifeChanged { .. })
        });
        assert!(!after, "a number is asked after the reveal or a life loss");
    };
    let (seat, asked) = Watching::new(mtgsim::test_support::AtEachPrompt::new(answers, before_the_reveal));
    game.resolve_top_of_stack(&seat).expect("the trigger resolves");
    let asked = asked
        .of_numbers
        .borrow()
        .iter()
        .map(|(player, kind, least, _)| match kind {
            DecisionKind::ChooseNumber { metadata, values } => {
                assert_eq!(**values, XOffer::NoTop { at_least: 0 }, "zero or more, with no top");
                (*player, *least, metadata.is_secret)
            }
            other => panic!("the Ogre asks only for numbers, and asked {other:?}"),
        })
        .collect();
    OgreResolved {
        asked,
        revealed: revealed(game),
        lost: (0..seats).map(|seat| lives[seat] - game.players[seat].life_total).collect(),
        counters: game.battlefield[&ogre].counter_count(mtgsim::types::effects::CounterType::PlusOnePlusOne),
    }
}

// RULING: Menacing Ogre #1 - "You have to choose zero or a positive number.
//   It must be an integer number."
// COVERS-PARTIAL: ATOM-101.4c-001
//
/// Cast from a hand for exactly its cost at four seats: as it enters, each
/// player is asked in turn order, secretly, for a whole number from zero
/// with no top; every number is asked before the reveal and the life loss;
/// the two players who tie for the highest lose it; and its controller,
/// below them, puts no counters on it.
#[test]
fn menacing_ogre_asks_each_player_secretly_for_a_number_with_no_top() {
    let mut game = game_of_seats_at_the_turn_of(4, 0);
    let ogre = put_in_hand(&mut game, mtgsim::cards::printings::menacing_ogre(), 0);
    game.players[0].mana_pool.add(ManaType::Red, 5);
    game.cast_spell(0, ogre, &ManaWindowStop::new(ScriptedDecisionProvider::new())).expect("castable from exactly its cost");
    game.resolve_top_of_stack(&ScriptedDecisionProvider::new()).expect("the Ogre resolves and enters");

    let resolved = resolve_the_ogres_trigger(&mut game, ogre, &[3, 9, 9, 1]);
    assert_eq!(resolved.asked, [(0, 0, true), (1, 0, true), (2, 0, true), (3, 0, true)], "each player in turn order, secretly, from zero");
    assert_eq!(resolved.revealed, [vec![a_number(0, 3), a_number(1, 9), a_number(2, 9), a_number(3, 1)]]);
    assert_eq!(resolved.lost, [0, 9, 9, 0], "the two with the highest number lose it");
    assert_eq!(resolved.counters, 0, "you are not one of those players");
}

/// Its controller tied for the highest is one of those players: they lose
/// that much life too, and put two +1/+1 counters on it.
#[test]
fn menacing_ogre_grows_when_you_are_one_of_the_highest() {
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    let ogre = mtgsim::test_support::put_on_battlefield_this_turn(&mut game, mtgsim::cards::printings::menacing_ogre(), 0);
    let resolved = resolve_the_ogres_trigger(&mut game, ogre, &[6, 2, 6]);
    assert_eq!(resolved.lost, [6, 0, 6]);
    assert_eq!(resolved.counters, 2);
}

/// Its controller alone with the highest number loses it and grows; and a
/// highest number of zero is still the highest, every player one of those
/// players, losing nothing.
#[test]
fn menacing_ogre_reads_the_highest_alone_and_at_zero() {
    let resolve = |numbers: &[u64]| {
        let mut game = game_of_seats_at_the_turn_of(3, 0);
        let ogre = mtgsim::test_support::put_on_battlefield_this_turn(&mut game, mtgsim::cards::printings::menacing_ogre(), 0);
        let resolved = resolve_the_ogres_trigger(&mut game, ogre, numbers);
        (resolved.lost, resolved.counters)
    };
    assert_eq!(resolve(&[7, 3, 2]), (vec![7, 0, 0], 2), "the controller alone");
    assert_eq!(resolve(&[0, 0, 0]), (vec![0, 0, 0], 2), "everyone, at zero");
}

/// CR 107.1b — a number with no most is any number, so the highest may be
/// the greatest one there is: told from the one below it, and lost as life
/// to the least a life total holds, as any number past its range is.
#[test]
fn menacing_ogre_reads_the_greatest_number_there_is() {
    let resolve = |numbers: &[u64]| {
        let mut game = game_of_seats_at_the_turn_of(3, 0);
        let ogre = mtgsim::test_support::put_on_battlefield_this_turn(&mut game, mtgsim::cards::printings::menacing_ogre(), 0);
        let resolved = resolve_the_ogres_trigger(&mut game, ogre, numbers);
        (resolved.lost, resolved.counters)
    };
    assert_eq!(resolve(&[u64::MAX, u64::MAX - 1, 5]), (vec![i64::MAX, 0, 0], 2), "the controller alone, one above the next");
    assert_eq!(resolve(&[3, u64::MAX, u64::MAX]), (vec![0, i64::MAX, i64::MAX], 0), "two opponents tied at the greatest");
}

// COVERS-PARTIAL: ATOM-608.2e-001
//
/// Entering on another player's turn, the walk begins with the active
/// player and goes on in turn order, its controller third (CR 101.4).
#[test]
fn menacing_ogre_entering_on_another_turn_asks_the_active_player_first() {
    let mut game = game_of_seats_at_the_turn_of(4, 2);
    let ogre = mtgsim::test_support::put_on_battlefield_this_turn(&mut game, mtgsim::cards::printings::menacing_ogre(), 0);
    let resolved = resolve_the_ogres_trigger(&mut game, ogre, &[1, 0, 4, 2]);
    let asked: Vec<PlayerId> = resolved.asked.iter().map(|(player, _, _)| *player).collect();
    assert_eq!(asked, [2, 3, 0, 1], "the active player first");
    assert_eq!(resolved.revealed, [vec![a_number(2, 1), a_number(3, 0), a_number(0, 4), a_number(1, 2)]]);
    assert_eq!(resolved.lost, [4, 0, 0, 0]);
    assert_eq!(resolved.counters, 2);
}

// ---------------------------------------------------------------------------
// Prisoner's Dilemma, less its flashback
// ---------------------------------------------------------------------------

/// What Prisoner's Dilemma Fixture did once it resolved: the damage each
/// opponent took, in turn order, and the words revealed.
struct DilemmaResolved {
    damage_to_each_opponent: Vec<i64>,
    revealed: Vec<Vec<ChoiceAnswer>>,
}

/// Prisoner's Dilemma Fixture cast by player 0 from a hand for exactly its
/// cost, with an opponent for each of `words`, and resolved with each
/// opponent's word in turn order.
fn resolve_prisoners_dilemma(words: &[&'static str]) -> DilemmaResolved {
    let seats = words.len() + 1;
    let mut game = game_of_seats_at_the_turn_of(seats, 0);
    game.record_events();
    let dilemma = put_in_hand(&mut game, mtgsim::cards::fixtures::prisoners_dilemma_fixture(), 0);
    game.players[0].mana_pool.add(ManaType::Red, 5);
    game.cast_spell(0, dilemma, &ManaWindowStop::new(ScriptedDecisionProvider::new())).expect("castable from exactly its cost");
    let lives: Vec<i64> = (1..seats).map(|seat| game.players[seat].life_total).collect();
    let answers = ScriptedDecisionProvider::new();
    for word in words {
        answers.expect_choice(DecisionKind::ChooseWord { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED) }, vec![DecisionOption::Word(word)]);
    }
    game.resolve_top_of_stack(&answers).expect("it resolves");
    let secret = answers.asked().iter().all(|kind| matches!(kind, DecisionKind::ChooseWord { metadata } if metadata.is_secret && metadata.source == dilemma));
    assert!(secret, "each question is secret and the spell's: {:?}", answers.asked());
    DilemmaResolved {
        damage_to_each_opponent: (1..seats).map(|seat| lives[seat - 1] - game.players[seat].life_total).collect(),
        revealed: revealed(&game),
    }
}

fn a_word(player: PlayerId, word: &'static str) -> ChoiceAnswer {
    ChoiceAnswer { for_player: Some(player), value: ChosenValue::Word(word) }
}

/// Both opponents keep silent: 4 damage to each of them.
#[test]
fn prisoners_dilemma_deals_four_to_each_when_every_opponent_keeps_silent() {
    let resolved = resolve_prisoners_dilemma(&["silence", "silence"]);
    assert_eq!(resolved.damage_to_each_opponent, [4, 4]);
    assert_eq!(resolved.revealed, [vec![a_word(1, "silence"), a_word(2, "silence")]]);
}

/// Both snitch: 8 damage to each of them.
#[test]
fn prisoners_dilemma_deals_eight_to_each_when_every_opponent_snitches() {
    assert_eq!(resolve_prisoners_dilemma(&["snitch", "snitch"]).damage_to_each_opponent, [8, 8]);
}

/// Otherwise: 12 damage to the opponent who kept silent, and none to the
/// one who snitched.
#[test]
fn prisoners_dilemma_deals_twelve_to_the_silent_one_otherwise() {
    assert_eq!(resolve_prisoners_dilemma(&["silence", "snitch"]).damage_to_each_opponent, [12, 0]);
    assert_eq!(resolve_prisoners_dilemma(&["snitch", "silence"]).damage_to_each_opponent, [0, 12]);
}

/// At four seats, "each opponent" is all three: one snitch among them is
/// enough for neither "if", and each who kept silent takes 12; all three
/// alike take 4 or 8 each.
#[test]
fn prisoners_dilemma_reads_each_of_three_opponents() {
    let dealt = |words: &[&'static str]| resolve_prisoners_dilemma(words).damage_to_each_opponent;
    assert_eq!(dealt(&["silence", "snitch", "silence"]), [12, 0, 12], "one snitch: the two silent take 12");
    assert_eq!(dealt(&["snitch", "snitch", "silence"]), [0, 0, 12], "one silent among snitches");
    assert_eq!(dealt(&["silence", "silence", "silence"]), [4, 4, 4]);
    assert_eq!(dealt(&["snitch", "snitch", "snitch"]), [8, 8, 8]);
}

// RULING: Prisoner's Dilemma #1 - "Choices are made during the resolution of
//   Prisoner's Dilemma, so any responses to Prisoner's Dilemma must be made
//   without knowing the outcome of those choices. ..."
//
/// Casting it asks no opponent anything: the spell waits on the stack, where
/// players may respond, with no word chosen; the words are asked only as it
/// resolves.
#[test]
fn prisoners_dilemma_asks_its_choices_only_as_it_resolves() {
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    game.record_events();
    let dilemma = put_in_hand(&mut game, mtgsim::cards::fixtures::prisoners_dilemma_fixture(), 0);
    game.players[0].mana_pool.add(ManaType::Red, 5);
    let casting = ScriptedDecisionProvider::new();
    game.cast_spell(0, dilemma, &ManaWindowStop::new(casting)).expect("castable from exactly its cost");
    assert!(game.stack.contains(&dilemma), "on the stack, where players may respond");
    assert!(revealed(&game).is_empty());

    let answers = ScriptedDecisionProvider::new();
    for word in ["snitch", "silence"] {
        answers.expect_choice(DecisionKind::ChooseWord { metadata: ChoiceMetadata::open(ObjectId::UNASSIGNED) }, vec![DecisionOption::Word(word)]);
    }
    game.resolve_top_of_stack(&answers).expect("it resolves");
    let asked: Vec<PlayerId> = answers.asked_of().into_iter().map(|(player, _)| player).collect();
    assert_eq!(asked, [1, 2], "each opponent, as it resolves");
}
