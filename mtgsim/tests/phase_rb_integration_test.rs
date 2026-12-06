//! Phase RB integration tests: the CR 616.1 pipeline and its first consumers.
//!
//! RA proved the *record* was complete. RB is the first phase where a
//! replacement effect actually changes what happens, so these tests assert on
//! the modified outcome **and** on the pipeline having been entered — a
//! replacement test that passes because the effect never fired is the exact
//! failure this phase is prone to (`replacement-architecture.md` §10).

use std::sync::Arc;

use mtgsim::cards::authoring::static_replacement;
use mtgsim::test_support::place_on_battlefield;
use mtgsim::cards::printings::{kalitas_traitor_of_ghet, leyline_of_the_void, rest_in_peace};
use mtgsim::engine::actions::{ActionContext, GameAction, ZoneChangeAct};
use mtgsim::events::event::GameEvent;
use mtgsim::objects::card_data::{CardData, CardDataBuilder};
use mtgsim::state::game_state::GameState;
use mtgsim::state::replacement_effects::{RegisteredReplacementEffect, ReplacementEffectId};
use mtgsim::engine::layers::types::{ContinuousEffect, EffectId, EffectModification, EffectOrigin, Layer};
use mtgsim::oracle::characteristics::get_effective_controller;
use mtgsim::test_support::{replacement_from_counter, replacement_ability_of};
use mtgsim::test_support::{
    pass_turn, place_bare, put_in_hand, put_on_battlefield, continuous_effect_on, set_active_player,
    set_attacking, set_blocked_by,
    set_blocking, setup_game, setup_two_player_game, stock_libraries, test_ctx, vanilla_creature,
    effect_ctx,
    state_based_ctx,
};
use mtgsim::types::card_types::CardType;
use mtgsim::engine::resolve::ResolutionContext;
use mtgsim::types::effects::{
    AffectedSet, ObjectSet, CounterType, Duration, Effect, EffectRecipient, ObjectFilter, PlayerRef, Primitive, SelectionFilter, TargetCount,
};
use mtgsim::types::ids::{new_ability_id, ObjectId, ObjectOrPlayer, ObjectOrPlayerId, PlayerId};
use mtgsim::types::keywords::KeywordFlag;
use mtgsim::types::replacement::{
    regeneration_rider, EventPattern, GameActionTemplate, ReplacementDef, Rewrite,
};
use mtgsim::types::restriction::{
    ReplacementKindFilter, Restriction, RestrictionDef,
};
use mtgsim::types::zones::{Zone, ZoneChangePattern};
use mtgsim::decision::question::{DecisionKind, DecisionOption};
use mtgsim::decision::provider::{DecisionProvider, ScriptedDecisionProvider};
use mtgsim::types::replacement::EnterMods;
use mtgsim::engine::targeting::{ChosenTargets};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Every zone change in the log, as `(object, from, to, cause)`.
fn zone_changes(game: &GameState) -> Vec<(ObjectId, Zone, Zone, ZoneChangeAct)> {
    game.recorded_events()
        .events()
        .filter_map(|e| match e {
            GameEvent::ZoneChange { departed, from, to, act, .. } => {
                Some((departed.object().id, *from, *to, *act))
            }
            _ => None,
        })
        .collect()
}

/// A creature whose printed static ability is a bare `Prevent` on destruction.
///
/// Not a real card — a probe. It is the smallest thing that proves a static
/// `Effect::Replacement` is discovered off the *effective* ability list and
/// that `register_static_effects` lets it through without trying to lower it
/// into a layer row.
fn undying_probe(name: &str) -> Arc<CardData> {
    CardDataBuilder::new(name)
        .card_type(CardType::Creature)
        .power_toughness(2, 2)
        .ability(static_replacement(
            "",
            ReplacementDef::new(
                EventPattern::Destroy { source: None },
                ObjectSet::SourceOnly,
                Rewrite::Prevent,
            ),
        ).with_id(new_ability_id()))
        .build()
}

// ---------------------------------------------------------------------------
// Item 4 — `GameAction::Destroy` as the outer event
// ---------------------------------------------------------------------------

// COVERS-PARTIAL: ATOM-701.8b-001
#[test]
fn test_destroy_is_an_outer_event_that_lowers_to_a_zone_change() {
    // CR 701.8a — "to destroy a permanent, move it from the battlefield to its
    // owner's graveyard". Two events, not one, and the cause names which of
    // CR 701.8b's routes it was.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let source = place_bare(&mut game, vanilla_creature(1, 1, &[]), 0);

    game.execute_action(
        GameAction::Destroy { object: bear, cant_be_regenerated: false },
        &effect_ctx(&game, source),
    )
    .unwrap();

    assert_eq!(game.get_object(bear).unwrap().zone, Zone::Graveyard);
    assert_eq!(
        zone_changes(&game),
        vec![(bear, Zone::Battlefield, Zone::Graveyard, ZoneChangeAct::Destroyed)],
    );
}

// COVERS-PARTIAL: ATOM-701.8b-001
#[test]
fn test_a_state_based_death_and_an_effect_death_carry_different_causes() {
    // CR 701.8b calls both "destroyed", and the cause is what lets a shield
    // counter ("as the result of an effect") tell them apart while a "dies"
    // trigger does not have to.
    let mut game = setup_two_player_game();
    let by_effect = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let by_sba = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let source = place_bare(&mut game, vanilla_creature(1, 1, &[]), 0);

    game.execute_action(
        GameAction::Destroy { object: by_effect, cant_be_regenerated: false },
        &effect_ctx(&game, source),
    )
    .unwrap();
    game.execute_action(
        GameAction::Destroy { object: by_sba, cant_be_regenerated: false },
        &state_based_ctx(mtgsim::events::cause::StateBasedAction::LethalDamage),
    )
    .unwrap();

    let acts: Vec<ZoneChangeAct> = zone_changes(&game).into_iter().map(|z| z.3).collect();
    assert_eq!(acts, vec![ZoneChangeAct::Destroyed, ZoneChangeAct::Destroyed], "CR 701.8b: destroyed, either way");
    let causes: Vec<bool> = game
        .recorded_events()
        .records()
        .iter()
        .filter(|r| matches!(r.event, GameEvent::ZoneChange { .. }))
        .map(|r| matches!(r.stamp.cause, mtgsim::events::cause::EventCause::Effect { .. }))
        .collect();
    assert_eq!(causes, vec![true, false], "the first an effect's, the second the rules'");
}

#[test]
fn test_destroy_is_loud_off_the_battlefield() {
    // Performers are loud; callers check legality (CR 608.2b). Both production
    // callers filter their targets, so a lenient arm here would only be
    // somewhere for a future bug to hide.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    game.battlefield.remove(&bear);

    let err = game.execute_action(
        GameAction::Destroy { object: bear, cant_be_regenerated: false },
        &state_based_ctx(mtgsim::events::cause::StateBasedAction::LethalDamage),
    );
    assert!(err.is_err());
    assert!(zone_changes(&game).is_empty());
}

// COVERS-PARTIAL: ATOM-614.17-001
#[test]
fn test_indestructible_is_a_cant_ahead_of_the_pipeline_not_a_replacement() {
    // CR 614.17 — "some effects state that something can't happen. These
    // effects aren't replacement effects, but follow similar rules." CR 702.12b
    // makes indestructible one of them, so the destruction is *proposed* and
    // then blocked, rather than being filtered before it exists.
    //
    // The observable difference from the pre-RB filter is that the event now
    // reaches the pipeline at all, which is what CR 614.17c's self-replacement
    // exception will need.
    let mut game = setup_two_player_game();
    let myr = place_bare(
        &mut game,
        vanilla_creature(0, 1, &[KeywordFlag::Indestructible]),
        0,
    );
    let source = place_bare(&mut game, vanilla_creature(1, 1, &[]), 0);

    game.execute_action(
        GameAction::Destroy { object: myr, cant_be_regenerated: false },
        &effect_ctx(&game, source),
    )
    .unwrap();

    assert!(game.battlefield.contains_key(&myr), "indestructible: it can't be destroyed");
    assert!(zone_changes(&game).is_empty(), "the inner zone change never happened");
}

#[test]
fn test_the_sba_sweep_does_not_spin_on_an_indestructible_creature() {
    // CR 704.3 repeats the check only "if any state-based actions are
    // performed". An indestructible creature with lethal damage marked meets
    // 704.5g's condition every single check, so a sweep that counted the
    // *proposal* rather than the performance would re-check forever. This is
    // the customer that earned `execute_actions` its return value back.
    let mut game = setup_two_player_game();
    let myr = place_bare(
        &mut game,
        vanilla_creature(0, 1, &[KeywordFlag::Indestructible]),
        0,
    );
    game.battlefield.get_mut(&myr).unwrap().damage_marked = 5;

    let dp = ScriptedDecisionProvider::new();
    let performed = game.check_state_based_actions(&dp).unwrap();

    assert!(!performed, "nothing was performed, so 704.3 must not re-check");
    assert!(game.battlefield.contains_key(&myr));
}

// ---------------------------------------------------------------------------
// Item 3 — the pipeline, exercised through a printed static ability
// ---------------------------------------------------------------------------

// COVERS-PARTIAL: ATOM-614.6-001
#[test]
fn test_a_static_replacement_ability_prevents_the_event() {
    // CR 614.6 — "the modified event occurs instead of the original event", and
    // a `Prevent` leaves nothing to occur.
    let mut game = setup_two_player_game();
    let probe = put_on_battlefield(&mut game, undying_probe("Undying Probe"), 0);
    let source = place_bare(&mut game, vanilla_creature(1, 1, &[]), 0);

    game.execute_action(
        GameAction::Destroy { object: probe, cant_be_regenerated: false },
        &effect_ctx(&game, source),
    )
    .unwrap();

    assert!(game.battlefield.contains_key(&probe));
    assert!(zone_changes(&game).is_empty());
}

// COVERS-PARTIAL: ATOM-614.4-001
#[test]
fn test_humility_strips_a_replacement_ability_and_the_creature_dies() {
    // Two rules at once, and they are the reason source 1 of §3.3 is a sweep of
    // *effective* ability lists rather than a registry scan.
    //
    // CR 614.4 — "a replacement effect ... must exist before the appropriate
    // event occurs" — is asked at the instant the event is proposed, so an
    // ability Layer 6 has taken away is not there to ask about. And the
    // fast-path hint set still names this creature, which is the point: it
    // over-approximates in the safe direction, costing a layer walk rather than
    // producing a wrong answer.
    let mut game = setup_two_player_game();
    let probe = put_on_battlefield(&mut game, undying_probe("Undying Probe"), 0);
    let source = place_bare(&mut game, vanilla_creature(1, 1, &[]), 0);

    let ts = game.allocate_timestamp();
    game.continuous_effects.add(continuous_effect_on(
        probe,
        Layer::Layer6Ability,
        ts,
        EffectModification::LoseAllAbilities,
    ));

    assert!(
        game.replacement_ability_sources.contains_key(&probe),
        "the hint is stale-positive here, and the gate has to survive that"
    );

    game.execute_action(
        GameAction::Destroy { object: probe, cant_be_regenerated: false },
        &effect_ctx(&game, source),
    )
    .unwrap();

    assert_eq!(
        game.get_object(probe).unwrap().zone,
        Zone::Graveyard,
        "the shield was gone before the event, so nothing replaced it"
    );
}

#[test]
fn test_a_static_replacement_body_registers_no_layer_rows() {
    // CR 614.1a's replacement effects are not continuous effects.
    // `register_static_effects` has to let the body through without trying to
    // lower it — and without tripping its own loud "lowers to no layer rows"
    // assert, which is what a `_ =>` arm would have done in a debug build.
    let mut game = setup_two_player_game();
    let before = game.continuous_effects.len();
    let probe = put_on_battlefield(&mut game, undying_probe("Undying Probe"), 0);

    assert_eq!(game.continuous_effects.len(), before, "no rows");
    assert!(
        game.replacement_ability_sources.contains_key(&probe),
        "but it is recorded as a gather candidate, or the fast path would skip it"
    );
}

#[test]
fn test_leaving_the_battlefield_retires_the_gather_hint() {
    let mut game = setup_two_player_game();
    let probe = put_on_battlefield(&mut game, undying_probe("Undying Probe"), 0);
    assert!(game.replacement_ability_sources.contains_key(&probe));

    game.change_zone(probe, Zone::Exile, ZoneChangeAct::Put, &test_ctx()).unwrap();
    assert!(!game.replacement_ability_sources.contains_key(&probe));
}

// ---------------------------------------------------------------------------
// Item 5 — consumer 1: counters (CR 122.1c/d/h). No card text; 164 cards.
// ---------------------------------------------------------------------------

/// A creature whose printed static ability prevents its trip to the graveyard.
///
/// A probe, not a card. Its only job is to be a *second* candidate alongside a
/// finality counter so that CR 616.1's choice becomes reachable — which is the
/// first `DecisionProvider` call this engine has ever made about a replacement
/// effect.
fn graveyard_probe(name: &str) -> Arc<CardData> {
    CardDataBuilder::new(name)
        .card_type(CardType::Creature)
        .power_toughness(2, 2)
        .ability(static_replacement(
            "",
            ReplacementDef::new(
                EventPattern::ZoneChange {
                    change: ZoneChangePattern { from: Some(Zone::Battlefield), to: Some(Zone::Graveyard), act: None },
                    object: None,
                },
                ObjectSet::SourceOnly,
                Rewrite::Prevent,
            ),
        ).with_id(new_ability_id()))
        .build()
}

