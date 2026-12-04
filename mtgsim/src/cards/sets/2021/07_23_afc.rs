//! Forgotten Realms Commander (`afc`), released 2021-07-23.

use std::sync::Arc;

use crate::cards::authoring::{
    artifact, choose_objects, destroy, each, each_player_starting_with, enchantment, enters, non, objects_chosen_this_way, triggered_ability,
    whenever, you, you_control,
};
use crate::objects::card_data::{CardData, CardDataBuilder};
use crate::types::card_types::{CardType, CreatureType, Subtype};
use crate::types::colors::Color;
use crate::types::effects::{Effect, TargetCount};
use crate::types::mana::{ManaCost, ManaType};
use crate::types::triggers::TriggerSubject;

/// Druid of Purification — {3}{G}
/// Creature — Human Druid 2/3
///
/// > When this creature enters, starting with you, each player may choose an
/// > artifact or enchantment you don't control. Destroy each permanent
/// > chosen this way.
///
/// (Oracle text verified on Scryfall, 2026-12-03.)
///
/// A choice that goes around the table from a player the card names (CR
/// 101.4's order, from its controller and not the active player), up to one
/// object each, with "you" its controller's for every chooser; no vote.
///
/// # The rulings, and where each is tested
///
/// - #1, in turn order, each chooser seeing the choices before theirs and
///   offered one already chosen, then all destroyed at once →
///   `phase_votes_in_turn_order_integration_test::druid_of_purification_destroys_each_permanent_chosen_this_way`.
pub fn druid_of_purification() -> Arc<CardData> {
    let text = "When this creature enters, starting with you, each player may choose an artifact or enchantment you don't control. \
                Destroy each permanent chosen this way.";
    let when_this_enters = Effect::Sequence(vec![
        choose_objects(each_player_starting_with(you()), artifact().or(enchantment()).and(non(you_control())), TargetCount::UpTo(1)),
        destroy(each(objects_chosen_this_way())),
    ]);
    CardDataBuilder::new("Druid of Purification")
        .mana_cost(ManaCost::build(&[ManaType::Green], 3))
        .color(Color::Green)
        .card_type(CardType::Creature)
        .subtype(Subtype::Creature(CreatureType::Human))
        .subtype(Subtype::Creature(CreatureType::Druid))
        .power_toughness(2, 3)
        .rules_text(text)
        .ability(triggered_ability(text, whenever(enters(TriggerSubject::ThisObject), when_this_enters)))
        .build()
}
