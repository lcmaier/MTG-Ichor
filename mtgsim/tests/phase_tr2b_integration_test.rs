//! Phase TR-2b — "may", CR 118.12's answer, and the `departed` frames
//! (`triggers-architecture.md` §12, TR-2b; §13's TR-2b row).
//!
//! **What a trigger reads after the event.** TR-2a gave a trigger the turn it
//! happened in. TR-2b gives its resolution the rest: a choice made as it
//! resolves ("you may", CR 603.5), the answer that choice or a mandatory action
//! leaves for the clause after it (CR 118.12), and the last known information
//! of an object that left after it triggered (CR 113.7a, 608.2h).
//!
//! The fixtures are invented and carry their own names (`engineering-
//! practices.md` §3). The printed cards were verified on Scryfall on
//! 2026-09-26.

use std::sync::Arc;

use mtgsim::cards::authoring::{sacrifice, spell_ability, they_control, you};
use mtgsim::cards::authoring::{at_beginning_of, draws_a_card, enters, triggered_ability, whenever, Whose};
use mtgsim::cards::printings::{cosis_trickster, nykthos_paragon, psychosis_crawler, safe_passage};
use mtgsim::oracle::characteristics::{get_effective_controller, get_effective_power, get_effective_toughness};
use mtgsim::engine::actions::GameAction;
use mtgsim::engine::resolve::ResolutionContext;
use mtgsim::engine::targeting::ChosenTargets;
use mtgsim::events::event::GameEvent;
use mtgsim::objects::card_data::{CardData, CardDataBuilder};
use mtgsim::state::game_state::{GameState, StepType};
use mtgsim::test_support::{
    card_of_type, creature_with_abilities, fill_library, put_in_hand, put_in_library, put_on_battlefield,
    put_on_battlefield_under, set_active_player, setup_game, setup_two_player_game, stock_libraries, test_ctx,
    test_dp, vanilla_creature, RecordingDecisionProvider, pending_trigger_count, place_triggers, plus_one_counters, advance_to, watcher, resolve_as, cast,
};
use mtgsim::types::card_types::CardType;
use mtgsim::types::effects::{
    AmountExpr, Condition, CostAnswer, CounterKind, Duration, Effect,
    EffectRecipient, ObjectFilter, PlayerFact, Players, PlayerRef, PlayerSet, EffectPrimitive, ObjectOrPlayerFilter,
    TargetCount, ValueChoice,
};
use mtgsim::types::ids::{new_ability_id, ObjectId, ObjectOrPlayer, ObjectOrPlayerId, ObjectRef, PlayerId};
use mtgsim::types::keywords::FlagKeyword;
use mtgsim::types::mana::{ManaCost, ManaType};
use mtgsim::types::triggers::{EventRole, Multiplicity, TriggerCondition, TriggerDef, TriggerEvent, TriggerSubject};
use mtgsim::types::zones::{Zone, ZoneChangeAct};
use mtgsim::autopilot::mana_window_stop::ManaWindowStop;
use mtgsim::decision::question::{Question, DecisionOption};
use mtgsim::decision::provider::ScriptedDecisionProvider;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn put_top_cards_into_hand(n: u64) -> Effect {
    Effect::Instruction(EffectPrimitive::PutTopCardsIntoHand(AmountExpr::Fixed(n)), EffectRecipient::Controller)
}

fn you_may(effect: Effect) -> Effect {
    Effect::Optional { chooser: PlayerRef::You, effect: Box::new(effect) }
}

fn if_you(answer: CostAnswer, effect: Effect) -> Effect {
    Effect::Conditional(Condition::CostAnswer(answer), Box::new(effect))
}

fn lose_one() -> Effect {
    Effect::Instruction(EffectPrimitive::LoseLife(AmountExpr::Fixed(1)), EffectRecipient::Controller)
}

/// A provider that answers the one "you may" `source` asks.
fn answering_may(source: ObjectId, yes: bool) -> ScriptedDecisionProvider {
    let dp = ScriptedDecisionProvider::new();
    dp.expect_picks(Question::ApplyOptionalEffect { source }, if yes { vec![DecisionOption::Object(source)] } else { Vec::new() });
    dp
}

/// The top of the stack's object and `resolve_top_of_stack`, so a test can
/// script the prompt its resolution asks.
fn top_of_stack(game: &GameState) -> ObjectId {
    *game.stack.last().expect("something on the stack")
}

/// "[Chooser] sacrifices [n] creature(s) of their choice", chosen as it
/// resolves from the chooser's own.
fn sacrifices(chooser: EffectRecipient, n: u64) -> Effect {
    chooser.sacrifice(n, ObjectFilter::ByType(CardType::Creature))
}

/// Cast a {0} instant that does nothing, from `player`'s hand.
fn cast_a_spell(game: &mut GameState, player: PlayerId) {
    let spell = CardDataBuilder::new("Idle Thought")
        .mana_cost(ManaCost::build(&[], 0))
        .card_type(CardType::Instant)
        .ability(spell_ability(
            "",
            Effect::Sequence(Vec::new()),
        ).with_id(new_ability_id()))
        .build();
    cast(spell).by(player).answering(&RecordingDecisionProvider::picking(0)).on(game);
}

