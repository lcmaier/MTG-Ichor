//! Shared test helpers, visible to both `src/` unit tests and `tests/` integration tests.
//!
//! # Why this lives in the library
//!
//! Integration tests in `mtgsim/tests/` link the crate as an external dependency, so
//! they cannot see `#[cfg(test)]` items in `src/`. Unit tests inside `src/` cannot see
//! `tests/common/mod.rs`. Nothing shared can live in either place, so the helpers had
//! forked — the same "place a vanilla creature" and "build a Forest" code existed in
//! several modules with subtly different bodies.
//!
//! The module is gated behind the `test-support` feature, which the crate turns on for
//! itself via a dev-dependency on itself (see `Cargo.toml`). `cargo test` and
//! `cargo build --all-targets` enable it; a plain `cargo build`/`cargo build --release`
//! does not, so none of this ships in a release artifact.
//!
//! # The two battlefield-placement idioms are NOT interchangeable
//!
//! [`put_on_battlefield`] routes through [`place_on_battlefield`], the entry's
//! performer (`GameState::perform_entry`), with the [`EnterMods`] its own
//! intrinsic abilities give it, so CR 306.5b's loyalty counters and
//! `register_static_effects` both fire and the arrival is announced.
//! [`place_bare`] inserts a [`PermanentState`] directly and does none of it —
//! which is what a fixture wants when the test counts the events its own action
//! emitted.
//!
//! Existing tests depend on the difference: the combat tests place vanilla creatures with
//! no static abilities and no ETB counters, and registering effects for them would put
//! rows in the continuous-effects registry that those tests do not expect. Do not
//! "simplify" these into one function — pick the one whose hooks the test actually wants.

use std::sync::Arc;

use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::cards::random_deck::random_deck;
use crate::cards::registry::CardRegistry;
use crate::engine::actions::GameAction;
use crate::state::game::{Game, RandomStreams};
use crate::state::game_config::GameConfig;
use crate::objects::card_data::{AbilityDef, AbilityType, CardData, CardDataBuilder};
use crate::objects::object::GameObject;
use crate::state::battlefield::{AttackTarget, AttackingInfo, PermanentState, BlockingInfo};
use crate::state::game_state::{GameState, Phase, PhaseType};
use crate::types::card_types::{ArtifactType, CardType, CreatureType, EnchantmentType, LandType, Subtype, Supertype};
use crate::types::colors::Color;
use crate::types::effects::{AmountExpr, Effect, EffectRecipient, ObjectFilter, PlayerRef, Primitive, SelectionFilter, TargetCount, TokenDef};
use crate::types::ids::{AbilityId, ObjectId, PlayerId, new_ability_id};
use crate::types::keywords::KeywordFlag;
use crate::types::mana::{ManaCost, ManaSpent, ManaType};
use crate::engine::actions::ActionContext;
use crate::engine::layers::types::{
    ObjectSet, ContinuousEffect, EffectId, EffectModification, EffectOrigin, Layer, Timestamp,
};
use crate::types::effects::Duration;
use crate::types::zones::Zone;
use crate::decision::question::{DecisionContext, DecisionOption};
use crate::decision::provider::{DecisionProvider, ScriptedDecisionProvider, SeatMode};
use crate::state::trace::{TraceHandle, TraceSink};

// ---------------------------------------------------------------------------
// Game setup
// ---------------------------------------------------------------------------

/// Create a minimal two-player game in precombat main phase with player 0 active,
/// recording its events (`GameState::record_events`).
pub fn setup_two_player_game() -> GameState {
    setup_game(2)
}

/// The N-player form of [`setup_two_player_game`]: `num_players` players, in
/// precombat main phase, player 0 active.
///
/// Anything that reads the *player set* rather than "me and the other one"
/// needs a board wider than two to be tested at all — CR 302.6's window spans
/// every opponent's turn, and three of them is a different answer from one.
pub fn setup_game(num_players: usize) -> GameState {
    let mut game = GameState::new(num_players, 20);
    game.set_turn_position(Phase::new(PhaseType::Precombat));
    game.active_player = 0;
    game.record_events();
    game
}

/// `fuzz_games`' game `game_seed` on the Commander board, four 100-card decks
/// at 40 life, dealt and shuffled but not set up, with the seed its agents draw
/// from (`RandomStreams`): the clone instruments' games. The caller builds its
/// provider from that seed and sets the game up with it. Unlike `fuzz_games`,
/// the first player draws (`GameConfig::test`).
pub fn deal_commander_game(registry: &CardRegistry, game_seed: u64) -> (Game, u64) {
    let mut deck_rng = StdRng::seed_from_u64(game_seed);
    let RandomStreams { game: shuffle_seed, agents } = RandomStreams::from_seed(game_seed);
    let decks = (0..4).map(|_| random_deck(registry, &mut deck_rng, &[], 1, 100)).collect();
    let mut config = GameConfig::test();
    config.starting_life = 40;
    let mut game = Game::new(config, decks).expect("game creation");
    game.reseed(shuffle_seed);
    (game, agents)
}

/// `n` 1/1 Goblin tokens for each seat, one creation event per seat:
/// `fuzz_games --tokens`' board.
pub fn create_goblins_for_each_seat(game: &mut GameState, n: usize, dp: &dyn DecisionProvider) {
    for controller in 0..game.players.len() {
        let create = GameAction::CreateTokens { defs: vec![TokenDef::creature(1, 1, &[Color::Red], &[CreatureType::Goblin]); n], controller, attacking: None };
        game.execute_action(create, &ActionContext::new(dp)).expect("creating the Goblins");
    }
}

