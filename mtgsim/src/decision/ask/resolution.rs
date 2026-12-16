use crate::state::game_state::GameState;
use crate::events::unasked::{Unasked, UnaskedAnswer};
use crate::types::card_types::{CardType, CreatureType};
use crate::types::colors::Color;
use crate::types::costs::Cost;
use crate::types::effects::ObjectValue;
use crate::types::ids::{ObjectId, ObjectOrPlayerId, ObjectRef, PlayerId};
use crate::oracle::x_values::OfferedNumbers;
use crate::decision::question::{Reask, Question, DecisionOption, RejectionReason, TotalBound};
use crate::decision::provider::DecisionProvider;

use super::answer_checking::{answer_pick_n, answer_pick_number, pick_n_at_decision_boundary};
use super::casting::{ask_choose_set_of_objects_and_or_players, ask_order_of_objects};

/// `question`, answered yes or no about `object`: a resolving effect's "you
/// may" (CR 608.2d), a cost paid as a spell or ability resolves (CR 118.12),
/// an optional replacement (CR 614.1a), what an entry replacement offers (CR
/// 614.12a), or a commander's move to the command zone (CR 704.6d / 903.9a).
///
/// `object` is the one option: picked is yes and none picked is no, which
/// is two answers and so a decision.
pub fn ask_yes_or_no(
    question: Question,
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    object: ObjectId,
) -> bool {
    let options = vec![DecisionOption::Object(object)];
    let picked = pick_n_at_decision_boundary(dp, game, chooser, &question, &Reask::No, &options, (0, 1));
    !picked.is_empty()
}

/// CR 115.10 — the objects or players `source` has `player` choose without
/// targeting them: a choose step's objects and an edict's pick as it
/// resolves (CR 608.2d), or the host of an Aura entering without being cast
/// (CR 303.4f).
///
/// `legal_selections` contains everything that may be chosen. Returns the
/// chosen `ObjectOrPlayerId`s.
pub fn ask_choose_without_targeting(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    source: ObjectId,
    legal_selections: &[ObjectOrPlayerId],
    min_selections: usize,
    max_selections: usize,
) -> Vec<ObjectOrPlayerId> {
    ask_choose_set_of_objects_and_or_players(dp, game, player, Question::ChooseWithoutTargeting { source }, legal_selections, min_selections, max_selections)
}

/// A choose step's objects under a total (CR 608.2d): `bounds` of `object_contributions_to_total`'
/// objects, whose numbers add up to a total `total_bound` allows.
///
/// Asked until the answer does: an answer outside it is refused and asked
/// again, with the total it came to. `None`
/// where the bound allows no pick at all ("total power 10 or greater" of
/// creatures that do not reach it), which is a choice that cannot be made; and
/// where it allows none but the empty pick, that is the answer, not asked.
pub fn ask_choose_objects_with_a_total(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    source: ObjectId,
    is_secret_choice: bool,
    choosing_for_player: PlayerId,
    total_kind: ObjectValue,
    total_bound: TotalBound,
    object_contributions_to_total: &[(ObjectId, i64)],
    bounds: (usize, usize),
) -> Option<Vec<ObjectId>> {
    let (options, contribution_of_each_option): (Vec<DecisionOption>, Vec<i64>) =
        object_contributions_to_total.iter().map(|&(object, contribution)| (DecisionOption::Object(object), contribution)).unzip();
    let some_pick_is_allowed = |bounds: (usize, usize)| total_bound.find_an_allowed_pick_if_any(&contribution_of_each_option, bounds).is_some();
    if !some_pick_is_allowed(bounds) {
        return None;
    }
    // Nothing to choose from, as for any pick, is no question.
    if object_contributions_to_total.is_empty() || bounds.1 == 0 {
        return Some(Vec::new());
    }
    let question = Question::ChooseObjectsWithATotal { source, is_secret_choice, choosing_for_player, total_kind, total_bound, object_contributions_to_total: object_contributions_to_total.to_vec() };
    if bounds.0 == 0 && !some_pick_is_allowed((1, bounds.1)) {
        game.note_unasked(player, Unasked::OneLegalAnswer, || (question, UnaskedAnswer::Picks(Vec::new())));
        return Some(Vec::new());
    }
    let mut reask = Reask::No;
    loop {
        let picked = pick_n_at_decision_boundary(dp, game, player, &question, &reask, &options, bounds);
        if total_bound.allows_pick(&contribution_of_each_option, &picked) {
            return Some(picked.iter().map(|&option_index| object_contributions_to_total[option_index].0).collect());
        }
        let total = picked.iter().map(|&option_index| contribution_of_each_option[option_index]).fold(0, i64::saturating_add);
        reask = Reask::Because(RejectionReason::TotalOutsideItsBound { total_kind, total, total_bound });
    }
}

