//! Checks the kept list against what a card's words mean, over every
//! sequence of choose steps up to a length. The meaning is worked out from
//! the whole history of steps, from which nothing is ever removed: the
//! latest choice of a kind is what the most recent step of that kind chose,
//! and all choices are everything the steps of that kind chose since the
//! last one that did not exclude previous choices. After every step the
//! list's answers in both scopes are compared with the meaning, and before
//! every question so are the values a step that excludes previous choices
//! is not offered. Ported from `plans/references/kept-choices-soundness-probe.py`.

use std::collections::BTreeSet;

use super::{AnswerScope, KeptChoices};
use crate::types::effects::{ChoiceAnswer, ChoiceKind, ChosenValue};

/// How many values a choice can pick from: few, so options run out.
const UNIVERSE: u64 = 3;

const SCOPES: [AnswerScope; 2] = [AnswerScope::LatestChoice, AnswerScope::AllChoices];

/// The list's writes and reads, so the sweep runs a wrong list beside the
/// type, and shows it can fail.
trait KeptList {
    fn empty() -> Self;
    fn add_choice(&mut self, kind: ChoiceKind, answers: Option<Vec<ChoiceAnswer>>, excludes_previous_choices: bool);
    fn add_answer_to_latest_choice(&mut self, kind: ChoiceKind, answer: ChoiceAnswer);
    fn answers(&self, kind: ChoiceKind, scope: AnswerScope) -> Option<Vec<ChoiceAnswer>>;
}

impl KeptList for KeptChoices {
    fn empty() -> Self {
        KeptChoices::NONE
    }
    fn add_choice(&mut self, kind: ChoiceKind, answers: Option<Vec<ChoiceAnswer>>, excludes_previous_choices: bool) {
        match excludes_previous_choices {
            true => self.add_choice_beside_earlier_choices(kind, answers),
            false => self.add_choice_replacing_earlier_choices(kind, answers),
        }
    }
    fn add_answer_to_latest_choice(&mut self, kind: ChoiceKind, answer: ChoiceAnswer) {
        assert!(KeptChoices::add_answer_to_latest_choice(self, kind, answer).is_ok(), "an answer to a choice never made");
    }
    fn answers(&self, kind: ChoiceKind, scope: AnswerScope) -> Option<Vec<ChoiceAnswer>> {
        KeptChoices::answers(self, kind, scope).map(|answers| answers.into_iter().cloned().collect())
    }
}

/// The control, a list with two wrong rules: a step never made keeps no
/// record unless it excludes previous choices, so "the chosen" after it
/// reads the step before; and a record with no answers reads as a choice
/// never made, so a step that asked each player and reached nobody, or one
/// that excludes previous choices, was never made and has nothing before
/// it, reads wrong. The sweep must find a case where it parts.
struct AsFirstWritten(Vec<(ChoiceKind, Vec<ChoiceAnswer>)>);

impl KeptList for AsFirstWritten {
    fn empty() -> Self {
        AsFirstWritten(Vec::new())
    }
    fn add_choice(&mut self, kind: ChoiceKind, answers: Option<Vec<ChoiceAnswer>>, excludes_previous_choices: bool) {
        if !excludes_previous_choices {
            self.0.retain(|(k, _)| *k != kind);
        }
        if answers.is_some() || excludes_previous_choices {
            self.0.push((kind, answers.unwrap_or_default()));
        }
    }
    fn add_answer_to_latest_choice(&mut self, kind: ChoiceKind, answer: ChoiceAnswer) {
        if let Some((_, answers)) = self.0.iter_mut().rev().find(|(k, _)| *k == kind) {
            answers.push(answer);
        }
    }
    fn answers(&self, kind: ChoiceKind, scope: AnswerScope) -> Option<Vec<ChoiceAnswer>> {
        match scope {
            AnswerScope::LatestChoice => {
                self.0.iter().rev().find(|(k, _)| *k == kind).map(|(_, answers)| answers.clone()).filter(|answers| !answers.is_empty())
            }
            AnswerScope::AllChoices => {
                let mine: Vec<&ChoiceAnswer> = self.0.iter().filter(|(k, _)| *k == kind).flat_map(|(_, answers)| answers).collect();
                self.0.iter().any(|(k, _)| *k == kind).then(|| mine.into_iter().cloned().collect())
            }
        }
    }
}

