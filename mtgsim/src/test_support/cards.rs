// ---------------------------------------------------------------------------
// Card factories
//
// Invented cards, built inline. A printed card is its set's, through
// `cards::printings`, with its whole text and rulings.
// ---------------------------------------------------------------------------

use std::sync::Arc;
use crate::objects::card_data::{AbilityDef, AbilityType, CardData, CardDataBuilder};
use crate::types::card_types::{ArtifactType, CardType, CreatureType, EnchantmentType, Subtype};
use crate::cards::authoring::{triggered_ability, whenever};
use crate::types::triggers::TriggerEvent;
use crate::types::history::ObjectFact;
use crate::types::effects::AmountExpr;
use crate::types::colors::Color;
use crate::types::effects::{Effect, EffectRecipient, ObjectFilter, PlayerRef, SelectionFilter, AffectedSet, ObjectSet, ColorChange, Duration, Primitive};
use crate::types::ids::new_ability_id;
use crate::types::keywords::KeywordFlag;
use crate::types::mana::{ManaCost, ManaType};
use crate::types::replacement::{ReplacementDef, EventPattern};
use crate::types::restriction::{Restriction, RestrictionDef};
use crate::types::zones::{Zone, ZoneChangePattern, ZoneSet};

/// Bare Aura: a `{1}{W}` Aura with enchant creature and no other text. No
/// printed Aura is only "Enchant creature", so it is invented.
pub fn aura_enchanting_a_creature() -> Arc<CardData> {
    CardDataBuilder::new("Bare Aura")
        .card_type(CardType::Enchantment)
        .subtype(Subtype::Enchantment(EnchantmentType::Aura))
        .color(Color::White)
        .mana_cost(ManaCost::build(&[ManaType::White], 1))
        .enchant_filter(SelectionFilter::Creature)
        .build()
}

/// An Aura named `name` that can only enchant a creature **you** control.
///
/// CR 303.4a's enchant restriction, with a `ByController(PlayerRef::You)` node
/// in it — which SBA 704.5m resolves against the Aura's own controller
/// (CR 109.5), independently of the enchanted creature's (CR 303.4e). Real
/// cards with this text include Aura of Silence's cousins and the whole
/// "Enchant creature you control" cycle (Ethereal Armor, Gryff's Boon, Angelic
/// Destiny).
pub fn aura_enchanting_your_creature(name: &str) -> Arc<CardData> {
    CardDataBuilder::new(name)
        .card_type(CardType::Enchantment)
        .subtype(Subtype::Enchantment(EnchantmentType::Aura))
        .color(Color::White)
        .mana_cost(ManaCost::build(&[ManaType::White], 1))
        .enchant_filter(SelectionFilter::Permanent(ObjectFilter::And(
            Box::new(ObjectFilter::ByType(CardType::Creature)),
            Box::new(ObjectFilter::ByController(PlayerRef::You)),
        )))
        .build()
}

/// A green "Test Creature" with the given P/T and keywords, and no other abilities.
pub fn vanilla_creature(power: i32, toughness: i32, keywords: &[KeywordFlag]) -> Arc<CardData> {
    let mut builder = CardDataBuilder::new("Test Creature")
        .card_type(CardType::Creature)
        .color(Color::Green)
        .mana_cost(ManaCost::build(&[ManaType::Green], 1))
        .power_toughness(power, toughness);
    for kw in keywords {
        builder = builder.keyword_flag(*kw);
    }
    builder.build()
}

/// A `{1}` Equipment named `name`, with no equip ability and no granted bonus.
///
/// Equip (CR 702.6) is not implemented, and the control-independence tests do
/// not need it: CR 301.5d is about whose permanent the Equipment *is*, which is
/// a fact about the Equipment rather than about anything it grants.
pub fn equipment(name: &str) -> Arc<CardData> {
    CardDataBuilder::new(name)
        .card_type(CardType::Artifact)
        .subtype(Subtype::Artifact(ArtifactType::Equipment))
        .mana_cost(ManaCost::build(&[], 1))
        .build()
}

/// The fewest and most targets `recipient` announces when its count is a
/// fixed number.
///
/// It serves a test that validates a choice without casting. Zero and zero
/// for a recipient that is no target, or one whose count only an
/// announcement can read.
pub fn fixed_target_bounds(recipient: &EffectRecipient) -> crate::types::effects::TargetBounds {
    let none = crate::types::effects::TargetBounds { fewest: 0, most: 0 };
    match recipient {
        EffectRecipient::Target(_, count) => count.bounds(&|_| Err(String::new())).unwrap_or(none),
        _ => none,
    }
}