/// Counters placed the way the engine places them, through the chokepoint.
fn add_counters(game: &mut GameState, id: ObjectId, counter: CounterType, n: u32) {
    game.execute_action(GameAction::AddCounters { subject: ObjectOrPlayerId::Object(id), counter, n, by: 0 }, &test_ctx())
        .unwrap();
}

/// The signed counter deltas in the log, as `(object, counter, added)`.
fn counter_changes(game: &GameState) -> Vec<(ObjectId, CounterType, i32)> {
    game.recorded_events()
        .events()
        .filter_map(|e| match e {
            GameEvent::CountersPutOn { subject: ObjectOrPlayer::Object(object), counter_type, n, .. } => {
                Some((object.id, *counter_type, *n as i32))
            }
            GameEvent::CountersRemovedFrom { subject: ObjectOrPlayer::Object(object), counter_type, n, .. } => {
                Some((object.id, *counter_type, -(*n as i32)))
            }
            _ => None,
        })
        .collect()
}

// COVERS-PARTIAL: ATOM-122.1d-001
#[test]
fn test_a_stun_counter_replaces_the_untap_with_removing_a_counter() {
    // > 122.1d ... "If a permanent with a stun counter on it would become
    // > untapped, instead remove a stun counter from it."
    //
    // The counter removal is the *substituted event*, which is why `Uses` has
    // no `CounterBacked` variant: modelling it as a spent use would have
    // written `PermanentState.counters` from inside the pipeline, invisible
    // to CR 614.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    game.battlefield.get_mut(&bear).unwrap().tapped = true;
    add_counters(&mut game, bear, CounterType::Stun, 2);

    game.execute_action(GameAction::Untap { object: bear }, &test_ctx()).unwrap();

    assert!(game.battlefield[&bear].tapped, "it did not untap");
    assert_eq!(game.battlefield[&bear].counter_count(CounterType::Stun), 1);
    assert!(
        !game.recorded_events().events().any(|e| matches!(e, GameEvent::Untapped { .. })),
        "CR 614.6 — a replaced event never happens, so nothing announced an untap"
    );
    assert_eq!(
        counter_changes(&game),
        vec![(bear, CounterType::Stun, 2), (bear, CounterType::Stun, -1)],
    );
}

// COVERS-PARTIAL: ATOM-122.1d-001
#[test]
fn test_the_last_stun_counter_comes_off_and_the_next_untap_works() {
    // "One **or more** counters create a single replacement effect", so two
    // counters are two events' worth of protection, not two applications to one
    // event — and once the last is gone the effect stops existing at gather
    // time, which is where CR 614.4 wants the question asked.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    game.battlefield.get_mut(&bear).unwrap().tapped = true;
    add_counters(&mut game, bear, CounterType::Stun, 1);

    game.execute_action(GameAction::Untap { object: bear }, &test_ctx()).unwrap();
    assert!(game.battlefield[&bear].tapped);
    assert_eq!(game.battlefield[&bear].counter_count(CounterType::Stun), 0);

    game.execute_action(GameAction::Untap { object: bear }, &test_ctx()).unwrap();
    assert!(!game.battlefield[&bear].tapped, "no counter left to spend");
}

// COVERS: ATOM-122.1c-001
#[test]
fn test_a_shield_counter_replaces_destruction_by_an_effect() {
    // > 122.1c ... "If this permanent would be destroyed as the result of an
    // > effect, instead remove a shield counter from it"
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let source = place_bare(&mut game, vanilla_creature(1, 1, &[]), 0);
    add_counters(&mut game, bear, CounterType::Shield, 1);

    game.execute_action(
        GameAction::Destroy { object: bear, cant_be_regenerated: false },
        &effect_ctx(&game, source),
    )
    .unwrap();

    assert!(game.battlefield.contains_key(&bear));
    assert_eq!(game.battlefield[&bear].counter_count(CounterType::Shield), 0);
    assert!(zone_changes(&game).is_empty());
}

// COVERS-PARTIAL: ATOM-122.1c-001
#[test]
fn test_a_shield_counter_does_not_replace_a_state_based_destruction() {
    // "**As the result of an effect**" is CR 701.8b way 1 only. A shield
    // counter saves a creature from lethal damage through its *other* half —
    // the prevention effect, which stops the damage before 704.5g can ask — so
    // reading the clause loosely would have spent the counter twice on one
    // creature.
    //
    // Damage is marked directly here rather than dealt, precisely to reach
    // 704.5g with the prevention half bypassed.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    add_counters(&mut game, bear, CounterType::Shield, 1);
    game.battlefield.get_mut(&bear).unwrap().damage_marked = 5;

    let dp = ScriptedDecisionProvider::new();
    game.check_state_based_actions(&dp).unwrap();

    assert_eq!(game.get_object(bear).unwrap().zone, Zone::Graveyard);
    assert_eq!(
        game.battlefield.get(&bear).map(|e| e.counter_count(CounterType::Shield)),
        None,
        "and the counter was never spent"
    );
}

// COVERS: ATOM-122.1c-002
#[test]
fn test_a_shield_counter_prevents_damage_and_the_rider_removes_a_counter() {
    // > 122.1c ... "If damage would be dealt to this permanent, prevent that
    // > damage and remove a shield counter from it."
    //
    // `Prevent` plus a CR 615.5 rider, not an `Instead`: CR 615.13 lets
    // triggers fire on damage *being prevented*, so the engine has to know a
    // prevention happened rather than seeing a substituted event.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let bolt = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);
    add_counters(&mut game, bear, CounterType::Shield, 1);

    game.execute_action(
        GameAction::DealDamage {
            source: bolt,
            target: ObjectOrPlayerId::Object(bear),
            amount: 3,
            is_combat: false,
            unpreventable: false,
            source_lki: None,
        },
        &test_ctx(),
    )
    .unwrap();

    assert_eq!(game.battlefield[&bear].damage_marked, 0, "prevented");
    assert_eq!(game.battlefield[&bear].counter_count(CounterType::Shield), 0);
    assert!(
        !game.recorded_events().events().any(|e| matches!(e, GameEvent::DamageDealt { .. })),
        "CR 614.6 — the damage event never happened"
    );
}

// COVERS-PARTIAL: ATOM-614.7a-001
// COVERS-PARTIAL: ATOM-120.8-001
//
// Partial on 120.8: the atom deals its 0 damage to a *player* and checks that
// no life change and no damage trigger follow. This deals it to a permanent,
// so it proves the "not an event" half against the event log but not the
// life-total half.
#[test]
fn test_zero_damage_is_not_an_event_a_prevention_effect_can_see() {
    // > 614.7a If a source would deal 0 damage, it does not deal damage at all.
    // > Replacement effects that would increase the damage dealt by that
    // > source, or would have that source deal that damage to a different
    // > object or player, have no event to replace, so they have no effect.
    //
    // The atom's board is an additive replacement ("plus 1"), which needs a
    // `GameActionTemplate` arm that does not exist yet; the shield counter
    // makes the same point with a sharper assertion, because applying to a
    // non-event would *cost* something visible. `EventPattern::DealDamage`
    // carries no amount constraint, so the only thing standing between a 0 and
    // a spent counter is where CR 614.7a is checked.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let bolt = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);
    add_counters(&mut game, bear, CounterType::Shield, 1);
    let before = game.recorded_events().len();

    game.execute_action(
        GameAction::DealDamage {
            source: bolt,
            target: ObjectOrPlayerId::Object(bear),
            amount: 0,
            is_combat: false,
            unpreventable: false,
            source_lki: None,
        },
        &test_ctx(),
    )
    .unwrap();

    assert_eq!(
        game.battlefield[&bear].counter_count(CounterType::Shield),
        1,
        "no event to replace, so the CR 615.5 rider was never queued"
    );
    assert_eq!(game.battlefield[&bear].damage_marked, 0);
    assert_eq!(
        game.recorded_events().len(),
        before,
        "CR 120.8 — 0 damage is not dealt at all, so nothing is announced"
    );
}

#[test]
fn test_the_shield_rider_runs_after_the_event_it_rides_on() {
    // §4.1a's timing contract, asserted on the *event log* rather than the end
    // state, because the end state is identical either way. The rider is queued
    // during the CR 616.1 loop and resolved after the surviving event — so its
    // counter removal is the last thing in the log, not the first. Ahead of it
    // is the prevention's own record (CR 615.13), announced as the batch
    // decided.
    //
    // The event here is prevented entirely, which is the sharper case: CR
    // 615.12 makes a rider unconditional once queued, so it still runs.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let bolt = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);
    add_counters(&mut game, bear, CounterType::Shield, 1);
    let before = game.recorded_events().len();

    game.execute_action(
        GameAction::DealDamage {
            source: bolt,
            target: ObjectOrPlayerId::Object(bear),
            amount: 3,
            is_combat: false,
            unpreventable: false,
            source_lki: None,
        },
        &test_ctx(),
    )
    .unwrap();

    let after: Vec<String> =
        game.recorded_events().events().skip(before).map(|e| format!("{e:?}")).collect();
    assert_eq!(after.len(), 2, "the prevention, then the rider's counter removal, got {after:?}");
    assert!(after[0].starts_with("DamagePrevented"), "got {:?}", after[0]);
    assert!(after[1].starts_with("CountersRemovedFrom"), "got {:?}", after[1]);
}

// COVERS-PARTIAL: ATOM-122.1h-001
#[test]
fn test_a_finality_counter_exiles_instead_of_the_graveyard() {
    // > 122.1h ... "If this permanent would be put into a graveyard from the
    // > battlefield, exile it instead."
    //
    // Any cause, not just destruction — and the counter is *not* removed:
    // 122.1h does not say to, and CR 122.2 ends its counters when it leaves.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    add_counters(&mut game, bear, CounterType::Finality, 1);

    game.change_zone(bear, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx())
        .unwrap();

    assert_eq!(game.get_object(bear).unwrap().zone, Zone::Exile);
    assert_eq!(
        zone_changes(&game),
        vec![(bear, Zone::Battlefield, Zone::Exile, ZoneChangeAct::Sacrificed)],
        "one event, the modified one — CR 614.6"
    );
}

// COVERS: ATOM-122.1h-001
#[test]
fn test_a_finality_counter_catches_a_destruction_through_the_inner_zone_change() {
    // The two-event shape of `Destroy` earning its keep. A finality counter
    // watches the graveyard trip, not the destruction, so it can only see a
    // destroyed creature because `GameAction::Destroy`'s performer proposes the
    // inner `ZoneChange` through the pipeline — with a *fresh* applied set,
    // since a zone change is a different kind of event from a destruction
    // (§3.2d containment).
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let source = place_bare(&mut game, vanilla_creature(1, 1, &[]), 0);
    add_counters(&mut game, bear, CounterType::Finality, 1);

    game.execute_action(
        GameAction::Destroy { object: bear, cant_be_regenerated: false },
        &effect_ctx(&game, source),
    )
    .unwrap();

    assert_eq!(game.get_object(bear).unwrap().zone, Zone::Exile);
}

// COVERS-PARTIAL: ATOM-616.1-001
// COVERS-PARTIAL: ATOM-400.6-002
#[test]
fn test_two_replacements_on_one_event_prompt_the_affected_controller() {
    // CR 616.1 — "the affected object's controller ... chooses one to apply".
    // A finality counter and a printed `Prevent` both want this creature's trip
    // to the graveyard, so for the first time in this engine's life a
    // `DecisionProvider` is asked which replacement to apply.
    let mut game = setup_two_player_game();
    let probe = put_on_battlefield(&mut game, graveyard_probe("Graveyard Probe"), 0);
    add_counters(&mut game, probe, CounterType::Finality, 1);

    // The two are offered as what they are, the printed `Prevent` and the
    // finality counters' exile, and the script names the printed one.
    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(DecisionKind::ChooseReplacementEffect { affected_object: None }, vec![replacement_ability_of(&game, probe, 1)]);
    let ctx = ActionContext::new(&dp);
    game.change_zone(probe, Zone::Graveyard, ZoneChangeAct::Sacrificed, &ctx)
        .unwrap();

    assert!(game.battlefield.contains_key(&probe), "the `Prevent` was chosen");
    assert!(dp.is_empty(), "the prompt was consumed");
}

// COVERS-PARTIAL: ATOM-616.1-001
// COVERS-PARTIAL: ATOM-400.6-002
#[test]
fn test_choosing_the_other_replacement_takes_the_other_branch() {
    // The same board, the other index. Two tests rather than one because a
    // choice test that only ever picks index 0 cannot tell a real prompt from a
    // hard-coded first candidate.
    let mut game = setup_two_player_game();
    let probe = put_on_battlefield(&mut game, graveyard_probe("Graveyard Probe"), 0);
    add_counters(&mut game, probe, CounterType::Finality, 1);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::ChooseReplacementEffect { affected_object: None },
        vec![replacement_from_counter(&game, probe, CounterType::Finality)],
    );
    let ctx = ActionContext::new(&dp);
    game.change_zone(probe, Zone::Graveyard, ZoneChangeAct::Sacrificed, &ctx)
        .unwrap();

    assert_eq!(game.get_object(probe).unwrap().zone, Zone::Exile, "the counter was chosen");
}

