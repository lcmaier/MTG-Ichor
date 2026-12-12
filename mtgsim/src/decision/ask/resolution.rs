use crate::decision::question::ChoiceMetadata;
use crate::state::game_state::GameState;
use crate::events::unasked::{Unasked, UnaskedAnswer};
use crate::types::card_types::{CardType, CreatureType};
use crate::types::colors::Color;
use crate::types::costs::Cost;
use crate::types::ids::{ObjectId, ObjectRef, PlayerId};
use crate::types::mana::ManaCost;
use crate::oracle::x_values::OfferedNumbers;
use crate::decision::question::{AmountOf, DecisionContext, Question, DecisionOption};
use crate::decision::provider::DecisionProvider;

use super::answer_checking::{answer_pick_n, validate_pick_n};
use super::casting::{ask_order_of_objects, answer_pick_number};

/// Take `object` or leave it, asked as `question`: a resolving effect's "you
/// may" (CR 608.2d), an optional replacement (CR 614.1a) or a commander's move
/// to the command zone (CR 704.6d / 903.9a).
///
/// One option picked or none, which is two answers and so a decision; `asking`
/// names the question in a refusal.
pub fn ask_take_or_leave(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    object: ObjectId,
    question: Question,
    asking: &str,
) -> bool {
    let options = vec![DecisionOption::Object(object)];
    let ctx = DecisionContext::new(question);
    let picked = dp.pick_n(game, chooser, &ctx, &options, (0, 1));
    validate_pick_n(&picked, &options, (0, 1), asking, game, chooser, &ctx);
    !picked.is_empty()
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
    let ctx = DecisionContext::new(Question::Discard { source });
    let mut picked = answer_pick_n(dp, game, player, ctx, &options, (count, count), "discard");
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
    let ctx = DecisionContext::new(Question::Scry { source, how_many });
    let to_bottom = dp.pick_n(game, player, &ctx, &options, bounds);
    validate_pick_n(&to_bottom, &options, bounds, "scry", game, player, &ctx);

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
    let order = ask_order_of_objects(dp, game, player, Question::OrderLibraryCards { source, to_bottom }, &group, "scry_order");
    order.into_iter().map(|i| group[i]).collect()
}

/// CR 118.12 — whether `payer` pays `offer` as `source` resolves: "unless its
/// controller pays {3}", ward's, "you may pay {1}". Asked only of a payer who
/// can pay (CR 118.3); the caller has checked.
pub fn ask_pay_as_it_resolves(
    dp: &dyn DecisionProvider,
    game: &GameState,
    payer: PlayerId,
    source: ObjectId,
    offer: Vec<Cost>,
    any_amount_of: Option<ManaCost>,
) -> bool {
    let question = Question::PayAsItResolves { source, offer, any_amount_of };
    ask_take_or_leave(dp, game, payer, source, question, "pay_as_it_resolves")
}

/// CR 107.3f — how much `payer` pays as `source` resolves, `of` the X in its
/// cost or the copies of an "any amount", from `offered_numbers`, each an amount they
/// can pay.
///
/// One value is answered unasked, and recorded; otherwise asked as
/// an X is.
pub fn ask_choose_amount_to_pay(
    dp: &dyn DecisionProvider,
    game: &GameState,
    payer: PlayerId,
    source: ObjectId,
    of: AmountOf,
    offered_numbers: OfferedNumbers,
) -> u64 {
    answer_pick_number(dp, game, payer, offered_numbers, |offered_numbers| Question::ChooseAmountToPay { source, of, offered_numbers }, "choose_amount_to_pay")
}

/// Asks `chooser` to pick one of `candidates` with the question `question`, or,
/// with a single candidate, takes it without asking. Each candidate is
/// offered as the option `offered_as` makes of it.
fn answer_pick_one<T: Copy>(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    question: Question,
    candidates: &[T],
    offered_as: fn(T) -> DecisionOption,
    asking: &str,
) -> T {
    let options: Vec<DecisionOption> = candidates.iter().map(|candidate| offered_as(*candidate)).collect();
    let index = answer_pick_n(dp, game, chooser, DecisionContext::new(question), &options, (1, 1), asking);
    candidates[index[0]]
}

