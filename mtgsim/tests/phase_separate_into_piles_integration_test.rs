//! `separate-into-piles` (`choices-architecture.md`): separating objects
//! into piles (CR 700.3) and choosing one of the piles, asked of a player or
//! drawn at random for each player, through Do or Die, Make an Example and
//! Whims of the Fates.

use std::sync::Arc;

#[path = "support/watching.rs"]
mod watching;
use watching::{Asked, Watching};

use mtgsim::autopilot::mana_window_stop::ManaWindowStop;
use mtgsim::cards::fixtures::{bend_the_other_pile, partition_reliquary, two_piles_fall};
use mtgsim::cards::printings::{do_or_die, grizzly_bears, holy_strength, make_an_example, whims_of_the_fates};
use mtgsim::decision::provider::ScriptedDecisionProvider;
use mtgsim::decision::question::{Question, DecisionOption};
use mtgsim::engine::actions::GameAction;
use mtgsim::objects::card_data::CardData;
use mtgsim::state::game_state::GameState;
use mtgsim::test_support::{game_of_seats_at_the_turn_of, put_in_hand, put_on_battlefield, test_ctx, cast};
use mtgsim::cards::printings::forest;
use mtgsim::types::ids::{ObjectId, PlayerId};
use mtgsim::types::mana::ManaType;
use mtgsim::words::display::question;

// ---------------------------------------------------------------------------
// The boards' tools
// ---------------------------------------------------------------------------

/// A separation question, for a script: the queue matches a kind by its
/// variant alone.
fn separating() -> Question {
    Question::SeparateIntoPiles { source: ObjectId::UNASSIGNED, is_secret_choice: false, choosing_for_player: 0, how_many_piles_to_make: 2, piles_already_made: Vec::new() }
}

/// A pile question, for a script.
fn choosing_a_pile() -> Question {
    Question::ChoosePile { source: ObjectId::UNASSIGNED, is_secret_choice: false, choosing_for_player: 0, how_many_piles_to_choose: 1, piles_already_chosen: Vec::new() }
}

fn objects(ids: &[ObjectId]) -> Vec<DecisionOption> {
    ids.iter().map(|id| DecisionOption::Object(*id)).collect()
}

fn pile(ids: &[ObjectId]) -> DecisionOption {
    DecisionOption::Pile(ids.to_vec())
}

/// Each question asked: who was asked, its kind, whom the answer is for, and
/// its options.
fn questions(asked: &Asked) -> Vec<(PlayerId, &'static str, PlayerId, Vec<DecisionOption>)> {
    let choosing_for_player = |question: &Question| match question {
        Question::SeparateIntoPiles { choosing_for_player, .. } | Question::ChoosePile { choosing_for_player, .. } => *choosing_for_player,
        other => panic!("only piles are asked here, and {other:?} was"),
    };
    asked.of_options.borrow().iter().map(|(player, question, options)| (*player, question.as_str(), choosing_for_player(question), options.clone())).collect()
}

/// Cast `card` from player 0's hand, paying from `pool`, its one target the
/// player `target`.
fn cast_targeting_player(game: &mut GameState, card: Arc<CardData>, pool: &[(ManaType, u64)], target: PlayerId) {
    let id = put_in_hand(game, card, 0);
    for (mana, amount) in pool {
        game.players[0].mana_pool.add(*mana, *amount);
    }
    let answers = ScriptedDecisionProvider::new();
    answers.expect_picks(Question::ChooseTargets { for_stack_object: id }, vec![DecisionOption::Player(target)]);
    game.cast_spell(0, id, &ManaWindowStop::new(answers)).expect("castable from exactly its cost");
}

fn on_the_battlefield<const N: usize>(game: &GameState, ids: [ObjectId; N]) -> [bool; N] {
    ids.map(|id| game.battlefield.contains_key(&id))
}

// ---------------------------------------------------------------------------
// Do or Die: you separate, the target player chooses
// ---------------------------------------------------------------------------

