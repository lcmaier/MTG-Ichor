use super::*;
use crate::state::game_state::GameState;
use crate::decision::provider::ScriptedDecisionProvider;
use std::collections::HashMap;
use crate::state::battlefield::AttackTarget;
use crate::types::ids::{ObjectId, ObjectOrPlayerId, PlayerId};
use crate::types::mana::{ManaCost, ManaType};
use crate::oracle::x_values::{LegalXValues, OfferedNumbers};
use crate::decision::question::{Reask, Question, DecisionOption};
use crate::decision::provider::{DecisionProvider, PriorityAction};

fn test_game_state() -> GameState {
    GameState::new(2, 20)
}

// --- pick_n basic ---

#[test]
fn test_pick_n_returns_correct_index() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let land = crate::types::ids::new_object_id();
    dp.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::PlayLand(land))]);

    let actions = vec![PriorityAction::Pass, PriorityAction::PlayLand(land)];
    let result = ask_choose_priority_action(&dp, &game, 0, &actions, &Reask::No);
    assert!(matches!(result, PriorityAction::PlayLand(_)));
}

// --- pick_number basic ---

#[test]
fn test_pick_number_returns_value() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let source = crate::types::ids::new_object_id();
    dp.expect_number(
        Question::ChooseXValue { source, legal_x_values: Box::new(LegalXValues::zero_through(5)) },
        5,
    );
    let result = ask_choose_x_value(&dp, &game, 0, source, LegalXValues::zero_through(5));
    assert_eq!(result, 5);
}

// --- a division among targets ---

/// Arc Lightning at three creatures: 3, 0, 0 leaves two with no share and
/// is not legal, and 1 each is the one split there is, so the player is
/// never asked (CR 601.2d's "at least one").
// COVERS: ATOM-601.2d-002
#[test]
fn three_among_three_targets_refuses_a_target_with_no_share() {
    let each_at_least_one = [1, 1, 1];
    let refused = try_validate_allocation(&[3, 0, 0], 3, &each_at_least_one, None).expect_err("two targets have no share");
    assert_eq!(refused, "allocated 0 to bucket 1 but minimum is 1");
    assert_eq!(who_answers_allocation(3, &each_at_least_one, None), WhoAnswers::Engine { only_legal_answer: vec![1, 1, 1] });
}

// --- allocate basic ---

#[test]
fn test_allocate_returns_distribution() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let id_a = crate::types::ids::new_object_id();
    let id_b = crate::types::ids::new_object_id();
    dp.expect_allocation(
        Question::AssignCombatDamage { attacker_id: id_a },
        vec![(DecisionOption::Object(id_a), 2), (DecisionOption::Object(id_b), 1)],
    );
    let result = ask_assign_combat_damage(&dp, &game, 0, id_a, &[id_a, id_b], 3);
    assert_eq!(result, vec![(id_a, 2), (id_b, 1)]);
}

// --- allocate with per-bucket minimums (trample) ---

#[test]
fn test_trample_allocation_respects_per_bucket_mins() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let attacker = crate::types::ids::new_object_id();
    let blocker_a = crate::types::ids::new_object_id();
    let blocker_b = crate::types::ids::new_object_id();
    // 5 power, blocker A needs 2 lethal, blocker B needs 1 lethal
    // DP assigns: 2 to A, 1 to B, 2 overflow to player
    dp.expect_allocation(
        Question::AssignTrampleDamage {
            attacker_id: attacker,
            attacked_player_or_permanent: ObjectOrPlayerId::Player(1),
        },
        vec![(DecisionOption::Object(blocker_a), 2), (DecisionOption::Object(blocker_b), 1), (DecisionOption::Player(1), 2)],
    );
    let (blockers, overflow) = ask_assign_trample_damage(
        &dp, &game, 0, attacker,
        &[blocker_a, blocker_b],
        ObjectOrPlayerId::Player(1),
        5,
        &[2, 1], // per-blocker lethal minimums
        None,
    );
    assert_eq!(blockers, vec![(blocker_a, 2), (blocker_b, 1)]);
    assert_eq!(overflow, 2);
}

#[test]
#[should_panic(expected = "DP allocated 1 to bucket 0 but minimum is 2")]
fn test_trample_rejects_below_per_bucket_min() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let attacker = crate::types::ids::new_object_id();
    let blocker = crate::types::ids::new_object_id();
    // DP violates: assigns only 1 to blocker that needs 2 lethal
    dp.expect_allocation(
        Question::AssignTrampleDamage {
            attacker_id: attacker,
            attacked_player_or_permanent: ObjectOrPlayerId::Player(1),
        },
        vec![(DecisionOption::Object(blocker), 1), (DecisionOption::Player(1), 4)],
    );
    let _ = ask_assign_trample_damage(
        &dp, &game, 0, attacker,
        &[blocker],
        ObjectOrPlayerId::Player(1),
        5,
        &[2], // blocker needs at least 2
        None,
    );
}

