//! A choice of modes as the window is sent it, kept off a game a test builds:
//! the engine's own offer, for boards no review scenario can make, such as one
//! with a fixture the registry leaves out, as Pawprint Parade is.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use devgui::bridge::ToWindow;
use devgui::prompt::Prompt;
use devgui::snapshot::Snapshot;
use devgui::view_model::WindowState;
use mtgsim::cards::fixtures;
use mtgsim::objects::card_data::CardData;
use mtgsim::state::game_state::GameState;
use mtgsim::test_support::{put_in_hand, setup_game};
use mtgsim::types::ids::PlayerId;
use mtgsim::types::mana::ManaType;
use mtgsim::decision::question::{Reask, Question, DecisionOption};
use mtgsim::decision::provider::DecisionProvider;
use mtgsim::words::why::OpenQuestion;
use mtgsim::autopilot::mana_window_stop::ManaWindowStop;

/// What the bridge's seat would send at a choice of modes.
pub struct Asked {
    pub snapshot: Snapshot,
    pub prompt: Prompt,
}

impl Asked {
    /// The window at this question, as it is received.
    pub fn window(self) -> WindowState {
        let mut state = WindowState::default();
        state.receive(ToWindow::Prompt { snapshot: Box::new(self.snapshot), prompt: self.prompt, yielding: None, why: None });
        state
    }
}

/// A seat that keeps what the window would be sent at the first choice of
/// modes it is asked, and gives the first legal answer to everything, a
/// number aside: `x`, where it is in range.
pub struct Keeping {
    kept: Rc<RefCell<Option<Asked>>>,
    x: Option<u64>,
}

impl DecisionProvider for Keeping {
    fn pick_n(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        if matches!(question, Question::ChooseModes { .. }) && self.kept.borrow().is_none() {
            let prompt = Prompt::pick_n(game, OpenQuestion { player, question, reask, options }, bounds);
            *self.kept.borrow_mut() = Some(Asked { snapshot: Snapshot::build(game, player), prompt });
        }
        (0..bounds.0).collect()
    }

    fn pick_number(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, min: u64, max: u64) -> u64 {
        self.x.map_or(min, |x| x.clamp(min, max))
    }

    fn allocate(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, _: u64, _: &[DecisionOption], _: &[u64], _: Option<&[u64]>) -> Vec<u64> {
        panic!("nothing on these boards divides")
    }

    fn choose_ordering(&self, _: &GameState, _: PlayerId, _: &Question, _: &Reask, options_to_order: &[DecisionOption]) -> Vec<usize> {
        (0..options_to_order.len()).collect()
    }
}

/// A keeping seat, and where it keeps what it was asked.
pub fn keeping() -> (Keeping, Rc<RefCell<Option<Asked>>>) {
    let kept = Rc::new(RefCell::new(None));
    (Keeping { kept: Rc::clone(&kept), x: None }, kept)
}

/// The Pawprint Parade fixture's choice of modes, cast at two seats: three
/// pawprints over modes of one, two and one, so a mode both repeats and fits
/// once.
pub fn pawprint_parade() -> Asked {
    cast(&mut setup_game(2), fixtures::pawprint_parade(), &[(ManaType::Green, 2)])
}

/// `card`'s choice of modes, cast by player 0 from `mana` floating.
pub fn cast(game: &mut GameState, card: Arc<CardData>, mana: &[(ManaType, u64)]) -> Asked {
    cast_with_x(game, card, mana, None)
}

/// As [`cast`], with `x` announced for a count of X, which is asked first.
pub fn cast_with_x(game: &mut GameState, card: Arc<CardData>, mana: &[(ManaType, u64)], x: Option<u64>) -> Asked {
    let id = put_in_hand(game, card, 0);
    for &(mana_type, n) in mana {
        game.players[0].mana_pool.add(mana_type, n);
    }
    let (seat, kept) = keeping();
    game.cast_spell(0, id, &ManaWindowStop::new(Keeping { x, ..seat })).expect("castable from the mana floating");
    kept.take().expect("its modes were asked")
}
