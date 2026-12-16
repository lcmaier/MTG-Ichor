//! Phase 3 integration tests — creatures and combat.
//!
//! Tests the full pipeline: creature spell resolution, declare attackers,
//! declare blockers, combat damage, SBA lethal damage, and game-over via
//! combat damage.


use std::sync::Arc;

use mtgsim::test_support::{place_on_battlefield, put_in_hand};
use mtgsim::cards::printings;
use mtgsim::events::event::GameEvent;
use mtgsim::state::game_state::{GameState, Phase};
use mtgsim::test_support::{put_on_battlefield, set_attacking, setup_two_player_game, vanilla_creature, test_dp};
use mtgsim::types::keywords::KeywordFlag;
use mtgsim::cards::registry::CardRegistry;
use mtgsim::objects::card_data::CardData;
use mtgsim::state::game::{Deck, Game};
use mtgsim::state::game_state::GameResult;
use mtgsim::state::game_config::GameConfig;
use mtgsim::state::game_state::{PhaseType, StepType};
use mtgsim::types::card_types::CardType;
use mtgsim::types::ids::{ObjectId, PlayerId};
use mtgsim::types::mana::ManaType;
use mtgsim::types::zones::Zone;
use mtgsim::state::battlefield::AttackTarget;
use mtgsim::decision::question::{Question, DecisionOption, PriorityAction};
use mtgsim::decision::provider::{ScriptedDecisionProvider, ClientPreferences};
use mtgsim::types::replacement::EnterMods;

// ---------------------------------------------------------------------------
// Phase-specific helpers (operate on Game wrapper, delegate to common)
// ---------------------------------------------------------------------------

fn make_test_deck(creatures: Vec<fn() -> Arc<CardData>>, lands: usize) -> Deck {
    let mut deck: Deck = Vec::new();
    for factory in creatures {
        deck.push(factory());
    }
    for _ in 0..lands {
        deck.push(printings::forest());
    }
    deck
}

/// Advance a GameState through steps until we reach a specific phase/step.
fn advance_to_step(game: &mut Game, target_phase: PhaseType, target_step: Option<StepType>) {
    for _ in 0..200 {
        let phase = game.state.phase.phase_type;
        let step = game.state.phase.step;
        if phase == target_phase && step == target_step {
            return;
        }
        game.state.advance_turn(&test_dp()).unwrap();
    }
    panic!("Failed to reach {:?}/{:?}", target_phase, target_step);
}

/// Place a creature directly on the battlefield for a player (bypassing casting).
/// Returns its ObjectId. The creature is NOT summoning-sick.
fn place_creature_on_battlefield(
    game: &mut Game,
    owner: PlayerId,
    card_factory: fn() -> Arc<CardData>,
) -> ObjectId {
    mtgsim::test_support::put_on_battlefield(&mut game.state, card_factory(), owner)
}

// ---------------------------------------------------------------------------
// Test: Registry includes Phase 3 creatures
// ---------------------------------------------------------------------------

#[test]
fn test_registry_has_phase3_creatures() {
    let registry = CardRegistry::default_registry();
    for name in &["Grizzly Bears", "Hill Giant", "Savannah Lions"] {
        let card = registry.create(name).unwrap();
        assert_eq!(card.name, *name);
        assert!(card.types.contains(&CardType::Creature));
        assert!(card.power.is_some());
        assert!(card.toughness.is_some());
    }
}

// ---------------------------------------------------------------------------
// Test: Unblocked attacker deals damage to defending player
// ---------------------------------------------------------------------------