/// What a card means: every step that ran, none ever removed, each with its
/// kind, whether it excludes previous choices, and its answers.
#[derive(Default)]
struct History(Vec<(ChoiceKind, bool, Option<Vec<ChoiceAnswer>>)>);

impl History {
    fn answers(&self, kind: ChoiceKind, scope: AnswerScope) -> Option<Vec<ChoiceAnswer>> {
        let mine: Vec<_> = self.0.iter().filter(|(k, _, _)| *k == kind).collect();
        match scope {
            AnswerScope::LatestChoice => mine.last()?.2.clone(),
            AnswerScope::AllChoices => {
                let start = mine.iter().rposition(|(_, excludes, _)| !excludes).unwrap_or(0);
                let made: Vec<&Vec<ChoiceAnswer>> = mine[start..].iter().filter_map(|(_, _, answers)| answers.as_ref()).collect();
                (!made.is_empty()).then(|| made.into_iter().flatten().cloned().collect())
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Form {
    /// No chooser, or a step that uses a choice never made.
    Never,
    /// A player, a color: none left to choose is never made.
    Value,
    /// Objects, up to this many: none to choose among chose nothing.
    Objects(usize),
    /// Each of this many players asked in turn, the choice opened with no
    /// answers.
    EachPlayer(usize),
}

const FORMS: [Form; 8] = [
    Form::Never,
    Form::Value,
    Form::Objects(0),
    Form::Objects(1),
    Form::Objects(2),
    Form::EachPlayer(0),
    Form::EachPlayer(1),
    Form::EachPlayer(2),
];

/// An answer that chose `values`, a set of the universe's values held as a
/// bit mask in a number: the list never looks at what a value is, so one
/// kind of value serves every kind, and a mask keeps the sweep's debug run
/// quick.
fn answer(values: impl IntoIterator<Item = u64>) -> ChoiceAnswer {
    ChoiceAnswer { choosing_for_player: None, value: ChosenValue::Number(values.into_iter().fold(0, |mask, value| mask | 1 << value)) }
}

/// Every value any of the answers chose.
fn values_of(answers: Option<Vec<ChoiceAnswer>>) -> BTreeSet<u64> {
    let mask = answers.into_iter().flatten().fold(0, |mask, answer| match answer.value {
        ChosenValue::Number(chose) => mask | chose,
        _ => mask,
    });
    (1..=UNIVERSE).filter(|value| mask & 1 << value != 0).collect()
}

/// Runs one sequence of steps over `kinds` on the list and on the history,
/// and says where they first part.
fn run<L: KeptList>(kinds: &[ChoiceKind], sequence: &[(ChoiceKind, bool, Form)]) -> Result<(), String> {
    let (mut kept, mut meant) = (L::empty(), History::default());
    for (step, &(kind, excludes, form)) in sequence.iter().enumerate() {
        let offered = |kept: &L, meant: &History| -> Result<Vec<u64>, String> {
            let (excluded, meant_excluded) = match excludes {
                true => (values_of(kept.answers(kind, AnswerScope::AllChoices)), values_of(meant.answers(kind, AnswerScope::AllChoices))),
                false => (BTreeSet::new(), BTreeSet::new()),
            };
            if excluded != meant_excluded {
                return Err(format!("step {step}: the list excludes {excluded:?} and the meaning {meant_excluded:?}"));
            }
            Ok((1..=UNIVERSE).filter(|value| !excluded.contains(value)).collect())
        };
        match form {
            Form::Never => {
                kept.add_choice(kind, None, excludes);
                meant.0.push((kind, excludes, None));
            }
            Form::Value => {
                let options = offered(&kept, &meant)?;
                let answers = options.first().map(|first| vec![answer([*first])]);
                kept.add_choice(kind, answers.clone(), excludes);
                meant.0.push((kind, excludes, answers));
            }
            Form::Objects(most) => {
                let options = offered(&kept, &meant)?;
                let answers = vec![answer(options.into_iter().take(most))];
                kept.add_choice(kind, Some(answers.clone()), excludes);
                meant.0.push((kind, excludes, Some(answers)));
            }
            Form::EachPlayer(players) => {
                kept.add_choice(kind, Some(Vec::new()), excludes);
                meant.0.push((kind, excludes, Some(Vec::new())));
                for _ in 0..players {
                    if let Some(first) = offered(&kept, &meant)?.first() {
                        kept.add_answer_to_latest_choice(kind, answer([*first]));
                        if let Some((_, _, Some(answers))) = meant.0.last_mut() {
                            answers.push(answer([*first]));
                        }
                    }
                }
            }
        }
        for &kind in kinds {
            for scope in SCOPES {
                if kept.answers(kind, scope) != meant.answers(kind, scope) {
                    return Err(format!("step {step}: the answers to {kind:?} in {scope:?} differ"));
                }
            }
        }
    }
    Ok(())
}

/// How many choose steps a sweep over `kinds` tries at each place: each
/// kind, excluding previous choices or not, in each form.
fn steps_per_place(kinds: &[ChoiceKind]) -> usize {
    kinds.len() * 2 * FORMS.len()
}

/// Every sequence of `longest` steps or fewer over `kinds`, each step
/// excluding previous choices or not and of every form: how many ran, and
/// the first that failed.
fn sweep<L: KeptList>(kinds: &[ChoiceKind], longest: usize) -> (usize, Option<String>) {
    let alphabet: Vec<(ChoiceKind, bool, Form)> =
        kinds.iter().flat_map(|&kind| [false, true].into_iter().flat_map(move |excludes| FORMS.map(|form| (kind, excludes, form)))).collect();
    let mut ran = 0;
    for length in 1..=longest {
        let mut digits = vec![0; length];
        loop {
            let sequence: Vec<_> = digits.iter().map(|&digit| alphabet[digit]).collect();
            ran += 1;
            if let Err(error) = run::<L>(kinds, &sequence) {
                return (ran, Some(format!("{sequence:?}: {error}")));
            }
            let Some(place) = digits.iter().rposition(|&digit| digit + 1 < alphabet.len()) else { break };
            digits[place] += 1;
            digits[place + 1..].iter_mut().for_each(|digit| *digit = 0);
        }
    }
    (ran, None)
}

/// The list gives the answers in both scopes, and the values a step that
/// excludes previous choices is not offered, as the whole history does:
/// two kinds to three steps, so that a step of one kind is seen to leave
/// the other's records alone, and one kind to four. The Python probe runs
/// the same check deeper.
#[test]
fn the_kept_list_answers_as_the_whole_history_does() {
    // Every sequence of one step, of two, and so on: n + n² + … to the longest.
    let every_sequence = |kinds: &[ChoiceKind], longest: u32| (1..=longest).map(|length| steps_per_place(kinds).pow(length)).sum::<usize>();
    let two_kinds = [ChoiceKind::Player, ChoiceKind::Objects];
    let (ran, failed) = sweep::<KeptChoices>(&two_kinds, 3);
    assert_eq!(failed, None);
    assert_eq!(ran, every_sequence(&two_kinds, 3));
    let (ran, failed) = sweep::<KeptChoices>(&[ChoiceKind::Objects], 4);
    assert_eq!(failed, None);
    assert_eq!(ran, every_sequence(&[ChoiceKind::Objects], 4));
}

/// The control: the rules as first written part from the history, at once
/// and on one of the cases they had wrong.
#[test]
fn the_rules_as_first_written_fail_the_same_sweep() {
    let (_, failed) = sweep::<AsFirstWritten>(&[ChoiceKind::Objects], 2);
    assert!(failed.is_some(), "the sweep cannot tell the first rules from the amended ones");
}