fn sacrificed(game: &GameState) -> Vec<(ObjectId, Option<mtgsim::events::event::BatchId>)> {
    game.recorded_events()
        .records()
        .iter()
        .filter_map(|r| match r.event {
            GameEvent::ZoneChange { ref departed, act: ZoneChangeAct::Sacrificed, .. } => Some((departed.object().id, r.stamp.batch)),
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// CR 121.1, 121.5 — a draw, and a move to the hand that is not one
// ---------------------------------------------------------------------------

/// "Put the top card of your library into your hand" is not a draw (CR
/// 121.5): the card moves, no draw is announced, and "whenever you draw a
/// card" does not trigger. On an empty library it does nothing, and the player
/// does not lose, since CR 704.5b reads only an attempted draw. The draw beside
/// it is the control: one card, one record, one trigger.
// COVERS: ATOM-121.5-001
#[test]
fn a_card_put_into_the_hand_without_drawing_fires_no_draw_trigger() {
    let mut game = setup_two_player_game();
    game.record_events();
    let scribe = put_on_battlefield(&mut game, watcher(CardType::Creature, "Studious Scribe", draws_a_card(Whose::Yours), you().gain_life(1)), 0);
    fill_library(&mut game, 0, 2);

    resolve_as(&mut game, scribe, 0, &put_top_cards_into_hand(1), Vec::new(), &test_dp());
    assert_eq!(game.players[0].hand.len(), 1, "the card moved");
    assert_eq!(pending_trigger_count(&game), 0, "not a draw, so nothing triggers (CR 121.5)");
    let drawn = game.recorded_events().events().filter(|e| matches!(e, GameEvent::CardDrawn { .. })).count();
    assert_eq!(drawn, 0, "and no draw is announced");

    game.draw_card(0, &test_ctx()).unwrap();
    assert_eq!(pending_trigger_count(&game), 1, "the control: a draw triggers once");

    game.pending_triggers.clear();
    assert!(game.players[0].library.is_empty());
    resolve_as(&mut game, scribe, 0, &put_top_cards_into_hand(1), Vec::new(), &test_dp());
    assert!(!game.players[0].has_drawn_from_empty_library, "no draw was attempted");
    game.check_state_based_actions_loop(&test_dp()).unwrap();
    assert!(game.in_game(0), "an empty library put into nothing loses nothing");
    assert_eq!(game.get_object(scribe).unwrap().zone, Zone::Battlefield);
}

// ---------------------------------------------------------------------------
// CR 603.5, 118.12 — "may", and the answer the clause after it reads
// ---------------------------------------------------------------------------

/// "At the beginning of your upkeep, you may draw a card": the ability
/// triggers and goes on the stack whatever its controller means to do, and
/// the choice is asked as it resolves — yes draws, no does not.
// COVERS: ATOM-603.5-001
#[test]
fn a_may_trigger_goes_on_the_stack_and_is_asked_as_it_resolves() {
    for yes in [true, false] {
        let mut game = setup_two_player_game();
        put_on_battlefield(
            &mut game,
            watcher(CardType::Creature, "Dawn Reader", at_beginning_of(StepType::Upkeep, Whose::Yours), you_may(you().draw_cards(1))),
            0,
        );
        advance_to(&mut game, 0, StepType::Upkeep);
        assert_eq!(pending_trigger_count(&game), 1, "CR 603.5 — it triggers regardless");
        place_triggers(&mut game, &test_dp());
        let hand = game.players[0].hand.len();

        let ability = top_of_stack(&game);
        game.resolve_top_of_stack(&answering_may(ability, yes)).unwrap();
        assert_eq!(game.players[0].hand.len(), hand + usize::from(yes), "yes draws, no does not ({yes})");
    }
}

/// Wicked Guardian's third ruling: "if the damage ... is prevented, you still
/// draw a card". CR 118.12's clause reads the choice, not the stream, so a
/// "may" whose damage Safe Passage prevents still answers `Does`.
// COVERS-PARTIAL: ATOM-118.12-002
#[test]
fn a_may_whose_damage_is_prevented_still_answers_does() {
    let mut game = setup_two_player_game();
    fill_library(&mut game, 0, 3);
    let shield_source = put_on_battlefield(&mut game, watcher(CardType::Creature, "Warden of the Way", draws_a_card(Whose::Yours), lose_one()), 0);
    resolve_as(&mut game, shield_source, 0, &safe_passage().abilities[0].effect.clone(), Vec::new(), &test_dp());

    let hurt_me = Effect::Instruction(
        EffectPrimitive::DealDamage { amount: AmountExpr::Fixed(2), unpreventable: false },
        EffectRecipient::Controller,
    );
    let guardian = watcher(CardType::Creature, 
        "Grudging Guardian",
        enters(TriggerSubject::ThisObject),
        Effect::Sequence(vec![you_may(hurt_me), if_you(CostAnswer::Does, you().draw_cards(1))]),
    );
    put_on_battlefield(&mut game, guardian, 0);
    place_triggers(&mut game, &test_dp());
    let (life, hand) = (game.players[0].life_total, game.players[0].hand.len());

    let ability = top_of_stack(&game);
    game.record_events();
    game.resolve_top_of_stack(&answering_may(ability, true)).unwrap();
    assert!(
        game.recorded_events().events().any(|e| matches!(
            e,
            GameEvent::DamagePrevented { recipient: ObjectOrPlayer::Player(0), amount: 2, .. }
        )),
        "the 2 were proposed and reached Safe Passage"
    );
    assert_eq!(game.players[0].life_total, life, "Safe Passage prevented the 2");
    assert_eq!(game.players[0].hand.len(), hand + 1, "and the card is drawn: the answer is the choice");
}

/// "If you do … if you don't …" read one answer. A clause's own atoms take
/// actions of their own, and the walk puts the answer back after each clause,
/// so a second "if you don't" still sees the declined "may".
#[test]
fn two_clauses_after_one_may_read_its_one_answer() {
    for yes in [true, false] {
        let mut game = setup_two_player_game();
        fill_library(&mut game, 0, 3);
        let source = put_on_battlefield(&mut game, watcher(CardType::Creature, "Idle Scholar", draws_a_card(Whose::Each), you().draw_cards(1)), 1);
        let effect = Effect::Sequence(vec![
            you_may(you().gain_life(1)),
            if_you(CostAnswer::Doesnt, lose_one()),
            if_you(CostAnswer::Doesnt, you().draw_cards(1)),
        ]);
        let hand = game.players[0].hand.len();
        let ctx = ResolutionContext::untargeted(source, 0, mtgsim::events::cause::GeneratedBy::Spell);
        game.resolve_effect(&effect, &ctx, &answering_may(source, yes)).unwrap();
        if yes {
            assert_eq!((game.players[0].life_total, game.players[0].hand.len()), (21, hand));
        } else {
            assert_eq!((game.players[0].life_total, game.players[0].hand.len()), (19, hand + 1), "both clauses ran");
        }
    }
}

// ---------------------------------------------------------------------------
// CR 701.21a, 608.2d — sacrifice, and a choice made as the effect applies
// ---------------------------------------------------------------------------

/// Standstill's board (ATOM-118.12-001): "When a player casts a spell,
/// sacrifice this enchantment. If you do, each player draws three cards",
/// with the enchantment exiled before its triggers resolve. It is not there
/// to sacrifice, so CR 118.12's answer is `Cant`, "if you do" fails, and
/// nobody draws, for either trigger. The fixture draws for each player where
/// Standstill draws for "that player's opponents": no `Players` can say
/// the second yet, and the atom's claim is that nobody draws.
// COVERS: ATOM-118.12-001
#[test]
fn a_sacrifice_whose_permanent_has_gone_answers_cant_and_draws_nothing() {
    let mut game = setup_two_player_game();
    stock_libraries(&mut game, 10);
    let draw_three = Effect::Instruction(
        EffectPrimitive::DrawCards(AmountExpr::Fixed(3)),
        EffectRecipient::EachOf(Players::set(PlayerSet::Everyone)),
    );
    let standing = CardDataBuilder::new("Standing Stillness")
        .card_type(CardType::Enchantment)
        .ability(triggered_ability("", whenever(
            TriggerEvent::CastsSpell { caster: None, spell: None },
            Effect::Sequence(vec![sacrifice(EffectRecipient::ThisObject), if_you(CostAnswer::Does, draw_three)]),
        )))
        .build();
    let stillness = put_on_battlefield(&mut game, standing, 0);
    cast_a_spell(&mut game, 1);
    cast_a_spell(&mut game, 1);
    place_triggers(&mut game, &RecordingDecisionProvider::picking(0));
    assert_eq!(game.stack.len(), 4, "two spells, and the two triggers above them");

    game.execute_action(
        GameAction::ZoneChange { object: stillness, from: Zone::Battlefield, to: Zone::Exile, act: ZoneChangeAct::Put },
        &test_ctx(),
    )
    .unwrap();
    let hands = (game.players[0].hand.len(), game.players[1].hand.len());
    for _ in 0..2 {
        game.resolve_top_of_stack(&test_dp()).unwrap();
    }
    assert_eq!((game.players[0].hand.len(), game.players[1].hand.len()), hands, "nobody draws");
}

/// "If you can't" reads an action that could not be started: an edict on
/// yourself with no creature, and "sacrifice this" once someone else controls
/// it (CR 701.21a — a player can't sacrifice what they don't control).
#[test]
fn if_you_cant_reads_a_sacrifice_that_could_not_start() {
    let lose_five = Effect::Instruction(EffectPrimitive::LoseLife(AmountExpr::Fixed(5)), EffectRecipient::Controller);

    let mut game = setup_two_player_game();
    let source = put_on_battlefield(&mut game, card_of_type("Hungry Idol", CardType::Artifact), 0);
    let effect = Effect::Sequence(vec![sacrifices(EffectRecipient::Controller, 1), if_you(CostAnswer::Cant, lose_five.clone())]);
    resolve_as(&mut game, source, 0, &effect.clone(), Vec::new(), &test_dp());
    assert_eq!(game.players[0].life_total, 15, "no creature to sacrifice: 5 life");
    let bear = put_on_battlefield(&mut game, vanilla_creature(2, 2, &[]), 0);
    resolve_as(&mut game, source, 0, &effect, Vec::new(), &test_dp());
    assert_eq!(game.get_object(bear).unwrap().zone, Zone::Graveyard);
    assert_eq!(game.players[0].life_total, 15, "a creature sacrificed: no loss");

    // The trigger's controller is 0; the permanent is now 1's.
    let stolen = put_on_battlefield(&mut game, card_of_type("Wandering Idol", CardType::Artifact), 1);
    let ctx = ResolutionContext {
        ability_source: Some(ObjectRef { id: stolen, zone_change_epoch: game.get_object(stolen).unwrap().zone_change_epoch }),
        ..ResolutionContext::untargeted(stolen, 0, mtgsim::events::cause::GeneratedBy::Spell)
    };
    let sacrifice_this = Effect::Sequence(vec![
        sacrifice(EffectRecipient::ThisObject),
        if_you(CostAnswer::Cant, lose_five),
    ]);
    game.resolve_effect(&sacrifice_this, &ctx, &test_dp()).unwrap();
    assert_eq!(game.get_object(stolen).unwrap().zone, Zone::Battlefield, "not theirs to sacrifice");
    assert_eq!(game.players[0].life_total, 10);
}

/// "Sacrifice that creature": the bound object, found by identity.
#[test]
fn a_trigger_sacrifices_the_object_its_event_named() {
    let mut game = setup_two_player_game();
    let sacrifice_it = sacrifice(EffectRecipient::TriggerEventObject(EventRole::Object));
    put_on_battlefield(
        &mut game,
        watcher(CardType::Creature, "Ravenous Gate", enters(ObjectFilter::ByType(CardType::Creature)), sacrifice_it),
        0,
    );
    game.pending_triggers.clear();
    let bear = put_on_battlefield(&mut game, vanilla_creature(2, 2, &[]), 0);
    place_triggers(&mut game, &test_dp());
    game.resolve_top_of_stack(&test_dp()).unwrap();
    assert_eq!(game.get_object(bear).unwrap().zone, Zone::Graveyard);
}

/// "Each opponent sacrifices a creature" at four seats: each chooses in turn,
/// the active player first (CR 101.4, Soul Shatter's ruling), and all three
/// are sacrificed at once, in one batch.
#[test]
fn each_opponent_chooses_in_turn_and_sacrifices_at_once() {
    let mut game = setup_game(4);
    game.record_events();
    set_active_player(&mut game, 2);
    let source = put_on_battlefield(&mut game, card_of_type("Grim Decree", CardType::Artifact), 0);
    let mut first = Vec::new();
    for seat in 1..4 {
        first.push(put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), seat));
        put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), seat);
    }
    let dp = RecordingDecisionProvider::choosing(first.iter().copied().map(DecisionOption::Object));
    let each_opponent = EffectRecipient::EachOf(Players::set(PlayerSet::Opponents));
    let ctx = ResolutionContext::untargeted(source, 0, mtgsim::events::cause::GeneratedBy::Spell);
    game.resolve_effect(&sacrifices(each_opponent, 1), &ctx, &dp).unwrap();

    assert_eq!(dp.prompts(), 3, "each opponent chose one of two");
    let gone = sacrificed(&game);
    let order: Vec<ObjectId> = gone.iter().map(|(id, _)| *id).collect();
    assert_eq!(order, vec![first[1], first[2], first[0]], "seat 2, the active player, first");
    assert!(gone.windows(2).all(|pair| pair[0].1 == pair[1].1), "one batch");
}