#[test]
fn test_unblocked_attacker_deals_damage() {
    let config = GameConfig::test();
    let mut game = Game::new(
        config,
        vec![
            make_test_deck(vec![], 20),
            make_test_deck(vec![], 20),
        ],
    ).unwrap();
    let dp = ScriptedDecisionProvider::new();
    game.setup(&dp).unwrap();

    // Place a 2/2 creature on the battlefield for player 0
    let bears_id = place_creature_on_battlefield(&mut game, 0, printings::grizzly_bears);

    // Advance to DeclareAttackers step
    advance_to_step(&mut game, PhaseType::Combat, Some(StepType::DeclareAttackers));

    // Now run through the combat phase with a scripted decision provider
    // that attacks with the bears
    let scripted = ScriptedDecisionProvider::new();
    scripted.expect_picks(Question::DeclareAttackers, vec![DecisionOption::SingleAttackDeclaration { attacker: bears_id, attacked_player_or_permanent: AttackTarget::Player(1) }]);
    // No blocks (player 1 has no creatures) — no DeclareBlockers call when legal_block_pairs is empty

    // Process declare attackers
    game.state.process_declare_attackers(&scripted).unwrap();

    // Verify attacker is tapped and attacking
    assert!(game.state.battlefield.get(&bears_id).unwrap().tapped);
    assert!(game.state.battlefield.get(&bears_id).unwrap().attacking.is_some());

    // Advance to DeclareBlockers
    game.state.advance_turn(&test_dp()).unwrap();
    assert_eq!(game.state.phase.step, Some(StepType::DeclareBlockers));
    game.state.process_declare_blockers(&scripted).unwrap();

    // Advance to CombatDamage: no first striker, so combat has one combat
    // damage step (CR 510.4)
    game.state.advance_turn(&test_dp()).unwrap();
    assert_eq!(game.state.phase.step, Some(StepType::CombatDamage));
    game.state.process_combat_damage(&scripted, false).unwrap();

    // Player 1 should have taken 2 damage (bears are 2/2)
    assert_eq!(game.state.players[1].life_total, 18);
}

// ---------------------------------------------------------------------------
// Test: Blocked creature — both die from lethal damage (SBA)
// ---------------------------------------------------------------------------

#[test]
fn test_blocked_creatures_trade() {
    let config = GameConfig::test();
    let mut game = Game::new(
        config,
        vec![
            make_test_deck(vec![], 20),
            make_test_deck(vec![], 20),
        ],
    ).unwrap();
    let dp = ScriptedDecisionProvider::new();
    game.setup(&dp).unwrap();

    // Player 0: 2/2 attacker
    let attacker = place_creature_on_battlefield(&mut game, 0, printings::grizzly_bears);
    // Player 1: 2/2 blocker
    let blocker = place_creature_on_battlefield(&mut game, 1, printings::grizzly_bears);

    advance_to_step(&mut game, PhaseType::Combat, Some(StepType::DeclareAttackers));

    let scripted = ScriptedDecisionProvider::new();
    scripted.expect_picks(Question::DeclareAttackers, vec![DecisionOption::SingleAttackDeclaration { attacker, attacked_player_or_permanent: AttackTarget::Player(1) }]);
    scripted.expect_picks(Question::DeclareBlockers, vec![DecisionOption::SingleBlockDeclaration { blocker, blocked_attacker: attacker }]);

    // Declare attackers
    game.state.process_declare_attackers(&scripted).unwrap();

    // Declare blockers
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_declare_blockers(&scripted).unwrap();

    // Verify attacker is marked as blocked
    let att_info = game.state.battlefield.get(&attacker).unwrap().attacking.as_ref().unwrap();
    assert!(att_info.is_blocked);
    assert_eq!(att_info.blocked_by, vec![blocker]);

    // First strike damage (no-op)
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_combat_damage(&scripted, true).unwrap();

    // Combat damage
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_combat_damage(&scripted, false).unwrap();

    // Both should have 2 damage marked (lethal for 2-toughness creatures)
    assert_eq!(game.state.battlefield.get(&attacker).unwrap().damage_marked, 2);
    assert_eq!(game.state.battlefield.get(&blocker).unwrap().damage_marked, 2);

    // Run priority loop — SBAs fire automatically (rule 117.5), killing both;
    // then each player has `Pass` alone, which the engine takes
    game.state.run_priority_loop(&scripted).unwrap();

    // Both creatures should be in graveyard, not on battlefield
    assert!(!game.state.battlefield.contains_key(&attacker));
    assert!(!game.state.battlefield.contains_key(&blocker));

    // No player life lost (damage was to creatures)
    assert_eq!(game.state.players[0].life_total, 20);
    assert_eq!(game.state.players[1].life_total, 20);
}

// ---------------------------------------------------------------------------
// Test: Bigger creature survives combat
// ---------------------------------------------------------------------------

