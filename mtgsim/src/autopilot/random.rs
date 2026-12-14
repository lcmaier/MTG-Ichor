// Random DecisionProvider — makes random legal choices for fuzz testing.
//
// Implements the 4-primitive `DecisionProvider` trait by picking uniformly at
// random among the options the engine presents. Holds three pieces of
// interior-mutable state: a per-mana-ability-window activation counter that
// caps pathological filter-ability chains during fuzz, the pool multiplier it
// last activated, and the actions a priority window has rejected, which it
// does not choose again (see `pick_n` below).
//
// Tap-before-cast sequencing is *not* RandomDP's concern — the engine runs
// the 601.2g / 602.1b mana-ability-window loop inside `cast_spell` and
// `activate_ability`, prompting this DP once per mana-ability activation.
//
// **It is random among the choices that can pay, not among all of them.**
// Three of its answers are not uniform: in the mana window it taps a mana
// source that makes a pip the cost still needs before it taps anything else,
// least flexible mana source first, and declines when no mana source can make
// a pip that is still owed; and it splits the generic part of a cost only
// across mana the same payment does not need for a pip. A pool multiplier
// (Doubling Cube) doubles what the pool holds, so it is activated once
// nothing else is offered, tapped toward when its doubling is the only mana
// source of a pip still owed, and its input is paid with mana the cost does
// not need for a pip.
// All of these are policy, not payment law — the prompt still offers every
// legal option and the engine still validates what comes back — and they
// exist because an any-color mana base
// (`cards::fixtures::five_color_land_fixture`) turns a uniform tap into a
// five-sided die: land taps per spell cast read 7.66 uniform against 3.18
// with the policy (2026-09-03), and a failed payment rewinds with the lands
// still tapped.
//
// Auto-tap as a *strategic* concern (which dual to tap, whether to save a
// Cavern of Souls for an uncounterable creature later) is a future
// middleware DP concern, not this type's job — see
// `plans/atomic-tests/supplemental-docs/dp-middleware-and-candidate-enumeration.md` §4.

use std::cell::{Cell, RefCell};

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use rand::seq::SliceRandom;

use crate::oracle::mana_supply::{available_mana_sources, controls_a_pool_multiplier, is_pool_multiplier};
use crate::state::game_state::GameState;
use crate::types::ids::{AbilityId, IdCollection, ObjectId, PlayerId};
use crate::types::mana::{ManaBag, ManaCost, ManaSymbol, ManaType};
use crate::decision::question::{contributions_in_option_order, Reask, Question, DecisionOption, RejectionReason, TotalBound};
use crate::decision::provider::{DecisionProvider, PriorityAction};

/// What a mana window's options can do for the pips a cost still owes.
pub(crate) enum WindowPreference {
    /// Indices of the options that make a type some unpaid pip accepts, among
    /// the mana sources with the fewest such types — tap the Forest before the
    /// five-color land, so the land is still there for the pip only it can
    /// make.
    Useful(Vec<usize>),
    /// Nothing but generic (or nothing this policy reads) is owed, or a pip
    /// only a pool multiplier's doubling can make: any of these, which hold
    /// a pool multiplier back while anything else is offered.
    AnyOf(Vec<usize>),
    /// A pip is owed that no offered mana source can make. Tapping anything now
    /// spends mana on a payment that will fail and rewind.
    Hopeless,
}

