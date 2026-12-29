//! `pay-as-an-effect-resolves`: a cost paid as an effect resolves (CR
//! 118.12), "unless [a player] pays" (118.12a), "any player may" (101.4) and
//! ward (702.21a) — `choices-architecture.md`, decision 4.
//!
//! **Every board is cast or triggered, then resolved**: the payment is a
//! question a resolution asks, and only a resolution can ask it. Four groups:
//!
//! - **The payment** — offered only to a payer who can pay (CR 118.3), its
//!   answer read by "if you do", mana abilities activated as it resolves (CR
//!   605.3a), its parts in the order written (CR 608.2c), its records the
//!   resolution's own.
//! - **Who pays** — "its controller" (Mana Leak), "that player" (ward,
//!   Rhystic Study), "any player" in APNAP order (Wild Might).
//! - **How much** — an amount chosen as it is paid, which is X (CR 107.3f).
//! - **The cards** — Mana Leak, Waterfall Aerialist's ward, Contamination's
//!   upkeep, Rhystic Study and Wild Might, each with its rulings.

use std::sync::Arc;

use mtgsim::cards::authoring::{
    any_player, counter_spell, deal_damage, its_controller, spell_ability, target_player, target_spell, the_target,
    triggered_ability, whenever, you,
};
use mtgsim::cards::printings::{
    clash_of_wills, contamination, giant_growth, grizzly_bears, island, jagged_lightning, mana_leak, mountain, rhystic_study, waterfall_aerialist,
    wild_might,
};
use mtgsim::engine::layers::types::{ContinuousEffect, EffectId, EffectModification, EffectOrigin, Layer, ObjectSet};
use mtgsim::events::cause::EventCause;
use mtgsim::events::event::GameEvent;
use mtgsim::objects::card_data::{CardData, CardDataBuilder};
use mtgsim::oracle::characteristics::{get_effective_abilities, get_effective_power};
use mtgsim::oracle::x_values::{LegalXValues, OfferedNumbers};
use mtgsim::state::game_state::{GameState, StepType};
use mtgsim::engine::actions::GameAction;
use mtgsim::test_support::{
    put_in_hand, put_on_battlefield, set_active_player, test_ctx, game_with_stocked_libraries, hand_size, mana_ability_window, set_mana_pool, cast,
};
use mtgsim::cards::printings::lightning_bolt;
use mtgsim::types::card_types::CardType;
use mtgsim::types::costs::Cost;
use mtgsim::types::effects::{
    AmountExpr, Condition, CostAnswer, Duration, Effect, EffectRecipient, ObjectFilter, PlayerRef, EffectPrimitive,
};
use mtgsim::types::ids::{ObjectId, PlayerId};
use mtgsim::types::mana::{ManaCost, ManaSymbol, ManaType};

use mtgsim::types::zones::Zone;
use mtgsim::decision::question::{Question, DecisionOption, PriorityAction};
use mtgsim::decision::provider::ScriptedDecisionProvider;
use mtgsim::autopilot::mana_window_stop::ManaWindowStop;

// ---------------------------------------------------------------------------
// Boards
// ---------------------------------------------------------------------------

/// A payment's question, matched by its kind alone: a script compares the
/// variant and never its fields, so `UNASSIGNED` fills them. A test that
/// means a field reads it back off `questions_asked()`.
const PAY: Question = Question::PayCostsAsEffectResolves { source: ObjectId::UNASSIGNED, costs: Vec::new() };

/// "You may [do something]"'s question, matched by its kind alone.
const OPTIONAL: Question = Question::ApplyOptionalEffect { source: ObjectId::UNASSIGNED };

fn amount() -> Question {
    Question::ChooseAmountOfManaToPay {
        source: ObjectId::UNASSIGNED,
        variable_cost: Cost::AnyAmountOfMana(ManaSymbol::Generic),
        payable_amounts: Box::new(OfferedNumbers::Interval { at_least: 0, at_most: 0 }),
    }
}

fn generic(n: u8) -> Cost {
    Cost::Mana(ManaCost::build(&[], n))
}

/// Place what triggered and resolve until the stack is empty, `script`
/// answering every question and a covered mana window declined for it.
/// Returns the script, to read what it was asked.
fn resolve_with(game: &mut GameState, script: ScriptedDecisionProvider) -> ScriptedDecisionProvider {
    let payer = ManaWindowStop::new(script);
    game.perform_sba_and_triggers(&payer).unwrap();
    while !game.stack.is_empty() {
        game.resolve_top_of_stack(&payer).unwrap();
        game.perform_sba_and_triggers(&payer).unwrap();
    }
    let script = payer.into_inner();
    assert!(script.answer_queue_is_empty(), "answers left unasked");
    script
}

/// The payment questions `dp` was asked, by whom.
fn paid_asked(dp: &ScriptedDecisionProvider) -> Vec<PlayerId> {
    dp.questions_asked_with_player().into_iter().filter(|(_, question)| matches!(question, Question::PayCostsAsEffectResolves { .. })).map(|(p, _)| p).collect()
}

/// "Sorcery — you may pay {1}. If you do, draw a card": the shape of the
/// 460 "you may pay … if you do" cards (`choices-architecture.md` §3.2).
/// Invented: the printed ones are triggers or carry more text, and a sorcery
/// with the clause alone puts the payment first on the stack.
fn tithe_of_insight() -> Arc<CardData> {
    let draw = Effect::Conditional(Condition::CostAnswer(CostAnswer::Does), Box::new(you().draw_cards(1)));
    CardDataBuilder::new("Fixture Tithe of Insight")
        .mana_cost(ManaCost::build(&[ManaType::Blue], 0))
        .card_type(CardType::Sorcery)
        .ability(spell_ability("", Effect::Sequence(vec![you().may_pay(vec![generic(1)]), draw])))
        .build()
}


// ---------------------------------------------------------------------------
// The payment
// ---------------------------------------------------------------------------

/// "You may pay {1}. If you do, draw a card": taken, the cost is paid and
/// "if you do" reads `Does`.
#[test]
fn you_may_pay_pays_and_if_you_do_reads_it() {
    let mut game = game_with_stocked_libraries(2);
    let before = hand_size(&game, 0);
    cast(tithe_of_insight()).paying_with(&[(ManaType::Blue, 1), (ManaType::Colorless, 1)]).on(&mut game);
    let dp = ScriptedDecisionProvider::new();
    dp.expect_yes(PAY);
    resolve_with(&mut game, dp);
    assert_eq!(hand_size(&game, 0), before + 1, "paid, and drew");
    assert_eq!(game.players[0].mana_pool.amount(ManaType::Colorless), 0, "the {{1}} was paid");
}