#[test]
fn test_bigger_creature_survives() {
    let config = GameConfig::test();
    let mut game = Game::new(
        config,
        vec![
            make_test_deck(vec![], 20),
            make_test_deck(vec![], 20),
        ],
    ).unwrap();
    let dp = ScriptedDecisionProvider::new();
    game.setup(&dp).unwrap();

    // Player 0: 3/3 attacker (Hill Giant)
    let attacker = place_creature_on_battlefield(&mut game, 0, printings::hill_giant);
    // Player 1: 2/2 blocker (Grizzly Bears)
    let blocker = place_creature_on_battlefield(&mut game, 1, printings::grizzly_bears);

    advance_to_step(&mut game, PhaseType::Combat, Some(StepType::DeclareAttackers));

    let scripted = ScriptedDecisionProvider::new();
    scripted.expect_picks(Question::DeclareAttackers, vec![DecisionOption::SingleAttackDeclaration { attacker, attacked_player_or_permanent: AttackTarget::Player(1) }]);
    scripted.expect_picks(Question::DeclareBlockers, vec![DecisionOption::SingleBlockDeclaration { blocker, blocked_attacker: attacker }]);

    game.state.process_declare_attackers(&scripted).unwrap();
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_declare_blockers(&scripted).unwrap();
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_combat_damage(&scripted, true).unwrap();
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_combat_damage(&scripted, false).unwrap();

    // Hill Giant takes 2 damage (not lethal for 3 toughness)
    assert_eq!(game.state.battlefield.get(&attacker).unwrap().damage_marked, 2);
    // Bears take 3 damage (lethal for 2 toughness)
    assert_eq!(game.state.battlefield.get(&blocker).unwrap().damage_marked, 3);

    // Run priority loop — SBAs fire, killing Bears but not Hill Giant
    game.state.run_priority_loop(&scripted).unwrap();

    // Bears die, Hill Giant survives
    assert!(game.state.battlefield.contains_key(&attacker));
    assert!(!game.state.battlefield.contains_key(&blocker));
}

// ---------------------------------------------------------------------------
// Test: Overkill damage — Bears (2/2) vs Lions (2/1), both die
// ---------------------------------------------------------------------------

#[test]
fn test_overkill_damage_both_die() {
    let config = GameConfig::test();
    let mut game = Game::new(
        config,
        vec![
            make_test_deck(vec![], 20),
            make_test_deck(vec![], 20),
        ],
    ).unwrap();
    let dp = ScriptedDecisionProvider::new();
    game.setup(&dp).unwrap();

    // Player 0: Grizzly Bears (2/2)
    let bears = place_creature_on_battlefield(&mut game, 0, printings::grizzly_bears);
    // Player 1: Savannah Lions (2/1)
    let lions = place_creature_on_battlefield(&mut game, 1, printings::savannah_lions);

    advance_to_step(&mut game, PhaseType::Combat, Some(StepType::DeclareAttackers));

    let scripted = ScriptedDecisionProvider::new();
    scripted.expect_picks(Question::DeclareAttackers, vec![DecisionOption::SingleAttackDeclaration { attacker: bears, attacked_player_or_permanent: AttackTarget::Player(1) }]);
    scripted.expect_picks(Question::DeclareBlockers, vec![DecisionOption::SingleBlockDeclaration { blocker: lions, blocked_attacker: bears }]);

    game.state.process_declare_attackers(&scripted).unwrap();
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_declare_blockers(&scripted).unwrap();
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_combat_damage(&scripted, true).unwrap();
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_combat_damage(&scripted, false).unwrap();

    // Bears take 2 damage (lethal for 2 toughness)
    assert_eq!(game.state.battlefield.get(&bears).unwrap().damage_marked, 2);
    // Lions take 2 damage — overkill for 1 toughness, but damage is still marked
    assert_eq!(game.state.battlefield.get(&lions).unwrap().damage_marked, 2);

    // Run priority loop — SBAs fire, both should die
    game.state.run_priority_loop(&scripted).unwrap();

    // Both creatures dead
    assert!(!game.state.battlefield.contains_key(&bears));
    assert!(!game.state.battlefield.contains_key(&lions));

    // No player life lost (all damage was creature-to-creature)
    assert_eq!(game.state.players[0].life_total, 20);
    assert_eq!(game.state.players[1].life_total, 20);
}