/// Calls `hook` with the board and the prompt at every prompt, then asks `D`:
/// the clone instruments' reading point, inside `ManaWindowStop` so it sees
/// what reaches the agent.
///
/// **Every prompt it sees is a decision** under a seat that does not stop at
/// every priority point (the random agent's): `decision::ask` answers a prompt
/// with one legal answer itself, and only such a seat is shown a `Pass`-only
/// priority prompt (`engine::priority`).
pub struct AtEachPrompt<D, F> {
    inner: D,
    hook: F,
}

impl<D, F: Fn(&GameState, &DecisionContext)> AtEachPrompt<D, F> {
    pub fn new(inner: D, hook: F) -> Self {
        AtEachPrompt { inner, hook }
    }
}

impl<D: DecisionProvider, F: Fn(&GameState, &DecisionContext)> DecisionProvider for AtEachPrompt<D, F> {
    fn pick_n(&self, game: &GameState, player: PlayerId, context: &DecisionContext, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        (self.hook)(game, context);
        self.inner.pick_n(game, player, context, options, bounds)
    }

    fn pick_number(&self, game: &GameState, player: PlayerId, context: &DecisionContext, min: u64, max: u64) -> u64 {
        (self.hook)(game, context);
        self.inner.pick_number(game, player, context, min, max)
    }

    fn allocate(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &DecisionContext,
        total: u64,
        buckets: &[DecisionOption],
        per_bucket_mins: &[u64],
        per_bucket_maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        (self.hook)(game, context);
        self.inner.allocate(game, player, context, total, buckets, per_bucket_mins, per_bucket_maxs)
    }

    fn choose_ordering(&self, game: &GameState, player: PlayerId, context: &DecisionContext, items: &[DecisionOption]) -> Vec<usize> {
        (self.hook)(game, context);
        self.inner.choose_ordering(game, player, context, items)
    }

    fn seat_mode(&self, player: PlayerId) -> SeatMode {
        self.inner.seat_mode(player)
    }
}

/// Make `player` the active player, as though the natural rotation had reached
/// them.
///
/// **Two fields, because CR 500.7 made them two facts.** `active_player` is
/// whose turn it is; `turn_rotation` is where the natural rotation has got to,
/// and an extra turn moves the first without the second. A fixture that writes
/// only `active_player` and then crosses a turn boundary gets that player's
/// turn a second time, which reads as "the untap step ran for the wrong
/// player" three assertions later.
///
/// Only for fixtures that go on to cross a turn boundary; a test that sets the
/// active player to check a priority or targeting question never asks the
/// rotation anything.
pub fn set_active_player(game: &mut GameState, player: PlayerId) {
    game.active_player = player;
    game.turn_rotation = player;
}

/// Advance `game` to the beginning of the next player's turn.
///
/// Walks the real phase machinery, so everything a turn transition records —
/// untaps, the CR 302.6 turn-start clock — is recorded the way a game records
/// it. Assigning `turn_number` directly does not.
pub fn pass_turn(game: &mut GameState) {
    pass_turn_within(game, TURN_STEP_CAP);
}

/// How many steps [`pass_turn`] walks before it calls a turn stuck: a turn
/// is about a dozen, and each extra combat phase (CR 500.8) adds up to six
/// (CR 506.1).
const TURN_STEP_CAP: usize = 200;

/// [`pass_turn`] with its cap given. A failure names the cap and where the
/// walk was, so a test that fails here reads as a stuck turn and not as its
/// own assertion.
fn pass_turn_within(game: &mut GameState, cap: usize) {
    let start = game.turn_number;
    let mut last_steps = std::collections::VecDeque::with_capacity(8);
    for _ in 0..cap {
        let at = (game.phase.phase_type, game.phase.step);
        let landed = game
            .advance_turn(&test_dp())
            .unwrap_or_else(|err| panic!("pass_turn: turn {start} could not leave {at:?}: {err}"));
        if game.turn_number > start {
            return;
        }
        if last_steps.len() == 8 {
            last_steps.pop_front();
        }
        last_steps.push_back(landed);
    }
    panic!("pass_turn hit its {cap}-step cap: turn {start} never ended; its last steps were {last_steps:?}");
}

/// A no-op decision provider for tests that never reach a choice point.
pub fn test_dp() -> ScriptedDecisionProvider {
    ScriptedDecisionProvider::new()
}

/// A no-op [`ActionContext`] for tests that never reach a replacement choice.
///
/// `ActionContext` borrows its `DecisionProvider`, so a helper that returns one
/// has to own the provider somewhere. This leaks a fresh
/// `ScriptedDecisionProvider` per call — a few dozen bytes each, in a test
/// binary, behind the `test-support` feature that release builds turn off.
///
/// **Fresh rather than shared, on purpose.** A single shared provider would let
/// one test's scripted expectations leak into the next test that borrowed it.
///
/// If your test needs to script a choice, do not use this: build
/// `ActionContext::new(&dp)` against a provider you own and can enqueue onto.
pub fn test_ctx() -> ActionContext<'static> {
    ActionContext::new(Box::leak(Box::new(ScriptedDecisionProvider::new())))
}

/// [`test_ctx`] with a spell's effect as the cause: `source` the spell, its
/// owner the controller. What a test proposing a spell's own instruction
/// names, so a pattern on "the result of an effect" (CR 122.1c) or a source
/// filter sees one.
pub fn effect_ctx(game: &GameState, source: ObjectId) -> ActionContext<'static> {
    let controller = game.objects.get(&source).map_or(0, |o| o.owner);
    let resolution = crate::engine::resolve::ResolutionContext::untargeted(
        source,
        controller,
        crate::events::cause::GeneratedBy::Spell,
    );
    ActionContext::resolving(Box::leak(Box::new(ScriptedDecisionProvider::new())), &resolution)
}

