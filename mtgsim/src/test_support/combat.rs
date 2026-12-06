// ---------------------------------------------------------------------------
// Combat state
//
// These write combat state directly rather than going through the combat engine, so a
// test can set up a specific board without replaying a whole declare-attackers step.
// ---------------------------------------------------------------------------

use crate::state::battlefield::{AttackTarget, AttackingInfo, BlockingInfo};
use crate::state::game_state::{GameState, Phase, PhaseType, StepType};
use crate::types::ids::{ObjectId, PlayerId};
use crate::decision::question::{DecisionKind, DecisionOption};
use crate::decision::provider::ScriptedDecisionProvider;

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

/// The active player declares `attacks`, each attacker against its player,
/// after the turn is set to the declare attackers step.
pub fn declare_attackers(game: &mut GameState, attacks: &[(ObjectId, PlayerId)]) {
    let declared = attacks.iter().map(|&(attacker, player)| DecisionOption::AttackerTarget(attacker, AttackTarget::Player(player))).collect();
    game.set_turn_position(Phase { phase_type: PhaseType::Combat, step: Some(StepType::DeclareAttackers) });
    let dp = ScriptedDecisionProvider::new();
    dp.expect_choice(DecisionKind::DeclareAttackers, declared);
    game.process_declare_attackers(&dp).unwrap();
}
