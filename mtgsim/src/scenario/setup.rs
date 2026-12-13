//! Setup actions (`setup-architecture.md` §5.3): a scenario's `then:` lines,
//! each one seat's action, resolved by the loader and played by
//! [`SetupDriver`] before anyone else is asked.

use std::cell::{Cell, RefCell};

use super::board::{SetupAction, SetupVerb};
use crate::state::game_state::GameState;
use crate::types::ids::{ObjectId, ObjectOrPlayerId, PlayerId};
use crate::types::mana::ManaCost;
use crate::decision::question::{Reask, Question, DecisionOption};
use crate::decision::provider::{DecisionProvider, PriorityAction, ClientPreferences, RunStopReason};
use crate::autopilot::mana_window_stop::ManaWindowStop;
use crate::autopilot::random::{mana_window_preference, WindowPreference};

/// A scenario's setup actions, in file order, each name resolved through the
/// objects the loader created (`Scenario::build`), so nothing later matches a
/// name against the board.
#[derive(Debug, Clone, Default)]
pub struct SetupActions {
    pub(super) lines: Vec<ResolvedSetupAction>,
}

impl SetupActions {
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }
}

/// One `then:` line, as it is played: the option it picks, by id.
#[derive(Debug, Clone)]
pub(super) struct ResolvedSetupAction {
    pub(super) line: usize,
    /// The line as the file wrote it, which a refusal quotes.
    pub(super) written: SetupAction,
    /// What the line's seat picks when it holds priority, as the engine
    /// offers it: `CastSpell` or `ActivateAbility`.
    pub(super) action: PriorityAction,
    /// `written.targets`, each resolved, in the same order.
    pub(super) targets: Vec<ObjectOrPlayerId>,
}

/// Plays a scenario's setup actions from the board, then hands every prompt
/// to `inner`, the seats' own providers.
///
/// While a line is left, every prompt is the driver's, and every seat stops
/// at every priority point, so none is passed over unseen. The seat holding
/// priority passes until the line's seat holds it, which picks the line's
/// action by id; the action's questions are answered from the line, and its
/// costs paid from the untapped lands, `ManaWindowStop` over the lines as a
/// seat stacks it. Anything else is refused, naming the line: an action
/// the engine does not offer when its seat holds priority, one it rewinds
/// once picked, and a question no line answers. A refusal in play raises a
/// [`RunStopReason`], which `Game::until_stopped` returns naming the line.
pub struct SetupDriver<'a> {
    lines: ManaWindowStop<LineAnswers<'a>>,
}

impl<'a> SetupDriver<'a> {
    pub fn new(setup: SetupActions, inner: &'a dyn DecisionProvider) -> SetupDriver<'a> {
        let answers = LineAnswers { lines: setup.lines, next: Cell::new(0), picked_at: Cell::new(None), taken: RefCell::new(Vec::new()), inner };
        SetupDriver { lines: ManaWindowStop::new(answers) }
    }

    fn answers(&self) -> &LineAnswers<'a> {
        self.lines.inner()
    }

    /// Who answers now: the lines while one is left, the seats after.
    fn asked(&self) -> &dyn DecisionProvider {
        if self.answers().playing() { &self.lines } else { self.answers().inner }
    }
}

impl DecisionProvider for SetupDriver<'_> {
    fn pick_n(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        self.asked().pick_n(game, player, question, reask, options, bounds)
    }

    fn pick_number(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, min: u64, max: u64) -> u64 {
        self.asked().pick_number(game, player, question, reask, min, max)
    }

    fn allocate(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
        total: u64,
        buckets: &[DecisionOption],
        per_bucket_mins: &[u64],
        per_bucket_maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        self.asked().allocate(game, player, question, reask, total, buckets, per_bucket_mins, per_bucket_maxs)
    }

    fn choose_ordering(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options_to_order: &[DecisionOption]) -> Vec<usize> {
        self.asked().choose_ordering(game, player, question, reask, options_to_order)
    }

    fn client_preferences(&self, player: PlayerId) -> ClientPreferences {
        if self.answers().playing() {
            ClientPreferences { asked_when_only_pass_is_legal: true }
        } else {
            self.answers().inner.client_preferences(player)
        }
    }
}

/// The lines' own answers, innermost in the driver's stack.
struct LineAnswers<'a> {
    lines: Vec<ResolvedSetupAction>,
    /// The line being played, or the next to be.
    next: Cell<usize>,
    /// The stack's height when the line's action was picked, until the next
    /// priority prompt shows whether the engine played it: the cast or the
    /// activation puts its object on at this place (CR 601.2a, 602.2a), and
    /// only what it triggers goes above it.
    picked_at: Cell<Option<usize>>,
    /// Which of the line's targets a question has taken.
    taken: RefCell<Vec<bool>>,
    /// The seats' own providers, asked once the last line is played.
    inner: &'a dyn DecisionProvider,
}