/// CR 701.9b — which cards the affected player discards.
///
/// > 701.9b By default, effects that cause a player to discard a card allow the
/// > affected player to choose which card to discard.
///
/// **One helper for both producers**, CR 514.1's turn-based action and a
/// resolving effect's "discards two cards": `source` is the whole difference
/// and it is only on the prompt. The other two shapes 701.9b names do not come
/// through here — "at random" reads `GameState::rng` at the performer, and
/// "another player chooses" has no card yet.
///
/// Returns the chosen cards **in hand order**, whatever order the provider
/// picked them in, so the graveyard they land in is ordered the way the hand
/// was. Nothing in CR 701.9 gives the discarding player that order, and the two
/// choosers agreeing is worth more than an order no rule names.
///
/// Nothing is asked of an empty hand or a count of zero, and a count that
/// takes the whole hand is its one legal answer, given unasked: what a Mind
/// Rot against a one-card hand is, and it is common.
pub fn ask_discard(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    hand: &[ObjectId],
    count: usize,
    source: Option<ObjectId>,
) -> Vec<ObjectId> {
    // CR 609.3 — an effect does as much as it can, which for a hand shorter
    // than the count is the whole hand.
    let count = count.min(hand.len());
    if count == 0 {
        return Vec::new();
    }
    let options: Vec<DecisionOption> = hand.iter().map(|id| DecisionOption::Object(*id)).collect();
    let question = Question::Discard { source };
    let mut picked = answer_pick_n(dp, game, player, question, &options, (count, count));
    picked.sort();
    picked.into_iter().map(|i| hand[i]).collect()
}

/// CR 701.22a — where the cards a scry looked at go.
///
/// > 701.22a To "scry N" means to look at the top N cards of your library, then
/// > put any number of them on the bottom of your library in any order and the
/// > rest on top of your library in any order.
///
/// `looked_at` is the cards, **top-most first**, and there are `looked_at.len()`
/// of them rather than N: a library shorter than the instruction has fewer, and
/// CR 701.22d ("even if some or all of those actions were impossible") is what
/// makes that a scry anyway rather than a failure.
///
/// Returns `(top, bottom)`, each ordered top-most first within its own group,
/// which is what the caller writes back into the library.
///
/// **Up to three prompts, and the ones with one answer are not asked.**
/// "Any number of them" is the first, bounds `(0, k)`; "in any order" is the
/// other two, asked only of a group holding two or more cards. So Opt — scry 1
/// — asks exactly once and never orders, which is every scry a registered card
/// makes today.
pub fn ask_scry(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    looked_at: &[ObjectId],
    how_many: u64,
    source: Option<ObjectId>,
) -> (Vec<ObjectId>, Vec<ObjectId>) {
    // A scry against an **empty library** (a scry 0 never gets here, CR
    // 701.22b): it still happens (CR 701.22d) and is announced, with nothing to
    // ask, so it is silent like the ordering prompts below.
    if looked_at.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let options: Vec<DecisionOption> =
        looked_at.iter().map(|id| DecisionOption::Object(*id)).collect();
    let bounds = (0, looked_at.len());
    let question = Question::Scry { source, how_many };
    let to_bottom = pick_n_at_decision_boundary(dp, game, player, &question, &Reask::No, &options, bounds);

    let mut bottom: Vec<ObjectId> = Vec::with_capacity(to_bottom.len());
    let mut top: Vec<ObjectId> = Vec::with_capacity(looked_at.len() - to_bottom.len());
    for (i, id) in looked_at.iter().enumerate() {
        if to_bottom.contains(&i) {
            bottom.push(*id);
        } else {
            top.push(*id);
        }
    }
    (order_scry_group(dp, game, player, top, source, false),
     order_scry_group(dp, game, player, bottom, source, true))
}

