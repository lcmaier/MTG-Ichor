//! A record's text, written and read: the format and the engine, the start,
//! an answer a line with each option it names in words, and the outcome.
//!
//! ```text
//! decision log 2
//! engine 1de83d3a1b2c
//! seed 41
//! …the start's lines (`GameStart`)…
//! answer 1 [turn 1, upkeep] player 0 ChoosePriorityAction only_legal picks pass
//! answer 2 [turn 1, precombat main] player 0 ChoosePriorityAction picks cast Lightning Bolt (#12)
//! answer 3 [turn 1, precombat main] player 0 ChooseTargets picks player 1
//! outcome player 0 wins
//! ```

use std::fmt;
use std::str::FromStr;

use crate::decision::question::PriorityAction;
use crate::decision::question::{
    AbilityOnObject, CostComponent, DecisionOption, ReplacementEffectFrom, TriggerKind, TriggerToOrder, index_and_text_of_effective_ability,
};
use crate::engine::replacement::{CounterEffectKind, GameRuleReplacement};
use crate::scenario::position_word;
use crate::state::battlefield::AttackTarget;
use crate::state::game_state::GameState;
use crate::state::trace::COMMIT;
use crate::types::effects::ModeIndex;
use crate::types::ids::{ObjectId, ObjectRef, PlayerId};
use crate::types::mana::ManaSymbol;
use crate::words::display::{ABILITY_IT_NO_LONGER_HAS, additional_cost_label, alternative_cost_label, color_name, cost_words, printed_name};

use super::hook::{LoggedAnswer, LoggedDecision};
use super::start::GameStart;

/// A record's first line: the format and its version. The version goes up
/// when an older reader could not read the new text, which the pinned record
/// in this module's tests shows in review.
pub const FORMAT: &str = "decision log 2";

/// Between the options an answer names; no card name holds a `|`
/// (`setup-architecture.md` §4).
const BETWEEN: &str = " | ";

/// A record read back: what wrote it, where the game began, every answer,
/// and how it ended if it has.
#[derive(Debug, Clone, PartialEq)]
pub struct Log {
    /// The commit of the engine that wrote it (`state::trace::COMMIT`), which
    /// a reader reports and never refuses on (`setup-architecture.md` §7.2,
    /// decision 6).
    pub engine: String,
    pub start: GameStart,
    pub answers: Vec<AnswerLine>,
    /// `None` while the game went on when the record stopped.
    pub outcome: Option<Outcome>,
}

/// The lines a record opens with, as this engine writes them: its format, the
/// engine's commit, and where the game began.
pub fn opening(start: &GameStart) -> Vec<String> {
    opened_by(COMMIT, start)
}

fn opened_by(engine: &str, start: &GameStart) -> Vec<String> {
    let mut lines = vec![FORMAT.to_string(), format!("engine {engine}")];
    lines.extend(start.lines());
    lines
}

impl fmt::Display for Log {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for line in opened_by(&self.engine, &self.start) {
            writeln!(f, "{line}")?;
        }
        for answer in &self.answers {
            writeln!(f, "{answer}")?;
        }
        match &self.outcome {
            Some(outcome) => writeln!(f, "{outcome}"),
            None => Ok(()),
        }
    }
}

/// One answer, as its line says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnswerLine {
    /// Its number in the record, from 1, which a divergence names.
    pub number: usize,
    pub turn: u32,
    /// The step as a scenario spells it ([`position_word`]).
    pub step: String,
    pub player: PlayerId,
    /// The kind as [`crate::decision::question::Question::as_str`] spells it.
    pub kind: String,
    /// The question had one legal answer.
    pub only_legal: bool,
    pub chosen: Chosen,
}

/// What an answer chose, each option as `DecisionOption::as_logged` writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chosen {
    Picks(Vec<String>),
    Number(u64),
    /// Each bucket's amount, in the buckets' order.
    Allocation(Vec<(u64, String)>),
    /// The items, first first.
    Order(Vec<String>),
}