/// "Each player sacrifices a creature" (Innocent Blood) at four seats, cast by
/// player 0 while player 2 is active: the caster chooses in APNAP order like
/// every other player, third here and not first (CR 101.4).
#[test]
fn each_player_chooses_in_apnap_order_and_the_caster_waits_their_turn() {
    let mut game = setup_game(4);
    game.record_events();
    set_active_player(&mut game, 2);
    let source = put_on_battlefield(&mut game, card_of_type("Bloody Decree", CardType::Artifact), 0);
    let mut first = Vec::new();
    for seat in 0..4 {
        first.push(put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), seat));
        put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), seat);
    }
    let dp = RecordingDecisionProvider::choosing(first.iter().copied().map(DecisionOption::Object));
    let each_player = EffectRecipient::EachOf(Players::set(PlayerSet::Everyone));
    let ctx = ResolutionContext::untargeted(source, 0, mtgsim::events::cause::GeneratedBy::Spell);
    game.resolve_effect(&sacrifices(each_player, 1), &ctx, &dp).unwrap();

    assert_eq!(dp.prompts(), 4, "each player chose one of two");
    let order: Vec<ObjectId> = sacrificed(&game).iter().map(|(id, _)| *id).collect();
    assert_eq!(order, vec![first[2], first[3], first[0], first[1]], "the active player first, the caster third");
}