/// An enchantment whose one paragraph is two abilities, as CR 603.11 prints
/// a static ability and the triggered ability linked to it: two defs with
/// the paragraph's words, which do nothing.
pub fn one_paragraph_two_abilities() -> Arc<CardData> {
    const PARAGRAPH: &str = "Reveal the first card you draw each turn. Whenever you reveal a basic land card this way, draw a card.";
    let part = || AbilityDef::new(AbilityType::Static, PARAGRAPH, Effect::Sequence(Vec::new()));
    CardDataBuilder::new("Fixture Etchings").card_type(CardType::Enchantment).rules_text(PARAGRAPH).ability(part()).ability(part()).build()
}

/// A static [`AbilityDef`] carrying `effect`, with no rules text, a fresh id
/// and the CDA flag clear.
///
/// The id is what Layer 6 tests care about: `EffectModification::LoseAbility`
/// removes by id, and CR 113.10b makes "every instance with this id" the
/// question. Clone the returned def to put the *same* ability on an object
/// twice — a fresh call would give a second id and prove nothing.
pub fn textless_static(effect: Effect) -> AbilityDef {
    textless(AbilityType::Static, effect)
}

/// The spell ability (CR 113.3a) a fixture instant or sorcery carries:
/// `effect`, with no rules text and a fresh id.
pub fn textless_spell(effect: Effect) -> AbilityDef {
    textless(AbilityType::Spell, effect)
}

fn textless(ability_type: AbilityType, effect: Effect) -> AbilityDef {
    AbilityDef::new(ability_type, "", effect).with_id(new_ability_id())
}

/// An instant costing {U} that prints `text` and does `effect`: an invented
/// spell for a rule's board, castable at any player's turn.
pub fn blue_instant(name: &str, text: &'static str, effect: Effect) -> Arc<CardData> {
    CardDataBuilder::new(name)
        .mana_cost(ManaCost::build(&[ManaType::Blue], 0))
        .color(Color::Blue)
        .card_type(CardType::Instant)
        .rules_text(text)
        .ability(crate::cards::authoring::spell_ability(text, effect))
        .build()
}

/// A green creature costing {G}, named `name`, with the given P/T, carrying
/// `abilities` as printed text, and no keywords.
pub fn creature_with_abilities(name: &str, power: i32, toughness: i32, abilities: Vec<AbilityDef>) -> Arc<CardData> {
    let mut card = CardDataBuilder::new(name)
        .card_type(CardType::Creature)
        .color(Color::Green)
        .mana_cost(ManaCost::build(&[ManaType::Green], 1))
        .power_toughness(power, toughness);
    for ability in abilities {
        card = card.ability(ability);
    }
    card.build()
}

/// A card with a name and a single card type, and nothing else.
///
/// Tarmogoyf counts card types in graveyards, so its tests need cheap one-type cards.
pub fn card_of_type(name: &str, card_type: CardType) -> Arc<CardData> {
    CardDataBuilder::new(name).card_type(card_type).build()
}

/// A nameless card with no abilities, to be the source of a fixture
/// resolution or the out-of-set member of a boundary test.
///
/// Built inline rather than pulled from the registry, so no real card's
/// behavior leaks into a board that is only about the draw.
pub fn fixture_object() -> Arc<CardData> {
    CardDataBuilder::new("Fixture").build()
}

/// A fixture enchantment carrying one static replacement.
pub fn replacement_enchantment(name: &str, def: ReplacementDef) -> Arc<CardData> {
    CardDataBuilder::new(name)
        .card_type(CardType::Enchantment)
        .ability(textless_static(Effect::Replacement(Box::new(def))))
        .build()
}

/// "Lands can't enter the battlefield." — Worms of the Earth's second sentence,
/// in the zone-change shape.
///
/// The entry is the zone change, so this is asked of the entry proposal, before
/// anything moves; `phase_rc4b_integration_test` writes the same restriction
/// against `EventPattern::EnterBattlefield` directly.
pub fn lands_cant_enter() -> Restriction {
    Restriction::Event {
        pattern: EventPattern::ZoneChange {
            change: ZoneChangePattern { from: None, to: Some(Zone::Battlefield), act: None },
            object: None,
        },
        affected: AffectedSet::objects(ObjectSet::battlefield_filter(ObjectFilter::ByType(CardType::Land))),
        by: None,
    }
}

