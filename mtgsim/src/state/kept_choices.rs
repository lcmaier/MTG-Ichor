//! The choices a resolving spell or ability has made so far (CR 608.2d),
//! kept so that a later step of the same resolution can use them: "the
//! chosen player" takes the latest choice's answer, and "each player chosen
//! this way" takes every answer since the last choice that did not exclude
//! previous choices.
//!
//! The list is private to this module, so its methods are its only writers
//! and readers. `tests.rs` checks them against the whole history of choose
//! steps, and a new method here joins that check in the same commit.

use crate::types::effects::{ChoiceAnswer, ChoiceKind};

/// Which answers of the earlier choices of a kind a later step takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnswerScope {
    /// The latest choice of the kind: "the chosen player", "it", "that
    /// many".
    LatestChoice,
    /// Every choice of the kind since the last one that did not exclude
    /// previous choices: "each player chosen this way".
    AllChoices,
}

/// What one choose step did as its object resolved (CR 608.2d): an answer
/// for each player it asked, in the order they answered (CR 101.4). Asking
/// players in turn order, the step opens it empty before its first
/// question, so its later questions read the answers so far; one chooser
/// gives one answer.
#[derive(Debug, Clone, PartialEq)]
pub struct KeptChoice {
    pub kind: ChoiceKind,
    /// `None`: the step ran and its choice was never made (CR 608.2b). A
    /// step that asked nobody in turn order, and objects with none to choose
    /// among, are answers that chose nothing.
    pub answers: Option<Vec<ChoiceAnswer>>,
}

/// The choices a resolving object has made, a record for each choose step
/// in the order made (CR 608.2c): its kind and its answers, or `None` for a
/// choice never made (CR 608.2b). Made empty as an object starts to resolve
/// and dropped as it finishes (CR 608.2n), so it holds at most a record for
/// each choose step its card prints.
#[derive(Debug, Clone, PartialEq)]
pub struct KeptChoices(Vec<KeptChoice>);

impl KeptChoices {
    /// Nothing chosen yet: an object as it starts to resolve.
    pub const NONE: KeptChoices = KeptChoices(Vec::new());

    /// Records a choose step's answers in place of every earlier choice of
    /// its kind, so that "the chosen" and "chosen this way" after it take
    /// this one alone.
    pub(crate) fn add_choice_replacing_earlier_choices(&mut self, kind: ChoiceKind, answers: Option<Vec<ChoiceAnswer>>) {
        self.0.retain(|choice| choice.kind != kind);
        self.0.push(KeptChoice { kind, answers });
    }

    /// Records the answers of a choose step that excludes previous choices
    /// ("choose a second player") beside the earlier choices of its kind, so
    /// that "chosen this way" after it takes theirs and its own.
    pub(crate) fn add_choice_beside_earlier_choices(&mut self, kind: ChoiceKind, answers: Option<Vec<ChoiceAnswer>>) {
        self.0.push(KeptChoice { kind, answers });
    }

    /// Adds one player's answer to the latest choice of `kind`, as each
    /// player a step asks in turn answers (CR 101.4b: the next one knows
    /// it). An error when that choice was never made.
    pub(crate) fn add_answer_to_latest_choice(&mut self, kind: ChoiceKind, answer: ChoiceAnswer) -> Result<(), String> {
        match self.0.iter_mut().rev().find(|choice| choice.kind == kind) {
            Some(KeptChoice { answers: Some(answers), .. }) => {
                answers.push(answer);
                Ok(())
            }
            _ => Err(format!("an answer to a {kind:?} choice that was never made")),
        }
    }

    /// The answers to the choices of `kind` within `scope`, in the order
    /// given. `None` when there is no choice of `kind`, or none that was
    /// made.
    pub(crate) fn answers(&self, kind: ChoiceKind, scope: AnswerScope) -> Option<Vec<&ChoiceAnswer>> {
        match scope {
            AnswerScope::LatestChoice => Some(self.0.iter().rev().find(|choice| choice.kind == kind)?.answers.as_ref()?.iter().collect()),
            AnswerScope::AllChoices => {
                let mut made = self.0.iter().filter(|choice| choice.kind == kind).filter_map(|choice| choice.answers.as_deref()).peekable();
                made.peek()?;
                Some(made.flatten().collect())
            }
        }
    }
}

#[cfg(test)]
mod tests;
