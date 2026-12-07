use std::sync::Arc;
use crate::cards::printings::forest;
use crate::objects::card_data::CardData;
use crate::objects::object::GameObject;
use crate::state::battlefield::PermanentState;
use crate::state::game_state::GameState;
use crate::types::effects::{Effect, EffectRecipient};
use crate::engine::announcement::Announcement;
use crate::engine::targeting::TargetInstance;
use crate::types::ids::{AbilityId, ObjectId, ObjectOrPlayerId, PlayerId};
use crate::types::keywords::KeywordFlag;
use crate::types::mana::ManaSpent;
use crate::types::zones::Zone;
use super::{vanilla_creature, test_ctx};
use crate::engine::actions::{ActionContext, ZoneChangeAct};
use crate::decision::provider::DecisionProvider;

/// Put a spell on the stack, as `cast_spell` leaves it after CR 601.2c.
///
/// The `StackEntry` is what makes it a *spell* rather than an object that
/// happens to be in the stack zone: CR 609.7a's damage-source enumeration asks
/// `is_spell`, and so does anything else that has to tell a spell from an
/// activated ability's ephemeral object.
///
/// No targets and no costs — a caller that needs either is casting, not
/// staging, and should go through `cast_spell`.
pub fn put_spell_on_stack(
    game: &mut GameState,
    card_data: Arc<CardData>,
    controller: PlayerId,
) -> ObjectId {
    // Through the engine's door, so a static ability that functions on the
    // stack (CR 113.6) is registered as it would be by a cast.
    let id = game
        .create_in_zone(GameObject::new(card_data, controller, Zone::Stack))
        .expect("the stack takes any object");
    game.set_stack_entry(crate::state::game_state::StackEntry {
        object_id: id,
        controller,
        announced: crate::engine::announcement::Announcement::NONE,
        x_value: None,
        effect: Arc::new(Effect::Sequence(Vec::new())),
        is_spell: true,
        cost_choices: crate::state::battlefield::CostChoices::NONE,
        mana_spent: ManaSpent::NONE,
        cast_from: Some(Zone::Hand),
        ability_ref: None,
        trigger: None,
    });
    id
}

/// `object` put on the stack as a spell (`is_spell`) or an ability's stack
/// object, with `effect` to resolve and the targets CR 601.2c records for
/// `recipient`.
///
/// Resolving it runs `effect`, where [`put_spell_on_stack`]'s empty effect
/// does nothing. Through `create_in_zone`, as that one is.
pub fn put_on_stack_with_effect(
    game: &mut GameState,
    object: GameObject,
    controller: PlayerId,
    is_spell: bool,
    effect: Effect,
    recipient: EffectRecipient,
    targets: Vec<ObjectOrPlayerId>,
) -> ObjectId {
    let id = game.create_in_zone(object).expect("the stack takes any object");
    let chosen_targets = vec![TargetInstance::from_announcement(game, recipient, &targets).expect("the targets fit the recipient")];
    game.set_stack_entry(crate::state::game_state::StackEntry {
        object_id: id,
        controller,
        announced: Announcement::Targets(chosen_targets),
        x_value: None,
        effect: Arc::new(effect),
        is_spell,
        cost_choices: crate::state::battlefield::CostChoices::NONE,
        mana_spent: ManaSpent::NONE,
        cast_from: is_spell.then_some(Zone::Hand),
        ability_ref: None,
        trigger: None,
    });
    id
}

/// Put a card into a player's hand and register it in the game.
///
/// Through `create_in_zone`, for the reason [`put_in_graveyard`] registers:
/// a helper that skips the engine's CR 113.6 hook builds a board the engine
/// cannot reach.
pub fn put_in_hand(game: &mut GameState, card_data: Arc<CardData>, player: PlayerId) -> ObjectId {
    game.create_in_zone(GameObject::new(card_data, player, Zone::Hand))
        .expect("a hand takes any card")
}

/// Put a card on top of a player's library and register it in the game.
///
/// On top — the library's last element — so a mill or a draw finds it next.
pub fn put_in_library(game: &mut GameState, card_data: Arc<CardData>, player: PlayerId) -> ObjectId {
    game.create_in_zone(GameObject::new(card_data, player, Zone::Library))
        .expect("a library takes any card")
}

