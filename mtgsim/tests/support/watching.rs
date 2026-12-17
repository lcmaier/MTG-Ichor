//! A provider that notes what each prompt offered, for a test that reads who
//! was asked and among what: the scripted provider's own record
//! (`ScriptedDecisionProvider::asked_of`) keeps the question and not its
//! options.

use std::cell::RefCell;
use std::rc::Rc;

use mtgsim::decision::provider::{DecisionProvider, ClientPreferences};
use mtgsim::decision::question::{Reask, Question, DecisionOption};
use mtgsim::state::game_state::GameState;
use mtgsim::types::ids::PlayerId;

/// What each prompt offered: who was asked, the question, and its options,
/// a number's as its least and most.
#[derive(Default)]
pub struct Asked {
    pub of_options: RefCell<Vec<(PlayerId, Question, Vec<DecisionOption>)>>,
    /// How few and how many of its options each prompt of `of_options`
    /// let its player pick, in the same order.
    pub picks_allowed: RefCell<Vec<(usize, usize)>>,
    pub of_numbers: RefCell<Vec<(PlayerId, Question, u64, u64)>>,
}

/// A provider that notes each prompt in `asked` and answers through `inner`.
pub struct Watching<D> {
    inner: D,
    asked: Rc<Asked>,
}

impl<D> Watching<D> {
    pub fn new(inner: D) -> (Self, Rc<Asked>) {
        let asked = Rc::new(Asked::default());
        (Watching { inner, asked: Rc::clone(&asked) }, asked)
    }
}

impl<D: DecisionProvider> DecisionProvider for Watching<D> {
    fn pick_n(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        self.asked.of_options.borrow_mut().push((player, question.clone(), options.to_vec()));
        self.asked.picks_allowed.borrow_mut().push(bounds);
        self.inner.pick_n(game, player, question, reask, options, bounds)
    }

    fn pick_number(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, min: u64, max: u64) -> u64 {
        self.asked.of_numbers.borrow_mut().push((player, question.clone(), min, max));
        self.inner.pick_number(game, player, question, reask, min, max)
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
        self.inner.allocate(game, player, question, reask, total, buckets, per_bucket_mins, per_bucket_maxs)
    }

    fn choose_ordering(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options_to_order: &[DecisionOption]) -> Vec<usize> {
        self.inner.choose_ordering(game, player, question, reask, options_to_order)
    }

    fn client_preferences(&self, player: PlayerId) -> ClientPreferences {
        self.inner.client_preferences(player)
    }
}