/// CR 608.2d — choose which of `candidates`, players still in the game, is
/// the one an instruction of `metadata.source` names: "choose a
/// player", or the "an opponent" an instruction names.
pub fn ask_choose_player(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    metadata: ChoiceMetadata,
    candidates: &[PlayerId],
) -> PlayerId {
    answer_pick_one(dp, game, chooser, Question::ChoosePlayer { metadata }, candidates, DecisionOption::Player, "choose_player")
}

/// CR 608.2d, 105.4 — choose one of `candidates` as an instruction of
/// `metadata.source` applies: the five colors, less any the step excludes
/// as previously chosen.
pub fn ask_choose_color(dp: &dyn DecisionProvider, game: &GameState, chooser: PlayerId, metadata: ChoiceMetadata, candidates: &[Color]) -> Color {
    answer_pick_one(dp, game, chooser, Question::ChooseColor { metadata }, candidates, DecisionOption::Color, "choose_color")
}

/// CR 608.2d, 205.3m — choose one of `candidates` as an instruction of
/// `metadata.source` applies: the rule's list, less any the step excludes
/// as previously chosen.
pub fn ask_choose_creature_type(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    metadata: ChoiceMetadata,
    candidates: &[CreatureType],
) -> CreatureType {
    let question = Question::ChooseCreatureType { metadata };
    answer_pick_one(dp, game, chooser, question, candidates, DecisionOption::CreatureType, "choose_creature_type")
}

/// CR 608.2d, 205.2a — choose one of `candidates`, the card types the
/// instruction may name, as an instruction of `metadata.source` applies.
pub fn ask_choose_card_type(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    metadata: ChoiceMetadata,
    candidates: &[CardType],
) -> CardType {
    answer_pick_one(dp, game, chooser, Question::ChooseCardType { metadata }, candidates, DecisionOption::CardType, "choose_card_type")
}

/// CR 608.2d — choose one of `candidates`, words with no rules meaning the
/// card prints ("silence or snitch"), as an instruction of
/// `metadata.source` applies.
pub fn ask_choose_word(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    metadata: ChoiceMetadata,
    candidates: &[&'static str],
) -> &'static str {
    answer_pick_one(dp, game, chooser, Question::ChooseWord { metadata }, candidates, DecisionOption::Word, "choose_word")
}

/// CR 701.38a — `voter`'s one vote, for one of `candidates` (the words the
/// card prints, or the objects it describes), as an instruction of
/// `metadata.source` applies.
///
/// Each candidate is offered as the option `offered_as` makes of it.
pub fn ask_vote<T: Copy>(
    dp: &dyn DecisionProvider,
    game: &GameState,
    voter: PlayerId,
    metadata: ChoiceMetadata,
    candidates: &[T],
    offered_as: fn(T) -> DecisionOption,
) -> T {
    answer_pick_one(dp, game, voter, Question::Vote { metadata, how_many_votes: 1 }, candidates, offered_as, "vote")
}

/// CR 700.3 — `separator` separates `objects` into `how_many_piles` piles as an
/// instruction of `metadata.source` applies.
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
    metadata: ChoiceMetadata,
    objects: &[ObjectRef],
    how_many_piles: u32,
) -> Vec<Vec<ObjectRef>> {
    let mut not_yet_in_a_pile = objects.to_vec();
    let mut piles: Vec<Vec<ObjectRef>> = Vec::new();
    // Every pile but the last is asked for; the last holds the rest.
    for _ in 1..how_many_piles {
        let earlier_piles = piles.iter().map(|pile| pile.iter().map(|object| object.id).collect()).collect();
        let question = Question::SeparateIntoPiles { metadata, how_many_piles, earlier_piles };
        let options: Vec<DecisionOption> = not_yet_in_a_pile.iter().map(|object| DecisionOption::Object(object.id)).collect();
        let pile: Vec<ObjectRef> = if not_yet_in_a_pile.len() < 2 {
            game.note_unasked(separator, Unasked::OneLegalAnswer, || (question, UnaskedAnswer::Picks(options)));
            not_yet_in_a_pile.clone()
        } else {
            let most = not_yet_in_a_pile.len();
            let picked = answer_pick_n(dp, game, separator, DecisionContext::new(question), &options, (0, most), "separate_into_piles");
            not_yet_in_a_pile.iter().enumerate().filter(|(at, _)| picked.contains(at)).map(|(_, object)| *object).collect()
        };
        not_yet_in_a_pile.retain(|object| !pile.contains(object));
        piles.push(pile);
    }
    piles.push(not_yet_in_a_pile);
    piles
}