impl AnswerLine {
    /// `decision` as the game's `number`th answer, at the turn and step the
    /// game is at as it asks.
    pub fn of(game: &GameState, number: usize, decision: &LoggedDecision) -> AnswerLine {
        let LoggedDecision { player, question, options, answer, only_legal } = *decision;
        let named = |index: usize| options[index].as_logged(game);
        let chosen = match answer {
            LoggedAnswer::Picks(picks) => Chosen::Picks(picks.iter().map(|&i| named(i)).collect()),
            LoggedAnswer::Number(number) => Chosen::Number(number),
            LoggedAnswer::Allocation(amounts) => {
                Chosen::Allocation(amounts.iter().enumerate().map(|(i, &amount)| (amount, named(i))).collect())
            }
            LoggedAnswer::Order(order) => Chosen::Order(order.iter().map(|&i| named(i)).collect()),
        };
        AnswerLine {
            number,
            turn: game.turn_number,
            step: position_word(game.phase),
            player,
            kind: question.as_str().to_string(),
            only_legal,
            chosen,
        }
    }

    /// One `answer` line read back, or what is wrong with it.
    pub fn read(text: &str) -> Result<AnswerLine, String> {
        let rest = text.strip_prefix("answer ").ok_or("an answer line begins `answer`")?;
        let (number, rest) = rest.split_once(" [turn ").ok_or("`[turn` after the answer's number")?;
        let number = parsed(number, "the answer's number")?;
        let (turn, rest) = rest.split_once(", ").ok_or("`, ` after the turn")?;
        let turn = parsed(turn, "the turn")?;
        let (step, rest) = rest.split_once("] player ").ok_or("`] player` after the step")?;
        let (player, rest) = rest.split_once(' ').ok_or("the kind after the player")?;
        let player = parsed(player, "the player")?;
        let (kind, rest) = rest.split_once(' ').ok_or("the answer after the kind")?;
        let (only_legal, rest) = match rest.strip_prefix("only_legal ") {
            Some(rest) => (true, rest),
            None => (false, rest),
        };
        let (shape, items) = rest.split_once(' ').unwrap_or((rest, ""));
        let listed = |items: &str| -> Vec<String> {
            if items.is_empty() { Vec::new() } else { items.split(BETWEEN).map(str::to_string).collect() }
        };
        let chosen = match shape {
            "picks" => Chosen::Picks(listed(items)),
            "number" => Chosen::Number(parsed(items, "the number")?),
            "allocation" => Chosen::Allocation(
                listed(items)
                    .iter()
                    .map(|item| {
                        let (amount, option) = item.split_once(' ').ok_or(format!("`{item}`: an amount, then a bucket"))?;
                        Ok((parsed(amount, "a bucket's amount")?, option.to_string()))
                    })
                    .collect::<Result<_, String>>()?,
            ),
            "order" => Chosen::Order(listed(items)),
            other => return Err(format!("`{other}` is no answer's shape: picks, number, allocation or order")),
        };
        Ok(AnswerLine { number, turn, step: step.to_string(), player, kind: kind.to_string(), only_legal, chosen })
    }
}