// --- the generic split's clamped maxima ---
//
// The clamp is pinned from both sides, because subtracting the pips *twice*
// would be as wrong as not subtracting them at all. Below: a color whose
// pips claim all of it is offered zero, and a color with surplus beyond its
// pips is still offered the surplus. `allocate_at_decision_boundary` names the number
// in its panic, so the first half needs no instrumentation — the DP tries
// a split past the clamp, and the message says what the max was.

/// `{1}{G}{U}` against one Green, one Blue and one Red: the Green is spoken
/// for by the `{G}` pip, so putting the generic mana there is not on the
/// menu. The old prompt offered the pool's amounts — [1, 1, 1] — which is
/// exactly how a DP named a split `ManaPool::pay` refused and CR 601.2
/// rewound the cast for.
///
/// With both pips clamped to zero the Red is the only bucket left, so the
/// engine answers without asking and the scripted provider is never
/// touched.
#[test]
fn test_generic_split_refuses_a_color_its_own_pips_need() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let cost = ManaCost::build(&[ManaType::Green, ManaType::Blue], 1);
    // Buckets are `ManaType`-ordered: Blue, Red, Green. Bucket 2 is the Green.
    let available = [(ManaType::Blue, 1), (ManaType::Red, 1), (ManaType::Green, 1)];

    let alloc = ask_choose_mana_types_to_pay_generic(&dp, &game, 0, ObjectId::UNASSIGNED, &cost, &available, 1);

    assert_eq!(alloc, HashMap::from([(ManaType::Red, 1)]));
}

/// The same cost from `{G}{G}{U}`: the second Green is surplus, so it is
/// still offered and still pays. This is the other side of the clamp — it
/// subtracts the pips once, not to zero.
#[test]
fn test_generic_split_offers_a_color_s_surplus_beyond_its_pips() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let cost = ManaCost::build(&[ManaType::Green, ManaType::Blue], 1);
    let available = [(ManaType::Blue, 1), (ManaType::Green, 2)];
    // The surplus Green is the only bucket with room, so this is the only
    // legal answer rather than a scripted one.

    let alloc = ask_choose_mana_types_to_pay_generic(&dp, &game, 0, ObjectId::UNASSIGNED, &cost, &available, 1);

    assert_eq!(alloc, HashMap::from([(ManaType::Green, 1)]));
}

/// A `{C}` pip is clamped the same way a colored one is — `ManaPool::pay`
/// makes no distinction, and `ManaCost::build` writes it as
/// `ManaSymbol::Colorless` rather than `Colored(ManaType::Colorless)`.
///
/// The clamp leaves one bucket able to take the generic mana, so the answer
/// is the only legal one and no provider sees it: a `ScriptedDecisionProvider` with
/// nothing scripted would panic on any call, which is what says the prompt
/// is gone as well as that the clamp held.
#[test]
fn test_generic_split_clamps_a_colorless_pip() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let cost = ManaCost::build(&[ManaType::Colorless], 1);
    // Red, then Colorless. Bucket 1 is the Colorless, and the {C} pip has it.
    let available = [(ManaType::Red, 1), (ManaType::Colorless, 1)];

    let alloc = ask_choose_mana_types_to_pay_generic(&dp, &game, 0, ObjectId::UNASSIGNED, &cost, &available, 1);

    assert_eq!(alloc, HashMap::from([(ManaType::Red, 1)]));
}

/// The random agent does not clamp for itself, so this is the statement
/// that the engine's maxima are what keeps every split payable.
///
/// **The board gives it a real choice**, which is what makes this a test of
/// the agent rather than of `who_answers_allocation`: `{1}{G}{U}` against two
/// Blue, one Red and two Green leaves every bucket a surplus of one, so the
/// provider is asked. Over 50 seeds no answer ever spends mana a pip is
/// owed — one unit, and never more than the surplus of the type it
/// lands on.
#[test]
fn test_random_dp_generic_split_spends_only_the_surplus() {
    use crate::autopilot::random::RandomDecisionProvider;

    let game = test_game_state();
    let cost = ManaCost::build(&[ManaType::Green, ManaType::Blue], 1);
    let available = [(ManaType::Blue, 2), (ManaType::Red, 1), (ManaType::Green, 2)];
    let surplus = HashMap::from([
        (ManaType::Blue, 1u64),
        (ManaType::Red, 1),
        (ManaType::Green, 1),
    ]);
    for seed in 0..50u64 {
        let dp = RandomDecisionProvider::seeded(seed);
        let alloc = ask_choose_mana_types_to_pay_generic(&dp, &game, 0, ObjectId::UNASSIGNED, &cost, &available, 1);
        assert_eq!(alloc.values().sum::<u64>(), 1, "seed {seed}");
        for (mana_type, amount) in &alloc {
            assert!(amount <= &surplus[mana_type], "seed {seed}: {mana_type:?} over surplus");
        }
    }
}