/// What an object's own intrinsic "enters with" abilities give it: the
/// engine's, which a scenario's permanents enter with too.
pub use crate::engine::layers::intrinsic::intrinsic_entry_mods;

/// Put any permanent onto the battlefield **with ETB hooks**.
///
/// Routes through [`place_on_battlefield`] with
/// [`intrinsic_entry_mods`], so CR 306.5b's counters and static-effect
/// registration both fire. Sets `entered_battlefield_turn = 0` so the permanent
/// is not summoning-sick — it mimics "has been here since before this turn".
/// Its entry's row stays in the history log, the event it was, which only a
/// count of entries reads (`ObjectFact::Entered` reads the permanent).
///
/// **Not the production path.** A permanent really entering goes through
/// `GameState::propose_entry`, so a CR 614.1c replacement can modify how — this
/// helper skips the pipeline and puts the permanent down as its own intrinsic
/// abilities alone would have it.
///
/// See the module docs: this is not interchangeable with [`place_bare`].
pub fn put_on_battlefield(
    game: &mut GameState,
    card_data: Arc<CardData>,
    player: PlayerId,
) -> ObjectId {
    let obj = GameObject::new(card_data, player, Zone::Battlefield);
    let id = game.add_object(obj);
    let mods = intrinsic_entry_mods(game, id, player);
    let entry = place_on_battlefield(game, id, player, &mods);
    entry.entered_battlefield_turn = 0;
    entry.control_began_turn = 0;
    // The field is a layer-walk input, and the entry's own dispatch has
    // just walked the board: a write after it needs the bump every
    // other writer makes, or the memo serves the turn the permanent entered.
    game.bump_layer_epoch();
    id
}

/// [`put_on_battlefield`] with an owner and a CR 110.2 default controller that
/// need not be the same player.
///
/// Bribery's board, which no other helper can build: "put that card onto the
/// battlefield under your control" leaves the card its owner's and the
/// permanent yours by default, and CR 800.4a's fourth clause and CR 800.4c are
/// both about exactly that gap.
pub fn put_on_battlefield_under(
    game: &mut GameState,
    card_data: Arc<CardData>,
    owner: PlayerId,
    controller: PlayerId,
) -> ObjectId {
    let obj = GameObject::new(card_data, owner, Zone::Battlefield);
    let id = game.add_object(obj);
    let mods = intrinsic_entry_mods(game, id, controller);
    let entry = place_on_battlefield(game, id, controller, &mods);
    entry.entered_battlefield_turn = 0;
    entry.control_began_turn = 0;
    game.bump_layer_epoch();
    id
}

/// Put a land onto the battlefield for a player (from a factory function).
pub fn put_land_on_battlefield(
    game: &mut GameState,
    land_fn: fn() -> Arc<CardData>,
    player: PlayerId,
) -> ObjectId {
    put_on_battlefield(game, land_fn(), player)
}

/// Put a permanent onto the battlefield **without ETB hooks**, by inserting a
/// [`PermanentState`] directly. No ETB counters, no static-effect registration.
///
/// `entered_battlefield_turn` is 0, so the permanent is not summoning-sick.
///
/// See the module docs: this is not interchangeable with [`put_on_battlefield`].
pub fn place_bare(game: &mut GameState, card_data: Arc<CardData>, owner: PlayerId) -> ObjectId {
    let obj = GameObject::new(card_data, owner, Zone::Battlefield);
    let id = game.add_object(obj);
    let entry = PermanentState::new(id, owner, 0);
    game.insert_battlefield_entity(id, entry);
    id
}

/// Place a vanilla creature on the battlefield without ETB hooks. Convenience wrapper
/// over [`place_bare`] + [`vanilla_creature`], which is the shape the combat tests want.
pub fn place_vanilla_creature(
    game: &mut GameState,
    owner: PlayerId,
    power: i32,
    toughness: i32,
    keywords: &[KeywordFlag],
) -> ObjectId {
    place_bare(game, vanilla_creature(power, toughness, keywords), owner)
}

/// Place a Forest on the battlefield without ETB hooks, returning its object id and the
/// id of its mana ability.
pub fn place_forest(game: &mut GameState, player: PlayerId) -> (ObjectId, AbilityId) {
    let data = forest();
    let ability_id = data.abilities[0].id;
    (place_bare(game, data, player), ability_id)
}