impl DecisionOption {
    /// The option as a decision log writes it: what it is, never where it sat
    /// in the list, so that a build listing the options in another order still
    /// finds it.
    /// An object is its
    /// printed name and id, read off the card and never through the layers,
    /// since the log is an observer and a layer read counts a walk; a cost is
    /// its keyword and mana as CR 702.33a prints one. A change to these words
    /// is a change to the log's format.
    pub fn as_logged(&self, game: &GameState) -> String {
        let object = |id: &ObjectId| format!("{} ({id})", printed_name(game, *id));
        let objects = |ids: &[ObjectId]| ids.iter().map(object).collect::<Vec<_>>().join(" and ");
        let existence = |source: &ObjectRef| match game.object_ref(source.id) == Some(*source) {
            true => object(&source.id),
            false => format!("{} as it last existed", object(&source.id)),
        };
        let granted = |granted_by: &Option<ObjectId>| granted_by.map_or(String::new(), |by| format!(", granted by {}", object(&by)));
        match self {
            DecisionOption::Object(id) => object(id),
            DecisionOption::ObjectLKI(existence) => format!("{} as it last existed", object(&existence.id)),
            DecisionOption::Player(player) => format!("player {player}"),
            DecisionOption::PriorityAction(PriorityAction::Pass) => "pass".to_string(),
            DecisionOption::PriorityAction(PriorityAction::CastSpell(id)) => format!("cast {}", object(id)),
            DecisionOption::PriorityAction(PriorityAction::PlayLand(id)) => format!("play {}", object(id)),
            // Offered at priority, so the board it is logged on is the one it
            // was offered on; a trigger's and a replacement's options carry
            // the reading their builder made.
            DecisionOption::PriorityAction(PriorityAction::ActivateAbility(id, ability)) => {
                format!("activate {} {}", object(id), index_and_text_of_effective_ability(game, *id, *ability))
            }
            DecisionOption::SingleAttackDeclaration { attacker, attacked_player_or_permanent } => {
                let attacked = match attacked_player_or_permanent {
                    AttackTarget::Player(player) => format!("player {player}"),
                    AttackTarget::Planeswalker(id) | AttackTarget::Battle(id) => object(id),
                };
                format!("{} attacks {attacked}", object(attacker))
            }
            DecisionOption::SingleBlockDeclaration { blocker, blocked_attacker } => format!("{} blocks {}", object(blocker), object(blocked_attacker)),
            DecisionOption::PrintedManaCost => "mana cost".to_string(),
            DecisionOption::AlternativeCost(cost) => format!("alternative {}", alternative_cost_label(cost)),
            DecisionOption::CostComponent(CostComponent { cost, paid_with }) if paid_with.is_empty() => format!("cost {}", cost_words(cost)),
            DecisionOption::CostComponent(CostComponent { cost, paid_with }) => format!("cost {}: {}", cost_words(cost), objects(paid_with)),
            DecisionOption::AdditionalCost(cost) => format!("additional {}", additional_cost_label(cost)),
            DecisionOption::Number(number) => format!("number {number}"),
            DecisionOption::ModeSet(modes) => modes_as_logged(modes),
            DecisionOption::Color(color) => format!("color {}", color_name(*color).to_lowercase()),
            DecisionOption::CreatureType(creature_type) => {
                format!("creature type {}", crate::types::card_types::Subtype::Creature(*creature_type).word())
            }
            DecisionOption::CardType(card_type) => format!("card type {card_type:?}"),
            DecisionOption::Word(word) => format!("word {word}"),
            DecisionOption::Pile(pile) if pile.is_empty() => "empty pile".to_string(),
            DecisionOption::Pile(pile) => format!("pile of {}", objects(pile)),
            DecisionOption::CounterType(counter) => format!("counter {}", counter.name()),
            DecisionOption::ManaTypeToPayGeneric(mana) => format!("mana {}", ManaSymbol::Colored(*mana)),
            DecisionOption::TriggerToOrder(TriggerToOrder { trigger_source, trigger_kind, objects_in_trigger_event }) => {
                let which = match trigger_kind {
                    TriggerKind::PrintedOrGranted { granted_by, ability_on_object, .. } => format!("{ability_on_object}{}", granted(granted_by)),
                    TriggerKind::Delayed { objects_referred_to } if objects_referred_to.is_empty() => "its delayed ability".to_string(),
                    TriggerKind::Delayed { objects_referred_to } => format!("its delayed ability about {}", objects(objects_referred_to)),
                };
                let about = match objects_in_trigger_event.as_slice() {
                    [] => String::new(),
                    some => format!(", for {}", objects(some)),
                };
                format!("{}, {which}{about}", existence(trigger_source))
            }
            DecisionOption::Replacement(ReplacementEffectFrom::Resolution { source, created_by_stack_object }) => {
                format!("{}, made as {created_by_stack_object} resolved", object(source))
            }
            DecisionOption::Replacement(ReplacementEffectFrom::StaticAbility { object: of, granted_by, effect_index, ability_on_object, .. }) => {
                let which_effect = if *effect_index == 0 { String::new() } else { format!(", its effect {}", effect_index + 1) };
                format!("{}, {ability_on_object}{}{which_effect}", existence(of), granted(granted_by))
            }
            DecisionOption::Replacement(ReplacementEffectFrom::Counters { object: on, counter_type, effect }) => {
                let which = match effect {
                    CounterEffectKind::Replacement => "",
                    CounterEffectKind::Prevention => ", its prevention",
                };
                format!("{}, {} counter{which}", existence(on), counter_type.name())
            }
            DecisionOption::Replacement(ReplacementEffectFrom::GameRule { affected_object, rule: GameRuleReplacement::CommanderZone }) => {
                format!("{}, the commander rule", existence(affected_object))
            }
        }
    }
}

