//! Plays one board until its stack is empty and every player has passed,
//! and writes down what happened. `plans/card_paths.py` builds this program
//! twice, against the engine as it is and against a throwaway copy whose
//! every function logs its calls, and compares what the two wrote.
//!
//!     recorder BOARD.scenario OUT_FOLDER
//!     recorder GAME.log OUT_FOLDER
//!
//! A scenario's `then:` lines are played first. `BOARD.answers`, where there
//! is one, then answers what the lines don't, in a decision log's own words, a
//! line an answer. A player with priority passes, unless the next line is what
//! they do instead. On a board with neither, where every player passes, what
//! the first player asked could have done is said as the lines to write. A
//! decision log of a game played from a scenario holds the board and every
//! answer, so it needs neither file.
//!
//! The board is played three times from its first priority round:
//!
//! 1. The answers above are given. The events and the answers go to
//!    `OUT_FOLDER/game.txt`.
//! 2. A provider that only reads those answers back plays the same game with
//!    nothing observing it, so the calls it logs are the engine's alone.
//! 3. The same again with the engine's trace on, which goes to
//!    `OUT_FOLDER/trace.jsonl`.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use mtgsim::cards::registry::CardRegistry;
use mtgsim::decision::provider::DecisionProvider;
use mtgsim::decision::question::{DecisionOption, PriorityAction, Question, Reask};
use mtgsim::scenario::{BuiltScenario, Scenario, SetupActions, SetupDriver};
use mtgsim::state::decision_log::{self, AnswerLine, GameStart, LoggedAnswer, LoggedDecision, Replay};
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

/// The lines of a board's `.answers`, each given where it is asked for, and
/// the seats that pass wherever no line says what its player does with
/// priority. Such a pass needs no line, though the player could have acted.
struct LinesOrPass<'a> {
    lines: Replay<'a>,
    /// Who answers each line, and whether it is what they do with priority.
    speakers: Vec<(PlayerId, bool)>,
    /// No line has anyone act, and what the first player asked could do has
    /// not been said yet.
    no_line_acts: Cell<bool>,
}

impl<'a> LinesOrPass<'a> {
    fn new(lines: Vec<AnswerLine>, has_then_lines: bool) -> LinesOrPass<'a> {
        let speakers = lines.iter().map(|line| (line.player, line.kind == Question::ChoosePriorityAction.as_str())).collect();
        let no_line_acts = Cell::new(lines.is_empty() && !has_then_lines);
        LinesOrPass { lines: Replay::new(lines).then(&SeatsThatPass), speakers, no_line_acts }
    }
}

/// Says each thing `player` could do with priority, as the line that does it.
fn say_what_could_be_done(game: &GameState, player: PlayerId, question: &Question, options: &[DecisionOption]) {
    eprintln!("No line has anyone act, so every player passes. What player {player} could do first, each as the line to write in a file beside the scenario, with its name and `.answers`:");
    for (place, option) in options.iter().enumerate() {
        if !matches!(option, DecisionOption::PriorityAction(PriorityAction::Pass)) {
            let answer = LoggedAnswer::Picks(&[place]);
            eprintln!("  {}", AnswerLine::of(game, 1, &LoggedDecision { player, question, options, answer, only_legal: false }));
        }
    }
}

impl DecisionProvider for LinesOrPass<'_> {
    fn pick_n(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        let next = self.speakers.get(self.speakers.len() - self.lines.remaining());
        if matches!(question, Question::ChoosePriorityAction) && next != Some(&(player, true)) {
            if self.no_line_acts.replace(false) {
                say_what_could_be_done(game, player, question, options);
            }
            return SeatsThatPass.pick_n(game, player, question, reask, options, bounds);
        }
        self.lines.pick_n(game, player, question, reask, options, bounds)
    }

    fn pick_number(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, least: u64, most: u64) -> u64 {
        self.lines.pick_number(game, player, question, reask, least, most)
    }

    fn allocate(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, total: u64, buckets: &[DecisionOption], least: &[u64], most: Option<&[u64]>) -> Vec<u64> {
        self.lines.allocate(game, player, question, reask, total, buckets, least, most)
    }

    fn choose_ordering(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options: &[DecisionOption]) -> Vec<usize> {
        self.lines.choose_ordering(game, player, question, reask, options)
    }
}

/// The seats once the answers are spent: each passes, and a question a pass
/// does not answer stops the recording, with the line that would answer it.
struct SeatsThatPass;

