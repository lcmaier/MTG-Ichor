//! Fixtures for the choices a card asks for (`choices-architecture.md`). A
//! division is announced on a cast, an activation and a trigger alike (CR
//! 601.2d, 602.2b, 603.3d), and divides damage, counters and shields; so are
//! modes (CR 700.2a, 700.2b), whose counts the last fixtures cover.

use std::sync::Arc;

use crate::cards::authoring::{
    Chooser, activated_ability, an_opponent_chooses_one, an_opponent_controls, another, any_target, artifact, as_long_as, at_random_once, choose,
    choose_each_targeting_a_different_player, choose_one, choose_one_or_both_if, choose_pawprints_worth,
    choose_repeatable, choose_up_to, creature, creatures_you_control, deal_damage, deal_damage_divided, destroy,
    divided_among_targeted, dies, each, each_opponent, each_opponent_chose, each_opponent_who_chose, each_player,
    each_player_chosen_this_way, enters, exile, reveal_choices, the_word, they_control,
    planeswalker, return_to_the_battlefield, spell_ability, spree, static_ability, tap,
    target_creature, target_opponent, target_permanent, target_player, targets, the_chosen_number, the_chosen_objects, the_chosen_player,
    the_target, this_object, triggered_ability, whenever, you, you_have, each_player_starting_with, each_player_who_chose, you_answering_for_each_player, in_a_pile_chosen_this_way, you_control, controlled_by, that_target, the_chosen_pile, in_a_pile_not_chosen_this_way,
};
use crate::objects::card_data::{CardData, CardDataBuilder};
use crate::types::card_types::{CardType, CreatureType, Subtype};
use crate::types::colors::Color;
use crate::types::costs::Cost;
use crate::types::effects::{
    AmountExpr, ChoiceKind, Condition, CounterType, Effect, EffectRecipient, ModalCount, ObjectFilter, PlayerFact, PlayerRef,
    PlayerSet,
    Primitive, ReturnUnder, SelectionFilter, TargetCount, TokenDef,
};
use crate::types::keywords::KeywordFlag;
use crate::types::mana::{ManaCost, ManaSymbol, ManaType};
use crate::types::triggers::{Multiplicity, TriggerCondition, TriggerDef, TriggerEvent, TriggerSubject};

/// Omnath, Locus of Mana Fixture — {2}{G}
/// Creature — Elemental, 1/1.
///
/// Omnath's second line, its power and toughness read off the pool, which is
/// what makes CR 601.2h's order change a game: sacrificed before or after the
/// mana is paid, it last existed as a different creature (`ATOM-601.2h-003`).
/// Its first line, "You don't lose unspent green mana as steps and phases
/// end", is `mana-provenance`'s, so this is not the card. Castable and not
/// registered: the order is a question no registered card's game asks.
pub fn omnath_locus_of_mana_fixture() -> Arc<CardData> {
    let text = "This creature gets +1/+1 for each unspent green mana you have.";
    let per_green = || AmountExpr::UnspentMana(ManaType::Green);
    CardDataBuilder::new("Omnath, Locus of Mana Fixture")
        .mana_cost(ManaCost::build(&[ManaType::Green], 2))
        .color(Color::Green)
        .card_type(CardType::Creature)
        .subtype(Subtype::Creature(CreatureType::Elemental))
        .power_toughness(1, 1)
        .rules_text(text)
        .ability(static_ability(text, this_object().gets(per_green(), per_green())))
        .build()
}

/// Tithing Engine — {2}
/// Artifact.
///
/// **A fixture, and an invented name.** Susur Secundi, Void Altar's cost without
/// its mana: two parts that each make an event, neither reading the other,
/// which only a watcher of one can tell apart.
pub fn tithing_engine() -> Arc<CardData> {
    let text = "Pay 2 life, Sacrifice a creature: Draw a card.";
    CardDataBuilder::new("Tithing Engine")
        .mana_cost(ManaCost::build(&[], 2))
        .card_type(CardType::Artifact)
        .rules_text(text)
        .ability(activated_ability(text, vec![Cost::PayLife(2), Cost::Sacrifice(creature(), 1)], you().draw_cards(1)))
        .build()
}

/// Reckoner of Debts — {1}{B}
/// Enchantment.
///
/// **A fixture, and an invented name.** CR 603.4's intervening "if", read as
/// the event happens, so a payment's other part decides whether it triggers.
pub fn reckoner_of_debts() -> Arc<CardData> {
    let text = "Whenever a creature dies, if you have 10 or less life, you gain 5 life.";
    let def = TriggerDef {
        intervening_if: Some(Condition::Player { players: PlayerSet::You, fact: PlayerFact::LifeAtMost(AmountExpr::Fixed(10)) }),
        ..whenever(dies(TriggerSubject::Filter(creature())), you().gain_life(5))
    };
    CardDataBuilder::new("Reckoner of Debts")
        .mana_cost(ManaCost::build(&[ManaType::Black], 1))
        .color(Color::Black)
        .card_type(CardType::Enchantment)
        .rules_text(text)
        .ability(triggered_ability(text, def))
        .build()
}