// COVERS-PARTIAL: ATOM-700.3a-001
// COVERS-PARTIAL: ATOM-700.3c-001
//
/// Its controller separates the target player's creatures, each offered
/// once and the last pile holding the rest, so each is in exactly one pile;
/// the target player chooses between the two piles, each offered by its
/// creatures; and the creatures of the pile chosen are destroyed. The other
/// pile's creature is the same object on the battlefield: separating moved
/// nothing. Its controller's own creature is in no pile.
#[test]
fn do_or_die_destroys_the_pile_its_target_player_chooses() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    let own = put_on_battlefield(&mut game, grizzly_bears(), 0);
    let [first, second, third] = [(); 3].map(|()| put_on_battlefield(&mut game, grizzly_bears(), 1));
    cast_targeting_player(&mut game, do_or_die(), &[(ManaType::Black, 2)], 1);
    let first_before = game.object_ref(first);

    let answers = ScriptedDecisionProvider::new();
    answers.expect_picks(separating(), objects(&[first]));
    answers.expect_picks(choosing_a_pile(), vec![pile(&[second, third])]);
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("it resolves");
    assert_eq!(
        questions(&asked),
        [
            (0, "SeparateIntoPiles", 0, objects(&[first, second, third])),
            (1, "ChoosePile", 1, vec![pile(&[first]), pile(&[second, third])]),
        ],
        "its controller separates, then the target player chooses"
    );
    assert_eq!(asked.picks_allowed.borrow()[0], (0, 3), "any of them in the first pile, none as well");
    assert_eq!(on_the_battlefield(&game, [own, first, second, third]), [true, true, false, false]);
    assert_eq!(game.object_ref(first), first_before, "the same existence, never moved and back (CR 400.7)");
}

// COVERS: ATOM-700.3d-001
//
/// A pile may hold nothing: its controller puts both creatures in one pile,
/// the target player is offered the empty pile beside it, and choosing it
/// destroys nothing.
#[test]
fn do_or_die_offers_an_empty_pile_and_destroys_nothing_when_it_is_chosen() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    let [first, second] = [(); 2].map(|()| put_on_battlefield(&mut game, grizzly_bears(), 1));
    cast_targeting_player(&mut game, do_or_die(), &[(ManaType::Black, 2)], 1);

    let answers = ScriptedDecisionProvider::new();
    answers.expect_picks(separating(), Vec::new());
    answers.expect_picks(choosing_a_pile(), vec![pile(&[])]);
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("it resolves");
    assert_eq!(questions(&asked)[1].3, [pile(&[]), pile(&[first, second])], "the empty pile is one of the two");
    assert_eq!(on_the_battlefield(&game, [first, second]), [true, true]);
}

/// Piles are told apart by their objects alone, so one creature makes one
/// separation wherever it goes, and the target player chooses between it and
/// the empty pile with nothing asked of its controller; with no creature,
/// the two empty piles are one answer, and nobody is asked anything.
#[test]
fn do_or_die_asks_nothing_that_has_one_answer() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    let only = put_on_battlefield(&mut game, grizzly_bears(), 1);
    cast_targeting_player(&mut game, do_or_die(), &[(ManaType::Black, 2)], 1);
    let answers = ScriptedDecisionProvider::new();
    answers.expect_picks(choosing_a_pile(), vec![pile(&[only])]);
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("it resolves");
    assert_eq!(questions(&asked), [(1, "ChoosePile", 1, vec![pile(&[only]), pile(&[])])], "one creature: only the pile is asked");
    assert_eq!(on_the_battlefield(&game, [only]), [false]);

    let mut game = game_of_seats_at_the_turn_of(2, 0);
    cast_targeting_player(&mut game, do_or_die(), &[(ManaType::Black, 2)], 1);
    let (seat, asked) = Watching::new(ScriptedDecisionProvider::new());
    game.resolve_top_of_stack(&seat).expect("it resolves");
    assert!(questions(&asked).is_empty(), "no creature: nothing is asked");
}

/// "The other pile" is what the separation put in a pile and the pile step
/// did not choose: the target player chooses the two-creature pile, those
/// are destroyed, and the creature in the other pile is tapped. Its
/// controller's own creature was in no pile and stays untapped.
#[test]
fn bend_the_other_pile_taps_the_pile_not_chosen() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    let own = put_on_battlefield(&mut game, grizzly_bears(), 0);
    let [first, second, third] = [(); 3].map(|()| put_on_battlefield(&mut game, grizzly_bears(), 1));
    cast_targeting_player(&mut game, bend_the_other_pile(), &[(ManaType::Blue, 1)], 1);

    let answers = ScriptedDecisionProvider::new();
    answers.expect_picks(separating(), objects(&[first]));
    answers.expect_picks(choosing_a_pile(), vec![pile(&[second, third])]);
    game.resolve_top_of_stack(&answers).expect("it resolves");
    assert_eq!(on_the_battlefield(&game, [own, first, second, third]), [true, true, false, false]);
    assert_eq!([own, first].map(|id| game.battlefield[&id].tapped), [false, true], "only the other pile is tapped");
}