/// Declined, nothing is paid, "if you do" reads `Doesnt`, and the mana stays.
#[test]
fn declining_reads_doesnt_and_pays_nothing() {
    let mut game = game_with_stocked_libraries(2);
    let before = hand_size(&game, 0);
    cast(tithe_of_insight()).paying_with(&[(ManaType::Blue, 1), (ManaType::Colorless, 1)]).on(&mut game);
    let dp = ScriptedDecisionProvider::new();
    dp.expect_no(PAY);
    resolve_with(&mut game, dp);
    assert_eq!(hand_size(&game, 0), before);
    assert_eq!(game.players[0].mana_pool.amount(ManaType::Colorless), 1);
}

/// CR 118.3: a player with nothing to pay with is not asked, and doesn't.
#[test]
fn a_player_who_cannot_pay_is_not_asked() {
    let mut game = game_with_stocked_libraries(2);
    let before = hand_size(&game, 0);
    cast(tithe_of_insight()).paying_with(&[(ManaType::Blue, 1)]).on(&mut game);
    let dp = ScriptedDecisionProvider::new();
    let dp = resolve_with(&mut game, dp);
    assert_eq!(hand_size(&game, 0), before, "the {{1}} was never offered");
    assert!(paid_asked(&dp).is_empty());
}

/// ATOM-605.3a-002, Rhystic Study's board: the opponent has no mana in their
/// pool and an untapped land, and activates its mana ability while the
/// ability asking for {1} resolves. Paid, the Study's controller draws
/// nothing.
// COVERS: ATOM-605.3a-002
#[test]
fn mana_abilities_are_activated_while_the_payment_resolves() {
    let mut game = game_with_stocked_libraries(2);
    put_on_battlefield(&mut game, rhystic_study(), 0);
    let land = put_on_battlefield(&mut game, mountain(), 1);
    set_active_player(&mut game, 1);
    cast(grizzly_bears()).by(1).paying_with(&[(ManaType::Green, 2)]).on(&mut game);
    let before = hand_size(&game, 0);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_yes(PAY);
    let tap = get_effective_abilities(&game, land)[0].id;
    dp.expect_picks(mana_ability_window(), vec![DecisionOption::PriorityAction(PriorityAction::ActivateAbility(land, tap))]);
    let dp = resolve_with(&mut game, dp);

    assert_eq!(paid_asked(&dp), vec![1], "that player is asked");
    assert!(game.battlefield[&land].tapped, "the land paid");
    assert_eq!(hand_size(&game, 0), before, "paid, so the Study draws nothing");
}

/// Not paid, the Study's controller may draw: the payment is asked first,
/// and "you may" after the decline.
// RULING: Rhystic Study #2 - "You don't have to decide whether or not to draw a card until after the player decides whether or not to pay."
#[test]
fn rhystic_study_draws_when_that_player_declines() {
    let mut game = game_with_stocked_libraries(2);
    put_on_battlefield(&mut game, rhystic_study(), 0);
    put_on_battlefield(&mut game, mountain(), 1);
    set_active_player(&mut game, 1);
    cast(grizzly_bears()).by(1).paying_with(&[(ManaType::Green, 2)]).on(&mut game);
    let before = hand_size(&game, 0);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_no(PAY);
    dp.expect_yes(OPTIONAL);
    let dp = resolve_with(&mut game, dp);
    let order: Vec<bool> = dp.questions_asked().iter().map(|question| matches!(question, Question::PayCostsAsEffectResolves { .. })).collect();
    assert_eq!(order, vec![true, false], "the payment, then the draw");
    assert_eq!(hand_size(&game, 0), before + 1);
}

/// The Study's trigger is above the spell that caused it, and resolves even
/// when that spell is countered first: Mana Leak, cast above both, counters
/// the Bears, and the Study still asks for {1} as it resolves.
// RULING: Rhystic Study #1 - "Rhystic Study's triggered ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered. The player gets the option to pay when this triggered ability resolves."
#[test]
fn rhystic_study_resolves_after_its_spell_is_countered() {
    let mut game = game_with_stocked_libraries(2);
    put_on_battlefield(&mut game, rhystic_study(), 0);
    set_active_player(&mut game, 1);
    let bears = cast(grizzly_bears()).by(1).paying_with(&[(ManaType::Green, 2)]).on(&mut game);
    game.perform_sba_and_triggers(&ScriptedDecisionProvider::new()).unwrap();
    assert_eq!(game.stack.len(), 2);
    assert_ne!(game.stack.last(), Some(&bears), "the trigger is above the Bears");
    cast(mana_leak()).paying_with(&[(ManaType::Blue, 2)]).on(&mut game);
    game.players[1].mana_pool.add(ManaType::Colorless, 1);
    let before = hand_size(&game, 0);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_no(PAY);
    dp.expect_yes(OPTIONAL);
    let dp = resolve_with(&mut game, dp);
    assert_eq!(game.objects[&bears].zone, Zone::Graveyard, "Mana Leak's {{3}} could not be paid");
    assert_eq!(paid_asked(&dp), vec![1], "the Study's {{1}}, asked as it resolves");
    assert_eq!(hand_size(&game, 0), before + 1, "declined, so the Study's controller drew");
}

/// A window that ends with the cost unpaid is the payer declining: the mana
/// made stays in the pool (CR 106.4), and nothing is reversed.
#[test]
fn a_window_that_ends_unpaid_is_a_decline() {
    let mut game = game_with_stocked_libraries(2);
    let lands: Vec<ObjectId> = (0..3).map(|_| put_on_battlefield(&mut game, mountain(), 1)).collect();
    set_active_player(&mut game, 1);
    let bears = cast(grizzly_bears()).by(1).paying_with(&[(ManaType::Green, 2)]).on(&mut game);
    cast(mana_leak()).paying_with(&[(ManaType::Blue, 2)]).on(&mut game);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_yes(PAY);
    let tap = get_effective_abilities(&game, lands[0])[0].id;
    dp.expect_picks(mana_ability_window(), vec![DecisionOption::PriorityAction(PriorityAction::ActivateAbility(lands[0], tap))]);
    dp.expect_picks(mana_ability_window(), Vec::new());
    resolve_with(&mut game, dp);

    assert_eq!(game.objects[&bears].zone, Zone::Graveyard, "unpaid, so countered");
    assert_eq!(game.players[1].mana_pool.amount(ManaType::Red), 1, "the mana made stays");
}