// ---------------------------------------------------------------------------
// Test: No attackers declared — no combat damage
// ---------------------------------------------------------------------------

#[test]
fn test_no_attackers_no_damage() {
    let config = GameConfig::test();
    let mut game = Game::new(
        config,
        vec![
            make_test_deck(vec![], 20),
            make_test_deck(vec![], 20),
        ],
    ).unwrap();
    let dp = ScriptedDecisionProvider::new();
    game.setup(&dp).unwrap();

    let _bears = place_creature_on_battlefield(&mut game, 0, printings::grizzly_bears);

    game.state.skip_first_draw = true; // avoid discard-to-hand-size noise

    // Run an entire turn — all players pass all priority (no attacks).
    // Player 0 holds Forests, so it is asked in each main phase, where it
    // could play one; every other priority point offers `Pass` alone, which
    // the engine takes. Bears is not summoning-sick (placed before run_turn),
    // so ask_declare_attackers fires. We choose no attackers.
    dp.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::Pass)]); // precombat main
    // DeclareAttackers TBA: choose no attackers
    dp.expect_picks(Question::DeclareAttackers, vec![]);
    dp.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::Pass)]); // postcombat main
    game.run_turn(&dp).unwrap();

    // No damage should have been dealt
    assert_eq!(game.state.players[0].life_total, 20);
    assert_eq!(game.state.players[1].life_total, 20);
}

// ---------------------------------------------------------------------------
// Test: Summoning-sick creature cannot attack
// ---------------------------------------------------------------------------

#[test]
fn test_summoning_sick_cannot_attack() {
    let config = GameConfig::test();
    let mut game = Game::new(
        config,
        vec![
            make_test_deck(vec![], 20),
            make_test_deck(vec![], 20),
        ],
    ).unwrap();
    let dp = ScriptedDecisionProvider::new();
    game.setup(&dp).unwrap();

    // Place creature that IS summoning sick
    let data = printings::grizzly_bears();
    let obj = mtgsim::objects::object::GameObject::new(data, 0, Zone::Battlefield);
    let bears_id = game.state.add_object(obj);
    place_on_battlefield(&mut game.state, bears_id, 0, &EnterMods::NONE); // entered this turn = summoning sick

    advance_to_step(&mut game, PhaseType::Combat, Some(StepType::DeclareAttackers));

    // Summoning-sick creature is filtered out by legal_attackers,
    // so process_declare_attackers sees no legal pairs and returns Ok(false).
    let scripted = ScriptedDecisionProvider::new();
    let result = game.state.process_declare_attackers(&scripted);
    assert!(!result.unwrap());
    // Creature should NOT be attacking
    assert!(game.state.battlefield.get(&bears_id).unwrap().attacking.is_none());
}

// ---------------------------------------------------------------------------
// Test: Combat damage kills player (game over)
// ---------------------------------------------------------------------------

#[test]
fn test_combat_damage_kills_player() {
    let config = GameConfig::test();
    let mut game = Game::new(
        config,
        vec![
            make_test_deck(vec![], 20),
            make_test_deck(vec![], 20),
        ],
    ).unwrap();
    let dp = ScriptedDecisionProvider::new();
    game.setup(&dp).unwrap();

    // Set player 1 to 2 life so a single 2/2 attack kills them
    game.state.players[1].life_total = 2;

    let bears_id = place_creature_on_battlefield(&mut game, 0, printings::grizzly_bears);

    advance_to_step(&mut game, PhaseType::Combat, Some(StepType::DeclareAttackers));

    let scripted = ScriptedDecisionProvider::new();
    scripted.expect_picks(Question::DeclareAttackers, vec![DecisionOption::SingleAttackDeclaration { attacker: bears_id, attacked_player_or_permanent: AttackTarget::Player(1) }]);

    game.state.process_declare_attackers(&scripted).unwrap();
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_declare_blockers(&scripted).unwrap();
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_combat_damage(&scripted, true).unwrap();
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_combat_damage(&scripted, false).unwrap();

    // Player 1 at 0 life
    assert_eq!(game.state.players[1].life_total, 0);

    // Run priority loop — the SBA check ahead of the first grant performs
    // player 1's loss, the batch settles the result, and CR 104.1 ends the
    // game there: nobody is asked to pass, though both seats stop at every
    // priority point.
    let after_loss = ScriptedDecisionProvider::new()
        .with_client_preferences(ClientPreferences { asked_when_only_pass_is_legal: true });
    game.state.run_priority_loop(&after_loss).unwrap();
    assert!(game.state.player_lost[1]);

    assert_eq!(game.result(), Some(GameResult::Winner(0)));
}