/// Grudge Clerk — {4}{R}
/// Creature — Warrior, 4/4.
///
/// **A fixture, and an invented name.** Sacrificed beside a life payment, it
/// sees the payment only if it was still there.
pub fn grudge_clerk() -> Arc<CardData> {
    let text = "Whenever you lose life, you gain 1 life.";
    let def = TriggerDef {
        condition: TriggerCondition::Event(TriggerEvent::LosesLife { player: Some(PlayerRef::You), multiplicity: Multiplicity::PerOccurrence }),
        intervening_if: None,
        limit: None,
        effect: you().gain_life(1),
    };
    CardDataBuilder::new("Grudge Clerk")
        .mana_cost(ManaCost::build(&[ManaType::Red], 4))
        .color(Color::Red)
        .card_type(CardType::Creature)
        .subtype(Subtype::Creature(CreatureType::Warrior))
        .power_toughness(4, 4)
        .rules_text(text)
        .ability(triggered_ability(text, def))
        .build()
}

/// Forked Reliquary — {3}
/// Artifact.
///
/// **A fixture, and an invented name.** Three parts where each pair matters:
/// the {T} must come ahead of the sacrifice of this artifact, and whether the
/// other creature last existed with its +1/+1 turns on the {T}. An order of all
/// three that completes is asked for, and the orders that do not are refused.
pub fn forked_reliquary() -> Arc<CardData> {
    let anthem = "As long as this artifact is untapped, other creatures you control get +1/+1.";
    let activated = "{T}, Sacrifice this artifact, Sacrifice another creature: Draw a card.";
    CardDataBuilder::new("Forked Reliquary")
        .mana_cost(ManaCost::build(&[], 3))
        .card_type(CardType::Artifact)
        .rules_text("As long as this artifact is untapped, other creatures you control get +1/+1.\n{T}, Sacrifice this artifact, Sacrifice another creature: Draw a card.")
        .ability(static_ability(anthem, as_long_as(Condition::SourceUntapped, each(another(creatures_you_control())).gets(1, 1))))
        .ability(activated_ability(activated, vec![Cost::TapSelf, Cost::SacrificeSelf, Cost::Sacrifice(another(creature()), 1)], you().draw_cards(1)))
        .build()
}

/// Sentry of the Tapped Gate — {1}{W}
/// Creature — Soldier, 2/2.
///
/// **A fixture, and an invented name.** A static ability that reaches only its
/// own object, and reads only its own tapped status.
pub fn sentry_of_the_tapped_gate() -> Arc<CardData> {
    let text = "As long as this creature is untapped, it gets +1/+1.";
    CardDataBuilder::new("Sentry of the Tapped Gate")
        .mana_cost(ManaCost::build(&[ManaType::White], 1))
        .color(Color::White)
        .card_type(CardType::Creature)
        .subtype(Subtype::Creature(CreatureType::Soldier))
        .power_toughness(2, 2)
        .rules_text(text)
        .ability(static_ability(text, as_long_as(Condition::SourceUntapped, this_object().gets(1, 1))))
        .build()
}

/// Kudo, King Among Bears Fixture — {G}{W}
/// Creature — Bear, 2/2.
///
/// Kudo's power and toughness half, not legendary so that two can stand on
/// one board: a layer 7b effect on every other creature, whose order against
/// [`godhead_of_awe_fixture`]'s is CR 613.7m's.
pub fn kudo_king_among_bears_fixture() -> Arc<CardData> {
    let text = "Other creatures have base power and toughness 2/2.";
    CardDataBuilder::new("Kudo, King Among Bears Fixture")
        .mana_cost(ManaCost::build(&[ManaType::Green, ManaType::White], 0))
        .color(Color::Green)
        .color(Color::White)
        .card_type(CardType::Creature)
        .subtype(Subtype::Creature(CreatureType::Bear))
        .power_toughness(2, 2)
        .rules_text(text)
        .ability(static_ability(text, each(another(creature())).has_base_power_and_toughness(2, 2)))
        .build()
}

/// Godhead of Awe Fixture — {5}
/// Creature — Spirit, 4/4.
///
/// Godhead of Awe's second line, unhybrid and without its flying.
pub fn godhead_of_awe_fixture() -> Arc<CardData> {
    let text = "Other creatures have base power and toughness 1/1.";
    CardDataBuilder::new("Godhead of Awe Fixture")
        .mana_cost(ManaCost::build(&[], 5))
        .card_type(CardType::Creature)
        .subtype(Subtype::Creature(CreatureType::Spirit))
        .power_toughness(4, 4)
        .rules_text(text)
        .ability(static_ability(text, each(another(creature())).has_base_power_and_toughness(1, 1)))
        .build()
}