/// "You may sacrifice a creature and pay 2 life": paid in the order written
/// (CR 608.2c), never CR 601.2h's ranks, which would pay the life first; and
/// both records are the resolution's own, a cost a resolution asks for being
/// an effect's (Sigarda's Mogis ruling). Invented: a payment whose two parts
/// a cast would reorder, which no printed "you may" pairs this way.
#[test]
fn the_costs_are_paid_in_the_order_written_under_the_resolutions_cause() {
    let offering = CardDataBuilder::new("Fixture Blood Offering")
        .mana_cost(ManaCost::build(&[ManaType::Black], 0))
        .card_type(CardType::Sorcery)
        .ability(spell_ability(
            "",
            Effect::Sequence(vec![
                you().may_pay(vec![Cost::Sacrifice(ObjectFilter::ByType(CardType::Creature), 1), Cost::PayLife(2)]),
                Effect::Conditional(Condition::CostAnswer(CostAnswer::Does), Box::new(you().draw_cards(2))),
            ]),
        ))
        .build();
    let mut game = game_with_stocked_libraries(2);
    let bears = put_on_battlefield(&mut game, grizzly_bears(), 0);
    let spell = cast(offering).paying_with(&[(ManaType::Black, 1)]).on(&mut game);
    let from = game.recorded_events().len();
    let dp = ScriptedDecisionProvider::new();
    dp.expect_yes(PAY);
    resolve_with(&mut game, dp);

    assert_eq!(game.objects[&bears].zone, Zone::Graveyard, "sacrificed");
    let records = game.recorded_events();
    let paid: Vec<(&str, &EventCause)> = records
        .records_from(from)
        .iter()
        .filter_map(|r| match &r.event {
            GameEvent::ZoneChange { act: mtgsim::engine::actions::ZoneChangeAct::Sacrificed, .. } => Some(("sacrifice", &r.stamp.cause)),
            GameEvent::LifeChanged { player_id: 0, .. } => Some(("life", &r.stamp.cause)),
            _ => None,
        })
        .collect();
    assert_eq!(paid.iter().map(|(what, _)| *what).collect::<Vec<_>>(), vec!["sacrifice", "life"]);
    for (what, cause) in paid {
        assert!(matches!(cause, EventCause::Effect { resolution, .. } if resolution.source == spell), "{what}: {cause:?}");
    }
}

// ---------------------------------------------------------------------------
// Who pays
// ---------------------------------------------------------------------------

/// Player 1 casts Grizzly Bears with exactly its cost and `spare` left over,
/// and player 0 casts Mana Leak at it.
fn mana_leak_at_bears(spare: u64) -> (GameState, ObjectId, ObjectId) {
    let mut game = game_with_stocked_libraries(2);
    set_active_player(&mut game, 1);
    let bears = cast(grizzly_bears()).by(1).paying_with(&[(ManaType::Green, 2)]).on(&mut game);
    game.players[1].mana_pool.add(ManaType::Colorless, spare);
    // The one spell it can target.
    let leak = cast(mana_leak()).paying_with(&[(ManaType::Blue, 2)]).on(&mut game);
    (game, bears, leak)
}

/// "Its controller" is the target spell's: player 1 is asked, pays {3}, and
/// the Bears resolve.
#[test]
fn mana_leak_asks_the_target_spells_controller_who_pays() {
    let (mut game, bears, leak) = mana_leak_at_bears(3);
    let dp = ScriptedDecisionProvider::new();
    dp.expect_yes(PAY);
    let dp = resolve_with(&mut game, dp);
    assert_eq!(paid_asked(&dp), vec![1]);
    assert!(game.battlefield.contains_key(&bears), "paid, so the Bears resolved");
    assert_eq!(game.objects[&leak].zone, Zone::Graveyard);
    assert_eq!(game.players[1].mana_pool.amount(ManaType::Colorless), 0);
}

#[test]
fn mana_leak_counters_a_spell_whose_controller_declines() {
    let (mut game, bears, _) = mana_leak_at_bears(3);
    let dp = ScriptedDecisionProvider::new();
    dp.expect_no(PAY);
    resolve_with(&mut game, dp);
    assert_eq!(game.objects[&bears].zone, Zone::Graveyard, "countered");
    assert_eq!(game.players[1].mana_pool.amount(ManaType::Colorless), 3, "nothing paid");
}

/// A tapped-out player is not asked, and their spell is countered.
#[test]
fn mana_leak_counters_a_tapped_out_players_spell_unasked() {
    let (mut game, bears, _) = mana_leak_at_bears(2);
    let dp = ScriptedDecisionProvider::new();
    let dp = resolve_with(&mut game, dp);
    assert!(paid_asked(&dp).is_empty(), "two mana cannot pay {{3}}");
    assert_eq!(game.objects[&bears].zone, Zone::Graveyard);
}

/// A payer written as the target itself, where the target is a spell: a
/// spell is no player, and the card meant `its_controller(the_target())`.
/// Invented, as the refused shape has no card.
#[test]
fn a_payer_named_by_an_object_is_refused() {
    let three = vec![Cost::Mana(ManaCost::build(&[], 3))];
    let miswritten = CardDataBuilder::new("Fixture Leak Without Its Controller")
        .mana_cost(ManaCost::build(&[ManaType::Blue], 0))
        .card_type(CardType::Instant)
        .ability(spell_ability("", counter_spell(target_spell()).unless(the_target(), three)))
        .build();
    let mut game = game_with_stocked_libraries(2);
    set_active_player(&mut game, 1);
    cast(grizzly_bears()).by(1).paying_with(&[(ManaType::Green, 2)]).on(&mut game);
    cast(miswritten).paying_with(&[(ManaType::Blue, 1)]).on(&mut game);
    game.players[1].mana_pool.add(ManaType::Colorless, 3);
    let refused = game.resolve_top_of_stack(&ManaWindowStop::new(ScriptedDecisionProvider::new())).unwrap_err();
    assert!(refused.contains("ControllerOf"), "{refused}");
}

/// "Its controller" of a target player: a player has no controller.
/// Invented, as the refused shape has no card.
#[test]
fn the_controller_of_a_player_is_refused() {
    let three = vec![Cost::Mana(ManaCost::build(&[], 3))];
    let miswritten = CardDataBuilder::new("Fixture Shock Unless A Player's Controller Pays")
        .mana_cost(ManaCost::build(&[ManaType::Red], 0))
        .card_type(CardType::Instant)
        .ability(spell_ability("", deal_damage(target_player(), 2).unless(its_controller(the_target()), three)))
        .build();
    let mut game = game_with_stocked_libraries(2);
    cast(miswritten).paying_with(&[(ManaType::Red, 1)]).targeting(&[DecisionOption::Player(1)]).on(&mut game);
    game.players[1].mana_pool.add(ManaType::Colorless, 3);
    let refused = game.resolve_top_of_stack(&ManaWindowStop::new(ScriptedDecisionProvider::new())).unwrap_err();
    assert!(refused.contains("NamedBy"), "{refused}");
    assert_eq!(game.players[1].life_total, 20, "nothing resolved");
}