impl SeatsThatPass {
    fn refuse(&self, game: &GameState, player: PlayerId, question: &Question, options: &[DecisionOption], answer: LoggedAnswer) -> ! {
        let offered: Vec<String> = options.iter().map(|option| option.as_logged(game)).collect();
        let line = AnswerLine::of(game, 1, &LoggedDecision { player, question, options, answer, only_legal: false });
        eprintln!(
            "player {player} is asked {}, and nothing answers it. Write the answer in a file beside the scenario, with its name and `.answers`. One legal answer is the line\n  {line}\nOffered: {}",
            question.as_str(),
            offered.join(" | ")
        );
        std::process::exit(3);
    }
}

impl DecisionProvider for SeatsThatPass {
    fn pick_n(&self, game: &GameState, player: PlayerId, question: &Question, _: &Reask, options: &[DecisionOption], (fewest, _): (usize, usize)) -> Vec<usize> {
        let pass = options.iter().position(|option| matches!(option, DecisionOption::PriorityAction(PriorityAction::Pass)));
        match pass {
            Some(pass) => vec![pass],
            None => self.refuse(game, player, question, options, LoggedAnswer::Picks(&(0..fewest).collect::<Vec<_>>())),
        }
    }

    fn pick_number(&self, game: &GameState, player: PlayerId, question: &Question, _: &Reask, least: u64, _: u64) -> u64 {
        self.refuse(game, player, question, &[], LoggedAnswer::Number(least))
    }

    fn allocate(&self, game: &GameState, player: PlayerId, question: &Question, _: &Reask, total: u64, buckets: &[DecisionOption], least: &[u64], most: Option<&[u64]>) -> Vec<u64> {
        // The least each takes, and what is left over to the first that have room for it.
        let (mut amounts, mut left) = (least.to_vec(), total.saturating_sub(least.iter().sum()));
        for (place, amount) in amounts.iter_mut().enumerate() {
            let more = most.map_or(left, |most| left.min(most[place].saturating_sub(*amount)));
            *amount += more;
            left -= more;
        }
        self.refuse(game, player, question, buckets, LoggedAnswer::Allocation(&amounts))
    }

    fn choose_ordering(&self, game: &GameState, player: PlayerId, question: &Question, _: &Reask, options: &[DecisionOption]) -> Vec<usize> {
        self.refuse(game, player, question, options, LoggedAnswer::Order(&(0..options.len()).collect::<Vec<_>>()))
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
    let (scenario, lines, from_log) = board_and_answers(Path::new(board));
    let build = || scenario.build(&CardRegistry::default_registry()).unwrap_or_else(|e| stop(&format!("{board}: {e}")));

    let BuiltScenario { mut game, setup } = build();
    game.state.record_events();
    let kept = keep_answers(&mut game.state);
    if from_log {
        // It holds the answers the `then:` lines gave, among the rest.
        play(&mut game, &SetupDriver::new(SetupActions::default(), &Replay::new(lines).then(&SeatsThatPass)));
    } else {
        let given = LinesOrPass::new(lines, !setup.is_empty());
        play(&mut game, &SetupDriver::new(setup, &given));
        if given.lines.remaining() > 0 {
            stop(&format!("{board}: the last {} of its answers were never asked for", given.lines.remaining()));
        }
    }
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

/// The board a file names and the answers given on it, and whether the file
/// is a decision log.
fn board_and_answers(file: &Path) -> (Scenario, Vec<AnswerLine>, bool) {
    let at = file.display();
    let read = |path: &Path| fs::read_to_string(path).unwrap_or_else(|e| stop(&format!("{}: {e}", path.display())));
    let parse = |text: &str| Scenario::parse(text).unwrap_or_else(|e| stop(&format!("{at}: {e}")));
    if file.extension().is_some_and(|extension| extension == "log") {
        let log = decision_log::read(&read(file)).unwrap_or_else(|e| stop(&format!("{at}: {e}")));
        let GameStart::Scenario { seed, text, .. } = log.start else {
            stop(&format!("{at} is a game dealt from decks. Save the board you want to see as a scenario, and record that"));
        };
        return (Scenario { seed, ..parse(&text) }, log.answers, true);
    }
    let answers = file.with_extension("answers");
    let lines = if answers.exists() { read(&answers) } else { String::new() };
    let answer = |line: &str| AnswerLine::read(line).unwrap_or_else(|why| stop(&format!("{}: `{line}`: {why}", answers.display())));
    let lines = lines.lines().filter(|line| !line.is_empty() && !line.starts_with('#')).map(answer).collect();
    (parse(&read(file)), lines, false)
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