/// Scattering Flicker — {2}{U}
/// Instant.
///
/// **A fixture, and an invented name.** One event putting several players'
/// objects onto the battlefield at once, as Living Death does.
pub fn scattering_flicker() -> Arc<CardData> {
    let text = "Exile any number of target creatures, then return those cards to the battlefield under their owners' control.";
    CardDataBuilder::new("Scattering Flicker")
        .mana_cost(ManaCost::build(&[ManaType::Blue], 2))
        .color(Color::Blue)
        .card_type(CardType::Instant)
        .rules_text(text)
        .ability(spell_ability(
            text,
            Effect::Sequence(vec![
                exile(EffectRecipient::Target(SelectionFilter::Creature, TargetCount::AnyNumber)),
                return_to_the_battlefield(the_target(), ReturnUnder::Owner),
            ]),
        ))
        .build()
}

/// Dragonlord Atarka Fixture — {5}{R}{G}
/// Creature — Dragon, 8/8, unlegendary.
///
/// A division on a trigger (CR 603.3d), among "any number" of a filtered
/// target, the shape `tdc` prints.
pub fn dragonlord_atarka_fixture() -> Arc<CardData> {
    let text = "When this creature enters, it deals 5 damage divided as you choose among any number of target creatures and/or planeswalkers your opponents control.";
    let theirs = SelectionFilter::Permanent(creature().or(planeswalker()).and(an_opponent_controls()));
    CardDataBuilder::new("Dragonlord Atarka Fixture")
        .mana_cost(ManaCost::build(&[ManaType::Red, ManaType::Green], 5))
        .color(Color::Red)
        .color(Color::Green)
        .card_type(CardType::Creature)
        .subtype(Subtype::Creature(CreatureType::Dragon))
        .power_toughness(8, 8)
        .rules_text(text)
        .ability(triggered_ability(
            text,
            whenever(enters(TriggerSubject::ThisObject), deal_damage_divided(divided_among_targeted(theirs, TargetCount::AnyNumber, 5.into()))),
        ))
        .build()
}

/// Magma Opus Fixture — {4}{R}, a sorcery: its first two sentences.
///
/// Two instances of "target", one divided: CR 601.2d comes after 601.2c, so
/// the second instance is named before the first is divided.
pub fn magma_opus_fixture() -> Arc<CardData> {
    let text = "Magma Opus Fixture deals 4 damage divided as you choose among any number of targets. Tap two target permanents.";
    CardDataBuilder::new("Magma Opus Fixture")
        .mana_cost(ManaCost::build(&[ManaType::Red], 4))
        .color(Color::Red)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            Effect::Sequence(vec![
                deal_damage_divided(divided_among_targeted(SelectionFilter::Any, TargetCount::AnyNumber, 4.into())),
                tap(targets(2, SelectionFilter::Permanent(ObjectFilter::All))),
            ]),
        ))
        .build()
}

/// Meteor Swarm Fixture — {X}{R}, a sorcery.
///
/// A count the X sets and a fixed total: past 8 targets, no X can be divided
/// at least one each, and the announcement rewinds.
pub fn meteor_swarm_fixture() -> Arc<CardData> {
    let text = "Meteor Swarm Fixture deals 8 damage divided as you choose among X target creatures.";
    CardDataBuilder::new("Meteor Swarm Fixture")
        .mana_cost(ManaCost::from_symbols(vec![ManaSymbol::X, ManaSymbol::Colored(ManaType::Red)]))
        .color(Color::Red)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            deal_damage_divided(divided_among_targeted(SelectionFilter::Creature, TargetCount::ExactAmount(AmountExpr::X), 8.into())),
        ))
        .build()
}

// ---------------------------------------------------------------------------
// CR 700.2's modes
// ---------------------------------------------------------------------------

/// Branching Beacon — {2}, an artifact.
///
/// ATOM-603.3c-001's board, which names no card: a modal trigger whose first
/// mode targets a creature and whose second targets nothing, on a source that
/// is no creature itself, so an empty battlefield leaves the second mode alone.
pub fn branching_beacon() -> Arc<CardData> {
    let text = "When this artifact enters, choose one —\n• This artifact deals 2 damage to target creature.\n• You gain 3 life.";
    CardDataBuilder::new("Branching Beacon")
        .mana_cost(ManaCost::build(&[], 2))
        .card_type(CardType::Artifact)
        .rules_text(text)
        .ability(triggered_ability(
            text,
            whenever(enters(TriggerSubject::ThisObject), choose_one([deal_damage(target_creature(), 2), you().gain_life(3)])),
        ))
        .build()
}

