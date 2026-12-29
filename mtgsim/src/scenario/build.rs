//! A [`Scenario`] built into a `Game` (`setup-architecture.md` §3): every
//! write through the engine's own doors, in file order, before the first
//! turn, and nothing emitted. §4.1's refusals are here, and §5.3's setup
//! actions resolved through the same table of names.

use std::sync::Arc;

use super::board::{Arrival, Attacked, CardLine, CardWord, LineKind, LineNumbered, NamedCard, PlayerWord, Scenario, SetupVerb, Targeted};
use super::error::{ScenarioError, ScenarioErrorKind};
use super::setup::{ResolvedSetupAction, SetupActions};
use super::text::{attackers_were_declared, declared_at, draw_step_skipped, in_combat_from, position_word};
use crate::engine::layers::compute::seed_frame;
use crate::state::history_log::{HistoryRow, RowFact, RowFrame, FIRST_TURN};
use crate::state::layer_memo::GatedWalkInput;
use crate::cards::registry::CardRegistry;
use crate::objects::card_data::{AbilityType, CardData};
use crate::objects::object::GameObject;
use crate::oracle::characteristics::{get_effective_abilities, get_effective_controller, get_effective_types};
use crate::state::battlefield::{AttackTarget, AttackingInfo, BlockingInfo, PermanentState};
use crate::state::game::{Game, RandomStreams};
use crate::state::game_config::GameConfig;
use crate::state::game_state::{AbilityRef, GameState, StepType};
use crate::state::history::PlayerHistory;
use crate::types::card_types::CardType;
use crate::types::history::{HistorySpan, TurnFact};
use crate::types::ids::{AbilityId, ObjectId, ObjectOrPlayerId, ObjectRef, PlayerId};
use crate::types::zones::Zone;
use crate::decision::question::PriorityAction;

/// The most seats a scenario builds. No rule caps players (CR 102.1), but
/// each seat is built with its state, so a typed number in the millions would
/// exhaust memory; the board editor's control stops here too.
pub const MOST_PLAYERS: usize = 99;

/// A scenario built: its board at rest, and its setup actions with every
/// name resolved. `game.resume(&SetupDriver::new(setup, &seats))` plays it,
/// the setup actions first.
pub struct BuiltScenario {
    pub game: Game,
    pub setup: SetupActions,
}

impl Scenario {
    /// Build the board this describes, at the start of `step`'s priority
    /// round with the active player to act; `Game::resume` plays it. Names
    /// are looked up in `registry`, then among its cards in development.
    pub fn build(&self, registry: &CardRegistry) -> Result<BuiltScenario, ScenarioError> {
        let mut loader = Loader::new(self)?;
        for line in &self.cards {
            loader.load_card_line(line, registry)?;
        }
        loader.load_player_words()?;
        loader.load_combat()?;
        loader.begin_turns(registry)?;
        loader.load_draw_step_counts()?;
        loader.load_this_turn_counts()?;
        let setup = loader.resolve_setup_actions()?;
        // A board at a priority point has announced every change of control.
        loader.state.settle_announced_controllers();
        let game = Game { state: loader.state, config: GameConfig { starting_life: self.starting_life, ..GameConfig::unrestricted() } };
        Ok(BuiltScenario { game, setup })
    }
}

/// An object the file created, and what a reference to it can match.
struct CreatedObject {
    line: usize,
    id: ObjectId,
    card: NamedCard,
    zone: Zone,
    commander: bool,
}