/// As the decision log writes it: `ability 1` for the first, the number a
/// scenario's `ability N` counts by.
impl fmt::Display for AbilityOnObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AbilityOnObject::AtIndex { ability_index, .. } => write!(f, "ability {}", ability_index + 1),
            AbilityOnObject::NoLongerOnObject => f.write_str(ABILITY_IT_NO_LONGER_HAS),
        }
    }
}

/// A choice of modes as the log writes it: "mode 2", "modes 1, 3", or "no
/// modes" for a choice of none.
pub fn modes_as_logged(modes: &[ModeIndex]) -> String {
    match modes {
        [] => "no modes".to_string(),
        [one] => format!("mode {one}"),
        several => format!("modes {}", several.iter().map(ModeIndex::to_string).collect::<Vec<_>>().join(", ")),
    }
}

impl fmt::Display for AnswerLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let AnswerLine { number, turn, step, player, kind, only_legal, chosen } = self;
        write!(f, "answer {number} [turn {turn}, {step}] player {player} {kind}")?;
        if *only_legal {
            f.write_str(" only_legal")?;
        }
        let listed = |items: Vec<String>| if items.is_empty() { String::new() } else { format!(" {}", items.join(BETWEEN)) };
        match chosen {
            Chosen::Picks(options) => write!(f, " picks{}", listed(options.clone())),
            Chosen::Number(number) => write!(f, " number {number}"),
            Chosen::Allocation(amounts) => {
                write!(f, " allocation{}", listed(amounts.iter().map(|(amount, bucket)| format!("{amount} {bucket}")).collect()))
            }
            Chosen::Order(items) => write!(f, " order{}", listed(items.clone())),
        }
    }
}

/// How a game ended, or why the run recording it did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Won(PlayerId),
    Draw,
    /// The run's own error.
    Error(String),
    /// A provider stopped the run (`decision::provider::RunStopReason`).
    Stopped(String),
}

impl Outcome {
    fn read(text: &str) -> Result<Outcome, String> {
        let rest = text.strip_prefix("outcome ").ok_or_else(|| format!("`{text}`: an answer line, or the outcome"))?;
        if rest == "draw" {
            return Ok(Outcome::Draw);
        }
        if let Some(error) = rest.strip_prefix("error ") {
            return Ok(Outcome::Error(error.to_string()));
        }
        if let Some(why) = rest.strip_prefix("stopped ") {
            return Ok(Outcome::Stopped(why.to_string()));
        }
        let winner = rest.strip_prefix("player ").and_then(|rest| rest.strip_suffix(" wins")).ok_or_else(|| {
            format!("outcome `{rest}`: `player N wins`, `draw`, `error …` or `stopped …`")
        })?;
        Ok(Outcome::Won(parsed(winner, "the winner")?))
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One line a record entry, whatever an error's text holds.
        let one_line = |text: &str| text.replace('\n', " ");
        match self {
            Outcome::Won(player) => write!(f, "outcome player {player} wins"),
            Outcome::Draw => write!(f, "outcome draw"),
            Outcome::Error(error) => write!(f, "outcome error {}", one_line(error)),
            Outcome::Stopped(why) => write!(f, "outcome stopped {}", one_line(why)),
        }
    }
}

/// Why a record does not read, and its line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogError {
    pub line: usize,
    pub why: String,
}

impl LogError {
    pub(super) fn at(line: usize, why: impl Into<String>) -> LogError {
        LogError { line, why: why.into() }
    }
}

impl fmt::Display for LogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.why)
    }
}