/// "Each player sacrifices all creatures they control" at four seats: nobody
/// chooses, and the one batch holds each player's creatures in APNAP order
/// (CR 101.4), the active player's first though they entered last.
#[test]
fn each_player_sacrifices_all_in_apnap_order_and_nobody_chooses() {
    let mut game = setup_game(4);
    game.record_events();
    set_active_player(&mut game, 2);
    let source = put_on_battlefield(&mut game, card_of_type("Total Decree", CardType::Artifact), 0);
    let mut creatures_by_seat = Vec::new();
    for seat in 0..4 {
        let first = put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), seat);
        let second = put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), seat);
        creatures_by_seat.push([first, second]);
    }
    let dp = RecordingDecisionProvider::choosing(Vec::new());
    let each_player = EffectRecipient::EachOf(Players::set(PlayerSet::Everyone));
    let ctx = ResolutionContext::untargeted(source, 0, mtgsim::events::cause::GeneratedBy::Spell);
    game.resolve_effect(&each_player.sacrifice_all(ObjectFilter::ByType(CardType::Creature)), &ctx, &dp).unwrap();

    assert_eq!(dp.prompts(), 0, "all of them leaves nothing to choose");
    let gone = sacrificed(&game);
    let order: Vec<ObjectId> = gone.iter().map(|(id, _)| *id).collect();
    let apnap: Vec<ObjectId> = [2, 3, 0, 1].into_iter().flat_map(|seat: usize| creatures_by_seat[seat]).collect();
    assert_eq!(order, apnap, "seat 2, the active player, first");
    assert!(gone.windows(2).all(|pair| pair[0].1 == pair[1].1), "one batch");
}

/// "Target player sacrifices all creatures they control": the player who
/// sacrifices is the one instance of "target" the instruction announces, and
/// only that player's creatures go.
#[test]
fn a_target_player_who_sacrifices_all_is_the_instructions_one_target() {
    let mut game = setup_two_player_game();
    game.record_events();
    let source = put_on_battlefield(&mut game, card_of_type("Pointed Decree", CardType::Artifact), 0);
    let mine = put_on_battlefield(&mut game, vanilla_creature(2, 2, &[]), 0);
    let theirs = [put_on_battlefield(&mut game, vanilla_creature(2, 2, &[]), 1), put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), 1)];
    let target_player = EffectRecipient::Target(ObjectOrPlayerFilter::Player(PlayerSet::Everyone), TargetCount::Exactly(1));
    let effect = target_player.sacrifice_all(ObjectFilter::ByType(CardType::Creature));
    assert_eq!(effect.target_instances().len(), 1, "the sacrificer is announced");

    let ctx = ResolutionContext {
        targets: ChosenTargets::one(vec![ObjectOrPlayerId::Player(1)]),
        ..ResolutionContext::untargeted(source, 0, mtgsim::events::cause::GeneratedBy::Spell)
    };
    game.resolve_effect(&effect, &ctx, &RecordingDecisionProvider::choosing(Vec::new())).unwrap();

    let order: Vec<ObjectId> = sacrificed(&game).iter().map(|(id, _)| *id).collect();
    assert_eq!(order, theirs, "the target player's, and no one else's");
    assert_eq!(game.get_object(mine).unwrap().zone, Zone::Battlefield);
}