/// CR 701.22a's "in any order", for one of [`ask_scry`]'s two groups.
fn order_scry_group(
    dp: &dyn DecisionProvider,
    game: &GameState,
    player: PlayerId,
    group: Vec<ObjectId>,
    source: Option<ObjectId>,
    to_bottom: bool,
) -> Vec<ObjectId> {
    if group.len() < 2 {
        return group;
    }
    let order = ask_order_of_objects(Question::OrderLibraryCards { source, to_bottom }, dp, game, player, &group);
    order.into_iter().map(|i| group[i]).collect()
}


/// CR 107.3f — how much `payer` pays as `source` resolves. `variable_cost` is
/// the cost with the amount to choose, mana with an {X} in it or an "any
/// amount", and `payable_amounts` is each amount they can pay.
///
/// One value is answered unasked, and recorded; otherwise asked as
/// an X is.
pub fn ask_choose_amount_of_mana_to_pay(
    dp: &dyn DecisionProvider,
    game: &GameState,
    payer: PlayerId,
    source: ObjectId,
    variable_cost: Cost,
    payable_amounts: OfferedNumbers,
) -> u64 {
    answer_pick_number(dp, game, payer, payable_amounts, |payable_amounts| Question::ChooseAmountOfManaToPay { source, variable_cost, payable_amounts })
}

/// Asks `chooser` `question`, to pick one of `candidates`, or, with a single
/// candidate, takes it without asking. Each candidate is
/// offered as the option `offered_as` makes of it.
fn answer_pick_one<T: Copy>(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    question: Question,
    candidates: &[T],
    offered_as: fn(T) -> DecisionOption,
) -> T {
    let options: Vec<DecisionOption> = candidates.iter().map(|candidate| offered_as(*candidate)).collect();
    let index = answer_pick_n(dp, game, chooser, question, &options, (1, 1));
    candidates[index[0]]
}

/// CR 608.2d — choose which of `candidates`, players still in the game, is
/// the one an instruction of `source` names: "choose a
/// player", or the "an opponent" an instruction names.
pub fn ask_choose_player(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    is_secret_choice: bool,
    choosing_for_player: PlayerId,
    candidates: &[PlayerId],
) -> PlayerId {
    answer_pick_one(dp, game, chooser, Question::ChoosePlayer { source, is_secret_choice, choosing_for_player }, candidates, DecisionOption::Player)
}

/// CR 608.2d, 105.4 — choose one of `candidates` as an instruction of
/// `source` applies: the five colors, less any the step excludes
/// as previously chosen.
pub fn ask_choose_color(dp: &dyn DecisionProvider, game: &GameState, chooser: PlayerId, source: ObjectId, is_secret_choice: bool, choosing_for_player: PlayerId, candidates: &[Color]) -> Color {
    answer_pick_one(dp, game, chooser, Question::ChooseColor { source, is_secret_choice, choosing_for_player }, candidates, DecisionOption::Color)
}

/// CR 608.2d, 205.3m — choose one of `candidates` as an instruction of
/// `source` applies: the rule's list, less any the step excludes
/// as previously chosen.
pub fn ask_choose_creature_type(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    is_secret_choice: bool,
    choosing_for_player: PlayerId,
    candidates: &[CreatureType],
) -> CreatureType {
    let question = Question::ChooseCreatureType { source, is_secret_choice, choosing_for_player };
    answer_pick_one(dp, game, chooser, question, candidates, DecisionOption::CreatureType)
}

