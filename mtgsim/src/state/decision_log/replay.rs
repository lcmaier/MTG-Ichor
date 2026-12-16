//! The replay: a `DecisionProvider` that answers from a decision log, so the
//! engine cannot tell a replayed answer from a live one and nothing on the
//! event path changes (`setup-architecture.md` §7.1).
//!
//! **Exact within a build, as far as the game goes across two** (§7.2,
//! decision 6). Each line names what it chose, and the replay finds that
//! option wherever this build lists it. A question with one legal answer may
//! be asked by one build and taken by another, and its answer is the only
//! one, so an `only_legal` line no question matches is passed over, and such a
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

use crate::decision::ask::{WhoAnswers, try_validate_allocation, who_answers_allocation, try_validate_pick_number, who_answers_pick_number, who_answers_ordering, who_answers_pick_n, try_validate_ordering, try_validate_pick_n};
use crate::decision::question::{Reask, Question, DecisionOption};
use crate::decision::provider::{DecisionProvider, ClientPreferences, RunStopReason};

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

    /// Stop the replay at its next answer, with `RunStopReason::SupersededByNewerReplay`: a newer
    /// one is starting.
    pub fn supersede(&self) {
        self.superseded.store(true, Ordering::Relaxed);
    }
}

/// Where a prompt's answer comes from.
enum Next<'l, T> {
    Line(&'l AnswerLine),
    /// The question has one legal answer and no line asks it.
    OnlyLegal(T),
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

    /// Where the answer to this prompt comes from, passing over the
    /// `only_legal` lines no question asks; `who_answers` is what the prompt's
    /// own finder says of it.
    fn next<T>(&self, game: &GameState, player: PlayerId, question: &Question, who_answers: WhoAnswers<T>) -> Next<'_, T> {
        if self.control.superseded.load(Ordering::Relaxed) {
            RunStopReason::SupersededByNewerReplay.stop_run_with_silent_panic();
        }
        loop {
            let Some(line) = self.lines.get(self.next.get()) else {
                return match self.seats {
                    Some(seats) => {
                        game.resume_layer_audit();
                        Next::Seats(seats)
                    }
                    None => RunStopReason::LogSpent { total_answers_replayed: self.lines.len() }.stop_run_with_silent_panic(),
                };
            };
            let step = position_word(game.phase);
            if line.player == player && line.kind == question.as_str() && line.turn == game.turn_number && line.step == step {
                return Next::Line(line);
            }
            if line.only_legal {
                self.next.set(self.next.get() + 1);
                continue;
            }
            if let WhoAnswers::Engine { only_legal_answer } = who_answers {
                return Next::OnlyLegal(only_legal_answer);
            }
            self.diverge(
                line,
                format!(
                    "it has player {} answering {} in turn {}, {}, and the engine asks player {player} {} in turn {}, {step}",
                    line.player,
                    line.kind,
                    line.turn,
                    line.step,
                    question.as_str(),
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
        RunStopReason::ReplayDiverged { diverged_at_answer_number: line.number, why: format!("{why}{engines}") }.stop_run_with_silent_panic()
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
        question: &Question,
        reask: &Reask,
        options: &[DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        let line = match self.next(game, player, question, who_answers_pick_n(options.len(), bounds)) {
            Next::Line(line) => line,
            Next::OnlyLegal(only_legal) => return only_legal,
            Next::Seats(seats) => return seats.pick_n(game, player, question, reask, options, bounds),
        };
        let Chosen::Picks(chosen) = &line.chosen else { self.shape(line, "picks") };
        let picks = self.found(line, game, options, chosen);
        self.fits(line, try_validate_pick_n(&picks, options.len(), bounds));
        self.answered();
        picks
    }

    fn pick_number(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, min: u64, max: u64) -> u64 {
        let line = match self.next(game, player, question, who_answers_pick_number(min, max)) {
            Next::Line(line) => line,
            Next::OnlyLegal(only_legal) => return only_legal,
            Next::Seats(seats) => return seats.pick_number(game, player, question, reask, min, max),
        };
        let Chosen::Number(number) = line.chosen else { self.shape(line, "a number") };
        self.fits(line, try_validate_pick_number(number, min, max));
        self.answered();
        number
    }

    fn allocate(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
        total: u64,
        buckets: &[DecisionOption],
        per_bucket_mins: &[u64],
        per_bucket_maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        let line = match self.next(game, player, question, who_answers_allocation(total, per_bucket_mins, per_bucket_maxs)) {
            Next::Line(line) => line,
            Next::OnlyLegal(only_legal) => return only_legal,
            Next::Seats(seats) => return seats.allocate(game, player, question, reask, total, buckets, per_bucket_mins, per_bucket_maxs),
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
        self.fits(line, try_validate_allocation(&allocation, total, per_bucket_mins, per_bucket_maxs));
        self.answered();
        allocation
    }

    fn choose_ordering(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options_to_order: &[DecisionOption]) -> Vec<usize> {
        let line = match self.next(game, player, question, who_answers_ordering(options_to_order.len())) {
            Next::Line(line) => line,
            Next::OnlyLegal(only_legal) => return only_legal,
            Next::Seats(seats) => return seats.choose_ordering(game, player, question, reask, options_to_order),
        };
        let Chosen::Order(chosen) = &line.chosen else { self.shape(line, "an order") };
        let order = self.found(line, game, options_to_order, chosen);
        self.fits(line, try_validate_ordering(&order, options_to_order.len()));
        self.answered();
        order
    }

    fn client_preferences(&self, player: PlayerId) -> ClientPreferences {
        match self.seats {
            Some(seats) if self.remaining() == 0 => seats.client_preferences(player),
            Some(_) | None => ClientPreferences { asked_when_only_pass_is_legal: true },
        }
    }
}

/// Where the option a replayed answer writes as `chosen` sits in `options`:
/// the first not in `taken` whose words are those.
///
/// Every option writes what it is, so two whose words are the same are one
/// choice twice, and an answer naming those words twice takes both.
fn index_of_logged_text(options: &[DecisionOption], game: &GameState, chosen: &str, taken: &[usize]) -> Option<usize> {
    (0..options.len()).find(|&i| !taken.contains(&i) && options[i].as_logged(game) == chosen)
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
    use crate::decision::question::{CostComponent, PriorityAction};
    use crate::decision::provider::ScriptedDecisionProvider;

    /// A replay of one line, player 0's answer to `question` where `game` stands.
    fn answering<'a>(game: &GameState, question: &Question, chosen: Chosen) -> Replay<'a> {
        let (turn, step) = (game.turn_number, position_word(game.phase));
        Replay::new(vec![AnswerLine { number: 1, turn, step, player: 0, kind: question.as_str().to_string(), only_legal: false, chosen }])
    }

    fn the_seats_the_other_way_round() -> [DecisionOption; 2] {
        [DecisionOption::Player(1), DecisionOption::Player(0)]
    }

    /// An answer names what it chose, so a list in another order, or a
    /// longer one, still finds it; and of two options with the same words, it
    /// says which.
    #[test]
    fn an_answer_is_found_wherever_another_build_lists_it() {
        let mut game = setup_two_player_game();
        let card = |name: &str| CardRegistry::default_registry().create(name).unwrap();
        let bolt = put_in_hand(&mut game, card("Lightning Bolt"), 0);
        let forest = put_in_hand(&mut game, card("Forest"), 0);
        let (pass, cast, play) = (
            DecisionOption::PriorityAction(PriorityAction::Pass),
            DecisionOption::PriorityAction(PriorityAction::CastSpell(bolt)),
            DecisionOption::PriorityAction(PriorityAction::PlayLand(forest)),
        );
        let chosen = cast.as_logged(&game);
        let reordered = [play, cast, pass];
        assert_eq!(index_of_logged_text(&reordered, &game, &chosen, &[]), Some(1));
        assert_eq!(index_of_logged_text(&reordered, &game, &chosen, &[1]), None, "a taken option is passed over");
        assert_eq!(index_of_logged_text(&reordered[..1], &game, &chosen, &[]), None, "not offered");

        // Two options whose words are the same are one choice twice: an
        // answer naming them twice takes both, whichever first.
        let twins = [DecisionOption::Number(2), DecisionOption::Number(2)];
        assert_eq!(index_of_logged_text(&twins, &game, "number 2", &[]), Some(0));
        assert_eq!(index_of_logged_text(&twins, &game, "number 2", &[0]), Some(1));
    }

    /// The log wrote player 0's share first. Offered player 1 first, the
    /// answer still gives each seat its own: a share follows its bucket.
    #[test]
    fn a_share_follows_its_bucket_wherever_the_build_lists_it() {
        let game = setup_two_player_game();
        let question = Question::DivideAmongRecipients { source: ObjectId::UNASSIGNED };
        let shares = Chosen::Allocation(vec![(1, "player 0".to_string()), (2, "player 1".to_string())]);
        let answer = answering(&game, &question, shares).allocate(&game, 0, &question, &Reask::No, 3, &the_seats_the_other_way_round(), &[1, 1], None);
        assert_eq!(answer, vec![2, 1]);
    }

    #[test]
    fn a_pick_finds_its_option_wherever_the_build_lists_it() {
        let game = setup_two_player_game();
        let question = Question::ChoosePlayer { source: ObjectId::UNASSIGNED, is_secret_choice: false, choosing_for_player: 0 };
        let picked = Chosen::Picks(vec!["player 0".to_string()]);
        let answer = answering(&game, &question, picked).pick_n(&game, 0, &question, &Reask::No, &the_seats_the_other_way_round(), (1, 1));
        assert_eq!(answer, vec![1]);
    }

    #[test]
    fn an_order_finds_its_items_wherever_the_build_lists_them() {
        let game = setup_two_player_game();
        let question = Question::OrderCostReductions { paying_for: ObjectId::UNASSIGNED };
        let ordered = Chosen::Order(vec!["player 0".to_string(), "player 1".to_string()]);
        let answer = answering(&game, &question, ordered).choose_ordering(&game, 0, &question, &Reask::No, &the_seats_the_other_way_round());
        assert_eq!(answer, vec![1, 0]);
    }

    /// Two parts whose costs read alike are told apart by what pays them,
    /// since the replay finds an answer by its words: an order of "sacrifice 1"
    /// and "sacrifice 1" comes back the way it was given.
    #[test]
    fn an_order_of_two_sacrifices_finds_each_by_what_pays_it() {
        let mut game = setup_two_player_game();
        let (bears, lions) = (put_on_battlefield(&mut game, grizzly_bears(), 0), put_on_battlefield(&mut game, savannah_lions(), 0));
        let sacrificing = |filter, paid_by| DecisionOption::CostComponent(CostComponent { cost: Cost::Sacrifice(filter, 1), paid_with: vec![paid_by] });
        let options = [sacrificing(ObjectFilter::All, bears), sacrificing(ObjectFilter::Token, lions)];
        let question = Question::OrderCostPayments { paying_for: ObjectId::UNASSIGNED };
        let ordered = Chosen::Order(vec![options[1].as_logged(&game), options[0].as_logged(&game)]);
        let answer = answering(&game, &question, ordered).choose_ordering(&game, 0, &question, &Reask::No, &options);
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
        seats.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::PlayLand(forest))]);
        game.pause_layer_audit();
        let replay = Replay::new(Vec::new()).then(&seats);
        assert_eq!(game.run_priority_round(&replay), Ok(PriorityResult::ActionTaken));
        assert!(game.layer_memo.audited());
    }
}
