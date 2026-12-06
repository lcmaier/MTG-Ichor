//! Doctor Who (`who`), released 2023-10-13.

use std::sync::Arc;

use crate::cards::authoring::{
    at_random_once, choose_player, deal_damage, draw_cards, each_player_starting_with_the_active_player, reveal_choices, spell_ability, the_chosen_player,
    the_number_of_answers, the_word, vote_for_a_word, you,
};
use crate::objects::card_data::{CardData, CardDataBuilder};
use crate::types::card_types::CardType;
use crate::types::colors::Color;
use crate::types::effects::{AmountExpr, ChoiceKind, Effect, PlayerSet};
use crate::types::mana::{ManaCost, ManaType};

/// Truth or Consequences — {2}{U}{R}
/// Sorcery
///
/// > Secret council — Each player secretly votes for truth or consequences,
/// > then those votes are revealed. You draw cards equal to the number of
/// > truth votes. Then choose an opponent at random. Truth or Consequences
/// > deals 3 damage to that player for each consequences vote.
///
/// (Oracle text verified on Scryfall, 2026-12-03.)
///
/// A secret vote, from the active player since the card names no one to
/// start with (CR 101.4, 608.2e); the reveal; and each word's votes
/// counted, one as cards drawn and one as damage to an opponent drawn at
/// random.
///
/// It has no rulings; its test is
/// `phase_votes_in_turn_order_integration_test::truth_or_consequences_counts_each_secret_vote`.
pub fn truth_or_consequences() -> Arc<CardData> {
    let text = "Secret council — Each player secretly votes for truth or consequences, then those votes are revealed. You draw cards \
                equal to the number of truth votes. Then choose an opponent at random. Truth or Consequences deals 3 damage to that \
                player for each consequences vote.";
    let three_for_each_consequences_vote = AmountExpr::Multiply(Box::new(the_number_of_answers(the_word("consequences"))), 3);
    CardDataBuilder::new("Truth or Consequences")
        .mana_cost(ManaCost::build(&[ManaType::Blue, ManaType::Red], 2))
        .color(Color::Blue)
        .color(Color::Red)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            Effect::Sequence(vec![
                vote_for_a_word(each_player_starting_with_the_active_player(), &["truth", "consequences"]).secretly(),
                reveal_choices(ChoiceKind::Word),
                draw_cards(you(), the_number_of_answers(the_word("truth"))),
                choose_player(at_random_once(), PlayerSet::Opponents),
                deal_damage(the_chosen_player(), three_for_each_consequences_vote),
            ]),
        ))
        .build()
}