// ---------------------------------------------------------------------------
// Test: Combat state cleared at end of combat
// ---------------------------------------------------------------------------

#[test]
fn test_combat_state_cleared_after_combat() {
    let config = GameConfig::test();
    let mut game = Game::new(
        config,
        vec![
            make_test_deck(vec![], 20),
            make_test_deck(vec![], 20),
        ],
    ).unwrap();
    let dp = ScriptedDecisionProvider::new();
    game.setup(&dp).unwrap();

    let bears_id = place_creature_on_battlefield(&mut game, 0, printings::grizzly_bears);

    advance_to_step(&mut game, PhaseType::Combat, Some(StepType::DeclareAttackers));

    let scripted = ScriptedDecisionProvider::new();
    scripted.expect_picks(Question::DeclareAttackers, vec![DecisionOption::SingleAttackDeclaration { attacker: bears_id, attacked_player_or_permanent: AttackTarget::Player(1) }]);
    // No blocks (player 1 has no creatures) — no DeclareBlockers call when legal_block_pairs is empty

    game.state.process_declare_attackers(&scripted).unwrap();

    // Verify attacking state is set
    assert!(game.state.battlefield.get(&bears_id).unwrap().attacking.is_some());
    assert!(game.state.combat_had_attackers);

    // Advance through rest of combat to postcombat
    // DeclareBlockers
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_declare_blockers(&scripted).unwrap();
    // CombatDamage, the one combat damage step (CR 510.4)
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_combat_damage(&scripted, false).unwrap();
    // EndCombat
    game.state.advance_turn(&test_dp()).unwrap();
    assert_eq!(game.state.phase.step, Some(StepType::EndCombat));
    // Advance past combat phase to postcombat
    game.state.advance_turn(&test_dp()).unwrap();
    assert_eq!(game.state.phase.phase_type, PhaseType::Postcombat);

    // Combat state should be cleared
    assert!(game.state.battlefield.get(&bears_id).unwrap().attacking.is_none());
    assert!(!game.state.combat_had_attackers);
    assert!(!game.state.blockers_declared);
    assert!(game.state.blocker_damage_divisions.is_empty());
}

// ---------------------------------------------------------------------------
// Test: Marked damage persists between phases — bolt in 2nd main kills
// ---------------------------------------------------------------------------
//
// Earth Elemental (4/5) is blocked by Savannah Lions (2/1).
// After combat: Elemental has 2 damage marked, Lions is dead.
// In postcombat main phase, Lightning Bolt deals 3 more to Elemental.
// Total damage 2 + 3 = 5 ≥ 5 toughness → Elemental dies via SBA.

