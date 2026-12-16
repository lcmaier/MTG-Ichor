//! Every prompt a game raises says which object it is about.
//!
//! `backlog.md` §2.21: a `Question` is supposed to carry enough that a
//! client can highlight *what* the question is about, and until this test
//! nothing enforced it. The discipline lived in prose on each variant, and
//! `RandomDecisionProvider` picks by index without asking what a prompt means,
//! so the fuzz harness cannot notice a variant that dropped its source.
//! `Question::referenced_object` is the contract (`codebase-state.md` item 141's
//! payload rule): its exhaustive match makes a new variant decide at compile
//! time, and this file checks the runtime half — whole games at two seats and
//! four, each deck a different sixty-card window of the registry, plus one of
//! each variant built by hand for the prompts no registered card raises.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use mtgsim::cards::registry::CardRegistry;
use mtgsim::state::game::Game;
use mtgsim::state::game_config::GameConfig;
use mtgsim::state::game_state::{GameState, PhaseType, StepType};
use mtgsim::types::ids::{ObjectId, ObjectOrPlayerId, PlayerId};
use mtgsim::types::mana::ManaCost;
use mtgsim::types::zones::Zone;
use mtgsim::types::costs::Cost;
use mtgsim::decision::question::{Reask, Question, DecisionOption, EntersWith, ChosenPlayerRole};
use mtgsim::oracle::x_values::LegalXValues;
use mtgsim::decision::provider::DecisionProvider;
use mtgsim::autopilot::random::RandomDecisionProvider;

/// The variants that may answer `referenced_object()` with `None`, and the rule that
/// makes each one so. Beside the assertion rather than in the engine so that
/// adding a name here is a visible decision in review; `Question::referenced_object`'s
/// doc is the same list with the reasons. `Discard` is not here: its `None` is
/// allowed only in the cleanup step, which the recorder checks.
const QUESTIONS_THAT_MAY_HAVE_NO_REFERENCED_OBJECT: &[(&str, &str)] = &[
    ("ChoosePriorityAction", "CR 117.1"),
    ("DeclareAttackers", "CR 508.1a"),
    ("DeclareBlockers", "CR 509.1a"),
    ("ChooseLegendToKeep", "CR 704.5j"),
    // `affected_object: None` — the event is about the choosing player.
    ("ChooseReplacementEffectToApply", "CR 616.1"),
    // Several triggers' sources at once, as `DeclareAttackers` has attackers.
    ("OrderTriggers", "CR 603.3b"),
    // Several objects at once, the same way.
    ("OrderSimultaneousTimestamps", "CR 613.7m"),
];

/// One prompt as the engine raised it: what `referenced_object()` said, and whether the
/// game was in its cleanup step — the one place a `Discard` may have no
/// source (CR 514.1).
struct Raised {
    variant: String,
    referenced_object: Option<ObjectId>,
    at_cleanup: bool,
}

impl Raised {
    fn of(question: &Question, at_cleanup: bool) -> Self {
        Raised { variant: question.as_str().to_string(), referenced_object: question.referenced_object(), at_cleanup }
    }

    /// What every prompt must satisfy, whichever way it was built.
    fn check(&self) {
        if self.referenced_object.is_some() {
            return;
        }
        let allowed = QUESTIONS_THAT_MAY_HAVE_NO_REFERENCED_OBJECT.iter().any(|(name, _)| *name == self.variant)
            || (self.variant == "Discard" && self.at_cleanup);
        assert!(allowed, "{} was asked with no referenced object", self.variant);
    }
}

/// `RandomDecisionProvider` with every prompt recorded on the way through.
struct Recorder {
    inner: RandomDecisionProvider,
    raised: RefCell<Vec<Raised>>,
}

impl Recorder {
    fn seeded(seed: u64) -> Self {
        Recorder {
            inner: RandomDecisionProvider::seeded(seed),
            raised: RefCell::new(Vec::new()),
        }
    }

    fn record(&self, game: &GameState, question: &Question) {
        let at_cleanup = matches!(
            (game.phase.phase_type, game.phase.step),
            (PhaseType::Ending, Some(StepType::Cleanup))
        );
        self.raised.borrow_mut().push(Raised::of(question, at_cleanup));
    }
}