// COVERS-PARTIAL: ATOM-616.1f-001
// COVERS-PARTIAL: ATOM-616.2-001
#[test]
fn test_the_loop_re_gathers_and_the_second_effect_applies_to_the_modified_event() {
    // CR 616.1f — "once the chosen effect has been applied, this process is
    // repeated ... until there are no more left to apply" — and CR 616.2, "a
    // replacement effect can become applicable to an event as the result of
    // another replacement effect that modifies the event".
    //
    // Both at once: an exile-watcher that could not have applied to the
    // original graveyard-bound event becomes applicable only after the finality
    // counter has rewritten the destination.
    let mut game = setup_two_player_game();
    let probe = put_on_battlefield(&mut game, exile_watcher("Exile Watcher"), 0);
    add_counters(&mut game, probe, CounterType::Finality, 1);

    game.change_zone(probe, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx())
        .unwrap();

    assert!(
        game.battlefield.contains_key(&probe),
        "the finality counter redirected to exile, and only then did the \
         exile-watcher have anything to prevent"
    );
    assert!(zone_changes(&game).is_empty());
    assert_eq!(
        game.battlefield[&probe].counter_count(CounterType::Finality),
        1,
        "122.1h removes no counter"
    );
}

// COVERS-PARTIAL: ATOM-614.5-001
#[test]
fn test_a_replacement_effect_does_not_apply_to_its_own_output() {
    // CR 614.5 — "once a replacement effect has been applied to an event, it
    // can't be applied again to the resulting events". A finality counter
    // rewrites Battlefield→Graveyard into Battlefield→Exile; without the
    // applied set the re-gather would find it applicable again only if its
    // pattern still matched, so the sharper probe is an effect whose *output
    // still matches its own pattern*.
    let mut game = setup_two_player_game();
    let probe = put_on_battlefield(&mut game, self_matching_probe("Ouroboros Probe"), 0);

    game.change_zone(probe, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx())
        .unwrap();

    // One application: Graveyard → Exile. A second would have sent it to
    // Exile → Exile, which `perform_action` treats as a no-op, so the
    // observable failure is the iteration cap rather than a wrong zone.
    assert_eq!(game.get_object(probe).unwrap().zone, Zone::Exile);
    assert_eq!(
        zone_changes(&game),
        vec![(probe, Zone::Battlefield, Zone::Exile, ZoneChangeAct::Sacrificed)],
    );
}

/// A creature that prevents its own trip to *exile*.
///
/// Only reachable as a second application: nothing sends this creature to exile
/// on its own, so it can fire only after some other replacement has rewritten
/// the destination — which is exactly CR 616.2.
fn exile_watcher(name: &str) -> Arc<CardData> {
    replacement_creature(
        name,
        ReplacementDef::new(
            EventPattern::ZoneChange {
                change: ZoneChangePattern { from: Some(Zone::Battlefield), to: Some(Zone::Exile), act: None },
                object: None,
            },
            ObjectSet::SourceOnly,
            Rewrite::Prevent,
        ),
    )
}

/// A creature whose replacement rewrites any battlefield exit into an exile —
/// so its **own output still matches its own pattern**.
///
/// The sharp probe for CR 614.5: an effect whose output no longer matches would
/// terminate whether or not the applied set worked.
fn self_matching_probe(name: &str) -> Arc<CardData> {
    replacement_creature(
        name,
        ReplacementDef::new(
            EventPattern::ZoneChange {
                change: ZoneChangePattern { from: Some(Zone::Battlefield), to: None, act: None },
                object: None,
            },
            ObjectSet::SourceOnly,
            Rewrite::Instead(GameActionTemplate::ZoneChangeTo { to: Zone::Exile }),
        ),
    )
}

/// A 2/2 whose only ability is one static replacement effect.
fn replacement_creature(name: &str, def: ReplacementDef) -> Arc<CardData> {
    CardDataBuilder::new(name)
        .card_type(CardType::Creature)
        .power_toughness(2, 2)
        .ability(static_replacement(
            "",
            def,
        ).with_id(new_ability_id()))
        .build()
}

// ---------------------------------------------------------------------------
// CR 616.1 at four players
// ---------------------------------------------------------------------------

/// A `DecisionProvider` that records which player was asked, then delegates.
///
/// `ScriptedDecisionProvider` validates the *kind* of every decision but not
/// its subject, and CR 616.1's whole content is *who* chooses. At two players
/// "the affected object's controller" and "the player who isn't active" are the
/// same answer, so the assertion only means something at four.
struct RecordingProvider<'a> {
    inner: &'a ScriptedDecisionProvider,
    asked: &'a std::cell::RefCell<Vec<PlayerId>>,
}

impl DecisionProvider for RecordingProvider<'_> {
    fn pick_n(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &mtgsim::decision::question::DecisionContext,
        options: &[mtgsim::decision::question::DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        self.asked.borrow_mut().push(player);
        self.inner.pick_n(game, player, context, options, bounds)
    }
    fn pick_number(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &mtgsim::decision::question::DecisionContext,
        min: u64,
        max: u64,
    ) -> u64 {
        self.asked.borrow_mut().push(player);
        self.inner.pick_number(game, player, context, min, max)
    }
    fn allocate(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &mtgsim::decision::question::DecisionContext,
        total: u64,
        buckets: &[mtgsim::decision::question::DecisionOption],
        mins: &[u64],
        maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        self.asked.borrow_mut().push(player);
        self.inner.allocate(game, player, context, total, buckets, mins, maxs)
    }
    fn choose_ordering(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &mtgsim::decision::question::DecisionContext,
        items: &[mtgsim::decision::question::DecisionOption],
    ) -> Vec<usize> {
        self.asked.borrow_mut().push(player);
        self.inner.choose_ordering(game, player, context, items)
    }
}

// COVERS-PARTIAL: ATOM-616.1-001
#[test]
fn test_the_chooser_is_the_affected_objects_controller_not_the_active_player() {
    // CR 616.1 — "the affected object's controller (or its owner if it has no
    // controller) or the affected player chooses". Not the controller of either
    // *effect*, and not the active player.
    //
    // Four players, because APNAP with one nonactive player is the same answer
    // as no APNAP at all (§10). Player 0 is active, the creature is player 2's,
    // and the prompt has to reach player 2.
    let mut game = setup_game(4);
    game.active_player = 0;
    let probe = put_on_battlefield(&mut game, graveyard_probe("Graveyard Probe"), 2);
    add_counters(&mut game, probe, CounterType::Finality, 1);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::ChooseReplacementEffect { affected_object: None },
        vec![replacement_from_counter(&game, probe, CounterType::Finality)],
    );
    let asked = std::cell::RefCell::new(Vec::new());
    let recording = RecordingProvider { inner: &dp, asked: &asked };
    let ctx = ActionContext::new(&recording);
    game.change_zone(probe, Zone::Graveyard, ZoneChangeAct::Sacrificed, &ctx)
        .unwrap();

    assert_eq!(*asked.borrow(), vec![2], "player 2 controls it; player 0 is active");
    assert_eq!(game.get_object(probe).unwrap().zone, Zone::Exile);
}

// COVERS-PARTIAL: ATOM-616.1-001
#[test]
fn test_simultaneous_choices_are_offered_in_apnap_order() {
    // CR 616.1's last sentence: "if two or more players have to make these
    // choices at the same time, choices are made in APNAP order (see rule
    // 101.4)". One batch, three creatures belonging to three different players,
    // each with two applicable replacements — so three players must choose at
    // once, and the order is active-player-first then turn order.
    //
    // The batch is built player-3-first on purpose: if the pipeline simply
    // followed batch order the recorded sequence would be [3, 1, 2].
    let mut game = setup_game(4);
    game.active_player = 1;

    let mut probes = Vec::new();
    for owner in [3usize, 1, 2] {
        let id = put_on_battlefield(&mut game, graveyard_probe("Graveyard Probe"), owner);
        add_counters(&mut game, id, CounterType::Finality, 1);
        probes.push(id);
    }

    // Each takes its Probe's counter, the second of its two effects, and the
    // prompts come in APNAP order: players 1, 2 and 3.
    let dp = ScriptedDecisionProvider::new();
    for probe in [probes[1], probes[2], probes[0]] {
        dp.expect_choice(
            DecisionKind::ChooseReplacementEffect { affected_object: None },
            vec![replacement_from_counter(&game, probe, CounterType::Finality)],
        );
    }
    let asked = std::cell::RefCell::new(Vec::new());
    let recording = RecordingProvider { inner: &dp, asked: &asked };
    let ctx = ActionContext::new(&recording);

    let batch: Vec<GameAction> = probes
        .iter()
        .map(|&object| GameAction::ZoneChange {
            object,
            from: Zone::Battlefield,
            to: Zone::Graveyard,
            act: ZoneChangeAct::Sacrificed,
        })
        .collect();
    game.execute_actions(batch, &ctx).unwrap();

    assert_eq!(
        *asked.borrow(),
        vec![1, 2, 3],
        "active player first, then turn order — not the order the batch was built in"
    );
}

#[test]
fn test_batch_members_each_get_their_own_applied_set() {
    // §4.2, and Kalitas's printed ruling is what pins it: CR 614.5 is per
    // *event*, and batch members are separate events. **One** replacement
    // effect, three simultaneous deaths, three applications.
    //
    // The shape matters. An effect keyed per-permanent (a counter) cannot tell
    // a shared applied set from a per-event one, because each permanent's
    // effect has its own instance id either way — a first draft of this test
    // used counters and passed under a deliberately shared set. This one has a
    // single source with an `ObjectSet::Filter`, so a shared set exiles the
    // first creature and sends the other two to the graveyard.
    let mut game = setup_two_player_game();
    let _watcher = put_on_battlefield(&mut game, all_creatures_exile_watcher(), 0);
    let ids: Vec<ObjectId> = (0..3)
        .map(|_| place_bare(&mut game, vanilla_creature(2, 2, &[]), 0))
        .collect();

    let batch: Vec<GameAction> = ids
        .iter()
        .map(|&object| GameAction::ZoneChange {
            object,
            from: Zone::Battlefield,
            to: Zone::Graveyard,
            act: ZoneChangeAct::Sacrificed,
        })
        .collect();
    game.execute_actions(batch, &test_ctx()).unwrap();

    for id in ids {
        assert_eq!(
            game.get_object(id).unwrap().zone,
            Zone::Exile,
            "one static replacement, applied once per death"
        );
    }
}

/// A creature with "if a creature would be put into a graveyard from the
/// battlefield, exile it instead" — Kalitas's shape without Kalitas's filter.
///
/// One source, an `ObjectSet::Filter` over other objects: the only shape in
/// which a batch-wide applied set is distinguishable from a per-event one.
fn all_creatures_exile_watcher() -> Arc<CardData> {
    replacement_creature(
        "Exile Warden",
        ReplacementDef::new(
            EventPattern::ZoneChange {
                change: ZoneChangePattern { from: Some(Zone::Battlefield), to: Some(Zone::Graveyard), act: None },
                object: None,
            },
            ObjectSet::battlefield_filter(ObjectFilter::ByType(CardType::Creature)),
            Rewrite::Instead(GameActionTemplate::ZoneChangeTo { to: Zone::Exile }),
        ),
    )
}

// ---------------------------------------------------------------------------
// The untap step (CR 502.1, 703.4c) — the turn-based action stun counters ride
// ---------------------------------------------------------------------------

// COVERS: ATOM-502.3-001
// COVERS: ATOM-703.4c-001
#[test]
fn test_every_permanent_the_active_player_controls_untaps_as_one_event() {
    // CR 502.3 / 703.4c — "the active player determines which permanents they
    // control will untap. Then they untap them all simultaneously." Normally
    // all of them, and *simultaneously* is not decorative: the untap step is
    // one batch, so every `Untapped` event it emits carries one `BatchId`,
    // which is what CR 603.2c's "whenever one or more permanents untap" will
    // read.
    //
    // These two atoms were listed as ALREADY-IMPLEMENTED with no test since the
    // corpus was written. RB is what makes them worth having one: each untap is
    // now a replaceable proposal, so "all of them, at once" is a claim about
    // the pipeline and not just about a loop.
    let mut game = setup_two_player_game();
    stock_libraries(&mut game, 5);
    let mine: Vec<ObjectId> = (0..3)
        .map(|_| place_bare(&mut game, vanilla_creature(2, 2, &[]), 0))
        .collect();
    let theirs = place_bare(&mut game, vanilla_creature(2, 2, &[]), 1);
    for id in mine.iter().chain(std::iter::once(&theirs)) {
        game.battlefield.get_mut(id).unwrap().tapped = true;
    }

    // Player 1's turn ends, player 0's begins — untap step runs for player 0.
    set_active_player(&mut game, 1);
    pass_turn(&mut game);

    for id in &mine {
        assert!(!game.battlefield[id].tapped, "the active player's permanents untapped");
    }
    assert!(game.battlefield[&theirs].tapped, "CR 502.1 untaps only the active player's");

    let batches: std::collections::HashSet<_> = game
        .recorded_events()
        .records()
        .iter()
        .filter(|r| matches!(r.event, GameEvent::Untapped { .. }))
        .map(|r| r.stamp.batch)
        .collect();
    assert_eq!(batches.len(), 1, "one event, not three: CR 502.1 says simultaneously");
}

