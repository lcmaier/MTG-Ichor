//! Commander 2017 (`c17`), released 2017-08-25.

use std::sync::Arc;

use crate::cards::authoring::{
    choose_creature_type, choose_each_targeting_a_different_player, choose_objects, chosen_by, creature, destroy, dies, discard, draw_cards,
    each, land, lose_life, creature_type, non, one_of_the_chosen_objects, one_the_others_chose, sacrifice, spell_ability, static_replacement,
    target_opponent, the_chosen_creature_type, then_each_other_player_chooses_objects, they_control, triggered_ability, whenever, you,
    you_and_that_player, you_control,
};
use crate::objects::card_data::{CardData, CardDataBuilder};
use crate::types::card_types::{CardType, CreatureType, Subtype};
use crate::types::colors::Color;
use crate::types::effects::{Choice, ChoiceScope, ChoiceSide, DiscardChooser, Effect, ModalCount, Pick, PlayerSet, TargetCount};
use crate::types::triggers::TriggerSubject;
use crate::types::mana::{ManaCost, ManaType};
use crate::types::replacement::{EventPattern, ReplacementDef, Rewrite};

/// Alms Collector — {3}{W}
/// Creature — Cat Cleric 3/4
///
/// > Flash
/// > If an opponent would draw two or more cards, instead you and that player
/// > each draw a card.
///
/// **The only printed customer for [`EventPattern::DrawCards`]**, and the card
/// that makes the instruction event necessary rather than tidy: its own ruling
/// says to count how many times the word "draw" is used, so "draw two cards" is
/// one event this watches and two cantrips are two events it does not.
///
/// **The instruction is prevented, and one rider is "you and that player each
/// draw a card"**: one instruction to two players, which CR 121.2c performs
/// the active player's draw first (`PlayerGroup::you_and_that_player`). The
/// rider carries this effect's applied set (CR 614.5), so the draws it makes
/// are modified events this cannot apply to again. That is its second ruling:
/// Thought Reflection doubles the affected player's draw, and this does not
/// come back for it.
///
/// **Flash is not modeled** (`codebase-state.md`'s timing item), and it costs
/// this card's tests nothing: every board here puts it on the battlefield
/// before the draw, which is the only state its replacement reads.
/// # The rulings, and where each is tested
///
/// - *"[Its] replacement effect applies to an instruction to draw more than one
///   card before any replacement effects apply to individual cards drawn."* →
///   `ATOM-616.1g-001`, with Thought Reflection on the other side of the board.
///   → `alms_collector_applies_to_the_instruction_before_thought_reflection_sees_a_draw`
/// - *"Once a replacement effect has been applied to an event, it can't be
///   applied again to the resulting events ... Thought Reflection can double
///   that player's resulting card draw without [this] applying again."* →
///   **the ruling that decides the encoding**, and a test: the rider's draws
///   carry the applied set, so the board is three cards and not a loop.
///   → `alms_collector_does_not_apply_again_to_the_draws_it_produced`
/// - *"To determine whether a player is instructed to draw multiple once or
///   instructed multiple times to draw one card, count how many times the word
///   'draw' is used."* → test. Ancestral Recall (pooled) is one "draw" of three
///   and meets it; two `Primitive::DrawCards(1)` in one resolution are two
///   instructions and do not.
///   → `one_instruction_of_two_is_a_different_event_from_two_instructions_of_one`
/// - *"If an effect puts cards into a player's hand without using the word
///   'draw' at all, [it] doesn't apply."* → the same structural fact as
///   Teferi's first ruling, asserted once there.
/// - *"If two players each control [one] and an effect instructs them to each
///   draw two or more cards, the replacement effect of each ... is applied and
///   both players end up drawing two cards."* → test. Two separate
///   instructions, each meeting the other player's Collector and neither meeting
///   its own controller's. → `two_alms_collectors_facing_each_other_both_draw_two`
/// - *"If two players each control [one] and a third player would draw two or
///   more cards, the third player chooses which ... will apply."* → the
///   four-player test, and the only three-player CR 616.1 prompt reachable from
///   two printed cards. → `a_third_player_chooses_which_alms_collector_applies`
pub fn alms_collector() -> Arc<CardData> {
    CardDataBuilder::new("Alms Collector")
        .mana_cost(ManaCost::build(&[ManaType::White], 3))
        .color(Color::White)
        .card_type(CardType::Creature)
        .subtype(Subtype::Creature(CreatureType::Cat))
        .subtype(Subtype::Creature(CreatureType::Cleric))
        .power_toughness(3, 4)
        .rules_text(
            "Flash\nIf an opponent would draw two or more cards, instead you and that player each draw a card.",
        )
        .ability(static_replacement("If an opponent would draw two or more cards, instead you and that player each draw a card.",
            ReplacementDef::new(
                EventPattern::DrawCards { at_least: Some(2) },
                PlayerSet::Opponents,
                Rewrite::Prevent,
            )
            .with_then(draw_cards(you_and_that_player(), 1)),
        ))
        .build()
}