/// What in a line answers a question. Every `Question` is named, so a new
/// question decides at birth whether a line answers it: the mode prompt
/// `backlog.md` §2.7 adds brings `mode N` here.
enum LineAnswer<'k> {
    Action,
    Targets(ObjectId),
    /// CR 601.2b's X, for the spell: `x N`.
    X(ObjectId),
    /// CR 601.2g's window, for the spell or the activated permanent.
    Window(ObjectId, &'k ManaCost),
    /// CR 601.2h's generic split.
    Split(ObjectId),
    Unanswered,
}

fn line_answer(question: &Question) -> LineAnswer<'_> {
    match question {
        Question::ChoosePriorityAction => LineAnswer::Action,
        Question::ChooseTargets { for_stack_object } => LineAnswer::Targets(*for_stack_object),
        Question::ChooseWithoutTargeting { source } => LineAnswer::Targets(*source),
        Question::ManaAbilityWindow { paying_for, mana_cost_beyond_pool } => LineAnswer::Window(*paying_for, mana_cost_beyond_pool),
        Question::ChooseManaTypesToPayGeneric { paying_for, .. } => LineAnswer::Split(*paying_for),
        Question::ChooseXValue { source, .. } => LineAnswer::X(*source),
        // Asked while a line plays, with no word to answer them yet: the
        // line's own costs, CR 601.2d's division past the one split, the order
        // of what it triggers, a replacement on its events, and the
        // state-based actions checked before and after it. A board that needs
        // one adds the word.
        Question::ChooseAlternativeCost { .. }
        | Question::ChooseModes { .. }
        | Question::ChooseAdditionalCosts { .. }
        | Question::OrderCostReductions { .. }
        | Question::OrderCostPayments { .. }
        | Question::OrderSimultaneousTimestamps
        | Question::DivideAmongRecipients { .. }
        | Question::ChooseSacrificeForCost { .. }
        | Question::OrderTriggers
        | Question::ChooseWhichSimultaneousEventTriggersDelayedAbility { .. }
        | Question::ChooseReplacementEffectToApply { .. }
        | Question::ApplyOptionalReplacement { .. }
        | Question::PayCostAsObjectEnters { .. }
        | Question::HaveObjectEnterWith { .. }
        | Question::ChooseLegendToKeep { .. }
        | Question::PutCommanderInCommandZone { .. } => LineAnswer::Unanswered,
        // Never asked while a line plays: each waits for a step to pass
        // (combat's declarations and damage, cleanup's discard) or for a spell
        // or ability to resolve, and setup actions do neither. After the last
        // line the seats answer them as in any game, a trampler's damage too.
        Question::DeclareAttackers
        | Question::DeclareBlockers
        | Question::AssignCombatDamage { .. }
        | Question::AssignTrampleDamage { .. }
        | Question::Discard { .. }
        | Question::Scry { .. }
        | Question::OrderLibraryCards { .. }
        | Question::ApplyOptionalEffect { .. }
        | Question::PayCostsAsEffectResolves { .. }
        | Question::ChooseAmountOfManaToPay { .. }
        | Question::AllocatePreventionAmountAmongIncomingDamageSources { .. }
        | Question::ChooseDamageSourceToPreventOrReplace { .. }
        | Question::ChoosePlayerAsObjectEnters { .. }
        | Question::ChoosePlayer { .. }
        | Question::ChooseColor { .. }
        | Question::ChooseCreatureType { .. }
        | Question::ChooseCardType { .. }
        | Question::ChooseNumber { .. }
        | Question::ChooseWord { .. }
        | Question::Vote { .. }
        | Question::SeparateIntoPiles { .. }
        | Question::ChoosePile { .. }
        | Question::ChooseObjectsWithATotal { .. }
        | Question::ChooseWhatEnteringCreatureAttacks { .. }
        | Question::ChooseOtherObjectsToMoveAsObjectEnters { .. }
        | Question::ChooseObjectToCopy { .. } => LineAnswer::Unanswered,
    }
}