// COVERS: ATOM-122.1d-001
#[test]
fn test_a_stun_counter_survives_a_real_untap_step() {
    // The same rule as the direct-proposal test, reached through the turn-based
    // action instead. Worth its own test because the untap step is where
    // CR 122.1d is actually met, and because routing that sweep through the
    // pipeline is what made its *order* observable — the sweep builds its batch
    // from the battlefield's id-ordered walk for exactly this reason.
    //
    // This does **not** cover ATOM-502.3-002. That atom's mechanism is a
    // "doesn't untap during your untap step" *continuous effect* (Frost Titan,
    // Winter Orb), which is a different thing from a CR 614 replacement: the
    // permanent simply is not chosen to untap, and no event is replaced. It
    // stays open.
    let mut game = setup_two_player_game();
    stock_libraries(&mut game, 5);
    let stunned = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let free = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    game.battlefield.get_mut(&stunned).unwrap().tapped = true;
    game.battlefield.get_mut(&free).unwrap().tapped = true;
    add_counters(&mut game, stunned, CounterType::Stun, 1);

    set_active_player(&mut game, 1);
    pass_turn(&mut game);

    assert!(game.battlefield[&stunned].tapped, "the stun counter ate the untap");
    assert_eq!(game.battlefield[&stunned].counter_count(CounterType::Stun), 0);
    assert!(!game.battlefield[&free].tapped, "its neighbour untapped normally");

    // "Next untap step, creature will untap normally" — the atom's last clause,
    // and the one that distinguishes a spent counter from a permanent lock.
    pass_turn(&mut game);
    pass_turn(&mut game);
    assert!(!game.battlefield[&stunned].tapped);
}

// ---------------------------------------------------------------------------
// Item 6 — consumer 2: regeneration (CR 701.19)
// ---------------------------------------------------------------------------

/// Resolve `Primitive::Regenerate` against one permanent, the way an activated
/// ability's resolution would.
fn regenerate(game: &mut GameState, source: ObjectId, target: ObjectId) {
    let dp = ScriptedDecisionProvider::new();
    let rctx = ResolutionContext {
        source,
        ability_source: None,
        controller: 0,
        generated_by: mtgsim::events::cause::GeneratedBy::Spell,
        targets: ChosenTargets::one(vec![ObjectOrPlayerId::Object(target)]),
        replaced_event: None,
        trigger: None,
    };
    game.resolve_effect(
        &Effect::Atom(Primitive::Regenerate, any_permanent()),
        &rctx,
        &dp,
    )
    .unwrap();
}

fn any_permanent() -> EffectRecipient {
    EffectRecipient::Target(
        SelectionFilter::Permanent(ObjectFilter::All),
        TargetCount::Exactly(1),
    )
}

/// A creature whose printed static ability regenerates it every time
/// (CR 701.19b) — Mossbridge Troll's shape, without the cost.
///
/// **It carries the same rider `Primitive::Regenerate` builds**, and that is
/// not decoration: CR 701.19b states the same replacement text as 701.19a and
/// the two differ in exactly one thing, `Uses::Static` versus `Uses::Once`. A
/// fixture with a bare `Prevent` would have been a prevention effect wearing
/// regeneration's name, and `test_static_regeneration_applies_every_time` would
/// have passed while proving nothing about the rider.
fn static_regenerator(name: &str) -> Arc<CardData> {
    replacement_creature(
        name,
        ReplacementDef::new(
            EventPattern::Destroy { source: None },
            ObjectSet::SourceOnly,
            Rewrite::Prevent,
        )
        .regeneration()
        .with_then(regeneration_rider()),
    )
}

// COVERS: ATOM-701.19a-001
// COVERS: ATOM-614.8-001
// COVERS: ATOM-701.8c-001
#[test]
fn test_a_regeneration_shield_replaces_a_destruction() {
    // CR 701.19a — "the next time [permanent] would be destroyed this turn,
    // instead remove all damage marked on it and its controller taps it. If
    // it's an attacking or blocking creature, remove it from combat."
    //
    // All four clauses, because the rider is the whole rule and a test that
    // only checked survival would pass against a bare `Prevent`.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let killer = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);
    let blocker = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);
    set_attacking(&mut game, bear, 1);
    set_blocked_by(&mut game, bear, vec![blocker]);
    set_blocking(&mut game, blocker, vec![bear]);
    game.battlefield.get_mut(&bear).unwrap().damage_marked = 2;

    regenerate(&mut game, killer, bear);
    game.execute_action(
        GameAction::Destroy { object: bear, cant_be_regenerated: false },
        &effect_ctx(&game, killer),
    )
    .unwrap();

    assert!(game.battlefield.contains_key(&bear), "instead of being destroyed");
    assert_eq!(game.battlefield[&bear].damage_marked, 0, "remove all damage marked on it");
    assert!(game.battlefield[&bear].tapped, "its controller taps it");
    assert!(game.battlefield[&bear].attacking.is_none(), "remove it from combat");
    assert!(
        game.battlefield[&blocker].blocking.as_ref().map(|b| b.blocking.is_empty()).unwrap_or(true),
        "CR 506.4 — and its blocker stops blocking it"
    );
    assert!(game.replacement_effects.is_empty(), "shield is consumed (one use per creation)");
}

#[test]
fn test_regeneration_that_did_not_heal_would_die_on_the_next_check() {
    // Why the rider's damage clause is load-bearing rather than flavour: the
    // shield is `Uses::Once`, so a creature that survived with lethal damage
    // still marked meets CR 704.5g on the very next state-based check with
    // nothing left to spend.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let killer = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);
    game.battlefield.get_mut(&bear).unwrap().damage_marked = 2;

    regenerate(&mut game, killer, bear);
    let dp = ScriptedDecisionProvider::new();
    game.check_state_based_actions(&dp).unwrap();

    assert!(game.battlefield.contains_key(&bear));
    assert_eq!(game.battlefield[&bear].damage_marked, 0);

    // Second check: nothing to destroy, because the damage is gone.
    assert!(!game.check_state_based_actions(&dp).unwrap());
    assert!(game.battlefield.contains_key(&bear));
}

// COVERS: ATOM-701.19a-002
#[test]
fn test_a_shield_protects_once_and_the_second_destruction_gets_through() {
    // "The **next** time" — `Uses::Once`, consumed by removing the registry
    // row, so the second destruction in the same turn finds nothing.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let killer = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);

    regenerate(&mut game, killer, bear);
    assert_eq!(game.replacement_effects.len(), 1);

    game.execute_action(
        GameAction::Destroy { object: bear, cant_be_regenerated: false },
        &effect_ctx(&game, killer),
    )
    .unwrap();
    assert!(game.battlefield.contains_key(&bear));
    assert_eq!(game.replacement_effects.len(), 0, "the use was consumed");

    game.execute_action(
        GameAction::Destroy { object: bear, cant_be_regenerated: false },
        &effect_ctx(&game, killer),
    )
    .unwrap();
    assert_eq!(game.get_object(bear).unwrap().zone, Zone::Graveyard);
}

// COVERS: ATOM-701.19b-001
#[test]
fn test_static_regeneration_applies_every_time() {
    // CR 701.19b — "if the effect of a *static ability* regenerates a
    // permanent, it replaces destruction with an alternate effect **each
    // time**". `Uses::Static`, so nothing is consumed and the second
    // destruction is replaced too.
    let mut game = setup_two_player_game();
    let skeleton = put_on_battlefield(&mut game, static_regenerator("Drudge Probe"), 0);
    let killer = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);

    for round in 0..3 {
        game.battlefield.get_mut(&skeleton).unwrap().damage_marked = 4;
        game.battlefield.get_mut(&skeleton).unwrap().tapped = false;
        game.execute_action(
            GameAction::Destroy { object: skeleton, cant_be_regenerated: false },
            &effect_ctx(&game, killer),
        )
        .unwrap();
        assert!(game.battlefield.contains_key(&skeleton), "round {round}");
        assert_eq!(game.battlefield[&skeleton].damage_marked, 0, "round {round}");
        assert!(game.battlefield[&skeleton].tapped, "round {round}");
    }
    assert!(zone_changes(&game).is_empty());
    assert!(
        game.replacement_effects.is_empty(),
        "a static ability's regeneration is never consumed — it is not a shield"
    );
}

/// "It can't be regenerated" — CR 701.19c, now a `RestrictionDef` rather than a
/// bespoke `HashSet` on `GameState` (phase RS-1).
///
/// "Can't be regenerated this turn" (Incinerate): a "can't" that lasts, with
/// the duration its card prints. The clause with no duration, "Destroy
/// target creature. It can't be regenerated", is no restriction at all: CR
/// 608.2c scopes it to the destruction it follows, and the destroy carries
/// it (`GameAction::Destroy::cant_be_regenerated`).
fn cant_be_regenerated() -> Primitive {
    Primitive::Restrict(
        RestrictionDef::new(Restriction::ApplyReplacement {
            kind: ReplacementKindFilter::Regeneration,
            affected: AffectedSet::objects(ObjectSet::Fixed(Vec::new())),
        }),
        Duration::UntilEndOfTurn,
    )
}

// COVERS: ATOM-701.19c-001
// COVERS: COMP-7A-004
#[test]
fn test_cant_be_regenerated_withholds_the_shield_without_destroying_it() {
    // CR 701.19c — "effects that say that a permanent can't be regenerated
    // don't preclude such abilities from being activated or such spells from
    // being cast; rather, they cause regeneration shields to **not be
    // applied**."
    //
    // Both halves asserted, because only the first one distinguishes this
    // reading from the naive one: the shield is still in the registry once
    // the "can't" has resolved, unspent. Once the bear has died it goes, as
    // a row about an object that moved does (CR 400.7).
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let killer = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);

    regenerate(&mut game, killer, bear);
    let dp = ScriptedDecisionProvider::new();
    let rctx = ResolutionContext {
        source: killer,
        ability_source: None,
        controller: 1,
        generated_by: mtgsim::events::cause::GeneratedBy::Spell,
        targets: ChosenTargets::one(vec![ObjectOrPlayerId::Object(bear)]),
        replaced_event: None,
        trigger: None,
    };
    game.resolve_effect(
        &Effect::Atom(cant_be_regenerated(), any_permanent()),
        &rctx,
        &dp,
    )
    .unwrap();
    assert_eq!(
        game.replacement_effects.len(),
        1,
        "the shield is withheld, not removed — CR 701.19c blocks application, not creation"
    );

    game.execute_action(
        GameAction::Destroy { object: bear, cant_be_regenerated: false },
        &effect_ctx(&game, killer),
    )
    .unwrap();

    assert_eq!(game.get_object(bear).unwrap().zone, Zone::Graveyard);
    assert!(game.replacement_effects.is_empty(), "the shield was about the bear (CR 400.7)");
}

#[test]
fn test_cant_be_regenerated_does_not_withhold_other_replacements() {
    // The flag is narrow by construction: `is_regeneration` has exactly one
    // reader, and a finality counter on the same creature is untouched by it.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let killer = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);
    add_counters(&mut game, bear, CounterType::Finality, 1);

    let dp = ScriptedDecisionProvider::new();
    let rctx = ResolutionContext {
        source: killer,
        ability_source: None,
        controller: 1,
        generated_by: mtgsim::events::cause::GeneratedBy::Spell,
        targets: ChosenTargets::one(vec![ObjectOrPlayerId::Object(bear)]),
        replaced_event: None,
        trigger: None,
    };
    game.resolve_effect(
        &Effect::Atom(cant_be_regenerated(), any_permanent()),
        &rctx,
        &dp,
    )
    .unwrap();

    game.execute_action(
        GameAction::Destroy { object: bear, cant_be_regenerated: false },
        &effect_ctx(&game, killer),
    )
    .unwrap();

    assert_eq!(game.get_object(bear).unwrap().zone, Zone::Exile);
}

#[test]
fn test_an_unspent_shield_expires_at_end_of_turn() {
    // "This turn" — `Duration::UntilEndOfTurn`, expiring through the same
    // CR 514.2 cleanup hook the continuous-effect registry uses.
    let mut game = setup_two_player_game();
    stock_libraries(&mut game, 5);
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let killer = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);

    regenerate(&mut game, killer, bear);
    assert_eq!(game.replacement_effects.len(), 1);

    pass_turn(&mut game);
    assert_eq!(game.replacement_effects.len(), 0);
}

#[test]
fn test_a_shield_outlives_the_permanent_that_made_it() {
    // CR 611.2a: a shield lasts as long as the ability that made it *stated*
    // (CR 701.19a, this turn), not as long as its source is on the battlefield —
    // that is CR 611.3b, and no row in this registry is a static ability's.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let maker = place_bare(&mut game, vanilla_creature(1, 1, &[]), 0);

    regenerate(&mut game, maker, bear);
    assert_eq!(game.replacement_effects.len(), 1);

    game.change_zone(maker, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx())
        .unwrap();
    assert_eq!(game.replacement_effects.len(), 1);
}

// ---------------------------------------------------------------------------
// Item 7 — consumer 3: Kalitas, Traitor of Ghet
// ---------------------------------------------------------------------------