/// A record read back from its text.
pub fn read(text: &str) -> Result<Log, LogError> {
    let mut reader = Reader { lines: text.lines().collect(), next: 0 };
    let (line, format) = reader.line("the record's format")?;
    if format != FORMAT {
        let why = match format.strip_prefix("decision log ") {
            Some(version) => format!("format {version}, and this engine reads `{FORMAT}`"),
            None => format!("`{format}`: a record of play opens with `{FORMAT}`; one written before records named their format does not"),
        };
        return Err(LogError::at(line, why));
    }
    let (_, engine) = reader.after("engine ")?;
    let start = GameStart::read(&mut reader)?;
    let mut answers: Vec<AnswerLine> = Vec::new();
    while reader.next_starts_with("answer ") {
        let (line, text) = reader.line("an answer")?;
        let answer = AnswerLine::read(text).map_err(|why| LogError::at(line, why))?;
        if answer.number != answers.len() + 1 {
            return Err(LogError::at(line, format!("answer {} follows answer {}", answer.number, answers.len())));
        }
        answers.push(answer);
    }
    let outcome = match reader.optional() {
        Some((line, text)) => Some(Outcome::read(text).map_err(|why| LogError::at(line, why))?),
        None => None,
    };
    if let Some((line, text)) = reader.optional() {
        return Err(LogError::at(line, format!("`{text}` after the record's outcome")));
    }
    Ok(Log { engine: engine.to_string(), start, answers, outcome })
}

fn parsed<T: FromStr>(text: &str, what: &str) -> Result<T, String> {
    text.parse().map_err(|_| format!("{what} `{text}` is not a number"))
}

/// A record's lines being read, numbered from 1.
pub(super) struct Reader<'t> {
    lines: Vec<&'t str>,
    next: usize,
}

impl<'t> Reader<'t> {
    /// The next line and its number, or a refusal naming what was expected.
    pub(super) fn line(&mut self, expected: &str) -> Result<(usize, &'t str), LogError> {
        self.optional().ok_or_else(|| LogError::at(self.lines.len() + 1, format!("the record ends where {expected} was expected")))
    }

    fn optional(&mut self) -> Option<(usize, &'t str)> {
        let line = self.lines.get(self.next).copied()?;
        self.next += 1;
        Some((self.next, line))
    }

    pub(super) fn next_starts_with(&self, head: &str) -> bool {
        self.lines.get(self.next).is_some_and(|line| line.starts_with(head))
    }

    /// The next line's text after `head`.
    pub(super) fn after(&mut self, head: &str) -> Result<(usize, &'t str), LogError> {
        let (line, text) = self.line(&format!("`{}`", head.trim_end()))?;
        let rest = text.strip_prefix(head).ok_or_else(|| LogError::at(line, format!("`{text}` where `{}` was expected", head.trim_end())))?;
        Ok((line, rest))
    }

    /// The next line, which must be `text`.
    pub(super) fn exactly(&mut self, text: &str) -> Result<(), LogError> {
        let (line, found) = self.line(&format!("`{text}`"))?;
        if found != text {
            return Err(LogError::at(line, format!("`{found}` where `{text}` was expected")));
        }
        Ok(())
    }

