use rand::SeedableRng;
use rand::rngs::StdRng;
use crate::cards::printings::forest;
use crate::cards::random_deck::random_deck;
use crate::cards::registry::CardRegistry;
use crate::engine::actions::GameAction;
use crate::state::game::{Game, RandomStreams};
use crate::state::game_config::GameConfig;
use crate::objects::card_data::CardDataBuilder;

use crate::state::game_state::{GameState, Phase, PhaseType, StepType};
use crate::types::card_types::CreatureType;
use crate::types::colors::Color;
use crate::types::effects::TokenDefinition;
use crate::types::ids::PlayerId;
use crate::engine::actions::ActionContext;

use crate::decision::provider::DecisionProvider;
use super::{place_triggers, put_in_library, test_dp};
use crate::scenario::{BuiltScenario, Scenario, ScenarioError};
use crate::state::decision_log::{self, AnswerLine, BuiltStart, GameStart};
use std::sync::{Arc, Mutex};

/// Create a minimal two-player game in precombat main phase with player 0 active,
/// recording its events (`GameState::record_events`).
pub fn setup_two_player_game() -> GameState {
    setup_game(2)
}

/// The N-player form of [`setup_two_player_game`]: `num_players` players, in
/// precombat main phase, player 0 active.
///
/// Anything that reads the *player set* rather than "me and the other one"
/// needs a board wider than two to be tested at all — CR 302.6's window spans
/// every opponent's turn, and three of them is a different answer from one.
pub fn setup_game(num_players: usize) -> GameState {
    let mut game = GameState::new(num_players, 20);
    game.set_turn_position(Phase::new(PhaseType::Precombat));
    game.active_player = 0;
    game.record_events();
    game
}

/// `fuzz_games`' game `game_seed` on the Commander board, dealt and shuffled
/// but not set up, with the seed its agents draw from (`RandomStreams`).
///
/// Four 100-card decks at 40 life: the clone instruments' games. The caller
/// builds its provider from that seed and sets the game up with it. Unlike
/// `fuzz_games`, the first player draws (`GameConfig::test`).
pub fn deal_commander_game(registry: &CardRegistry, game_seed: u64) -> (Game, u64) {
    let mut deck_rng = StdRng::seed_from_u64(game_seed);
    let RandomStreams { game: shuffle_seed, agents } = RandomStreams::from_seed(game_seed);
    let decks = (0..4).map(|_| random_deck(registry, &mut deck_rng, &[], 1, 100)).collect();
    let mut config = GameConfig::test();
    config.starting_life = 40;
    let mut game = Game::new(config, decks).expect("game creation");
    game.reseed(shuffle_seed);
    (game, agents)
}

/// `n` 1/1 Goblin tokens for each seat, one creation event per seat:
/// `fuzz_games --tokens`' board.
pub fn create_goblins_for_each_seat(game: &mut GameState, n: usize, dp: &dyn DecisionProvider) {
    for controller in 0..game.players.len() {
        let create = GameAction::CreateTokens { defs: vec![TokenDefinition::creature(1, 1, &[Color::Red], &[CreatureType::Goblin]); n], controller, attacking: None };
        game.execute_action(create, &ActionContext::new(dp)).expect("creating the Goblins");
    }
}

/// Make `player` the active player, as though the natural rotation had reached
/// them.
///
/// **Two fields, because CR 500.7 made them two facts.** `active_player` is
/// whose turn it is; `turn_rotation` is where the natural rotation has got to,
/// and an extra turn moves the first without the second. A fixture that writes
/// only `active_player` and then crosses a turn boundary gets that player's
/// turn a second time, which reads as "the untap step ran for the wrong
/// player" three assertions later.
///
/// Only for fixtures that go on to cross a turn boundary; a test that sets the
/// active player to check a priority or targeting question never asks the
/// rotation anything.
pub fn set_active_player(game: &mut GameState, player: PlayerId) {
    game.active_player = player;
    game.turn_rotation = player;
}