// --- ask_declare_attackers roundtrip ---

#[test]
fn test_ask_choose_attackers_roundtrip() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let id_a = crate::types::ids::new_object_id();
    let id_b = crate::types::ids::new_object_id();

    dp.expect_picks(
        Question::DeclareAttackers,
        vec![
            DecisionOption::SingleAttackDeclaration { attacker: id_a, attacked_player_or_permanent: AttackTarget::Player(1) },
            DecisionOption::SingleAttackDeclaration { attacker: id_b, attacked_player_or_permanent: AttackTarget::Player(1) },
        ],
    );
    let legal = vec![
        (id_a, AttackTarget::Player(1)),
        (id_b, AttackTarget::Player(1)),
    ];
    let result = ask_declare_attackers(&dp, &game, 0, &legal);
    assert_eq!(result.len(), 2);
    assert_eq!(result[0].0, id_a);
    assert_eq!(result[1].0, id_b);
}

// --- ask_choose_x_value roundtrip ---

#[test]
fn test_ask_choose_x_value_roundtrip() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let source = crate::types::ids::new_object_id();
    dp.expect_number(
        Question::ChooseXValue { source, legal_x_values: Box::new(LegalXValues::zero_through(3)) },
        3,
    );
    let result = ask_choose_x_value(&dp, &game, 0, source, LegalXValues::zero_through(3));
    assert_eq!(result, 3);
}

// --- Validation tests ---

/// A provider whose answer is fixed when it is built, well formed or not, so
/// a test can put a malformed answer at the decision boundary.
enum FixedAnswer {
    Picks(Vec<usize>),
    Number(u64),
    Allocation(Vec<u64>),
    Order(Vec<usize>),
}

impl DecisionProvider for FixedAnswer {
    fn pick_n(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, _: &[DecisionOption], _: (usize, usize)) -> Vec<usize> {
        let FixedAnswer::Picks(picks) = self else { panic!("built with another shape of answer") };
        picks.clone()
    }

    fn pick_number(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, _: u64, _: u64) -> u64 {
        let FixedAnswer::Number(number) = self else { panic!("built with another shape of answer") };
        *number
    }

    fn allocate(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, _: u64, _: &[DecisionOption], _: &[u64], _: Option<&[u64]>) -> Vec<u64> {
        let FixedAnswer::Allocation(allocation) = self else { panic!("built with another shape of answer") };
        allocation.clone()
    }

    fn choose_ordering(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, _: &[DecisionOption]) -> Vec<usize> {
        let FixedAnswer::Order(order) = self else { panic!("built with another shape of answer") };
        order.clone()
    }
}

/// `count` options nothing tells apart, for a check that reads only how many
/// there are.
fn interchangeable_options(count: usize) -> Vec<DecisionOption> {
    (0..count).map(|_| DecisionOption::Object(crate::types::ids::new_object_id())).collect()
}

/// Any question: the decision boundary reads its kind only to log it.
fn any_question() -> Question {
    Question::ChoosePriorityAction
}

#[test]
#[should_panic(expected = "DP returned index 5 but only 2 options available")]
fn test_validation_rejects_out_of_bounds() {
    pick_n_at_decision_boundary(&FixedAnswer::Picks(vec![5]), &test_game_state(), 0, &any_question(), &Reask::No, &interchangeable_options(2), (1, 1));
}

#[test]
#[should_panic(expected = "DP returned 2 selections, expected 1-1")]
fn test_validation_rejects_wrong_count() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let land = crate::types::ids::new_object_id();
    dp.expect_picks(
        Question::ChoosePriorityAction,
        vec![DecisionOption::PriorityAction(PriorityAction::Pass), DecisionOption::PriorityAction(PriorityAction::PlayLand(land))],
    );
    let actions = vec![PriorityAction::Pass, PriorityAction::PlayLand(land)];
    let _ = ask_choose_priority_action(&dp, &game, 0, &actions, &Reask::No);
}

#[test]
#[should_panic(expected = "allocation sum is 4 but total should be 3")]
fn test_validation_rejects_bad_allocation_sum() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let id_a = crate::types::ids::new_object_id();
    let id_b = crate::types::ids::new_object_id();
    dp.expect_allocation(
        Question::AssignCombatDamage { attacker_id: id_a },
        vec![(DecisionOption::Object(id_a), 2), (DecisionOption::Object(id_b), 2)],
    );
    let _ = ask_assign_combat_damage(&dp, &game, 0, id_a, &[id_a, id_b], 3);
}

