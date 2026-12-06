//! New Capenna Commander (`ncc`), released 2022-04-29.

use std::sync::Arc;

use crate::cards::authoring::{
    Chooser, creature, each_opponent, in_a_pile_chosen_this_way, spell_ability,
    they_control, you_answering_for_each_opponent,
};
use crate::objects::card_data::{CardData, CardDataBuilder};
use crate::types::card_types::CardType;
use crate::types::colors::Color;
use crate::types::effects::Effect;
use crate::types::mana::{ManaCost, ManaType};

/// Make an Example — {3}{B}
/// Sorcery
///
/// > Each opponent separates the creatures they control into two piles. For
/// > each opponent, you choose one of their piles. Each opponent sacrifices
/// > the creatures in their chosen pile. (Piles can be empty.)
///
/// (Oracle text verified on Scryfall, 2026-12-03.)
///
/// Each opponent separates their own creatures (CR 700.3), from the active
/// player in turn order (CR 101.4), and its controller answers once for each
/// opponent, choosing among that opponent's piles. Each sacrifices their
/// creatures in the piles chosen, the piles being of their creatures alone.
///
/// # The rulings, and where each is tested
///
/// - #1, "their chosen pile" is the one you chose →
///   `phase_separate_into_piles_integration_test::make_an_example_has_you_choose_each_opponents_pile`.
pub fn make_an_example() -> Arc<CardData> {
    let text = "Each opponent separates the creatures they control into two piles. For each opponent, you choose one of their \
                piles. Each opponent sacrifices the creatures in their chosen pile.";
    CardDataBuilder::new("Make an Example")
        .mana_cost(ManaCost::build(&[ManaType::Black], 3))
        .color(Color::Black)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            Effect::Sequence(vec![
                each_opponent().separates_into_piles(creature().and(they_control()), 2),
                you_answering_for_each_opponent().chooses_one_of_the_piles(),
                each_opponent().sacrifices_all(creature().and(in_a_pile_chosen_this_way())),
            ]),
        ))
        .build()
}
