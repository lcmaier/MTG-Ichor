//! The question as owned data: which primitive asked, what it asks, and each
//! option as `words::display`'s label plus the board things it names. The names
//! are what let the window make exactly those things clickable with no case per
//! `Question`.

use mtgsim::state::battlefield::AttackTarget;
use mtgsim::state::game_state::GameState;
use mtgsim::types::effects::ModeIndex;
use mtgsim::types::ids::{ObjectId, PlayerId};
use mtgsim::autopilot::auto_yield::Yield;
use mtgsim::decision::question::{Reask, Question, DecisionOption, TotalBound};
use mtgsim::decision::provider::PriorityAction;
use mtgsim::words::display::{mode_label, option_label, rejection, total_limit_words, what_the_option_does};
use mtgsim::words::why::{NotOfferedYet, OpenQuestion, WhyAbout, not_offered_yet, read_from_the_trace};

/// An answer, in the shape of the primitive that asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Picks(Vec<usize>),
    Number(u64),
    Allocation(Vec<u64>),
    Order(Vec<usize>),
}

/// What the window sends the engine's thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// The answer to the open prompt.
    Answer(Answer),
    /// Pass at the open priority prompt, and keep passing until the yield
    /// ends (`mtgsim::autopilot::auto_yield`). The seat sets it; the log has the pass.
    Yield(Yield),
    /// End the seat's yield. The open prompt stays open.
    StopYielding,
    /// Show this object's or player's why in the panel, answered now and at
    /// each question after; `None` closes the panel (`setup-architecture.md`
    /// §7c). The open prompt stays open.
    Why(Option<BoardRef>),
}

/// Which of the four `DecisionProvider` methods asked, with its bounds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Primitive {
    PickN { min: usize, max: usize },
    Number { min: u64, max: u64 },
    Allocate { total: u64, mins: Vec<u64>, maxs: Option<Vec<u64>> },
    Order,
}

/// A thing on the board an option names, or a why is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BoardRef {
    Object(ObjectId),
    Player(PlayerId),
}

impl BoardRef {
    /// What the engine's why is asked about.
    pub fn why_about(self) -> WhyAbout {
        match self {
            BoardRef::Object(id) => WhyAbout::Object(id),
            BoardRef::Player(player) => WhyAbout::Player(player),
        }
    }

