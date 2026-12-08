use crate::state::battlefield::AttackTarget;
use crate::state::game_state::GameState;
use crate::types::ids::{IdSet, ObjectId, ObjectOrPlayerId, PlayerId};
use crate::decision::question::{DecisionContext, DecisionKind, DecisionOption, Rejection};
use crate::decision::provider::DecisionProvider;

use super::answer_checking::{allocate_unless_forced, pick_n_unless_forced, validate_pick_n};

/// Choose which creatures to declare as attackers.
/// Returns a list of `(attacker_id, attack_target)` pairs.
pub fn ask_choose_attackers(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    legal: &[(ObjectId, AttackTarget)],
) -> Vec<(ObjectId, AttackTarget)> {
    if legal.is_empty() {
        return Vec::new();
    }
    let options: Vec<DecisionOption> = legal
        .iter()
        .map(|&(id, t)| DecisionOption::AttackerTarget(id, t))
        .collect();
    let creatures = legal.iter().map(|&(creature, _)| creature).collect::<IdSet<ObjectId>>().len();
    let ctx = DecisionContext::new(DecisionKind::DeclareAttackers);
    let indices = dp.pick_n(game, player, &ctx, &options, (0, creatures));
    validate_pick_n(&indices, &options, (0, creatures), "choose_attackers", game, player, &ctx);
    if let Err(why) = attacks_fit(&indices, &options) {
        panic!("ask_choose_attackers: DP returned {why}");
    }
    indices.iter().map(|&i| legal[i]).collect()
}

/// Checks that the answer declares no creature attacking twice, and names
/// the creature if it does. Each option is one creature with what it
/// attacks, and `indices` are the picked options' places in `options`. A
/// creature attacks one thing (CR 802.3), so a declaration takes one pair
/// per creature: this is the question's shape, as a repeated index is, and
/// no rule to break.
fn attacks_fit(indices: &[usize], options: &[DecisionOption]) -> Result<(), String> {
    let mut declared: Vec<ObjectId> = Vec::with_capacity(indices.len());
    for &index in indices {
        let Some(creature) = options[index].attacker() else { continue };
        if declared.contains(&creature) {
            return Err(format!("{creature} declared attacking twice"));
        }
        declared.push(creature);
    }
    Ok(())
}

/// Choose which creatures to declare as blockers.
/// Returns a list of `(blocker_id, attacker_id)` pairs.
pub fn ask_choose_blockers(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    legal: &[(ObjectId, ObjectId)],
    rejected: Option<Rejection>,
) -> Vec<(ObjectId, ObjectId)> {
    if legal.is_empty() {
        return Vec::new();
    }
    let options: Vec<DecisionOption> = legal
        .iter()
        .map(|(blocker, attacker)| DecisionOption::BlockerAttacker(*blocker, *attacker))
        .collect();
    let ctx = DecisionContext { kind: DecisionKind::DeclareBlockers, rejected };
    let indices = dp.pick_n(game, player, &ctx, &options, (0, legal.len()));
    validate_pick_n(&indices, &options, (0, legal.len()), "choose_blockers", game, player, &ctx);
    indices.iter().map(|&i| legal[i]).collect()
}

/// Choose how to divide an attacker's combat damage among multiple blockers.
///
/// Uses `allocate` with all-zero per-bucket minimums (2025 rules: no
/// ordering/lethal-first constraint — player freely divides).
pub fn ask_choose_attacker_damage_assignment(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    attacker_id: ObjectId,
    blockers: &[ObjectId],
    power: u64,
) -> Vec<(ObjectId, u64)> {
    let buckets: Vec<DecisionOption> = blockers
        .iter()
        .map(|id| DecisionOption::Object(*id))
        .collect();
    let ctx = DecisionContext::new(DecisionKind::AssignCombatDamage { attacker_id });
    let mins = vec![0u64; buckets.len()];
    let alloc = allocate_unless_forced(dp, game, player, ctx, power, &buckets, &mins, None, "choose_attacker_damage_assignment");
    blockers
        .iter()
        .zip(alloc.iter())
        .filter(|(_, dmg)| **dmg > 0)
        .map(|(id, dmg)| (*id, *dmg))
        .collect()
}

/// Choose how to divide a trampling attacker's damage among blockers and
/// the defending player/planeswalker.
///
/// `per_blocker_mins[i]` is the minimum damage that must be assigned to
/// blocker i (1 if deathtouch, else toughness − `damage_marked`). The
/// defending target bucket has minimum 0. The engine pre-computes these.
///
/// Returns `(blocker_assignments, overflow_to_defender)`.
pub fn ask_choose_trample_damage_assignment(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    attacker_id: ObjectId,
    blockers: &[ObjectId],
    defending_target: ObjectOrPlayerId,
    power: u64,
    per_blocker_mins: &[u64],
    per_bucket_maxs: Option<&[u64]>,
) -> (Vec<(ObjectId, u64)>, u64) {
    // Buckets: one per blocker + one for the defending target (min 0)
    let mut buckets: Vec<DecisionOption> = blockers
        .iter()
        .map(|id| DecisionOption::Object(*id))
        .collect();
    match &defending_target {
        ObjectOrPlayerId::Player(pid) => buckets.push(DecisionOption::Player(*pid)),
        ObjectOrPlayerId::Object(oid) => buckets.push(DecisionOption::Object(*oid)),
    }

    // Build per-bucket minimums: blocker mins + 0 for the defending target
    let mut mins: Vec<u64> = per_blocker_mins.to_vec();
    mins.push(0); // defending target has no minimum

    let ctx = DecisionContext::new(DecisionKind::AssignTrampleDamage {
        attacker_id,
        defending_target,
    });
    let alloc = allocate_unless_forced(
        dp, game, player, ctx, power, &buckets, &mins, per_bucket_maxs, "choose_trample_damage_assignment",
    );

    let blocker_assignments: Vec<(ObjectId, u64)> = blockers
        .iter()
        .zip(alloc.iter())
        .filter(|(_, dmg)| **dmg > 0)
        .map(|(id, dmg)| (*id, *dmg))
        .collect();
    let overflow = alloc[blockers.len()];

    (blocker_assignments, overflow)
}

/// CR 508.4 — choose what a permanent put onto the battlefield attacking
/// attacks, as it enters, among `candidates`.
///
/// With one candidate the choice is forced, and answered unasked, as
/// [`ask_choose_player_as_object_enters`]'s is.
pub fn ask_choose_entering_defender(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    object: ObjectId,
    candidates: &[AttackTarget],
) -> AttackTarget {
    assert!(!candidates.is_empty(), "ask_choose_entering_defender: nothing for {object} to attack");
    let options: Vec<DecisionOption> = candidates
        .iter()
        .map(|&target| match target {
            AttackTarget::Player(player) => DecisionOption::Player(player),
            AttackTarget::Planeswalker(id) | AttackTarget::Battle(id) => DecisionOption::Object(id),
        })
        .collect();
    let ctx = DecisionContext::new(DecisionKind::ChooseEnteringDefender { object });
    let index = pick_n_unless_forced(dp, game, chooser, ctx, &options, (1, 1), "choose_entering_defender");
    candidates[index[0]]
}
