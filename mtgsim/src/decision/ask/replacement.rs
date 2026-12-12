use crate::state::game_state::GameState;
use crate::types::ids::{ObjectId, ObjectRef, PlayerId};
use crate::decision::question::{DecisionContext, Question, DecisionOption, EntryOffer, ChosenPlayerWill};
use crate::decision::provider::DecisionProvider;

use super::answer_checking::{answer_allocate, answer_pick_n, validate_pick_n};
use super::resolution::ask_take_or_leave;

/// Choose which of several applicable replacement or prevention effects to
/// apply (CR 616.1).
///
/// **The caller must not call this with fewer than two candidates.** CR 616.1
/// only makes a choice when "two or more ... are attempting to modify the way
/// an event affects an object or player", and the engine-side consequence is
/// larger than the rule: every existing `ScriptedDecisionProvider` test now
/// reaches the pipeline, and the one-candidate short circuit is what keeps that
/// at zero new prompts.
///
/// The options are the candidates, each named by where it comes from, so two
/// effects of one permanent are two options a log and a client tell apart.
pub fn ask_choose_replacement_effect_to_apply(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    affected_object: Option<ObjectId>,
    effects: Vec<crate::decision::question::ReplacementEffectFrom>,
) -> usize {
    game.diagnostics.record_replacement_prompt();
    assert!(
        effects.len() >= 2,
        "ask_choose_replacement_effect_to_apply: CR 616.1 makes a choice only among two or more \
         applicable effects; called with {}",
        effects.len(),
    );
    let options: Vec<DecisionOption> = effects.into_iter().map(DecisionOption::Replacement).collect();
    let ctx = DecisionContext::new(Question::ChooseReplacementEffectToApply { affected_object });
    let index = dp.pick_n(game, chooser, &ctx, &options, (1, 1));
    validate_pick_n(&index, &options, (1, 1), "choose_replacement", game, chooser, &ctx);
    index[0]
}

/// CR 615.7 — which of several simultaneous sources' damage a "prevent the
/// next N damage" effect prevents.
///
/// `buckets` are `(damage source, amount)` in batch order; the answer is one
/// share per bucket, each at most that source's amount, summing to the smaller
/// of `prevention_amount_left` and the damage on offer. **Two or more buckets, or nothing to
/// ask** — the caller handles one source by preventing `min(prevention_amount_left,
/// amount)` unasked, and the assertion is the same one `ask_choose_replacement_effect_to_apply`
/// makes about CR 616.1.
pub fn ask_allocate_prevention_among_damage_sources(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    prevention_amount_left: u64,
    buckets: &[(ObjectId, u64)],
) -> Vec<u64> {
    assert!(
        buckets.len() >= 2,
        "ask_allocate_prevention_among_damage_sources: CR 615.7 chooses only among two or more sources; called with {}",
        buckets.len(),
    );
    let options: Vec<DecisionOption> =
        buckets.iter().map(|(id, _)| DecisionOption::Object(*id)).collect();
    let maxs: Vec<u64> = buckets.iter().map(|(_, amount)| *amount).collect();
    let mins = vec![0; buckets.len()];
    let total = prevention_amount_left.min(maxs.iter().sum());
    let ctx = DecisionContext::new(Question::AllocatePreventionAmongDamageSources { source, prevention_amount_left });
    answer_allocate(dp, game, chooser, ctx, total, &options, &mins, Some(&maxs), "allocate_prevention_among_sources")
}

/// Choose which of several opponents an entry replacement names as `object`
/// enters, for `role`.
///
/// Xantcha's "an opponent of your choice" to control it (CR 616.1b's
/// `Rewrite::EnterUnderControlOf(PlayerRef::Opponent)`), or tribute's
/// opponent, who may put its counters on (CR 702.104a).
///
/// With one opponent the choice is forced, and answered unasked. CR 614.12a
/// puts the choice before the permanent enters, which holds here because the
/// CR 616.1 loop that asks runs ahead of the performer.
pub fn ask_choose_player_as_object_enters(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    object: ObjectId,
    source: ObjectId,
    role: ChosenPlayerWill,
    candidates: &[PlayerId],
) -> PlayerId {
    assert!(!candidates.is_empty(), "ask_choose_player_as_object_enters: no opponent to choose for {object}");
    let options: Vec<DecisionOption> = candidates.iter().map(|p| DecisionOption::Player(*p)).collect();
    let ctx = DecisionContext::new(Question::ChoosePlayerAsObjectEnters { object, source, role });
    let index = answer_pick_n(dp, game, chooser, ctx, &options, (1, 1), "choose_player_as_object_enters");
    candidates[index[0]]
}

