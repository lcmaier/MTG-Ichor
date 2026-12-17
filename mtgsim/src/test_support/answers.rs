// ---------------------------------------------------------------------------
// Effects named by what they are, as a question offers them
// ---------------------------------------------------------------------------

use crate::state::game_state::GameState;
use crate::types::ids::ObjectId;
use crate::decision::question::{Question, DecisionOption};
use crate::decision::provider::ScriptedDecisionProvider;
use crate::types::effects::ModeIndex;
use crate::types::mana::ManaCost;

/// The pending trigger of `source` that `pick` picks, as CR 603.3b's order
/// offers it. Exactly one must be picked.
fn pending_trigger(
    game: &GameState,
    source: ObjectId,
    pick: impl Fn(&crate::decision::question::TriggerToOrder) -> bool,
) -> crate::decision::question::DecisionOption {
    let picked: Vec<_> = trigger_options_from(game, source).filter(|trigger| pick(trigger)).collect();
    let [trigger] = &picked[..] else { panic!("{} pending triggers of {source} picked: {picked:?}", picked.len()) };
    crate::decision::question::DecisionOption::TriggerToOrder(trigger.clone())
}

/// `source`'s pending triggers, each by what it is, in the order they
/// triggered.
pub fn pending_triggers_of(game: &GameState, source: ObjectId) -> Vec<crate::decision::question::DecisionOption> {
    trigger_options_from(game, source).map(crate::decision::question::DecisionOption::TriggerToOrder).collect()
}

/// `source`'s pending triggers as CR 603.3b's order offers them, in the order
/// they triggered.
fn trigger_options_from(game: &GameState, source: ObjectId) -> impl Iterator<Item = crate::decision::question::TriggerToOrder> {
    super::reads::pending_triggers_from(game, source).map(|trigger| game.trigger_to_order(trigger))
}

/// `source`'s pending trigger that `object` triggered (CR 603.2c).
pub fn pending_trigger_triggered_by(game: &GameState, source: ObjectId, object: ObjectId) -> crate::decision::question::DecisionOption {
    pending_trigger(game, source, |trigger| trigger.objects_in_trigger_event.contains(&object))
}

/// `source`'s pending trigger of its ability `number`, 1 for the first, as
/// the layers give its abilities.
pub fn pending_trigger_of_ability(game: &GameState, source: ObjectId, number: usize) -> crate::decision::question::DecisionOption {
    let ability = id_of_ability(game, source, number);
    pending_trigger(game, source, |trigger| {
        matches!(trigger.trigger_kind, crate::decision::question::TriggerKind::PrintedOrGranted { ability_definition, .. } if ability_definition == ability.definition())
    })
}

/// `object`'s replacement ability `number`, its first effect, as CR 616.1
/// offers it.
pub fn replacement_ability_of(game: &GameState, object: ObjectId, number: usize) -> crate::decision::question::DecisionOption {
    let ability = id_of_ability(game, object, number);
    crate::decision::question::DecisionOption::Replacement(crate::decision::question::ReplacementEffectFrom::StaticAbility {
        object: game.object_ref(object).expect("an object in the store"),
        ability_definition: ability.definition(),
        granted_by: game.granted_by(ability),
        effect_index: 0,
        ability_on_object: crate::decision::question::index_and_text_of_effective_ability(game, object, ability),
    })
}

/// The replacement effect `counter_type` counters make on `object` (CR 122.1c/d/h).
pub fn replacement_from_counter(
    game: &GameState,
    object: ObjectId,
    counter_type: crate::types::effects::CounterType,
) -> crate::decision::question::DecisionOption {
    crate::decision::question::DecisionOption::Replacement(crate::decision::question::ReplacementEffectFrom::Counters {
        object: game.object_ref(object).expect("an object in the store"),
        counter_type,
        effect: crate::engine::replacement::CounterEffectKind::Replacement,
    })
}

/// `object`'s ability `number` as the layers give its abilities, 1 for the
/// first, as a scenario's `ability N` names it.
fn id_of_ability(game: &GameState, object: ObjectId, number: usize) -> crate::types::ids::AbilityId {
    crate::oracle::characteristics::get_effective_abilities(game, object)
        .get(number.checked_sub(1).expect("abilities are numbered from 1"))
        .unwrap_or_else(|| panic!("{object} has no ability {number}"))
        .id
}

/// The script's next answer: the modes numbered `places`.
pub fn chooses_modes(answers: &ScriptedDecisionProvider, places: &[u8]) {
    answers.expect_picks(Question::ChooseModes { source: ObjectId::UNASSIGNED, mode_texts: Vec::new() }, vec![DecisionOption::modes(places)]);
}

pub fn modes_numbered(places: &[u8]) -> Vec<ModeIndex> {
    places.iter().map(|&place| ModeIndex::printed(place)).collect()
}

/// The script's next answer: `shares`, the division among what was chosen.
pub fn divides(answers: &ScriptedDecisionProvider, shares: Vec<(DecisionOption, u64)>) {
    answers.expect_allocation(Question::DivideAmongRecipients { source: ObjectId::UNASSIGNED }, shares);
}

pub fn names_of_questions_asked(answers: &ScriptedDecisionProvider) -> Vec<&'static str> {
    answers.questions_asked().iter().map(Question::as_str).collect()
}

/// The mana-ability window's question, for a script to answer; a script
/// matches a question by its kind alone.
pub fn mana_ability_window() -> Question {
    Question::ManaAbilityWindow { paying_for: ObjectId::UNASSIGNED, mana_cost_beyond_pool: ManaCost::zero() }
}

/// The script's next answer: `chosen` as the targets of a spell or ability
/// being put on the stack (CR 601.2c).
pub fn chooses_targets(answers: &ScriptedDecisionProvider, chosen: Vec<DecisionOption>) {
    answers.expect_picks(Question::ChooseTargets { for_stack_object: ObjectId::UNASSIGNED }, chosen);
}

/// The script's next answer: `chosen`, picked without targeting (CR 115.10)
/// as an effect applies or an Aura enters.
pub fn chooses_without_targeting(answers: &ScriptedDecisionProvider, chosen: Vec<DecisionOption>) {
    answers.expect_picks(Question::ChooseWithoutTargeting { source: ObjectId::UNASSIGNED }, chosen);
}