/// Advance `game` to the beginning of the next player's turn.
///
/// Walks the real phase machinery, so everything a turn transition records —
/// untaps, the CR 302.6 turn-start clock — is recorded the way a game records
/// it. Assigning `turn_number` directly does not.
pub fn pass_turn(game: &mut GameState) {
    pass_turn_within(game, TURN_STEP_CAP);
}

/// How many steps [`pass_turn`] walks before it calls a turn stuck: a turn
/// is about a dozen, and each extra combat phase (CR 500.8) adds up to six
/// (CR 506.1).
const TURN_STEP_CAP: usize = 200;

/// [`pass_turn`] with its cap given. A failure names the cap and where the
/// walk was, so a test that fails here reads as a stuck turn and not as its
/// own assertion.
fn pass_turn_within(game: &mut GameState, cap: usize) {
    let start = game.turn_number;
    let mut last_steps = std::collections::VecDeque::with_capacity(8);
    let ended = advance_until(game, &test_dp(), cap, |game, step_reached| {
        if last_steps.len() == 8 {
            last_steps.pop_front();
        }
        last_steps.push_back(step_reached);
        game.turn_number > start
    });
    if !ended {
        panic!("pass_turn hit its {cap}-step cap: turn {start} never ended; its last steps were {last_steps:?}");
    }
}

/// Walks the turn machinery a step at a time, `dp` answering, until
/// `reached` holds of the game and the step it reached: whether it did
/// within `cap` steps.
fn advance_until(
    game: &mut GameState,
    dp: &dyn DecisionProvider,
    cap: usize,
    mut reached: impl FnMut(&GameState, (PhaseType, Option<StepType>)) -> bool,
) -> bool {
    for _ in 0..cap {
        let (turn, at) = (game.turn_number, (game.phase.phase_type, game.phase.step));
        let step_reached = game.advance_turn(dp).unwrap_or_else(|err| panic!("turn {turn} could not leave {at:?}: {err}"));
        if reached(game, step_reached) {
            return true;
        }
    }
    false
}

/// Give a player some dummy cards in their library (for draw effects).
pub fn fill_library(game: &mut GameState, player: PlayerId, count: usize) {
    for _ in 0..count {
        put_in_library(game, CardDataBuilder::new("Dummy Card").build(), player);
    }
}

/// Give every player enough Forests in their library not to deck out during draw steps.
pub fn stock_libraries(game: &mut GameState, cards_per_player: usize) {
    for pid in 0..game.num_players() {
        for _ in 0..cards_per_player {
            put_in_library(game, forest(), pid);
        }
    }
}

/// A game of `seats` players, each with twenty cards in their library, at
/// `active`'s turn.
pub fn game_of_seats_at_the_turn_of(seats: usize, active: PlayerId) -> GameState {
    let mut game = setup_game(seats);
    fill_every_library(&mut game, 20);
    for _ in 0..active {
        pass_turn(&mut game);
    }
    assert_eq!(game.active_player, active, "the board's turn");
    game
}

/// Walk the turn machinery to player 0's end step; libraries are filled so a
/// draw step on the way is not a loss.
pub fn to_the_end_step(game: &mut GameState) {
    fill_every_library(game, 10);
    advance_to(game, 0, StepType::End);
    place_triggers(game, &test_dp());
}

pub fn game_with_stocked_libraries(players: usize) -> GameState {
    let mut game = setup_game(players);
    fill_every_library(&mut game, 10);
    game
}

/// [`fill_library`] for every player.
fn fill_every_library(game: &mut GameState, count: usize) {
    for player in 0..game.num_players() {
        fill_library(game, player, count);
    }
}

/// A game of `seats` players whose every dispatch, and every state check, is
/// answered twice: by the gate, and by every object that may trigger
/// (`engine::triggers::audit`).
pub fn game_with_audit_enabled(seats: usize) -> GameState {
    let mut game = setup_game(seats);
    game.enable_audit();
    game
}