/// Forked Omen — {1}{B}, an enchantment.
///
/// ATOM-603.3c-002's board, which names no card: a modal trigger every mode
/// of which targets, so with no artifact or creature on the battlefield no
/// mode can be chosen and the ability is removed from the stack.
pub fn forked_omen() -> Arc<CardData> {
    let text = "When this enchantment enters, choose one —\n• Destroy target artifact.\n• Destroy target creature.";
    CardDataBuilder::new("Forked Omen")
        .mana_cost(ManaCost::build(&[ManaType::Black], 1))
        .color(Color::Black)
        .card_type(CardType::Enchantment)
        .rules_text(text)
        .ability(triggered_ability(
            text,
            whenever(enters(TriggerSubject::ThisObject), choose_one([destroy(target_permanent(artifact())), destroy(target_creature())])),
        ))
        .build()
}

/// Hesitant Omen — {1}{W}, an enchantment.
///
/// "Choose up to one" on a trigger, Hullbreaker Horror's count: choosing no
/// mode is legal, and CR 603.3c removes an ability whose controller chose
/// none. Hullbreaker's trigger is a spell cast and its first mode targets a
/// spell; this one enters, so a test says when it triggers.
pub fn hesitant_omen() -> Arc<CardData> {
    let text = "When this enchantment enters, choose up to one —\n• Destroy target artifact.\n• You gain 2 life.";
    CardDataBuilder::new("Hesitant Omen")
        .mana_cost(ManaCost::build(&[ManaType::White], 1))
        .color(Color::White)
        .card_type(CardType::Enchantment)
        .rules_text(text)
        .ability(triggered_ability(
            text,
            whenever(enters(TriggerSubject::ThisObject), choose_up_to(1, [destroy(target_permanent(artifact())), you().gain_life(2)])),
        ))
        .build()
}

/// Mode Lever — {1}, an artifact.
///
/// A modal activated ability (CR 700.2a, 602.2b): its modes are announced as
/// it is activated, before its targets. Bow of Nylea's shape; the Bow's fourth
/// mode targets cards in a graveyard, which no clause can announce yet.
pub fn mode_lever() -> Arc<CardData> {
    let text = "{1}, {T}: Choose one —\n• Target creature gets +1/+1 until end of turn.\n• You gain 1 life.";
    CardDataBuilder::new("Mode Lever")
        .mana_cost(ManaCost::build(&[], 1))
        .card_type(CardType::Artifact)
        .rules_text(text)
        .ability(activated_ability(
            text,
            vec![Cost::Mana(ManaCost::build(&[], 1)), Cost::TapSelf],
            choose_one([target_creature().gets(1, 1).until_end_of_turn(), you().gain_life(1)]),
        ))
        .build()
}

/// Tally of Choices — {X}{U}, a sorcery.
///
/// "Choose X" (Doomsday Confluence's count, without its repeats, which
/// `mode-rules-and-costs` builds): X is asked before the modes, which are the
/// groups of that many (`choices-architecture.md`, decision 2b). Past three, no
/// group of modes is that large, and the cast rewinds.
pub fn tally_of_choices() -> Arc<CardData> {
    let text = "Choose X —\n• Draw a card.\n• You gain 2 life.\n• Target player mills two cards.";
    CardDataBuilder::new("Tally of Choices")
        .mana_cost(ManaCost::from_symbols(vec![ManaSymbol::X, ManaSymbol::Colored(ManaType::Blue)]))
        .color(Color::Blue)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            choose(ModalCount::X, [you().draw_cards(1), you().gain_life(2), target_player().mill(2)]),
        ))
        .build()
}

/// Echoing Reckoning — {2}{R}, a sorcery.
///
/// Moment of Reckoning's count, "Choose up to four. You may choose the same
/// mode more than once." (CR 700.2d): a mode chosen past the number of modes,
/// its copies resolving in sequence. Its modes are ATOM-700.2d-002's; the
/// Moment's second targets a card in a graveyard, which no clause can
/// announce until `ironworks-loop` builds graveyard targets.
pub fn echoing_reckoning() -> Arc<CardData> {
    let text = "Choose up to four. You may choose the same mode more than once.\n• This spell deals 2 damage to target creature.\n• Draw a card.";
    CardDataBuilder::new("Echoing Reckoning")
        .mana_cost(ManaCost::build(&[ManaType::Red], 2))
        .color(Color::Red)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            choose_repeatable(ModalCount::Range { fewest: 0, most: 4 }, [deal_damage(target_creature(), 2), you().draw_cards(1)]),
        ))
        .build()
}