/// [`test_ctx`] with a state-based action as the cause.
pub fn state_based_ctx(action: crate::events::cause::StateBasedAction) -> ActionContext<'static> {
    ActionContext::state_based(Box::leak(Box::new(ScriptedDecisionProvider::new())), action)
}

// ---------------------------------------------------------------------------
// Card factories
//
// These are deliberately built inline rather than pulled from `CardRegistry`, so a
// test's fixture does not change under it when a real card definition is edited.
// ---------------------------------------------------------------------------

/// Basic Forest: `{T}: Add {G}`.
pub fn forest() -> Arc<CardData> {
    CardDataBuilder::new("Forest")
        .card_type(CardType::Land)
        .supertype(Supertype::Basic)
        .subtype(Subtype::Land(LandType::Forest))
        .mana_ability_single(ManaType::Green)
        .build()
}

/// Lightning Bolt: `{R}`, deal 3 damage to any target.
pub fn lightning_bolt() -> Arc<CardData> {
    CardDataBuilder::new("Lightning Bolt")
        .card_type(CardType::Instant)
        .color(Color::Red)
        .mana_cost(ManaCost::build(&[ManaType::Red], 0))
        .ability(AbilityDef::new(
            AbilityType::Spell,
            "Lightning Bolt deals 3 damage to any target.",
            Effect::Atom(
                Primitive::DealDamage { amount: AmountExpr::Fixed(3), unpreventable: false },
                EffectRecipient::Target(SelectionFilter::Any, TargetCount::Exactly(1)),
            ),
        ).with_id(new_ability_id()))
        .build()
}