/// The policy behind [`WindowPreference`], read off `mana_cost_beyond_pool` — the
/// pips the pool does not already cover — and what each offered ability
/// produces. A hybrid pip accepts either half; a mono-hybrid or Phyrexian
/// pip is payable without its color and so expresses no preference; X and
/// generic never do.
pub(crate) fn mana_window_preference(
    game: &GameState,
    player: PlayerId,
    remaining: &ManaCost,
    options: &[DecisionOption],
) -> WindowPreference {
    let mut wanted: Vec<ManaType> = Vec::new();
    let mut owes_a_pip = false;
    for sym in &remaining.symbols {
        match sym {
            ManaSymbol::Colored(t) => {
                owes_a_pip = true;
                wanted.push(*t);
            }
            ManaSymbol::Colorless => {
                owes_a_pip = true;
                wanted.push(ManaType::Colorless);
            }
            ManaSymbol::Hybrid(a, b) => {
                owes_a_pip = true;
                wanted.push(*a);
                wanted.push(*b);
            }
            _ => {}
        }
    }
    // A pool multiplier doubles what the pool holds as it resolves, so
    // everything else is tapped first (`mana-architecture.md` §3.3).
    let (held, first): (Vec<usize>, Vec<usize>) = (0..options.len()).partition(|&i| {
        matches!(&options[i], DecisionOption::PriorityAction(PriorityAction::ActivateAbility(perm, ab)) if is_pool_multiplier(game, *perm, *ab))
    });
    let any = if first.is_empty() { held.clone() } else { first.clone() };
    if !owes_a_pip {
        return WindowPreference::AnyOf(any);
    }

    // Keyed on the definition, as the window is: two grants of one mana
    // ability are one ability the permanent has, not two. An ability can
    // make several types, a land Wild Growth enchants its own and green.
    let mut produces: crate::types::ids::IdMap<(ObjectId, AbilityId), Vec<ManaType>> =
        crate::types::ids::IdMap::new();
    for mana_source in available_mana_sources(game, player) {
        let types = produces.entry((mana_source.permanent_id, mana_source.ability_id.definition())).or_default();
        if !types.contains(&mana_source.produces) {
            types.push(mana_source.produces);
        }
    }
    // How many wanted types each permanent can make: its flexibility.
    let mut flexibility: crate::types::ids::IdMap<ObjectId, usize> =
        crate::types::ids::IdMap::new();
    for ((perm, _), types) in &produces {
        let made_and_wanted = types.iter().filter(|t| wanted.contains(t)).count();
        if made_and_wanted > 0 {
            *flexibility.entry(*perm).or_insert(0) += made_and_wanted;
        }
    }

    let mut useful: Vec<(usize, usize)> = Vec::new();
    let mut unreadable = false;
    for &i in &first {
        let DecisionOption::PriorityAction(PriorityAction::ActivateAbility(perm, ab)) = &options[i] else {
            unreadable = true;
            continue;
        };
        match produces.get(&(*perm, ab.definition())) {
            Some(types) if types.iter().any(|t| wanted.contains(t)) => useful.push((i, flexibility[perm])),
            Some(_) => {}
            None => unreadable = true,
        }
    }
    if useful.is_empty() {
        // An option this policy cannot read might still be the right one, and
        // a pool multiplier's doubling makes what the pool holds: tap toward
        // its input, offered yet or not. Only a fully-read window with
        // nothing useful in it and no doubling to come is hopeless.
        let doubling = !held.is_empty() || controls_a_pool_multiplier(game, player);
        return if unreadable || doubling { WindowPreference::AnyOf(any) } else { WindowPreference::Hopeless };
    }
    let least = useful.iter().map(|(_, f)| *f).min().unwrap();
    WindowPreference::Useful(useful.into_iter().filter(|(_, f)| *f == least).map(|(i, _)| i).collect())
}

/// One mana-ability window, as its prompts are answered.
#[derive(Debug, Clone, Copy)]
struct WindowSeen {
    /// What the window pays for.
    subject: ObjectId,
    activations: u32,
    /// The pips its cost owed at the first prompt, before any mana it made:
    /// what a pool multiplier's input must not spend.
    owed_at_first: ManaBag,
}

/// How far above its least this agent goes for a number with no most
/// printed ("choose a number", CR 107.1b). Nothing in the game bounds one,
/// and a draw over every number would never land on one a board can read.
const REACH_PAST_AN_OPEN_NUMBERS_LEAST: u64 = 10;

/// A decision provider that makes random legal choices.
///
/// Designed for fuzz testing: run many games of Random vs Random to surface
/// panics and edge cases in the engine.
///
/// Implements the 4-primitive `DecisionProvider` trait. The `ask_*` functions
/// in `decision::ask` handle semantic context; this provider just picks randomly
/// among the options presented to it — with one exception: during a
/// `Question::ManaAbilityWindow`, it always activates (never randomly
/// declines) until the per-window activation cap is hit, at which point it
/// declines so the 601.2g / 602.1b loop exits and the engine rolls back any
/// unpayable cost. See `pick_n` for details.
///
/// **`Clone` is the other half of a fork** (`codebase-state.md` item 41). A
/// harness that clones `GameState` at a decision point and plays the branch
/// forward has cloned half the game: this provider's `StdRng` lives outside
/// the state deliberately (`CLAUDE.md`'s second randomness opt-out), so a
/// branch that does not carry it re-randomizes every choice from the fork on.
/// Cloning both streams is what makes a branch a replay; a search that wants
/// determinization reseeds the branch's provider instead.
#[derive(Clone)]
pub struct RandomDecisionProvider {
    /// The mana-ability window being answered. Resets when a new window id is
    /// seen. See `pick_n` for the rationale.
    window: Cell<Option<WindowSeen>>,