/// Player 0 casts Clash of Wills for `x` at the one spell on the stack.
fn cast_clash_of_wills(game: &mut GameState, x: u64) -> ObjectId {
    let id = put_in_hand(game, clash_of_wills(), 0);
    set_mana_pool(game, 0, &[(ManaType::Blue, 1), (ManaType::Colorless, x)]);
    let aim = ScriptedDecisionProvider::new();
    aim.expect_number(Question::ChooseXValue { source: id, legal_x_values: Box::new(LegalXValues::zero_through(x)) }, x);
    game.cast_spell(0, id, &ManaWindowStop::new(aim)).expect("castable for X");
    id
}

/// The payments `dp` offered, each as its costs.
fn offers(dp: &ScriptedDecisionProvider) -> Vec<Vec<Cost>> {
    dp.questions_asked()
        .into_iter()
        .filter_map(|question| match question {
            Question::PayCostsAsEffectResolves { costs, .. } => Some(costs),
            _ => None,
        })
        .collect()
}

/// Clash of Wills' {X} is the X it was cast with (CR 107.3a, 107.3i): cast
/// for 2, the Bears' controller is offered {2}, and no X is chosen as it
/// resolves. Paid, the Bears resolve; declined, they are countered.
#[test]
fn clash_of_wills_offers_the_x_it_was_cast_with() {
    for pays in [true, false] {
        let mut game = game_with_stocked_libraries(2);
        set_active_player(&mut game, 1);
        let bears = cast(grizzly_bears()).by(1).paying_with(&[(ManaType::Green, 2)]).on(&mut game);
        cast_clash_of_wills(&mut game, 2);
        game.players[1].mana_pool.add(ManaType::Colorless, 2);
        let dp = ScriptedDecisionProvider::new();
        if pays {
            dp.expect_yes(PAY);
        } else {
            dp.expect_no(PAY);
        }
        let dp = resolve_with(&mut game, dp);
        assert_eq!(offers(&dp), vec![vec![Cost::Mana(ManaCost::build(&[], 2))]], "the X it was cast with");
        assert!(dp.questions_asked().iter().all(|question| !matches!(question, Question::ChooseAmountOfManaToPay { .. })), "no X chosen as it resolves");
        assert_eq!(game.battlefield.contains_key(&bears), pays, "paid: {pays}");
    }
}

/// Cast for more than the Bears' controller can pay, Clash of Wills
/// counters them unasked (CR 118.3).
#[test]
fn clash_of_wills_for_more_than_they_can_pay_counters_unasked() {
    let mut game = game_with_stocked_libraries(2);
    set_active_player(&mut game, 1);
    let bears = cast(grizzly_bears()).by(1).paying_with(&[(ManaType::Green, 2)]).on(&mut game);
    cast_clash_of_wills(&mut game, 2);
    game.players[1].mana_pool.add(ManaType::Colorless, 1);
    let dp = ScriptedDecisionProvider::new();
    let dp = resolve_with(&mut game, dp);
    assert!(paid_asked(&dp).is_empty(), "{{1}} cannot pay {{2}}");
    assert_eq!(game.objects[&bears].zone, Zone::Graveyard);
}

/// "Unless its controller pays {X}" on a spell with no X of its own: the X is
/// undefined, CR 107.3f gives it to the spell's controller to choose, and
/// the payer is someone else, so the payment is refused rather than guessed.
/// No card is this shape. Champions of Minas Tirith's "that opponent may pay
/// {X}" defines its X in its text (CR 107.3c; item 422), and Alliance of
/// Arms' "each player may pay any amount of mana" is each payer's own
/// amount, no X (item 424). Invented, as the refused shape has no card.
#[test]
fn an_x_no_one_chose_is_not_asked_of_another_player() {
    let x = vec![Cost::Mana(ManaCost::from_symbols(vec![ManaSymbol::X]))];
    let unchosen = CardDataBuilder::new("Fixture Unchosen Will")
        .mana_cost(ManaCost::build(&[ManaType::Blue], 0))
        .card_type(CardType::Instant)
        .ability(spell_ability("", counter_spell(target_spell()).unless(its_controller(the_target()), x)))
        .build();
    let mut game = game_with_stocked_libraries(2);
    set_active_player(&mut game, 1);
    cast(grizzly_bears()).by(1).paying_with(&[(ManaType::Green, 2)]).on(&mut game);
    cast(unchosen).paying_with(&[(ManaType::Blue, 1)]).on(&mut game);
    game.players[1].mana_pool.add(ManaType::Colorless, 2);
    let refused = game.resolve_top_of_stack(&ManaWindowStop::new(ScriptedDecisionProvider::new())).unwrap_err();
    assert!(refused.contains("107.3f"), "{refused}");
}

/// ATOM-702.21a-001: ward triggers above the Bolt, and its controller pays
/// {2} or the Bolt is countered — both branches.
// COVERS: ATOM-702.21a-001
#[test]
fn ward_counters_the_spell_unless_that_player_pays() {
    for pays in [true, false] {
        let mut game = game_with_stocked_libraries(2);
        let aerialist = put_on_battlefield(&mut game, waterfall_aerialist(), 0);
        set_active_player(&mut game, 1);
        let bolt = cast(lightning_bolt()).by(1).paying_with(&[(ManaType::Red, 1)]).targeting(&[DecisionOption::Object(aerialist)]).on(&mut game);
        game.players[1].mana_pool.add(ManaType::Colorless, 2);
        let dp = ScriptedDecisionProvider::new();
        if pays {
            dp.expect_yes(PAY);
        } else {
            dp.expect_no(PAY);
        }
        let dp = resolve_with(&mut game, dp);
        assert_eq!(paid_asked(&dp), vec![1], "that player, the Bolt's controller, is asked");
        assert_eq!(game.objects[&bolt].zone, Zone::Graveyard);
        assert_eq!(game.battlefield.contains_key(&aerialist), !pays, "paid {pays}: the Bolt resolved {pays}");
    }
}

/// ATOM-702.21a-002: its controller's own spell does not trigger ward, and no
/// one is asked to pay.
// COVERS: ATOM-702.21a-002
#[test]
fn ward_ignores_its_controllers_own_spell() {
    let mut game = game_with_stocked_libraries(2);
    let aerialist = put_on_battlefield(&mut game, waterfall_aerialist(), 0);
    cast(giant_growth()).paying_with(&[(ManaType::Green, 1)]).on(&mut game);
    let dp = ScriptedDecisionProvider::new();
    let dp = resolve_with(&mut game, dp);
    assert!(paid_asked(&dp).is_empty());
    assert_eq!(get_effective_power(&game, aerialist), Some(6));
}

