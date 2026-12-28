//! Conspiracy: Take the Crown (`cn2`), released 2016-08-26.

use std::sync::Arc;

use crate::cards::authoring::{
    each_player_starting_with, enters, put_counters, the_number_of_answers, the_word, this_object, triggered_ability,
    whenever, you,
};
use crate::objects::card_data::{CardData, CardDataBuilder};
use crate::types::card_types::{CardType, CreatureType, Subtype};
use crate::types::colors::Color;
use crate::types::effects::{CounterKind, Effect, TokenDefinition};
use crate::types::mana::{ManaCost, ManaType};
use crate::types::triggers::TriggerSubject;

/// Lieutenants of the Guard — {4}{W}
/// Creature — Human Soldier 2/2
///
/// > Council's dilemma — When this creature enters, starting with you, each
/// > player votes for strength or numbers. Put a +1/+1 counter on this
/// > creature for each strength vote and create a 1/1 white Soldier
/// > creature token for each numbers vote.
///
/// (Oracle text verified on Scryfall, 2026-12-03.)
///
/// A vote for one of two words (CR 701.38b), each word's votes counted
/// apart, when it enters.
///
/// # The rulings, and where each is tested
///
/// - #1, every vote counts, not a majority; #2, the vote, then the counters,
///   then the tokens; #3, each voter sees the votes before theirs; #4, no one
///   abstains; #6, no one votes until it resolves; and #7, nothing happens
///   between the votes and the rest →
///   `phase_votes_in_turn_order_integration_test::lieutenants_of_the_guard_counts_each_vote_for_each_word`.
/// - #5, gone before it resolves, strength is still a vote to cast →
///   `phase_votes_in_turn_order_integration_test::lieutenants_of_the_guard_gone_is_still_voted_on`.
pub fn lieutenants_of_the_guard() -> Arc<CardData> {
    let text = "Council's dilemma — When this creature enters, starting with you, each player votes for strength or numbers. Put a \
                +1/+1 counter on this creature for each strength vote and create a 1/1 white Soldier creature token for each numbers \
                vote.";
    let soldier = TokenDefinition::creature(1, 1, &[Color::White], &[CreatureType::Soldier]);
    let when_this_enters = Effect::Sequence(vec![
        each_player_starting_with(you()).vote_for_a_word(&["strength", "numbers"]),
        put_counters(this_object(), CounterKind::PlusOnePlusOne, the_number_of_answers(the_word("strength"))),
        you().create_tokens(the_number_of_answers(the_word("numbers")), soldier),
    ]);
    CardDataBuilder::new("Lieutenants of the Guard")
        .mana_cost(ManaCost::build(&[ManaType::White], 4))
        .color(Color::White)
        .card_type(CardType::Creature)
        .subtype(Subtype::Creature(CreatureType::Human))
        .subtype(Subtype::Creature(CreatureType::Soldier))
        .power_toughness(2, 2)
        .rules_text(text)
        .ability(triggered_ability(text, whenever(enters(TriggerSubject::ThisObject), when_this_enters)))
        .build()
}