    /// The number after `head` on the next line.
    pub(super) fn number<T: FromStr>(&mut self, head: &str) -> Result<T, LogError> {
        let (line, text) = self.after(head)?;
        parsed(text, head.trim_end()).map_err(|why| LogError::at(line, why))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::registry::CardRegistry;
    use crate::state::game_config::GameConfig;
    use crate::test_support::{put_in_hand, put_on_battlefield, setup_two_player_game};
    use crate::types::card_types::{CardType, CreatureType};
    use crate::types::colors::Color;
    use crate::types::costs::{AdditionalCost, AlternativeCost, Cost};
    use crate::types::effects::CounterType;
    use crate::types::mana::{ManaCost, ManaType};

    fn card(name: &str) -> std::sync::Arc<crate::objects::card_data::CardData> {
        CardRegistry::default_registry().create(name).unwrap()
    }

    fn dealt() -> GameStart {
        let decks = vec![vec!["Forest".to_string(), "Grizzly Bears".to_string()], vec!["Mountain".to_string(), "Lightning Bolt".to_string()]];
        GameStart::Dealt { seed: 41, config: GameConfig::unrestricted(), decks }
    }

    fn answer(number: usize, step: &str, player: PlayerId, kind: &str, only_legal: bool, chosen: Chosen) -> AnswerLine {
        AnswerLine { number, turn: 1, step: step.to_string(), player, kind: kind.to_string(), only_legal, chosen }
    }

    fn lines(lines: &[&str]) -> String {
        lines.iter().map(|line| format!("{line}\n")).collect()
    }

    /// A record's whole text, pinned: a change here is a change to the
    /// format, and its version goes up when an older reader could not read
    /// the new text.
    #[test]
    fn a_record_s_text_is_pinned() {
        let named = |names: &[&str]| names.iter().map(|name| name.to_string()).collect::<Vec<_>>();
        let log = Log {
            engine: "1de83d3a1b2c".to_string(),
            start: dealt(),
            answers: vec![
                answer(1, "upkeep", 0, "ChoosePriorityAction", true, Chosen::Picks(named(&["pass"]))),
                answer(2, "precombat main", 0, "ChoosePriorityAction", false, Chosen::Picks(named(&["cast Lightning Bolt (#12)"]))),
                answer(3, "precombat main", 0, "ChooseTargets", false, Chosen::Picks(named(&["player 1", "Grizzly Bears (#7)"]))),
                answer(4, "precombat main", 0, "ChooseAdditionalCosts", false, Chosen::Picks(Vec::new())),
                answer(5, "precombat main", 0, "ChooseXValue", false, Chosen::Number(3)),
                answer(6, "combat damage", 0, "AssignCombatDamage", false, Chosen::Allocation(vec![
                    (2, "Wall of Stone (#8)".to_string()),
                    (1, "Hill Giant (#10)".to_string()),
                ])),
                answer(7, "end", 1, "OrderTriggers", false, Chosen::Order(named(&["Soul Warden (#31)", "Soul Warden (#32)"]))),
            ],
            outcome: Some(Outcome::Won(1)),
        };
        let text = lines(&[
            "decision log 2",
            "engine 1de83d3a1b2c",
            "seed 41",
            "life 20",
            "hand size 7",
            "max hand size 7",
            "first player draws rule",
            "mulligans none",
            "deck 0 Forest | Grizzly Bears",
            "deck 1 Mountain | Lightning Bolt",
            "answer 1 [turn 1, upkeep] player 0 ChoosePriorityAction only_legal picks pass",
            "answer 2 [turn 1, precombat main] player 0 ChoosePriorityAction picks cast Lightning Bolt (#12)",
            "answer 3 [turn 1, precombat main] player 0 ChooseTargets picks player 1 | Grizzly Bears (#7)",
            "answer 4 [turn 1, precombat main] player 0 ChooseAdditionalCosts picks",
            "answer 5 [turn 1, precombat main] player 0 ChooseXValue number 3",
            "answer 6 [turn 1, combat damage] player 0 AssignCombatDamage allocation 2 Wall of Stone (#8) | 1 Hill Giant (#10)",
            "answer 7 [turn 1, end] player 1 OrderTriggers order Soul Warden (#31) | Soul Warden (#32)",
            "outcome player 1 wins",
        ]);
        assert_eq!(log.to_string(), text);
        assert_eq!(read(&text), Ok(log));
    }

    /// A scenario's start reads back as written, its text verbatim, and a
    /// record that stopped reads back without an outcome or with its stop.
    #[test]
    fn a_scenario_start_reads_back_as_written() {
        let text = "turn 2\nhand 0: Lightning Bolt\n".to_string();
        let start = GameStart::Scenario { path: "boards/x/x.scenario".to_string(), seed: 5, text };
        let stopped = Outcome::Stopped("line 3, `then: player 0 casts Lightning Bolt`: a reason".to_string());
        for outcome in [None, Some(stopped), Some(Outcome::Draw)] {
            let log = Log { engine: "unknown".to_string(), start: start.clone(), answers: Vec::new(), outcome };
            assert_eq!(read(&log.to_string()), Ok(log));
        }
    }

    /// The log's words for each shape of option, pinned: a change here is a
    /// change to the log's format.
    #[test]
    fn an_option_is_logged_by_what_it_is() {
        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, card("Grizzly Bears"), 0);
        let wall = put_on_battlefield(&mut game, card("Wall of Stone"), 1);
        let land = put_on_battlefield(&mut game, card("Forest"), 0);
        let bolt = put_in_hand(&mut game, card("Lightning Bolt"), 0);
        let forest = put_in_hand(&mut game, card("Forest"), 0);
        let warden = put_on_battlefield(&mut game, card("Soul Warden"), 0);
        let mana = game.objects[&land].card_data.abilities[0].id;
        let gains = game.objects[&warden].card_data.abilities[0].id;
        let ability_on_object = index_and_text_of_effective_ability(&game, warden, gains);
        let red = vec![Cost::Mana(ManaCost::build(&[ManaType::Red], 1))];
        let existence = |id: ObjectId| game.object_ref(id).unwrap();
        let logged = |option: DecisionOption| option.as_logged(&game);

        assert_eq!(logged(DecisionOption::Object(bears)), format!("Grizzly Bears ({bears})"));
        assert_eq!(logged(DecisionOption::ObjectLKI(existence(bears))), format!("Grizzly Bears ({bears}) as it last existed"));
        assert_eq!(logged(DecisionOption::Player(1)), "player 1");
        assert_eq!(logged(DecisionOption::PriorityAction(PriorityAction::Pass)), "pass");
        assert_eq!(logged(DecisionOption::PriorityAction(PriorityAction::CastSpell(bolt))), format!("cast Lightning Bolt ({bolt})"));
        assert_eq!(logged(DecisionOption::PriorityAction(PriorityAction::PlayLand(forest))), format!("play Forest ({forest})"));
        assert_eq!(
            logged(DecisionOption::PriorityAction(PriorityAction::ActivateAbility(land, mana))),
            format!("activate Forest ({land}) ability 1")
        );
        assert_eq!(
            logged(DecisionOption::SingleAttackDeclaration { attacker: bears, attacked_player_or_permanent: AttackTarget::Player(1) }),
            format!("Grizzly Bears ({bears}) attacks player 1")
        );
        assert_eq!(
            logged(DecisionOption::SingleBlockDeclaration { blocker: wall, blocked_attacker: bears }),
            format!("Wall of Stone ({wall}) blocks Grizzly Bears ({bears})")
        );
        assert_eq!(logged(DecisionOption::PrintedManaCost), "mana cost");
        assert_eq!(logged(DecisionOption::AlternativeCost(AlternativeCost::Flashback(red.clone()))), "alternative Flashback {1}{R}");
        assert_eq!(logged(DecisionOption::AdditionalCost(AdditionalCost::Kicker(red))), "additional Kicker {1}{R}");
        let pay_life = |paid_with| CostComponent { cost: Cost::PayLife(2), paid_with };
        assert_eq!(logged(DecisionOption::CostComponent(pay_life(Vec::new()))), "cost pay 2 life");
        assert_eq!(logged(DecisionOption::CostComponent(pay_life(vec![land]))), format!("cost pay 2 life: Forest ({land})"));
        assert_eq!(logged(DecisionOption::Number(3)), "number 3");
        assert_eq!(logged(DecisionOption::ModeSet(Vec::new())), "no modes");
        assert_eq!(logged(DecisionOption::modes(&[2])), "mode 2");
        assert_eq!(logged(DecisionOption::modes(&[1, 3])), "modes 1, 3");
        assert_eq!(logged(DecisionOption::Color(Color::Red)), "color red");
        assert_eq!(logged(DecisionOption::CreatureType(CreatureType::Goblin)), "creature type Goblin");
        assert_eq!(logged(DecisionOption::CardType(CardType::Creature)), "card type Creature");
        assert_eq!(logged(DecisionOption::Word("sickness")), "word sickness");
        assert_eq!(logged(DecisionOption::Pile(Vec::new())), "empty pile");
        assert_eq!(logged(DecisionOption::Pile(vec![bears, land])), format!("pile of Grizzly Bears ({bears}) and Forest ({land})"));
        assert_eq!(logged(DecisionOption::CounterType(CounterType::PlusOnePlusOne)), "counter +1/+1");
        assert_eq!(logged(DecisionOption::ManaTypeToPayGeneric(ManaType::Green)), "mana {G}");
        let triggered = |trigger_kind| TriggerToOrder { trigger_source: existence(warden), trigger_kind, objects_in_trigger_event: vec![bears] };
        assert_eq!(
            logged(DecisionOption::TriggerToOrder(triggered(TriggerKind::PrintedOrGranted { ability_definition: gains, granted_by: None, ability_on_object }))),
            format!("Soul Warden ({warden}), ability 1, for Grizzly Bears ({bears})")
        );
        assert_eq!(
            logged(DecisionOption::TriggerToOrder(triggered(TriggerKind::PrintedOrGranted { ability_definition: gains, granted_by: Some(wall), ability_on_object }))),
            format!("Soul Warden ({warden}), ability 1, granted by Wall of Stone ({wall}), for Grizzly Bears ({bears})")
        );
        assert_eq!(
            logged(DecisionOption::TriggerToOrder(TriggerToOrder {
                trigger_source: existence(warden),
                trigger_kind: TriggerKind::Delayed { objects_referred_to: vec![bears] },
                objects_in_trigger_event: Vec::new(),
            })),
            format!("Soul Warden ({warden}), its delayed ability about Grizzly Bears ({bears})")
        );
        assert_eq!(
            logged(DecisionOption::Replacement(ReplacementEffectFrom::Resolution { source: wall, created_by_stack_object: bolt })),
            format!("Wall of Stone ({wall}), made as {bolt} resolved")
        );
        assert_eq!(
            logged(DecisionOption::Replacement(ReplacementEffectFrom::StaticAbility {
                object: existence(warden),
                ability_definition: gains,
                granted_by: None,
                effect_index: 1,
                ability_on_object,
            })),
            format!("Soul Warden ({warden}), ability 1, its effect 2")
        );
        assert_eq!(
            logged(DecisionOption::Replacement(ReplacementEffectFrom::Counters {
                object: existence(bears),
                counter_type: CounterType::Finality,
                effect: CounterEffectKind::Replacement,
            })),
            format!("Grizzly Bears ({bears}), finality counter")
        );
        assert_eq!(
            logged(DecisionOption::Replacement(ReplacementEffectFrom::Counters {
                object: existence(bears),
                counter_type: CounterType::Shield,
                effect: CounterEffectKind::Prevention,
            })),
            format!("Grizzly Bears ({bears}), shield counter, its prevention")
        );
        assert_eq!(
            logged(DecisionOption::Replacement(ReplacementEffectFrom::GameRule { affected_object: existence(bears), rule: GameRuleReplacement::CommanderZone })),
            format!("Grizzly Bears ({bears}), the commander rule")
        );
    }