// ---------------------------------------------------------------------------
// Two Piles Fall: more than one pile chosen
// ---------------------------------------------------------------------------

/// Two of three piles are chosen a pile at a time: the second question
/// offers only the piles not yet chosen and says which was, and the
/// creatures of both chosen piles are destroyed.
#[test]
fn two_piles_fall_asks_a_pile_at_a_time_among_those_not_chosen() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    let [first, second, third] = [(); 3].map(|()| put_on_battlefield(&mut game, grizzly_bears(), 1));
    cast_targeting_player(&mut game, two_piles_fall(), &[(ManaType::Black, 3)], 1);

    let answers = ScriptedDecisionProvider::new();
    answers.expect_picks(separating(), objects(&[first]));
    answers.expect_picks(separating(), objects(&[second]));
    answers.expect_picks(choosing_a_pile(), vec![pile(&[first])]);
    answers.expect_picks(choosing_a_pile(), vec![pile(&[third])]);
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("it resolves");
    let piles_asked: Vec<_> = questions(&asked).into_iter().filter(|(_, kind, _, _)| *kind == "ChoosePile").collect();
    assert_eq!(
        piles_asked,
        [
            (1, "ChoosePile", 1, vec![pile(&[first]), pile(&[second]), pile(&[third])]),
            (1, "ChoosePile", 1, vec![pile(&[second]), pile(&[third])]),
        ],
        "the target player is asked twice, the second time among the piles not chosen"
    );
    assert_eq!(on_the_battlefield(&game, [first, second, third]), [false, true, false]);

    let card = put_in_hand(&mut game, two_piles_fall(), 0);
    let second_question = Question::ChoosePile { source: card, is_secret_choice: false, choosing_for_player: 1, how_many_piles_to_choose: 2, piles_already_chosen: vec![vec![first]] };
    let words = question(&game, &second_question, 1);
    assert!(words.contains(" of the piles for ") && words.contains(": pile 2 of 2 (chosen: Grizzly Bears (#"), "{words}");
}

/// Choosing two of three piles can spare every creature: with both
/// creatures in one pile and two empty piles, the first question offers the
/// empty piles once, and the second offers the empty pile not yet chosen, so
/// choosing two empty piles destroys nothing. One question choosing two
/// options would offer the empty piles once and could not.
#[test]
fn two_piles_fall_can_choose_both_empty_piles() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    let [first, second] = [(); 2].map(|()| put_on_battlefield(&mut game, grizzly_bears(), 1));
    cast_targeting_player(&mut game, two_piles_fall(), &[(ManaType::Black, 3)], 1);

    let answers = ScriptedDecisionProvider::new();
    answers.expect_picks(separating(), objects(&[first, second]));
    answers.expect_picks(choosing_a_pile(), vec![pile(&[])]);
    answers.expect_picks(choosing_a_pile(), vec![pile(&[])]);
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("it resolves");
    let piles_asked: Vec<_> = questions(&asked).into_iter().filter(|(_, kind, _, _)| *kind == "ChoosePile").map(|(.., options)| options).collect();
    assert_eq!(piles_asked, [vec![pile(&[first, second]), pile(&[])], vec![pile(&[first, second]), pile(&[])]]);
    assert_eq!(on_the_battlefield(&game, [first, second]), [true, true]);
}

/// A separation into three asks for pile 2 with what pile 1 holds in its
/// words, so the player asked sees the piles made, an empty one too.
#[test]
fn a_later_piles_question_says_what_the_earlier_piles_hold() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    let bears = put_on_battlefield(&mut game, grizzly_bears(), 0);
    let whims = put_in_hand(&mut game, whims_of_the_fates(), 0);
    let asking = |piles_already_made| Question::SeparateIntoPiles { source: whims, is_secret_choice: false, choosing_for_player: 0, how_many_piles_to_make: 3, piles_already_made };
    let after_one_creature = question(&game, &asking(vec![vec![bears]]), 0);
    assert!(after_one_creature.contains(": choose pile 2 (pile 1 is Grizzly Bears (#"), "{after_one_creature}");
    assert!(after_one_creature.ends_with("; pile 3 gets the rest)"), "{after_one_creature}");
    let after_an_empty_pile = question(&game, &asking(vec![Vec::new()]), 0);
    assert!(after_an_empty_pile.ends_with(": choose pile 2 (pile 1 is empty; pile 3 gets the rest)"), "{after_an_empty_pile}");
}