/// "Target player sacrifices a creature of their choice" announces the
/// player once: who sacrifices is the instance, and who chooses refers back
/// to it. Two players in the one instance each choose among their own, in
/// the order they were announced.
#[test]
fn an_edict_announces_its_player_once_and_each_player_of_the_instance_chooses() {
    let mut game = setup_game(3);
    game.record_events();
    let source = put_on_battlefield(&mut game, card_of_type("Twin Decree", CardType::Artifact), 0);
    let mut first = Vec::new();
    for seat in 0..3 {
        first.push(put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), seat));
        put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), seat);
    }
    let one_player = EffectRecipient::Target(ObjectOrPlayerFilter::Player(PlayerSet::Everyone), TargetCount::Exactly(1));
    assert_eq!(sacrifices(one_player, 1).target_instances().len(), 1, "the chooser is the sacrificer, announced once");

    let two_players = EffectRecipient::Target(ObjectOrPlayerFilter::Player(PlayerSet::Everyone), TargetCount::Exactly(2));
    let dp = RecordingDecisionProvider::choosing([first[1], first[2]].map(DecisionOption::Object));
    let ctx = ResolutionContext {
        targets: ChosenTargets::one(vec![ObjectOrPlayerId::Player(1), ObjectOrPlayerId::Player(2)]),
        ..ResolutionContext::untargeted(source, 0, mtgsim::events::cause::GeneratedBy::Spell)
    };
    game.resolve_effect(&sacrifices(two_players, 1), &ctx, &dp).unwrap();

    assert_eq!(dp.prompts(), 2, "each of the two chose one of their two");
    let order: Vec<ObjectId> = sacrificed(&game).iter().map(|(id, _)| *id).collect();
    assert_eq!(order, vec![first[1], first[2]]);
    assert_eq!(game.get_object(first[0]).unwrap().zone, Zone::Battlefield, "the caster was no target");
}

/// The choice is every object verb's, not sacrifice's: "target player exiles
/// a creature of their choice" through the same recipient.
#[test]
fn an_exile_edict_chooses_through_the_same_recipient() {
    let mut game = setup_two_player_game();
    let source = put_on_battlefield(&mut game, card_of_type("Banishing Decree", CardType::Artifact), 0);
    let bear = put_on_battlefield(&mut game, vanilla_creature(2, 2, &[]), 1);
    let exiles = Effect::Instruction(
        EffectPrimitive::Exile,
        EffectRecipient::Choose {
            choice: Box::new(ValueChoice::Objects {
                among: ObjectOrPlayerFilter::Permanent(ObjectFilter::ByType(CardType::Creature).and(they_control())),
                count: TargetCount::Exactly(1),
                total: None,
            }),
            choosers: Box::new(EffectRecipient::Target(ObjectOrPlayerFilter::Player(PlayerSet::Everyone), TargetCount::Exactly(1)).into()),
        },
    );
    let ctx = ResolutionContext {
        targets: ChosenTargets::one(vec![ObjectOrPlayerId::Player(1)]),
        ..ResolutionContext::untargeted(source, 0, mtgsim::events::cause::GeneratedBy::Spell)
    };
    game.resolve_effect(&exiles, &ctx, &test_dp()).unwrap();
    assert_eq!(game.get_object(bear).unwrap().zone, Zone::Exile);
}

// ---------------------------------------------------------------------------
// CR 113.7a, 608.2h, 109.5 — what a trigger reads once what it names has gone
// ---------------------------------------------------------------------------

/// "Each opponent loses life equal to [the bound object]'s power."
fn each_opponent_loses_its_power() -> Effect {
    Effect::Instruction(
        EffectPrimitive::LoseLife(AmountExpr::TriggerEventPower(EventRole::Object)),
        EffectRecipient::EachOf(Players::set(PlayerSet::Opponents)),
    )
}

/// A 2/2: "When this creature enters, if you have 10 or more life, each
/// opponent loses life equal to this creature's power."
fn reckoner() -> Arc<CardData> {
    let def = TriggerDef {
        condition: TriggerCondition::Event(enters(TriggerSubject::ThisObject).into()),
        intervening_if: Some(Condition::Player {
            players: PlayerSet::You,
            fact: PlayerFact::LifeAtLeast(AmountExpr::Fixed(10)),
        }),
        limit: None,
        effect: each_opponent_loses_its_power(),
    };
    creature_with_abilities("Borrowed Reckoner", 2, 2, vec![triggered_ability("", def)])
}

/// Item 169's board: the reckoner enters under player 0's control though
/// player 1 owns it, is grown to 4/4 and sacrificed in response. The recheck's
/// "you" is still player 0 (CR 109.5, 603.3a), not the owner whose graveyard it
/// is in, and "its power" is the 4 it last had.
#[test]
fn an_enters_trigger_reads_its_controller_and_power_once_its_source_is_sacrificed() {
    let mut game = setup_two_player_game();
    game.players[1].life_total = 5;
    let reckoner = put_on_battlefield_under(&mut game, reckoner(), 1, 0);
    place_triggers(&mut game, &test_dp());
    let grow = GameAction::AddCounters {
        subject: ObjectOrPlayerId::Object(reckoner),
        counter: CounterKind::PlusOnePlusOne,
        n: 2,
        by: 0,
    };
    game.execute_action(grow, &test_ctx()).unwrap();
    game.change_zone(reckoner, Zone::Graveyard, ZoneChangeAct::Sacrificed, &test_ctx()).unwrap();

    game.resolve_top_of_stack(&test_dp()).unwrap();
    assert_eq!(game.players[1].life_total, 1, "player 0's 20 life met the \"if\", and it was last a 4/4");
}