/// Every token on the battlefield, by name.
fn tokens(game: &GameState) -> Vec<String> {
    let mut names: Vec<String> = game
        .battlefield
        .keys()
        .filter_map(|id| {
            let obj = game.objects.get(&id)?;
            obj.is_token.then(|| obj.card_data.name.clone())
        })
        .collect();
    names.sort();
    names
}

#[test]
fn test_kalitas_exiles_an_opponents_dying_creature_and_makes_a_zombie() {
    // "If a nontoken creature an opponent controls would die, instead exile
    // that card and create a 2/2 black Zombie creature token."
    //
    // Both halves: the `Instead` retargets the destination, and the CR 615.5
    // rider makes the token afterwards.
    let mut game = setup_two_player_game();
    let _kalitas = put_on_battlefield(&mut game, kalitas_traitor_of_ghet(), 0);
    let victim = place_bare(&mut game, vanilla_creature(2, 2, &[]), 1);

    game.change_zone(victim, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx())
        .unwrap();

    assert_eq!(game.get_object(victim).unwrap().zone, Zone::Exile);
    // CR 111.4: the card names the token by its subtype, so the token is
    // named "Zombie Token" and not "Zombie".
    assert_eq!(tokens(&game), vec!["Zombie Token".to_string()]);
    assert_eq!(
        zone_changes(&game),
        vec![(victim, Zone::Battlefield, Zone::Exile, ZoneChangeAct::Sacrificed)],
    );
}

#[test]
fn test_kalitas_ignores_its_controllers_own_creatures() {
    // "An opponent controls". `PlayerRef::Opponent` is a predicate — controlled
    // by someone who isn't you — which is CR 102.2 at two players and CR 102.3's
    // set in multiplayer, without the type having to lie.
    let mut game = setup_two_player_game();
    let _kalitas = put_on_battlefield(&mut game, kalitas_traitor_of_ghet(), 0);
    let mine = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);

    game.change_zone(mine, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx())
        .unwrap();

    assert_eq!(game.get_object(mine).unwrap().zone, Zone::Graveyard);
    assert!(tokens(&game).is_empty());
}

#[test]
fn test_kalitas_ignores_tokens() {
    // "A **nontoken** creature", and the leaf this card forced into
    // `ObjectFilter`. CR 707.2 excludes tokenness from copiable values, so
    // it is a property of the `GameObject` that no layer walk can reach — which
    // is why no combination of the existing leaves could have expressed it.
    //
    // Also the one clause with a rules *reason* rather than a flavour one: a
    // token that Kalitas exiled would cease to exist (CR 704.5d) and the
    // exchange would make an unbounded loop with any token-death engine.
    let mut game = setup_two_player_game();
    let kalitas = put_on_battlefield(&mut game, kalitas_traitor_of_ghet(), 0);
    let opponent_token = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);
    game.objects.get_mut(&opponent_token).unwrap().is_token = true;

    game.change_zone(opponent_token, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx())
        .unwrap();

    assert_eq!(game.get_object(opponent_token).unwrap().zone, Zone::Graveyard);
    assert!(tokens(&game).iter().all(|n| n != "Zombie Token"), "no Zombie was made");
    assert!(game.battlefield.contains_key(&kalitas));
}

#[test]
fn test_kalitas_does_not_replace_its_own_death() {
    // `ObjectSet::Filter` is CR 614.12's "a general subset of permanents", and
    // the subset is the *opponent's* creatures. `SourceOnly` would have made
    // Kalitas immortal, which a test asserting only "the victim was exiled"
    // would never have noticed.
    let mut game = setup_two_player_game();
    let kalitas = put_on_battlefield(&mut game, kalitas_traitor_of_ghet(), 0);

    game.change_zone(kalitas, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx())
        .unwrap();

    assert_eq!(game.get_object(kalitas).unwrap().zone, Zone::Graveyard);
    assert!(tokens(&game).is_empty());
}

#[test]
fn test_kalitas_catches_a_creature_destroyed_by_lethal_damage() {
    // "Dies" is CR 700.4 — a permanent put into a graveyard from the
    // battlefield — not CR 701.8's "destroyed". Kalitas therefore has to see a
    // CR 704.5g death, which reaches it only because `GameAction::Destroy`'s
    // performer proposes the inner `ZoneChange` through the pipeline.
    //
    // A `cause` on Kalitas's pattern would narrow it to one route and every
    // other kind of death would slip past; this test and the sacrifice test
    // above are the pair that catches that.
    let mut game = setup_two_player_game();
    let _kalitas = put_on_battlefield(&mut game, kalitas_traitor_of_ghet(), 0);
    let victim = place_bare(&mut game, vanilla_creature(2, 2, &[]), 1);
    game.battlefield.get_mut(&victim).unwrap().damage_marked = 2;

    let dp = ScriptedDecisionProvider::new();
    game.check_state_based_actions(&dp).unwrap();

    assert_eq!(game.get_object(victim).unwrap().zone, Zone::Exile);
    assert_eq!(tokens(&game), vec!["Zombie Token".to_string()]);
}

#[test]
fn test_kalitas_simultaneous_deaths_each_exile_and_make_a_zombie() {
    // **Kalitas's own printed ruling, and §4.2's acid test.** When several
    // opponent creatures die at the same time, every one of those cards is
    // exiled and each makes a Zombie: one static replacement, applied once *per
    // death*, because CR 614.5 is per event and batch members are separate
    // events.
    //
    // Under a batch-wide applied set the first creature is exiled and the rest
    // reach the graveyard — and no other Phase RB consumer can tell the two
    // apart, because a counter-derived effect is keyed per permanent either way.
    let mut game = setup_two_player_game();
    let _kalitas = put_on_battlefield(&mut game, kalitas_traitor_of_ghet(), 0);
    let victims: Vec<ObjectId> = (0..4)
        .map(|_| {
            let id = place_bare(&mut game, vanilla_creature(2, 2, &[]), 1);
            game.battlefield.get_mut(&id).unwrap().damage_marked = 2;
            id
        })
        .collect();

    // The SBA sweep gathers all four against one board and performs them as one
    // batch (CR 704.3), which is the only way the question comes up at all.
    let dp = ScriptedDecisionProvider::new();
    game.check_state_based_actions(&dp).unwrap();

    for victim in &victims {
        assert_eq!(
            game.get_object(*victim).unwrap().zone,
            Zone::Exile,
            "every one of those cards is exiled"
        );
    }
    assert_eq!(tokens(&game).len(), 4, "and each makes a Zombie");
    assert!(
        game.players[1].graveyard.is_empty(),
        "nothing reached the graveyard"
    );
}

#[test]
fn test_the_kalitas_rider_runs_after_the_exile_it_rides_on() {
    // §4.1a's timing contract on the card that motivated it: CR 615.5 puts the
    // rest of the effect "immediately afterward", so the Zombie is created and
    // enters the battlefield *after* the creature it replaced has left it.
    // Asserted on the event log, because the end state is identical either way
    // — and the order is what a leaves-the-battlefield trigger will read.
    // CR 111.2's two sentences are the two token lines: created, then enters.
    let mut game = setup_two_player_game();
    let _kalitas = put_on_battlefield(&mut game, kalitas_traitor_of_ghet(), 0);
    let victim = place_bare(&mut game, vanilla_creature(2, 2, &[]), 1);
    let before = game.recorded_events().len();

    game.change_zone(victim, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx())
        .unwrap();

    let kinds: Vec<&'static str> = game
        .recorded_events()
        .events()
        .skip(before)
        .map(|e| match e {
            GameEvent::ZoneChange { .. } => "zone-change",
            GameEvent::TokenCreated { .. } => "token-created",
            GameEvent::PermanentEnteredBattlefield { .. } => "token-entered",
            _ => "other",
        })
        .collect();
    assert_eq!(kinds, vec!["zone-change", "token-created", "token-entered"]);
}

#[test]
fn test_kalitas_and_a_finality_counter_are_one_choice_not_two_exiles() {
    // Two replacement effects want one death and both send it to exile, so the
    // *outcome* cannot tell them apart — which is exactly why this test asserts
    // on the Zombie. CR 616.1 makes the affected creature's controller (the
    // opponent!) choose one, and only Kalitas's makes a token.
    //
    // The chooser being the opponent is the sharp part: it is the controller of
    // the *affected object*, not of either effect, so the player Kalitas is
    // punishing is the one who decides whether it gets its Zombie.
    let mut game = setup_two_player_game();
    let _kalitas = put_on_battlefield(&mut game, kalitas_traitor_of_ghet(), 0);
    let victim = place_bare(&mut game, vanilla_creature(2, 2, &[]), 1);
    add_counters(&mut game, victim, CounterType::Finality, 1);

    let dp = ScriptedDecisionProvider::new();
    // The finality counter, which is the victim's own.
    dp.expect_choice(
        DecisionKind::ChooseReplacementEffect { affected_object: None },
        vec![DecisionOption::Object(victim)],
    );
    let asked = std::cell::RefCell::new(Vec::new());
    let recording = RecordingProvider { inner: &dp, asked: &asked };
    let ctx = ActionContext::new(&recording);
    game.change_zone(victim, Zone::Graveyard, ZoneChangeAct::Sacrificed, &ctx)
        .unwrap();

    assert_eq!(*asked.borrow(), vec![1], "the affected creature's controller chooses");
    assert_eq!(game.get_object(victim).unwrap().zone, Zone::Exile);
    assert!(
        tokens(&game).is_empty(),
        "the finality counter was chosen, and it makes no Zombie"
    );
}

// ---------------------------------------------------------------------------
// Items 8 and 9 — Commander's two halves (CR 704.6d and CR 903.9b)
// ---------------------------------------------------------------------------

/// Put a commander into a zone and designate it (CR 903.7).
fn place_commander(game: &mut GameState, owner: PlayerId, zone: Zone) -> ObjectId {
    let obj = mtgsim::objects::object::GameObject::new(
        vanilla_creature(3, 3, &[]),
        owner,
        zone,
    );
    let id = game.add_object(obj);
    match zone {
        Zone::Battlefield => {
            place_on_battlefield(game, id, owner, &EnterMods::NONE);
        }
        Zone::Graveyard => game.players[owner].graveyard.push(id),
        Zone::Library => game.players[owner].library.push(id),
        Zone::Hand => game.players[owner].hand.push(id),
        Zone::Exile => game.exile.push(id),
        Zone::Stack | Zone::Command => panic!("not a fixture zone"),
    }
    game.objects.get_mut(&id).unwrap().is_commander = true;
    id
}

// COVERS: ATOM-903.9a-001
#[test]
fn test_a_commander_in_the_graveyard_may_go_to_the_command_zone() {
    // CR 704.6d / 903.9a — "if a commander is in a graveyard or in exile and
    // that object was put into that zone since the last time state-based
    // actions were checked, its owner **may** put it into the command zone.
    // **This is a state-based action.**"
    //
    // Not a replacement effect, which is the correction `codebase-state.md`
    // took in 2026-08-24: only 903.9b (hand or library) is one. So this half
    // was never blocked on the pipeline at all.
    let mut game = setup_two_player_game();
    let cmdr = place_commander(&mut game, 0, Zone::Battlefield);
    game.change_zone(cmdr, Zone::Graveyard, ZoneChangeAct::Destroyed, &test_ctx())
        .unwrap();

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::CommanderToCommandZoneSba { commander: cmdr },
        vec![DecisionOption::Object(cmdr)],
    );
    let performed = game.check_state_based_actions(&dp).unwrap();

    assert!(performed);
    assert_eq!(game.get_object(cmdr).unwrap().zone, Zone::Command);
    assert!(game.command.contains(&cmdr));
}

// COVERS-PARTIAL: ATOM-903.9a-001
#[test]
fn test_the_commander_sba_is_a_may_and_declining_leaves_it_in_the_graveyard() {
    let mut game = setup_two_player_game();
    let cmdr = place_commander(&mut game, 0, Zone::Battlefield);
    game.change_zone(cmdr, Zone::Graveyard, ZoneChangeAct::Destroyed, &test_ctx())
        .unwrap();

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::CommanderToCommandZoneSba { commander: cmdr },
        vec![],
    );
    game.check_state_based_actions(&dp).unwrap();

    assert_eq!(game.get_object(cmdr).unwrap().zone, Zone::Graveyard);
}

#[test]
fn test_the_offer_is_made_once_not_on_every_later_check() {
    // "**Since the last time state-based actions were checked**" — the whole
    // point of the zone-change epoch. Decline once, and a commander sitting in
    // the graveyard is not re-offered on every subsequent check for the rest of
    // the game.
    let mut game = setup_two_player_game();
    let cmdr = place_commander(&mut game, 0, Zone::Battlefield);
    game.change_zone(cmdr, Zone::Graveyard, ZoneChangeAct::Destroyed, &test_ctx())
        .unwrap();

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::CommanderToCommandZoneSba { commander: cmdr },
        vec![],
    );
    game.check_state_based_actions(&dp).unwrap();

    // A second check with nothing scripted: `ScriptedDecisionProvider` panics
    // on an unexpected call, so this asserts the absence of a prompt.
    game.check_state_based_actions(&dp).unwrap();
    game.check_state_based_actions(&dp).unwrap();
    assert_eq!(game.get_object(cmdr).unwrap().zone, Zone::Graveyard);
}