/// Pawprint Parade — {1}{G}, a sorcery.
///
/// CR 700.2i's budget, ATOM-700.2i-001's board: modes of one, two and one
/// pawprints under a budget of three, so the second and third together are
/// legal and all three are not. Bloomburrow's Seasons print five {P} over
/// modes of one, two and three, and each prints a mode no card writes yet:
/// Season of the Burrow returns a card from a graveyard (`ironworks-loop`),
/// Season of Gathering chooses a card type as it resolves
/// (`values-chosen-at-resolution`).
pub fn pawprint_parade() -> Arc<CardData> {
    let text = "Choose up to three {P} worth of modes. You may choose the same mode more than once.\n{P} — You gain 1 life.\n{P}{P} — Draw a card.\n{P} — Target player mills two cards.";
    CardDataBuilder::new("Pawprint Parade")
        .mana_cost(ManaCost::build(&[ManaType::Green], 1))
        .color(Color::Green)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            choose_pawprints_worth(3, [(1, you().gain_life(1)), (2, you().draw_cards(1)), (1, target_player().mill(2))]),
        ))
        .build()
}

/// Tribute Offering — {1}{R}, an instant.
///
/// CR 700.2e's other chooser, ATOM-700.2e-001's board: "an opponent chooses
/// one", the targets still the caster's. Fatal Lore prints it, and its second
/// mode's "that player", the opponent who chose, has no player word yet
/// (`multiplayer-rules`).
pub fn tribute_offering() -> Arc<CardData> {
    let text = "An opponent chooses one —\n• You draw a card.\n• This spell deals 3 damage to target creature.";
    CardDataBuilder::new("Tribute Offering")
        .mana_cost(ManaCost::build(&[ManaType::Red], 1))
        .color(Color::Red)
        .card_type(CardType::Instant)
        .rules_text(text)
        .ability(spell_ability(text, an_opponent_chooses_one([you().draw_cards(1), deal_damage(target_creature(), 3)])))
        .build()
}

/// Divided Envoy — {3}{W}{B}, a creature, 3/3.
///
/// Shadrix Silverquill's trigger, which waits for `multiplayer-rules`: "you
/// may choose two. Each mode must target a different player." — zero modes or
/// two, never one (its ruling), and no player the target of both. Its first
/// two modes are the Dragon's in words; its third, "puts a +1/+1 counter on
/// each creature they control", names its target player in a filter, which
/// no recipient can declare yet, so a mode that gains life stands in. An
/// enters trigger in place of the Dragon's beginning of combat.
pub fn divided_envoy() -> Arc<CardData> {
    let text = "When this creature enters, you may choose two. Each mode must target a different player.\n• Target player mills two cards.\n• Target player draws a card and loses 1 life.\n• Target player gains 2 life.";
    let draws_and_loses = Effect::Sequence(vec![target_player().draw_cards(1), the_target().lose_life(1)]);
    CardDataBuilder::new("Divided Envoy")
        .mana_cost(ManaCost::build(&[ManaType::White, ManaType::Black], 3))
        .color(Color::White)
        .color(Color::Black)
        .card_type(CardType::Creature)
        .power_toughness(3, 3)
        .rules_text(text)
        .ability(triggered_ability(
            text,
            whenever(
                enters(TriggerSubject::ThisObject),
                choose_each_targeting_a_different_player(
                    ModalCount::NoneOr(2),
                    [target_player().mill(2), draws_and_loses, target_player().gain_life(2)],
                ),
            ),
        ))
        .build()
}

/// Twofold Tithe — {1}{B}, a sorcery.
///
/// CR 700.2h's own cost on each mode, ATOM-700.2h-001's board: one mode
/// behind a life payment, the other behind a sacrifice, each paid as an
/// additional cost when chosen and both when both are. Spree's shape (CR
/// 702.172a); a printed spree card's costs are mana.
pub fn twofold_tithe() -> Arc<CardData> {
    let text = "Spree\n+ Pay 2 life — This spell deals 3 damage to any target.\n+ Sacrifice a creature — Destroy target creature.";
    CardDataBuilder::new("Twofold Tithe")
        .mana_cost(ManaCost::build(&[ManaType::Black], 1))
        .color(Color::Black)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            spree([
                (vec![Cost::PayLife(2)], deal_damage(any_target(), 3)),
                (vec![Cost::Sacrifice(creature(), 1)], destroy(target_creature())),
            ]),
        ))
        .build()
}

/// Kindled Option — {1}{R}, an instant.
///
/// The Will of the [clan] cycle's count on a condition the engine reads: one
/// mode, or either or both while its caster controls an artifact as the modes
/// are chosen. Soul Transfer prints the count on "an artifact and an
/// enchantment", and its second mode targets a card in a graveyard, which no
/// clause can announce yet. Its second mode is Prismari Command's, whose
/// "then discards" names the mode's own first instance of "target": the
/// spell's second when both are chosen.
pub fn kindled_option() -> Arc<CardData> {
    let text = "Choose one. If you control an artifact as you cast this spell, you may choose both instead.\n• This spell deals 2 damage to target creature.\n• Target player draws a card, then discards a card.";
    let draws_then_discards =
        Effect::Sequence(vec![target_player().draw_cards(1), the_target().discard(1)]);
    CardDataBuilder::new("Kindled Option")
        .mana_cost(ManaCost::build(&[ManaType::Red], 1))
        .color(Color::Red)
        .card_type(CardType::Instant)
        .rules_text(text)
        .ability(spell_ability(
            text,
            choose_one_or_both_if(you_have(PlayerFact::ControlsPermanent(artifact())), [deal_damage(target_creature(), 2), draws_then_discards]),
        ))
        .build()
}