/// Kindred Dominance — {5}{B}{B}
/// Sorcery
///
/// > Choose a creature type. Destroy all creatures that aren't of the chosen
/// > type.
///
/// (Oracle text verified on Scryfall, 2026-11-15.)
///
/// A creature type chosen as the spell resolves (CR 205.3m, 608.2d), and
/// every creature not of it destroyed.
///
/// # The rulings, and where each is tested
///
/// All three → `phase_value_chosen_as_an_effect_resolves_integration_test::kindred_dominance_spares_the_creature_type_chosen_as_it_resolves`:
/// - *"Once Kindred Dominance begins to resolve, no players may take other
///   actions until it's done. ..."* (#1): the type is the one question asked.
/// - *"You must choose an existing creature type, such as Vampire or Cat.
///   Card types such as "artifact" can't be chosen."* (#2): the offer is CR
///   205.3m's list.
/// - *"You can't choose multiple creature types, such as "Cat Warrior." A Cat
///   Warrior is both a Cat and a Warrior. ..."* (#3): one type is chosen, and
///   an Elf Warrior survives the choice of Elf.
pub fn kindred_dominance() -> Arc<CardData> {
    let text = "Choose a creature type. Destroy all creatures that aren't of the chosen type.";
    CardDataBuilder::new("Kindred Dominance")
        .mana_cost(ManaCost::build(&[ManaType::Black, ManaType::Black], 5))
        .color(Color::Black)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            Effect::Sequence(vec![choose_creature_type(you()), destroy(each(creature().other_than(creature_type(the_chosen_creature_type()))))]),
        ))
        .build()
}

/// Vindictive Lich — {3}{B}
/// Creature — Zombie Wizard 4/1
/// When this creature dies, choose one or more. Each mode must target a
/// different player.
/// • Target opponent sacrifices a creature of their choice.
/// • Target opponent discards two cards.
/// • Target opponent loses 5 life.
///
/// (Oracle text verified on Scryfall, 2026-11-07.)
///
/// "Each mode must target a different player", the rule of the modal node,
/// on a dies trigger: at two seats one opponent takes one mode, and at more
/// each mode its own opponent. In Shadrix Silverquill's place, whose third
/// mode, "each creature they control" of its target player, waits for
/// `multiplayer-rules`.
///
/// # The rulings, and where each is tested
///
/// - #1, no more modes than opponents, and at least one:
///   `vindictive_lich_at_two_seats_takes_one_mode`.
/// - #2, a mode for each opponent is not required:
///   `vindictive_lich_at_three_seats_offers_one_mode_or_two`.
pub fn vindictive_lich() -> Arc<CardData> {
    let text = "When this creature dies, choose one or more. Each mode must target a different player.\n• Target opponent sacrifices a creature of their choice.\n• Target opponent discards two cards.\n• Target opponent loses 5 life.";
    let sacrifices = sacrifice(chosen_by(Choice {
        chooser: target_opponent(),
        among: ChoiceScope::ChoosersPermanents,
        picks: vec![Pick::exactly(1, creature())],
        acts_on: ChoiceSide::Chosen,
    }));
    CardDataBuilder::new("Vindictive Lich")
        .mana_cost(ManaCost::build(&[ManaType::Black], 3))
        .color(Color::Black)
        .card_type(CardType::Creature)
        .subtype(Subtype::Creature(CreatureType::Zombie))
        .subtype(Subtype::Creature(CreatureType::Wizard))
        .power_toughness(4, 1)
        .rules_text(text)
        .ability(triggered_ability(
            text,
            whenever(
                dies(TriggerSubject::ThisObject),
                choose_each_targeting_a_different_player(ModalCount::OneOrMore, [
                    sacrifices,
                    discard(target_opponent(), 2, DiscardChooser::Affected),
                    lose_life(target_opponent(), 5),
                ]),
            ),
        ))
        .build()
}

/// Fortunate Few — {3}{W}{W}
/// Sorcery
///
/// > Choose a nonland permanent you don't control, then each other player
/// > chooses a nonland permanent they don't control that hasn't been chosen
/// > this way. Destroy all other nonland permanents.
///
/// (Oracle text verified on Scryfall, 2026-11-18.)
///
/// Two instructions, yours and then each other player's in turn order, the
/// second kept under its own name so that each later player's question
/// leaves out your pick and every pick made before theirs (CR 101.4b).
///
/// # The rulings, and where each is tested
///
/// All four →
/// `phase_several_choosers_at_one_step_integration_test::fortunate_few_asks_you_then_each_other_player_among_what_is_not_chosen`:
/// - #1, you and then each other player in turn order, each knowing the
///   picks before theirs: three questions, each offering what is left.
/// - #2, no player acts while it resolves: the three picks are every
///   question asked.
/// - #3, a permanent with indestructible can be chosen: it is offered, and
///   is the first pick.
/// - #4, lands are neither chosen nor destroyed, "even if they have other
///   types": the artifact land is offered to nobody and stays.
pub fn fortunate_few() -> Arc<CardData> {
    let text = "Choose a nonland permanent you don't control, then each other player chooses a nonland permanent they don't control \
                that hasn't been chosen this way. Destroy all other nonland permanents.";
    let unchosen_nonland = || non(land()).other_than(one_of_the_chosen_objects()).other_than(one_the_others_chose());
    CardDataBuilder::new("Fortunate Few")
        .mana_cost(ManaCost::build(&[ManaType::White, ManaType::White], 3))
        .color(Color::White)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            Effect::Sequence(vec![
                choose_objects(you(), non(land()).other_than(you_control()), TargetCount::Exactly(1)),
                then_each_other_player_chooses_objects(unchosen_nonland().other_than(they_control()), TargetCount::Exactly(1)),
                destroy(each(unchosen_nonland())),
            ]),
        ))
        .build()
}