// --- ScriptedDP kind mismatch ---

#[test]
#[should_panic(expected = "kind mismatch")]
fn test_scripted_wrong_kind_panics() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    dp.expect_picks(Question::DeclareAttackers, vec![]);
    // Engine asks for ChoosePriorityAction but we expected DeclareAttackers
    let actions = vec![PriorityAction::Pass];
    let _ = ask_choose_priority_action(&dp, &game, 0, &actions, &Reask::No);
}

// --- ScriptedDP unconsumed expectations ---

#[test]
#[should_panic(expected = "unconsumed expectation")]
fn test_scripted_unconsumed_panics() {
    let dp = ScriptedDecisionProvider::new();
    dp.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::Pass)]);
    dp.expect_picks(Question::DeclareAttackers, vec![]);
    // Only consume one
    let game = test_game_state();
    let actions = vec![PriorityAction::Pass];
    let _ = ask_choose_priority_action(&dp, &game, 0, &actions, &Reask::No);
    // dp drops here with 1 remaining expectation → panic
}

// --- ScriptedDP empty queue ---

#[test]
#[should_panic(expected = "no scripted response in queue")]
fn test_scripted_empty_queue_panics() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let actions = vec![PriorityAction::Pass];
    let _ = ask_choose_priority_action(&dp, &game, 0, &actions, &Reask::No);
}

// --- DecisionProviderDispatcher routing ---

#[test]
fn test_dispatch_routes_by_player() {
    use crate::decision::provider::DecisionProviderDispatcher;

    let dp0 = ScriptedDecisionProvider::new();
    let dp1 = ScriptedDecisionProvider::new();

    // Player 0 passes, and player 1 plays the land
    let land = crate::types::ids::new_object_id();
    dp0.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::Pass)]);
    dp1.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::PlayLand(land))]);

    let dispatch = DecisionProviderDispatcher::new(vec![
        Box::new(dp0),
        Box::new(dp1),
    ]);

    let game = test_game_state();
    let actions = vec![PriorityAction::Pass, PriorityAction::PlayLand(land)];

    let result0 = ask_choose_priority_action(&dispatch, &game, 0, &actions, &Reask::No);
    assert!(matches!(result0, PriorityAction::Pass));
    let result1 = ask_choose_priority_action(&dispatch, &game, 1, &actions, &Reask::No);
    assert!(matches!(result1, PriorityAction::PlayLand(_)));
}

// --- RandomDecisionProvider generic trait ---

#[test]
fn test_random_pick_n_respects_bounds() {
    use crate::autopilot::random::RandomDecisionProvider;

    let dp = RandomDecisionProvider::new();
    let game = test_game_state();

    let question = Question::DeclareAttackers;
    let options = vec![
        DecisionOption::Object(crate::types::ids::new_object_id()),
        DecisionOption::Object(crate::types::ids::new_object_id()),
        DecisionOption::Object(crate::types::ids::new_object_id()),
    ];

    // Run multiple times to exercise random selection
    for _ in 0..20 {
        let result = dp.pick_n(&game, 0, &question, &Reask::No, &options, (1, 2));
        assert!(
            !result.is_empty() && result.len() <= 2,
            "pick_n returned {} selections, expected 1-2",
            result.len()
        );
        for &idx in &result {
            assert!(idx < options.len(), "index {} out of range", idx);
        }
        // Check no duplicates
        let mut unique = result.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), result.len(), "duplicates in pick_n result");
    }
}

#[test]
fn test_random_pick_n_exact_bounds() {
    use crate::autopilot::random::RandomDecisionProvider;

    let dp = RandomDecisionProvider::new();
    let game = test_game_state();

    let question = Question::ChoosePriorityAction;
    let options = vec![
        DecisionOption::PriorityAction(PriorityAction::Pass),
        DecisionOption::PriorityAction(PriorityAction::Pass),
    ];

    // When bounds are (1,1), always returns exactly 1
    for _ in 0..10 {
        let result = dp.pick_n(&game, 0, &question, &Reask::No, &options, (1, 1));
        assert_eq!(result.len(), 1);
    }
}

/// Tamiyo, Compleated Sage's −X over cards of mana value 0, 1, 4, 6 and
/// 7: a set with gaps, which only a rule
/// cuts. No built rule does, so the set is handed to the ask here.
fn tamiyo() -> LegalXValues {
    LegalXValues { offered: OfferedNumbers::Set(vec![0, 1, 4, 6, 7]), ..LegalXValues::zero_through(7) }
}