/// Walks the turn machinery until `whose` `step` begins, each step's actions
/// and triggers happening on the way. A library under five cards gets ten
/// more first, so no draw on the way loses the game.
pub fn advance_to(game: &mut GameState, whose: PlayerId, step: StepType) {
    for p in 0..game.num_players() {
        if game.players[p].library.len() < 5 {
            fill_library(game, p, 10);
        }
    }
    if !advance_until(game, &test_dp(), 400, |game, _| game.active_player == whose && game.phase.step == Some(step)) {
        panic!("player {whose}'s {step:?} never began");
    }
}

/// Runs the turn on into the draw step, whose draw happens.
pub fn take_the_draw_step(game: &mut GameState, dp: &dyn DecisionProvider) {
    if !advance_until(game, dp, 8, |game, _| game.phase.step == Some(StepType::Draw)) {
        panic!("never reached the draw step");
    }
}

/// Sets the turn to `player`'s upkeep, with their priority. No step between runs.
pub fn jump_to_upkeep(game: &mut GameState, player: PlayerId) {
    game.active_player = player;
    game.priority_player = player;
    game.set_turn_position(Phase { phase_type: PhaseType::Beginning, step: Some(StepType::Upkeep) });
}

/// Sets the turn to the combat `step`. No step between runs.
pub fn jump_to_combat_step(game: &mut GameState, step: StepType) {
    game.set_turn_position(Phase { phase_type: PhaseType::Combat, step: Some(step) });
}

/// The scenario `text`, built on every registered card; a refusal panics with
/// its message.
pub fn build_scenario(text: &str) -> BuiltScenario {
    try_build_scenario(text).unwrap_or_else(|refusal| panic!("{refusal}"))
}

fn try_build_scenario(text: &str) -> Result<BuiltScenario, ScenarioError> {
    Scenario::parse(text).and_then(|s| s.build(&CardRegistry::default_registry()))
}

/// `start`, built on every registered card.
pub fn build_game_from(start: &GameStart) -> BuiltStart {
    start.build(&CardRegistry::default_registry()).expect("the start builds")
}

/// Turns on `built`'s event recording and returns its save's text, which
/// begins with `start`'s opening lines and grows by one answer line per
/// decision as the game is played.
pub fn record_the_game(built: &mut BuiltStart, start: &GameStart) -> Arc<Mutex<String>> {
    let text = Arc::new(Mutex::new(decision_log::opening(start).iter().map(|line| format!("{line}\n")).collect::<String>()));
    let (writer, answers) = (Arc::clone(&text), Arc::new(Mutex::new(0)));
    let game = built.game_mut();
    game.state.record_events();
    game.state.log_decisions(move |game, decision| {
        let mut number = answers.lock().unwrap();
        *number += 1;
        writer.lock().unwrap().push_str(&format!("{}\n", AnswerLine::of(game, *number, decision)));
    });
    text
}

pub fn refused(text: &str) -> ScenarioError {
    try_build_scenario(text).map(|_| ()).expect_err(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cap's failure names itself and the steps it walked, so a stuck
    /// turn reads as one in a test's output.
    #[test]
    #[should_panic(expected = "pass_turn hit its 2-step cap: turn 1 never ended; its last steps were [(Combat, Some(BeginCombat)), (Combat, Some(DeclareAttackers))]")]
    fn a_turn_past_the_step_cap_fails_naming_the_cap_and_its_last_steps() {
        let mut game = setup_two_player_game();
        pass_turn_within(&mut game, 2);
    }

    /// The control: the same board ends its turn under the real cap.
    #[test]
    fn the_same_board_passes_its_turn_under_the_real_cap() {
        let mut game = setup_two_player_game();
        pass_turn(&mut game);
        assert_eq!(game.turn_number, 2);
    }
}