/// Put a card straight into a player's graveyard.
pub fn put_in_graveyard(
    game: &mut GameState,
    card_data: Arc<CardData>,
    player: PlayerId,
) -> ObjectId {
    // The same registration `move_object` runs on arrival (CR 113.6), for the
    // reason `put_on_battlefield` calls `place_on_battlefield`: a helper that
    // skips the engine's hook builds a board the engine cannot reach.
    game.create_in_zone(GameObject::new(card_data, player, Zone::Graveyard))
        .expect("a graveyard takes any card")
}

/// Put a card straight into exile, registered as [`put_in_graveyard`] is.
pub fn put_in_exile(game: &mut GameState, card_data: Arc<CardData>, player: PlayerId) -> ObjectId {
    game.create_in_zone(GameObject::new(card_data, player, Zone::Exile))
        .expect("exile takes any card")
}

/// Put a card straight into the command zone, registered as
/// [`put_in_graveyard`] is: a commander before the first turn (CR 903.6).
///
/// Which cards may start there is the format's rule, not the zone's: CR
/// 903.3's legendary creature for Commander, something else for a custom
/// format. This skips it, as a
/// test board skips building a deck.
pub fn put_in_command_zone(game: &mut GameState, card_data: Arc<CardData>, player: PlayerId) -> ObjectId {
    game.create_in_zone(GameObject::new(card_data, player, Zone::Command))
        .expect("create_in_zone refuses only the battlefield")
}

/// `id` becomes a permanent under `controller` with `mods`, by fiat: the
/// entry's performer with no proposal before it, so no replacement effect
/// sees it.
///
/// It is announced as caused by the harness (`EventCause::Harness`). What
/// [`put_on_battlefield`] and its siblings build on, for a test that made the
/// object itself.
pub fn place_on_battlefield<'g>(
    game: &'g mut GameState,
    id: ObjectId,
    controller: PlayerId,
    mods: &crate::types::replacement::EnterMods,
) -> &'g mut PermanentState {
    game.perform_entry(id, controller, mods, crate::events::cause::EventCause::Harness)
        .unwrap_or_else(|err| panic!("the entry's dispatch failed: {err}"))
}

/// Put a permanent onto the battlefield with ETB hooks, entering **this** turn — so it
/// is summoning-sick.
///
/// [`put_on_battlefield`] backdates entry to turn 0 instead. `GameState::new` starts at
/// turn 1, so the two really do differ; pick the one whose summoning-sickness the test
/// wants rather than assuming they are the same function with different arity.
pub fn put_on_battlefield_this_turn(
    game: &mut GameState,
    card_data: Arc<CardData>,
    player: PlayerId,
) -> ObjectId {
    let obj = GameObject::new(card_data, player, Zone::Battlefield);
    let id = game.add_object(obj);
    let mods = intrinsic_entry_mods(game, id, player);
    place_on_battlefield(game, id, player, &mods);
    id
}

/// `card` put into `player`'s graveyard and moved from there onto the
/// battlefield the way the *game* moves it: a real zone change, so replacement
/// effects apply, where `put_on_battlefield` skips them.
///
/// Reanimation's shape, and the cause is picked to be honest rather than
/// convenient: `ZoneChangeAct` has no catchall, and "return target creature
/// card from your graveyard to the battlefield" is a real effect with a real
/// cause. Every entry road in the engine converges on the same
/// `perform_action` arm, so which one a test takes changes nothing but the
/// label.
pub fn reanimate(game: &mut GameState, card: Arc<CardData>, player: usize) -> ObjectId {
    let id = put_in_graveyard(game, card, player);
    game.change_zone(id, Zone::Battlefield, ZoneChangeAct::Put, &test_ctx())
        .expect("it enters");
    id
}

/// [`reanimate`], with `dp` answering what the entry asks: a replacement
/// effect's choice (CR 616.1), or a choice made as it enters.
pub fn reanimate_answering(game: &mut GameState, card: Arc<CardData>, player: PlayerId, dp: &dyn DecisionProvider) -> ObjectId {
    let id = put_in_graveyard(game, card, player);
    game.change_zone(id, Zone::Battlefield, ZoneChangeAct::Put, &ActionContext::new(dp))
        .expect("it enters");
    id
}

/// A 1/1 for `owner` to be a damage source.
pub fn place_damage_source(game: &mut GameState, owner: PlayerId) -> ObjectId {
    place_vanilla_creature(game, owner, 1, 1, &[])
}
