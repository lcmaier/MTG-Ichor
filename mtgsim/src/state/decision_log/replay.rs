//! The replay: a `DecisionProvider` that answers from a decision log, so the
//! engine cannot tell a replayed answer from a live one and nothing on the
//! event path changes (`setup-architecture.md` §7.1).
//!
//! **Exact within a build, as far as the game goes across two** (§7.2,
//! decision 6). Each line names what it chose, and the replay finds that
//! option wherever this build lists it. A question with one legal answer may
//! be asked by one build and taken by another, and its answer is the only
//! one, so a forced line no question matches is passed over and a forced
//! question no line matches is answered: neither changes the game. Anything
//! else that disagrees stops the run naming the line.
//!
//! While lines remain, every seat stops at every priority point, so the
//! engine asks the passes it would otherwise take itself, which the log
//! records too. Once they are spent the seats answer, or the run stops.

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::scenario::position_word;
use crate::state::decision_log::{AnswerLine, Chosen, Log};
use crate::state::game_state::GameState;
use crate::state::trace::COMMIT;
use crate::types::ids::PlayerId;

use crate::decision::ask::{allocation_fits, forced_allocation, number_fits, forced_number, forced_order, forced_pick, order_fits, pick_fits};
use crate::decision::question::{DecisionContext, DecisionKind, DecisionOption, index_of_logged_text};
use crate::decision::provider::{DecisionProvider, SeatMode, RunStop};

/// A replay of a log's answers.
pub struct Replay<'a> {
    lines: Vec<AnswerLine>,
    /// The engine that wrote the lines, which a divergence names beside this
    /// one when they differ.
    written_by: Option<String>,
    next: Cell<usize>,
    /// Who answers once the lines are spent; nobody stops the run instead.
    seats: Option<&'a dyn DecisionProvider>,
    control: Arc<ReplayControl>,
}

/// What another thread reads of a replay, and how it stops one.
#[derive(Debug, Default)]
pub struct ReplayControl {
    answered: AtomicUsize,
    superseded: AtomicBool,
}

impl ReplayControl {
    /// The lines answered so far.
    pub fn answered(&self) -> usize {
        self.answered.load(Ordering::Relaxed)
    }

    /// Stop the replay at its next answer, with `RunStop::SupersededByNewerReplay`: a newer
    /// one is starting.
    pub fn supersede(&self) {
        self.superseded.store(true, Ordering::Relaxed);
    }
}

/// Where a prompt's answer comes from.
enum Next<'l, T> {
    Line(&'l AnswerLine),
    /// The question has one legal answer and no line asks it.
    Forced(T),
    /// The lines are spent and the seats answer.
    Seats(&'l dyn DecisionProvider),
}

impl<'a> Replay<'a> {
    /// A replay of `lines` that stops the run once they are spent.
    pub fn new(lines: Vec<AnswerLine>) -> Replay<'a> {
        Replay { lines, written_by: None, next: Cell::new(0), seats: None, control: Arc::default() }
    }

    /// A replay of a log's answers, which names the engine that wrote them in
    /// a divergence.
    pub fn of(log: Log) -> Replay<'a> {
        Replay { written_by: Some(log.engine), ..Replay::new(log.answers) }
    }

    /// Hand every prompt after the last line to `seats`.
    pub fn then(self, seats: &'a dyn DecisionProvider) -> Replay<'a> {
        Replay { seats: Some(seats), ..self }
    }

    pub fn control(&self) -> Arc<ReplayControl> {
        Arc::clone(&self.control)
    }

    /// Stopped through `control`, which another thread made before this
    /// replay existed, so it can supersede the replay from the start.
    pub fn with_control(self, control: Arc<ReplayControl>) -> Replay<'a> {
        Replay { control, ..self }
    }

    /// Lines not yet answered.
    pub fn remaining(&self) -> usize {
        self.lines.len() - self.next.get()
    }

    /// Where the answer to this prompt comes from, passing over the forced
    /// lines no question asks; `forced` is the prompt's one legal answer, if it
    /// has one.
    fn next<T>(&self, game: &GameState, player: PlayerId, kind: &DecisionKind, forced: Option<T>) -> Next<'_, T> {
        if self.control.superseded.load(Ordering::Relaxed) {
            RunStop::SupersededByNewerReplay.end_run();
        }
        loop {
            let Some(line) = self.lines.get(self.next.get()) else {
                return match self.seats {
                    Some(seats) => {
                        game.resume_layer_audit();
                        Next::Seats(seats)
                    }
                    None => RunStop::LogSpent { answers_replayed: self.lines.len() }.end_run(),
                };
            };
            let step = position_word(game.phase);
            if line.player == player && line.kind == kind.as_str() && line.turn == game.turn_number && line.step == step {
                return Next::Line(line);
            }
            if line.forced {
                self.next.set(self.next.get() + 1);
                continue;
            }
            if let Some(forced) = forced {
                return Next::Forced(forced);
            }
            self.diverge(
                line,
                format!(
                    "it has player {} answering {} in turn {}, {}, and the engine asks player {player} {} in turn {}, {step}",
                    line.player,
                    line.kind,
                    line.turn,
                    line.step,
                    kind.as_str(),
                    game.turn_number
                ),
            );
        }
    }

    /// The line was answered.
    fn answered(&self) {
        self.next.set(self.next.get() + 1);
        self.control.answered.store(self.next.get(), Ordering::Relaxed);
    }

    fn diverge(&self, line: &AnswerLine, why: String) -> ! {
        let engines = match &self.written_by {
            Some(theirs) if theirs != COMMIT => format!(" (written by engine {theirs}; this is {COMMIT})"),
            _ => String::new(),
        };
        RunStop::ReplayDiverged { log_line: line.number, why: format!("{why}{engines}") }.end_run()
    }

    /// The options `chosen` names, found in `options` by what each is.
    fn found(&self, line: &AnswerLine, game: &GameState, options: &[DecisionOption], chosen: &[String]) -> Vec<usize> {
        let mut found = Vec::new();
        for option in chosen {
            match index_of_logged_text(options, game, option, &found) {
                Some(index) => found.push(index),
                None => self.diverge(line, format!("it chose {option}, which is not offered")),
            }
        }
        found
    }

    fn fits(&self, line: &AnswerLine, fit: Result<(), String>) {
        if let Err(why) = fit {
            self.diverge(line, format!("its answer does not fit: {why}"));
        }
    }

    fn shape(&self, line: &AnswerLine, asked: &str) -> ! {
        let had = match line.chosen {
            Chosen::Picks(_) => "picks",
            Chosen::Number(_) => "a number",
            Chosen::Allocation(_) => "an allocation",
            Chosen::Order(_) => "an order",
        };
        self.diverge(line, format!("it answers with {had}, and the engine asks for {asked}"))
    }
}