/// CR 614.12a — whether `chooser` takes what an entry replacement offers as
/// `object` enters, yes or no: a shockland's 2 life.
///
/// Asked only of an offer the player can take; the caller has checked a cost is
/// payable.
pub fn ask_accept_as_object_enters(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    object: ObjectId,
    source: ObjectId,
    offer: EntryOffer,
) -> bool {
    let question = Question::AcceptAsObjectEnters { object, source, offer };
    ask_take_or_leave(dp, game, chooser, object, question, "accept_as_object_enters")
}

/// CR 614.13a — choose the objects an entry replacement also moves.
///
/// > 614.13a While applying an effect that modifies how a permanent enters the
/// > battlefield, you may have to choose a number of objects that will also
/// > change zones.
///
/// **Called with one candidate as well as with many, and that is not the
/// CR 616.1 rule.** `ask_choose_replacement_effect_to_apply`'s two-candidate floor is about
/// choosing *between effects*, where one candidate leaves nothing to decide.
/// Here a single candidate is still a real choice — take it or not — because
/// the count's floor is zero. It is skipped only when the candidate list is
/// empty, where there is genuinely nothing to ask.
///
/// `max` is the caller's clamp: the smaller of the effect's own bound and the
/// number of candidates, so CR 609.3's "only as much as possible" is applied
/// before the prompt rather than after it.
pub fn ask_choose_other_objects_to_move_as_object_enters(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    object: ObjectId,
    source: ObjectId,
    to: crate::types::zones::Zone,
    candidates: &[ObjectId],
    max: usize,
) -> Vec<ObjectId> {
    assert!(
        !candidates.is_empty(),
        "ask_choose_other_objects_to_move_as_object_enters: nothing to choose from for {}",
        object,
    );
    let options: Vec<DecisionOption> =
        candidates.iter().map(|id| DecisionOption::Object(*id)).collect();
    let ctx = DecisionContext::new(Question::ChooseOtherObjectsToMoveAsObjectEnters { object, source, to });
    let indices = dp.pick_n(game, chooser, &ctx, &options, (0, max));
    validate_pick_n(&indices, &options, (0, max), "choose_auxiliary_zone_change", game, chooser, &ctx);
    // Sorted, so the batch is built in candidate order however the provider
    // returned its picks — the order the moves are performed in is observable
    // (a graveyard is ordered), and it must not depend on a DP's whim.
    let mut picked: Vec<usize> = indices;
    picked.sort_unstable();
    picked.into_iter().map(|i| candidates[i]).collect()
}

/// CR 609.7a — choose the source of damage a prevention or replacement effect
/// names, as the effect is created.
///
/// `source` is the object whose effect is asking; `candidates` is
/// `oracle::legality::damage_sources`, each existence once: an object as it
/// is, or as it last existed once it has left the zone it was in, which two
/// candidates sharing an id are told apart by.
///
/// With one candidate the choice is forced, and answered unasked.
pub fn ask_choose_damage_source(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    candidates: &[ObjectRef],
) -> ObjectRef {
    assert!(!candidates.is_empty(), "ask_choose_damage_source: no source of damage to choose for {source}");
    let options: Vec<DecisionOption> = candidates
        .iter()
        .map(|&object| match game.find(object).is_some() {
            true => DecisionOption::Object(object.id),
            false => DecisionOption::LastKnown(object),
        })
        .collect();
    let ctx = DecisionContext::new(Question::ChooseDamageSource { source });
    let index = answer_pick_n(dp, game, chooser, ctx, &options, (1, 1), "choose_damage_source");
    candidates[index[0]]
}
