//! Plays one scenario until its stack is empty and every player has passed,
//! and writes down what happened. `plans/card_paths.py` builds this program
//! twice, against the engine as it is and against a throwaway copy whose
//! every function logs its calls, and compares what the two wrote.
//!
//!     recorder BOARD.scenario OUT_FOLDER
//!
//! The scenario is played three times from its first priority round:
//!
//! 1. Its `then:` lines answer, and its seats pass. The events and the answers
//!    go to `OUT_FOLDER/game.txt`.
//! 2. A provider that only reads those answers back plays the same game with
//!    nothing observing it, so the calls it logs are the engine's alone.
//! 3. The same again with the engine's trace on, which goes to
//!    `OUT_FOLDER/trace.jsonl`.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use mtgsim::cards::registry::CardRegistry;
use mtgsim::decision::provider::DecisionProvider;
use mtgsim::decision::question::{DecisionOption, PriorityAction, Question, Reask};
use mtgsim::scenario::{Scenario, SetupDriver};
use mtgsim::state::decision_log::{AnswerLine, LoggedAnswer};
use mtgsim::state::game::{Game, Halt};
use mtgsim::state::game_state::GameState;
use mtgsim::state::trace::{TraceHandle, TraceSink};
use mtgsim::types::ids::PlayerId;
use mtgsim::words::display::format_event_log;

#[derive(Clone)]
enum Answer {
    Places(Vec<usize>),
    Number(u64),
    Amounts(Vec<u64>),
}

/// The seats once the scenario's lines are played: each passes, and a
/// question a pass does not answer stops the recording, naming it.
struct SeatsThatPass;

impl SeatsThatPass {
    fn refuse(&self, game: &GameState, player: PlayerId, question: &Question, options: &[DecisionOption]) -> ! {
        let offered: Vec<String> = options.iter().map(|option| option.as_logged(game)).collect();
        eprintln!("player {player} is asked {question:?}, which nothing in the scenario answers. Offered: {}", offered.join(" | "));
        std::process::exit(3);
    }
}

impl DecisionProvider for SeatsThatPass {
    fn pick_n(&self, game: &GameState, player: PlayerId, question: &Question, _: &Reask, options: &[DecisionOption], _: (usize, usize)) -> Vec<usize> {
        let pass = options.iter().position(|option| matches!(option, DecisionOption::PriorityAction(PriorityAction::Pass)));
        match pass {
            Some(pass) => vec![pass],
            None => self.refuse(game, player, question, options),
        }
    }

    fn pick_number(&self, game: &GameState, player: PlayerId, question: &Question, _: &Reask, _: u64, _: u64) -> u64 {
        self.refuse(game, player, question, &[])
    }

    fn allocate(&self, game: &GameState, player: PlayerId, question: &Question, _: &Reask, _: u64, buckets: &[DecisionOption], _: &[u64], _: Option<&[u64]>) -> Vec<u64> {
        self.refuse(game, player, question, buckets)
    }

    fn choose_ordering(&self, game: &GameState, player: PlayerId, question: &Question, _: &Reask, options: &[DecisionOption]) -> Vec<usize> {
        self.refuse(game, player, question, options)
    }
}

/// Reads the first play's answers back, in order, and calls nothing.
struct AnswersReadBack(RefCell<VecDeque<Answer>>);

impl AnswersReadBack {
    fn next(&self) -> Answer {
        self.0.borrow_mut().pop_front().expect("a question the first play was not asked")
    }
}

impl DecisionProvider for AnswersReadBack {
    fn pick_n(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, _: &[DecisionOption], _: (usize, usize)) -> Vec<usize> {
        let Answer::Places(places) = self.next() else { panic!("the first play was asked another kind of question") };
        places
    }

    fn pick_number(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, _: u64, _: u64) -> u64 {
        let Answer::Number(number) = self.next() else { panic!("the first play was asked another kind of question") };
        number
    }

    fn allocate(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, _: u64, _: &[DecisionOption], _: &[u64], _: Option<&[u64]>) -> Vec<u64> {
        let Answer::Amounts(amounts) = self.next() else { panic!("the first play was asked another kind of question") };
        amounts
    }

    fn choose_ordering(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, _: &[DecisionOption]) -> Vec<usize> {
        let Answer::Places(places) = self.next() else { panic!("the first play was asked another kind of question") };
        places
    }
}

/// Every answer `game` gets from here on: as it was given, where a player was
/// asked, and in words.
fn keep_answers(game: &mut GameState) -> Arc<Mutex<(Vec<Answer>, Vec<String>)>> {
    let kept = Arc::new(Mutex::new((Vec::new(), Vec::new())));
    let writer = Arc::clone(&kept);
    game.log_decisions(move |game, decision| {
        let mut kept = writer.lock().unwrap();
        let line = AnswerLine::of(game, kept.1.len() + 1, decision);
        kept.1.push(line.to_string());
        if !decision.only_legal {
            kept.0.push(match decision.answer {
                LoggedAnswer::Picks(places) | LoggedAnswer::Order(places) => Answer::Places(places.to_vec()),
                LoggedAnswer::Number(number) => Answer::Number(number),
                LoggedAnswer::Allocation(amounts) => Answer::Amounts(amounts.to_vec()),
            });
        }
    });
    kept
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (board, out) = (&args[1], Path::new(&args[2]));
    let text = fs::read_to_string(board).expect("the scenario file");
    let scenario = Scenario::parse(&text).unwrap_or_else(|e| stop(&format!("{board}: {e}")));
    let build = || scenario.build(&CardRegistry::default_registry()).unwrap_or_else(|e| stop(&format!("{board}: {e}")));

    let built = build();
    let mut game = built.game;
    game.state.record_events();
    let kept = keep_answers(&mut game.state);
    play(&mut game, &SetupDriver::new(built.setup, &SeatsThatPass));
    let (answers, answers_in_words) = kept.lock().unwrap().clone();
    let lines: Vec<String> = format_event_log(&game.state).into_iter().chain(answers_in_words).collect();
    fs::write(out.join("game.txt"), lines.join("\n") + "\n").expect("the game's file");
    let read_back = || AnswersReadBack(RefCell::new(answers.clone().into()));

    play(&mut build().game, &read_back());

    let mut game = build().game;
    let sink = TraceSink::to_file(out.join("trace.jsonl")).expect("the trace file");
    game.state.install_trace(TraceHandle::new(&sink));
    play(&mut game, &read_back());
    game.state.trace_objects();
    sink.flush().expect("the trace file");
}

/// Plays `game` until the stack is empty and every player has passed.
fn play(game: &mut Game, dp: &dyn DecisionProvider) {
    match game.until_stopped(|game| game.state.run_priority_loop(dp)) {
        Ok(()) => {}
        Err(Halt::Error(e)) => stop(&e),
        Err(Halt::Stopped(reason)) => stop(&reason.to_string()),
    }
}

fn stop(why: &str) -> ! {
    eprintln!("{why}");
    std::process::exit(2);
}