    /// A record that does not read names its line and what is wrong.
    #[test]
    fn a_record_that_does_not_read_names_its_line() {
        let refused = |text: &str| read(text).expect_err(text);
        assert_eq!(
            refused("seed 41\n"),
            LogError::at(1, "`seed 41`: a record of play opens with `decision log 2`; one written before records named their format does not")
        );
        assert_eq!(refused("decision log 1\n").why, "format 1, and this engine reads `decision log 2`");
        let open = lines(&opened_by("x", &dealt()).iter().map(String::as_str).collect::<Vec<_>>());
        let after_opening = |rest: &str| refused(&format!("{open}{rest}\n"));
        assert_eq!(after_opening("answer 2 [turn 1, upkeep] player 0 ChoosePriorityAction only_legal picks pass"), LogError::at(11, "answer 2 follows answer 0"));
        assert_eq!(after_opening("answer 1 [turn one, upkeep] player 0 ChoosePriorityAction picks pass").why, "the turn `one` is not a number");
        assert_eq!(
            after_opening("answer 1 [turn 1, upkeep] player 0 ChoosePriorityAction chooses pass").why,
            "`chooses` is no answer's shape: picks, number, allocation or order"
        );
        assert_eq!(after_opening("outcome draw\noutcome draw"), LogError::at(12, "`outcome draw` after the record's outcome"));
        assert_eq!(refused("decision log 2\nengine x\nseed 41\nlife twenty\n"), LogError::at(4, "life `twenty` is not a number"));
    }
}