impl LineAnswers<'_> {
    fn playing(&self) -> bool {
        self.next.get() < self.lines.len()
    }

    /// The line being played; asked only while one is.
    fn line(&self) -> &ResolvedSetupAction {
        &self.lines[self.next.get()]
    }

    fn refuse(&self, why: impl std::fmt::Display) -> ! {
        let line = self.line();
        RunStopReason::ScenarioLineRefused { scenario_line_number: line.line, scenario_line_text: line.written.to_string(), why: why.to_string() }.stop_run_with_silent_panic()
    }

    fn refuse_question(&self, player: PlayerId, question: &Question) -> ! {
        self.refuse(format!(
            "player {player} is asked {}, which no line answers: a trigger's question, a replacement's, a \"may\", or a cost \
             a line has no word for",
            question.as_str()
        ))
    }

    /// Is `subject` the picked line's own: its object on the stack, or for an
    /// activation the permanent, whose costs CR 602.2b pays as a spell's?
    fn asks_for_the_line(&self, game: &GameState, subject: ObjectId) -> bool {
        let Some(depth) = self.picked_at.get() else { return false };
        game.stack.get(depth) == Some(&subject) || matches!(self.line().action, PriorityAction::ActivateAbility(source, _) if source == subject)
    }

    fn priority(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        self.confirm_played(game);
        if !self.playing() {
            // The last line is played. `Pass` alone is the engine's to take
            // unless the seat stops at every priority point, as it would
            // have been had the driver not been stopping every seat.
            if options.len() == 1 && !self.inner.client_preferences(player).asked_when_only_pass_is_legal {
                return vec![0];
            }
            return self.inner.pick_n(game, player, question, reask, options, bounds);
        }
        let line = self.line();
        let offered = |wanted: &PriorityAction| options.iter().position(|option| *option == DecisionOption::PriorityAction(wanted.clone()));
        if player != line.written.seat {
            // The seat holding priority passes until the line's seat holds it.
            return match offered(&PriorityAction::Pass) {
                Some(pass) => vec![pass],
                None => self.refuse(format!("player {player} holds priority and is not offered a pass")),
            };
        }
        let Some(index) = offered(&line.action) else {
            self.refuse(format!(
                "player {player} holds priority, and the engine does not offer this: the card is not where it can be cast or \
                 activated from now, its timing does not allow it, no target it needs is legal, or the untapped lands cannot pay"
            ));
        };
        self.picked_at.set(Some(game.stack.len()));
        *self.taken.borrow_mut() = vec![false; line.targets.len()];
        vec![index]
    }

    /// The first priority prompt after a line's action was picked shows
    /// whether the engine played it: its object is where it was picked for,
    /// with its stack entry written. A target no question took was the
    /// engine's choice, made where a choice has one legal answer, and must be
    /// among the targets it chose.
    fn confirm_played(&self, game: &GameState) {
        let Some(depth) = self.picked_at.take() else { return };
        let line = self.line();
        let entry = game.stack.get(depth).and_then(|id| game.stack_entries.get(id)).filter(|entry| match line.action {
            PriorityAction::CastSpell(card) => entry.object_id == card,
            PriorityAction::ActivateAbility(source, ability) => {
                entry.ability_ref.is_some_and(|identity| identity.source.id == source && identity.ability == ability)
            }
            PriorityAction::Pass | PriorityAction::PlayLand(_) => false,
        });
        let Some(entry) = entry else {
            self.refuse("the engine rewound it once picked (CR 732.1), most often for a cost the untapped lands cannot pay");
        };
        // An `x N` the engine never asked, X having one legal value, must be
        // that value.
        if let SetupVerb::Casts { x: Some(x) } = line.written.verb
            && entry.x_value != Some(x)
        {
            self.refuse(format!("it says `x {x}`, and the spell was cast with X = {}", entry.x_value.unwrap_or(0)));
        }
        let chosen: Vec<ObjectOrPlayerId> = entry.announced.targets().flat_map(|instance| instance.as_resolved_targets()).collect();
        let untaken = line.targets.iter().zip(self.taken.borrow().iter()).position(|(target, taken)| !taken && !chosen.contains(target));
        if let Some(i) = untaken {
            self.refuse(format!("it names {} as a target, and no target it was cast or activated with is that", line.written.targets[i]));
        }
        self.next.set(self.next.get() + 1);
    }

    /// The line's `x N`, asked for CR 601.2b's X.
    fn line_x(&self, player: PlayerId, question: &Question) -> u64 {
        match self.line().written.verb {
            SetupVerb::Casts { x: Some(x) } => x,
            SetupVerb::Casts { x: None } | SetupVerb::Activates { .. } => {
                self.refuse(format!("player {player} is asked {} (CR 601.2b), and the line has no `x N`", question.as_str()))
            }
        }
    }

    /// One CR 601.2c choice: the line's targets not yet taken, in the line's
    /// order, as many of those the choice offers as it takes.
    fn targets(&self, player: PlayerId, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        let mut picks: Vec<usize> = Vec::new();
        for (target, taken) in self.line().targets.iter().zip(self.taken.borrow_mut().iter_mut()) {
            if picks.len() == bounds.1 {
                break;
            }
            let wanted = DecisionOption::from(*target);
            let offered = (0..options.len()).find(|i| !picks.contains(i) && options[*i] == wanted);
            if let Some(index) = offered.filter(|_| !*taken) {
                picks.push(index);
                *taken = true;
            }
        }
        if picks.len() < bounds.0 {
            self.refuse(format!("player {player} is asked for a target (CR 601.2c), and no `targeting` segment left names one the choice offers"));
        }
        picks
    }

    /// A source that makes a pip still owed, by the random agent's
    /// preference taking its first source rather than a random one, and the
    /// line's own permanent last, since its ability may need to tap it.
    fn tap(&self, game: &GameState, player: PlayerId, remaining: &ManaCost, options: &[DecisionOption]) -> Vec<usize> {
        let allowed: Vec<usize> = match mana_window_preference(game, player, remaining, options) {
            WindowPreference::Useful(indices) => indices,
            WindowPreference::AnyOf(indices) => indices,
            // Nothing offered pays: the payment fails, the engine rewinds the
            // action, and the next priority prompt refuses the line.
            WindowPreference::Hopeless => return Vec::new(),
        };
        let own = match self.line().action {
            PriorityAction::ActivateAbility(source, _) => Some(source),
            PriorityAction::CastSpell(_) | PriorityAction::Pass | PriorityAction::PlayLand(_) => None,
        };
        let on_own = |index: &usize| matches!(options[*index], DecisionOption::PriorityAction(PriorityAction::ActivateAbility(id, _)) if Some(id) == own);
        allowed.iter().copied().find(|index| !on_own(index)).or(allowed.first().copied()).into_iter().collect()
    }
}