/// An enchantment carrying one static "can't".
pub fn restriction_enchantment(name: &str, what: Restriction) -> Arc<CardData> {
    CardDataBuilder::new(name)
        .mana_cost(ManaCost::build(&[ManaType::White], 0))
        .color(Color::White)
        .card_type(CardType::Enchantment)
        .ability(textless_static(Effect::Restriction(Box::new(RestrictionDef::new(what)))))
        .build()
}

/// **Fixture.** "Each card in [zones] is black": a Layer 5 effect over a zone
/// a card can leave, so the card is black as it was there and white wherever
/// it goes.
pub fn painted_black(zones: ZoneSet) -> Arc<CardData> {
    let black = std::collections::HashSet::from([Color::Black]);
    CardDataBuilder::new("Fixture Pall")
        .card_type(CardType::Enchantment)
        .ability(textless_static(Effect::Atom(
            Primitive::ChangeColor(ColorChange::Set(black), Duration::WhileSourceOnBattlefield),
            EffectRecipient::FilteredObjectsIn(ObjectFilter::All, zones),
        )))
        .build()
}

pub fn enchantment_with(name: &str, ability: AbilityDef) -> Arc<CardData> {
    CardDataBuilder::new(name).card_type(CardType::Enchantment).ability(ability).build()
}

/// A `card_type` card named `name` whose one ability triggers on `event` and
/// does `effect`. A creature is [`creature_with_abilities`]' green 1/1.
pub fn watcher(card_type: CardType, name: &str, event: impl Into<TriggerEvent>, effect: Effect) -> Arc<CardData> {
    let ability = triggered_ability("", whenever(event, effect));
    match card_type {
        CardType::Creature => creature_with_abilities(name, 1, 1, vec![ability]),
        _ => CardDataBuilder::new(name).card_type(card_type).ability(ability).build(),
    }
}

/// An enchantment giving +1/+0 to each permanent that `fact` describes this
/// turn, while it is on the battlefield.
pub fn plus_one_power_to_each_that(fact: ObjectFact) -> Arc<CardData> {
    CardDataBuilder::new("Fixture Banner")
        .card_type(CardType::Enchantment)
        .ability(textless_static(Effect::Atom(
            Primitive::ModifyPowerToughness(AmountExpr::Fixed(1), AmountExpr::Fixed(0), Duration::WhileSourceOnBattlefield),
            EffectRecipient::FilteredPermanents(ObjectFilter::ThisTurn(fact)),
        )))
        .build()
}

/// A 2/2 creature of `creature_type`, named "A Creature" unless `name` says
/// otherwise, colorless unless `color` says otherwise.
pub fn creature_of_type(creature_type: CreatureType, name: Option<&str>, color: Option<Color>) -> Arc<CardData> {
    let mut card = CardDataBuilder::new(name.unwrap_or("A Creature"))
        .card_type(CardType::Creature)
        .subtype(Subtype::Creature(creature_type))
        .power_toughness(2, 2);
    if let Some(color) = color {
        card = card.color(color);
    }
    card.build()
}

/// A white `card_type` card with no abilities; a creature is a 1/1.
pub fn white_card(card_type: CardType) -> Arc<CardData> {
    let card = CardDataBuilder::new("White Card").color(Color::White).card_type(card_type);
    match card_type {
        CardType::Creature => card.power_toughness(1, 1).build(),
        _ => card.build(),
    }
}

/// A planeswalker costing {0}, with `loyalty` and no abilities.
pub fn vanilla_planeswalker(loyalty: i32) -> Arc<CardData> {
    CardDataBuilder::new("Fixture Walker")
        .mana_cost(ManaCost::zero())
        .card_type(CardType::Planeswalker)
        .loyalty(loyalty)
        .build()
}

/// A blue 2/2 creature planeswalker costing {2}{U}, with `loyalty` and no
/// abilities: one permanent that both creature rules and planeswalker rules
/// read.
pub fn planeswalker_creature(loyalty: i32) -> Arc<CardData> {
    CardDataBuilder::new("Planeswalker Creature")
        .card_type(CardType::Creature)
        .card_type(CardType::Planeswalker)
        .color(Color::Blue)
        .mana_cost(ManaCost::build(&[ManaType::Blue], 2))
        .power_toughness(2, 2)
        .loyalty(loyalty)
        .build()
}