/// CR 700.3 — `chooser` chooses `how_many` of `piles` as an instruction of
/// `metadata.source` applies, one pile a question, each pile an option
/// listing its objects.
///
/// Returns the chosen piles' indices in `piles`, ascending; every pile when
/// there are no more than `how_many`.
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
    metadata: ChoiceMetadata,
    piles: &[Vec<ObjectRef>],
    how_many: u32,
) -> Vec<usize> {
    let ids = |at: usize| -> Vec<ObjectId> { piles[at].iter().map(|object| object.id).collect() };
    let mut chosen: Vec<usize> = Vec::new();
    while chosen.len() < (how_many as usize).min(piles.len()) {
        let not_yet_chosen: Vec<usize> = (0..piles.len()).filter(|at| !chosen.contains(at)).collect();
        let offered_pile_indices: Vec<usize> = not_yet_chosen
            .iter()
            .copied()
            .filter(|&at| !not_yet_chosen.iter().any(|&earlier| earlier < at && piles[earlier] == piles[at]))
            .collect();
        let options: Vec<DecisionOption> = offered_pile_indices.iter().map(|&at| DecisionOption::Pile(ids(at))).collect();
        let earlier_chosen = chosen.iter().map(|&at| ids(at)).collect();
        let question = Question::ChoosePile { metadata, how_many, earlier_chosen };
        let picked = answer_pick_n(dp, game, chooser, DecisionContext::new(question), &options, (1, 1), "choose_pile");
        chosen.push(offered_pile_indices[picked[0]]);
    }
    chosen.sort();
    chosen
}

/// CR 608.2d — choose a number among `offered_numbers` as an instruction of
/// `metadata.source` applies, asked as an X is.
pub fn ask_choose_number(dp: &dyn DecisionProvider, game: &GameState, chooser: PlayerId, metadata: ChoiceMetadata, offered_numbers: OfferedNumbers) -> u64 {
    answer_pick_number(dp, game, chooser, offered_numbers, |offered_numbers| Question::ChooseNumber { metadata, offered_numbers }, "choose_number")
}

/// The permanent a copy effect captures its values from, a choice it must
/// make: one of `candidates`, and with one the choice is forced and answered
/// unasked.
pub fn ask_choose_object_to_copy(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    candidates: &[ObjectId],
) -> ObjectId {
    assert!(!candidates.is_empty(), "ask_choose_object_to_copy: nothing to choose from for {source}");
    let picked = pick_copy_source(dp, game, chooser, source, candidates, (1, 1));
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
    source: ObjectId,
    candidates: &[ObjectId],
) -> Option<ObjectId> {
    assert!(!candidates.is_empty(), "ask_may_choose_object_to_copy: nothing to choose from for {source}");
    let picked = pick_copy_source(dp, game, chooser, source, candidates, (0, 1));
    picked.first().map(|&i| candidates[i])
}

fn pick_copy_source(
    dp: &dyn DecisionProvider,
    game: &GameState,
    chooser: PlayerId,
    source: ObjectId,
    candidates: &[ObjectId],
    bounds: (usize, usize),
) -> Vec<usize> {
    let options: Vec<DecisionOption> =
        candidates.iter().map(|id| DecisionOption::Object(*id)).collect();
    let ctx = DecisionContext::new(Question::ChooseObjectToCopy { source });
    answer_pick_n(dp, game, chooser, ctx, &options, bounds, "choose_copy_source")
}