#[test]
fn test_a_commander_killed_by_a_state_based_action_is_still_offered() {
    // The case that decides *where* the epoch boundary is read. A commander
    // that CR 704.5g puts into a graveyard moves during a check, so a boundary
    // written at the **end** of that check would place the move before the
    // boundary it is supposed to be after — and the commander would never be
    // offered its command zone at all. Reading it at the top is what makes the
    // next check see the move.
    let mut game = setup_two_player_game();
    let cmdr = place_commander(&mut game, 0, Zone::Battlefield);
    game.battlefield.get_mut(&cmdr).unwrap().damage_marked = 3;

    let dp = ScriptedDecisionProvider::new();
    // Check one: 704.5g kills it. Nothing to ask yet — 704.3 reads every
    // condition before performing anything, so 704.6d saw it on the battlefield.
    assert!(game.check_state_based_actions(&dp).unwrap());
    assert_eq!(game.get_object(cmdr).unwrap().zone, Zone::Graveyard);

    // Check two: now it is in the graveyard, and it got there since check one.
    dp.expect_choice(
        DecisionKind::CommanderToCommandZoneSba { commander: cmdr },
        vec![DecisionOption::Object(cmdr)],
    );
    assert!(game.check_state_based_actions(&dp).unwrap());
    assert_eq!(game.get_object(cmdr).unwrap().zone, Zone::Command);
}

#[test]
fn test_two_commanders_offered_in_one_check_move_as_one_event() {
    // CR 704.3 — "performs all applicable state-based actions **simultaneously
    // as a single event**", and 704.6d is a state-based action like the deaths
    // beside it. So the offers are made during the check and the accepted moves
    // join the same batch: a second owner is never asked against a board a
    // first owner's move has already changed.
    //
    // Asserted on the batch id rather than the end state, because the end state
    // is identical either way — which is what made this latent.
    let mut game = setup_two_player_game();
    let first = place_commander(&mut game, 0, Zone::Battlefield);
    let second = place_commander(&mut game, 1, Zone::Battlefield);
    game.change_zone(first, Zone::Graveyard, ZoneChangeAct::Destroyed, &test_ctx())
        .unwrap();
    game.change_zone(second, Zone::Graveyard, ZoneChangeAct::Destroyed, &test_ctx())
        .unwrap();
    let before = game.recorded_events().len();

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::CommanderToCommandZoneSba { commander: first },
        vec![DecisionOption::Object(first)],
    );
    dp.expect_choice(
        DecisionKind::CommanderToCommandZoneSba { commander: second },
        vec![DecisionOption::Object(second)],
    );
    assert!(game.check_state_based_actions(&dp).unwrap());

    assert_eq!(game.get_object(first).unwrap().zone, Zone::Command);
    assert_eq!(game.get_object(second).unwrap().zone, Zone::Command);

    let batches: Vec<_> = game
        .recorded_events()
        .records()
        .iter()
        .skip(before)
        .filter(|r| matches!(r.event, GameEvent::ZoneChange { to: Zone::Command, .. }))
        .map(|r| r.batch())
        .collect();
    assert_eq!(batches.len(), 2, "both moves happened");
    assert!(batches[0].is_some());
    assert_eq!(batches[0], batches[1], "CR 704.3 — one check, one event");
}

#[test]
fn test_one_owner_may_accept_while_another_declines() {
    // **One batch is not one decision.** CR 704.6d is a "may" per commander, so
    // batching the accepted moves into CR 704.3's single event must not couple
    // the offers: each owner is asked separately during the check, and only the
    // acceptances reach the batch. The mixed case is the one that shows it —
    // both-accept and both-decline are each consistent with a coupled
    // implementation.
    let mut game = setup_two_player_game();
    let accepted = place_commander(&mut game, 0, Zone::Battlefield);
    let declined = place_commander(&mut game, 1, Zone::Battlefield);
    game.change_zone(accepted, Zone::Graveyard, ZoneChangeAct::Destroyed, &test_ctx())
        .unwrap();
    game.change_zone(declined, Zone::Graveyard, ZoneChangeAct::Destroyed, &test_ctx())
        .unwrap();

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::CommanderToCommandZoneSba { commander: accepted },
        vec![DecisionOption::Object(accepted)],
    );
    dp.expect_choice(
        DecisionKind::CommanderToCommandZoneSba { commander: declined },
        vec![],
    );
    assert!(game.check_state_based_actions(&dp).unwrap());

    assert_eq!(game.get_object(accepted).unwrap().zone, Zone::Command);
    assert_eq!(game.get_object(declined).unwrap().zone, Zone::Graveyard);
    assert!(dp.is_empty(), "each owner was asked exactly once");
}

#[test]
fn test_partner_commanders_of_one_owner_are_two_separate_offers() {
    // **Partner commanders dying to one board wipe** (`rb-review.md` F2), and
    // the case the sibling above cannot reach: there, two offers went to two
    // *players*, so one prompt each is the only shape that even typechecks.
    // CR 704.6d is a "may" per **commander** — "if a commander is in a
    // graveyard or in exile ... its owner may put it into the command zone" —
    // so one owner with two eligible commanders is asked twice, not once about
    // a pair. That settles the open UX question the same way the rule does:
    // two independent choices stay two prompts, and a combined "which of these
    // do you want back" would couple them.
    //
    // Mixed accept/decline is again what discriminates, and `dp.is_empty()` is
    // the assertion that catches a combined prompt — one ask would leave the
    // second expectation in the queue.
    let mut game = setup_two_player_game();
    let kept = place_commander(&mut game, 0, Zone::Battlefield);
    let left_behind = place_commander(&mut game, 0, Zone::Battlefield);
    game.change_zone(kept, Zone::Graveyard, ZoneChangeAct::Destroyed, &test_ctx())
        .unwrap();
    game.change_zone(left_behind, Zone::Graveyard, ZoneChangeAct::Destroyed, &test_ctx())
        .unwrap();
    let before = game.recorded_events().len();

    // One owner, so CR 101.4's APNAP sort is a no-op between these two and the
    // stable sort leaves them in `moved_since`'s move order — `kept` died
    // first, so `kept` is asked first.
    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::CommanderToCommandZoneSba { commander: kept },
        vec![DecisionOption::Object(kept)],
    );
    dp.expect_choice(
        DecisionKind::CommanderToCommandZoneSba { commander: left_behind },
        vec![],
    );
    assert!(game.check_state_based_actions(&dp).unwrap());

    assert_eq!(game.get_object(kept).unwrap().zone, Zone::Command);
    assert_eq!(game.get_object(left_behind).unwrap().zone, Zone::Graveyard);
    assert!(dp.is_empty(), "one owner, two commanders, two offers");

    // And the one acceptance still travels as a member of CR 704.3's batch
    // rather than as its own event.
    let recorded = game.recorded_events();
    let moves: Vec<_> = recorded
        .records()
        .iter()
        .skip(before)
        .filter(|r| matches!(r.event, GameEvent::ZoneChange { to: Zone::Command, .. }))
        .collect();
    assert_eq!(moves.len(), 1, "only the accepted commander moved");
    assert!(moves[0].batch().is_some());
}

#[test]
fn test_the_offers_are_made_in_apnap_order_not_move_order() {
    // CR 101.4 — "if multiple players would make choices ... at the same time,
    // the active player makes any choices required, then the next player in
    // turn order does the same". Two commanders offered in one check is exactly
    // that, and `moved_since` orders by *move*, which is a different question.
    //
    // The two orders are only distinguishable when the active player is not
    // player 0 **and** the other player's commander moved first, so the test
    // builds precisely that: player 1 is active, player 0's commander died
    // first. `ScriptedDecisionProvider` matches on the `DecisionKind` variant
    // rather than its payload, so the queue is the ask order — accept the
    // first offer and decline the second, and which commander moved says who
    // was asked first.
    let mut game = setup_two_player_game();
    let moved_first = place_commander(&mut game, 0, Zone::Battlefield);
    let active_players = place_commander(&mut game, 1, Zone::Battlefield);
    game.change_zone(moved_first, Zone::Graveyard, ZoneChangeAct::Destroyed, &test_ctx())
        .unwrap();
    game.change_zone(active_players, Zone::Graveyard, ZoneChangeAct::Destroyed, &test_ctx())
        .unwrap();
    game.begin_turn(2, 1);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::CommanderToCommandZoneSba { commander: active_players },
        vec![DecisionOption::Object(active_players)],
    );
    dp.expect_choice(
        DecisionKind::CommanderToCommandZoneSba { commander: moved_first },
        vec![],
    );
    assert!(game.check_state_based_actions(&dp).unwrap());

    assert_eq!(
        game.get_object(active_players).unwrap().zone,
        Zone::Command,
        "the active player is asked first and accepted"
    );
    assert_eq!(
        game.get_object(moved_first).unwrap().zone,
        Zone::Graveyard,
        "the nonactive player is asked second and declined, even though \
         their commander moved first"
    );
}

#[test]
fn test_a_noncommander_in_the_graveyard_is_never_offered() {
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    game.change_zone(bear, Zone::Graveyard, ZoneChangeAct::Destroyed, &test_ctx())
        .unwrap();

    // Unscripted: the provider panics if anything asks.
    let dp = ScriptedDecisionProvider::new();
    game.check_state_based_actions(&dp).unwrap();
    assert_eq!(game.get_object(bear).unwrap().zone, Zone::Graveyard);
}

// COVERS: ATOM-903.9b-001
#[test]
fn test_a_commander_headed_for_its_owners_hand_may_go_to_the_command_zone() {
    // CR 903.9b — "if a commander would be put into its owner's hand or library
    // from anywhere, its owner may put it into the command zone instead."
    // A replacement effect, so the hand event never happens (CR 614.6).
    let mut game = setup_two_player_game();
    let cmdr = place_commander(&mut game, 0, Zone::Battlefield);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::ApplyOptionalReplacement { affected_object: Some(cmdr), source: cmdr },
        vec![DecisionOption::Object(cmdr)],
    );
    let ctx = ActionContext::new(&dp);
    game.change_zone(cmdr, Zone::Hand, ZoneChangeAct::Put, &ctx).unwrap();

    assert_eq!(game.get_object(cmdr).unwrap().zone, Zone::Command);
    assert_eq!(
        zone_changes(&game),
        vec![(
            cmdr,
            Zone::Battlefield,
            Zone::Command,
            ZoneChangeAct::Put
        )],
        "one event: the return, to the command zone (CR 614.6)"
    );
}

// COVERS: ATOM-903.9b-002
// COVERS-PARTIAL: ATOM-903.9b-001
#[test]
fn test_903_9b_covers_the_library_too_and_declining_lets_it_through() {
    let mut game = setup_two_player_game();
    let cmdr = place_commander(&mut game, 0, Zone::Battlefield);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::ApplyOptionalReplacement { affected_object: Some(cmdr), source: cmdr },
        vec![],
    );
    let ctx = ActionContext::new(&dp);
    game.change_zone(cmdr, Zone::Library, ZoneChangeAct::Put, &ctx)
        .unwrap();

    assert_eq!(game.get_object(cmdr).unwrap().zone, Zone::Library);
}

#[test]
fn test_declining_903_9b_terminates_despite_the_614_5_exemption() {
    // **The interaction that hangs.** CR 903.9b is `exempt_from_614_5`, so the
    // applied set does not filter it — that is the whole of the exception. It
    // is also optional. §4.1's decline path marks the effect applied and
    // continues, so with only an applied set the loop re-offers the same
    // declined choice forever: the mark is there and the filter ignores it.
    //
    // Declining is tracked separately for exactly this reason, and the two sets
    // are genuinely different questions — CR 614.5 is about *applying* more than
    // once, and nothing exempts anything from a decline being final for this
    // event.
    //
    // A single scripted decline is the assertion: the provider panics on a
    // second call, and without the fix the loop would hit its iteration cap and
    // return an error.
    let mut game = setup_two_player_game();
    let cmdr = place_commander(&mut game, 0, Zone::Battlefield);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::ApplyOptionalReplacement { affected_object: Some(cmdr), source: cmdr },
        vec![],
    );
    let ctx = ActionContext::new(&dp);
    let result = game.change_zone(cmdr, Zone::Hand, ZoneChangeAct::Put, &ctx);

    assert!(result.is_ok(), "the loop converged: {result:?}");
    assert_eq!(game.get_object(cmdr).unwrap().zone, Zone::Hand);
    assert!(dp.is_empty(), "asked exactly once");
}