/// The random agent answers a set with gaps only from it, and in time
/// with each of its values.
#[test]
fn the_random_agent_answers_a_set_of_x_only_from_the_set() {
    use crate::autopilot::random::RandomDecisionProvider;
    let game = test_game_state();
    let source = crate::types::ids::new_object_id();
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..64 {
        let dp = RandomDecisionProvider::seeded(seed);
        let x = ask_choose_x_value(&dp, &game, 0, source, tamiyo());
        assert!([0, 1, 4, 6, 7].contains(&x), "seed {seed} answered {x}");
        seen.insert(x);
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), vec![0, 1, 4, 6, 7]);
}

/// A scripted number answers the set by value, as it answers an interval.
#[test]
fn a_scripted_number_answers_a_set_of_x_by_value() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let source = crate::types::ids::new_object_id();
    dp.expect_number(Question::ChooseXValue { source, legal_x_values: Box::new(tamiyo()) }, 4);
    assert_eq!(ask_choose_x_value(&dp, &game, 0, source, tamiyo()), 4);
}

/// One legal value is announced without asking: a provider with nothing
/// scripted would panic if it were asked.
#[test]
fn one_legal_x_is_announced_without_asking() {
    let dp = ScriptedDecisionProvider::new();
    let game = test_game_state();
    let source = crate::types::ids::new_object_id();
    assert_eq!(ask_choose_x_value(&dp, &game, 0, source, LegalXValues::zero_through(0)), 0);
    let only_four = LegalXValues { offered: OfferedNumbers::Set(vec![4]), ..LegalXValues::zero_through(4) };
    assert_eq!(ask_choose_x_value(&dp, &game, 0, source, only_four), 4);
}

/// A decision log's line for the set names the number, as the log writes
/// every option, so a replay finds it by value.
#[test]
fn a_replayed_line_answers_a_set_of_x_by_value() {
    use crate::scenario::position_word;
    use crate::state::decision_log::{AnswerLine, Chosen};
    let game = test_game_state();
    let source = crate::types::ids::new_object_id();
    let line = AnswerLine {
        number: 1,
        turn: game.turn_number,
        step: position_word(game.phase),
        player: 0,
        kind: "ChooseXValue".to_string(),
        only_legal: false,
        chosen: Chosen::Picks(vec![DecisionOption::Number(6).as_logged(&game)]),
    };
    let replay = crate::state::decision_log::Replay::new(vec![line]);
    assert_eq!(ask_choose_x_value(&replay, &game, 0, source, tamiyo()), 6);
    assert_eq!(replay.remaining(), 0);
}

#[test]
fn test_random_allocate_sums_correctly() {
    use crate::autopilot::random::RandomDecisionProvider;

    let dp = RandomDecisionProvider::new();
    let game = test_game_state();

    let question = Question::AssignCombatDamage {
        attacker_id: crate::types::ids::new_object_id(),
    };
    let buckets = vec![
        DecisionOption::Object(crate::types::ids::new_object_id()),
        DecisionOption::Object(crate::types::ids::new_object_id()),
    ];
    let mins = vec![0, 0];

    for _ in 0..20 {
        let alloc = dp.allocate(&game, 0, &question, &Reask::No, 5, &buckets, &mins, None);
        assert_eq!(alloc.len(), 2);
        assert_eq!(alloc.iter().sum::<u64>(), 5, "allocate sum must equal total");
    }
}

#[test]
fn test_random_allocate_respects_minimums() {
    use crate::autopilot::random::RandomDecisionProvider;

    let dp = RandomDecisionProvider::new();
    let game = test_game_state();

    let question = Question::AssignTrampleDamage {
        attacker_id: crate::types::ids::new_object_id(),
        attacked_player_or_permanent: crate::types::ids::ObjectOrPlayerId::Player(1),
    };
    let buckets = vec![
        DecisionOption::Object(crate::types::ids::new_object_id()),
        DecisionOption::Player(1),
    ];
    let mins = vec![3, 0]; // First bucket needs at least 3

    for _ in 0..20 {
        let alloc = dp.allocate(&game, 0, &question, &Reask::No, 5, &buckets, &mins, None);
        assert_eq!(alloc.len(), 2);
        assert_eq!(alloc.iter().sum::<u64>(), 5);
        assert!(alloc[0] >= 3, "bucket 0 must have at least 3, got {}", alloc[0]);
    }
}

// ===========================================================================
// SPECIAL-5: Class A — a malformed answer at the decision boundary
// ===========================================================================

#[test]
#[should_panic(expected = "DP returned 2 allocations but 3 buckets provided")]
fn test_validation_rejects_wrong_bucket_count() {
    let alloc = vec![1u64, 2];
    let mins = vec![0u64; 3];
    allocate_at_decision_boundary(&FixedAnswer::Allocation(alloc), &test_game_state(), 0, &any_question(), &Reask::No, 3, &interchangeable_options(3), &mins, None);
}