    /// The board thing a why is about; none for an event.
    pub fn of(about: WhyAbout) -> Option<BoardRef> {
        match about {
            WhyAbout::Object(id) => Some(BoardRef::Object(id)),
            WhyAbout::Player(player) => Some(BoardRef::Player(player)),
            WhyAbout::Event(_) => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionView {
    pub label: String,
    /// `words::display::what_the_option_does`, for a label that doesn't say it.
    pub what_it_does: Option<&'static str>,
    /// In order: none, one, or a pair's two — attacker then what it attacks,
    /// blocker then what it blocks.
    pub refs: Vec<BoardRef>,
    /// The creature an attack option declares, which takes one target.
    pub attacker: Option<ObjectId>,
    /// A choice of modes' modes, by printed place, in the engine's order: what
    /// the window's mode picker ticks, and what its answer is matched by.
    pub modes: Option<Vec<ModeIndex>>,
    /// What this option adds to a pick's total, where the question limits
    /// one (`Question::ChooseObjectsWithATotal`).
    pub adds_to_the_total: Option<i64>,
}

/// What the numbers of a pick must add up to
/// (`Question::ChooseObjectsWithATotal`): an answer is legal as a whole, so
/// the window adds the picks up and never greys out an option alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TotalOfPicks {
    pub total_bound: TotalBound,
    /// `words::display::total_limit_words`: "total power 4 or less".
    pub limit_words: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prompt {
    /// The player asked: the window answers at that player's seat.
    pub player: PlayerId,
    /// The `Question` variant's name, which the decision log records.
    pub kind: String,
    pub question: String,
    /// `Question::referenced_object()`.
    pub referenced_object: Option<ObjectId>,
    /// Where a priority prompt offers `Pass`, which it always does: a
    /// priority prompt is the one a yield answers and Space passes at.
    pub pass: Option<usize>,
    /// Why the seat is asked again, in `words::display::rejection`'s words: the
    /// answer the engine rejected and the rule.
    pub rejection_reason: Option<String>,
    /// A why at this question reads the trace, so a replay answers it, not
    /// the seat (`mtgsim::words::why::read_from_the_trace`).
    pub why_reads_the_trace: bool,
    pub primitive: Primitive,
    /// The limit on a pick's total, where the question has one.
    pub total: Option<TotalOfPicks>,
    /// A pick's or an ordering's options, an allocation's buckets; none for a number.
    pub options: Vec<OptionView>,
    /// Each mode some option is a choice of, in printed order, labeled by
    /// `words::display::mode_label` with its place and words: the mode picker's rows.
    pub mode_labels: Vec<(ModeIndex, String)>,
    /// At CR 601.2g's window, each mana ability it does not offer until the
    /// pool holds its mana, with why.
    pub not_offered_yet: Vec<NotOfferedYet>,
}

impl Prompt {
    pub fn pick_n(game: &GameState, open: OpenQuestion, bounds: (usize, usize)) -> Prompt {
        Prompt::new(game, open, Primitive::PickN { min: bounds.0, max: bounds.1 })
    }

    pub fn number(game: &GameState, open: OpenQuestion, min: u64, max: u64) -> Prompt {
        Prompt::new(game, open, Primitive::Number { min, max })
    }

    pub fn allocate(game: &GameState, open: OpenQuestion, total: u64, mins: &[u64], maxs: Option<&[u64]>) -> Prompt {
        let primitive = Primitive::Allocate { total, mins: mins.to_vec(), maxs: maxs.map(<[u64]>::to_vec) };
        Prompt::new(game, open, primitive)
    }

    pub fn order(game: &GameState, open: OpenQuestion) -> Prompt {
        Prompt::new(game, open, Primitive::Order)
    }

    fn new(game: &GameState, open: OpenQuestion, primitive: Primitive) -> Prompt {
        let OpenQuestion { player, question, reask, options } = open;
        let total = match question {
            Question::ChooseObjectsWithATotal { total_kind, total_bound, .. } => {
                Some(TotalOfPicks { total_bound: *total_bound, limit_words: total_limit_words(*total_kind, *total_bound) })
            }
            _ => None,
        };
        // Each option's own number, found by the object it names.
        let adds_to_the_total = |option: &DecisionOption| match (question, option) {
            (Question::ChooseObjectsWithATotal { object_contributions_to_total, .. }, DecisionOption::Object(id)) => {
                object_contributions_to_total.iter().find(|(object, _)| object == id).map(|(_, number)| *number)
            }
            _ => None,
        };
        Prompt {
            player,
            kind: question.as_str().to_string(),
            question: mtgsim::words::display::question(game, question, player),
            referenced_object: question.referenced_object(),
            pass: options.iter().position(|option| matches!(option, DecisionOption::PriorityAction(PriorityAction::Pass))),
            rejection_reason: match reask {
                Reask::No => None,
                Reask::Because(rejection_reason) => Some(rejection(game, rejection_reason)),
            },
            why_reads_the_trace: read_from_the_trace(question),
            primitive,
            total,
            options: options
                .iter()
                .map(|option| OptionView { adds_to_the_total: adds_to_the_total(option), ..option_view(game, option) })
                .collect(),
            mode_labels: mode_labels(question, options),
            not_offered_yet: not_offered_yet(game, &open),
        }
    }
}

/// Each mode some option is a choice of, once, in printed order, with its
/// label: its place and its words, as the question carries them.
fn mode_labels(question: &Question, options: &[DecisionOption]) -> Vec<(ModeIndex, String)> {
    let mut modes: Vec<ModeIndex> = options
        .iter()
        .filter_map(|option| match option {
            DecisionOption::ModeSet(modes) => Some(modes),
            _ => None,
        })
        .flatten()
        .copied()
        .collect();
    modes.sort_unstable();
    modes.dedup();
    modes.into_iter().map(|mode| (mode, mode_label(question, mode))).collect()
}

/// The board things an option names, in the order `OptionView::refs` keeps.
fn option_view(game: &GameState, option: &DecisionOption) -> OptionView {
    let refs = match option {
        DecisionOption::Object(id) => vec![BoardRef::Object(*id)],
        DecisionOption::Player(player) => vec![BoardRef::Player(*player)],
        DecisionOption::PriorityAction(PriorityAction::Pass) => vec![],
        DecisionOption::PriorityAction(
            PriorityAction::CastSpell(id) | PriorityAction::PlayLand(id) | PriorityAction::ActivateAbility(id, _),
        ) => vec![BoardRef::Object(*id)],
        DecisionOption::SingleAttackDeclaration { attacker, attacked_player_or_permanent } => {
            vec![BoardRef::Object(*attacker), attack_target_ref(attacked_player_or_permanent)]
        }
        DecisionOption::SingleBlockDeclaration { blocker, blocked_attacker } => {
            vec![BoardRef::Object(*blocker), BoardRef::Object(*blocked_attacker)]
        }
        DecisionOption::TriggerToOrder(trigger) => std::iter::once(trigger.source.id)
            .chain(trigger.triggered_by.iter().copied())
            .map(BoardRef::Object)
            .collect(),
        DecisionOption::Replacement(_) => option.effect_source().into_iter().map(BoardRef::Object).collect(),
        DecisionOption::CostPart(part) => part.paid_with.iter().copied().map(BoardRef::Object).collect(),
        // A pile is chosen as a whole by its button: a click on one of its
        // objects would pick it by that object alone, and a pile of two
        // would read as an attack's or a block's pair.
        DecisionOption::Pile(_) => vec![],
        // An existence that has left is no board thing.
        DecisionOption::ObjectLKI(_)
        | DecisionOption::NormalCost
        | DecisionOption::AlternativeCost(_)
        | DecisionOption::AdditionalCost(_)
        | DecisionOption::Number(_)
        | DecisionOption::ModeSet(_)
        | DecisionOption::Color(_)
        | DecisionOption::CreatureType(_)
        | DecisionOption::CardType(_)
        | DecisionOption::Word(_)
        | DecisionOption::CounterType(_)
        | DecisionOption::ManaTypeToPayGeneric(_) => vec![],
    };
    let modes = match option {
        DecisionOption::ModeSet(modes) => Some(modes.clone()),
        _ => None,
    };
    let attacker = match option {
        DecisionOption::SingleAttackDeclaration { attacker, .. } => Some(*attacker),
        _ => None,
    };
    OptionView {
        label: option_label(game, option),
        what_it_does: what_the_option_does(option),
        refs,
        attacker,
        modes,
        adds_to_the_total: None,
    }
}

fn attack_target_ref(target: &AttackTarget) -> BoardRef {
    match target {
        AttackTarget::Player(player) => BoardRef::Player(*player),
        AttackTarget::Planeswalker(id) | AttackTarget::Battle(id) => BoardRef::Object(*id),
    }
}

#[cfg(test)]
mod tests {

    use mtgsim::test_support::{put_on_battlefield, setup_two_player_game, vanilla_creature};
    use mtgsim::types::card_types::{CardType, CreatureType};
    use mtgsim::types::colors::Color;

    use super::*;

    /// The view model reads a pair's first ref as what the person clicks
    /// first, so an attack and a block name the creature acting first.
    #[test]
    fn a_pair_names_the_creature_acting_first() {
        let mut game = setup_two_player_game();
        let attacker = put_on_battlefield(&mut game, vanilla_creature(2, 2, &[]), 0);
        let blocker = put_on_battlefield(&mut game, vanilla_creature(3, 3, &[]), 1);
        let attack = option_view(&game, &DecisionOption::SingleAttackDeclaration { attacker, attacked_player_or_permanent: AttackTarget::Player(1) });
        assert_eq!(attack.refs, [BoardRef::Object(attacker), BoardRef::Player(1)], "{}", attack.label);
        let block = option_view(&game, &DecisionOption::SingleBlockDeclaration { blocker, blocked_attacker: attacker });
        assert_eq!(block.refs, [BoardRef::Object(blocker), BoardRef::Object(attacker)], "{}", block.label);
    }

    /// A value chosen as an effect resolves is a word and no board thing, so
    /// it is a button and nothing on the board lights up; a chosen player is
    /// their seat. The question names what asks.
    #[test]
    fn a_chosen_values_options_are_words_and_a_chosen_player_is_a_seat() {
        let mut game = setup_two_player_game();
        let source = put_on_battlefield(&mut game, vanilla_creature(2, 2, &[]), 0);
        let shown = |question: Question, option: DecisionOption| {
            let prompt = Prompt::pick_n(&game, OpenQuestion { player: 0, question: &question, reask: &Reask::No, options: &[option] }, (1, 1));
            (prompt.question, prompt.options[0].label.clone(), prompt.options[0].refs.clone())
        };
        let (question, label, refs) = shown(Question::ChooseColor { source, is_secret_choice: false, choosing_for_player: 0 }, DecisionOption::Color(Color::Blue));
        assert!(question.starts_with("Choose a color for "), "{question}");
        assert_eq!((label.as_str(), refs), ("Blue", vec![]));
        let (question, label, refs) =
            shown(Question::ChooseCreatureType { source, is_secret_choice: false, choosing_for_player: 0 }, DecisionOption::CreatureType(CreatureType::TimeLord));
        assert!(question.starts_with("Choose a creature type for "), "{question}");
        assert_eq!((label.as_str(), refs), ("Time Lord", vec![]));
        let (question, label, refs) = shown(Question::ChooseCardType { source, is_secret_choice: false, choosing_for_player: 0 }, DecisionOption::CardType(CardType::Artifact));
        assert!(question.starts_with("Choose a card type for "), "{question}");
        assert_eq!((label.as_str(), refs), ("Artifact", vec![]));
        let (_, _, refs) = shown(Question::ChoosePlayer { source, is_secret_choice: false, choosing_for_player: 0 }, DecisionOption::Player(1));
        assert_eq!(refs, [BoardRef::Player(1)]);
    }

    /// "For each player, choose friend or foe": the question asked of player
    /// 0 about player 1 says whom the answer is for, so the person at the
    /// seat knows which player they are answering about.
    #[test]
    fn a_question_answered_for_another_player_names_them() {
        let mut game = setup_two_player_game();
        let source = put_on_battlefield(&mut game, vanilla_creature(2, 2, &[]), 0);
        let question = Question::ChooseWord { source, is_secret_choice: false, choosing_for_player: 1 };
        let prompt = Prompt::pick_n(&game, OpenQuestion { player: 0, question: &question, reask: &Reask::No, options: &[DecisionOption::Word("friend")] }, (1, 1));
        assert!(prompt.question.ends_with(", answering for Player 1"), "{}", prompt.question);
    }

    /// A vote is its own question (CR 701.38): it says "vote", and a vote for
    /// a permanent lights that permanent, where a word is only a button.
    #[test]
    fn a_vote_says_so_and_a_voted_permanent_lights_up() {
        let mut game = setup_two_player_game();
        let source = put_on_battlefield(&mut game, vanilla_creature(2, 2, &[]), 0);
        let candidate = put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), 1);
        let question = Question::Vote { source, is_secret_choice: false, choosing_for_player: 0, how_many_votes: 1 };
        let for_a_permanent = Prompt::pick_n(&game, OpenQuestion { player: 0, question: &question.clone(), reask: &Reask::No, options: &[DecisionOption::Object(candidate)] }, (1, 1));
        assert!(for_a_permanent.question.starts_with("Vote for one of "), "{}", for_a_permanent.question);
        assert_eq!(for_a_permanent.options[0].refs, [BoardRef::Object(candidate)]);
        let for_a_word = Prompt::pick_n(&game, OpenQuestion { player: 0, question: &question, reask: &Reask::No, options: &[DecisionOption::Word("time")] }, (1, 1));
        assert_eq!((for_a_word.options[0].label.as_str(), for_a_word.options[0].refs.clone()), ("time", vec![]));
    }

    /// A separation (CR 700.3) is asked a pile at a time, and each object it
    /// offers lights on the board; a pile is chosen by its button, which
    /// names its objects or says it is empty, and lights nothing.
    #[test]
    fn a_separation_lights_its_objects_and_a_pile_is_a_button() {
        let mut game = setup_two_player_game();
        let source = put_on_battlefield(&mut game, vanilla_creature(2, 2, &[]), 0);
        let [first, second] = [(); 2].map(|()| put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), 1));
        let separating = Question::SeparateIntoPiles { source, is_secret_choice: false, choosing_for_player: 0, how_many_piles_to_make: 2, piles_already_made: Vec::new() };
        let objects = [DecisionOption::Object(first), DecisionOption::Object(second)];
        let separation = Prompt::pick_n(&game, OpenQuestion { player: 0, question: &separating, reask: &Reask::No, options: &objects }, (0, 2));
        assert!(separation.question.starts_with("Separate into 2 piles for "), "{}", separation.question);
        assert_eq!(separation.options[1].refs, [BoardRef::Object(second)]);

        let choosing = Question::ChoosePile { source, is_secret_choice: false, choosing_for_player: 1, how_many_piles_to_choose: 1, piles_already_chosen: Vec::new() };
        let piles = [DecisionOption::Pile(vec![first, second]), DecisionOption::Pile(Vec::new())];
        let choice = Prompt::pick_n(&game, OpenQuestion { player: 1, question: &choosing, reask: &Reask::No, options: &piles }, (1, 1));
        assert!(choice.question.starts_with("Choose one of the piles for "), "{}", choice.question);
        assert!(choice.options[0].label.starts_with("The pile of "), "{}", choice.options[0].label);
        assert_eq!(choice.options[1].label, "The empty pile");
        assert!(choice.options.iter().all(|option| option.refs.is_empty()), "a pile lights nothing");
    }
}
