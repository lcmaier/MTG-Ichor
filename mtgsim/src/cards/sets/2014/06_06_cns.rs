//! Conspiracy (`cns`), released 2014-06-06.

use std::sync::Arc;

use crate::cards::authoring::{
    draw_cards, each, each_player_starting_with, exile, gets_more_votes, land, non, objects_with_the_most_votes, spell_ability,
    take_an_extra_turn_after_this_one, vote_for_a_word, vote_for_an_object, you, you_control,
};
use crate::objects::card_data::{CardData, CardDataBuilder};
use crate::types::card_types::CardType;
use crate::types::colors::Color;
use crate::types::effects::{Condition, Effect};
use crate::types::mana::{ManaCost, ManaType};

/// Council's Judgment — {1}{W}{W}
/// Sorcery
///
/// > Will of the council — Starting with you, each player votes for a
/// > nonland permanent you don't control. Exile each permanent with the most
/// > votes or tied for most votes.
///
/// (Oracle text verified on Scryfall, 2026-12-03.)
///
/// A vote for an object (CR 701.38b), from its controller in turn order
/// (701.38a), with "you" its controller's for every voter; and the objects
/// with the most votes, every one tied for most among them. Pooled.
///
/// # The rulings, and where each is tested
///
/// - #1, each voter sees the votes before theirs, and #2, no one abstains →
///   `phase_votes_in_turn_order_integration_test::councils_judgment_exiles_the_permanent_with_the_most_votes`.
/// - #3, no one votes until it resolves; #4, the candidates are not
///   targeted; and #5, nothing happens between the last vote and the exile →
///   `phase_votes_in_turn_order_integration_test::councils_judgment_votes_only_as_it_resolves`.
///   #4's example, a vote for a permanent with protection from white, waits
///   on protection, which is backlog §2.6's; the test proves only that
///   casting it announces no target.
/// - #6, no votes, nothing exiled →
///   `phase_votes_in_turn_order_integration_test::councils_judgment_with_nothing_to_vote_for_exiles_nothing`.
pub fn councils_judgment() -> Arc<CardData> {
    let text = "Will of the council — Starting with you, each player votes for a nonland permanent you don't control. Exile each \
                permanent with the most votes or tied for most votes.";
    CardDataBuilder::new("Council's Judgment")
        .mana_cost(ManaCost::build(&[ManaType::White, ManaType::White], 1))
        .color(Color::White)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            Effect::Sequence(vec![
                vote_for_an_object(each_player_starting_with(you()), non(land()).and(non(you_control()))),
                exile(each(objects_with_the_most_votes())),
            ]),
        ))
        .build()
}

/// Plea for Power — {3}{U}
/// Sorcery
///
/// > Will of the council — Starting with you, each player votes for time or
/// > knowledge. If time gets more votes, take an extra turn after this one.
/// > If knowledge gets more votes or the vote is tied, draw three cards.
///
/// (Oracle text verified on Scryfall, 2026-12-03.)
///
/// A vote for one of two words (CR 701.38b), read once every player has
/// voted (701.38a). With two words, "knowledge gets more votes or the vote
/// is tied" is "time does not get more votes".
///
/// # The rulings, and where each is tested
///
/// - #1, each voter sees the votes before theirs; #2, no one abstains; #3,
///   no one votes until it resolves; and #4, nothing happens between the
///   last vote and its result →
///   `phase_votes_in_turn_order_integration_test::plea_for_power_counts_the_vote_after_its_last_voter`.
/// - #5, a tie is two words with the most votes →
///   `phase_votes_in_turn_order_integration_test::plea_for_power_draws_three_on_a_tie_or_more_knowledge`.
pub fn plea_for_power() -> Arc<CardData> {
    let text = "Will of the council — Starting with you, each player votes for time or knowledge. If time gets more votes, take an \
                extra turn after this one. If knowledge gets more votes or the vote is tied, draw three cards.";
    CardDataBuilder::new("Plea for Power")
        .mana_cost(ManaCost::build(&[ManaType::Blue], 3))
        .color(Color::Blue)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            Effect::Sequence(vec![
                vote_for_a_word(each_player_starting_with(you()), &["time", "knowledge"]),
                Effect::Conditional(gets_more_votes("time"), Box::new(take_an_extra_turn_after_this_one(you()))),
                Effect::Conditional(Condition::Not(Box::new(gets_more_votes("time"))), Box::new(draw_cards(you(), 3))),
            ]),
        ))
        .build()
}