// ---------------------------------------------------------------------------
// A separation's source is among what it separates
// ---------------------------------------------------------------------------

// COVERS-PARTIAL: ATOM-700.3a-001
//
/// Every object a separation names goes in a pile, its own source as well:
/// CR 115.5 keeps a spell or ability from targeting itself, and a
/// separation targets nothing. Partition Reliquary separates its
/// controller's permanents as it enters, itself among them, and the pile it
/// is put in is sacrificed.
#[test]
fn a_separation_puts_its_own_source_in_a_pile() {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    let bears = put_on_battlefield(&mut game, grizzly_bears(), 0);
    let reliquary = cast(partition_reliquary()).paying_with(&[(ManaType::Colorless, 2)]).on(&mut game);
    game.resolve_top_of_stack(&ScriptedDecisionProvider::new()).expect("it resolves and enters");
    game.place_pending_triggers(&ScriptedDecisionProvider::new()).expect("its trigger is placed");

    let answers = ScriptedDecisionProvider::new();
    answers.expect_picks(separating(), objects(&[reliquary]));
    answers.expect_picks(choosing_a_pile(), vec![pile(&[reliquary])]);
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("the trigger resolves");
    assert_eq!(questions(&asked)[0], (0, "SeparateIntoPiles", 0, objects(&[bears, reliquary])), "the artifact is separated too");
    assert_eq!(on_the_battlefield(&game, [bears, reliquary]), [true, false]);
}

// ---------------------------------------------------------------------------
// Make an Example: each opponent separates, you choose for each
// ---------------------------------------------------------------------------

// RULING: Make an Example #1 - "“Their chosen pile” means the pile of their
//   permanents that you chose; it doesn't mean that they get to choose a
//   pile."
//
/// Each opponent separates their own creatures, from the active player in
/// turn order; its controller then chooses once for each opponent, among
/// that opponent's piles alone, and each opponent sacrifices the creatures
/// in the pile chosen for them. An opponent with one creature is not asked
/// to separate it.
#[test]
fn make_an_example_has_you_choose_each_opponents_pile() {
    let mut game = game_of_seats_at_the_turn_of(3, 0);
    let own = put_on_battlefield(&mut game, grizzly_bears(), 0);
    let [kept, sacrificed] = [(); 2].map(|()| put_on_battlefield(&mut game, grizzly_bears(), 1));
    let alone = put_on_battlefield(&mut game, grizzly_bears(), 2);
    cast(make_an_example()).paying_with(&[(ManaType::Black, 4)]).on(&mut game);

    let answers = ScriptedDecisionProvider::new();
    answers.expect_picks(separating(), objects(&[kept]));
    answers.expect_picks(choosing_a_pile(), vec![pile(&[sacrificed])]);
    answers.expect_picks(choosing_a_pile(), vec![pile(&[alone])]);
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("it resolves");
    assert_eq!(
        questions(&asked),
        [
            (1, "SeparateIntoPiles", 1, objects(&[kept, sacrificed])),
            (0, "ChoosePile", 1, vec![pile(&[kept]), pile(&[sacrificed])]),
            (0, "ChoosePile", 2, vec![pile(&[alone]), pile(&[])]),
        ],
        "player 1 separates, player 2's one creature is not asked, and you choose for each"
    );
    assert_eq!(on_the_battlefield(&game, [own, kept, sacrificed, alone]), [true, true, false, false]);
}

// ---------------------------------------------------------------------------
// Whims of the Fates: each separates, a pile drawn at random for each
// ---------------------------------------------------------------------------