/// The recheck of a stolen source: player 1 takes the reckoner in response,
/// and "you" is still player 0. A triggered ability is controlled by whoever
/// controlled its source when it triggered (CR 603.3a), its "you" is that
/// player (CR 109.5), and its "if" is checked again as it resolves (CR 603.4),
/// against that same "you".
#[test]
fn the_recheck_of_a_stolen_source_reads_the_player_it_triggered_for() {
    let mut game = setup_two_player_game();
    game.players[1].life_total = 5;
    let reckoner = put_on_battlefield(&mut game, reckoner(), 0);
    place_triggers(&mut game, &test_dp());
    let thief = put_on_battlefield(&mut game, card_of_type("Thieving Idol", CardType::Artifact), 1);
    let steal = Effect::Instruction(
        EffectPrimitive::GainControl { new_controller: PlayerRef::You, duration: Duration::Indefinite },
        EffectRecipient::Target(ObjectOrPlayerFilter::Creature, TargetCount::Exactly(1)),
    );
    let ctx = ResolutionContext {
        targets: ChosenTargets::one(vec![ObjectOrPlayerId::Object(reckoner)]),
        ..ResolutionContext::untargeted(thief, 1, mtgsim::events::cause::GeneratedBy::Spell)
    };
    game.resolve_effect(&steal, &ctx, &test_dp()).unwrap();
    assert_eq!(get_effective_controller(&game, reckoner), Some(1));

    game.resolve_top_of_stack(&test_dp()).unwrap();
    assert_eq!(game.players[1].life_total, 3, "player 0's 20 life met the \"if\", and player 1 is its opponent");
}

/// Item 169's stack: "whenever a player casts a spell, each opponent loses
/// life equal to that spell's power", and the spell is countered before the
/// trigger resolves. By then it is a new object in the graveyard (CR 400.7),
/// so "that spell's power" is the spell as it last existed on the stack (CR
/// 608.2h), off the frame taken as it moved. Double Vision's and Galvanic
/// Iteration's rulings read a countered spell the same way.
#[test]
fn a_cast_trigger_reads_the_power_of_a_spell_countered_in_response() {
    let mut game = setup_two_player_game();
    let casts = TriggerEvent::CastsSpell { caster: None, spell: None };
    put_on_battlefield(&mut game, watcher(CardType::Creature, "Spiteful Critic", casts, each_opponent_loses_its_power()), 0);
    let ogre = CardDataBuilder::new("Hasty Ogre")
        .mana_cost(ManaCost::build(&[], 0))
        .card_type(CardType::Creature)
        .power_toughness(3, 3)
        .build();
    let spell = cast(ogre).answering(&RecordingDecisionProvider::picking(0)).on(&mut game);
    place_triggers(&mut game, &test_dp());
    game.change_zone(spell, Zone::Graveyard, ZoneChangeAct::Countered, &test_ctx()).unwrap();

    game.resolve_top_of_stack(&test_dp()).unwrap();
    assert_eq!(game.players[1].life_total, 17, "the countered spell's 3");
}

/// Item 169's hand: "whenever you draw a card, each opponent loses life equal
/// to that card's power", and the drawn card is discarded before the trigger
/// resolves. "That card's power" is the card as it last existed in the hand
/// (CR 608.2h).
///
/// No paper card reads a card nobody has seen. God-Eternal Kefnet, the printed
/// reader of a card that left a hand, reveals it as it is drawn, and a reveal
/// is the information model's (`backlog.md` §2.9), which this fixture gains
/// with it. The route under test, the frame taken as a named card leaves a
/// hand, is the same with the reveal or without it.
#[test]
fn a_draw_trigger_reads_the_power_of_a_card_discarded_in_response() {
    let mut game = setup_two_player_game();
    put_on_battlefield(&mut game, watcher(CardType::Creature, "Spiteful Reader", draws_a_card(Whose::Yours), each_opponent_loses_its_power()), 0);
    let card = put_in_library(&mut game, vanilla_creature(2, 2, &[]), 0);
    game.draw_card(0, &test_ctx()).unwrap();
    place_triggers(&mut game, &test_dp());
    game.change_zone(card, Zone::Graveyard, ZoneChangeAct::Discarded, &test_ctx()).unwrap();

    game.resolve_top_of_stack(&test_dp()).unwrap();
    assert_eq!(game.players[1].life_total, 18, "the discarded card's 2");
}

/// "When this creature enters, sacrifice it, then each opponent loses life
/// equal to this creature's power": the effect moved it itself, and the
/// resolving ability keeps the frame it left with.
#[test]
fn an_ability_that_sacrifices_its_own_source_reads_the_power_it_left_with() {
    let mut game = setup_two_player_game();
    let effect = Effect::Sequence(vec![
        sacrifice(EffectRecipient::ThisObject),
        each_opponent_loses_its_power(),
    ]);
    let martyr = creature_with_abilities("Brief Martyr", 3, 3, vec![triggered_ability("", whenever(enters(TriggerSubject::ThisObject), effect))]);
    let martyr = put_on_battlefield(&mut game, martyr, 0);
    place_triggers(&mut game, &test_dp());
    game.resolve_top_of_stack(&test_dp()).unwrap();
    assert_eq!(game.get_object(martyr).unwrap().zone, Zone::Graveyard);
    assert_eq!(game.players[1].life_total, 17);
}

// ---------------------------------------------------------------------------
// CR 603.3b — the order, not asked when it cannot matter (item 163)
// ---------------------------------------------------------------------------

/// The source row: two artifacts' "whenever a creature enters, put a +1/+1
/// counter on this artifact" read two sources, so their order is asked, since
/// between the two resolutions the board shows which has its counter. The same
/// two gaining 1 life read nothing their entries differ on, and are not asked.
#[test]
fn two_sources_are_asked_their_order_only_when_the_def_reads_the_source() {
    for reads_source in [true, false] {
        let mut game = setup_two_player_game();
        let counter_on_this = Effect::Instruction(
            EffectPrimitive::AddCounters { kind: CounterKind::PlusOnePlusOne, amount: AmountExpr::Fixed(1), put_by: PlayerRef::You },
            EffectRecipient::ThisObject,
        );
        let effect = if reads_source { counter_on_this } else { you().gain_life(1) };
        let idol = CardDataBuilder::new("Growing Idol")
            .card_type(CardType::Artifact)
            .ability(triggered_ability("", whenever(enters(ObjectFilter::ByType(CardType::Creature)), effect)))
            .build();
        put_on_battlefield(&mut game, Arc::clone(&idol), 0);
        put_on_battlefield(&mut game, idol, 0);
        put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), 0);
        assert_eq!(pending_trigger_count(&game), 2);

        let dp = RecordingDecisionProvider::picking(0);
        place_triggers(&mut game, &dp);
        assert_eq!(dp.prompts(), usize::from(reads_source), "reads the source: {reads_source}");
    }
}