#[test]
#[should_panic(expected = "per_bucket_mins length 2 != buckets length 3")]
fn test_validation_rejects_mismatched_mins_length() {
    let alloc = vec![1u64, 1, 1];
    let mins = vec![0u64; 2]; // wrong length
    allocate_at_decision_boundary(&FixedAnswer::Allocation(alloc), &test_game_state(), 0, &any_question(), &Reask::No, 3, &interchangeable_options(3), &mins, None);
}

#[test]
#[should_panic(expected = "per_bucket_maxs length 2 != buckets length 3")]
fn test_validation_rejects_mismatched_maxs_length() {
    let alloc = vec![1u64, 1, 1];
    let mins = vec![0u64; 3];
    let maxs = vec![3u64; 2]; // wrong length
    allocate_at_decision_boundary(&FixedAnswer::Allocation(alloc), &test_game_state(), 0, &any_question(), &Reask::No, 3, &interchangeable_options(3), &mins, Some(&maxs));
}

#[test]
#[should_panic(expected = "DP allocated 5 to bucket 1 but maximum is 3")]
fn test_validation_rejects_above_per_bucket_max() {
    let alloc = vec![0u64, 5];
    let mins = vec![0u64, 0];
    let maxs = vec![10u64, 3];
    allocate_at_decision_boundary(&FixedAnswer::Allocation(alloc), &test_game_state(), 0, &any_question(), &Reask::No, 5, &interchangeable_options(2), &mins, Some(&maxs));
}

/// The three shapes `who_answers_allocation` answers, and the four it does not.
///
/// The four are the half that matters: an answer it gives is used
/// without `try_validate_allocation` running at all, so an infeasible input it
/// answered would be a silent wrong split: the unpayable split the generic
/// part's maximums exist to prevent, reached from the other side.
#[test]
fn the_engine_answers_an_allocation_only_when_one_split_is_legal() {
    // Nothing left over the minimums.
    assert_eq!(who_answers_allocation(3, &[1, 2], None), WhoAnswers::Engine { only_legal_answer: vec![1, 2] });
    // One bucket free to take the remainder.
    assert_eq!(who_answers_allocation(3, &[0, 0], Some(&[0, 5])), WhoAnswers::Engine { only_legal_answer: vec![0, 3] });
    // Nothing spare under the maxima.
    assert_eq!(who_answers_allocation(5, &[0, 0], Some(&[2, 3])), WhoAnswers::Engine { only_legal_answer: vec![2, 3] });

    // A real choice: two free buckets with room to spare.
    assert_eq!(who_answers_allocation(1, &[0, 0], Some(&[1, 1])), WhoAnswers::DecisionProvider);
    assert_eq!(who_answers_allocation(2, &[0, 0], None), WhoAnswers::DecisionProvider);
    // The minimums already exceed the total.
    assert_eq!(who_answers_allocation(1, &[1, 1], None), WhoAnswers::DecisionProvider);
    // The one free bucket cannot hold the remainder.
    assert_eq!(who_answers_allocation(5, &[0, 0], Some(&[0, 2])), WhoAnswers::DecisionProvider);
    // Bounds that disagree, and bounds that do not line up with the buckets.
    assert_eq!(who_answers_allocation(1, &[2, 0], Some(&[1, 4])), WhoAnswers::DecisionProvider);
    assert_eq!(who_answers_allocation(1, &[0, 0], Some(&[1])), WhoAnswers::DecisionProvider);
}

#[test]
#[should_panic(expected = "DP returned duplicate index 1")]
fn test_validation_rejects_duplicate_pick_n_index() {
    pick_n_at_decision_boundary(&FixedAnswer::Picks(vec![1, 1]), &test_game_state(), 0, &any_question(), &Reask::No, &interchangeable_options(3), (2, 2));
}

#[test]
#[should_panic(expected = "DP returned 0 selections, expected 1-2")]
fn test_validation_rejects_count_below_min() {
    pick_n_at_decision_boundary(&FixedAnswer::Picks(Vec::new()), &test_game_state(), 0, &any_question(), &Reask::No, &interchangeable_options(5), (1, 2));
}

#[test]
#[should_panic(expected = "DP returned 5 but range is [0, 3]")]
fn test_validation_pick_number_above_max() {
    pick_number_at_decision_boundary(&FixedAnswer::Number(5), &test_game_state(), 0, &any_question(), &Reask::No, 0, 3);
}

#[test]
#[should_panic(expected = "DP returned 1 but range is [3, 10]")]
fn test_validation_pick_number_below_min() {
    pick_number_at_decision_boundary(&FixedAnswer::Number(1), &test_game_state(), 0, &any_question(), &Reask::No, 3, 10);
}

