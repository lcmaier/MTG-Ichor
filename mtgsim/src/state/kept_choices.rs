//! What a resolving object's choose steps have chosen (CR 608.2d), and the
//! two ways a later step of the same resolution reads it: "the chosen
//! player", the one answer of the last step of its kind, and "each player
//! chosen this way", every answer since the last step of its kind that was
//! not marked "another".
//!
//! The list is private to this module, so its methods are its only writers
//! and readers, and they are the five rules a test below holds against the
//! whole history of steps. A new write or read is a new method here, and
//! that test gains it in the same commit.

use crate::types::effects::{ChoiceAnswer, ChoiceKind, KeptChoice};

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

/// A record for each choose step that has run, in the order run (CR
/// 608.2c), back to the last step of its kind that was not marked
/// (`Primitive::ChooseValue`'s `excludes_previous_choices`). Made empty as an
/// object starts to resolve and dropped as it finishes (CR 608.2n), so it
/// holds at most a record for each choose step its card prints.
#[derive(Debug, Clone, PartialEq)]
pub struct KeptChoices(Vec<KeptChoice>);

impl KeptChoices {
    /// Nothing chosen yet: an object as it starts to resolve.
    pub const NONE: KeptChoices = KeptChoices(Vec::new());

    /// Every choose step that runs keeps one record: its answers, or `None`
    /// for a choice never made (CR 608.2b). A step not marked first removes
    /// the earlier records of its kind, so "the chosen" can no longer reach
    /// them; a marked one keeps its record after them.
    pub(crate) fn keep_as(&mut self, kind: ChoiceKind, answers: Option<Vec<ChoiceAnswer>>, excludes_previous_choices: bool) {
        if !excludes_previous_choices {
            self.0.retain(|choice| choice.kind != kind);
        }
        self.0.push(KeptChoice { kind, answers });
    }

    /// One more answer to the record a walk opened last, as each player of
    /// the walk answers (CR 101.4b: the next one knows it).
    pub(crate) fn add_answer(&mut self, kind: ChoiceKind, answer: ChoiceAnswer) -> Result<(), String> {
        match self.0.iter_mut().rev().find(|choice| choice.kind == kind) {
            Some(KeptChoice { answers: Some(answers), .. }) => {
                answers.push(answer);
                Ok(())
            }
            _ => Err(format!("an answer to a {kind:?} choice no walk opened")),
        }
    }

    /// "The chosen …": the answers of the last record kept as `kind`. `None`
    /// when there is none, or its choice was never made.
    pub(crate) fn last_kept_as(&self, kind: ChoiceKind) -> Option<&[ChoiceAnswer]> {
        self.0.iter().rev().find(|choice| choice.kind == kind)?.answers.as_deref()
    }

    /// "Chosen this way": every answer of every record kept as `kind`, in
    /// the order given. `None` when there is no record, or none whose choice
    /// was made.
    pub(crate) fn all_kept_as(&self, kind: ChoiceKind) -> Option<Vec<&ChoiceAnswer>> {
        let mut made = self.0.iter().filter(|choice| choice.kind == kind).filter_map(|choice| choice.answers.as_deref()).peekable();
        made.peek()?;
        Some(made.flatten().collect())
    }
}

#[cfg(test)]
mod tests {
    //! The kept list against what a card means, over every sequence of
    //! choose steps up to a length: `plans/references/kept-choices-soundness-probe.py`,
    //! ported. What a card means is worked out from the whole history of
    //! steps, where nothing is ever removed: "the chosen" is what the most
    //! recent step of its kind chose, and "chosen this way" is everything
    //! chosen by the steps of its kind since the last one not marked. After
    //! every step both reads are compared, and before every question the
    //! options a marked step leaves out.

    use std::collections::BTreeSet;

    use super::KeptChoices;
    use crate::types::effects::{ChoiceAnswer, ChoiceKind, ChosenValue};

    /// How many values a choice can pick from: few, so options run out.
    const UNIVERSE: u64 = 3;

    /// The list's writes and reads, so the sweep runs a wrong list beside
    /// the type, and shows it can fail.
    trait KeptList {
        fn empty() -> Self;
        fn keep_as(&mut self, kind: ChoiceKind, answers: Option<Vec<ChoiceAnswer>>, marked: bool);
        fn add_answer(&mut self, kind: ChoiceKind, answer: ChoiceAnswer);
        fn last_kept_as(&self, kind: ChoiceKind) -> Option<Vec<ChoiceAnswer>>;
        fn all_kept_as(&self, kind: ChoiceKind) -> Option<Vec<ChoiceAnswer>>;
    }