    /// The pool multiplier this provider last activated, and the pips the
    /// cost it feeds owes, which paying the multiplier's input leaves alone.
    previous_pool_multiplier: Cell<Option<(ObjectId, ManaBag)>>,

    /// The actions the engine rejected in the priority window this provider
    /// is answering. The engine offers them again, since a person may take one
    /// again (CR 732.2); not choosing them is this agent's policy, which is
    /// what makes its re-picks end (`codebase-state.md` item 193). A window's
    /// first prompt carries no rejection, which is where the list empties.
    rejected_in_window: RefCell<Vec<PriorityAction>>,

    /// The one source of randomness for every decision this provider makes.
    ///
    /// Owned rather than pulled from `rand::rng()` per call: `ThreadRng` is
    /// seeded from the OS, so a provider built on it makes different choices
    /// every process even when the caller passed a seed. `fuzz_games --seed N`
    /// was in exactly that position — the seed reached deck construction and
    /// stopped there. `RefCell` because `DecisionProvider` takes `&self`.
    rng: RefCell<StdRng>,
}

impl RandomDecisionProvider {
    /// Max activations per mana-ability window before RandomDP declines.
    /// Bounds pathological filter-ability chains during fuzz without
    /// constraining legitimate mana plans (real plans rarely exceed ~10).
    pub const WINDOW_ACTIVATION_CAP: u32 = 32;

    /// A provider seeded from the OS — different choices every run.
    ///
    /// For anything that wants to be replayable (the fuzz harness, a test
    /// reproducing a reported panic), use [`RandomDecisionProvider::seeded`].
    #[expect(clippy::disallowed_methods, reason = "the opt-out: a provider nothing needs to replay")]
    pub fn new() -> Self {
        RandomDecisionProvider {
            window: Cell::new(None),
            previous_pool_multiplier: Cell::new(None),
            rejected_in_window: RefCell::new(Vec::new()),
            rng: RefCell::new(StdRng::from_os_rng()),
        }
    }

    /// A provider whose whole decision stream is a function of `seed`.
    ///
    /// Reproducibility also needs the *options* to arrive in the same order,
    /// which the engine's id-ordered sweeps give it. A seeded provider fed a
    /// differently-ordered candidate list picks a different action.
    pub fn seeded(seed: u64) -> Self {
        RandomDecisionProvider {
            window: Cell::new(None),
            previous_pool_multiplier: Cell::new(None),
            rejected_in_window: RefCell::new(Vec::new()),
            rng: RefCell::new(StdRng::seed_from_u64(seed)),
        }
    }

    /// The actions not to choose at this prompt: at a priority prompt, every
    /// action its window has rejected, `reask`'s included; none elsewhere.
    fn actions_to_skip(&self, question: &Question, reask: &Reask) -> Vec<PriorityAction> {
        if !matches!(question, Question::ChoosePriorityAction) {
            return Vec::new();
        }
        let mut rejected = self.rejected_in_window.borrow_mut();
        match reask {
            Reask::Because(RejectionReason::CouldNotComplete(action)) => rejected.push(action.clone()),
            _ => rejected.clear(),
        }
        rejected.clone()
    }
}