#[test]
#[should_panic(expected = "DP returned 2 indices but 3 items to order")]
fn test_validation_ordering_wrong_length() {
    choose_ordering_at_decision_boundary(&FixedAnswer::Order(vec![0, 1]), &test_game_state(), 0, &any_question(), &Reask::No, &interchangeable_options(3));
}

#[test]
#[should_panic(expected = "DP returned duplicate index 1 in ordering")]
fn test_validation_ordering_duplicate() {
    choose_ordering_at_decision_boundary(&FixedAnswer::Order(vec![0, 1, 1]), &test_game_state(), 0, &any_question(), &Reask::No, &interchangeable_options(3));
}

#[test]
#[should_panic(expected = "DP returned index 3 but only 3 items")]
fn test_validation_ordering_index_oob() {
    choose_ordering_at_decision_boundary(&FixedAnswer::Order(vec![0, 1, 3]), &test_game_state(), 0, &any_question(), &Reask::No, &interchangeable_options(3));
}

/// A question of each shape that reaches `AsksNoDP` stops the game, a
/// number with no upper bound among them (the X of a cost, CR 107.3).
#[test]
fn a_question_of_any_shape_put_to_asks_no_dp_stops_the_game() {
    use crate::decision::provider::AsksNoDP;
    let (game, question, options) = (test_game_state(), any_question(), interchangeable_options(2));
    let stops_the_game = |ask: &dyn Fn()| std::panic::catch_unwind(std::panic::AssertUnwindSafe(ask)).is_err();
    assert!(stops_the_game(&|| drop(pick_n_at_decision_boundary(&AsksNoDP, &game, 0, &question, &Reask::No, &options, (0, 2)))), "a pick");
    assert!(stops_the_game(&|| { pick_number_at_decision_boundary(&AsksNoDP, &game, 0, &question, &Reask::No, 0, 3); }), "a number with an upper bound");
    assert!(stops_the_game(&|| { pick_number_at_decision_boundary(&AsksNoDP, &game, 0, &question, &Reask::No, 0, u64::MAX); }), "a number with none");
    assert!(stops_the_game(&|| drop(allocate_at_decision_boundary(&AsksNoDP, &game, 0, &question, &Reask::No, 3, &options, &[0, 0], None))), "an allocation");
    assert!(stops_the_game(&|| drop(choose_ordering_at_decision_boundary(&AsksNoDP, &game, 0, &question, &Reask::No, &options))), "an ordering");
}

/// `FirstLegalAnswerDP` reads no order into numbers: an interval's least, and
/// of numbers listed in any order the one listed first, each an answer the
/// boundary takes.
#[test]
fn first_legal_answer_provider_takes_an_intervals_least_and_a_lists_first_number() {
    use crate::decision::provider::FirstLegalAnswerDP;
    let (game, question) = (test_game_state(), any_question());
    assert_eq!(pick_number_at_decision_boundary(&FirstLegalAnswerDP, &game, 0, &question, &Reask::No, 3, 10), 3);
    assert_eq!(pick_number_at_decision_boundary(&FirstLegalAnswerDP, &game, 0, &question, &Reask::No, 0, u64::MAX), 0);
    let listed_out_of_order = [DecisionOption::Number(5), DecisionOption::Number(2), DecisionOption::Number(9)];
    assert_eq!(pick_n_at_decision_boundary(&FirstLegalAnswerDP, &game, 0, &question, &Reask::No, &listed_out_of_order, (1, 1)), vec![0]);
}

// ===========================================================================
// SPECIAL-5: Class D — RandomDecisionProvider contract property tests
// ===========================================================================
//
// These run 200 iterations each, exercising the 4-primitive contract with
// randomized valid inputs. A seeded RNG drives input generation so failures
// are reproducible; the DP itself uses thread RNG for responses.

#[test]
fn test_random_dp_pick_n_contract_property() {
    use crate::autopilot::random::RandomDecisionProvider;
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use rand::Rng;

    let dp = RandomDecisionProvider::new();
    let game = test_game_state();
    let mut seeded = StdRng::seed_from_u64(0xD1CE_C04E);

    for _ in 0..200 {
        let n: usize = seeded.random_range(1..=8);
        let lo: usize = seeded.random_range(0..=n);
        let hi: usize = seeded.random_range(lo..=n);
        let options: Vec<DecisionOption> = (0..n)
            .map(|_| DecisionOption::Object(crate::types::ids::new_object_id()))
            .collect();
        let question = Question::ChoosePriorityAction;
        let result = dp.pick_n(&game, 0, &question, &Reask::No, &options, (lo, hi));

        // Contract: length within bounds, indices in range, no duplicates
        assert!(result.len() >= lo && result.len() <= hi,
            "pick_n len {} not in [{}, {}]", result.len(), lo, hi);
        let mut seen = vec![false; n];
        for &i in &result {
            assert!(i < n, "index {} >= options_len {}", i, n);
            assert!(!seen[i], "duplicate index {}", i);
            seen[i] = true;
        }
    }
}

