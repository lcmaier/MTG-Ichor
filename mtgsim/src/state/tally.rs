//! A count of the answers a resolution's choose steps gave, for "the most
//! votes" and "gets more votes" (CR 701.38). It reads only the answers it
//! is handed, so it is the same count wherever they come from.

use crate::types::effects::{ChoiceAnswer, ChosenValue};

/// Each value some answers gave, and how many of them gave it, in the
/// order each was first given.
#[derive(Debug, PartialEq)]
pub struct Tally<'a>(Vec<(&'a ChosenValue, usize)>);

impl<'a> Tally<'a> {
    /// Counts `answers`, each toward the one value it gave. A player who
    /// chose no objects gave no value, so their answer counts toward
    /// nothing. An answer that chose several objects, or divided an amount
    /// among them, would count toward several, which no card that tallies
    /// prints: it is an error.
    pub fn of(answers: &[&'a ChoiceAnswer]) -> Result<Tally<'a>, String> {
        let more_than_one_value =
            |what: &str, value: &ChosenValue| format!("a tally counts each answer toward one value, and an answer {what}: {value:?}");
        let mut counts: Vec<(&ChosenValue, usize)> = Vec::new();
        for answer in answers {
            let value = &answer.value;
            match value {
                ChosenValue::Objects(objects) if objects.is_empty() => continue,
                ChosenValue::Objects(objects) if objects.len() > 1 => return Err(more_than_one_value("chose several objects", value)),
                ChosenValue::Divided(_) => return Err(more_than_one_value("divided an amount among objects", value)),
                _ => {}
            }
            match counts.iter_mut().find(|(counted, _)| *counted == value) {
                Some((_, count)) => *count += 1,
                None => counts.push((value, 1)),
            }
        }
        Ok(Tally(counts))
    }

    /// The values given most often: one, each value tied for most, or none
    /// when no answer gave a value.
    pub fn most_chosen(&self) -> Vec<&'a ChosenValue> {
        let most = self.0.iter().map(|(_, count)| *count).max();
        self.0.iter().filter(|(_, count)| Some(*count) == most).map(|(value, _)| *value).collect()
    }

    /// The value given more often than every other value: `None` when two
    /// or more tie for most, or when no answer gave a value.
    pub fn chosen_more_than_any_other(&self) -> Option<&'a ChosenValue> {
        match self.most_chosen().as_slice() {
            [alone] => Some(*alone),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Tally;
    use crate::types::effects::{ChoiceAnswer, ChosenValue};

    fn word(word: &'static str) -> ChoiceAnswer {
        ChoiceAnswer { choosing_for_player: None, value: ChosenValue::Word(word) }
    }

    #[test]
    fn the_most_chosen_value_is_the_one_given_most_often() {
        let answers = [word("time"), word("knowledge"), word("time")];
        let answers: Vec<&ChoiceAnswer> = answers.iter().collect();
        assert_eq!(Tally::of(&answers).unwrap().most_chosen(), vec![&ChosenValue::Word("time")]);
    }

    #[test]
    fn each_value_tied_for_most_is_most_chosen() {
        let answers = [word("time"), word("knowledge"), word("knowledge"), word("time")];
        let answers: Vec<&ChoiceAnswer> = answers.iter().collect();
        assert_eq!(Tally::of(&answers).unwrap().most_chosen(), vec![&ChosenValue::Word("time"), &ChosenValue::Word("knowledge")]);
    }

    #[test]
    fn a_tie_for_most_is_no_value_chosen_more_than_any_other() {
        let answers = [word("time"), word("knowledge")];
        let answers: Vec<&ChoiceAnswer> = answers.iter().collect();
        assert_eq!(Tally::of(&answers).unwrap().chosen_more_than_any_other(), None);
    }

    #[test]
    fn a_tie_below_the_most_leaves_the_most_chosen_more_than_any_other() {
        let answers = [word("time"), word("knowledge"), word("money"), word("time")];
        let answers: Vec<&ChoiceAnswer> = answers.iter().collect();
        assert_eq!(Tally::of(&answers).unwrap().chosen_more_than_any_other(), Some(&ChosenValue::Word("time")));
    }

    #[test]
    fn a_player_who_chose_no_objects_counts_toward_nothing() {
        let answers = [ChoiceAnswer { choosing_for_player: None, value: ChosenValue::Objects(Vec::new()) }];
        let answers: Vec<&ChoiceAnswer> = answers.iter().collect();
        assert_eq!(Tally::of(&answers).unwrap().most_chosen(), Vec::<&ChosenValue>::new());
    }
}