#[test]
fn test_damage_persists_bolt_in_second_main_kills() {
    let config = GameConfig::test();
    let mut game = Game::new(
        config,
        vec![
            make_test_deck(vec![], 20),
            make_test_deck(vec![], 20),
        ],
    ).unwrap();
    let dp = ScriptedDecisionProvider::new();
    game.setup(&dp).unwrap();

    // Player 0: Earth Elemental (4/5)
    let elemental = place_creature_on_battlefield(&mut game, 0, printings::earth_elemental);
    // Player 1: Savannah Lions (2/1)
    let lions = place_creature_on_battlefield(&mut game, 1, printings::savannah_lions);

    // Advance to DeclareAttackers
    advance_to_step(&mut game, PhaseType::Combat, Some(StepType::DeclareAttackers));

    let scripted = ScriptedDecisionProvider::new();
    scripted.expect_picks(Question::DeclareAttackers, vec![DecisionOption::SingleAttackDeclaration { attacker: elemental, attacked_player_or_permanent: AttackTarget::Player(1) }]);
    scripted.expect_picks(Question::DeclareBlockers, vec![DecisionOption::SingleBlockDeclaration { blocker: lions, blocked_attacker: elemental }]);

    // Declare attackers
    game.state.process_declare_attackers(&scripted).unwrap();
    // Declare blockers
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_declare_blockers(&scripted).unwrap();
    // First strike damage (no-op)
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_combat_damage(&scripted, true).unwrap();
    // Combat damage
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_combat_damage(&scripted, false).unwrap();

    // Elemental: 2 damage marked (from Lions' 2 power), not lethal on 5 toughness
    assert_eq!(game.state.battlefield.get(&elemental).unwrap().damage_marked, 2);
    // Lions: 4 damage marked (from Elemental's 4 power), lethal on 1 toughness
    assert_eq!(game.state.battlefield.get(&lions).unwrap().damage_marked, 4);

    // Run priority → SBAs kill Lions, Elemental survives
    game.state.run_priority_loop(&scripted).unwrap();

    assert!(game.state.battlefield.contains_key(&elemental));
    assert!(!game.state.battlefield.contains_key(&lions));

    // Advance through EndCombat to Postcombat main phase
    advance_to_step(&mut game, PhaseType::Postcombat, None);

    // Verify damage is STILL marked on Elemental (persists between phases)
    assert_eq!(game.state.battlefield.get(&elemental).unwrap().damage_marked, 2);

    // Put Lightning Bolt in player 1's hand and give them red mana
    let bolt_id = put_in_hand(&mut game.state, printings::lightning_bolt(), 1);
    game.state.players[1].mana_pool.add(ManaType::Red, 1);

    // Player 1 casts bolt targeting Elemental
    // Player 0 is active → gets priority first, passes (no castable spells)
    let bolt_scripted = ScriptedDecisionProvider::new();
    bolt_scripted.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::Pass)]); // Player 0 passes
    bolt_scripted.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::CastSpell(bolt_id))]); // Player 1 casts bolt
    bolt_scripted.expect_picks(Question::ChooseTargets { for_stack_object: bolt_id }, vec![DecisionOption::Object(elemental)]);
    // Both pass → resolve: with the bolt on the stack neither has more than
    // `Pass`, which the engine takes. After it, SBAs kill Elemental, player 0
    // passes holding a land, and the phase ends
    bolt_scripted.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::Pass)]);

    // Run priority loop: P0 pass → P1 cast bolt → all pass → resolve → SBAs fire
    game.state.run_priority_loop(&bolt_scripted).unwrap();

    // Elemental now has 2 (combat) + 3 (bolt) = 5 damage ≥ 5 toughness → dead
    assert!(!game.state.battlefield.contains_key(&elemental));
    assert_eq!(game.state.get_object(elemental).unwrap().zone, Zone::Graveyard);
}

// ---------------------------------------------------------------------------
// Test: Damage clears at cleanup — bolt next upkeep doesn't kill
// ---------------------------------------------------------------------------
//
// Same setup: Earth Elemental (4/5) blocked by Savannah Lions (2/1).
// After combat: Elemental has 2 damage marked.
// Advance through cleanup (rule 514.2: damage removed) into next turn.
// In upkeep, Lightning Bolt deals 3 to Elemental.
// Only 3 damage on 5 toughness → Elemental survives.