// ---------------------------------------------------------------------------
// CR 608.2d's value chosen as an effect resolves, kept, and used
// ---------------------------------------------------------------------------
//
// The invented ones: a chooser or a pairing no printed card's whole text
// gives. The printed cards that choose (Expel the Interlopers, Wash Out,
// Kindred Dominance, World Queller, Duneblast, The Nipton Lottery and By
// Invitation Only) are registered in their sets.

/// A sorcery of one color whose text is `text` and whose steps are `steps`.
fn choosing_sorcery(name: &str, color: (ManaType, Color), generic: u8, text: &'static str, steps: Vec<Effect>) -> Arc<CardData> {
    CardDataBuilder::new(name)
        .mana_cost(ManaCost::build(&[color.0], generic))
        .color(color.1)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(text, Effect::Sequence(steps)))
        .build()
}

/// Bestowed Favors — {G}, a sorcery.
///
/// A player you choose, twice: Gluntch, the Bestower's "choose a second
/// player to draw a card. Then choose a third player to create two Treasure
/// tokens", as a draw and a token's controller. The second choice does not
/// exclude previous choices, so it takes the first's place, each read by the step after it,
/// and may choose the same player: two questions of one kind from one
/// source, told apart today by their order alone. Gluntch's own three are
/// "Three Favors".
pub fn bestowed_favors() -> Arc<CardData> {
    choosing_sorcery(
        "Bestowed Favors",
        (ManaType::Green, Color::Green),
        0,
        "Choose a player. That player draws a card. Then choose an opponent. That player creates a 1/1 white Soldier creature token.",
        vec![
            you().choose_a_player(PlayerSet::Everyone),
            the_chosen_player().draw_cards(1),
            you().choose_a_player(PlayerSet::Opponents),
            the_chosen_player().create_tokens(1, TokenDef::creature(1, 1, &[Color::White], &[CreatureType::Soldier])),
        ],
    )
}

/// Consequences at Random — {R}, a sorcery.
///
/// A player drawn at random, nobody asked: Truth or Consequences' "choose an
/// opponent at random. [It] deals 3 damage to that player for each
/// consequences vote", without its vote.
pub fn consequences_at_random() -> Arc<CardData> {
    choosing_sorcery(
        "Consequences at Random",
        (ManaType::Red, Color::Red),
        0,
        "Choose an opponent at random. Consequences at Random deals 3 damage to that player.",
        vec![at_random_once().choose_a_player(PlayerSet::Opponents), deal_damage(the_chosen_player(), 3)],
    )
}

/// Chosen Champion — {G}, a sorcery.
///
/// One choice and two changes that name it: "it" after "choose a creature
/// you control" is the creature chosen, never a second choice. No card
/// prints the sentence this way; Feast of the Victorious Dead and Final
/// Showdown print the choice with one verb.
pub fn chosen_champion() -> Arc<CardData> {
    choosing_sorcery(
        "Chosen Champion",
        (ManaType::Green, Color::Green),
        0,
        "Choose a creature you control. It gets +2/+2 and gains trample until end of turn.",
        vec![
            you().choose_objects(creatures_you_control(), TargetCount::Exactly(1)),
            the_chosen_objects().gets(2, 2).and_gains_keyword(KeywordFlag::Trample).until_end_of_turn(),
        ],
    )
}

/// Damnation's Tally — {B}, a sorcery.
///
/// A number another player chooses, read as an amount: Choice of
/// Damnations' "target opponent chooses a number", between printed bounds
/// since an open number has no kind yet (`several-choosers-at-one-step`).
/// The chooser is the spell's one instance of "target", and the verb after
/// it names the same player.
pub fn damnations_tally() -> Arc<CardData> {
    choosing_sorcery(
        "Damnation's Tally",
        (ManaType::Black, Color::Black),
        0,
        "Target opponent chooses a number between 0 and 3. That player loses that much life.",
        vec![target_opponent().choose_a_number(0, 3), the_target().lose_life(the_chosen_number())],
    )
}

// ---------------------------------------------------------------------------
// A second choice of one kind, and every answer read
// ---------------------------------------------------------------------------