/// CR 608.2d, 205.2a — choose one of `candidates`, the card types the
/// instruction may name, as an instruction of `source` applies.
pub fn ask_choose_card_type(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    is_secret_choice: bool,
    choosing_for_player: PlayerId,
    candidates: &[CardType],
) -> CardType {
    answer_pick_one(dp, game, chooser, Question::ChooseCardType { source, is_secret_choice, choosing_for_player }, candidates, DecisionOption::CardType)
}

/// CR 608.2d — choose one of `candidates`, words with no rules meaning the
/// card prints ("silence or snitch"), as an instruction of
/// `source` applies.
pub fn ask_choose_word(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    is_secret_choice: bool,
    choosing_for_player: PlayerId,
    candidates: &[&'static str],
) -> &'static str {
    answer_pick_one(dp, game, chooser, Question::ChooseWord { source, is_secret_choice, choosing_for_player }, candidates, DecisionOption::Word)
}

/// CR 701.38a — `voter`'s one vote, for one of `candidates` (the words the
/// card prints, or the objects it describes), as an instruction of
/// `source` applies.
///
/// Each candidate is offered as the option `offered_as` makes of it.
pub fn ask_vote<T: Copy>(
    dp: &dyn DecisionProvider,
    game: &GameState,
    voter: PlayerId,
    source: ObjectId,
    is_secret_choice: bool,
    choosing_for_player: PlayerId,
    candidates: &[T],
    offered_as: fn(T) -> DecisionOption,
) -> T {
    answer_pick_one(dp, game, voter, Question::Vote { source, is_secret_choice, choosing_for_player, how_many_votes: 1 }, candidates, offered_as)
}

/// CR 700.3 — `separator` separates `objects` into `how_many_piles` piles as an
/// instruction of `source` applies.
///
/// They are asked the objects for each pile but the last, among those not yet
/// in one, the last holding the rest, so
/// each object is in exactly one pile (700.3a) and any pile may be empty
/// (700.3d). Piles are told apart by their objects alone, never by their
/// place, so with fewer than two objects left every answer makes one
/// separation: those objects go into the pile asked for, unasked. Returns
/// the piles in the order made, each in `objects`' order.
pub fn ask_separate_into_piles(
    dp: &dyn DecisionProvider,
    game: &GameState,
    separator: PlayerId,
    source: ObjectId,
    is_secret_choice: bool,
    choosing_for_player: PlayerId,
    objects: &[ObjectRef],
    how_many_piles_to_make: u32,
) -> Vec<Vec<ObjectRef>> {
    let mut not_yet_in_a_pile = objects.to_vec();
    let mut piles: Vec<Vec<ObjectRef>> = Vec::new();
    // Every pile but the last is asked for; the last holds the rest.
    for _ in 1..how_many_piles_to_make {
        let piles_already_made = piles.iter().map(|pile| pile.iter().map(|object| object.id).collect()).collect();
        let question = Question::SeparateIntoPiles { source, is_secret_choice, choosing_for_player, how_many_piles_to_make, piles_already_made };
        let options: Vec<DecisionOption> = not_yet_in_a_pile.iter().map(|object| DecisionOption::Object(object.id)).collect();
        let pile: Vec<ObjectRef> = if not_yet_in_a_pile.len() < 2 {
            game.note_unasked(separator, Unasked::OneLegalAnswer, || (question, UnaskedAnswer::Picks(options)));
            not_yet_in_a_pile.clone()
        } else {
            let most = not_yet_in_a_pile.len();
            let picked = answer_pick_n(dp, game, separator, question, &options, (0, most));
            not_yet_in_a_pile.iter().enumerate().filter(|(option_index, _)| picked.contains(option_index)).map(|(_, object)| *object).collect()
        };
        not_yet_in_a_pile.retain(|object| !pile.contains(object));
        piles.push(pile);
    }
    piles.push(not_yet_in_a_pile);
    piles
}

