//! Eventide (`eve`), released 2008-07-25.

use std::sync::Arc;

use crate::cards::authoring::{
    another, at_beginning_of, create_delayed_trigger, enters, exile, objects_moved_or_made_this_way, referenced_objects_or_players, return_to_the_battlefield, target_permanent, triggered_ability,
    whenever, Whose,
};
use crate::objects::card_data::{CardData, CardDataBuilder};
use crate::state::game_state::StepType;
use crate::types::card_types::{CardType, CreatureType, Subtype};
use crate::types::colors::Color;
use crate::types::effects::{Effect, ObjectFilter, ReturnUnder};
use crate::types::keywords::FlagKeyword;
use crate::types::mana::{ManaCost, ManaType};
use crate::types::triggers::{DelayedDuration, DelayedTriggerTemplate, DelayedTurn, TriggerSubject};

/// Flickerwisp — {1}{W}{W}
/// Creature — Elemental 3/1
///
/// > Flying
/// >
/// > When this creature enters, exile another target permanent. Return that
/// > card to the battlefield under its owner's control at the beginning of
/// > the next end step.
///
/// The delayed trigger refers to what the exile moved, so "that card" is the
/// card in exile, by identity: a token ceases to exist there (CR 704.5d) and the
/// trigger finds nothing, and so does a card that left exile in the
/// meantime (CR 603.7c, 400.7). The delayed trigger is Flickerwisp's and its
/// controller's as the enters trigger resolved (CR 603.7e).
///
/// It exercises a triggered ability's delayed trigger (CR 603.7e) naming the
/// card it exiled (603.7c), `ReturnToBattlefield`.
///
/// # The rulings, and where each is tested
///
/// All in `phase_tr3b_integration_test`.
/// - *"The exiled card will return to the battlefield at the beginning of
///   the end step even if Flickerwisp is no longer on the battlefield."*
///   (#1) → `flickerwisps_card_returns_though_flickerwisp_has_left`.
/// - *"If the permanent that returns to the battlefield has any abilities
///   that trigger at the beginning of the end step, those abilities won't
///   trigger that turn."* (#2) → `a_returned_permanents_end_step_ability_waits_for_the_next_end_step`.
/// - *"Auras attached to the exiled permanent will be put into their owners'
///   graveyards. Equipment attached to the exiled permanent will become
///   unattached and remain on the battlefield. Any counters on the exiled
///   permanent will cease to exist. Once the exiled permanent returns, it's
///   considered a new object with no relation to the object that it was."*
///   (#3) → `flickerwisps_card_returns_as_a_new_object`.
/// - *"If a token is exiled this way, it will cease to exist and won't return
///   to the battlefield."* (#4) → `a_token_flickerwisp_exiles_does_not_return`.
pub fn flickerwisp() -> Arc<CardData> {
    let text = "When this creature enters, exile another target permanent. Return that card to the battlefield under its owner's control at the beginning of the next end step.";
    let return_it = DelayedTriggerTemplate {
        def: Arc::new(whenever(
            at_beginning_of(StepType::End, Whose::Each),
            return_to_the_battlefield(referenced_objects_or_players(), ReturnUnder::Owner),
        )),
        duration: DelayedDuration::Once,
        turn: DelayedTurn::NoneNamed,
        rules_text: "Return that card to the battlefield under its owner's control at the beginning of the next end step.".into(),
    };
    CardDataBuilder::new("Flickerwisp")
        .mana_cost(ManaCost::build(&[ManaType::White, ManaType::White], 1))
        .color(Color::White)
        .card_type(CardType::Creature)
        .subtype(Subtype::Creature(CreatureType::Elemental))
        .power_toughness(3, 1)
        .flag_keyword(FlagKeyword::Flying)
        .rules_text(&format!("Flying
{text}"))
        .ability(triggered_ability(
            text,
            whenever(
                enters(TriggerSubject::ThisObject),
                Effect::Sequence(vec![
                    exile(target_permanent(another(ObjectFilter::All))),
                    create_delayed_trigger(return_it).referring_to(objects_moved_or_made_this_way()),
                ]),
            ),
        ))
        .build()
}