impl Default for RandomDecisionProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl DecisionProvider for RandomDecisionProvider {
    fn pick_n(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
        options: &[DecisionOption],
        bounds: (usize, usize),
    ) -> Vec<usize> {
        if options.is_empty() || bounds.1 == 0 {
            return Vec::new();
        }
        let mut rng = self.rng.borrow_mut();

        // In a mana window it activates what can still pay something
        // (`mana_window_preference`) and declines only at the per-window cap
        // (against `{1}: Add one mana of any color` cycled forever) or when a pip
        // is owed that nothing offered makes; an unpayable cost rolls back.
        if let Question::ManaAbilityWindow { paying_for, mana_cost_beyond_pool } =
            question
        {
            let seen = match self.window.get() {
                Some(seen) if seen.subject == *paying_for => seen,
                _ => {
                    self.previous_pool_multiplier.set(None);
                    WindowSeen {
                        subject: *paying_for,
                        activations: 0,
                        owed_at_first: mana_cost_beyond_pool.demand_without_choices().pips,
                    }
                }
            };
            self.window.set(Some(seen));
            if seen.activations >= Self::WINDOW_ACTIVATION_CAP {
                return Vec::new();
            }
            let pick_from: Vec<usize> =
                match mana_window_preference(game, player, mana_cost_beyond_pool, options) {
                    WindowPreference::Useful(indices) | WindowPreference::AnyOf(indices) => indices,
                    WindowPreference::Hopeless => return Vec::new(),
                };
            let idx = pick_from[rng.random_range(0..pick_from.len())];
            if let DecisionOption::PriorityAction(PriorityAction::ActivateAbility(permanent, ability)) = &options[idx]
                && is_pool_multiplier(game, *permanent, *ability)
            {
                self.previous_pool_multiplier.set(Some((*permanent, seen.owed_at_first)));
            }
            self.window.set(Some(WindowSeen { activations: seen.activations + 1, ..seen }));
            return vec![idx];
        }

        let count = if bounds.0 == bounds.1 {
            bounds.0
        } else {
            rng.random_range(bounds.0..=bounds.1)
        };

        // Under a total, a draw of `count` options would be refused most of
        // the time, so the pick is built one option at a time, in a random
        // order. An option is put back when the pick with it is not allowed
        // and its number works against the limit. One that works toward the
        // limit stays, so a pick still short of "or greater" keeps growing.
        // A pick that ends too small or not allowed is swapped for one that
        // is allowed: the engine asks only when there is one.
        if let Question::ChooseObjectsWithATotal { total_bound, object_contributions_to_total, .. } = question {
            let contribution_of_each_option = contributions_in_option_order(object_contributions_to_total, options);
            let mut shuffled: Vec<usize> = (0..options.len()).collect();
            shuffled.shuffle(&mut *rng);
            let mut picked: Vec<usize> = Vec::new();
            for idx in shuffled {
                if picked.len() >= count {
                    break;
                }
                picked.push(idx);
                if !total_bound.allows_pick(&contribution_of_each_option, &picked) && works_against(*total_bound, contribution_of_each_option[idx]) {
                    picked.pop();
                }
            }
            if picked.len() < bounds.0 || !total_bound.allows_pick(&contribution_of_each_option, &picked) {
                picked = total_bound.find_an_allowed_pick_if_any(&contribution_of_each_option, bounds).unwrap_or_default();
            }
            picked.sort();
            return picked;
        }

        // For a declaration, dedup on the creature: an attacker attacks one
        // thing (CR 802.3), which the question requires, and each blocker
        // blocks one attacker (CR 509.1a) unless an effect lets it block more,
        // which this policy never uses. For blocks the engine's re-ask remains
        // the net, and this branch just spares it.
        if matches!(question, Question::DeclareAttackers | Question::DeclareBlockers) {
            let mut shuffled: Vec<usize> = (0..options.len()).collect();
            shuffled.shuffle(&mut *rng);
            let mut declared: crate::types::ids::IdSet<ObjectId> = crate::types::ids::IdSet::new();
            let mut picked: Vec<usize> = Vec::new();
            for idx in shuffled {
                if picked.len() >= count {
                    break;
                }
                if let DecisionOption::SingleAttackDeclaration { attacker: creature, .. } | DecisionOption::SingleBlockDeclaration { blocker: creature, .. } = &options[idx] {
                    if declared.insert(*creature) {
                        picked.push(idx);
                    }
                } else {
                    // Unexpected option shape — include anyway (engine will validate).
                    picked.push(idx);
                }
            }
            picked.sort();
            return picked;
        }

        // Filtered before the shuffle, whose draws depend on the length alone,
        // so this agent draws what it drew when the engine filtered the list
        // for it.
        let skip = self.actions_to_skip(question, reask);
        let mut indices: Vec<usize> = (0..options.len())
            .filter(|&i| !matches!(&options[i], DecisionOption::PriorityAction(action) if skip.contains(action)))
            .collect();
        indices.shuffle(&mut *rng);
        indices.truncate(count);
        indices.sort(); // stable ordering for determinism in tests
        indices
    }

    fn pick_number(
        &self,
        _game: &GameState,
        _player: PlayerId,
        _: &Question,
        _: &Reask,
        min: u64,
        max: u64,
    ) -> u64 {
        let mut rng = self.rng.borrow_mut();

        // Uniform over the range, which the engine bounds: CR 601.2b's X is
        // offered only as far as the payment can go (`oracle::x_values`).
        // "Choose a number" with no most printed has no bound to give (CR
        // 107.1b), so how far up to go is this agent's own: a number past
        // the reach below is for an answerer that knows why it wants one.
        if max == u64::MAX {
            return rng.random_range(min..=min.saturating_add(REACH_PAST_AN_OPEN_NUMBERS_LEAST));
        }
        rng.random_range(min..=max)
    }

