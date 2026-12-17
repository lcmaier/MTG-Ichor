//! A6g's playable PR, the engine's half: the decision log is written by the
//! engine, so it is the record of the game and not of how its seats were set
//! up (`state::decision_log`). Since SU-4 the record is the engine's text, and
//! the engine's replay plays it again.


use mtgsim::cards::random_deck::random_deck;
use mtgsim::cards::registry::CardRegistry;
use mtgsim::state::decision_log::{self, AnswerLine, BuiltStart, GameStart};
use mtgsim::state::game_config::GameConfig;
use mtgsim::state::game_state::GameState;
use mtgsim::types::ids::PlayerId;
use mtgsim::decision::question::{Question, Reask, DecisionOption};
use mtgsim::decision::provider::{DecisionProvider, DecisionProviderDispatcher, ClientPreferences};
use mtgsim::words::display::format_event_log;
use mtgsim::autopilot::mana_window_stop::ManaWindowStop;
use mtgsim::autopilot::random::RandomDecisionProvider;
use mtgsim::state::decision_log::Replay;
use mtgsim::test_support::{build_game_from, record_the_game};
use rand::SeedableRng;
use rand::rngs::StdRng;

const TURNS: u32 = 8;

/// The start of a game dealt at `seed` to `players` seats, as `fuzz_games`
/// deals one.
fn dealt(seed: u64, players: usize) -> GameStart {
    let pool = CardRegistry::performance_pool();
    let mut deck_rng = StdRng::seed_from_u64(seed);
    let decks = (0..players)
        .map(|_| random_deck(&pool, &mut deck_rng, &[], 1, 60).iter().map(|card| card.name.clone()).collect())
        .collect();
    GameStart::Dealt { seed, config: GameConfig::unrestricted(), decks }
}

/// Its first `TURNS` turns, the opening hands before them.
fn play(built: &mut BuiltStart, dp: &dyn DecisionProvider) {
    let ran = built.game_mut().until_stopped(|game| {
        game.setup(dp)?;
        while !game.is_over() && game.state.turn_number <= TURNS {
            game.run_turn(dp)?;
        }
        Ok(())
    });
    ran.expect("the turns play");
}

/// Passes at every priority prompt and takes the least anything else allows,
/// stopping at every priority point or not.
struct Passer {
    stops: bool,
}

impl DecisionProvider for Passer {
    fn pick_n(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        (0..bounds.0.min(options.len())).collect()
    }
    fn pick_number(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, min: u64, _: u64) -> u64 {
        min
    }
    fn allocate(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, total: u64, _: &[DecisionOption], mins: &[u64], _: Option<&[u64]>) -> Vec<u64> {
        let mut amounts = mins.to_vec();
        amounts[0] += total - mins.iter().sum::<u64>();
        amounts
    }
    fn choose_ordering(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, options_to_order: &[DecisionOption]) -> Vec<usize> {
        (0..options_to_order.len()).collect()
    }
    fn client_preferences(&self, _: PlayerId) -> ClientPreferences {
        ClientPreferences { asked_when_only_pass_is_legal: self.stops }
    }
}

/// The owner's rule at the design review: the log is the same whatever
/// answered. Seat 0 passes everything, once letting the engine take each
/// `Pass`-only priority point and once stopping for each as full control does,
/// and both games write the same record, the engine's passes among it.
#[test]
fn a_seat_that_stops_at_every_priority_point_writes_the_log_the_engine_does() {
    let logs: Vec<String> = [false, true]
        .into_iter()
        .map(|stops| {
            let start = dealt(11, 2);
            let mut built = build_game_from(&start);
            let text = record_the_game(&mut built, &start);
            let dp = DecisionProviderDispatcher::new(vec![
                Box::new(Passer { stops }),
                Box::new(ManaWindowStop::new(RandomDecisionProvider::seeded(11))),
            ]);
            play(&mut built, &dp);
            text.lock().unwrap().clone()
        })
        .collect();
    assert_eq!(logs[0], logs[1]);
    let answers = decision_log::read(&logs[0]).expect("the record reads").answers;
    let forced = |line: &&AnswerLine| line.only_legal && line.player == 0 && line.kind == "ChoosePriorityAction";
    assert!(answers.iter().filter(forced).count() > 10, "seat 0's passes where it could do nothing else are logged");
    assert!(answers.iter().any(|line| !line.only_legal), "and the choices beside them");
}

/// The record is complete: random seats play a game, and its text, read back
/// and replayed by `state::decision_log::Replay`, plays the same game again, at two seats and
/// four.
#[test]
fn a_game_replayed_from_its_log_is_the_same_game() {
    for players in [2, 4] {
        let start = dealt(23, players);
        let mut original = build_game_from(&start);
        let text = record_the_game(&mut original, &start);
        let agents = (0..players as u64)
            .map(|seat| Box::new(ManaWindowStop::new(RandomDecisionProvider::seeded(23 + seat))) as Box<dyn DecisionProvider>)
            .collect();
        play(&mut original, &DecisionProviderDispatcher::new(agents));
        let log = decision_log::read(&text.lock().unwrap()).expect("the record reads");
        assert!(log.answers.iter().any(|line| line.kind != "ChoosePriorityAction"), "the game asked more than priority");

        let mut replayed = log.start.build(&CardRegistry::default_registry()).expect("the record's start builds");
        replayed.game_mut().state.record_events();
        // Replayed by the build that played it, the audits checked once.
        replayed.game().state.pause_layer_audit();
        let replay = Replay::of(log);
        play(&mut replayed, &replay);

        assert_eq!(replay.remaining(), 0, "every answer the record holds was asked for");
        assert_eq!(format_event_log(&replayed.game().state), format_event_log(&original.game().state), "{players} seats");
    }
}