/// CR 700.3 — `chooser` chooses `how_many_piles_to_choose` of `piles` as an instruction of
/// `source` applies, one pile a question, each pile an option
/// listing its objects.
///
/// Returns the chosen piles' indices in `piles`, ascending; every pile when
/// there are no more than `how_many_piles_to_choose`.
///
/// A player tells piles apart by what is in them, so among the piles not
/// yet chosen, one holding the same objects as an earlier one is not
/// offered again: two empty piles are one option, the first's. Only empty
/// piles can match, since each object is in one pile (CR 700.3a). Asking a
/// pile at a time is what keeps both empty piles choosable when two of
/// three are chosen.
pub fn ask_choose_pile(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    is_secret_choice: bool,
    choosing_for_player: PlayerId,
    piles: &[Vec<ObjectRef>],
    how_many_piles_to_choose: u32,
) -> Vec<usize> {
    let ids = |pile_index: usize| -> Vec<ObjectId> { piles[pile_index].iter().map(|object| object.id).collect() };
    let mut chosen: Vec<usize> = Vec::new();
    while chosen.len() < (how_many_piles_to_choose as usize).min(piles.len()) {
        let not_yet_chosen: Vec<usize> = (0..piles.len()).filter(|pile_index| !chosen.contains(pile_index)).collect();
        let offered_pile_indices: Vec<usize> = not_yet_chosen
            .iter()
            .copied()
            .filter(|&pile_index| !not_yet_chosen.iter().any(|&earlier| earlier < pile_index && piles[earlier] == piles[pile_index]))
            .collect();
        let options: Vec<DecisionOption> = offered_pile_indices.iter().map(|&pile_index| DecisionOption::Pile(ids(pile_index))).collect();
        let piles_already_chosen = chosen.iter().map(|&pile_index| ids(pile_index)).collect();
        let question = Question::ChoosePile { source, is_secret_choice, choosing_for_player, how_many_piles_to_choose, piles_already_chosen };
        let picked = answer_pick_n(dp, game, chooser, question, &options, (1, 1));
        chosen.push(offered_pile_indices[picked[0]]);
    }
    chosen.sort();
    chosen
}

/// CR 608.2d — choose a number among `offered_numbers` as an instruction of
/// `source` applies, asked as an X is.
pub fn ask_choose_number(dp: &dyn DecisionProvider, game: &GameState, chooser: PlayerId, source: ObjectId, is_secret_choice: bool, choosing_for_player: PlayerId, offered_numbers: OfferedNumbers) -> u64 {
    answer_pick_number(dp, game, chooser, offered_numbers, |offered_numbers| Question::ChooseNumber { source, is_secret_choice, choosing_for_player, offered_numbers })
}

/// The permanent a copy effect captures its values from, a choice it must
/// make: one of `candidates`, and with one the choice has one legal answer,
/// taken unasked.
pub fn ask_choose_object_to_copy(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    copy_effect_source: ObjectId,
    candidates: &[ObjectId],
) -> ObjectId {
    assert!(!candidates.is_empty(), "ask_choose_object_to_copy: nothing to choose from for {copy_effect_source}");
    let picked = pick_object_to_copy(dp, game, chooser, copy_effect_source, candidates, (1, 1));
    candidates[picked[0]]
}

/// A copy effect's "you **may**": one of `candidates`, or none.
///
/// Asked with a single candidate too, which is two outcomes: Clone's "you may"
/// lets the choice, made before it enters (CR 614.12a), be nothing (its fourth
/// ruling).
pub fn ask_may_choose_object_to_copy(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    copy_effect_source: ObjectId,
    candidates: &[ObjectId],
) -> Option<ObjectId> {
    assert!(!candidates.is_empty(), "ask_may_choose_object_to_copy: nothing to choose from for {copy_effect_source}");
    let picked = pick_object_to_copy(dp, game, chooser, copy_effect_source, candidates, (0, 1));
    picked.first().map(|&i| candidates[i])
}

fn pick_object_to_copy(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    copy_effect_source: ObjectId,
    candidates: &[ObjectId],
    bounds: (usize, usize),
) -> Vec<usize> {
    let options: Vec<DecisionOption> =
        candidates.iter().map(|id| DecisionOption::Object(*id)).collect();
    let question = Question::ChooseObjectToCopy { copy_effect_source };
    answer_pick_n(dp, game, chooser, question, &options, bounds)
}
