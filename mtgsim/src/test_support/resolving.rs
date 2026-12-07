use std::sync::Arc;
use crate::decision::provider::DecisionProvider;
use crate::engine::resolve::ResolutionContext;
use crate::engine::targeting::ChosenTargets;
use crate::events::cause::GeneratedBy;
use crate::objects::card_data::{spell_effect, CardData};
use crate::objects::object::GameObject;
use crate::oracle::characteristics::get_effective_name;
use crate::state::game_state::GameState;
use crate::cards::printings::words_of_worship;
use crate::types::effects::{AmountExpr, Effect, EffectRecipient, Primitive};
use crate::types::ids::{ObjectId, ObjectOrPlayerId, PlayerId};
use crate::types::zones::Zone;
use super::{fixture_object, put_in_hand, test_dp};

/// Put every waiting trigger on the stack and resolve the stack, answering
/// every prompt with `dp`.
pub fn resolve_all(game: &mut GameState, dp: &dyn DecisionProvider) {
    game.perform_sba_and_triggers(dp).unwrap();
    for _ in 0..STACK_RESOLUTION_CAP {
        if game.stack.is_empty() {
            return;
        }
        game.resolve_top_of_stack(dp).unwrap();
        game.perform_sba_and_triggers(dp).unwrap();
    }
    if let Some(&top) = game.stack.last() {
        panic!("the stack never emptied: {STACK_RESOLUTION_CAP} resolutions, and {} on top", get_effective_name(game, top));
    }
}

/// How many objects [`resolve_all`] resolves before it panics: only a stack
/// that never empties comes near it, so it sits far above any real board.
const STACK_RESOLUTION_CAP: usize = 100;

/// Resolve `effect` for `player` at `targets`, the way a spell would. Puts
/// one fixture card into `player`'s hand as the source, which a count of the
/// game's objects or of that hand includes, and returns it.
pub fn resolve_for(
    game: &mut GameState,
    player: PlayerId,
    effect: &Effect,
    targets: Vec<ObjectOrPlayerId>,
    dp: &dyn DecisionProvider,
) -> ObjectId {
    let source = put_in_hand(game, fixture_object(), player);
    let ctx = ResolutionContext { targets: ChosenTargets::one(targets), ..ResolutionContext::untargeted(source, player, GeneratedBy::Spell) };
    game.resolve_effect(effect, &ctx, dp).expect("resolving");
    source
}

/// [`resolve_for`], then the state-based actions and the triggers it leaves
/// put on the stack, as before the next priority (CR 117.5).
pub fn resolve_for_then_place_triggers(
    game: &mut GameState,
    player: PlayerId,
    effect: &Effect,
    targets: Vec<ObjectOrPlayerId>,
    dp: &dyn DecisionProvider,
) {
    resolve_for(game, player, effect, targets, dp);
    game.perform_sba_and_triggers(dp).expect("the state-based actions and triggers after it");
}

/// Resolve `effect` at `targets` as `source`'s, for `controller`: the source
/// is an object the test already placed.
pub fn resolve_as(
    game: &mut GameState,
    source: ObjectId,
    controller: PlayerId,
    effect: &Effect,
    targets: Vec<ObjectOrPlayerId>,
    dp: &dyn DecisionProvider,
) {
    let ctx = ResolutionContext { targets: ChosenTargets::one(targets), ..ResolutionContext::untargeted(source, controller, GeneratedBy::Spell) };
    game.resolve_effect(effect, &ctx, dp).expect("resolving");
}

/// Words of Worship's ability resolved as `words`'s for `player`, never
/// activated: no cost paid, nothing on the stack.
pub fn resolve_words_of_worship(game: &mut GameState, words: ObjectId, player: PlayerId, dp: &dyn DecisionProvider) {
    let effect = words_of_worship().abilities[0].effect.clone();
    resolve_as(game, words, player, &effect, Vec::new(), dp);
}

/// `player` draws a card, the way a spell's "draw a card" would make them.
pub fn draw_one(game: &mut GameState, player: PlayerId, dp: &dyn DecisionProvider) {
    let effect = Effect::Atom(Primitive::DrawCards(AmountExpr::Fixed(1)), EffectRecipient::Controller);
    resolve_for(game, player, &effect, vec![], dp);
}

/// `card` put in `controller`'s hand and its spell abilities resolved for
/// `controller` at `targets`, never cast: no stack, no costs. Returns the
/// card, which stays in hand.
pub fn resolve_uncast_from_hand(game: &mut GameState, card: Arc<CardData>, controller: PlayerId, targets: Vec<ObjectOrPlayerId>) -> ObjectId {
    resolve_uncast_from_hand_answering(game, card, controller, targets, &test_dp())
}

/// [`resolve_uncast_from_hand`], with `dp` answering what the resolution asks.
pub fn resolve_uncast_from_hand_answering(
    game: &mut GameState,
    card: Arc<CardData>,
    controller: PlayerId,
    targets: Vec<ObjectOrPlayerId>,
    dp: &dyn DecisionProvider,
) -> ObjectId {
    let id = put_in_hand(game, card.clone(), controller);
    let ctx = ResolutionContext { targets: ChosenTargets::one(targets), ..ResolutionContext::untargeted(id, controller, GeneratedBy::Spell) };
    let spell = spell_effect(&card.abilities).expect("a spell");
    game.resolve_effect(&spell, &ctx, dp).expect("resolving");
    id
}

/// `card`'s spell abilities resolved for `controller` at `targets`,
/// never cast: the source is a spell object in no zone's collection, the
/// stack object a resolution names, with no card in a hand to count.
///
/// Returns that object.
pub fn resolve_uncast_on_the_stack(game: &mut GameState, card: Arc<CardData>, controller: PlayerId, targets: Vec<ObjectOrPlayerId>) -> ObjectId {
    resolve_uncast_on_the_stack_answering(game, card, controller, targets, &test_dp())
}

/// [`resolve_uncast_on_the_stack`], with `dp` answering what the resolution
/// asks.
pub fn resolve_uncast_on_the_stack_answering(
    game: &mut GameState,
    card: Arc<CardData>,
    controller: PlayerId,
    targets: Vec<ObjectOrPlayerId>,
    dp: &dyn DecisionProvider,
) -> ObjectId {
    let id = game.add_object(GameObject::new(card.clone(), controller, Zone::Stack));
    let ctx = ResolutionContext { targets: ChosenTargets::one(targets), ..ResolutionContext::untargeted(id, controller, GeneratedBy::Spell) };
    let spell = spell_effect(&card.abilities).expect("a spell");
    game.resolve_effect(&spell, &ctx, dp).expect("resolving");
    id
}

/// The next CR 117.5 moment: state-based actions until none apply, then every
/// pending trigger onto the stack.
pub fn place_triggers(game: &mut GameState, dp: &dyn DecisionProvider) {
    game.perform_sba_and_triggers(dp).expect("placing");
}

pub fn resolve_top(game: &mut GameState, dp: &dyn DecisionProvider) {
    game.resolve_top_of_stack(dp).expect("resolving");
}

/// One state-based check; reports whether it did anything (CR 704.3).
pub fn sba(game: &mut GameState, dp: &dyn DecisionProvider) -> bool {
    game.check_state_based_actions(dp).expect("checking state-based actions")
}