/// The amount row: "whenever you gain life, each opponent loses that much
/// life" on two gains in one batch reads two amounts. Equal, the order is not
/// asked; unequal, it is.
#[test]
fn two_entries_are_asked_their_order_only_when_the_amounts_they_read_differ() {
    for (first, second) in [(2, 2), (1, 2)] {
        let mut game = setup_two_player_game();
        let gains = TriggerEvent::GainsLife { player: Some(PlayerRef::You), multiplicity: Multiplicity::PerOccurrence };
        let drain = Effect::Instruction(
            EffectPrimitive::LoseLife(AmountExpr::TriggerEventAmount),
            EffectRecipient::EachOf(Players::set(PlayerSet::Opponents)),
        );
        let pact = put_on_battlefield(&mut game, watcher(CardType::Creature, "Blood Pact", gains, drain), 0);
        let gain = |amount| GameAction::GainLife { player: 0, amount, source: pact };
        game.execute_actions(vec![gain(first), gain(second)], &test_ctx()).unwrap();
        assert_eq!(pending_trigger_count(&game), 2);

        let dp = RecordingDecisionProvider::picking(0);
        place_triggers(&mut game, &dp);
        assert_eq!(dp.prompts(), usize::from(first != second), "gains of {first} and {second}");
    }
}

// ---------------------------------------------------------------------------
// The cards: Nykthos Paragon, Cosi's Trickster, Psychosis Crawler
// ---------------------------------------------------------------------------

fn gain(game: &mut GameState, amount: u64, source: ObjectId) {
    game.execute_action(GameAction::GainLife { player: 0, amount, source }, &test_ctx()).unwrap();
}

/// A 1/1 of player 0's with lifelink.
fn lifelinker(game: &mut GameState) -> ObjectId {
    put_on_battlefield(game, vanilla_creature(1, 1, &[FlagKeyword::Lifelink]), 0)
}

fn hit(source: ObjectId, target: ObjectOrPlayerId, is_combat: bool) -> GameAction {
    GameAction::DealDamage { source, target, amount: 1, is_combat, unpreventable: false, source_lki: None }
}

/// Resolve the top of the stack, answering its "may".
fn resolve_answering(game: &mut GameState, yes: bool) {
    let ability = top_of_stack(game);
    game.resolve_top_of_stack(&answering_may(ability, yes)).unwrap();
}

// RULING: Nykthos Paragon #1 - "As long as you haven't yet chosen to put +1/+1 counters on your creatures with it, all instances of gaining life will cause Nykthos Paragon's ability to trigger."
// RULING: Nykthos Paragon #3 - "Once you have chosen to put +1/+1 counters on your creatures, further instances of gaining life will not cause the ability to trigger."
#[test]
fn paragon_triggers_until_you_choose_and_then_does_not() {
    let mut game = setup_two_player_game();
    let paragon = put_on_battlefield(&mut game, nykthos_paragon(), 0);
    for (amount, yes) in [(2, false), (3, true)] {
        gain(&mut game, amount, paragon);
        place_triggers(&mut game, &test_dp());
        resolve_answering(&mut game, yes);
    }
    assert_eq!(plus_one_counters(&game, paragon), 3, "declined the 2, took the 3");
    gain(&mut game, 1, paragon);
    assert_eq!(pending_trigger_count(&game), 0, "the action is taken this turn");
}

/// Two Paragons are two abilities with a gate each. Their triggers on one gain
/// agree on everything they read, so their order is not asked.
// RULING: Nykthos Paragon #2 - "if you control multiple Nykthos Paragons, you will be able to do this once for each of them."
#[test]
fn two_paragons_each_put_their_counters_once() {
    let mut game = setup_two_player_game();
    let first = put_on_battlefield(&mut game, nykthos_paragon(), 0);
    let second = put_on_battlefield(&mut game, nykthos_paragon(), 0);
    gain(&mut game, 1, first);
    assert_eq!(pending_trigger_count(&game), 2);
    place_triggers(&mut game, &ScriptedDecisionProvider::new());
    resolve_answering(&mut game, true);
    resolve_answering(&mut game, true);
    assert_eq!((plus_one_counters(&game, first), plus_one_counters(&game, second)), (2, 2));
    gain(&mut game, 1, first);
    assert_eq!(pending_trigger_count(&game), 0, "both gates are closed");
}

/// ATOM-603.2h-002's board: two lifelink creatures deal combat damage at once,
/// two gains (CR 702.15e), two triggers. The first asks and puts the counters;
/// the second resolves, does nothing and asks nothing.
// RULING: Nykthos Paragon #4 - "If multiple instances of the ability are on the stack, you will be able to put +1/+1 counters for only one of those instances."
// RULING: Nykthos Paragon #6 - "if two creatures you control with lifelink deal combat damage at the same time and you haven't used it yet, Nykthos Paragon's ability will trigger twice."
// COVERS: ATOM-603.2h-002
#[test]
fn two_lifelink_creatures_trigger_paragon_twice_and_only_the_first_acts() {
    let mut game = setup_two_player_game();
    let paragon = put_on_battlefield(&mut game, nykthos_paragon(), 0);
    let (a, b) = (lifelinker(&mut game), lifelinker(&mut game));
    let hits = vec![hit(a, ObjectOrPlayerId::Player(1), true), hit(b, ObjectOrPlayerId::Player(1), true)];
    game.execute_actions(hits, &test_ctx()).unwrap();
    assert_eq!(pending_trigger_count(&game), 2, "two sources, two gains");
    place_triggers(&mut game, &ScriptedDecisionProvider::new());

    resolve_answering(&mut game, true);
    game.resolve_top_of_stack(&ScriptedDecisionProvider::new()).unwrap();
    assert_eq!([paragon, a, b].map(|id| plus_one_counters(&game, id)), [1, 1, 1], "one instance acted");
}