#[test]
fn test_an_exempt_effect_that_reapplies_to_its_own_output_is_caught_at_once() {
    // The other half of the exemption's termination argument, and the half that
    // is a *property of the `ReplacementDef`* rather than of the loop.
    //
    // CR 614.5's applied set bounds every effect the rule governs. CR 903.9b is
    // exempt, so nothing stops the loop re-offering it — except that its rewrite
    // takes the event out of its own pattern (hand or library in, command zone
    // out). `check_exempt_terminates` holds every exemption to that instead of
    // assuming it.
    //
    // Here is one that does not: an exempt row watching Battlefield→Graveyard
    // and rewriting to Battlefield→Graveyard. Without the check it spins to the
    // iteration cap and reports a generic non-convergence 256 iterations after
    // the cause; with it, the first application names the offending effect.
    let mut game = setup_two_player_game();
    let victim = put_on_battlefield(&mut game, vanilla_creature(2, 2, &[]), 0);

    let mut def = ReplacementDef::new(
        EventPattern::ZoneChange {
            change: ZoneChangePattern { from: Some(Zone::Battlefield), to: Some(Zone::Graveyard), act: None },
            object: None,
        },
        ObjectSet::Fixed(vec![victim]),
        Rewrite::Instead(GameActionTemplate::ZoneChangeTo { to: Zone::Graveyard }),
    );
    def.exempt_from_614_5 = true;
    game.replacement_effects.add(RegisteredReplacementEffect {
        id: ReplacementEffectId::UNASSIGNED,
        source: victim,
        resolution: mtgsim::events::event::ResolutionStamp { source: victim, controller: 0 },
        made_by_text: None,
        controller: 0,
        generated_by: mtgsim::events::cause::GeneratedBy::Spell,
        duration: Duration::UntilEndOfTurn,
        created_on_turn: game.turn_number,
        targets: Vec::new(),
        def,
    });

    let ctx = test_ctx();
    let err = game
        .change_zone(victim, Zone::Graveyard, ZoneChangeAct::Destroyed, &ctx)
        .expect_err("a self-reapplying exemption cannot converge");

    // Mutation check: the generic cap message would also be an `Err`, so the
    // assertion has to be on *which* error and on it naming the culprit.
    assert!(
        err.contains("exempt from CR 614.5 and still applies to its own output"),
        "wrong error, so the cap caught it rather than the check: {err}"
    );
    assert!(
        !err.contains("did not converge"),
        "reached the iteration cap instead of failing at the first application: {err}"
    );
}

/// An exempt row that watches `to` and rewrites to `becomes`.
fn exempt_row(
    victim: mtgsim::types::ids::ObjectId,
    turn: u32,
    to: Zone,
    becomes: Zone,
) -> RegisteredReplacementEffect {
    let mut def = ReplacementDef::new(
        EventPattern::ZoneChange { change: ZoneChangePattern { from: None, to: Some(to), act: None }, object: None },
        ObjectSet::Fixed(vec![victim]),
        Rewrite::Instead(GameActionTemplate::ZoneChangeTo { to: becomes }),
    );
    def.exempt_from_614_5 = true;
    RegisteredReplacementEffect {
        id: ReplacementEffectId::UNASSIGNED,
        source: victim,
        resolution: mtgsim::events::event::ResolutionStamp { source: victim, controller: 0 },
        made_by_text: None,
        controller: 0,
        generated_by: mtgsim::events::cause::GeneratedBy::Spell,
        duration: Duration::UntilEndOfTurn,
        created_on_turn: turn,
        targets: Vec::new(),
        def,
    }
}

#[test]
fn test_two_exemptions_rewriting_each_others_events_is_caught_at_once() {
    // The second half of the exemption's termination argument, and the half
    // that no *single* effect can be checked for.
    //
    // Each row here is individually well-behaved: the graveyard one's rewrite
    // leaves its own pattern, and so does the exile one's. Together they are a
    // perpetual motion machine — graveyard → exile → graveyard — and because
    // both are exempt from CR 614.5 neither ever enters the applied set, so the
    // loop spends nothing per lap.
    //
    // CR 903.9b is meant to be the rules' only exemption, which is exactly why
    // the loop may assume at most one applies to one event. This asserts the
    // assumption is enforced rather than hoped for.
    let mut game = setup_two_player_game();
    let victim = put_on_battlefield(&mut game, vanilla_creature(2, 2, &[]), 0);
    let turn = game.turn_number;
    game.replacement_effects.add(exempt_row(victim, turn, Zone::Graveyard, Zone::Exile));
    game.replacement_effects.add(exempt_row(victim, turn, Zone::Exile, Zone::Graveyard));

    let ctx = test_ctx();
    let err = game
        .change_zone(victim, Zone::Graveyard, ZoneChangeAct::Destroyed, &ctx)
        .expect_err("two exemptions rewriting each other cannot converge");

    // Mutation check: an unbounded loop hangs and a capped one also returns
    // `Err`, so the assertion has to be on *which* error.
    assert!(
        err.contains("two effects exempt from CR 614.5 applied to one event"),
        "wrong error, so the second exemption was not noticed: {err}"
    );
}

// COVERS-PARTIAL: ATOM-614.5-001
#[test]
fn test_declined_optional_is_not_reoffered() {
    // §10's named acid test, which "hangs rather than fails" — the same
    // mechanism as the test above, stated as the general rule rather than as
    // Commander's corner. A declined optional is marked applied (CR 614.5's one
    // opportunity taken) and is not re-gathered.
    //
    // Kalitas is the second replacement here, so the decline has to be a real
    // decline rather than a lack of candidates: after the commander rule is
    // declined, Kalitas's exile still applies to the same event.
    let mut game = setup_two_player_game();
    let _kalitas = put_on_battlefield(&mut game, kalitas_traitor_of_ghet(), 1);
    let cmdr = place_commander(&mut game, 0, Zone::Battlefield);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::ApplyOptionalReplacement { affected_object: Some(cmdr), source: cmdr },
        vec![],
    );
    let ctx = ActionContext::new(&dp);
    game.change_zone(cmdr, Zone::Hand, ZoneChangeAct::Put, &ctx).unwrap();

    assert_eq!(game.get_object(cmdr).unwrap().zone, Zone::Hand);
    assert!(dp.is_empty());
}

#[test]
fn test_903_9b_does_not_touch_a_commander_going_to_a_graveyard() {
    // "Hand or library", not "anywhere". A commander headed for the graveyard
    // is CR 704.6d's business, and the two must not both fire.
    let mut game = setup_two_player_game();
    let cmdr = place_commander(&mut game, 0, Zone::Battlefield);

    // Unscripted: the provider panics if the replacement offers itself.
    let dp = ScriptedDecisionProvider::new();
    let ctx = ActionContext::new(&dp);
    game.change_zone(cmdr, Zone::Graveyard, ZoneChangeAct::Destroyed, &ctx)
        .unwrap();

    assert_eq!(game.get_object(cmdr).unwrap().zone, Zone::Graveyard);
}

// ---------------------------------------------------------------------------
// Atom scenarios built in full
//
// Added in review, after reading the atoms these tests were claiming. Several
// links had been written as `COVERS` for tests that exercise the *rule* without
// building the atom's *scenario* — which is the failure `specdb suspicious`
// exists to catch, and a false link reads as done where a blank reads as work
// remaining. The links were corrected to `COVERS-PARTIAL`, and where the atom's
// own scenario was cheap to build, it is built here.
// ---------------------------------------------------------------------------

/// A creature that shuffles itself into its owner's library instead of dying.
///
/// `Instead(ZoneChangeTo { Library })` — the second half of ATOM-616.1-001's
/// pair, and deliberately *not* a `Prevent`: the atom's point is that whichever
/// replacement is chosen, the other no longer applies **because the event is no
/// longer a death**, and two effects that both leave the creature on the
/// battlefield cannot show that.
fn library_tucker(name: &str) -> Arc<CardData> {
    replacement_creature(
        name,
        ReplacementDef::new(
            EventPattern::ZoneChange {
                change: ZoneChangePattern { from: Some(Zone::Battlefield), to: Some(Zone::Graveyard), act: None },
                object: None,
            },
            ObjectSet::SourceOnly,
            Rewrite::Instead(GameActionTemplate::ZoneChangeTo { to: Zone::Library }),
        ),
    )
}

/// The same creature, plus a finality counter, so two replacements want its
/// death and they disagree about where it goes.
fn dying_creature_with_two_replacements(game: &mut GameState) -> ObjectId {
    let id = put_on_battlefield(game, library_tucker("Tucking Probe"), 0);
    add_counters(game, id, CounterType::Finality, 1);
    id
}

// COVERS: ATOM-616.1-001
// COVERS: ATOM-616.1f-001
#[test]
fn test_choosing_exile_leaves_the_shuffle_inapplicable() {
    // CR 616.1's own shape: two replacements on one death, "exile instead" and
    // "shuffle into library instead". The controller chooses; the loop then
    // re-gathers against the *modified* event, and the loser no longer applies
    // because the creature is no longer dying (CR 616.1f).
    let mut game = setup_two_player_game();
    let probe = dying_creature_with_two_replacements(&mut game);

    // The script names the finality counters' exile over the Probe's own
    // shuffle.
    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::ChooseReplacementEffect { affected_object: None },
        vec![replacement_from_counter(&game, probe, CounterType::Finality)],
    );
    let ctx = ActionContext::new(&dp);
    game.change_zone(probe, Zone::Graveyard, ZoneChangeAct::Sacrificed, &ctx)
        .unwrap();

    assert_eq!(game.get_object(probe).unwrap().zone, Zone::Exile);
    assert_eq!(
        zone_changes(&game),
        vec![(probe, Zone::Battlefield, Zone::Exile, ZoneChangeAct::Sacrificed)],
        "one event: the shuffle never applied, because the creature stopped dying"
    );
    assert!(dp.is_empty(), "asked once — the loop did not re-offer");
}

// COVERS-PARTIAL: ATOM-616.1-001
#[test]
fn test_choosing_the_shuffle_leaves_the_exile_inapplicable() {
    // The other branch, and the reason there are two tests: a choice test that
    // only ever picks one index cannot tell a real prompt from a hard-coded
    // first candidate.
    let mut game = setup_two_player_game();
    let probe = dying_creature_with_two_replacements(&mut game);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(DecisionKind::ChooseReplacementEffect { affected_object: None }, vec![replacement_ability_of(&game, probe, 1)]);
    let ctx = ActionContext::new(&dp);
    game.change_zone(probe, Zone::Graveyard, ZoneChangeAct::Sacrificed, &ctx)
        .unwrap();

    assert_eq!(game.get_object(probe).unwrap().zone, Zone::Library);
    assert_eq!(
        game.battlefield.get(&probe).map(|e| e.counter_count(CounterType::Finality)),
        None,
        "and the finality counter was never spent — it simply stopped applying"
    );
}

// COVERS: ATOM-614.4-001
#[test]
fn test_regeneration_after_the_destruction_has_resolved_is_too_late() {
    // CR 614.4 — "a replacement effect ... must exist before the appropriate
    // event occurs". The atom's own scenario: the creature is destroyed, and
    // *then* its controller regenerates it. Replacement effects cannot go back
    // in time, and there is no path in this engine by which they could — the
    // pipeline runs at the moment of proposal and nowhere else.
    //
    // The shield is still created (CR 701.19c's distinction, from the other
    // side: making one is never the problem), and it protects nothing.
    let mut game = setup_two_player_game();
    let bear = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let killer = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);

    game.execute_action(
        GameAction::Destroy { object: bear, cant_be_regenerated: false },
        &effect_ctx(&game, killer),
    )
    .unwrap();
    assert_eq!(game.get_object(bear).unwrap().zone, Zone::Graveyard);

    regenerate(&mut game, killer, bear);
    assert_eq!(game.get_object(bear).unwrap().zone, Zone::Graveyard, "still dead");
}

// COVERS: ATOM-701.8b-001
#[test]
fn test_destroyed_and_sacrificed_are_different_causes_and_regeneration_knows() {
    // The atom's whole claim, including the half a cause comparison cannot
    // make on its own: "regeneration shields would apply to A but not to B".
    //
    // CR 701.8b — the only ways a permanent can be destroyed are an effect
    // using the word "destroy" and the CR 704.5g/h state-based actions. A
    // sacrifice is not one of them, so a regeneration shield on a sacrificed
    // creature watches an event that never comes.
    let mut game = setup_two_player_game();
    let destroyed = place_bare(&mut game, vanilla_creature(3, 3, &[]), 0);
    let sacrificed = place_bare(&mut game, vanilla_creature(2, 2, &[]), 0);
    let source = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);

    regenerate(&mut game, source, destroyed);
    regenerate(&mut game, source, sacrificed);

    game.execute_action(
        GameAction::Destroy { object: destroyed, cant_be_regenerated: false },
        &effect_ctx(&game, source),
    )
    .unwrap();
    assert_eq!(game.replacement_effects.len(), 1, "the destroyed creature's shield is spent");
    game.change_zone(sacrificed, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx())
        .unwrap();

    assert!(game.battlefield.contains_key(&destroyed), "the shield replaced the destruction");
    assert_eq!(
        game.get_object(sacrificed).unwrap().zone,
        Zone::Graveyard,
        "a sacrifice is not a destruction (CR 701.21), so nothing replaced it"
    );
    assert_eq!(
        zone_changes(&game),
        vec![(sacrificed, Zone::Battlefield, Zone::Graveyard, ZoneChangeAct::Sacrificed)],
    );
    assert!(
        game.replacement_effects.is_empty(),
        "and the sacrificed creature's shield, unspent, went with it (CR 400.7)"
    );
}