    fn allocate(
        &self,
        _game: &GameState,
        _player: PlayerId,
        question: &Question,
        _: &Reask,
        total: u64,
        buckets: &[DecisionOption],
        per_bucket_mins: &[u64],
        per_bucket_maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        let n = buckets.len();
        if n == 0 {
            return Vec::new();
        }

        // The prompt's caps already leave every pip of the cost its own mana
        // (`ask_choose_mana_types_to_pay_generic`), so a generic split needs no
        // payment law here — taking them at face value is what a DP is owed.
        let mut caps: Vec<u64> = per_bucket_maxs.map_or(vec![u64::MAX; n], |m| m.to_vec());

        // A pool multiplier's input is paid with what the cost it feeds does
        // not need for a pip, so the doubling keeps that mana, when the split
        // can be made that way.
        if let Question::ChooseManaTypesToPayGeneric { paying_for, .. } = question
            && let Some((multiplier, owed)) = self.previous_pool_multiplier.get()
            && multiplier == *paying_for
        {
            self.previous_pool_multiplier.set(None);
            let kept: Vec<u64> = buckets
                .iter()
                .zip(&caps)
                .map(|(bucket, &cap)| match bucket {
                    DecisionOption::ManaTypeToPayGeneric(mana_type) => cap.saturating_sub(owed[*mana_type as usize]),
                    _ => cap,
                })
                .collect();
            let fits = kept.iter().zip(per_bucket_mins).all(|(cap, min)| cap >= min) && kept.iter().sum::<u64>() >= total;
            if fits {
                caps = kept;
            }
        }

        let mut alloc: Vec<u64> = per_bucket_mins.to_vec();
        let min_sum: u64 = alloc.iter().sum();
        let mut remaining = total.saturating_sub(min_sum);

        // Distribute remaining randomly across buckets, respecting caps
        let mut rng = self.rng.borrow_mut();
        while remaining > 0 {
            let eligible: Vec<usize> = (0..n).filter(|&i| alloc[i] < caps[i]).collect();
            if eligible.is_empty() {
                break;
            }
            let bucket = eligible[rng.random_range(0..eligible.len())];
            let headroom = (caps[bucket] - alloc[bucket]).min(remaining);
            let give = if headroom <= 1 { 1 } else { rng.random_range(1..=headroom) };
            alloc[bucket] += give;
            remaining -= give;
        }

        alloc
    }

    fn choose_ordering(
        &self,
        _game: &GameState,
        _player: PlayerId,
        _: &Question,
        _: &Reask,
        options_to_order: &[DecisionOption],
    ) -> Vec<usize> {
        let mut rng = self.rng.borrow_mut();
        let mut indices: Vec<usize> = (0..options_to_order.len()).collect();
        indices.shuffle(&mut *rng);
        indices
    }
}