/// Waterfall Aerialist's ruling: a spell targeting two ward creatures
/// triggers both, and is countered unless both are paid for. The first ward
/// is paid on both boards, so the second board is one paid and one not.
// RULING: Waterfall Aerialist #1 - "If a player casts a spell that targets multiple permanents their opponent controls with ward, each of those ward abilities will trigger. If that player doesn't pay for all of them, the spell will be countered."
#[test]
fn a_spell_targeting_two_ward_creatures_pays_for_each() {
    for pays_the_second in [true, false] {
        let mut game = game_with_stocked_libraries(2);
        let first = put_on_battlefield(&mut game, waterfall_aerialist(), 0);
        let second = put_on_battlefield(&mut game, waterfall_aerialist(), 0);
        set_active_player(&mut game, 1);
        // Jagged Lightning's two targets are the two creatures there are.
        let shock = cast(jagged_lightning()).by(1).paying_with(&[(ManaType::Red, 5)]).on(&mut game);
        game.players[1].mana_pool.add(ManaType::Colorless, 4);
        let dp = ScriptedDecisionProvider::new();
        // The two triggers are one tier of one player's, and no order of
        // them changes the game: placed unasked.
        dp.expect_yes(PAY);
        if pays_the_second {
            dp.expect_yes(PAY);
        } else {
            dp.expect_no(PAY);
        }
        let dp = resolve_with(&mut game, dp);
        assert_eq!(paid_asked(&dp), vec![1, 1], "two triggers, each asked");
        assert_eq!(game.objects[&shock].zone, Zone::Graveyard);
        assert_eq!(game.players[1].mana_pool.amount(ManaType::Colorless), if pays_the_second { 0 } else { 2 }, "the first {{2}} paid");
        let survived = [first, second].iter().filter(|id| game.battlefield.contains_key(id)).count();
        assert_eq!(survived, if pays_the_second { 0 } else { 2 }, "one paid of two counters it: {pays_the_second}");
    }
}

/// "Any player" asks each player at most once, in APNAP order (CR 101.4), the
/// active player first, and stops at the first who pays. The first declines;
/// the second pays and the creature gets +1/+1 alone, or declines too and it
/// gets +5/+5. Played with each player active, so the order is the turn's
/// and not the seats'.
// RULING: Wild Might #1 - "Each player gets the option to pay when the spell resolves."
#[test]
fn any_player_asks_each_player_at_most_once_in_apnap_order() {
    for active in [0, 1] {
        for second_pays in [true, false] {
            let mut game = game_with_stocked_libraries(2);
            let bears = put_on_battlefield(&mut game, grizzly_bears(), active);
            set_active_player(&mut game, active);
            cast(wild_might()).by(active).paying_with(&[(ManaType::Green, 1), (ManaType::Colorless, 1)]).on(&mut game);
            game.players[0].mana_pool.add(ManaType::Colorless, 2);
            game.players[1].mana_pool.add(ManaType::Colorless, 2);
            let dp = ScriptedDecisionProvider::new();
            dp.expect_no(PAY);
            if second_pays {
                dp.expect_yes(PAY);
            } else {
                dp.expect_no(PAY);
            }
            let dp = resolve_with(&mut game, dp);
            let other = 1 - active;
            assert_eq!(paid_asked(&dp), vec![active, other], "the active player first, each once");
            assert_eq!(get_effective_power(&game, bears), Some(if second_pays { 3 } else { 7 }), "paid: {second_pays}");
            assert_eq!(game.players[other].mana_pool.amount(ManaType::Colorless), if second_pays { 0 } else { 2 });
        }
    }
}

/// The active player, who can't pay, is passed over unasked, and the next
/// player is asked.
#[test]
fn any_player_passes_over_one_who_cannot_pay() {
    let mut game = game_with_stocked_libraries(2);
    let bears = put_on_battlefield(&mut game, grizzly_bears(), 0);
    cast(wild_might()).paying_with(&[(ManaType::Green, 1), (ManaType::Colorless, 1)]).on(&mut game);
    game.players[1].mana_pool.add(ManaType::Colorless, 2);
    let dp = ScriptedDecisionProvider::new();
    dp.expect_no(PAY);
    let dp = resolve_with(&mut game, dp);
    assert_eq!(paid_asked(&dp), vec![1], "player 0 is not asked");
    assert_eq!(get_effective_power(&game, bears), Some(7));
}

/// Nobody who can pay: nobody is asked, and the creature gets +5/+5.
#[test]
fn any_player_with_no_payer_does_the_rest() {
    let mut game = game_with_stocked_libraries(2);
    let bears = put_on_battlefield(&mut game, grizzly_bears(), 0);
    cast(wild_might()).paying_with(&[(ManaType::Green, 1), (ManaType::Colorless, 1)]).on(&mut game);
    let dp = ScriptedDecisionProvider::new();
    let dp = resolve_with(&mut game, dp);
    assert!(paid_asked(&dp).is_empty());
    assert_eq!(get_effective_power(&game, bears), Some(7));
}

// ---------------------------------------------------------------------------
// How much
// ---------------------------------------------------------------------------

/// "{X}{U}", the payment as Elenda and Azor print it.
fn x_and_blue() -> ManaCost {
    ManaCost::from_symbols(vec![ManaSymbol::X, ManaSymbol::Colored(ManaType::Blue)])
}

/// Elenda and Azor's shape, the mana its own: "You may pay {X}{U}. If you
/// do, draw X cards." The sorcery has no X of its own, so X is chosen as the
/// payment is made (CR 107.3f), by its controller, from what they can pay.
fn paid_insight() -> Arc<CardData> {
    let draw = Effect::Conditional(Condition::CostAnswer(CostAnswer::Does), Box::new(you().draw_cards(AmountExpr::X)));
    let pay = you().may_pay(vec![Cost::Mana(x_and_blue())]);
    CardDataBuilder::new("Fixture Paid Insight")
        .mana_cost(ManaCost::build(&[ManaType::Blue], 0))
        .card_type(CardType::Sorcery)
        .ability(spell_ability("", Effect::Sequence(vec![pay, draw])))
        .build()
}