impl DecisionProvider for Recorder {
    fn pick_n(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
        options: &[DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        self.record(game, question);
        self.inner.pick_n(game, player, question, reask, options, bounds)
    }

    fn pick_number(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
        min: u64,
        max: u64,
    ) -> u64 {
        self.record(game, question);
        self.inner.pick_number(game, player, question, reask, min, max)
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
        self.record(game, question);
        self.inner.allocate(game, player, question, reask, total, buckets, per_bucket_mins, per_bucket_maxs)
    }

    fn choose_ordering(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
        options_to_order: &[DecisionOption],
    ) -> Vec<usize> {
        self.record(game, question);
        self.inner.choose_ordering(game, player, question, reask, options_to_order)
    }
}

/// Sixty registered cards, every deck alike, the way `determinism_test`
/// builds a game, at `players` seats for up to `turns` turns. `window` says
/// which sixty: `card_names` is sorted, so the deck is the same in every
/// process, and successive windows walk the registry rather than its head.
fn walk(seed: u64, players: usize, turns: usize, window: usize) -> Vec<Raised> {
    let registry = CardRegistry::default_registry();
    let deck: Vec<_> = registry
        .card_names()
        .iter()
        .cycle()
        .skip(window * 60)
        .take(60)
        .filter_map(|name| registry.create(name).ok())
        .collect();
    let mut game = Game::new(GameConfig::test(), vec![deck; players]).expect("game creation");
    game.reseed(seed);
    let dp = Recorder::seeded(seed);
    game.setup(&dp).expect("setup");
    let mut played = 0;
    while !game.is_over() && played < turns {
        game.run_turn(&dp).expect("turn");
        played += 1;
    }
    dp.raised.into_inner()
}

/// Whole games, two seats and four: every question the engine raises names
/// the object it is about, or is one of those that may have none.
#[test]
fn every_prompt_a_game_raises_says_what_it_is_about() {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0;
    let games = [(0xA4_0001u64, 2), (0xA4_0039, 2), (0xA4_0004, 4), (0xA4_0004, 4)];
    // The decks are windows of the sorted registry, so a card registered
    // ahead of a window changes it; fifty turns raise every kind below on
    // the registry as TR-3b left it, where forty raised no blockers. A card
    // registered ahead of a window can leave its game one that blocks nothing
    // or asks little, and its seed is re-picked then; the commit that moves
    // one says what it read.
    for (window, (seed, players)) in games.into_iter().enumerate() {
        for raised in walk(seed, players, 50, window) {
            raised.check();
            *seen.entry(raised.variant).or_default() += 1;
            total += 1;
        }
    }
    // What the walk reached, for `--nocapture` and the record.
    eprintln!("{total} prompts: {seen:?}");
    // The guard: a walk that raised little would pass the checks for free.
    // About 530 since the engine took the priority prompts that offer `Pass`
    // alone (`engine::priority`), which were most of the 1,000 this once read.
    assert!(total >= 400, "only {total} prompts across four games: {seen:?}");
    for must in [
        "ChoosePriorityAction",
        "DeclareAttackers",
        "DeclareBlockers",
        "ChooseTargets",
        "ManaAbilityWindow",
        "Discard",
    ] {
        assert!(seen.contains_key(must), "no game raised {must}: {seen:?}");
    }
}

/// One of each variant, built by hand: the walk reaches what random games
/// over the registry happen to ask, and this reaches the rest — the
/// alternative and additional cost prompts no registered card raises, the
/// commander SBA, the replacement and copy prompts. The count at the end is
/// what tells the author of a new variant to add its fixture here.
#[test]
fn every_variant_decides_its_referenced_object() {
    let id = ObjectId::UNASSIGNED;
    let kinds = vec![
        Question::ChoosePriorityAction,
        Question::DeclareAttackers,
        Question::DeclareBlockers,
        Question::AssignCombatDamage { attacker_id: id },
        Question::AssignTrampleDamage { attacker_id: id, attacked_player_or_permanent: ObjectOrPlayerId::Player(1) },
        Question::ChooseXValue { source: id, legal_x_values: Box::new(LegalXValues::zero_through(2)) },
        Question::ChooseAlternativeCost { for_stack_object: id },
        Question::ChooseAdditionalCosts { source: id },
        Question::ChooseTargets { for_stack_object: id },
        Question::ChooseManaTypesToPayGeneric { paying_for: id, total_mana_cost: ManaCost::build(&[], 2) },
        Question::OrderCostReductions { paying_for: id },
        Question::OrderCostPayments { paying_for: id },
        Question::OrderSimultaneousTimestamps,
        Question::ManaAbilityWindow { paying_for: id, mana_cost_beyond_pool: ManaCost::build(&[], 1) },
        Question::ChooseSacrificeForCost { paying_for: id, how_many: 1 },
        Question::ChooseReplacementEffectToApply { affected_object: Some(id) },
        Question::ChooseReplacementEffectToApply { affected_object: None },
        Question::ApplyOptionalReplacement { affected_object: None, replacement_effect_source: id },
        Question::ApplyOptionalEffect { source: id },
        Question::AllocatePreventionAmountAmongIncomingDamageSources { prevention_effect_source: id, prevention_amount_left: 3 },
        Question::ChooseDamageSourceToPreventOrReplace { source: id },
        Question::ChoosePlayer { source: id, is_secret_choice: false, choosing_for_player: 0 },
        Question::ChoosePlayerAsObjectEnters { entering_object: id, replacement_effect_source: id, chosen_player_role: ChosenPlayerRole::MayPutCountersOnEnteringObject },
        Question::ChooseOtherObjectsToMoveAsObjectEnters { entering_object: id, replacement_effect_source: id, to_zone: Zone::Graveyard },
        Question::ChooseObjectToCopy { copy_effect_source: id },
        Question::PutCommanderInCommandZone { commander: id },
        Question::Discard { source: Some(id) },
        Question::Scry { source: Some(id), how_many: 2 },
        Question::OrderLibraryCards { source: Some(id), to_bottom: true },
        Question::ChooseLegendToKeep { legend_name: "Isamaru, Hound of Konda".to_string() },
        Question::OrderTriggers,
        Question::PayCostAsObjectEnters { entering_object: id, replacement_effect_source: id, cost: Cost::PayLife(2) },
        Question::ChooseWhichSimultaneousEventTriggersDelayedAbility { ability_source: id },
        Question::ChooseWhatEnteringCreatureAttacks { entering_object: id },
        Question::DivideAmongRecipients { source: id },
        Question::ChooseModes { source: id, mode_texts: Vec::new() },
        Question::PayCostsAsEffectResolves {
            source: id,
            costs: vec![Cost::Sacrifice(mtgsim::types::effects::ObjectFilter::All, 1), Cost::AnyAmountOfMana(mtgsim::types::mana::ManaSymbol::Generic)],
        },
        Question::ChooseAmountOfManaToPay {
            source: id,
            variable_cost: Cost::AnyAmountOfMana(mtgsim::types::mana::ManaSymbol::Colored(mtgsim::types::mana::ManaType::Red)),
            payable_amounts: Box::new(mtgsim::oracle::x_values::OfferedNumbers::Set(vec![0, 2])),
        },
        Question::ChooseColor { source: id, is_secret_choice: false, choosing_for_player: 0 },
        Question::ChooseCreatureType { source: id, is_secret_choice: false, choosing_for_player: 0 },
        Question::ChooseCardType { source: id, is_secret_choice: false, choosing_for_player: 0 },
        Question::ChooseNumber { source: id, is_secret_choice: false, choosing_for_player: 0, offered_numbers: Box::new(mtgsim::oracle::x_values::OfferedNumbers::Interval { at_least: 0, at_most: 10 }) },
        Question::ChooseObjectsWithATotal {
            source: id, is_secret_choice: false, choosing_for_player: 0,
            total_kind: mtgsim::types::effects::ObjectValue::Power,
            total_bound: mtgsim::decision::question::TotalBound::AtMost(4),
            object_contributions_to_total: vec![(id, 2)],
        },
        Question::ChooseWord { source: id, is_secret_choice: false, choosing_for_player: 0 },
        Question::Vote { source: id, is_secret_choice: false, choosing_for_player: 0, how_many_votes: 1 },
        Question::SeparateIntoPiles { source: id, is_secret_choice: false, choosing_for_player: 0, how_many_piles_to_make: 2, piles_already_made: Vec::new() },
        Question::ChoosePile { source: id, is_secret_choice: false, choosing_for_player: 0, how_many_piles_to_choose: 1, piles_already_chosen: Vec::new() },
        Question::ChooseWithoutTargeting { source: id },
        Question::HaveObjectEnterWith { entering_object: id, replacement_effect_source: id, enters_with: EntersWith::Tapped },
    ];
    for question in &kinds {
        Raised::of(question, false).check();
        // `as_str` is a match the compiler holds to the variants, and its
        // strings are checked here against each variant's own name.
        let debug = format!("{question:?}");
        assert_eq!(debug.split([' ', '{', '(']).next(), Some(question.as_str()), "{debug}");
    }
    // Every variant has a place, by a match the compiler holds to the enum:
    // a new variant does not compile here until it has one, and the places
    // the fixtures above reach must be all of them.
    let place = |question: &Question| match question {
        Question::ChoosePriorityAction => 0,
        Question::DeclareAttackers => 1,
        Question::DeclareBlockers => 2,
        Question::AssignCombatDamage { .. } => 3,
        Question::AssignTrampleDamage { .. } => 4,
        Question::ChooseXValue { .. } => 5,
        Question::ChooseAlternativeCost { .. } => 6,
        Question::ChooseAdditionalCosts { .. } => 7,
        Question::ChooseTargets { .. } => 8,
        Question::ChooseManaTypesToPayGeneric { .. } => 9,
        Question::OrderCostReductions { .. } => 10,
        Question::ManaAbilityWindow { .. } => 11,
        Question::ChooseSacrificeForCost { .. } => 12,
        Question::ChooseReplacementEffectToApply { .. } => 13,
        Question::OrderTriggers => 14,
        Question::ApplyOptionalReplacement { .. } => 15,
        Question::ApplyOptionalEffect { .. } => 16,
        Question::AllocatePreventionAmountAmongIncomingDamageSources { .. } => 17,
        Question::ChooseDamageSourceToPreventOrReplace { .. } => 18,
        Question::ChooseWhichSimultaneousEventTriggersDelayedAbility { .. } => 19,
        Question::ChoosePlayer { .. } => 20,
        Question::ChoosePlayerAsObjectEnters { .. } => 21,
        Question::ChooseWhatEnteringCreatureAttacks { .. } => 22,
        Question::ChooseOtherObjectsToMoveAsObjectEnters { .. } => 23,
        Question::ChooseObjectToCopy { .. } => 24,
        Question::PutCommanderInCommandZone { .. } => 25,
        Question::Discard { .. } => 26,
        Question::Scry { .. } => 27,
        Question::OrderLibraryCards { .. } => 28,
        Question::ChooseLegendToKeep { .. } => 29,
        Question::PayCostAsObjectEnters { .. } => 30,
        Question::DivideAmongRecipients { .. } => 31,
        Question::OrderCostPayments { .. } => 32,
        Question::OrderSimultaneousTimestamps => 33,
        Question::ChooseModes { .. } => 34,
        Question::PayCostsAsEffectResolves { .. } => 35,
        Question::ChooseAmountOfManaToPay { .. } => 36,
        Question::ChooseColor { .. } => 37,
        Question::ChooseCreatureType { .. } => 38,
        Question::ChooseCardType { .. } => 39,
        Question::ChooseNumber { .. } => 40,
        Question::ChooseObjectsWithATotal { .. } => 41,
        Question::ChooseWord { .. } => 42,
        Question::Vote { .. } => 43,
        Question::SeparateIntoPiles { .. } => 44,
        Question::ChoosePile { .. } => 45,
        Question::ChooseWithoutTargeting { .. } => 46,
        Question::HaveObjectEnterWith { .. } => 47,
    };
    let reached: BTreeSet<usize> = kinds.iter().map(place).collect();
    assert_eq!(reached, (0..48).collect::<BTreeSet<_>>(), "one fixture per variant, the match's every place");
}
