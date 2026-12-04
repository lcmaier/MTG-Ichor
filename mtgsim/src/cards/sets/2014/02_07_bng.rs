//! Born of the Gods (`bng`), released 2014-02-07.

use std::sync::Arc;

use crate::cards::authoring::{
    all_their, at_random_for_each_player, choose_one_of_the_piles, each_player, each_player_starting_with, in_a_pile_chosen_this_way, sacrifice,
    separate_into_piles, spell_ability, they_control, you,
};
use crate::objects::card_data::{CardData, CardDataBuilder};
use crate::types::card_types::CardType;
use crate::types::colors::Color;
use crate::types::effects::Effect;
use crate::types::mana::{ManaCost, ManaType};

/// Whims of the Fates — {5}{R}
/// Sorcery
///
/// > Starting with you, each player separates all permanents they control
/// > into three piles. Then each player chooses one of their piles at random
/// > and sacrifices those permanents. (Piles can be empty.)
///
/// (Oracle text verified on Scryfall, 2026-12-03.)
///
/// Each player separates their own permanents (CR 700.3), from its
/// controller in turn order, then a pile is drawn for each player from the
/// game's rng, by its place among the three, and each sacrifices theirs.
///
/// # The rulings, and where each is tested
///
/// - #1, each pile as likely as each other, and #3, everything in one pile
///   leaves two chances in three of sacrificing nothing →
///   `phase_separate_into_piles_integration_test::whims_of_the_fates_draws_each_pile_by_its_place`.
/// - #2, an Aura or an Equipment in another pile than what it is attached
///   to →
///   `phase_separate_into_piles_integration_test::whims_of_the_fates_sacrifices_each_players_pile_drawn_at_random`.
pub fn whims_of_the_fates() -> Arc<CardData> {
    let text = "Starting with you, each player separates all permanents they control into three piles. Then each player chooses \
                one of their piles at random and sacrifices those permanents. (Piles can be empty.)";
    CardDataBuilder::new("Whims of the Fates")
        .mana_cost(ManaCost::build(&[ManaType::Red], 5))
        .color(Color::Red)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            Effect::Sequence(vec![
                separate_into_piles(each_player_starting_with(you()), they_control(), 3),
                choose_one_of_the_piles(at_random_for_each_player()),
                sacrifice(all_their(each_player(), in_a_pile_chosen_this_way())),
            ]),
        ))
        .build()
}