/// The amounts offered run from none to what the pool and the lands make
/// beside the {U}: a pool of {U} and two Islands pays X up to 2. The payer
/// picks 2, taps both Islands as the window asks, and draws two.
#[test]
fn an_amount_is_chosen_as_it_is_paid_and_is_x() {
    let mut game = game_with_stocked_libraries(2);
    let islands: Vec<ObjectId> = (0..2).map(|_| put_on_battlefield(&mut game, island(), 0)).collect();
    cast(paid_insight()).paying_with(&[(ManaType::Blue, 1)]).on(&mut game);
    set_mana_pool(&mut game, 0, &[(ManaType::Blue, 1)]);
    let before = hand_size(&game, 0);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_yes(PAY);
    dp.expect_number(amount(), 2);
    for &land in &islands {
        let tap = get_effective_abilities(&game, land)[0].id;
        dp.expect_picks(mana_ability_window(), vec![DecisionOption::PriorityAction(PriorityAction::ActivateAbility(land, tap))]);
    }
    let dp = resolve_with(&mut game, dp);

    let offered = dp.questions_asked().into_iter().find_map(|question| match question {
        Question::ChooseAmountOfManaToPay { payable_amounts, variable_cost, .. } => Some((*payable_amounts, variable_cost)),
        _ => None,
    });
    assert_eq!(offered, Some((OfferedNumbers::Interval { at_least: 0, at_most: 2 }, Cost::Mana(x_and_blue()))));
    assert_eq!(hand_size(&game, 0), before + 2, "X is 2");
    assert_eq!(game.players[0].mana_pool.amount(ManaType::Blue), 0, "{{2}}{{U}} paid");
    assert!(islands.iter().all(|land| game.battlefield[land].tapped));
}

/// Leyline Tyrant's payment: "When this creature dies, you may pay any
/// amount of {R}." Its "when you do" waits for the record of mana spent
/// (`mana-architecture.md`'s decision 4) and its other ability for
/// `mana-kept-and-lost`, which registers the card.
fn leyline_tyrants_payment() -> Arc<CardData> {
    CardDataBuilder::new("Fixture Leyline Tyrant's Payment")
        .card_type(CardType::Creature)
        .power_toughness(4, 4)
        .ability(triggered_ability(
            "",
            whenever(mtgsim::cards::authoring::dies(mtgsim::types::triggers::TriggerSubject::ThisObject), you().may_pay_any_amount_of(red())),
        ))
        .build()
}

fn red() -> ManaSymbol {
    ManaSymbol::Colored(ManaType::Red)
}

/// Only red pays "any amount of {R}": a pool of {R}{R}{G} and a Mountain
/// offer up to three, the Forest beside them nothing. Three paid, the
/// Mountain is tapped and the {G} is left.
#[test]
fn any_amount_of_red_is_paid_in_red() {
    let mut game = game_with_stocked_libraries(2);
    let tyrant = put_on_battlefield(&mut game, leyline_tyrants_payment(), 0);
    let land = put_on_battlefield(&mut game, mountain(), 0);
    put_on_battlefield(&mut game, mtgsim::cards::printings::forest(), 0);
    set_mana_pool(&mut game, 0, &[(ManaType::Red, 2), (ManaType::Green, 1)]);
    game.change_zone(tyrant, Zone::Graveyard, mtgsim::engine::actions::ZoneChangeAct::Destroyed, &mtgsim::test_support::test_ctx()).unwrap();

    let dp = ScriptedDecisionProvider::new();
    dp.expect_yes(PAY);
    dp.expect_number(amount(), 3);
    let tap = get_effective_abilities(&game, land)[0].id;
    dp.expect_picks(mana_ability_window(), vec![DecisionOption::PriorityAction(PriorityAction::ActivateAbility(land, tap))]);
    let dp = resolve_with(&mut game, dp);

    let offered = dp.questions_asked().into_iter().find_map(|question| match question {
        Question::ChooseAmountOfManaToPay { payable_amounts, variable_cost, .. } => Some((*payable_amounts, variable_cost)),
        _ => None,
    });
    assert_eq!(offered, Some((OfferedNumbers::Interval { at_least: 0, at_most: 3 }, Cost::AnyAmountOfMana(red()))));
    assert!(game.battlefield[&land].tapped);
    assert_eq!(game.players[0].mana_pool.amount(ManaType::Red), 0, "three red paid");
    assert_eq!(game.players[0].mana_pool.amount(ManaType::Green), 1, "the green paid nothing");
}

/// "You may pay {U} and any amount of {R}. If you do, draw that many cards":
/// the any amount is one of the costs as written, so the question shows both.
/// Two red chosen, {U}{R}{R} is paid and two cards are drawn.
#[test]
fn an_any_amount_is_one_of_the_costs_offered() {
    let blue_and_any_red = vec![Cost::Mana(ManaCost::build(&[ManaType::Blue], 0)), Cost::AnyAmountOfMana(red())];
    let draw = Effect::Conditional(Condition::CostAnswer(CostAnswer::Does), Box::new(you().draw_cards(AmountExpr::X)));
    let red_insight = CardDataBuilder::new("Fixture Red Insight")
        .mana_cost(ManaCost::build(&[ManaType::Blue], 0))
        .card_type(CardType::Sorcery)
        .ability(spell_ability("", Effect::Sequence(vec![you().may_pay(blue_and_any_red.clone()), draw])))
        .build();
    let mut game = game_with_stocked_libraries(2);
    cast(red_insight).paying_with(&[(ManaType::Blue, 1)]).on(&mut game);
    set_mana_pool(&mut game, 0, &[(ManaType::Blue, 1), (ManaType::Red, 3)]);
    let before = hand_size(&game, 0);
    let dp = ScriptedDecisionProvider::new();
    dp.expect_yes(PAY);
    dp.expect_number(amount(), 2);
    let dp = resolve_with(&mut game, dp);

    let costs_offered = dp.questions_asked().into_iter().find_map(|question| match question {
        Question::PayCostsAsEffectResolves { costs, .. } => Some(costs),
        _ => None,
    });
    assert_eq!(costs_offered, Some(blue_and_any_red));
    assert_eq!(game.players[0].mana_pool.amount(ManaType::Blue), 0, "the {{U}} was paid");
    assert_eq!(game.players[0].mana_pool.amount(ManaType::Red), 1, "two of the three red paid");
    assert_eq!(hand_size(&game, 0), before + 2);
}

/// One payment chooses one amount, which is the resolution's X: a payment
/// with two "any amount"s is refused, not paid with one of them left out.
#[test]
fn a_payment_with_two_any_amounts_is_refused() {
    let two_amounts = vec![Cost::AnyAmountOfMana(red()), Cost::AnyAmountOfMana(ManaSymbol::Colored(ManaType::Blue))];
    let twice = CardDataBuilder::new("Fixture Two Amounts")
        .mana_cost(ManaCost::build(&[ManaType::Blue], 0))
        .card_type(CardType::Sorcery)
        .ability(spell_ability("", you().may_pay(two_amounts)))
        .build();
    let mut game = game_with_stocked_libraries(2);
    cast(twice).paying_with(&[(ManaType::Blue, 1)]).on(&mut game);
    let refusal = game.resolve_top_of_stack(&ScriptedDecisionProvider::new()).unwrap_err();
    assert!(refusal.contains("one payment chooses one amount"), "{refusal}");
}