/// An instant for {U} whose text is `text` and whose steps are `steps`, cast
/// at any player's turn.
fn choosing_instant(name: &str, text: &'static str, steps: Vec<Effect>) -> Arc<CardData> {
    CardDataBuilder::new(name)
        .mana_cost(ManaCost::build(&[ManaType::Blue], 0))
        .color(Color::Blue)
        .card_type(CardType::Instant)
        .rules_text(text)
        .ability(spell_ability(text, Effect::Sequence(steps)))
        .build()
}

/// Three Favors — {U}, an instant.
///
/// Gluntch, the Bestower's three choices, which the engine cannot yet play
/// on its card (its Treasure tokens need mana of any color, which is
/// unbuilt): a life gain where its third player creates them. The second
/// and third steps exclude previous choices, so each is offered no player
/// chosen before it, and "that player" after each is the
/// one it chose. Gluntch's rulings #1 to #3 are tested on it.
pub fn three_favors() -> Arc<CardData> {
    let they_put_two_counters =
        Primitive::AddCounters { counter: CounterType::PlusOnePlusOne, amount: 2.into(), by: PlayerRef::NamedBy(Box::new(the_chosen_player())) };
    choosing_instant(
        "Three Favors",
        "Choose a player. They put two +1/+1 counters on a creature they control. Choose a second player to draw a card. \
         Then choose a third player to gain 2 life.",
        vec![
            you().choose_a_player(PlayerSet::Everyone),
            the_chosen_player().choose_objects(creature().and(they_control()), TargetCount::Exactly(1)),
            Effect::Atom(they_put_two_counters, the_chosen_objects()),
            you().choose_a_player(PlayerSet::Everyone).excluding_previous_choices(),
            the_chosen_player().draw_cards(1),
            you().choose_a_player(PlayerSet::Everyone).excluding_previous_choices(),
            the_chosen_player().gain_life(2),
        ],
    )
}

/// Prisoner's Dilemma Fixture — {3}{R}{R}, a sorcery: the card less its
/// flashback, since nothing casts a card from a graveyard yet.
///
/// A secret word from each opponent, revealed, read three ways: whether
/// each opponent chose one word, twice, and the opponents who chose one. The one
/// printed card that reads "if each opponent chose"; its ruling is tested
/// on this.
pub fn prisoners_dilemma_fixture() -> Arc<CardData> {
    let text = "Each opponent secretly chooses silence or snitch, then the choices are revealed. If each opponent chose silence, \
                Prisoner's Dilemma Fixture deals 4 damage to each of them. If each opponent chose snitch, Prisoner's Dilemma \
                Fixture deals 8 damage to each of them. Otherwise, Prisoner's Dilemma Fixture deals 12 damage to each opponent \
                who chose silence.";
    let neither = Condition::All(vec![
        Condition::Not(Box::new(each_opponent_chose(the_word("silence")))),
        Condition::Not(Box::new(each_opponent_chose(the_word("snitch")))),
    ]);
    CardDataBuilder::new("Prisoner's Dilemma Fixture")
        .mana_cost(ManaCost::build(&[ManaType::Red, ManaType::Red], 3))
        .color(Color::Red)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            Effect::Sequence(vec![
                each_opponent().choose_a_word(&["silence", "snitch"]).secretly(),
                reveal_choices(ChoiceKind::Word),
                Effect::Conditional(each_opponent_chose(the_word("silence")), Box::new(deal_damage(each_opponent(), 4))),
                Effect::Conditional(each_opponent_chose(the_word("snitch")), Box::new(deal_damage(each_opponent(), 8))),
                Effect::Conditional(neither, Box::new(deal_damage(each_opponent_who_chose(the_word("silence")), 12))),
            ]),
        ))
        .build()
}

/// Council Out of Turn — {U}, an instant.
///
/// A vote and nothing else, cast on another player's turn, so its voting
/// starts from its controller and not from the active player: the board of
/// `ATOM-701.38a-001` as a spell. The two printed instants that vote
/// "starting with you" each need more than a vote: Split Decision copies a
/// spell, and Sail into the West has each player return cards from their
/// graveyard. The printed board is a creature that votes as it enters, put
/// onto the battlefield on another player's turn: Lieutenants of the Guard.
pub fn council_out_of_turn() -> Arc<CardData> {
    choosing_instant(
        "Council Out of Turn",
        "Starting with you, each player votes for time or knowledge.",
        vec![each_player_starting_with(you()).vote_for_a_word(&["time", "knowledge"])],
    )
}