    impl KeptList for KeptChoices {
        fn empty() -> Self {
            KeptChoices::NONE
        }
        fn keep_as(&mut self, kind: ChoiceKind, answers: Option<Vec<ChoiceAnswer>>, marked: bool) {
            KeptChoices::keep_as(self, kind, answers, marked);
        }
        fn add_answer(&mut self, kind: ChoiceKind, answer: ChoiceAnswer) {
            assert!(KeptChoices::add_answer(self, kind, answer).is_ok(), "a walk's answer with no record open");
        }
        fn last_kept_as(&self, kind: ChoiceKind) -> Option<Vec<ChoiceAnswer>> {
            KeptChoices::last_kept_as(self, kind).map(<[ChoiceAnswer]>::to_vec)
        }
        fn all_kept_as(&self, kind: ChoiceKind) -> Option<Vec<ChoiceAnswer>> {
            KeptChoices::all_kept_as(self, kind).map(|answers| answers.into_iter().cloned().collect())
        }
    }

    /// The control, a list with two wrong rules: a step never made keeps no
    /// record unless it is marked, so "the chosen" after it reads the step
    /// before; and a record with no answers reads as a choice never made, so
    /// a walk that reached nobody, or a marked step never made with nothing
    /// before it, reads wrong. The sweep must find a case where it parts.
    struct AsFirstWritten(Vec<(ChoiceKind, Vec<ChoiceAnswer>)>);

    impl KeptList for AsFirstWritten {
        fn empty() -> Self {
            AsFirstWritten(Vec::new())
        }
        fn keep_as(&mut self, kind: ChoiceKind, answers: Option<Vec<ChoiceAnswer>>, marked: bool) {
            if !marked {
                self.0.retain(|(k, _)| *k != kind);
            }
            if answers.is_some() || marked {
                self.0.push((kind, answers.unwrap_or_default()));
            }
        }
        fn add_answer(&mut self, kind: ChoiceKind, answer: ChoiceAnswer) {
            if let Some((_, answers)) = self.0.iter_mut().rev().find(|(k, _)| *k == kind) {
                answers.push(answer);
            }
        }
        fn last_kept_as(&self, kind: ChoiceKind) -> Option<Vec<ChoiceAnswer>> {
            self.0.iter().rev().find(|(k, _)| *k == kind).map(|(_, answers)| answers.clone()).filter(|answers| !answers.is_empty())
        }
        fn all_kept_as(&self, kind: ChoiceKind) -> Option<Vec<ChoiceAnswer>> {
            let mine: Vec<&ChoiceAnswer> = self.0.iter().filter(|(k, _)| *k == kind).flat_map(|(_, answers)| answers).collect();
            self.0.iter().any(|(k, _)| *k == kind).then(|| mine.into_iter().cloned().collect())
        }
    }

    /// What a card means: every step that ran, none ever removed.
    #[derive(Default)]
    struct History(Vec<(ChoiceKind, bool, Option<Vec<ChoiceAnswer>>)>);

    impl History {
        fn the_chosen(&self, kind: ChoiceKind) -> Option<Vec<ChoiceAnswer>> {
            self.0.iter().rev().find(|(k, _, _)| *k == kind)?.2.clone()
        }

        fn chosen_this_way(&self, kind: ChoiceKind) -> Option<Vec<ChoiceAnswer>> {
            let mine: Vec<_> = self.0.iter().filter(|(k, _, _)| *k == kind).collect();
            let start = mine.iter().rposition(|(_, marked, _)| !marked).unwrap_or(0);
            let made: Vec<&Vec<ChoiceAnswer>> = mine[start..].iter().filter_map(|(_, _, answers)| answers.as_ref()).collect();
            (!made.is_empty()).then(|| made.into_iter().flatten().cloned().collect())
        }
    }

    #[derive(Clone, Copy, Debug)]
    enum Form {
        /// No chooser, or a read of a choice never made.
        Never,
        /// A player, a color: none left to choose is never made.
        Value,
        /// Objects, up to this many: none to choose among chose nothing.
        Objects(usize),
        /// A walk over this many players, opened with no answers.
        Walk(usize),
    }

    const FORMS: [Form; 8] =
        [Form::Never, Form::Value, Form::Objects(0), Form::Objects(1), Form::Objects(2), Form::Walk(0), Form::Walk(1), Form::Walk(2)];

    /// An answer that chose `values`, a set of the universe's values held as
    /// a bit mask in a number: the list never looks at what a value is, so
    /// one kind of value serves every kind, and a mask keeps the sweep's
    /// debug run quick.
    fn answer(values: impl IntoIterator<Item = u64>) -> ChoiceAnswer {
        ChoiceAnswer { for_player: None, value: ChosenValue::Number(values.into_iter().fold(0, |mask, value| mask | 1 << value)) }
    }