impl DecisionProvider for Replay<'_> {
    fn pick_n(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        options: &[DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        let line = match self.next(game, player, &context.kind, forced_pick(options.len(), bounds)) {
            Next::Line(line) => line,
            Next::Forced(forced) => return forced,
            Next::Seats(seats) => return seats.pick_n(game, player, context, options, bounds),
        };
        let Chosen::Picks(chosen) = &line.chosen else { self.shape(line, "picks") };
        let picks = self.found(line, game, options, chosen);
        self.fits(line, pick_fits(&picks, options.len(), bounds));
        self.answered();
        picks
    }

    fn pick_number(&self, game: &GameState, player: PlayerId, context: &DecisionContext, min: u64, max: u64) -> u64 {
        let line = match self.next(game, player, &context.kind, forced_number(min, max)) {
            Next::Line(line) => line,
            Next::Forced(forced) => return forced,
            Next::Seats(seats) => return seats.pick_number(game, player, context, min, max),
        };
        let Chosen::Number(number) = line.chosen else { self.shape(line, "a number") };
        self.fits(line, number_fits(number, min, max));
        self.answered();
        number
    }

    fn allocate(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        total: u64,
        buckets: &[DecisionOption],
        per_bucket_mins: &[u64],
        per_bucket_maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        let line = match self.next(game, player, &context.kind, forced_allocation(total, per_bucket_mins, per_bucket_maxs)) {
            Next::Line(line) => line,
            Next::Forced(forced) => return forced,
            Next::Seats(seats) => return seats.allocate(game, player, context, total, buckets, per_bucket_mins, per_bucket_maxs),
        };
        let Chosen::Allocation(amounts) = &line.chosen else { self.shape(line, "an allocation") };
        let named: Vec<String> = amounts.iter().map(|(_, bucket)| bucket.clone()).collect();
        let at = self.found(line, game, buckets, &named);
        if at.len() != buckets.len() {
            self.diverge(line, format!("it allocates over {} buckets, and the engine offers {}", at.len(), buckets.len()));
        }
        let mut allocation = vec![0; buckets.len()];
        for (&bucket, (amount, _)) in at.iter().zip(amounts) {
            allocation[bucket] = *amount;
        }
        self.fits(line, allocation_fits(&allocation, total, per_bucket_mins, per_bucket_maxs));
        self.answered();
        allocation
    }

    fn choose_ordering(&self, game: &GameState, player: PlayerId, context: &DecisionContext, items: &[DecisionOption]) -> Vec<usize> {
        let line = match self.next(game, player, &context.kind, forced_order(items.len())) {
            Next::Line(line) => line,
            Next::Forced(forced) => return forced,
            Next::Seats(seats) => return seats.choose_ordering(game, player, context, items),
        };
        let Chosen::Order(chosen) = &line.chosen else { self.shape(line, "an order") };
        let order = self.found(line, game, items, chosen);
        self.fits(line, order_fits(&order, items.len()));
        self.answered();
        order
    }

    fn seat_mode(&self, player: PlayerId) -> SeatMode {
        match self.seats {
            Some(seats) if self.remaining() == 0 => seats.seat_mode(player),
            Some(_) | None => SeatMode { asked_when_only_pass_is_legal: true },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::printings::{grizzly_bears, savannah_lions};
    use crate::cards::registry::CardRegistry;
    use crate::engine::priority::PriorityResult;
    use crate::test_support::{put_in_hand, put_on_battlefield, setup_two_player_game};
    use crate::types::costs::Cost;
    use crate::types::effects::ObjectFilter;
    use crate::types::ids::ObjectId;
    use crate::decision::question::CostPart;
    use crate::decision::provider::{PriorityAction, ScriptedDecisionProvider};

    /// A replay of one line, player 0's answer to `kind` where `game` stands.
    fn answering<'a>(game: &GameState, kind: &DecisionKind, chosen: Chosen) -> Replay<'a> {
        let (turn, step) = (game.turn_number, position_word(game.phase));
        Replay::new(vec![AnswerLine { number: 1, turn, step, player: 0, kind: kind.as_str().to_string(), forced: false, chosen }])
    }

    fn the_seats_the_other_way_round() -> [DecisionOption; 2] {
        [DecisionOption::Player(1), DecisionOption::Player(0)]
    }

    /// The log wrote player 0's share first. Offered player 1 first, the
    /// answer still gives each seat its own: a share follows its bucket.
    #[test]
    fn a_share_follows_its_bucket_wherever_the_build_lists_it() {
        let game = setup_two_player_game();
        let kind = DecisionKind::DivideAmong { source: ObjectId::UNASSIGNED };
        let shares = Chosen::Allocation(vec![(1, "player 0".to_string()), (2, "player 1".to_string())]);
        let answer = answering(&game, &kind, shares).allocate(&game, 0, &DecisionContext::new(kind), 3, &the_seats_the_other_way_round(), &[1, 1], None);
        assert_eq!(answer, vec![2, 1]);
    }

    #[test]
    fn a_pick_finds_its_option_wherever_the_build_lists_it() {
        let game = setup_two_player_game();
        let kind = DecisionKind::ChoosePlayer { metadata: crate::decision::question::ChoiceMetadata::open(ObjectId::UNASSIGNED, 0) };
        let picked = Chosen::Picks(vec!["player 0".to_string()]);
        let answer = answering(&game, &kind, picked).pick_n(&game, 0, &DecisionContext::new(kind), &the_seats_the_other_way_round(), (1, 1));
        assert_eq!(answer, vec![1]);
    }

    #[test]
    fn an_order_finds_its_items_wherever_the_build_lists_them() {
        let game = setup_two_player_game();
        let kind = DecisionKind::OrderCostReductions { paying_for: ObjectId::UNASSIGNED };
        let ordered = Chosen::Order(vec!["player 0".to_string(), "player 1".to_string()]);
        let answer = answering(&game, &kind, ordered).choose_ordering(&game, 0, &DecisionContext::new(kind), &the_seats_the_other_way_round());
        assert_eq!(answer, vec![1, 0]);
    }

    /// Two parts whose costs read alike are told apart by what pays them,
    /// since the replay finds an answer by its words: an order of "sacrifice 1"
    /// and "sacrifice 1" comes back the way it was given.
    #[test]
    fn an_order_of_two_sacrifices_finds_each_by_what_pays_it() {
        let mut game = setup_two_player_game();
        let (bears, lions) = (put_on_battlefield(&mut game, grizzly_bears(), 0), put_on_battlefield(&mut game, savannah_lions(), 0));
        let sacrificing = |filter, paid_by| DecisionOption::CostPart(CostPart { cost: Cost::Sacrifice(filter, 1), paid_with: vec![paid_by] });
        let options = [sacrificing(ObjectFilter::All, bears), sacrificing(ObjectFilter::Token, lions)];
        let kind = DecisionKind::OrderCostPayments { paying_for: ObjectId::UNASSIGNED };
        let ordered = Chosen::Order(vec![options[1].as_logged(&game), options[0].as_logged(&game)]);
        let answer = answering(&game, &kind, ordered).choose_ordering(&game, 0, &DecisionContext::new(kind), &options);
        assert_eq!(answer, vec![1, 0]);
    }

    /// The audits paused for a replay's lines come back on as it hands the
    /// game to the seats, whose answers nothing has checked.
    #[cfg(debug_assertions)]
    #[test]
    fn the_audits_resume_as_the_seats_take_over() {
        let mut game = setup_two_player_game();
        let forest = put_in_hand(&mut game, CardRegistry::default_registry().create("Forest").unwrap(), 0);
        let seats = ScriptedDecisionProvider::new();
        seats.expect_choice(DecisionKind::ChoosePriorityAction, vec![DecisionOption::Action(PriorityAction::PlayLand(forest))]);
        game.pause_layer_audit();
        let replay = Replay::new(Vec::new()).then(&seats);
        assert_eq!(game.run_priority_round(&replay), Ok(PriorityResult::ActionTaken));
        assert!(game.layer_memo.audited());
    }
}