/// A part that is the same at every amount and cannot be paid makes the
/// whole payment one the payer cannot make (CR 118.3), and nothing is asked.
#[test]
fn an_amount_beside_an_unpayable_part_is_not_offered() {
    let mut game = game_with_stocked_libraries(2);
    cast(paid_insight()).paying_with(&[(ManaType::Blue, 1)]).on(&mut game);
    set_mana_pool(&mut game, 0, &[(ManaType::Red, 3)]);
    let dp = ScriptedDecisionProvider::new();
    let dp = resolve_with(&mut game, dp);
    assert!(paid_asked(&dp).is_empty(), "no {{U}} to pay");
}

/// An amount of none, once taken, is a payment: the {U} is paid and "if you
/// do" reads it, drawing X = 0 cards.
#[test]
fn an_amount_of_none_taken_is_paid() {
    let mut game = game_with_stocked_libraries(2);
    cast(paid_insight()).paying_with(&[(ManaType::Blue, 1)]).on(&mut game);
    set_mana_pool(&mut game, 0, &[(ManaType::Blue, 1), (ManaType::Colorless, 1)]);
    let before = hand_size(&game, 0);
    let dp = ScriptedDecisionProvider::new();
    dp.expect_yes(PAY);
    dp.expect_number(amount(), 0);
    resolve_with(&mut game, dp);
    assert_eq!(game.players[0].mana_pool.amount(ManaType::Blue), 0, "the {{U}} was paid");
    assert_eq!(game.players[0].mana_pool.amount(ManaType::Colorless), 1);
    assert_eq!(hand_size(&game, 0), before);
}

/// "Any player may pay any amount of mana. If a player does, draw that
/// many cards": invented, to put an amount beside "any player", each payer
/// choosing their own. "Any amount of mana" is generic, so its top is the
/// closed form's. The active player picks 2, lets the window end unpaid and
/// declines when asked again, which leaves no X behind; the next pays 1, and
/// X is 1.
#[test]
fn an_amount_left_unpaid_leaves_no_x_for_the_next_payer() {
    let draw = Effect::Conditional(Condition::CostAnswer(CostAnswer::Does), Box::new(you().draw_cards(AmountExpr::X)));
    let pay = Effect::Optional {
        chooser: any_player(),
        effect: Box::new(Effect::Instruction(
            EffectPrimitive::Pay { mana: None, others: vec![Cost::AnyAmountOfMana(ManaSymbol::Generic)] },
            EffectRecipient::NoneNamed,
        )),
    };
    let shared_insight = CardDataBuilder::new("Fixture Shared Insight")
        .mana_cost(ManaCost::build(&[ManaType::Blue], 0))
        .card_type(CardType::Sorcery)
        .ability(spell_ability("", Effect::Sequence(vec![pay, draw])))
        .build();
    let mut game = game_with_stocked_libraries(2);
    let islands: Vec<ObjectId> = (0..2).map(|_| put_on_battlefield(&mut game, island(), 0)).collect();
    cast(shared_insight).paying_with(&[(ManaType::Blue, 1)]).on(&mut game);
    game.players[1].mana_pool.add(ManaType::Colorless, 1);
    let before = hand_size(&game, 0);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_yes(PAY);
    dp.expect_number(amount(), 2);
    let tap = get_effective_abilities(&game, islands[0])[0].id;
    dp.expect_picks(mana_ability_window(), vec![DecisionOption::PriorityAction(PriorityAction::ActivateAbility(islands[0], tap))]);
    dp.expect_picks(mana_ability_window(), Vec::new());
    dp.expect_no(PAY);
    dp.expect_yes(PAY);
    dp.expect_number(amount(), 1);
    let dp = resolve_with(&mut game, dp);

    assert_eq!(paid_asked(&dp), vec![0, 0, 1], "player 0 asked again after the 2 failed, then player 1");
    assert_eq!(hand_size(&game, 0), before + 1, "X is the 1 player 1 paid");
    assert_eq!(game.players[0].mana_pool.amount(ManaType::Blue), 1, "player 0's mana stays");
}

/// An amount chosen and not paid is the offer's error, not a decline: the
/// payer is asked again, offered less than the amount that failed. Two
/// Islands and a pool of {U} cannot pay X = 2 once only one Island is tapped;
/// asked again, the payer is offered up to 1, picks it, and pays {1}{U}
/// from the pool.
#[test]
fn an_amount_that_could_not_be_paid_is_asked_again_below_it() {
    let mut game = game_with_stocked_libraries(2);
    let islands: Vec<ObjectId> = (0..2).map(|_| put_on_battlefield(&mut game, island(), 0)).collect();
    cast(paid_insight()).paying_with(&[(ManaType::Blue, 1)]).on(&mut game);
    set_mana_pool(&mut game, 0, &[(ManaType::Blue, 1)]);
    let before = hand_size(&game, 0);

    let dp = ScriptedDecisionProvider::new();
    dp.expect_yes(PAY);
    dp.expect_number(amount(), 2);
    let tap = get_effective_abilities(&game, islands[0])[0].id;
    dp.expect_picks(mana_ability_window(), vec![DecisionOption::PriorityAction(PriorityAction::ActivateAbility(islands[0], tap))]);
    dp.expect_picks(mana_ability_window(), Vec::new());
    dp.expect_yes(PAY);
    dp.expect_number(amount(), 1);
    let dp = resolve_with(&mut game, dp);

    let offered: Vec<OfferedNumbers> = dp
        .questions_asked()
        .into_iter()
        .filter_map(|question| match question {
            Question::ChooseAmountOfManaToPay { payable_amounts, .. } => Some(*payable_amounts),
            _ => None,
        })
        .collect();
    assert_eq!(offered, vec![OfferedNumbers::Interval { at_least: 0, at_most: 2 }, OfferedNumbers::Interval { at_least: 0, at_most: 1 }]);
    assert_eq!(hand_size(&game, 0), before + 1, "X is 1");
    assert!(!game.battlefield[&islands[1]].tapped, "the second Island was never needed");
    assert_eq!(game.players[0].mana_pool.amount(ManaType::Blue), 0, "{{1}}{{U}} paid from the pool");
}