    /// Every value any of the answers chose.
    fn values_of(read: Option<Vec<ChoiceAnswer>>) -> BTreeSet<u64> {
        let mask = read.into_iter().flatten().fold(0, |mask, answer| match answer.value {
            ChosenValue::Number(chose) => mask | chose,
            _ => mask,
        });
        (1..=UNIVERSE).filter(|value| mask & 1 << value != 0).collect()
    }

    /// Runs one sequence of steps over `kinds` on the list and on the
    /// history, and says where they first part.
    fn run<L: KeptList>(kinds: &[ChoiceKind], sequence: &[(ChoiceKind, bool, Form)]) -> Result<(), String> {
        let (mut kept, mut meant) = (L::empty(), History::default());
        for (step, &(kind, marked, form)) in sequence.iter().enumerate() {
            let offered = |kept: &L, meant: &History| -> Result<Vec<u64>, String> {
                let (left_out, meant_left_out) = match marked {
                    true => (values_of(kept.all_kept_as(kind)), values_of(meant.chosen_this_way(kind))),
                    false => (BTreeSet::new(), BTreeSet::new()),
                };
                if left_out != meant_left_out {
                    return Err(format!("step {step}: the list leaves out {left_out:?} and the meaning {meant_left_out:?}"));
                }
                Ok((1..=UNIVERSE).filter(|value| !left_out.contains(value)).collect())
            };
            match form {
                Form::Never => {
                    kept.keep_as(kind, None, marked);
                    meant.0.push((kind, marked, None));
                }
                Form::Value => {
                    let options = offered(&kept, &meant)?;
                    let answers = options.first().map(|first| vec![answer([*first])]);
                    kept.keep_as(kind, answers.clone(), marked);
                    meant.0.push((kind, marked, answers));
                }
                Form::Objects(most) => {
                    let options = offered(&kept, &meant)?;
                    let answers = vec![answer(options.into_iter().take(most))];
                    kept.keep_as(kind, Some(answers.clone()), marked);
                    meant.0.push((kind, marked, Some(answers)));
                }
                Form::Walk(players) => {
                    kept.keep_as(kind, Some(Vec::new()), marked);
                    meant.0.push((kind, marked, Some(Vec::new())));
                    for _ in 0..players {
                        if let Some(first) = offered(&kept, &meant)?.first() {
                            kept.add_answer(kind, answer([*first]));
                            if let Some((_, _, Some(answers))) = meant.0.last_mut() {
                                answers.push(answer([*first]));
                            }
                        }
                    }
                }
            }
            for &kind in kinds {
                if kept.last_kept_as(kind) != meant.the_chosen(kind) {
                    return Err(format!("step {step}: \"the chosen\" {kind:?} differs"));
                }
                if kept.all_kept_as(kind) != meant.chosen_this_way(kind) {
                    return Err(format!("step {step}: \"chosen this way\" {kind:?} differs"));
                }
            }
        }
        Ok(())
    }

    /// How many choose steps a sweep over `kinds` tries at each place: each
    /// kind, marked or not, in each form.
    fn steps_per_place(kinds: &[ChoiceKind]) -> usize {
        kinds.len() * 2 * FORMS.len()
    }

    /// Every sequence of `longest` steps or fewer over `kinds`, each step
    /// marked or not and of every form: how many ran, and the first that
    /// failed.
    fn sweep<L: KeptList>(kinds: &[ChoiceKind], longest: usize) -> (usize, Option<String>) {
        let alphabet: Vec<(ChoiceKind, bool, Form)> =
            kinds.iter().flat_map(|&kind| [false, true].into_iter().flat_map(move |marked| FORMS.map(|form| (kind, marked, form)))).collect();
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

    /// The five rules give both reads and the options a marked step leaves
    /// out, as the whole history does: two kinds to three steps, so that a
    /// step of one kind is seen to leave the other's records alone, and one
    /// kind to four. The Python probe runs the same check deeper.
    #[test]
    fn the_kept_list_reads_as_the_whole_history_does() {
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

    /// The control: the rules as first written part from the history, at
    /// once and on one of the cases they had wrong.
    #[test]
    fn the_rules_as_first_written_fail_the_same_sweep() {
        let (_, failed) = sweep::<AsFirstWritten>(&[ChoiceKind::Objects], 2);
        assert!(failed.is_some(), "the sweep cannot tell the first rules from the amended ones");
    }
}