#[test]
fn test_damage_clears_at_cleanup_bolt_next_turn_survives() {
    let config = GameConfig::test();
    let mut game = Game::new(
        config,
        vec![
            make_test_deck(vec![], 20),
            make_test_deck(vec![], 20),
        ],
    ).unwrap();
    let dp = ScriptedDecisionProvider::new();
    game.setup(&dp).unwrap();

    // Player 0: Earth Elemental (4/5)
    let elemental = place_creature_on_battlefield(&mut game, 0, printings::earth_elemental);
    // Player 1: Savannah Lions (2/1)
    let lions = place_creature_on_battlefield(&mut game, 1, printings::savannah_lions);

    // Advance to DeclareAttackers
    advance_to_step(&mut game, PhaseType::Combat, Some(StepType::DeclareAttackers));

    let scripted = ScriptedDecisionProvider::new();
    scripted.expect_picks(Question::DeclareAttackers, vec![DecisionOption::SingleAttackDeclaration { attacker: elemental, attacked_player_or_permanent: AttackTarget::Player(1) }]);
    scripted.expect_picks(Question::DeclareBlockers, vec![DecisionOption::SingleBlockDeclaration { blocker: lions, blocked_attacker: elemental }]);

    // Run combat
    game.state.process_declare_attackers(&scripted).unwrap();
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_declare_blockers(&scripted).unwrap();
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_combat_damage(&scripted, true).unwrap();
    game.state.advance_turn(&test_dp()).unwrap();
    game.state.process_combat_damage(&scripted, false).unwrap();

    // Run priority → SBAs kill Lions
    game.state.run_priority_loop(&scripted).unwrap();

    assert!(game.state.battlefield.contains_key(&elemental));
    assert_eq!(game.state.battlefield.get(&elemental).unwrap().damage_marked, 2);

    // Past the cleanup step's discard, which this board is not about.
    game.state.players[0].max_hand_size = 8;

    // Advance to next turn's Upkeep step (advance_turn moves state machine, no priority granted)
    // Turn structure: EndCombat → Postcombat → End(EndStep) → End(Cleanup) → Beginning(Untap) → Beginning(Upkeep)
    advance_to_step(&mut game, PhaseType::Beginning, Some(StepType::Upkeep));

    // Verify damage was cleared during cleanup
    assert_eq!(game.state.battlefield.get(&elemental).unwrap().damage_marked, 0);

    // Put Lightning Bolt in player 1's hand and give them red mana
    let bolt_id = put_in_hand(&mut game.state, printings::lightning_bolt(), 1);
    game.state.players[1].mana_pool.add(ManaType::Red, 1);

    // It's now player 1's turn (active player rotated after cleanup).
    // Active player gets priority first, so player 1 casts immediately.
    let bolt_scripted = ScriptedDecisionProvider::new();
    bolt_scripted.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::CastSpell(bolt_id))]);
    bolt_scripted.expect_picks(Question::ChooseTargets { for_stack_object: bolt_id }, vec![DecisionOption::Object(elemental)]);
    // Both pass → resolve, then SBAs check (elemental survives) and both pass
    // → phase ends: neither has more than `Pass`, which the engine takes

    // Run priority loop: cast bolt → resolve → SBAs check
    game.state.run_priority_loop(&bolt_scripted).unwrap();

    // Elemental has only 3 damage (bolt) on 5 toughness → survives
    assert!(game.state.battlefield.contains_key(&elemental));
    assert_eq!(game.state.battlefield.get(&elemental).unwrap().damage_marked, 3);
}


// ---------------------------------------------------------------------------
// CR 510.4: the first-strike damage step exists only with a first striker
// ---------------------------------------------------------------------------

/// Player 0's 2/2 attacking with `keywords`, after blockers are declared:
/// the steps that begin as the turn moves on, up to the next one.
fn steps_after_blocks(keywords: &[KeywordFlag]) -> Vec<StepType> {
    let mut game: GameState = setup_two_player_game();
    let attacker = put_on_battlefield(&mut game, vanilla_creature(2, 2, keywords), 0);
    set_attacking(&mut game, attacker, 1);
    game.combat_had_attackers = true;
    game.set_turn_position(Phase { phase_type: PhaseType::Combat, step: Some(StepType::DeclareBlockers) });
    let before = game.recorded_events().len();
    game.advance_turn(&test_dp()).unwrap();
    game.recorded_events()
        .records_from(before)
        .iter()
        .filter_map(|record| match &record.event {
            GameEvent::StepBegin { step, .. } => Some(*step),
            _ => None,
        })
        .collect()
}

/// With no attacking or blocking creature that has first strike or double
/// strike, combat has one combat damage step: the first-strike step does not
/// begin, so it announces nothing and grants no priority.
// COVERS: ATOM-510.4-002
#[test]
fn combat_without_a_first_striker_has_one_combat_damage_step() {
    assert_eq!(steps_after_blocks(&[]), [StepType::CombatDamage]);
}

/// The control: a first striker in combat, and the first-strike step begins.
// COVERS-PARTIAL: ATOM-506.1-002
#[test]
fn a_first_striker_in_combat_brings_the_first_strike_damage_step() {
    assert_eq!(steps_after_blocks(&[KeywordFlag::FirstStrike]), [StepType::FirstStrikeDamage]);
}