/// Foes Lose Two — {U}, an instant.
///
/// One player answering for each player, "for each player, choose friend
/// or foe", each answer that player's to the step after it. The five
/// printed friend-or-foe cards (Khorvath's Fury, Pir's Whim, Regna's
/// Sanction, Virtus's Maneuver, Zndrsplt's Judgment) each run a body once
/// for each friend or foe, over their own hand, library, creatures or
/// choice, which no instruction can write yet; a life loss to each foe
/// needs none.
pub fn foes_lose_two() -> Arc<CardData> {
    choosing_instant(
        "Foes Lose Two",
        "For each player, choose friend or foe. Each foe loses 2 life.",
        vec![you_answering_for_each_player().choose_a_word(&["friend", "foe"]), each_player_who_chose(the_word("foe")).lose_life(2)],
    )
}

/// Named Apiece — {U}, an instant.
///
/// "Each player chosen this way" as what a verb acts on, which no printed
/// card writes: none chooses several players and acts on each. A draw takes
/// each player chosen, once however many chose them.
pub fn named_apiece() -> Arc<CardData> {
    choosing_instant(
        "Named Apiece",
        "Each player chooses a player. Each player chosen this way draws a card.",
        vec![each_player().choose_a_player(PlayerSet::Everyone), each_player_chosen_this_way().draw_cards(1)],
    )
}

/// Bend the Other Pile — {U}, an instant.
///
/// "The other pile", the objects a separation made that no pile step chose:
/// Do or Die's two sentences, then Bend or Break's "tap all lands in the
/// other piles" on creatures. Bend or Break itself has each pile chosen "by
/// one of their opponents of their choice", a chooser each player chooses,
/// which no choose step asks.
pub fn bend_the_other_pile() -> Arc<CardData> {
    choosing_instant(
        "Bend the Other Pile",
        "Separate all creatures target player controls into two piles. Destroy all creatures in the pile of that player's choice. Tap \
         all creatures in the other pile.",
        vec![
            you().separate_into_piles(creature().and(controlled_by(that_target(0))), 2),
            target_player().choose_one_of_the_piles(),
            destroy(the_chosen_pile()),
            tap(each(creature().and(in_a_pile_not_chosen_this_way()))),
        ],
    )
}

/// Two Piles Fall — {2}{B}, a sorcery.
///
/// Piles chosen two at a time, which no printed card does: Do or Die over
/// three piles, the target player choosing two of them. The chooser can
/// spare every creature by choosing two empty piles, so the piles are asked
/// a pile at a time.
pub fn two_piles_fall() -> Arc<CardData> {
    let text = "Separate all creatures target player controls into three piles. That player chooses two of the piles. Destroy all \
                creatures in the chosen piles.";
    CardDataBuilder::new("Two Piles Fall")
        .mana_cost(ManaCost::build(&[ManaType::Black], 2))
        .color(Color::Black)
        .card_type(CardType::Sorcery)
        .rules_text(text)
        .ability(spell_ability(
            text,
            Effect::Sequence(vec![
                you().separate_into_piles(creature().and(controlled_by(that_target(0))), 3),
                target_player().choose_several_of_the_piles(2),
                destroy(each(creature().and(in_a_pile_chosen_this_way()))),
            ]),
        ))
        .build()
}

/// Partition Reliquary — {2}, an artifact.
///
/// A separation whose source is among what it separates: Liliana of the
/// Veil's last ability, "separate all permanents target player controls into
/// two piles", on a permanent that separates its own controller's. Each
/// permanent goes in exactly one pile (CR 700.3a), the artifact too, since
/// no rule leaves a source out of a choice that is not a target. Liliana is
/// a planeswalker, which nothing activates yet.
pub fn partition_reliquary() -> Arc<CardData> {
    let text = "When this artifact enters, separate all permanents you control into two piles. Sacrifice all permanents in the pile of \
                your choice.";
    CardDataBuilder::new("Partition Reliquary")
        .mana_cost(ManaCost::build(&[], 2))
        .card_type(CardType::Artifact)
        .rules_text(text)
        .ability(triggered_ability(
            text,
            whenever(
                enters(TriggerSubject::ThisObject),
                Effect::Sequence(vec![
                    you().separate_into_piles(you_control(), 2),
                    you().choose_one_of_the_piles(),
                    you().sacrifice_all(in_a_pile_chosen_this_way()),
                ]),
            ),
        ))
        .build()
}

/// **Fixture.** "Choose a creature. It gets +2/+2 until end of turn": Final
/// Showdown's choice, over any creature rather than one you control, with a
/// pump for its verb, so the change shows in power and toughness.
pub fn pump_a_chosen_creature() -> Arc<CardData> {
    CardDataBuilder::new("Chosen Pump")
        .mana_cost(ManaCost::build(&[ManaType::Green], 0))
        .color(Color::Green)
        .card_type(CardType::Instant)
        .ability(spell_ability(
            "Choose a creature. It gets +2/+2 until end of turn.",
            Effect::Sequence(vec![
                you().choose_objects(creature(), TargetCount::Exactly(1)),
                the_chosen_objects().gets(2, 2).until_end_of_turn(),
            ]),
        ))
        .build()
}