/// Whims of the Fates cast by player 0 on a board from `seed`, each player
/// separating as `separations` answers in turn; what each of `watched` is
/// on the battlefield after it resolves and state-based actions are checked.
fn whims_of_the_fates_on_seed<const N: usize>(
    seed: u64,
    board: impl Fn(&mut GameState) -> ([ObjectId; N], Vec<Vec<ObjectId>>),
) -> [bool; N] {
    let mut game = game_of_seats_at_the_turn_of(2, 0);
    game.reseed(seed);
    let (watched, separations) = board(&mut game);
    cast(whims_of_the_fates()).paying_with(&[(ManaType::Red, 6)]).on(&mut game);
    let answers = ScriptedDecisionProvider::new();
    for separation in &separations {
        answers.expect_picks(separating(), objects(separation));
    }
    let (seat, asked) = Watching::new(answers);
    game.resolve_top_of_stack(&seat).expect("it resolves");
    assert!(questions(&asked).iter().all(|(_, kind, _, _)| *kind == "SeparateIntoPiles"), "no pile is asked: each is drawn");
    game.check_state_based_actions_loop(&ScriptedDecisionProvider::new()).expect("state-based actions");
    on_the_battlefield(&game, watched)
}

// RULING: Whims of the Fates #2 - "You may put Auras or Equipment into one
//   pile and the creatures they were attached to into a different pile."
//
/// Each player separates their permanents into three piles, and a pile is
/// drawn for each: its controller's three
/// piles hold a creature, the Aura on it and a land, each drawn on some
/// seed, and only the pile drawn is sacrificed, the Aura falling off
/// (CR 704.5m) when its creature's pile is drawn. The opponent's one
/// creature is in a pile without a question, and is sacrificed or not by
/// the draw for them.
#[test]
fn whims_of_the_fates_sacrifices_each_players_pile_drawn_at_random() {
    let board = |game: &mut GameState| {
        let creature = put_on_battlefield(game, grizzly_bears(), 0);
        let aura = put_on_battlefield(game, holy_strength(), 0);
        game.execute_action(GameAction::Attach { attachment: aura, host: creature }, &test_ctx()).expect("it attaches");
        let land = put_on_battlefield(game, forest(), 0);
        let theirs = put_on_battlefield(game, grizzly_bears(), 1);
        ([creature, aura, land, theirs], vec![vec![creature], vec![aura]])
    };
    let outcomes: Vec<[bool; 4]> = (0..30).map(|seed| whims_of_the_fates_on_seed(seed, board)).collect();
    let yours = |outcome: &[bool; 4]| [outcome[0], outcome[1], outcome[2]];
    let each_pile_drawn = [[false, false, true], [true, false, true], [true, true, false]];
    assert!(outcomes.iter().all(|outcome| each_pile_drawn.contains(&yours(outcome))), "one pile of yours each time: {outcomes:?}");
    for drawn in each_pile_drawn {
        assert!(outcomes.iter().any(|outcome| yours(outcome) == drawn), "{drawn:?} on no seed: {outcomes:?}");
    }
    for theirs in [true, false] {
        assert!(outcomes.iter().any(|outcome| outcome[3] == theirs), "the opponent's creature is never {theirs}: {outcomes:?}");
    }
}

// RULING: Whims of the Fates #1 - "To choose a pile at random, each pile
//   must have an equal chance of being chosen. There are many ways to do
//   this, including assigning each pile a number and rolling a die."
// RULING: Whims of the Fates #3 - "If you put all permanents you control
//   into one pile, you’ll have a two-thirds chance of not having to
//   sacrifice any permanents, but a one-third chance of having to sacrifice
//   all of them."
//
/// Each pile is drawn by its place among the three, so the two empty piles
/// beside a pile of everything are two chances, not one: across 90 seeds and
/// both players, everything is sacrificed about one draw in three, never
/// one in two.
#[test]
fn whims_of_the_fates_draws_each_pile_by_its_place() {
    let board = |game: &mut GameState| {
        let creature = put_on_battlefield(game, grizzly_bears(), 0);
        let land = put_on_battlefield(game, forest(), 0);
        let theirs = put_on_battlefield(game, grizzly_bears(), 1);
        ([creature, land, theirs], vec![vec![creature, land]])
    };
    let mut sacrificed = 0;
    for seed in 0..90 {
        let [creature, land, theirs] = whims_of_the_fates_on_seed(seed, board);
        assert_eq!(creature, land, "everything is in one pile");
        sacrificed += usize::from(!creature) + usize::from(!theirs);
    }
    assert!((40..75).contains(&sacrificed), "{sacrificed} of 180 draws took the pile of everything: one in three is 60, one in two 90");
}