// ---------------------------------------------------------------------------
// Contamination
// ---------------------------------------------------------------------------

/// Player 0's next upkeep, Contamination's trigger waiting: about a dozen
/// steps from a precombat main, and 40 a bound past any turn's.
fn to_player_0s_upkeep(game: &mut GameState) {
    for _ in 0..40 {
        game.advance_turn(&ScriptedDecisionProvider::new()).expect("advancing");
        if game.active_player == 0 && game.phase.step == Some(StepType::Upkeep) {
            return;
        }
    }
    panic!("player 0's upkeep never began");
}

/// Contamination's ruling: the choice is made as the trigger resolves, and
/// sacrificing a creature keeps Contamination; declining sacrifices it.
// RULING: Contamination #3 - "You choose whether to sacrifice a creature or not on resolution. If not, then you sacrifice Contamination. You can choose to not sacrifice even if you no longer control Contamination on resolution."
#[test]
fn contamination_asks_as_its_trigger_resolves() {
    for sacrifices in [true, false] {
        let mut game = game_with_stocked_libraries(2);
        let contamination = put_on_battlefield(&mut game, contamination(), 0);
        let bears = put_on_battlefield(&mut game, grizzly_bears(), 0);
        to_player_0s_upkeep(&mut game);
        let dp = ScriptedDecisionProvider::new();
        if sacrifices {
            dp.expect_yes(PAY);
        } else {
            dp.expect_no(PAY);
        }
        resolve_with(&mut game, dp);
        assert_eq!(game.battlefield.contains_key(&bears), !sacrifices, "the creature paid: {sacrifices}");
        assert_eq!(game.battlefield.contains_key(&contamination), sacrifices, "Contamination stays: {sacrifices}");
    }
}

/// With two creatures, which one pays is asked as the trigger resolves, and
/// the prompt names the trigger, not Contamination.
#[test]
fn contamination_asks_which_creature_pays() {
    let mut game = game_with_stocked_libraries(2);
    let contamination = put_on_battlefield(&mut game, contamination(), 0);
    let first = put_on_battlefield(&mut game, grizzly_bears(), 0);
    let second = put_on_battlefield(&mut game, grizzly_bears(), 0);
    to_player_0s_upkeep(&mut game);
    let dp = ScriptedDecisionProvider::new();
    dp.expect_yes(PAY);
    dp.expect_picks(
        Question::ChooseSacrificeForCost { paying_for: ObjectId::UNASSIGNED, how_many: 1 },
        vec![DecisionOption::Object(second)],
    );
    let dp = resolve_with(&mut game, dp);
    assert!(game.battlefield.contains_key(&first) && !game.battlefield.contains_key(&second));
    assert!(game.battlefield.contains_key(&contamination));
    let named = dp.questions_asked().into_iter().find_map(|question| match question {
        Question::ChooseSacrificeForCost { paying_for, .. } => Some(paying_for),
        _ => None,
    });
    assert!(named.is_some_and(|id| id != contamination), "the resolving trigger, {named:?}");
}

/// With no creature to sacrifice nobody is asked, and Contamination goes.
#[test]
fn contamination_with_no_creature_is_sacrificed_unasked() {
    let mut game = game_with_stocked_libraries(2);
    let contamination = put_on_battlefield(&mut game, contamination(), 0);
    to_player_0s_upkeep(&mut game);
    let dp = ScriptedDecisionProvider::new();
    let dp = resolve_with(&mut game, dp);
    assert!(paid_asked(&dp).is_empty());
    assert_eq!(game.objects[&contamination].zone, Zone::Graveyard);
}

/// The ruling's last sentence: Contamination destroyed before its trigger
/// resolves, its controller is still asked and may decline, and then nothing
/// is sacrificed: "this enchantment" was the permanent, and the card in the
/// graveyard is a new object (CR 400.7).
// RULING: Contamination #3 - "You choose whether to sacrifice a creature or not on resolution. If not, then you sacrifice Contamination. You can choose to not sacrifice even if you no longer control Contamination on resolution."
#[test]
fn contamination_gone_before_its_trigger_resolves_may_be_declined() {
    let mut game = game_with_stocked_libraries(2);
    let contamination = put_on_battlefield(&mut game, contamination(), 0);
    let bears = put_on_battlefield(&mut game, grizzly_bears(), 0);
    to_player_0s_upkeep(&mut game);
    game.perform_sba_and_triggers(&ScriptedDecisionProvider::new()).unwrap();
    assert_eq!(game.stack.len(), 1, "the upkeep trigger waits");
    game.execute_action(GameAction::Destroy { object: contamination, cant_be_regenerated: false }, &test_ctx()).unwrap();

    let dp = ScriptedDecisionProvider::new();
    dp.expect_no(PAY);
    let dp = resolve_with(&mut game, dp);
    assert_eq!(paid_asked(&dp), vec![0], "asked all the same");
    assert!(game.battlefield.contains_key(&bears), "declined, and the creature stays");
    assert_eq!(game.objects[&contamination].zone, Zone::Graveyard);
}

/// The same answer when another player controls Contamination as its
/// trigger resolves. It is the same object (a change of control is no zone
/// change, CR 400.7), so "this enchantment" names it, and player 0 can't
/// sacrifice what they don't control (CR 701.21a).
#[test]
fn contamination_lost_to_an_opponent_is_not_sacrificed_on_a_decline() {
    let mut game = game_with_stocked_libraries(2);
    let contamination = put_on_battlefield(&mut game, contamination(), 0);
    let bears = put_on_battlefield(&mut game, grizzly_bears(), 0);
    to_player_0s_upkeep(&mut game);
    game.perform_sba_and_triggers(&ScriptedDecisionProvider::new()).unwrap();
    let timestamp = game.allocate_timestamp();
    game.continuous_effects.add(ContinuousEffect {
        id: EffectId::UNASSIGNED,
        source: contamination,
        origin: EffectOrigin::Resolution,
        layer: Layer::Layer2Control,
        duration: Duration::UntilEndOfTurn,
        controller: 1,
        created_on_turn: game.turn_number,
        timestamp,
        affected_objects: ObjectSet::Fixed(vec![contamination]),
        modification: EffectModification::SetController(PlayerRef::Player(1)),
    });
    game.settle_announced_controllers();

    let dp = ScriptedDecisionProvider::new();
    dp.expect_no(PAY);
    let dp = resolve_with(&mut game, dp);
    assert_eq!(paid_asked(&dp), vec![0], "the trigger's controller is asked");
    assert!(game.battlefield.contains_key(&contamination), "player 0 controls it no longer, and sacrifices nothing");
    assert!(game.battlefield.contains_key(&bears));
}