struct Loader<'s> {
    scenario: &'s Scenario,
    state: GameState,
    created: Vec<CreatedObject>,
    /// Combat words, applied once every permanent exists.
    attackers: Vec<(usize, ObjectId, &'s Attacked)>,
    blocked: Vec<(usize, ObjectId)>,
    blockers: Vec<(usize, ObjectId, &'s NamedCard)>,
    /// Whether each player's library lines are `shuffled`, once one is seen.
    shuffled: Vec<Option<bool>>,
}

/// A spell a scenario names as cast (`PlayerWord::Cast`), on its turn.
struct NamedCast {
    player: PlayerId,
    turn: u32,
    card: Arc<CardData>,
}

/// The card `name` names, among the registered cards and then those in
/// development.
fn registered_card(registry: &CardRegistry, name: &str, line: usize) -> Result<Arc<CardData>, ScenarioError> {
    registry.create(name).ok().or_else(|| registry.create_in_development(name)).ok_or_else(|| {
        ScenarioError::at(
            ScenarioErrorKind::NotACard,
            line,
            format!("{name} is not registered: names are exact, and a card the engine does not play yet goes in the list of cards in development"),
        )
    })
}

impl<'s> Loader<'s> {
    fn new(scenario: &'s Scenario) -> Result<Loader<'s>, ScenarioError> {
        let whole = |message: String| ScenarioError { kind: ScenarioErrorKind::Unreachable, line: None, message };
        if scenario.players < 2 {
            return Err(whole("a game has two players or more (CR 102.1)".to_string()));
        }
        if scenario.players > MOST_PLAYERS {
            return Err(whole(format!("the loader builds {MOST_PLAYERS} players at most, each with its state, not {}", scenario.players)));
        }
        if scenario.active >= scenario.players || scenario.turn == 0 {
            return Err(whole(format!("`turn {}, active {}` names no turn of this game", scenario.turn, scenario.active)));
        }
        if matches!(scenario.step.step, Some(StepType::Untap | StepType::Cleanup)) {
            return Err(whole(format!(
                "no player receives priority in the {} step (CR 502.4, 514.3); a scenario starts at a priority round",
                position_word(scenario.step)
            )));
        }
        let mut state = GameState::new(scenario.players, scenario.starting_life);
        if scenario.step.step == Some(StepType::Draw) && draw_step_skipped(&state, scenario.turn) {
            return Err(whole(
                "the starting player of a two-player game skips their first draw step (CR 103.8a), so turn 1 has none \
                 (CR 500.11); set `step upkeep` or a later step"
                    .to_string(),
            ));
        }
        // Built in turn 0, as `Game::setup` deals the opening hands; `turn`
        // begins the rotation's turns last. `GameState::new` began turn 1
        // for player 0, which this game's rotation may not.
        state.turn_number = 0;
        for history in &mut state.history.players {
            *history = PlayerHistory::before_any_turn();
        }
        state.reseed(RandomStreams::from_seed(scenario.seed).game);
        Ok(Loader {
            scenario,
            state,
            created: Vec::new(),
            attackers: Vec::new(),
            blocked: Vec::new(),
            blockers: Vec::new(),
            shuffled: vec![None; scenario.players],
        })
    }

    fn checked_player(&self, player: PlayerId, line: usize) -> Result<PlayerId, ScenarioError> {
        if player < self.scenario.players {
            Ok(player)
        } else {
            Err(ScenarioError::at(ScenarioErrorKind::Reference, line, format!("player {player} is not in a {}-player game", self.scenario.players)))
        }
    }

    /// The object `card` names among those created so far that `among`
    /// keeps, refusing a name that matches none, or two.
    fn object_named(&self, card: &NamedCard, line: usize, what: &str, among: impl Fn(&CreatedObject) -> bool) -> Result<ObjectId, ScenarioError> {
        let none = format!("{card} names no {what} listed above this line (a word that names a card takes the rest of its line, so it comes last)");
        self.one_named(card, line, what, none, among)
    }

    /// [`Self::object_named`], with the refusal for a name that matches none.
    fn one_named(&self, card: &NamedCard, line: usize, what: &str, none: String, among: impl Fn(&CreatedObject) -> bool) -> Result<ObjectId, ScenarioError> {
        let matches: Vec<&CreatedObject> =
            self.created.iter().filter(|c| among(c) && card.names(&c.card)).collect();
        match matches.as_slice() {
            [one] => Ok(one.id),
            [] => Err(ScenarioError::at(ScenarioErrorKind::Reference, line, none)),
            [first, second, ..] => Err(ScenarioError::at(
                ScenarioErrorKind::Reference,
                line,
                format!("{} names two objects, lines {} and {}, each a {what}; give each a tag, as `{} [a]`", card, first.line, second.line, card.name),
            )),
        }
    }

    fn permanent_named(&self, card: &NamedCard, line: usize) -> Result<ObjectId, ScenarioError> {
        self.object_named(card, line, "permanent", |c| c.zone == Zone::Battlefield)
    }

    fn load_card_line(&mut self, located: &'s LineNumbered<CardLine>, registry: &CardRegistry) -> Result<(), ScenarioError> {
        let (line, card_line) = (located.line, &located.value);
        match card_line.kind {
            LineKind::Counters => {
                let id = self.permanent_named(&card_line.card, line)?;
                for word in &card_line.words {
                    if let CardWord::Counter(kind, count) = word {
                        self.set_counters(id, *kind, *count);
                    }
                }
                return Ok(());
            }
            // Read once the turn has begun, which clears this turn's sets.
            LineKind::ThisTurn => return Ok(()),
            _ => {}
        }
        let name = &card_line.card.name;
        let card = registered_card(registry, name, line)?;
        let owner_word = card_line.words.iter().find_map(|w| if let CardWord::Owner(p) = w { Some(*p) } else { None });
        let controller_word = card_line.words.iter().find_map(|w| if let CardWord::Controller(p) = w { Some(*p) } else { None });
        let (zone, owner) = match card_line.kind {
            LineKind::Hand(p) => (Zone::Hand, p),
            LineKind::Library { player, shuffled } => {
                let seat = self.checked_player(player, line)?;
                if *self.shuffled[seat].get_or_insert(shuffled) != shuffled {
                    let message = format!("library {player} has both shuffled and listed lines; a shuffle orders the whole library");
                    return Err(ScenarioError::at(ScenarioErrorKind::Syntax, line, message));
                }
                (Zone::Library, player)
            }
            LineKind::Graveyard(p) => (Zone::Graveyard, p),
            LineKind::Exile | LineKind::Command => {
                let owner = owner_word.ok_or_else(|| ScenarioError::at(ScenarioErrorKind::Syntax, line, format!("{name} needs `owner p`: whose card is it?")))?;
                (if card_line.kind == LineKind::Exile { Zone::Exile } else { Zone::Command }, owner)
            }
            _ => {
                let owner = owner_word.or(controller_word).ok_or_else(|| {
                    ScenarioError::at(ScenarioErrorKind::Syntax, line, format!("{name} needs `controller p` or `owner p`; each defaults to the other"))
                })?;
                (Zone::Battlefield, owner)
            }
        };
        self.checked_player(owner, line)?;
        for _ in 0..card_line.copies {
            let id = self.create_object(&card, zone, owner, controller_word, card_line, line)?;
            let commander = card_line.words.contains(&CardWord::Commander);
            self.created.push(CreatedObject { line, id, card: card_line.card.clone(), zone, commander });
        }
        Ok(())
    }

    fn create_object(
        &mut self,
        card: &Arc<CardData>,
        zone: Zone,
        owner: PlayerId,
        controller: Option<PlayerId>,
        card_line: &'s CardLine,
        line: usize,
    ) -> Result<ObjectId, ScenarioError> {
        let mut obj = GameObject::new(Arc::clone(card), owner, zone);
        obj.is_commander = card_line.words.contains(&CardWord::Commander);
        let unreachable = |message: String| ScenarioError::at(ScenarioErrorKind::Unreachable, line, message);
        if zone != Zone::Battlefield {
            let id = self.state.create_in_zone(obj).map_err(unreachable)?;
            if let LineKind::Library { player, .. } = card_line.kind {
                // Top first: each card goes under the ones above it.
                let library = &mut self.state.players[player].library;
                library.pop();
                library.insert(0, id);
            }
            return Ok(id);
        }
        // ALLOW(printed, pre-layer zone): CR 304.4 and 307.4 are asked of a card before it is
        // a permanent, and no effect can make a permanent one (CR 205.1b).
        if card.types.contains(&CardType::Instant) || card.types.contains(&CardType::Sorcery) {
            return Err(unreachable(format!("{} can't be on the battlefield: instants and sorceries can't enter it (CR 304.4, 307.4)", card.name)));
        }
        let turn = self.scenario.turn;
        let arrived = match card_line.words.iter().find_map(|w| if let CardWord::Arrived(a) = w { Some(*a) } else { None }) {
            None => 0,
            Some(Arrival::ThisTurn) => turn,
            Some(Arrival::Turn(n)) if (1..=turn).contains(&n) => n,
            Some(Arrival::Turn(n)) => return Err(unreachable(format!("`arrived turn {n}` is not a turn before turn {turn}"))),
        };
        let controller = self.checked_player(controller.unwrap_or(owner), line)?;
        let id = self.state.create_on_battlefield(obj, controller, arrived).map_err(unreachable)?;
        for word in &card_line.words {
            match word {
                CardWord::Tapped => self.update_permanent(id, |entry| entry.tapped = true),
                CardWord::ControlSince(since) if (arrived.max(1)..=turn).contains(since) => {
                    self.update_permanent(id, |entry| entry.control_began_turn = *since)
                }
                CardWord::ControlSince(since) => {
                    return Err(unreachable(format!(
                        "`control since turn {since}` is not a turn from its arrival to turn {turn}"
                    )));
                }
                CardWord::Counter(kind, count) => self.set_counters(id, *kind, *count),
                CardWord::Damage(damage) => self.update_permanent(id, |entry| entry.damage_marked = *damage),
                CardWord::DealtFirstStrikeDamage => {
                    self.state.dealt_first_strike_damage.insert(id);
                }
                CardWord::AttachedTo(host) => {
                    let host = self.permanent_named(host, line)?;
                    self.state.attach(id, host);
                }
                CardWord::Attacking(target) => self.attackers.push((line, id, target)),
                CardWord::Blocked => self.blocked.push((line, id)),
                CardWord::Blocking(attacker) => self.blockers.push((line, id, attacker)),
                // Read as the object was created.
                CardWord::Owner(_) | CardWord::Controller(_) | CardWord::Commander | CardWord::Arrived(_) => {}
                CardWord::Triggered { .. } | CardWord::Resolved { .. } | CardWord::TookOnceEachTurnAction { .. } => {}
            }
        }
        Ok(id)
    }

    /// Write to `id`'s battlefield entry, one the loader created.
    fn update_permanent(&mut self, id: ObjectId, change: impl FnOnce(&mut PermanentState)) {
        if let Some(entry) = self.state.battlefield.get_mut(&id) {
            change(entry);
        }
    }

    /// A stated kind replaces the count the permanent has, stamped at this
    /// line (CR 613.7c); 0 leaves none, which is how a stated kind replaces
    /// CR 306.5b's intrinsic loyalty.
    fn set_counters(&mut self, id: ObjectId, kind: crate::types::effects::CounterKind, count: u32) {
        let held = self.state.battlefield[&id].counter_count(kind);
        self.state.remove_counters(id, kind, held);
        if count > 0 {
            self.state.add_counters(id, kind, count);
        }
    }

    /// Is the board at `from` or later in this turn's combat?
    fn in_combat_from(&self, from: StepType) -> bool {
        in_combat_from(self.scenario.step, from)
    }

    fn load_combat(&mut self) -> Result<(), ScenarioError> {
        let active = self.scenario.active;
        // "the precombat main phase", "the declare blockers step".
        let step = format!("{} {}", position_word(self.scenario.step), if self.scenario.step.step.is_some() { "step" } else { "phase" });
        let unreachable = |line: usize, message: String| ScenarioError::at(ScenarioErrorKind::Unreachable, line, message);
        for (line, id, target) in std::mem::take(&mut self.attackers) {
            let name = self.state.objects[&id].card_data.name.clone();
            if !self.in_combat_from(StepType::DeclareAttackers) {
                return Err(unreachable(line, format!(
                    "{name} is attacking in the {step}; attackers exist from the declare attackers step to the end of combat \
                     (CR 506.4, 511.3); set `step declare attackers` or later"
                )));
            }
            if get_effective_controller(&self.state, id) != Some(active) {
                return Err(unreachable(line, format!("{name} is attacking, and only the active player's creatures attack (CR 508.1a)")));
            }
            let target = match target {
                Attacked::Player(player) if !self.state.in_game(self.checked_player(*player, line)?) => {
                    return Err(unreachable(line, format!("{name} attacks player {player}, who has left the game (CR 506.2, 800.4a)")));
                }
                Attacked::Player(player) => AttackTarget::Player(*player),
                Attacked::Permanent(card) => {
                    let attacked = self.permanent_named(card, line)?;
                    let types = get_effective_types(&self.state, attacked);
                    if types.contains(&CardType::Planeswalker) {
                        AttackTarget::Planeswalker(attacked)
                    } else if types.contains(&CardType::Battle) {
                        AttackTarget::Battle(attacked)
                    } else {
                        return Err(unreachable(line, format!("{name} attacks {}, which is neither a planeswalker nor a battle (CR 508.1b)", card)));
                    }
                }
            };
            if attacked_player(&self.state, &target) == Some(active) {
                return Err(unreachable(line, format!("{name} attacks its own controller's side; an attacker attacks an opponent (CR 508.1b)")));
            }
            let is_blocked = self.blocked.iter().any(|&(_, blocked)| blocked == id);
            self.update_permanent(id, |entry| entry.attacking = Some(AttackingInfo { target, is_blocked, blocked_by: Vec::new() }));
        }
        if let Some(&(line, id)) = self.blocked.iter().find(|&&(_, id)| self.state.battlefield[&id].attacking.is_none()) {
            return Err(unreachable(line, format!("{} is blocked, and only an attacker is (CR 509.1h)", self.state.objects[&id].card_data.name)));
        }
        for (line, blocker, attacker) in std::mem::take(&mut self.blockers) {
            let name = self.state.objects[&blocker].card_data.name.clone();
            if !self.in_combat_from(StepType::DeclareBlockers) {
                return Err(unreachable(line, format!(
                    "{name} is blocking in the {step}; blockers exist from the declare blockers step to the end of combat \
                     (CR 509.1, 511.3); set `step declare blockers` or later"
                )));
            }
            let attacker_id = self.permanent_named(attacker, line)?;
            let Some(attacked) = self.state.battlefield[&attacker_id].attacking.as_ref().map(|a| attacked_player(&self.state, &a.target)) else {
                return Err(unreachable(line, format!("{name} blocks {}, which is not attacking (CR 509.1a)", attacker)));
            };
            if get_effective_controller(&self.state, blocker) != attacked {
                return Err(unreachable(line, format!("{name} blocks {}, and only the player it attacks blocks it (CR 509.1a)", attacker)));
            }
            self.update_permanent(blocker, |entry| entry.blocking = Some(BlockingInfo { blocking: vec![attacker_id] }));
            self.update_permanent(attacker_id, |entry| {
                if let Some(attacking) = entry.attacking.as_mut() {
                    attacking.is_blocked = true;
                    attacking.blocked_by.push(blocker);
                }
            });
        }
        if !self.state.dealt_first_strike_damage.is_empty() && !self.in_combat_from(StepType::FirstStrikeDamage) {
            let message = format!("first-strike damage is dealt in the first-strike damage step (CR 510.4), not before it, in the {step}");
            return Err(ScenarioError { kind: ScenarioErrorKind::Unreachable, line: None, message });
        }
        Ok(())
    }

    fn load_player_words(&mut self) -> Result<(), ScenarioError> {
        for located in &self.scenario.player_words {
            let line = located.line;
            let (PlayerWord::Life { player, .. }
            | PlayerWord::Counter { player, .. }
            | PlayerWord::LandsPlayed { player, .. }
            | PlayerWord::LeftTheGame { player }
            | PlayerWord::CommanderDamage { player, .. }
            | PlayerWord::History { player, .. }
            | PlayerWord::Cast { player, .. }
            | PlayerWord::DrawnThisDrawStep { player, .. }) = located.value;
            let player = self.checked_player(player, line)?;
            match &located.value {
                PlayerWord::Life { life, .. } => self.state.players[player].life_total = *life,
                PlayerWord::Counter { kind, count, .. } => self.state.players[player].add_counters(*kind, *count),
                PlayerWord::LandsPlayed { count, .. } => self.state.players[player].lands_played_this_turn = *count,
                PlayerWord::LeftTheGame { .. } => self.player_leaves(player, line)?,
                PlayerWord::CommanderDamage { damage, from, .. } => {
                    let commander = self.object_named(from, line, "commander", |c| c.commander)?;
                    self.state.players[player].commander_damage_taken.insert(commander, *damage);
                }
                PlayerWord::History { .. } | PlayerWord::Cast { .. } | PlayerWord::DrawnThisDrawStep { .. } => {}
            }
        }
        Ok(())
    }

    /// CR 800.4a: a player who has left owns and controls nothing, and the
    /// game has two players left (CR 104.2a) and an active one.
    fn player_leaves(&mut self, player: PlayerId, line: usize) -> Result<(), ScenarioError> {
        let theirs = self.created.iter().find(|c| {
            self.state.objects[&c.id].owner == player || get_effective_controller(&self.state, c.id) == Some(player)
        });
        let message = if let Some(card) = theirs {
            format!("player {player} has left, and owns or controls {} on line {} (CR 800.4a)", card.card, card.line)
        } else if player == self.scenario.active {
            format!("player {player} has left, and is the active player: a turn begins only for a player in the game (CR 800.4k)")
        } else if self.state.players_in_game().count() <= 2 {
            "a game with fewer than two players left in it is over (CR 104.2a)".to_string()
        } else {
            self.state.player_lost[player] = true;
            return Ok(());
        };
        Err(ScenarioError::at(ScenarioErrorKind::Unreachable, line, message))
    }

    /// The turns the natural rotation over the players in the game gives,
    /// ending with the active player's turn T, each begun through the turn's
    /// writers; then the position, and each history row on its turn.
    fn begin_turns(&mut self, registry: &CardRegistry) -> Result<(), ScenarioError> {
        let (turn, active) = (self.scenario.turn, self.scenario.active);
        let in_game: Vec<PlayerId> = self.state.players_in_game().collect();
        let place = in_game.iter().position(|&p| p == active).unwrap_or_default();
        let rows = self.history_counts_by_turn()?;
        let casts = self.named_casts_by_turn(registry)?;
        // The turns before the last rotation leave nothing a board reads: the
        // rows land on the last three turns, and each player's latest turn and
        // the end of the active player's turn before it fall in the last N.
        let rotation = u32::try_from(in_game.len().max(2)).unwrap_or(u32::MAX);
        for t in turn.saturating_sub(rotation).max(1)..=turn {
            let back = (turn - t) as usize % in_game.len();
            let player = in_game[(place + in_game.len() - back) % in_game.len()];
            self.state.begin_turn(t, player);
            for &(player, on_turn, fact, count) in &rows {
                if on_turn == t && count > 0 {
                    let seq = self.state.events.next_seq();
                    let fact = RowFact::Stated { fact, count };
                    let row = HistoryRow { seq, turn: t, combat: 0, player: Some(player), object: None, frame: RowFrame::None, fact };
                    self.state.history.push_row(row);
                    self.state.bump_layer_epoch_if_read(GatedWalkInput::Rows(fact.kind()));
                }
            }
            // A named cast is its printed card as cast from a hand, an object
            // in no store.
            for cast in casts.iter().filter(|cast| cast.turn == t) {
                let frame = RowFrame::Characteristics(Arc::new(seed_frame(&cast.card, cast.player, t)));
                let seq = self.state.events.next_seq();
                let fact = RowFact::Cast { from: Zone::Hand };
                self.state.history.push_row(HistoryRow { seq, turn: t, combat: 0, player: Some(cast.player), object: None, frame, fact });
                self.state.bump_layer_epoch_if_read(GatedWalkInput::Rows(fact.kind()));
            }
        }
        self.state.turn_rotation = active;
        self.state.priority_player = active;
        self.state.set_turn_position(self.scenario.step);
        // CR 103.8: only a turn-1 board before its draw step has the skip to
        // come, and `begin_step` refuses every draw step while it is set.
        self.state.skip_first_draw = self.scenario.step.step == Some(StepType::Upkeep) && draw_step_skipped(&self.state, turn);
        let attacked = attackers_were_declared(&self.state, active, turn);
        (self.state.combat_had_attackers, self.state.blockers_declared) = declared_at(self.scenario.step, attacked);
        let skipped_without_attackers = matches!(
            self.scenario.step.step,
            Some(StepType::DeclareBlockers | StepType::FirstStrikeDamage | StepType::CombatDamage)
        );
        if skipped_without_attackers && !attacked {
            return Err(ScenarioError {
                kind: ScenarioErrorKind::Unreachable,
                line: None,
                message: format!(
                    "the {} step happens only after attackers were declared (CR 508.8); add an attacker, or \
                     `player {active} this turn: attackers declared N`",
                    position_word(self.scenario.step)
                ),
            });
        }
        for (player, shuffled) in self.shuffled.clone().into_iter().enumerate() {
            if shuffled == Some(true) {
                self.state.shuffle_library(player);
            }
        }
        Ok(())
    }

    /// The cards drawn in the draw step in progress, which the history's
    /// turn rows cannot say. After `begin_turns`, which sets the position.
    fn load_draw_step_counts(&mut self) -> Result<(), ScenarioError> {
        let turn = self.scenario.turn;
        for located in &self.scenario.player_words {
            let PlayerWord::DrawnThisDrawStep { player, count } = located.value else { continue };
            let player = self.checked_player(player, located.line)?;
            let message = if !self.state.in_own_draw_step(player) {
                "a player draws in a draw step only during their own (CR 504)"
            } else if count > self.state.history.count(player, TurnFact::CardsDrawn, turn..=turn) {
                "more cards drawn this draw step than this turn: state `this turn: cards drawn N`"
            } else {
                self.state.history.players[player].draw_step_drawn(count);
                continue;
            };
            return Err(ScenarioError::at(ScenarioErrorKind::Unreachable, located.line, message));
        }
        Ok(())
    }

    /// Each history count as (player, turn, fact, count): this turn's on T,
    /// last turn's on T-1, and what "this game" counts beyond them on T-2,
    /// the turn "since your last turn" reads back to for the player before.
    fn history_counts_by_turn(&self) -> Result<Vec<(PlayerId, u32, TurnFact, u64)>, ScenarioError> {
        let turn = self.scenario.turn;
        let mut totals: Vec<(PlayerId, TurnFact, [u64; 2], Option<(usize, u64)>)> = Vec::new();
        for located in &self.scenario.player_words {
            let PlayerWord::History { player, span, fact, count } = located.value else { continue };
            let index = match totals.iter().position(|t| t.0 == player && t.1 == fact) {
                Some(index) => index,
                None => {
                    totals.push((player, fact, [0, 0], None));
                    totals.len() - 1
                }
            };
            match span {
                HistorySpan::ThisTurn => totals[index].2[0] = totals[index].2[0].saturating_add(count),
                HistorySpan::LastTurn => {
                    turn_a_stated_count_lands_on(turn, span).ok_or_else(|| ScenarioError::at(ScenarioErrorKind::Unreachable, located.line, NO_LAST_TURN))?;
                    totals[index].2[1] = totals[index].2[1].saturating_add(count);
                }
                HistorySpan::ThisGame => totals[index].3 = Some((located.line, count)),
                HistorySpan::SinceYourLastTurn => {
                    let message = "\"since your last turn\" is derived from this turn, last turn and this game; state those";
                    return Err(ScenarioError::at(ScenarioErrorKind::Unreachable, located.line, message));
                }
            }
        }
        let mut rows = Vec::new();
        for (player, fact, [this, last], game) in totals {
            rows.push((player, turn, fact, this));
            rows.push((player, turn.saturating_sub(1), fact, last));
            let Some((line, game)) = game else { continue };
            let earlier = game.checked_sub(this.saturating_add(last)).ok_or_else(|| {
                ScenarioError::at(ScenarioErrorKind::Unreachable, line, "this game counts fewer than this turn and last turn together")
            })?;
            // A remainder of none needs no turn to land on.
            let on_turn = match turn_a_stated_count_lands_on(turn, HistorySpan::ThisGame) {
                Some(on_turn) => on_turn,
                None if earlier == 0 => continue,
                None => {
                    return Err(ScenarioError::at(ScenarioErrorKind::Unreachable, line, format!("turn {turn} has no turn before last to count the rest on")));
                }
            };
            rows.push((player, on_turn, fact, earlier));
        }
        Ok(rows)
    }

    /// Each named cast, on the turn its span lands on as
    /// `history_counts_by_turn` lands a count: this turn on T, last turn on
    /// T-1, this game on T-2.
    fn named_casts_by_turn(&self, registry: &CardRegistry) -> Result<Vec<NamedCast>, ScenarioError> {
        let turn = self.scenario.turn;
        let mut casts = Vec::new();
        for located in &self.scenario.player_words {
            let PlayerWord::Cast { player, span, card } = &located.value else { continue };
            let refused = |message: String| ScenarioError::at(ScenarioErrorKind::Unreachable, located.line, message);
            let on_turn = match (span, turn_a_stated_count_lands_on(turn, *span)) {
                (HistorySpan::SinceYourLastTurn, _) => return Err(refused("a cast is named on this turn, last turn or this game".to_string())),
                (_, Some(on_turn)) => on_turn,
                (HistorySpan::ThisGame, None) => return Err(refused(format!("turn {turn} has no turn before last to cast it on"))),
                (_, None) => return Err(refused(NO_LAST_TURN.to_string())),
            };
            casts.push(NamedCast { player: *player, turn: on_turn, card: registered_card(registry, card, located.line)? });
        }
        Ok(casts)
    }

    /// CR 603.2h and 603.7h's counts, once turn T has begun and cleared them.
    fn load_this_turn_counts(&mut self) -> Result<(), ScenarioError> {
        for located in &self.scenario.cards {
            let (line, card_line) = (located.line, &located.value);
            if card_line.kind != LineKind::ThisTurn {
                continue;
            }
            let source = self.permanent_named(&card_line.card, line)?;
            // ALLOW(printed, as printed): a count names its ability by its place on the
            // printed card, as the writer numbered it.
            let card = Arc::clone(&self.state.objects[&source].card_data);
            let reference = ObjectRef { id: source, zone_change_epoch: self.state.objects[&source].zone_change_epoch };
            for word in &card_line.words {
                // CR 603.2h's limit is a triggered ability's; CR 603.7h counts
                // either kind resolving.
                let (ability, activated_too) = match word {
                    CardWord::Triggered { ability } | CardWord::TookOnceEachTurnAction { ability } => (ability, false),
                    CardWord::Resolved { ability, .. } => (ability, true),
                    _ => continue,
                };
                let found = match ability {
                    Some(n) => n.checked_sub(1).and_then(|i| card.abilities.get(i)),
                    None => {
                        let mut able = card.abilities.iter().filter(|a| match a.ability_type {
                            AbilityType::Triggered => true,
                            AbilityType::Activated(_) => activated_too,
                            AbilityType::Mana(_) | AbilityType::Static | AbilityType::Spell => false,
                        });
                        let one = able.next();
                        one.filter(|_| able.next().is_none())
                    }
                };
                let ability = found.ok_or_else(|| {
                    ScenarioError::at(ScenarioErrorKind::Reference, line, format!("name the ability: `ability N`, N its place among {}'s printed abilities", card.name))
                })?;
                let identity = AbilityRef { source: reference, ability: ability.id };
                match word {
                    CardWord::Triggered { .. } => {
                        self.state.history.triggered_this_turn.insert(identity);
                    }
                    CardWord::Resolved { times, .. } => {
                        self.state.history.resolutions_this_turn.insert(identity.ignoring_ability_grant(), *times);
                    }
                    _ => {
                        let controller = get_effective_controller(&self.state, source).unwrap_or(self.state.objects[&source].owner);
                        self.state.history.action_taken_this_turn.insert((identity, controller));
                    }
                }
            }
        }
        Ok(())
    }

    /// §5.3's setup actions, each name resolved through the objects this
    /// file created, refusing what can be refused before play: a name that
    /// means nothing or two things, a card not in the seat's hand, a
    /// permanent another player controls, a word the card has no use for.
    fn resolve_setup_actions(&self) -> Result<SetupActions, ScenarioError> {
        let mut lines = Vec::new();
        // Each card a line casts, and that line: a spell a later line may target.
        let mut cast: Vec<(ObjectId, usize)> = Vec::new();
        for located in &self.scenario.setup_actions {
            let (line, written) = (located.line, &located.value);
            let refused = |kind: ScenarioErrorKind, message: String| Err(ScenarioError::at(kind, line, message));
            let seat = self.checked_player(written.seat, line)?;
            if !self.state.in_game(seat) {
                return refused(ScenarioErrorKind::Unreachable, format!("player {seat} has left the game, and acts no more (CR 800.4a)"));
            }
            let targets = written.targets.iter().map(|target| self.setup_target(target, &cast, line)).collect::<Result<Vec<_>, _>>()?;
            let action = match written.verb {
                SetupVerb::Casts { x } => {
                    let what = format!("card in player {seat}'s hand");
                    let none = format!("{} is not in player {seat}'s hand, which a setup action casts from", written.card);
                    let in_hand = |c: &CreatedObject| crate::oracle::board::card_in_hand(&self.state, seat, c.id).is_some();
                    let card = self.one_named(&written.card, line, &what, none, in_hand)?;
                    if let Some((_, earlier)) = cast.iter().find(|(id, _)| *id == card) {
                        return refused(ScenarioErrorKind::Reference, format!("{} is cast by line {earlier} already", written.card));
                    }
                    // ALLOW(printed, pre-layer zone): a card in a hand, before it is cast.
                    let printed = &self.state.objects[&card].card_data;
                    if printed.types.contains(&CardType::Land) {
                        return refused(ScenarioErrorKind::Unreachable, format!("{} is a land, which is played, not cast (CR 305.1)", printed.name));
                    }
                    if x.is_some() && printed.mana_cost.as_ref().is_none_or(|cost| cost.x_symbol_count() == 0) {
                        let message = format!("`x N` answers an X, and {}'s mana cost has none (CR 107.3a)", printed.name);
                        return refused(ScenarioErrorKind::Unreachable, message);
                    }
                    cast.push((card, line));
                    PriorityAction::CastSpell(card)
                }
                SetupVerb::Activates { ability } => {
                    let none = format!("{} is not on the battlefield", written.card);
                    let permanent = self.one_named(&written.card, line, "permanent", none, |c| c.zone == Zone::Battlefield)?;
                    if get_effective_controller(&self.state, permanent) != Some(seat) {
                        let message = format!("player {seat} does not control {}, and only its controller activates its abilities (CR 602.2)", written.card);
                        return refused(ScenarioErrorKind::Unreachable, message);
                    }
                    PriorityAction::ActivateAbility(permanent, self.activated_ability(permanent, ability, &written.card, line)?)
                }
            };
            lines.push(ResolvedSetupAction { line, written: written.clone(), action, targets });
        }
        Ok(SetupActions { lines })
    }

    /// The activated ability `ability N` names among the permanent's
    /// abilities as the layers give them, or its one activated ability when
    /// the line names none. A mana ability is no setup action: its mana would
    /// wait in a pool no scenario word writes (§5.2).
    fn activated_ability(&self, permanent: ObjectId, ability: Option<usize>, card: &NamedCard, line: usize) -> Result<AbilityId, ScenarioError> {
        let refused = |message: String| Err(ScenarioError::at(ScenarioErrorKind::Syntax, line, message));
        let abilities = get_effective_abilities(&self.state, permanent);
        let Some(n) = ability else {
            let mut activated = abilities.iter().filter(|a| matches!(a.ability_type, AbilityType::Activated(_)));
            return match (activated.next(), activated.count()) {
                (Some(one), 0) => Ok(one.id),
                (None, _) => refused(format!("{card} has no activated ability but a mana ability, whose mana would wait in a pool no word writes")),
                (Some(_), more) => refused(format!(
                    "{card} has {} activated abilities: say which, `ability N`, its place among its abilities (1 for the first)",
                    more + 1
                )),
            };
        };
        match n.checked_sub(1).and_then(|i| abilities.get(i)) {
            Some(def) if matches!(def.ability_type, AbilityType::Activated(_)) => Ok(def.id),
            Some(def) if matches!(def.ability_type, AbilityType::Mana(_)) => {
                refused(format!("ability {n} of {card} is a mana ability (CR 605), whose mana would wait in a pool no word writes"))
            }
            Some(_) => refused(format!("ability {n} of {card} is not an activated ability (CR 602.1)")),
            None => refused(format!("{card} has no ability {n}: it has {}, 1 for the first", abilities.len())),
        }
    }

    /// A `targeting` segment's player or object. An object is a permanent, a
    /// card in a graveyard or exile, or a spell an earlier line casts: what a
    /// target can be when the line is played, with libraries and hands left
    /// out, so twenty Forests in a library need no tags.
    fn setup_target(&self, target: &Targeted, cast: &[(ObjectId, usize)], line: usize) -> Result<ObjectOrPlayerId, ScenarioError> {
        match target {
            Targeted::Player(player) => {
                let player = self.checked_player(*player, line)?;
                if !self.state.in_game(player) {
                    let message = format!("player {player} has left the game, and is no target (CR 800.4a)");
                    return Err(ScenarioError::at(ScenarioErrorKind::Unreachable, line, message));
                }
                Ok(ObjectOrPlayerId::Player(player))
            }
            Targeted::Card(card) => {
                let what = "permanent, card in a graveyard or exile, or spell an earlier line casts";
                let none = format!("{card} names no {what}");
                let targetable = |c: &CreatedObject| {
                    matches!(c.zone, Zone::Battlefield | Zone::Graveyard | Zone::Exile) || cast.iter().any(|(id, _)| *id == c.id)
                };
                self.one_named(card, line, what, none, targetable).map(ObjectOrPlayerId::Object)
            }
        }
    }
}

/// The player an attack is against: the player, or the attacked permanent's
/// controller.
fn attacked_player(state: &GameState, target: &AttackTarget) -> Option<PlayerId> {
    match target {
        AttackTarget::Player(player) => Some(*player),
        AttackTarget::Planeswalker(id) | AttackTarget::Battle(id) => get_effective_controller(state, *id),
    }
}

/// Why a word about last turn is refused on turn 1.
const NO_LAST_TURN: &str = "turn 1 has no last turn: the game began with it";

/// The turn number the rows of a count a scenario states over `span` are
/// written on, the scenario being on turn `turn` (`setup-architecture.md`
/// §5.1). A file states counts, not events, and the log keeps rows by turn,
/// so each span's count is written as rows on one turn. On turn 7, "cast 1
/// this turn, 2 last turn, 5 this game" writes 1 cast on turn 7, 2 on turn
/// 6, and the other 2 of the game's 5 on turn 5, as one lump, since no
/// reader asks which earlier turn they were. `None` where that turn would
/// come before the first, and for "since your last turn", which the loader
/// derives from the three.
fn turn_a_stated_count_lands_on(turn: u32, span: HistorySpan) -> Option<u32> {
    let turns_before_this_one = match span {
        HistorySpan::ThisTurn => 0,
        HistorySpan::LastTurn => 1,
        // The game's count less this turn's and last turn's.
        HistorySpan::ThisGame => 2,
        HistorySpan::SinceYourLastTurn => return None,
    };
    turn.checked_sub(turns_before_this_one).filter(|&on_turn| on_turn >= FIRST_TURN)
}