#[test]
fn test_random_dp_pick_number_contract_property() {
    use crate::autopilot::random::RandomDecisionProvider;
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use rand::Rng;

    let dp = RandomDecisionProvider::new();
    let game = test_game_state();
    let mut seeded = StdRng::seed_from_u64(0xCAFE_F00D);

    // Use a non-X Question so pick_number uses the general branch (not
    // the X-value self-limiting branch which clamps to game state).
    let question = Question::ChoosePriorityAction;

    for _ in 0..200 {
        let min: u64 = seeded.random_range(0..=50);
        let max: u64 = seeded.random_range(min..=min + 100);
        let result = dp.pick_number(&game, 0, &question, &Reask::No, min, max);
        assert!(result >= min && result <= max,
            "pick_number {} not in [{}, {}]", result, min, max);
    }
}

#[test]
fn test_random_dp_allocate_contract_property() {
    use crate::autopilot::random::RandomDecisionProvider;
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use rand::Rng;

    let dp = RandomDecisionProvider::new();
    let game = test_game_state();
    let mut seeded = StdRng::seed_from_u64(0xBEEF_F00D);

    for _ in 0..200 {
        let n: usize = seeded.random_range(1..=6);
        // Per-bucket mins and maxs, with maxs >= mins, and a feasible total.
        let mut mins = Vec::with_capacity(n);
        let mut maxs = Vec::with_capacity(n);
        let mut min_sum: u64 = 0;
        let mut max_sum: u64 = 0;
        for _ in 0..n {
            let lo: u64 = seeded.random_range(0..=3);
            let hi: u64 = seeded.random_range(lo..=lo + 5);
            mins.push(lo);
            maxs.push(hi);
            min_sum += lo;
            max_sum += hi;
        }
        let total: u64 = if min_sum == max_sum { min_sum }
            else { seeded.random_range(min_sum..=max_sum) };

        let buckets: Vec<DecisionOption> = (0..n)
            .map(|_| DecisionOption::Object(crate::types::ids::new_object_id()))
            .collect();
        let question = Question::AssignCombatDamage {
            attacker_id: crate::types::ids::new_object_id(),
        };
        let alloc = dp.allocate(&game, 0, &question, &Reask::No, total, &buckets, &mins, Some(&maxs));

        assert_eq!(alloc.len(), n, "alloc len mismatch");
        let sum: u64 = alloc.iter().sum();
        assert_eq!(sum, total, "alloc sum {} != total {}", sum, total);
        for (i, &v) in alloc.iter().enumerate() {
            assert!(v >= mins[i], "bucket {} value {} < min {}", i, v, mins[i]);
            assert!(v <= maxs[i], "bucket {} value {} > max {}", i, v, maxs[i]);
        }
    }
}

#[test]
fn test_random_dp_ordering_contract_property() {
    use crate::autopilot::random::RandomDecisionProvider;
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use rand::Rng;

    let dp = RandomDecisionProvider::new();
    let game = test_game_state();
    let mut seeded = StdRng::seed_from_u64(0xFACE_B00C);

    let question = Question::ChoosePriorityAction;

    for _ in 0..200 {
        let n: usize = seeded.random_range(0..=10);
        let options_to_order: Vec<DecisionOption> = (0..n)
            .map(|_| DecisionOption::Object(crate::types::ids::new_object_id()))
            .collect();
        let order = dp.choose_ordering(&game, 0, &question, &Reask::No, &options_to_order);
        assert_eq!(order.len(), n, "ordering length mismatch");
        let mut seen = vec![false; n];
        for &i in &order {
            assert!(i < n, "ordering index {} >= n {}", i, n);
            assert!(!seen[i], "duplicate index {} in ordering", i);
            seen[i] = true;
        }
    }
}

#[test]
fn test_random_choose_ordering_is_permutation() {
    use crate::autopilot::random::RandomDecisionProvider;

    let dp = RandomDecisionProvider::new();
    let game = test_game_state();

    let question = Question::ChoosePriorityAction; // placeholder kind
    let options_to_order = vec![
        DecisionOption::Object(crate::types::ids::new_object_id()),
        DecisionOption::Object(crate::types::ids::new_object_id()),
        DecisionOption::Object(crate::types::ids::new_object_id()),
    ];

    for _ in 0..20 {
        let order = dp.choose_ordering(&game, 0, &question, &Reask::No, &options_to_order);
        assert_eq!(order.len(), options_to_order.len());
        let mut sorted = order.clone();
        sorted.sort();
        assert_eq!(sorted, vec![0, 1, 2], "ordering must be a permutation");
    }
}