/// A lifelink creature deals its controller's other creature lethal damage:
/// the gain comes with the damage, and state-based actions take the creature
/// before the trigger resolves.
// RULING: Nykthos Paragon #5 - "If a creature you control is dealt lethal damage at the same time that you gain life, it won't receive +1/+1 counters from Nykthos Paragon's ability in time to save it."
#[test]
fn a_creature_dealt_lethal_damage_as_you_gain_life_gets_no_counters() {
    let mut game = setup_two_player_game();
    let paragon = put_on_battlefield(&mut game, nykthos_paragon(), 0);
    let source = lifelinker(&mut game);
    let doomed = put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), 0);
    game.execute_action(hit(source, ObjectOrPlayerId::Object(doomed), false), &test_ctx()).unwrap();
    place_triggers(&mut game, &test_dp());
    assert_eq!(game.get_object(doomed).unwrap().zone, Zone::Graveyard);
    resolve_answering(&mut game, true);
    assert_eq!((plus_one_counters(&game, paragon), plus_one_counters(&game, source)), (1, 1));
}

/// One lifelink creature dealing damage to two recipients at once is one gain,
/// and one trigger.
// RULING: Nykthos Paragon #6 - "if a single creature you control with lifelink deals combat damage to multiple creatures, players, and/or planeswalkers at the same time ..., the ability will trigger only once."
#[test]
fn one_lifelink_creature_dealing_damage_twice_at_once_is_one_gain() {
    let mut game = setup_two_player_game();
    put_on_battlefield(&mut game, nykthos_paragon(), 0);
    let trampler = lifelinker(&mut game);
    let blocker = put_on_battlefield(&mut game, vanilla_creature(1, 1, &[]), 1);
    let hits = vec![hit(trampler, ObjectOrPlayerId::Object(blocker), true), hit(trampler, ObjectOrPlayerId::Player(1), true)];
    game.execute_actions(hits, &test_ctx()).unwrap();
    assert_eq!((pending_trigger_count(&game), game.players[0].life_total), (1, 22));
}

/// An opponent's shuffle triggers the Trickster, of an empty library too (CR
/// 701.24e); its controller's own does not.
// RULING: Cosi's Trickster #1 - "Cosi's Trickster's ability triggers when an opponent shuffles their library because that player was instructed to do so by a spell or ability that specifically contains the word 'shuffle'."
// RULING: Cosi's Trickster #3 - "If an opponent's library is empty or has just a single card in it when a spell or ability instructs that player to shuffle their library, Cosi's Trickster's ability will still trigger."
#[test]
fn cosis_trickster_sees_an_opponents_shuffle_even_of_an_empty_library() {
    let mut game = setup_two_player_game();
    let trickster = put_on_battlefield(&mut game, cosis_trickster(), 0);
    let shuffle = Effect::Instruction(EffectPrimitive::ShuffleLibrary, EffectRecipient::Controller);
    resolve_as(&mut game, trickster, 0, &shuffle.clone(), Vec::new(), &test_dp());
    assert_eq!(pending_trigger_count(&game), 0, "its controller's own shuffle");

    assert!(game.players[1].library.is_empty());
    let idol = put_on_battlefield(&mut game, card_of_type("Shuffling Idol", CardType::Artifact), 1);
    game.resolve_effect(&shuffle, &ResolutionContext::untargeted(idol, 1, mtgsim::events::cause::GeneratedBy::Spell), &test_dp()).unwrap();
    assert_eq!(pending_trigger_count(&game), 1);
    place_triggers(&mut game, &test_dp());
    resolve_answering(&mut game, true);
    assert_eq!(plus_one_counters(&game, trickster), 1);
}

/// Cast from hand out of exactly {5}: the Crawler is as large as its
/// controller's hand, and a draw of two drains each opponent twice.
// RULING: Psychosis Crawler #1 - "If an effect causes you to draw multiple cards, Psychosis Crawler will trigger that many times."
#[test]
fn psychosis_crawler_cast_from_hand_drains_once_per_card_drawn() {
    let mut game = setup_two_player_game();
    fill_library(&mut game, 0, 5);
    let crawler = put_in_hand(&mut game, psychosis_crawler(), 0);
    put_in_hand(&mut game, vanilla_creature(1, 1, &[]), 0);
    game.players[0].mana_pool.add(ManaType::Colorless, 5);
    let dp = ManaWindowStop::new(ScriptedDecisionProvider::new());
    game.cast_spell(0, crawler, &dp).expect("cast from an exact pool");
    assert_eq!(game.players[0].mana_pool.total(), 0, "the pool was exactly the cost");
    game.resolve_top_of_stack(&test_dp()).unwrap();
    let size = |game: &GameState| (get_effective_power(game, crawler), get_effective_toughness(game, crawler));
    assert_eq!(size(&game), (Some(1), Some(1)), "one card in hand");

    let draw_two = Effect::Instruction(EffectPrimitive::DrawCards(AmountExpr::Fixed(2)), EffectRecipient::Controller);
    resolve_as(&mut game, crawler, 0, &draw_two, Vec::new(), &test_dp());
    assert_eq!(pending_trigger_count(&game), 2, "a draw of two triggers twice");
    place_triggers(&mut game, &ScriptedDecisionProvider::new());
    game.resolve_top_of_stack(&test_dp()).unwrap();
    game.resolve_top_of_stack(&test_dp()).unwrap();
    assert_eq!(game.players[1].life_total, 18);
    assert_eq!(size(&game), (Some(3), Some(3)));
}