/// Whether picking `number` takes a total further from what `total_bound` allows:
/// a positive number under "or less", a negative one under "or greater". A
/// pick under a total puts back only an option that does.
fn works_against(total_bound: TotalBound, number: i64) -> bool {
    match total_bound {
        TotalBound::AtMost(_) => number > 0,
        TotalBound::AtLeast(_) => number < 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::printings::forest;
    use crate::cards::fixtures::five_color_land_fixture;
    use crate::oracle::mana_supply::ManaAbilityWindowOffer;
    use crate::test_support::{put_on_battlefield, setup_two_player_game};
    use crate::test_support::setup_two_player_game as setup_basic_game;

    /// The window's options for player 0, as `ask_mana_ability_window`
    /// builds them, and what each produces.
    fn window_options(game: &GameState) -> (Vec<DecisionOption>, Vec<ManaType>) {
        let legal = ManaAbilityWindowOffer::read(game, 0).options(game);
        let produces: std::collections::HashMap<_, _> = available_mana_sources(game, 0)
            .into_iter()
            .map(|s| ((s.permanent_id, s.ability_id), s.produces))
            .collect();
        let options = legal
            .iter()
            .map(|(p, a)| DecisionOption::PriorityAction(PriorityAction::ActivateAbility(*p, *a)))
            .collect();
        let types = legal.iter().map(|k| produces[k]).collect();
        (options, types)
    }

    fn window(remaining: ManaCost) -> Question {
        Question::ManaAbilityWindow {
            paying_for: crate::types::ids::new_object_id(),
            mana_cost_beyond_pool: remaining,
        }
    }

    /// A five-color land offers five abilities; with `{G}` still owed the
    /// agent taps it for green every time, not one time in five.
    #[test]
    fn mana_window_taps_for_the_pip_still_owed() {
        let mut game = setup_two_player_game();
        put_on_battlefield(&mut game, five_color_land_fixture(), 0);
        let (options, types) = window_options(&game);
        assert_eq!(options.len(), 5);
        for seed in 0..20u64 {
            let dp = RandomDecisionProvider::seeded(seed);
            let question = window(ManaCost::build(&[ManaType::Green], 0));
            let pick = dp.pick_n(&game, 0, &question, &Reask::No, &options, (0, 1));
            assert_eq!(types[pick[0]], ManaType::Green, "seed {seed}");
        }
    }

    /// `{G}{U}` owed, a Forest and a five-color land offered: the Forest goes
    /// first, because it is the mana source that can only make one of the two.
    #[test]
    fn mana_window_taps_the_least_flexible_source_first() {
        let mut game = setup_two_player_game();
        let forest = put_on_battlefield(&mut game, forest(), 0);
        put_on_battlefield(&mut game, five_color_land_fixture(), 0);
        let (options, _) = window_options(&game);
        assert_eq!(options.len(), 6);
        for seed in 0..20u64 {
            let dp = RandomDecisionProvider::seeded(seed);
            let question = window(ManaCost::build(&[ManaType::Green, ManaType::Blue], 0));
            let pick = dp.pick_n(&game, 0, &question, &Reask::No, &options, (0, 1));
            let DecisionOption::PriorityAction(PriorityAction::ActivateAbility(perm, _)) = options[pick[0]]
            else {
                panic!("not an activation")
            };
            assert_eq!(perm, forest, "seed {seed}");
        }
    }

    /// Only generic owed: every mana source is fair game, and the agent still
    /// never declines while one is offered.
    #[test]
    fn mana_window_taps_anything_for_generic() {
        let mut game = setup_two_player_game();
        put_on_battlefield(&mut game, five_color_land_fixture(), 0);
        let (options, types) = window_options(&game);
        let mut seen = std::collections::HashSet::new();
        for seed in 0..40u64 {
            let dp = RandomDecisionProvider::seeded(seed);
            let question = window(ManaCost::build(&[], 1));
            let pick = dp.pick_n(&game, 0, &question, &Reask::No, &options, (0, 1));
            assert_eq!(pick.len(), 1);
            seen.insert(types[pick[0]]);
        }
        assert!(seen.len() > 1, "generic is paid with whatever comes: {seen:?}");
    }

    /// `{U}` owed and only a Forest offered: decline, so the engine rewinds
    /// with the Forest untapped instead of after burning it.
    #[test]
    fn mana_window_declines_when_no_source_can_make_an_owed_pip() {
        let mut game = setup_two_player_game();
        put_on_battlefield(&mut game, forest(), 0);
        let (options, _) = window_options(&game);
        assert_eq!(options.len(), 1);
        let dp = RandomDecisionProvider::seeded(1);
        let question = window(ManaCost::build(&[ManaType::Blue], 0));
        assert!(dp.pick_n(&game, 0, &question, &Reask::No, &options, (0, 1)).is_empty());
    }

    #[test]
    fn test_random_dp_pick_n_empty() {
        let dp = RandomDecisionProvider::new();
        let game = setup_basic_game();
        let question = Question::ChoosePriorityAction;
        let result = dp.pick_n(&game, 0, &question, &Reask::No, &[], (0, 0));
        assert!(result.is_empty());
    }

    #[test]
    fn test_random_dp_pick_n_selects_within_bounds() {
        let dp = RandomDecisionProvider::new();
        let game = setup_basic_game();
        let question = Question::ChoosePriorityAction;
        let options = vec![DecisionOption::PriorityAction(PriorityAction::Pass); 3];
        let result = dp.pick_n(&game, 0, &question, &Reask::No, &options, (1, 2));
        assert!(!result.is_empty() && result.len() <= 2);
        for &idx in &result {
            assert!(idx < 3);
        }
    }

    /// `[Pass, Cast, Cast, Cast]`, the casts of fresh ids.
    fn priority_options() -> Vec<DecisionOption> {
        let mut options = vec![DecisionOption::PriorityAction(PriorityAction::Pass)];
        options.extend((0..3).map(|_| DecisionOption::PriorityAction(PriorityAction::CastSpell(crate::types::ids::new_object_id()))));
        options
    }

    fn action(option: &DecisionOption) -> PriorityAction {
        match option {
            DecisionOption::PriorityAction(action) => action.clone(),
            other => panic!("{other:?} is no priority action"),
        }
    }

    /// The window asking again, having reversed `rejected`.
    fn re_ask(rejected: &DecisionOption) -> Reask {
        Reask::Because(RejectionReason::CouldNotComplete(action(rejected)))
    }

    /// Item 193: the agent skips what its window rejected, which the engine no
    /// longer does for it, and draws what it drew when the engine did. One
    /// agent is offered the whole list and told a cast was rejected; its twin,
    /// at the same seed, is offered the list without that cast.
    #[test]
    fn a_rejected_action_is_skipped_and_the_draw_is_the_filtered_lists() {
        let game = setup_basic_game();
        let first = Question::ChoosePriorityAction;
        let options = priority_options();
        let filtered: Vec<DecisionOption> =
            options.iter().enumerate().filter(|(i, _)| *i != 2).map(|(_, option)| option.clone()).collect();
        for seed in 0..64 {
            let (told, twin) = (RandomDecisionProvider::seeded(seed), RandomDecisionProvider::seeded(seed));
            assert_eq!(told.pick_n(&game, 0, &first, &Reask::No, &options, (1, 1)), twin.pick_n(&game, 0, &first, &Reask::No, &options, (1, 1)));
            let picked = told.pick_n(&game, 0, &Question::ChoosePriorityAction, &re_ask(&options[2]), &options, (1, 1));
            let twin_picked = twin.pick_n(&game, 0, &first, &Reask::No, &filtered, (1, 1));
            assert_ne!(picked, [2], "seed {seed}: the rejected cast was chosen again");
            assert_eq!(action(&options[picked[0]]), action(&filtered[twin_picked[0]]), "seed {seed}");
        }
    }

    /// A window's rejections add up, and a prompt that rejects nothing starts
    /// a new window, where every action may be chosen again.
    #[test]
    fn a_windows_rejections_add_up_and_a_new_window_forgets_them() {
        let game = setup_basic_game();
        let first = Question::ChoosePriorityAction;
        let options = priority_options();
        let dp = RandomDecisionProvider::seeded(7);
        dp.pick_n(&game, 0, &first, &Reask::No, &options, (1, 1));
        dp.pick_n(&game, 0, &Question::ChoosePriorityAction, &re_ask(&options[1]), &options, (1, 1));
        dp.pick_n(&game, 0, &Question::ChoosePriorityAction, &re_ask(&options[2]), &options, (1, 1));
        assert_eq!(dp.pick_n(&game, 0, &Question::ChoosePriorityAction, &re_ask(&options[3]), &options, (1, 1)), [0], "every cast was rejected");

        let picks: Vec<usize> = (0..64).map(|_| dp.pick_n(&game, 0, &first, &Reask::No, &options, (1, 1))[0]).collect();
        assert!(picks.iter().any(|&pick| pick != 0), "a new window offers the casts again: {picks:?}");
    }

    #[test]
    fn test_random_dp_pick_number_in_range() {
        let dp = RandomDecisionProvider::new();
        let game = setup_basic_game();
        let source = crate::types::ids::new_object_id();
        let legal_x_values = Box::new(crate::oracle::x_values::LegalXValues::zero_through(10));
        let question = Question::ChooseXValue { source, legal_x_values };
        let result = dp.pick_number(&game, 0, &question, &Reask::No, 0, 10);
        assert!(result <= 10);
    }

    /// "Choose a number greater than 0", with no most: asked up to the
    /// largest number there is, and answered within the agent's own reach
    /// of its least, at every seed.
    #[test]
    fn a_number_with_no_most_is_drawn_within_the_agents_reach() {
        let game = setup_basic_game();
        let offered_numbers = Box::new(crate::oracle::x_values::OfferedNumbers::NoTop { at_least: 1 });
        let source = crate::types::ids::new_object_id();
        let question = Question::ChooseNumber { source, is_secret_choice: false, choosing_for_player: 0, offered_numbers };
        let drawn: Vec<u64> = (0..200).map(|seed| RandomDecisionProvider::seeded(seed).pick_number(&game, 0, &question, &Reask::No, 1, u64::MAX)).collect();
        assert!(drawn.iter().all(|n| (1..=1 + REACH_PAST_AN_OPEN_NUMBERS_LEAST).contains(n)), "{drawn:?}");
        assert!(drawn.iter().any(|&n| n > 1 + REACH_PAST_AN_OPEN_NUMBERS_LEAST / 2), "the whole reach is drawn from: {drawn:?}");
    }

    /// A pick under a total is answered with one the limit allows at every
    /// seed: the engine asks again until it is, so an agent that answered
    /// otherwise would never finish. A negative number makes room, so some
    /// seed keeps the 5 beside the −2. And where the limit refuses the empty
    /// pick ("7 or greater"), a seed whose own pick falls short answers with
    /// the highest total there is.
    #[test]
    fn a_pick_under_a_total_is_answered_inside_the_limit() {
        use crate::types::effects::ObjectValue;
        let game = setup_basic_game();
        let ids: Vec<ObjectId> = (0..4).map(|_| crate::types::ids::new_object_id()).collect();
        let object_contributions_to_total: Vec<(ObjectId, i64)> = ids.iter().copied().zip([5, 3, 2, -2]).collect();
        let options: Vec<DecisionOption> = ids.iter().copied().map(DecisionOption::Object).collect();
        let asked = |total_bound: TotalBound| {
            let question = Question::ChooseObjectsWithATotal {
                source: ids[0],
                is_secret_choice: false,
                choosing_for_player: 0,
                total_kind: ObjectValue::Power,
                total_bound,
                object_contributions_to_total: object_contributions_to_total.clone(),
            };
            (0..200).map(|seed| RandomDecisionProvider::seeded(seed).pick_n(&game, 0, &question, &Reask::No, &options, (0, 4))).collect::<Vec<_>>()
        };
        let total = |picked: &[usize]| picked.iter().map(|&at| object_contributions_to_total[at].1).sum::<i64>();

        let at_most_four = asked(TotalBound::AtMost(4));
        assert!(at_most_four.iter().all(|picked| total(picked) <= 4), "{at_most_four:?}");
        assert!(at_most_four.iter().any(|picked| picked.contains(&0)), "the 5 is kept beside the -2 at some seed");
        assert!(at_most_four.iter().any(Vec::is_empty), "and nothing at all at some seed");

        let at_least_seven = asked(TotalBound::AtLeast(7));
        assert!(at_least_seven.iter().all(|picked| total(picked) >= 7), "{at_least_seven:?}");
        let highest_total = [0, 1, 2];
        assert!(at_least_seven.iter().any(|picked| picked != &highest_total), "the agent's own pick reaches 7 too, not the fallback alone");
    }

    #[test]
    fn test_random_dp_allocate_sums_to_total() {
        let dp = RandomDecisionProvider::new();
        let game = setup_basic_game();
        let id_a = crate::types::ids::new_object_id();
        let id_b = crate::types::ids::new_object_id();
        let question = Question::AssignCombatDamage { attacker_id: id_a };
        let buckets = vec![DecisionOption::Object(id_a), DecisionOption::Object(id_b)];
        let mins = vec![0, 0];
        let result = dp.allocate(&game, 0, &question, &Reask::No, 5, &buckets, &mins, None);
        assert_eq!(result.len(), 2);
        assert_eq!(result.iter().sum::<u64>(), 5);
    }

    /// At three seats the options pair each creature with two players, and a
    /// set naming one twice is illegal (CR 802.3), so this agent never builds it.
    #[test]
    fn a_declaration_names_each_creature_once() {
        let game = setup_basic_game();
        let creatures: [ObjectId; 3] = std::array::from_fn(|_| crate::types::ids::new_object_id());
        let options: Vec<DecisionOption> = creatures
            .iter()
            .flat_map(|&id| [1, 2].map(|player| DecisionOption::SingleAttackDeclaration { attacker: id, attacked_player_or_permanent: crate::state::battlefield::AttackTarget::Player(player) }))
            .collect();
        let question = Question::DeclareAttackers;
        for seed in 0..50 {
            let picked = RandomDecisionProvider::seeded(seed).pick_n(&game, 0, &question, &Reask::No, &options, (0, options.len()));
            let named: Vec<ObjectId> = picked
                .iter()
                .filter_map(|&i| match options[i] {
                    DecisionOption::SingleAttackDeclaration { attacker, .. } => Some(attacker),
                    _ => None,
                })
                .collect();
            assert_eq!(named.len(), named.iter().collect::<std::collections::HashSet<_>>().len(), "seed {seed}: {named:?}");
        }
    }
}