/// Pacifism: `{1}{W}` Aura enchanting a creature.
pub fn pacifism() -> Arc<CardData> {
    CardDataBuilder::new("Pacifism")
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
/// in it — which SBA 704.5n resolves against the Aura's own controller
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

// ---------------------------------------------------------------------------
// Effects named by what they are, as a question offers them
// ---------------------------------------------------------------------------

/// The pending trigger of `source` that `pick` picks, as CR 603.3b's order
/// offers it. Exactly one must be picked.
fn pending_trigger(
    game: &GameState,
    source: ObjectId,
    pick: impl Fn(&crate::decision::question::TriggerOption) -> bool,
) -> crate::decision::question::DecisionOption {
    let picked: Vec<_> = game
        .pending_triggers
        .iter()
        .map(|trigger| game.trigger_option(trigger))
        .filter(|trigger| trigger.source.id == source && pick(trigger))
        .collect();
    let [trigger] = &picked[..] else { panic!("{} pending triggers of {source} picked: {picked:?}", picked.len()) };
    crate::decision::question::DecisionOption::Trigger(trigger.clone())
}

/// `source`'s pending triggers, each by what it is, in the order they
/// triggered.
pub fn pending_triggers_of(game: &GameState, source: ObjectId) -> Vec<crate::decision::question::DecisionOption> {
    game.pending_triggers
        .iter()
        .filter(|trigger| trigger.origin.source() == source)
        .map(|trigger| crate::decision::question::DecisionOption::Trigger(game.trigger_option(trigger)))
        .collect()
}

/// `source`'s pending trigger that `object` triggered (CR 603.2c).
pub fn pending_trigger_for(game: &GameState, source: ObjectId, object: ObjectId) -> crate::decision::question::DecisionOption {
    pending_trigger(game, source, |trigger| trigger.triggered_by.contains(&object))
}

/// `source`'s pending trigger of its ability at `place`, 1 for the first, as
/// the layers give its abilities.
pub fn pending_trigger_at_place(game: &GameState, source: ObjectId, place: usize) -> crate::decision::question::DecisionOption {
    let ability = ability_at(game, source, place);
    pending_trigger(game, source, |trigger| {
        matches!(trigger.ability, crate::decision::question::TriggeredAbility::OfItsSource { ability: of, .. } if of == ability.definition())
    })
}

/// `object`'s replacement ability at `place`, its first effect, as CR 616.1
/// offers it.
pub fn replacement_ability_of(game: &GameState, object: ObjectId, place: usize) -> crate::decision::question::DecisionOption {
    let ability = ability_at(game, object, place);
    crate::decision::question::DecisionOption::Replacement(crate::decision::question::ReplacementOption::Ability {
        object: game.object_ref(object).expect("an object in the store"),
        ability: ability.definition(),
        granted_by: game.granted_by(ability),
        effect_index: 0,
        read_as: crate::decision::question::AbilityAsRead(None),
    })
}

/// The replacement effect `counter` counters make on `object` (CR 122.1c/d/h).
pub fn counter_effect_of(
    game: &GameState,
    object: ObjectId,
    counter: crate::types::effects::CounterType,
) -> crate::decision::question::DecisionOption {
    crate::decision::question::DecisionOption::Replacement(crate::decision::question::ReplacementOption::Counter {
        object: game.object_ref(object).expect("an object in the store"),
        counter,
        effect: crate::engine::replacement::CounterEffectKind::Replacement,
    })
}

/// `id`'s ability at `place` as the layers give its abilities, 1 for the
/// first, as a scenario's `ability N` names it.
fn ability_at(game: &GameState, id: ObjectId, place: usize) -> crate::types::ids::AbilityId {
    crate::oracle::characteristics::get_effective_abilities(game, id)
        .get(place.checked_sub(1).expect("places count from 1"))
        .unwrap_or_else(|| panic!("{id} has no ability {place}"))
        .id
}

// ---------------------------------------------------------------------------
// Placement
// ---------------------------------------------------------------------------

/// A `DecisionProvider` that records the `DecisionKind` of every prompt and
/// answers each one with a nominated index.
///
/// **The complement of `ScriptedDecisionProvider`, not a replacement for it.**
/// A scripted provider with an empty queue panics on the first prompt, which is
/// the sharpest possible assertion that a path asks *nothing* — but it can
/// only say "none", never "exactly one, and it was this kind". Recording the
/// *kind* rather than a count is the part worth sharing: a test that asserts
/// "one prompt" passes just as well when the prompt was the wrong one.
///
/// **It never declines, and in a mana window that matters.** CR 605.3a's
/// window runs until the player declines, so a board with a spare untapped
/// source will be offered again after the cost is covered and this provider
/// will take it — including the activation's *own* source, whose `Cost::TapSelf`
/// the payment is about to owe (`codebase-state.md` item 83). Wrap it in
/// [`crate::autopilot::mana_window_stop::ManaWindowStop`] for any test that
/// activates an ability or casts a spell with mana sources to spare, as every
/// shipped client does; `prompts()` still counts what reached the recorder.
pub struct RecordingDecisionProvider {
    pick: usize,
    all: bool,
    /// The options a test named: what a prompt of two or more options picks.
    named: Vec<crate::decision::question::DecisionOption>,
    /// Each bucket a test named with its amount: what an allocation of two or
    /// more buckets gives.
    amounts: Vec<(crate::decision::question::DecisionOption, u64)>,
    /// The items a test named, first first: what an order of two or more
    /// gives.
    order: Vec<crate::decision::question::DecisionOption>,
    seen: std::cell::RefCell<Vec<String>>,
    mode: SeatMode,
}

impl RecordingDecisionProvider {
    /// Answer every `pick_n` with `index`, clamped to the options offered.
    pub fn picking(index: usize) -> Self {
        RecordingDecisionProvider {
            pick: index,
            all: false,
            named: Vec::new(),
            amounts: Vec::new(),
            order: Vec::new(),
            seen: std::cell::RefCell::new(Vec::new()),
            mode: SeatMode::default(),
        }
    }

    /// Answer a `pick_n` of two or more options with the ones `named` names
    /// that it offers, first named first, wherever the engine lists them, and
    /// refuse one that offers too few; a lone option is taken, as
    /// [`Self::picking`] takes it. For a test whose outcome turns on which
    /// option it took, so that a change to the list's order cannot change
    /// what it chose.
    pub fn choosing(named: impl IntoIterator<Item = crate::decision::question::DecisionOption>) -> Self {
        RecordingDecisionProvider { named: named.into_iter().collect(), ..Self::picking(0) }
    }

    /// Answer an allocation of two or more buckets with each named bucket's
    /// amount, and every other bucket none.
    pub fn allocating(amounts: impl IntoIterator<Item = (crate::decision::question::DecisionOption, u64)>) -> Self {
        RecordingDecisionProvider { amounts: amounts.into_iter().collect(), ..Self::picking(0) }
    }

    /// Answer an order of two or more items with `order`, first first,
    /// wherever the engine lists them; every item offered must be named.
    pub fn ordering(mut self, order: impl IntoIterator<Item = crate::decision::question::DecisionOption>) -> Self {
        self.order = order.into_iter().collect();
        self
    }

    /// Answer every `pick_n` by taking **everything offered**, up to the bound.
    ///
    /// **The one that catches an over-permissive candidate list**, which
    /// [`Self::picking`] structurally cannot: a rule that should have removed an
    /// option leaves it somewhere in the list, and a provider that always takes
    /// index 0 only notices when the wrongly-offered option happens to be first
    /// (`phase_rc5_integration_test`'s CR 614.13a tests are the case).
    pub fn picking_all() -> Self {
        RecordingDecisionProvider { all: true, ..Self::picking(0) }
    }

    /// Be asked at every priority point, `Pass` alone included, so the
    /// recording shows who received priority and not only who had a choice.
    pub fn stopping_at_every_priority_point(mut self) -> Self {
        self.mode.asked_when_only_pass_is_legal = true;
        self
    }

    /// The kinds seen so far, each as `DecisionKind::as_str` spells it, in
    /// prompt order.
    pub fn kinds(&self) -> Vec<String> {
        self.seen.borrow().clone()
    }

    /// How many prompts have been asked.
    pub fn prompts(&self) -> usize {
        self.seen.borrow().len()
    }
}

impl DecisionProvider for RecordingDecisionProvider {
    fn pick_n(
        &self,
        game: &GameState,
        _player: PlayerId,
        ctx: &crate::decision::question::DecisionContext,
        options: &[crate::decision::question::DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        self.seen.borrow_mut().push(ctx.kind.as_str().to_string());
        if self.all {
            return (0..options.len().min(bounds.1)).collect();
        }
        if !self.named.is_empty() && options.len() > 1 {
            let mut picks: Vec<usize> = Vec::new();
            for wanted in &self.named {
                if picks.len() == bounds.1 {
                    break;
                }
                if let Some(at) = crate::decision::question::position_of_option(options, game, wanted, &picks) {
                    picks.push(at);
                }
            }
            assert!(
                picks.len() >= bounds.0,
                "RecordingDecisionProvider::choosing: {} offers {:?} and names too few of them",
                ctx.kind.as_str(),
                options.iter().map(|o| o.as_logged(game)).collect::<Vec<_>>(),
            );
            return picks;
        }
        vec![self.pick.min(options.len().saturating_sub(1))]
    }

    fn pick_number(
        &self,
        _game: &GameState,
        _player: PlayerId,
        _ctx: &crate::decision::question::DecisionContext,
        min: u64,
        _max: u64,
    ) -> u64 {
        self.seen.borrow_mut().push("pick_number".to_string());
        min
    }

    fn allocate(
        &self,
        game: &GameState,
        _player: PlayerId,
        _ctx: &crate::decision::question::DecisionContext,
        total: u64,
        buckets: &[crate::decision::question::DecisionOption],
        _per_bucket_mins: &[u64],
        per_bucket_maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        self.seen.borrow_mut().push("allocate".to_string());
        if !self.amounts.is_empty() && buckets.len() > 1 {
            let mut given = vec![0; buckets.len()];
            let mut taken: Vec<usize> = Vec::new();
            for (wanted, amount) in &self.amounts {
                if let Some(at) = crate::decision::question::position_of_option(buckets, game, wanted, &taken) {
                    given[at] = *amount;
                    taken.push(at);
                }
            }
            return given;
        }
        // Greedy in bucket order, respecting each maximum. Dumping the whole
        // total into bucket 0 was legal only while every test's pool had one
        // type in it; a two-color pool has a bucket whose maximum is zero
        // (`ask_choose_mana_to_pay_generic` clamps each to what the pips
        // leave over), and the asker asserts against it.
        let mut out = vec![0; buckets.len()];
        let mut left = total;
        for (i, slot) in out.iter_mut().enumerate() {
            let cap = per_bucket_maxs.map_or(left, |m| m[i].min(left));
            *slot = cap;
            left -= cap;
        }
        out
    }

    fn choose_ordering(
        &self,
        game: &GameState,
        _player: PlayerId,
        ctx: &crate::decision::question::DecisionContext,
        items: &[crate::decision::question::DecisionOption],
    ) -> Vec<usize> {
        // The kind, as `pick_n` records it: an ordering prompt is a decision
        // site too, and "one prompt, of the right kind" is the assertion.
        self.seen.borrow_mut().push(ctx.kind.as_str().to_string());
        if !self.order.is_empty() && items.len() > 1 {
            let mut placed: Vec<usize> = Vec::new();
            for wanted in &self.order {
                if let Some(at) = crate::decision::question::position_of_option(items, game, wanted, &placed) {
                    placed.push(at);
                }
            }
            assert_eq!(
                placed.len(),
                items.len(),
                "RecordingDecisionProvider::ordering: {} offers {:?} and the order names {:?}",
                ctx.kind.as_str(),
                items.iter().map(|o| o.as_logged(game)).collect::<Vec<_>>(),
                self.order.iter().map(|o| o.as_logged(game)).collect::<Vec<_>>(),
            );
            return placed;
        }
        (0..items.len()).collect()
    }

    fn seat_mode(&self, _player: PlayerId) -> SeatMode {
        self.mode
    }
}

/// A provider that passes at every priority prompt and records what the
/// stack and the pending-trigger queue held at the **first** one — CR 117.5's
/// "before any player gets priority" made observable, so it stops at every
/// priority point rather than at the first with a choice. Every other prompt
/// takes its minimum, in order.
pub struct StackWatcher {
    first: std::cell::RefCell<Option<(usize, usize)>>,
}

impl StackWatcher {
    pub fn new() -> Self {
        StackWatcher { first: std::cell::RefCell::new(None) }
    }

    /// `(stack length, pending triggers)` at the first priority prompt.
    pub fn at_first_prompt(&self) -> (usize, usize) {
        self.first.borrow().expect("a priority prompt was asked")
    }
}

impl Default for StackWatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl DecisionProvider for StackWatcher {
    fn pick_n(
        &self,
        game: &GameState,
        _player: PlayerId,
        context: &crate::decision::question::DecisionContext,
        options: &[crate::decision::question::DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        if matches!(context.kind, crate::decision::question::DecisionKind::ChoosePriorityAction)
            && self.first.borrow().is_none()
        {
            *self.first.borrow_mut() = Some((game.stack.len(), game.pending_triggers.len()));
        }
        (0..bounds.0.max(1).min(options.len())).collect()
    }

    fn pick_number(
        &self,
        _: &GameState,
        _: PlayerId,
        _: &crate::decision::question::DecisionContext,
        min: u64,
        _: u64,
    ) -> u64 {
        min
    }

    fn allocate(
        &self,
        _: &GameState,
        _: PlayerId,
        _: &crate::decision::question::DecisionContext,
        total: u64,
        buckets: &[crate::decision::question::DecisionOption],
        mins: &[u64],
        _: Option<&[u64]>,
    ) -> Vec<u64> {
        let mut out = mins.to_vec();
        let spent: u64 = out.iter().sum();
        if !buckets.is_empty() {
            out[0] += total.saturating_sub(spent);
        }
        out
    }

    fn choose_ordering(
        &self,
        _: &GameState,
        _: PlayerId,
        _: &crate::decision::question::DecisionContext,
        items: &[crate::decision::question::DecisionOption],
    ) -> Vec<usize> {
        (0..items.len()).collect()
    }

    fn seat_mode(&self, _player: PlayerId) -> SeatMode {
        SeatMode { asked_when_only_pass_is_legal: true }
    }
}

/// Hands every prompt to `inner` and records, prompt by prompt, its kind's
/// variant and what the engine said it rejected (`DecisionContext::rejected`):
/// what a test reads to see that a re-ask names the answer it would not take.
/// All four primitives record, since a re-ask may come through any of them.
pub struct RejectionRecorder<D> {
    inner: D,
    seen: std::cell::RefCell<Vec<(String, Option<crate::decision::question::Rejection>)>>,
}

impl<D: DecisionProvider> RejectionRecorder<D> {
    pub fn new(inner: D) -> Self {
        RejectionRecorder { inner, seen: std::cell::RefCell::new(Vec::new()) }
    }

    /// What each prompt of kind `kind`, as `DecisionKind::as_str` spells it,
    /// rejected, in the order they were asked: `None` where it rejected
    /// nothing.
    pub fn rejected_at(&self, kind: &str) -> Vec<Option<crate::decision::question::Rejection>> {
        self.seen.borrow().iter().filter(|(seen, _)| seen == kind).map(|(_, rejected)| rejected.clone()).collect()
    }

    fn record(&self, context: &crate::decision::question::DecisionContext) {
        self.seen.borrow_mut().push((context.kind.as_str().to_string(), context.rejected.clone()));
    }
}

impl<D: DecisionProvider> DecisionProvider for RejectionRecorder<D> {
    fn pick_n(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &crate::decision::question::DecisionContext,
        options: &[crate::decision::question::DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        self.record(context);
        self.inner.pick_n(game, player, context, options, bounds)
    }

    fn pick_number(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &crate::decision::question::DecisionContext,
        min: u64,
        max: u64,
    ) -> u64 {
        self.record(context);
        self.inner.pick_number(game, player, context, min, max)
    }

    fn allocate(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &crate::decision::question::DecisionContext,
        total: u64,
        buckets: &[crate::decision::question::DecisionOption],
        mins: &[u64],
        maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        self.record(context);
        self.inner.allocate(game, player, context, total, buckets, mins, maxs)
    }

    fn choose_ordering(
        &self,
        game: &GameState,
        player: PlayerId,
        context: &crate::decision::question::DecisionContext,
        items: &[crate::decision::question::DecisionOption],
    ) -> Vec<usize> {
        self.record(context);
        self.inner.choose_ordering(game, player, context, items)
    }

    fn seat_mode(&self, player: PlayerId) -> SeatMode {
        self.inner.seat_mode(player)
    }
}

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

/// [`put_on_battlefield`] with an owner and a CR 110.2b default controller that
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

// ---------------------------------------------------------------------------
// Libraries
// ---------------------------------------------------------------------------

/// Give a player some dummy cards in their library (for draw effects).
pub fn fill_library(game: &mut GameState, player: PlayerId, count: usize) {
    for _ in 0..count {
        let card = CardDataBuilder::new("Dummy Card").build();
        let obj = GameObject::new(card, player, Zone::Library);
        let id = game.add_object(obj);
        game.players[player].library.push(id);
    }
}

/// Give every player enough Forests in their library not to deck out during draw steps.
pub fn stock_libraries(game: &mut GameState, cards_per_player: usize) {
    let num_players = game.num_players();
    for pid in 0..num_players {
        for _ in 0..cards_per_player {
            let obj = GameObject::in_library(forest(), pid);
            let id = game.add_object(obj);
            game.players[pid].library.push(id);
        }
    }
}

// ---------------------------------------------------------------------------
// Combat state
//
// These write combat state directly rather than going through the combat engine, so a
// test can set up a specific board without replaying a whole declare-attackers step.
// ---------------------------------------------------------------------------

/// Mark a permanent as attacking a player.
pub fn set_attacking(game: &mut GameState, id: ObjectId, target_player: PlayerId) {
    if let Some(entry) = game.battlefield.get_mut(&id) {
        entry.attacking = Some(AttackingInfo {
            target: AttackTarget::Player(target_player),
            is_blocked: false,
            blocked_by: Vec::new(),
        });
    }
}

/// Mark an attacker as blocked by the given blockers. No-op if it is not attacking.
pub fn set_blocked_by(game: &mut GameState, attacker: ObjectId, blockers: Vec<ObjectId>) {
    if let Some(entry) = game.battlefield.get_mut(&attacker)
        && let Some(ref mut info) = entry.attacking {
        info.is_blocked = true;
        info.blocked_by = blockers;
    }
}

/// Mark a permanent as blocking the given attackers.
pub fn set_blocking(game: &mut GameState, blocker: ObjectId, blocking: Vec<ObjectId>) {
    if let Some(entry) = game.battlefield.get_mut(&blocker) {
        entry.blocking = Some(BlockingInfo { blocking });
    }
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

// ---------------------------------------------------------------------------
// Continuous-effect rows
//
// These exist so that adding a field to `ContinuousEffect` breaks one function
// instead of thirty struct literals scattered across four test modules.
// ---------------------------------------------------------------------------

/// One registry row applying to `id` alone, via [`ObjectSet::Fixed`].
///
/// The row is `EffectOrigin::Resolution` and `Duration::UntilEndOfTurn` — a pump-spell
/// shaped effect, not a static ability. Tests that need a static ability's origin (so the
/// CR 604.2 existence check has something to ask about) must build their own row.
pub fn registered(
    id: ObjectId,
    layer: Layer,
    timestamp: Timestamp,
    modification: EffectModification,
) -> ContinuousEffect {
    ContinuousEffect {
        id: EffectId::UNASSIGNED,
        source: id,
        origin: EffectOrigin::Resolution,
        layer,
        duration: Duration::UntilEndOfTurn,
        controller: 0,
        created_on_turn: 1,
        timestamp,
        affected_objects: ObjectSet::Fixed(vec![id]),
        modification,
    }
}

/// As [`registered`], but selecting the source through [`ObjectSet::SourceOnly`].
///
/// `SourceOnly` and `Fixed(vec![source])` agree in `affected_members` when the source is
/// the only member, so the two are interchangeable *today*. They are kept as separate
/// constructors anyway: they are different enum variants, and a test that was written
/// against one should not silently start exercising the other.
pub fn registered_source_only(
    source: ObjectId,
    layer: Layer,
    timestamp: Timestamp,
    modification: EffectModification,
) -> ContinuousEffect {
    ContinuousEffect {
        affected_objects: ObjectSet::SourceOnly,
        ..registered(source, layer, timestamp, modification)
    }
}

// ---------------------------------------------------------------------------
// Layer 6 helpers
// ---------------------------------------------------------------------------

/// The bounds a fixed count of targets announces, for a test that validates
/// a choice without announcing it; none for a recipient that is no instance
/// of "target", or a count only an announcement can read.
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
    AbilityDef::new(
        AbilityType::Static,
        "",
        effect,
    ).with_id(new_ability_id())
}

/// The spell ability (CR 113.3a) a fixture instant or sorcery carries:
/// `effect`, with no rules text and a fresh id.
pub fn textless_spell(effect: Effect) -> AbilityDef {
    AbilityDef::new(
        AbilityType::Spell,
        "",
        effect,
    ).with_id(new_ability_id())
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

/// `card`, a [`blue_instant`], in player 0's hand and cast for {U} on
/// whichever turn it is; `casting_answers` answers what casting it asks.
pub fn cast_blue_instant(game: &mut GameState, card: Arc<CardData>, casting_answers: ScriptedDecisionProvider) -> ObjectId {
    let id = put_in_hand(game, card, 0);
    game.players[0].mana_pool.add(ManaType::Blue, 1);
    game.cast_spell(0, id, &crate::autopilot::mana_window_stop::ManaWindowStop::new(casting_answers)).expect("castable for {U}");
    id
}

/// `card` in player 0's hand, cast on whichever turn it is from a pool of
/// exactly `pool`, with nothing asked while casting it.
pub fn cast_paying(game: &mut GameState, card: Arc<CardData>, pool: &[(ManaType, u64)]) -> ObjectId {
    let id = put_in_hand(game, card, 0);
    for (mana, amount) in pool {
        game.players[0].mana_pool.add(*mana, *amount);
    }
    let seat = crate::autopilot::mana_window_stop::ManaWindowStop::new(ScriptedDecisionProvider::new());
    game.cast_spell(0, id, &seat).expect("castable from exactly its cost");
    id
}

/// A game of `seats` players, each with twenty cards in their library, at
/// `active`'s turn.
pub fn game_of_seats_at_the_turn_of(seats: usize, active: PlayerId) -> GameState {
    let mut game = setup_game(seats);
    for seat in 0..seats {
        fill_library(&mut game, seat, 20);
    }
    for _ in 0..active {
        pass_turn(&mut game);
    }
    assert_eq!(game.active_player, active, "the board's turn");
    game
}

/// A creature named `name` with the given P/T carrying `ability` as printed
/// text, and no keywords.
pub fn creature_with_ability(name: &str, power: i32, toughness: i32, ability: AbilityDef) -> Arc<CardData> {
    CardDataBuilder::new(name)
        .card_type(CardType::Creature)
        .color(Color::Green)
        .mana_cost(ManaCost::build(&[ManaType::Green], 1))
        .power_toughness(power, toughness)
        .ability(ability)
        .build()
}

// ---------------------------------------------------------------------------
// CDA-phase helpers
// ---------------------------------------------------------------------------

/// A card with a name and a single card type, and nothing else.
///
/// Tarmogoyf counts card types in graveyards, so its tests need cheap one-type cards.
pub fn card_of_type(name: &str, card_type: CardType) -> Arc<CardData> {
    CardDataBuilder::new(name).card_type(card_type).build()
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
/// format, which `roadmap-v2.md` `game-formats`'s designation owns. This skips it, as a
/// test board skips building a deck.
pub fn put_in_command_zone(game: &mut GameState, card_data: Arc<CardData>, player: PlayerId) -> ObjectId {
    game.create_in_zone(GameObject::new(card_data, player, Zone::Command))
        .expect("create_in_zone refuses only the battlefield")
}

/// A state's whole outcome as `Debug` renders it, for a fork's replay check:
/// every field, less the ones a faithful replay may differ in that are no part
/// of the game. Those are the diagnostics, which count the work; the layer
/// memo, which a resumed branch fills again; and the instruments' handles, the
/// event recorder's naming its branch, the trace, the dispatch audit and the
/// decision log. Blanked on a clone, so a field the state gains is compared
/// with no edit here.
pub fn replay_outcome(state: &GameState) -> String {
    let mut outcome = state.clone();
    outcome.diagnostics = crate::state::diagnostics::Diagnostics::default();
    outcome.layer_memo = crate::state::layer_memo::LayerMemo::default();
    outcome.events = crate::events::event::EventWindow::new();
    outcome.trace = None;
    outcome.dispatch_audit = None;
    outcome.decision_log = crate::state::decision_log::DecisionLogHandle::NONE;
    format!("{outcome:?}")
}

/// Cytoshape resolving under seat 0: `target` becomes a copy of `donor` until
/// end of turn, through a copy row that names `target` (CR 707.2). The donor
/// is chosen by identity, and any prompt but that choice fails the test.
pub fn copy_onto(game: &mut GameState, target: ObjectId, donor: ObjectId) {
    struct PickById(ObjectId);
    impl DecisionProvider for PickById {
        fn pick_n(
            &self,
            _game: &GameState,
            _player: PlayerId,
            ctx: &DecisionContext,
            options: &[DecisionOption],
            _bounds: (usize, usize),
        ) -> Vec<usize> {
            assert!(
                matches!(ctx.kind, crate::decision::question::DecisionKind::ChooseCopySource { .. }),
                "unexpected prompt: {:?}",
                ctx.kind
            );
            let offered = options.iter().position(|o| matches!(o, DecisionOption::Object(id) if *id == self.0));
            vec![offered.unwrap_or_else(|| panic!("the donor was not offered"))]
        }
        fn pick_number(&self, _g: &GameState, _p: PlayerId, _c: &DecisionContext, min: u64, _max: u64) -> u64 {
            min
        }
        fn allocate(
            &self,
            _g: &GameState,
            _p: PlayerId,
            _c: &DecisionContext,
            total: u64,
            buckets: &[DecisionOption],
            _mins: &[u64],
            _maxs: Option<&[u64]>,
        ) -> Vec<u64> {
            let mut out = vec![0; buckets.len()];
            if let Some(first) = out.first_mut() {
                *first = total;
            }
            out
        }
        fn choose_ordering(&self, _g: &GameState, _p: PlayerId, _c: &DecisionContext, items: &[DecisionOption]) -> Vec<usize> {
            (0..items.len()).collect()
        }
    }
    let card = crate::cards::printings::cytoshape();
    // The spell itself off the battlefield: the resolution's source is the
    // stack object (`copy-effects-architecture.md` §5.3).
    let spell = game.add_object(GameObject::new(card.clone(), 0, Zone::Stack));
    let ctx = crate::engine::resolve::ResolutionContext {
        source: spell,
        ability_source: None,
        controller: 0,
        generated_by: crate::events::cause::GeneratedBy::Spell,
        targets: crate::engine::targeting::ChosenTargets::one(vec![crate::types::ids::ObjectOrPlayerId::Object(target)]),
        replaced_event: None,
        trigger: None,
    };
    game.resolve_effect(&card.abilities[0].effect, &ctx, &PickById(donor))
        .unwrap_or_else(|err| panic!("Cytoshape did not resolve: {err}"));
}

/// `id` becomes a permanent under `controller` with `mods`, by fiat: the
/// entry's performer with no proposal before it, so no replacement effect
/// sees it, announced as caused by the harness (`EventCause::Harness`). What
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

// ---------------------------------------------------------------------------
// The trace sink, for a test that wants its own spine
// ---------------------------------------------------------------------------

/// A trace sink over a buffer the test can read back — `state::trace`'s
/// third consumer, and how a page's spine is regenerated after a refactor:
/// install one on the board a `// COVERS:` test builds, run the test, hand
/// [`Self::lines`] to `plans/trace_spine.py`.
pub struct TraceBuffer {
    memory: crate::state::trace::TraceMemory,
    sink: std::sync::Arc<TraceSink>,
}

impl TraceBuffer {
    /// Every line written so far, flushed first.
    pub fn lines(&self) -> Vec<String> {
        self.sink.flush().expect("trace flush");
        self.memory.text().lines().map(str::to_string).collect()
    }

    /// Every record written so far, read back.
    pub fn records(&self) -> Vec<crate::state::trace::TraceRecord> {
        self.sink.flush().expect("trace flush");
        crate::state::trace::TraceRecord::read_all(&self.memory.text()).expect("the sink's lines read back")
    }

    /// The lines whose `kind` is `kind`.
    pub fn of_kind(&self, kind: &str) -> Vec<String> {
        let tag = format!("\"kind\":\"{}\"", kind);
        self.lines().into_iter().filter(|l| l.contains(&tag)).collect()
    }

    /// The sink, for a second game that should share it.
    pub fn sink(&self) -> &std::sync::Arc<TraceSink> {
        &self.sink
    }
}

/// The game log's lines for the questions the engine answered without asking
/// (`events::unasked`), oldest first. The game must be recording.
pub fn not_asked(game: &GameState) -> Vec<String> {
    crate::words::display::format_event_log(game).into_iter().filter(|line| line.starts_with("NotAsked: ")).collect()
}

/// Panic unless the log says the engine answered `player`'s `kind` question
/// without asking, for the reason whose words `why` ends the line with.
pub fn assert_not_asked(game: &GameState, player: PlayerId, kind: &str, why: &str) {
    let lines = not_asked(game);
    let head = format!("NotAsked: P{player} {kind}");
    assert!(lines.iter().any(|line| line.starts_with(&head) && line.ends_with(why)), "no `{head} … {why}` among {lines:#?}");
}

/// Attach a buffer-backed sink to `game` and write its header. `label` is the
/// trace's own name for the board, usually the test's.
pub fn install_trace(game: &mut GameState, label: &str) -> TraceBuffer {
    let memory = crate::state::trace::TraceMemory::new();
    let sink = TraceSink::to_writer(memory.clone());
    game.install_trace(TraceHandle::new(&sink));
    game.trace_game(label, None);
    TraceBuffer { memory, sink }
}

/// Attach a file-backed sink to `game` — for regenerating a page's spine from
/// a test: `install_trace_file(&mut game, "target/traces/rd-2-a.jsonl", ..)`,
/// then `python plans/trace_spine.py` on the file.
pub fn install_trace_file(
    game: &mut GameState,
    path: impl AsRef<std::path::Path>,
    label: &str,
) -> std::sync::Arc<TraceSink> {
    if let Some(dir) = path.as_ref().parent() {
        std::fs::create_dir_all(dir).expect("trace directory");
    }
    let sink = TraceSink::to_file(path).expect("trace file");
    game.install_trace(TraceHandle::new(&sink));
    game.trace_game(label, None);
    sink
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cap's failure names itself and the steps it walked, so a stuck
    /// turn reads as one in a test's output.
    #[test]
    #[should_panic(expected = "pass_turn hit its 2-step cap: turn 1 never ended; its last steps were [(Combat, Some(BeginCombat)), (Combat, Some(DeclareAttackers))]")]
    fn a_turn_past_the_step_cap_fails_naming_the_cap_and_its_last_steps() {
        let mut game = setup_two_player_game();
        pass_turn_within(&mut game, 2);
    }

    /// The control: the same board ends its turn under the real cap.
    #[test]
    fn the_same_board_passes_its_turn_under_the_real_cap() {
        let mut game = setup_two_player_game();
        pass_turn(&mut game);
        assert_eq!(game.turn_number, 2);
    }
}
