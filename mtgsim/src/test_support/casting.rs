use std::sync::Arc;
use crate::objects::card_data::{AbilityType, CardData};
use crate::state::game_state::GameState;
use crate::types::ids::{ObjectId, PlayerId};
use crate::types::mana::{ManaCost, ManaType};
use crate::decision::provider::{ScriptedDecisionProvider, DecisionProvider};
use super::{chooses_targets, controller, place_triggers, put_in_hand, resolve_top, set_mana_pool, test_dp};
use crate::decision::question::{Question, Reask, DecisionOption, PriorityAction};

use crate::autopilot::mana_window_stop::ManaWindowStop;
use crate::cards::printings::ray_of_command;
use crate::engine::priority::PriorityResult;
use crate::oracle::legality::candidate_priority_actions;
use crate::decision::provider::ClientPreferences;

/// `card` cast from its caster's hand, each part named before
/// [`Cast::on`] casts it, or [`Cast::try_on`] where the rules may refuse it.
///
/// A part left out takes its default: player 0 casts it, paying from the pool
/// as the board has it, and a question casting asks fails the test.
pub fn cast<'a>(card: Arc<CardData>) -> Cast<'a> {
    Cast { card, player: 0, pool: None, targets: &[], answers: None, resolve: false }
}

/// A cast [`cast`] is setting up.
pub struct Cast<'a> {
    card: Arc<CardData>,
    player: PlayerId,
    pool: Option<&'a [(ManaType, u64)]>,
    targets: &'a [DecisionOption],
    answers: Option<&'a dyn DecisionProvider>,
    resolve: bool,
}

impl<'a> Cast<'a> {
    /// Cast by `player` rather than player 0.
    pub fn by(self, player: PlayerId) -> Self {
        Cast { player, ..self }
    }

    /// The caster's pool emptied and filled with exactly `pool` first,
    /// written onto the pool, so nothing triggers on the mana.
    pub fn paying_with(self, pool: &'a [(ManaType, u64)]) -> Self {
        Cast { pool: Some(pool), ..self }
    }

    /// Each instance of "target" answered with the next of `targets`.
    pub fn targeting(self, targets: &'a [DecisionOption]) -> Self {
        Cast { targets, ..self }
    }

    /// `answers` answers what casting asks. Its script holds the targets
    /// too, so it is never given beside [`Cast::targeting`].
    pub fn answering(self, answers: &'a dyn DecisionProvider) -> Self {
        Cast { answers: Some(answers), ..self }
    }

    /// The spell resolves after it is cast: the top of the stack, with
    /// nothing put on it in between.
    pub fn and_resolve(self) -> Self {
        Cast { resolve: true, ..self }
    }

    /// Cast on `game`; the spell's id. A cast the rules refuse fails the test.
    pub fn on(self, game: &mut GameState) -> ObjectId {
        self.try_on(game).expect("castable")
    }

    /// Cast on `game`: the spell's id, or the reason the rules refused it,
    /// with the card left in its caster's hand.
    ///
    /// The caster's seat is a [`ManaWindowStop`] around its provider, as a
    /// shipped client's is. With [`Cast::targeting`], a refusal before the
    /// targets are asked fails the test on the answers left unasked.
    pub fn try_on(self, game: &mut GameState) -> Result<ObjectId, String> {
        assert!(self.targets.is_empty() || self.answers.is_none(), "the targets go in the provider that answers");
        let id = put_in_hand(game, self.card, self.player);
        if let Some(pool) = self.pool {
            set_mana_pool(game, self.player, pool);
        }
        let aim = ScriptedDecisionProvider::new();
        for target in self.targets {
            chooses_targets(&aim, vec![target.clone()]);
        }
        let answers = self.answers.unwrap_or(&aim);
        game.cast_spell(self.player, id, &ManaWindowStop::new(BorrowedProvider(answers)))?;
        if self.resolve {
            resolve_top(game, &test_dp());
        }
        Ok(id)
    }
}

/// A borrowed provider, so [`ManaWindowStop`], which owns what it wraps,
/// can stand in front of one the test keeps.
struct BorrowedProvider<'a>(&'a dyn DecisionProvider);

impl DecisionProvider for BorrowedProvider<'_> {
    fn pick_n(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        self.0.pick_n(game, player, question, reask, options, bounds)
    }

    fn pick_number(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, min: u64, max: u64) -> u64 {
        self.0.pick_number(game, player, question, reask, min, max)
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
        self.0.allocate(game, player, question, reask, total, buckets, per_bucket_mins, per_bucket_maxs)
    }

    fn choose_ordering(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options_to_order: &[DecisionOption]) -> Vec<usize> {
        self.0.choose_ordering(game, player, question, reask, options_to_order)
    }

    fn client_preferences(&self, player: PlayerId) -> ClientPreferences {
        self.0.client_preferences(player)
    }
}

/// Activate `source`'s ability at `index` for `player` and resolve it.
pub fn activate_and_resolve(game: &mut GameState, player: PlayerId, source: ObjectId, index: usize) {
    game.activate_ability(player, source, index, &test_dp()).unwrap();
    resolve_top(game, &test_dp());
}

/// `player` activates `source`'s first activated ability, its one instance of
/// "target" answered with `target`, under a [`ManaWindowStop`] as a shipped
/// client does.
pub fn activate_targeting(game: &mut GameState, player: PlayerId, source: ObjectId, target: ObjectId) -> Result<(), String> {
    let abilities = crate::oracle::characteristics::get_effective_abilities(game, source);
    let index = abilities.iter().position(|a| matches!(a.ability_type, AbilityType::Activated(_))).expect("an activated ability");
    let aim = ScriptedDecisionProvider::new();
    chooses_targets(&aim, vec![DecisionOption::Object(target)]);
    game.activate_ability(player, source, index, &ManaWindowStop::new(aim))
}

/// Player 0 casts Ray of Command at `creature` and it resolves, then
/// state-based actions and triggers as [`place_triggers`] does them.
///
/// `creature` is the one creature an opponent controls, so nothing asks for
/// the target.
pub fn steal_with_ray_of_command(game: &mut GameState, creature: ObjectId) {
    cast(ray_of_command()).paying_with(&[(ManaType::Blue, 4)]).and_resolve().on(game);
    place_triggers(game, &test_dp());
    assert_eq!(controller(game, creature), Some(0));
}

/// `spell_id`, a spell in the active player's hand, cast through a priority
/// round and resolved through the next, `dp` scripted for both.
///
/// Its one target is forced, so nothing asks for it; `generic_split` answers
/// how its generic cost is paid, where that is asked.
pub fn cast_and_resolve_targeted_spell(
    game: &mut GameState,
    dp: &ScriptedDecisionProvider,
    spell_id: ObjectId,
    generic_split: Option<Vec<(DecisionOption, u64)>>,
) {
    dp.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::CastSpell(spell_id))]);
    if let Some(split) = generic_split {
        dp.expect_allocation(
            Question::ChooseManaTypesToPayGeneric { paying_for: ObjectId::UNASSIGNED, total_mana_cost: ManaCost::zero() },
            split,
        );
    }
    let result = game.run_priority_round(dp).unwrap();
    assert_eq!(result, PriorityResult::ActionTaken);
    // Both pass → resolve. The caster is asked while another spell in hand is
    // castable; the opponent has `Pass` alone, which the engine takes.
    if candidate_priority_actions(game, game.active_player).len() > 1 {
        dp.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::PriorityAction(PriorityAction::Pass)]);
    }
    game.run_priority_round(dp).unwrap();
}