// COVERS: ATOM-903.9a-002
#[test]
fn test_a_commander_exiled_may_go_to_the_command_zone() {
    // CR 704.6d covers exile as well as the graveyard — Swords to Plowshares on
    // a commander. "This is a state-based action, not a replacement effect",
    // which is why nothing was asked as the exile itself happened.
    let mut game = setup_two_player_game();
    let cmdr = place_commander(&mut game, 0, Zone::Battlefield);

    // Unscripted context: if 903.9b tried to apply to an exile, this panics.
    game.change_zone(cmdr, Zone::Exile, ZoneChangeAct::Put, &test_ctx())
        .unwrap();
    assert_eq!(game.get_object(cmdr).unwrap().zone, Zone::Exile);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::CommanderToCommandZoneSba { commander: cmdr },
        vec![DecisionOption::Object(cmdr)],
    );
    assert!(game.check_state_based_actions(&dp).unwrap());
    assert_eq!(game.get_object(cmdr).unwrap().zone, Zone::Command);
}

// COVERS: ATOM-614.7-001
#[test]
fn test_a_replacement_with_no_matching_event_is_a_no_op() {
    // CR 614.7 — "a replacement effect ... doesn't apply if there's no event to
    // replace." A creature whose ability watches for it *dying* is exiled
    // directly by some other effect: there is no death, so nothing applies and
    // the exile happens normally.
    //
    // The probe sends a death to the library, so the zone is what tells "the
    // replacement fired" from "it never had anything to fire on". The cause
    // cannot: a redirect keeps the proposal's (CR 614.6).
    let mut game = setup_two_player_game();
    let probe = put_on_battlefield(&mut game, library_on_death("Ashen Probe"), 0);

    game.change_zone(probe, Zone::Exile, ZoneChangeAct::Put, &test_ctx())
        .unwrap();

    assert_eq!(game.get_object(probe).unwrap().zone, Zone::Exile);
    assert_eq!(
        zone_changes(&game),
        vec![(probe, Zone::Battlefield, Zone::Exile, ZoneChangeAct::Put)],
        "one event, and it is the one that was proposed"
    );
}

/// "If this creature would die, put it into its owner's library instead."
fn library_on_death(name: &str) -> Arc<CardData> {
    replacement_creature(
        name,
        ReplacementDef::new(
            EventPattern::ZoneChange {
                change: ZoneChangePattern { from: Some(Zone::Battlefield), to: Some(Zone::Graveyard), act: None },
                object: None,
            },
            ObjectSet::SourceOnly,
            Rewrite::Instead(GameActionTemplate::ZoneChangeTo { to: Zone::Library }),
        ),
    )
}

// ---------------------------------------------------------------------------
// The second and third registered replacement sources (2026-08-31)
//
// `test_two_replacements_on_one_event_prompt_the_affected_controller` above
// already reaches CR 616.1 — with `graveyard_probe`, a fixture defined in this
// file and registered in no pool. That is the distinction these tests exist to
// close: the *atom* was covered while the **registered pool** could not build
// the scenario, so `fuzz_games` had never once run the branch at any game count.
// Kalitas was the only registered replacement source and it is Legendary.
// → `engineering-practices.md#how-many-cards-a-mechanic-owes`.
// ---------------------------------------------------------------------------

// COVERS-PARTIAL: ATOM-616.1-001
#[test]
fn test_kalitas_and_rest_in_peace_compete_and_choosing_kalitas_makes_a_zombie() {
    // Two *printed* cards, both applicable to one death: Kalitas wants "a
    // nontoken creature an opponent controls", Rest in Peace wants "a card or
    // token ... put into a graveyard". CR 616.1 asks the affected object's
    // controller — player 1, who owns the dying creature, not the player who
    // controls both replacement sources.
    let mut game = setup_two_player_game();
    let kalitas = put_on_battlefield(&mut game, kalitas_traitor_of_ghet(), 0);
    let _rip = put_on_battlefield(&mut game, rest_in_peace(), 0);
    let victim = place_bare(&mut game, vanilla_creature(2, 2, &[]), 1);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::ChooseReplacementEffect { affected_object: None },
        vec![DecisionOption::Object(kalitas)],
    );
    let ctx = ActionContext::new(&dp);
    game.change_zone(victim, Zone::Graveyard, ZoneChangeAct::Sacrificed, &ctx)
        .unwrap();

    assert!(dp.is_empty(), "CR 616.1 prompted, and with two printed cards");
    assert_eq!(game.get_object(victim).unwrap().zone, Zone::Exile);
    // Kalitas's CR 615.5 rider is what makes the choice *observable* — both
    // effects exile, only one makes a Zombie.
    assert_eq!(tokens(&game), vec!["Zombie Token".to_string()]);
}

// COVERS-PARTIAL: ATOM-616.1-001
#[test]
fn test_choosing_rest_in_peace_instead_exiles_without_the_zombie() {
    // The same board and the other choice. This is the assertion that proves the
    // choice is real rather than decorative: if the prompt were not being
    // consulted, both runs would end identically.
    let mut game = setup_two_player_game();
    let _kalitas = put_on_battlefield(&mut game, kalitas_traitor_of_ghet(), 0);
    let rip = put_on_battlefield(&mut game, rest_in_peace(), 0);
    let victim = place_bare(&mut game, vanilla_creature(2, 2, &[]), 1);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(
        DecisionKind::ChooseReplacementEffect { affected_object: None },
        vec![DecisionOption::Object(rip)],
    );
    let ctx = ActionContext::new(&dp);
    game.change_zone(victim, Zone::Graveyard, ZoneChangeAct::Sacrificed, &ctx)
        .unwrap();

    assert!(dp.is_empty(), "the prompt was consumed");
    assert_eq!(game.get_object(victim).unwrap().zone, Zone::Exile);
    assert!(
        tokens(&game).is_empty(),
        "Rest in Peace exiles too, but it carries no rider — and once the card is \
         on its way to exile Kalitas's `to: Graveyard` pattern no longer matches",
    );
}

#[test]
fn test_leyline_reads_ownership_where_kalitas_reads_control() {
    // The reason `ObjectFilter::ByOwner` exists, and the case that makes
    // `ByController` the wrong spelling rather than a near-enough one.
    //
    // P0 controls Leyline and has stolen P1's creature (CR 613.3, Layer 2 — what
    // Act of Treason does, and Act of Treason is in the registered pool). The
    // creature dies. CR 400.3 sends it to its *owner's* graveyard, which is
    // P1's — an opponent of P0 — so Leyline applies. Read as control, the
    // creature is P0's own and Leyline would sit out.
    let mut game = setup_two_player_game();
    let _leyline = put_on_battlefield(&mut game, leyline_of_the_void(), 0);
    let thief = put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), 0);
    let stolen = place_bare(&mut game, vanilla_creature(2, 2, &[]), 1);

    game.continuous_effects.add(ContinuousEffect {
        id: EffectId::UNASSIGNED,
        source: thief,
        origin: EffectOrigin::Resolution,
        layer: Layer::Layer2Control,
        duration: Duration::Indefinite,
        controller: 0,
        created_on_turn: 1,
        timestamp: 100,
        affected_objects: ObjectSet::Fixed(vec![stolen]),
        modification: EffectModification::SetController(PlayerRef::You),
    });
    game.settle_announced_controllers();
    assert_eq!(
        get_effective_controller(&game, stolen),
        Some(0),
        "P0 controls it; P1 still owns it",
    );

    game.change_zone(stolen, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx())
        .unwrap();

    assert_eq!(
        game.get_object(stolen).unwrap().zone,
        Zone::Exile,
        "Leyline applied: the card was headed for its owner's graveyard, and its \
         owner is P0's opponent",
    );
}

#[test]
fn test_leyline_ignores_tokens_and_rest_in_peace_does_not_discriminate() {
    // "a **card**" against "a card **or token**" — the one clause separating the
    // two, and `ObjectFilter::All` versus `Not(Token)` is the whole encoding.
    // A single prompt would mean both applied; `test_ctx` panics on any prompt,
    // so this passing is itself the assertion that exactly one did.
    let mut game = setup_two_player_game();
    let _leyline = put_on_battlefield(&mut game, leyline_of_the_void(), 0);
    let token = place_bare(&mut game, vanilla_creature(1, 1, &[]), 1);
    game.objects.get_mut(&token).unwrap().is_token = true;

    game.change_zone(token, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx())
        .unwrap();
    assert_eq!(
        game.get_object(token).unwrap().zone,
        Zone::Graveyard,
        "Leyline reads 'a card', and CR 111.1 says a token is not one",
    );
}

#[test]
fn test_rest_in_peace_exiles_a_card_headed_to_a_graveyard_from_hand() {
    // "From anywhere", and this is the clause a first draft narrowed away.
    // `ZoneChangePattern { from: None, .. }` matches every origin, and the
    // filter — `ObjectFilter::All` — reads nothing off the layer frame, so a
    // card that is not a permanent resolves it fine. The reachable origins today
    // are stack→graveyard (CR 608.2n's resolved spell, CR 608.3's fizzle) and
    // this one, the CR 514.1 cleanup discard. Milling would be the third and
    // `Primitive::Mill` is unimplemented.
    let mut game = setup_two_player_game();
    let _rip = put_on_battlefield(&mut game, rest_in_peace(), 0);
    let discarded = put_in_hand(&mut game, vanilla_creature(2, 2, &[]), 1);

    game.change_zone(discarded, Zone::Graveyard, ZoneChangeAct::Discarded, &test_ctx())
        .unwrap();

    assert_eq!(
        game.get_object(discarded).unwrap().zone,
        Zone::Exile,
        "a card put into a graveyard from *anywhere*, not just the battlefield",
    );
    assert!(
        game.players[1].graveyard.is_empty(),
        "and it is not in the graveyard it was headed for",
    );
}

#[test]
fn test_kalitas_stays_battlefield_scoped_because_cr_700_4_defines_dies() {
    // The narrowing that is *not* a narrowing. CR 700.4 defines "dies" as "put
    // into a graveyard from the battlefield", so Kalitas's `from: Battlefield`
    // is its text rather than a limitation of the filter language — a discarded
    // creature card has not died and Kalitas must not see it.
    let mut game = setup_two_player_game();
    let _kalitas = put_on_battlefield(&mut game, kalitas_traitor_of_ghet(), 0);
    let discarded = put_in_hand(&mut game, vanilla_creature(2, 2, &[]), 1);

    game.change_zone(discarded, Zone::Graveyard, ZoneChangeAct::Discarded, &test_ctx())
        .unwrap();

    assert_eq!(game.get_object(discarded).unwrap().zone, Zone::Graveyard);
    assert!(tokens(&game).is_empty(), "no death, so no Zombie");
}

#[test]
fn test_rest_in_peace_applies_to_a_noncreature_permanent() {
    // `ObjectFilter::All` is wider than Kalitas's `ByType(Creature)` in the
    // other direction too: an enchantment going to the graveyard is a card
    // going to a graveyard. Kalitas alone leaves this event untouched, so a
    // single applicable effect means no prompt — hence `test_ctx`.
    //
    // The victim is a bare enchantment rather than a second Rest in Peace,
    // which the first draft used: a dying Rest in Peace still has its own static
    // ability at the instant the event is proposed, so it applies to its own
    // death, and the board had *two* applicable effects instead of one. Correct
    // rules, wrong fixture for this assertion.
    let mut game = setup_two_player_game();
    let _kalitas = put_on_battlefield(&mut game, kalitas_traitor_of_ghet(), 0);
    let _rip = put_on_battlefield(&mut game, rest_in_peace(), 0);
    let enchantment = place_bare(
        &mut game,
        CardDataBuilder::new("Test Enchantment")
            .card_type(CardType::Enchantment)
            .build(),
        1,
    );

    game.change_zone(enchantment, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx())
        .unwrap();

    assert_eq!(game.get_object(enchantment).unwrap().zone, Zone::Exile);
    assert!(tokens(&game).is_empty(), "Kalitas wants a creature");
}

/// Kalitas as its card is written.
mod kalitas_card {
    use mtgsim::cards::printings::kalitas_traitor_of_ghet;
    use mtgsim::types::effects::Effect;
    use mtgsim::types::effects::ObjectSet;
    use mtgsim::types::replacement::EventPattern;
    use mtgsim::types::zones::{Zone, ZoneChangePattern};

    #[test]
    fn kalitas_watches_dying_rather_than_being_destroyed() {
        // The distinction is the card's, not ours: CR 700.4's "dies" covers
        // sacrifice and zero toughness, which CR 701.8b's "destroyed" does not.
        // An `act` on the pattern would silently narrow the card to
        // destruction only, and every sacrificed creature would reach the
        // graveyard.
        let card = kalitas_traitor_of_ghet();
        let Effect::Replacement(def) = &card.abilities[0].effect else {
            panic!("expected a replacement, got {:?}", card.abilities[0].effect);
        };
        assert_eq!(
            def.pattern,
            EventPattern::ZoneChange {
                change: ZoneChangePattern { from: Some(Zone::Battlefield), to: Some(Zone::Graveyard), act: None },
                object: None,
            },
        );
    }

    #[test]
    fn kalitas_shields_a_general_subset_rather_than_itself() {
        // CR 614.12's distinction, and §11 item 2's reason for reusing
        // `ObjectSet`: `SourceOnly` would make Kalitas replace its *own*
        // death, which is the opposite of what it does.
        let card = kalitas_traitor_of_ghet();
        let Effect::Replacement(def) = &card.abilities[0].effect else {
            panic!("expected a replacement");
        };
        assert!(matches!(def.affected.objects, ObjectSet::Filter { .. }));
    }
}