/// Each bucket's minimum, then the rest in bucket order up to each bucket's
/// maximum: the caps leave every pip its own mana
/// (`ask_choose_mana_types_to_pay_generic`), so any split they allow pays.
fn generic_split(total: u64, mins: &[u64], maxs: Option<&[u64]>) -> Vec<u64> {
    let mut split = mins.to_vec();
    let mut rest = total.saturating_sub(mins.iter().sum());
    for (i, amount) in split.iter_mut().enumerate() {
        let more = rest.min(maxs.map_or(u64::MAX, |maxs| maxs[i]).saturating_sub(*amount));
        *amount += more;
        rest -= more;
    }
    split
}

impl DecisionProvider for LineAnswers<'_> {
    fn pick_n(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        match line_answer(question) {
            LineAnswer::Action => self.priority(game, player, question, reask, options, bounds),
            LineAnswer::Targets(spell) if self.asks_for_the_line(game, spell) => self.targets(player, options, bounds),
            LineAnswer::Window(subject, remaining) if self.asks_for_the_line(game, subject) => self.tap(game, player, remaining, options),
            LineAnswer::X(spell) if self.asks_for_the_line(game, spell) => {
                let x = self.line_x(player, question);
                let offered = options.iter().position(|option| matches!(option, DecisionOption::Number(n) if *n == x));
                vec![offered.unwrap_or_else(|| self.refuse(format!("its `x {x}` is not among the values of X offered")))]
            }
            _ => self.refuse_question(player, question),
        }
    }

    fn pick_number(&self, game: &GameState, player: PlayerId, question: &Question, _: &Reask, min: u64, max: u64) -> u64 {
        match line_answer(question) {
            LineAnswer::X(spell) if self.asks_for_the_line(game, spell) => {
                let x = self.line_x(player, question);
                if !(min..=max).contains(&x) {
                    self.refuse(format!("its `x {x}` is not offered: X can be {min} to {max} (CR 601.2h)"));
                }
                x
            }
            _ => self.refuse_question(player, question),
        }
    }

    fn allocate(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        _: &Reask,
        total: u64,
        _buckets: &[DecisionOption],
        per_bucket_mins: &[u64],
        per_bucket_maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        match line_answer(question) {
            LineAnswer::Split(subject) if self.asks_for_the_line(game, subject) => generic_split(total, per_bucket_mins, per_bucket_maxs),
            _ => self.refuse_question(player, question),
        }
    }

    fn choose_ordering(&self, _game: &GameState, player: PlayerId, question: &Question, _: &Reask, _items: &[DecisionOption]) -> Vec<usize> {
        self.refuse_question(player, question)
    }
}
