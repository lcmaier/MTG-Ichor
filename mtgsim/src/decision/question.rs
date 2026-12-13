use std::fmt;

use crate::engine::combat::validation::CombatError;
use crate::engine::replacement::{CounterEffectKind, GameRuleReplacement};
use crate::oracle::x_values::LegalXValues;
use crate::state::battlefield::AttackTarget;
use crate::types::colors::Color;
use crate::types::costs::{AdditionalCost, AlternativeCost, Cost};
use crate::types::effects::{CounterType, ModeIndex, ObjectValue};
use crate::types::ids::{AbilityId, ObjectId, ObjectOrPlayerId, ObjectRef, PlayerId};
use crate::state::game_state::GameState;
use crate::types::mana::{ManaCost, ManaSymbol, ManaType};
use crate::types::zones::Zone;

use super::provider::PriorityAction;
use crate::words::display::{ABILITY_IT_NO_LONGER_HAS, additional_cost_label, alternative_cost_label, color_name, cost_words, printed_name};

/// The question a player is asked.
///
/// UIs use this to render appropriate screens. AI agents can match on this for
/// specialized heuristics. Adding a new variant here is the ONLY change needed
/// when a new decision type is introduced — no trait methods or impl changes.
///
/// Exhaustive matching is intentional: single-crate project, compiler flags
/// every match site when a variant is added. **One of those sites is the
/// variant's own contract**: [`Self::referenced_object`] matches without a wildcard, so
/// a new variant decides at birth which object it is about. What it *shows*
/// is `words::display::question`'s, which both clients read and which is
/// exhaustive for the same reason; no text crosses the boundary itself.
///
/// **A payload names things by id and in the CR's vocabulary, never by an
/// engine AST**. What a client needs is what the engine already computed: the
/// options are the legality, the referenced object is which object is asking, and the
/// variant with its fields is the question.
///
/// **`for_stack_object` is the spell or ability on the stack that the
/// question is asked for**, by the id of its object there, on the two
/// variants the rules ask only of an object on the stack: targets, which
/// are announced as a spell or ability is put there and which a mana
/// ability never has (CR 115.1, 605.1a), and an alternative cost, which
/// only a spell has (CR 118.9). For an ability that is its own object on
/// the stack and never the permanent the ability came from.
/// **`source` is the object whose spell, ability or effect asks**, on the
/// variants where the rules do not make that an object on the stack.
/// Modes, an X and optional additional costs are announced for a spell or
/// ability as it is put on the stack, and `source` is its object there in
/// every case asked today. The rules announce them for a mana ability
/// too, which never goes on the stack (CR 605.3b; Kyren Toy has an X in
/// one's cost), and none is asked for one yet. A question
/// asked as an effect resolves holds the resolving spell's or ability's
/// object on the stack, or, where the effect is the rest of a replacement
/// or prevention effect (CR 615.5), the object that effect belongs to; a
/// replacement effect's own question holds its permanent, and an Aura
/// entering holds the Aura. Where a variant fixes the kind of effect, the
/// field says it: `replacement_effect_source`, `prevention_effect_source`,
/// `copy_effect_source`. `metadata` is a
/// [`ChoiceMetadata`] wherever it appears, and holds the asking object as
/// `metadata.source`. A variant's own doc says only what is particular to
/// it. Which object a question is about, across `for_stack_object`,
/// `source`, `paying_for`, `entering_object` and the rest, is
/// [`Self::referenced_object`].
///
/// Only variants that correspond to currently-implemented engine decisions
/// are included. New variants are added as the engine grows — the exhaustive
/// matching ensures every DP impl gets updated at compile time.
#[derive(Debug, Clone)]
pub enum Question {
    // --- Priority & Turn Structure ---
    /// CR 117.1 — what the player with priority does. One pick among the
    /// actions legal now, each a `DecisionOption::Action`.
    ChoosePriorityAction,

    // --- Combat ---
    /// CR 508.1 — which creatures attack, and what each attacks. Any number
    /// of the options, each a `DecisionOption::Attack`: a creature
    /// that can attack, with one thing it can attack.
    DeclareAttackers,
    /// CR 509.1 — which creatures block, and which attacker each blocks. Any
    /// number of the options, each a `DecisionOption::Block`: a
    /// creature that can block, with one attacker it can block.
    DeclareBlockers,
    /// CR 510.1c — how the attacking creature `attacker_id` divides its
    /// combat damage among the creatures blocking it. An allocation: each
    /// option is a blocker, and the answer gives each its share.
    AssignCombatDamage { attacker_id: ObjectId },
    /// CR 702.19b — how `attacker_id`, an attacker with trample, divides its
    /// combat damage among its blockers and `attacked_player_or_permanent`,
    /// the player, planeswalker or battle it attacks. An allocation, as
    /// [`Self::AssignCombatDamage`] is, with what it attacks as one more
    /// option; each blocker has a least share, the lethal damage the rule
    /// assigns first.
    AssignTrampleDamage { attacker_id: ObjectId, attacked_player_or_permanent: ObjectOrPlayerId },

    // --- Casting Pipeline (601.2) ---
    /// CR 601.2b, 603.3c — the modes of `source`, the modal spell or
    /// ability being put on the stack (CR 700.2). One pick of exactly one
    /// `DecisionOption::Modes`, each option one whole legal choice: the sets the
    /// count allows of the modes whose targets can all be chosen (CR 700.2a),
    /// in printed order within a set, the smaller sets first. Not asked when
    /// one set is legal. A client may draw it a mode at a time, each mode
    /// enabled while some offered set still holds the picks so far. `mode_texts`
    /// is each mode's line of the announcing ability's text, by printed
    /// place, for a client to show the modes by (`words::display::mode_label`).
    ChooseModes { source: ObjectId, mode_texts: Vec<(ModeIndex, &'static str)> },
    /// CR 601.2b — the value of X for `source`, the spell being cast
    /// or the ability being activated (CR 602.2b). `legal_x_values` is what the
    /// engine offers and why (`oracle::x_values`), how many times the cost
    /// pays X among it:
    /// asked by `pick_number` over an interval, by `pick_n` over
    /// `DecisionOption::Number` when a rule cuts a gap, and not asked at all
    /// when there is one value. Boxed, since every other kind is smaller.
    ChooseXValue { source: ObjectId, legal_x_values: Box<LegalXValues> },
    /// CR 601.2b / 118.9 — whether to cast `for_stack_object`, the spell, for
    /// its mana cost or for one of its alternative costs. The options are
    /// `NormalCost` first, then the alternatives in printed order.
    ChooseAlternativeCost { for_stack_object: ObjectId },
    /// CR 601.2b / 118.8 — which of the *optional* additional costs (kicker)
    /// of `source`, the spell, the player intends to pay, any number
    /// of them; a mandatory one is in the total and is not offered. Printed
    /// order.
    ChooseAdditionalCosts { source: ObjectId },
    /// The objects and players `for_stack_object` targets (CR 601.2c): a
    /// spell or ability, as it is put on the stack.
    ChooseTargets { for_stack_object: ObjectId },
    /// The objects and players `source` chooses without targeting them
    /// (CR 115.10). Asked for two things, so `source` is one of two: the
    /// spell or ability on the stack as it resolves (CR 608.2d), or an Aura
    /// entering without being cast, whose host is chosen as it enters
    /// (CR 303.4f) and which was never on the stack.
    ChooseWithoutTargeting { source: ObjectId },
    /// "Choose any number of creatures you control with total power 4 or
    /// less", as `metadata.source` resolves (CR 608.2d): the options are objects, and
    /// an answer is legal as a whole, by the sum of its numbers. `total_kind`
    /// is what is added up, power in that example. `object_contributions_to_total` is each option's
    /// own, as the engine read it (CR 608.2h), and `total_bound` is what their sum
    /// over the answer must be. A negative number subtracts
    /// (CR 107.1b), so adding an option can make an answer legal: a client
    /// adds a set up and never masks an option alone. The engine refuses an
    /// answer outside the bound and asks again. `object_contributions_to_total` names each option
    /// by its object, with that object's number.
    ChooseObjectsWithATotal { metadata: ChoiceMetadata, total_kind: ObjectValue, total_bound: TotalBound, object_contributions_to_total: Vec<(ObjectId, i64)> },
    /// How `source` divides an effect: among its targets as it is announced,
    /// once every target is chosen (CR 601.2d), where `source` is the spell
    /// or ability on the stack, or among the objects chosen as it resolves
    /// (CR 608.2d), where it is what every question asked as an effect
    /// resolves holds. The
    /// buckets are those objects and players, each receiving at least one,
    /// and the total is what the text divides; not asked when one split is
    /// left.
    DivideAmongRecipients { source: ObjectId },
    /// CR 601.2h — how the generic part of `total_mana_cost` is split across the
    /// types in the payer's pool, each pip's own type reserved first. The
    /// buckets are the pool's types; asked only when the split has more than one legal allocation
    /// (`decision::ask::who_answers_allocation`). The amount of generic mana
    /// to split is the total the answer must add up to, which every
    /// allocation is asked with, so no field holds it. `total_mana_cost` is all the
    /// mana being paid, colored pips included: the prompt shows it, and the
    /// explanation of why a type's share is capped (`words::why`) names the
    /// pips that reserve that type. `paying_for` is what is being paid
    /// for: the spell, the permanent whose ability is activated, or, for a
    /// cost paid as an effect resolves (CR 118.12), the resolving spell or
    /// ability.
    ChooseManaTypesToPayGeneric { paying_for: ObjectId, total_mana_cost: ManaCost },
    /// CR 601.2f — "if multiple cost reductions apply, the player may apply
    /// them in any order." Asked only with two or more, and only where the
    /// order can change the total: the options are the reductions' own
    /// sources, in the battlefield's id order, and the answer is a
    /// permutation of them; `paying_for` is the spell or ability whose cost
    /// they reduce, as in [`Self::OrderCostPayments`]. Every order gives one
    /// total until a reduction is a hybrid symbol or has a floor.
    OrderCostReductions { paying_for: ObjectId },
    /// CR 601.2h — "they pay all costs … in any order." Asked only where the
    /// order can change the game, after every other choice the payment needs,
    /// and only of the parts it can change it for: the options are those
    /// parts, each by what it costs and what pays it, and the answer is the
    /// order to pay them in, the first first (`engine::payment_order`). Two
    /// parts alike in every word are taken in turn. An order that leaves a part unpayable is
    /// refused and asked again, and the rejection reason names that part. `paying_for` is what is being
    /// paid for, the spell or the permanent whose ability is activated.
    OrderCostPayments { paying_for: ObjectId },
    /// CR 613.7m — the order of the asked player's objects receiving a timestamp at
    /// once, "in the order of that player's choice", each player's in APNAP
    /// order. The options are the objects a timestamp is read for, and the
    /// answer is the order they receive theirs, the earliest first. Asked
    /// only where the order can change the game
    /// (`engine::simultaneous_timestamps`): alike objects never reach it.
    OrderSimultaneousTimestamps,
    /// CR 601.2g, 602.2b — which mana ability the player activates next while
    /// paying for a spell or ability, or none to stop activating them: the
    /// mana ability window. The options are the mana abilities the player can
    /// activate now (CR 605), and an empty pick stops. Asked again after each
    /// activation until the player stops or no ability is left: the window
    /// does not close when the pool covers the cost (CR 605.3a), and stopping
    /// there is the answerer's choice. `paying_for` is what is being paid for, as in
    /// [`Self::ChooseManaTypesToPayGeneric`], and `mana_cost_beyond_pool` is the
    /// mana of its cost that the mana in the player's pool does not cover
    /// yet. Nothing is paid while the window is open.
    ///
    /// Which ability to activate is the player's choice (CR 605.3a), and the
    /// engine makes no such choice for a player. Boards where it matters:
    /// - Cavern of Souls: choose between `{T}: add {C}` and `{T}: add any color`
    /// - Multiple equivalent `{T}: add {B}` sources (artifact vs land matters
    ///   for other spells like improvise or landfall triggers)
    /// - Generic vs colored ordering with mixed mana producers
    ManaAbilityWindow { paying_for: ObjectId, mana_cost_beyond_pool: ManaCost },

    /// CR 601.2h / 701.21a — which permanents to sacrifice to pay a
    /// `Cost::Sacrifice`. Altar's Reap's "sacrifice a creature", Krark-Clan
    /// Ironworks' "Sacrifice an artifact".
    ///
    /// **Asked at payment, not at announcement.** CR 601.2b announces an
    /// *intention to pay* an additional cost and never which object pays it,
    /// which is the whole of CR 601.2h's own example: the total is locked at
    /// {B} before Thunderscape Familiar is picked as the thing sacrificed.
    ///
    /// The options are permanents the payer controls that match the cost's
    /// filter, in id order, and the permanent whose ability is paid for is
    /// among them when it matches — Ironworks sacrificing itself is the
    /// filter matching normally, not a special case. `paying_for` is what is
    /// being paid for, as in [`Self::ChooseManaTypesToPayGeneric`], and `how_many`
    /// is how many permanents the cost sacrifices.
    ///
    /// Asked only when there are more candidates than the cost needs. With
    /// exactly as many as it needs the payment has one legal answer and nothing is
    /// asked, as with [`Self::ChoosePlayerAsObjectEnters`].
    ChooseSacrificeForCost { paying_for: ObjectId, how_many: u32 },

    // --- Replacement effects (CR 616.1) ---
    /// Two or more replacement or prevention effects want the same event and
    /// the affected object's controller (or the affected player) must choose
    /// one to apply.
    ///
    /// **Only asked with two or more candidates** (CR 616.1): there is no
    /// choice with one.
    ///
    /// `affected_object` is `None` when the event is about the choosing player
    /// rather than about an object.
    ChooseReplacementEffectToApply { affected_object: Option<ObjectId> },

    // --- Triggered abilities (CR 603.3b) ---
    /// The order the asked player puts their simultaneously triggered abilities of
    /// one tier onto the stack. CR 603.3b's first tier is the abilities whose
    /// trigger condition is not another ability triggering, and the second
    /// tier is the rest. A player with abilities of both tiers is asked once
    /// for each, the first tier's first, and every player's first-tier
    /// abilities are on the stack before anyone's second tier is ordered. The
    /// options are the entries' sources in
    /// trigger order, and the answer is a permutation; the first goes on
    /// lowest. **Asked only with two or more**, and not even then when no
    /// order can change the game, an elision whose conditions are in
    /// `engine::triggers::placement`.
    OrderTriggers,

    /// A "you **may** ... instead" replacement effect is offering itself
    /// (CR 614.1a). Declining is CR 614.5's one opportunity taken.
    /// `replacement_effect_source` is the object whose effect it is, and
    /// `affected_object` the object the event it replaces is about, `None`
    /// when that event is about the choosing player.
    ApplyOptionalReplacement { affected_object: Option<ObjectId>, replacement_effect_source: ObjectId },

    /// A resolving spell or ability's "[chooser] **may** [effect]" (CR 608.2d):
    /// yes or no, as a `pick_n` of the one option or none. A triggered ability
    /// went on the stack regardless (CR 603.5); the choice is made now.
    /// `source` is the resolving spell's or ability's object on the stack,
    /// or, inside the rest of a replacement or prevention effect (CR 615.5),
    /// the object that effect belongs to.
    ApplyOptionalEffect { source: ObjectId },

    /// CR 118.12 — a cost paid as an effect resolves: "you may pay {1}",
    /// "unless its controller pays {3}" (118.12a), ward's (702.21a). Pay or
    /// don't, asked of the payer as [`Self::ApplyOptionalEffect`] is, and only
    /// of one who can pay (CR 118.3). `source` is what it is there: the
    /// resolving spell's or ability's object on the stack, or the object a
    /// replacement or prevention effect belongs to, with nothing on the stack
    /// for it. `costs` is what they would pay, its
    /// mana first and the rest in the order written, so a client can tell a
    /// payment from a gift without the card. An {X} in the mana, or a
    /// `Cost::AnyAmountOfMana` (Leyline Tyrant's "any amount of {R}"), is an
    /// amount [`Self::ChooseAmountOfManaToPay`] asks for next.
    PayCostsAsEffectResolves { source: ObjectId, costs: Vec<Cost> },

    /// CR 107.3f — how much is paid as an effect of `source`'s resolves, which
    /// is the resolution's X: the X in a payment's cost, or how many of an "any
    /// amount" (`amount_kind` says which). A `pick_number` over
    /// `payable_amounts`, the amounts the payer can pay, as
    /// [`Self::ChooseXValue`] asks; one amount is answered unasked.
    ChooseAmountOfManaToPay { source: ObjectId, amount_kind: AmountOf, payable_amounts: Box<crate::oracle::x_values::OfferedNumbers> },

    /// CR 615.7 — a "prevent the next N damage" effect applies to damage from
    /// two or more sources at once, and the affected player (or the affected
    /// permanent's controller) chooses which damage it prevents.
    ///
    /// The buckets are the **damage sources**, in batch order — combat's walk
    /// of the battlefield, so the order is process-independent — each
    /// capped at the damage that source would deal; the total is the smaller
    /// of the count left and the damage on offer, so an allocation always
    /// prevents as much as the effect can. Asked once per instance per batch,
    /// the first time the instance is chosen, over every member it applies to
    /// — for Mending Hands the one target's sources, for a "you and/or
    /// permanents you control" effect the sources hitting each of them.
    ///
    /// **Never asked with one source.** 615.7's choice exists only among "two
    /// or more"; with one, every point is prevented unasked.
    ///
    /// `prevention_effect_source` is the object whose effect is allocating,
    /// not any of the bucket sources; `prevention_amount_left` is how much
    /// damage that effect can still prevent before this allocation, in
    /// points of damage and not in shields.
    AllocatePreventionAmountAmongIncomingDamageSources { prevention_effect_source: ObjectId, prevention_amount_left: u64 },

    /// CR 609.7a — a resolving spell or ability creates a prevention or
    /// replacement effect that names "a source of your choice", and the
    /// choice is made now: "the source is chosen when the effect is created".
    ///
    /// The options are permanents in battlefield order followed by spells on
    /// the stack (`SelectionFilter::DamageSource`), and **no property is
    /// filtered out** — Circle of Protection: Red's "a *red* source of your
    /// choice" offers every source and its row simply never applies to a
    /// source that is not red when the damage comes, which is CR 609.7b's
    /// recheck rather than an enumeration rule.
    ///
    /// Asked only with two or more candidates; with one the choice has one legal answer
    /// and nothing is asked, as with
    /// [`Self::ChooseObjectToCopy`].
    ///
    /// `source` is the resolving spell's or ability's object on the stack,
    /// never a source of damage: "why am I being asked this" is answered by
    /// it and by nothing else on the prompt.
    ChooseDamageSourceToPreventOrReplace { source: ObjectId },

    /// CR 603.7b — a delayed triggered ability with no stated duration whose
    /// event happened more than once at the same time: its controller
    /// chooses which event causes it. The options are the events, each by
    /// its object, or by its record's number where objects do not tell them
    /// apart. Asked only between two or more events that give different
    /// games. `ability_source` is the delayed triggered ability's source
    /// (CR 603.7d–g).
    ChooseWhichSimultaneousEventTriggersDelayedAbility { ability_source: ObjectId },

    /// CR 608.2d — a player `metadata.source` names without targeting, chosen as its
    /// instruction applies: "choose a player", "choose an opponent", the "an
    /// opponent" an instruction names (Akroan Horse's ruling: "in a
    /// multiplayer game, you choose the opponent as the ability resolves"),
    /// and CR 700.2e's opponent who chooses a mode. The options are the
    /// players the choice admits, still in the game; with one, nothing is
    /// asked.
    ChoosePlayer { metadata: ChoiceMetadata },

    /// CR 608.2d, 105.4 — a color chosen as an instruction of
    /// `metadata.source` applies. The options are the five colors, less any
    /// the step excludes as previously chosen ("another").
    ChooseColor { metadata: ChoiceMetadata },

    /// CR 608.2d, 205.3m — a creature type chosen as an instruction of
    /// `metadata.source` applies. The options are the rule's list, less any
    /// the step excludes as previously chosen ("another").
    ChooseCreatureType { metadata: ChoiceMetadata },

    /// CR 608.2d, 205.2a — a card type chosen as an instruction of
    /// `metadata.source` applies. The options are the rule's list, or the
    /// few the card prints ("artifact or enchantment"), less any the step
    /// excludes as previously chosen ("another").
    ChooseCardType { metadata: ChoiceMetadata },

    /// CR 608.2d — a number chosen as an instruction of `metadata.source`
    /// applies ("choose a number between 0 and 10"), among `offered_numbers`. A
    /// `pick_number`, as [`Self::ChooseXValue`] asks; one value is answered
    /// unasked.
    ChooseNumber { metadata: ChoiceMetadata, offered_numbers: Box<crate::oracle::x_values::OfferedNumbers> },

    /// CR 608.2d — one of the words with no rules meaning that
    /// `metadata.source`'s card prints ("silence or snitch", "friend or
    /// foe"), chosen as its instruction applies. The options are those
    /// words, each a `DecisionOption::Word`, less any the step excludes as
    /// previously chosen ("another").
    ChooseWord { metadata: ChoiceMetadata },

    /// CR 701.38 — a vote an instruction of `metadata.source` asks for,
    /// whatever is voted for: one of the words its card prints, each a
    /// `DecisionOption::Word`, or one of the objects it describes, each a
    /// `DecisionOption::Object`. `how_many_votes` is how many votes the voter
    /// casts in this one question, all at the time they would otherwise
    /// have voted (701.38d): one, and the pick one option, until an effect
    /// gives a player more. With one option, nothing is asked.
    Vote { metadata: ChoiceMetadata, how_many_votes: u32 },

    /// CR 700.3 — the objects for one pile of `how_many_piles_to_make`, as
    /// an instruction of `metadata.source` separates them: any number of the
    /// options, each an object not yet in a pile, a pile possibly empty
    /// (700.3d). Asked for each pile but the last, which holds the rest
    /// (700.3a), so two piles are one question. `piles_already_made` is
    /// each pile made so far by its objects, in the order made. Not asked
    /// with fewer than two objects left, since piles are told apart by their
    /// objects alone and those make one separation.
    SeparateIntoPiles { metadata: ChoiceMetadata, how_many_piles_to_make: u32, piles_already_made: Vec<Vec<ObjectId>> },

    /// CR 700.3 — one of the piles a separation made, as an instruction of
    /// `metadata.source` applies: each option a `DecisionOption::Pile`, by
    /// its objects and never by its place, two empty piles offered once.
    /// Asked once for each of `how_many_piles_to_choose`, among the piles
    /// not yet chosen; `piles_already_chosen` is each pile chosen so far by
    /// its objects, in the order chosen.
    ChoosePile { metadata: ChoiceMetadata, how_many_piles_to_choose: u32, piles_already_chosen: Vec<Vec<ObjectId>> },

    /// CR 614.12a — an entry replacement asks for a player as `entering_object`
    /// enters, before it does, and `chosen_player_role` says what the player will be: the
    /// opponent it enters under the control of (Xantcha, CR 616.1b), or the
    /// opponent who may put its counters on (tribute, CR 702.104a). The
    /// options are the opponents still in the game; with one, nothing is
    /// asked. `replacement_effect_source` is the object whose effect asks,
    /// the entering one for its own ability.
    ChoosePlayerAsObjectEnters { entering_object: ObjectId, replacement_effect_source: ObjectId, chosen_player_role: ChosenPlayerWill },

    /// CR 508.4 — `entering_object` is put onto the battlefield attacking, and its
    /// controller chooses what it attacks as it enters, among two or more of
    /// what can be attacked. The options are players; the planeswalkers and
    /// battles CR 508.4 also allows are not offered yet. With one candidate
    /// nothing is asked.
    ChooseWhatEnteringCreatureAttacks { entering_object: ObjectId },

    /// CR 614.12a — an entry replacement offers the asked player something
    /// they may do as `entering_object` enters, yes or no. `offer` says what: a
    /// shockland's "you may pay 2 life", offered only when the payment is
    /// payable beside every cost the event's entries chose already (CR
    /// 614.12b). `replacement_effect_source` is the object whose effect
    /// offers it, the entering one for its own ability.
    AcceptOfferAsObjectEnters { entering_object: ObjectId, replacement_effect_source: ObjectId, offer: EntryOffer },

    /// Choosing the objects that also change zones while an entry replacement
    /// applies (CR 614.13a), which this codebase calls auxiliary moves:
    /// devour's "you may sacrifice any number of creatures", Sutured
    /// Ghoul's "exile any number of creature cards from your graveyard". The
    /// options are the objects that may be chosen, already filtered by
    /// CR 614.13a/b and by CR 101.2.
    ///
    /// **The minimum is zero and that is the card's text, not a courtesy.**
    /// "Any number" includes none, so declining is a count rather than a
    /// separate optional-replacement prompt — which is why devour is not a
    /// `ReplacementDef::optional` and why a decline here does not spend
    /// CR 614.5's opportunity.
    ///
    /// `entering_object` is the permanent whose entry is being modified — it can never
    /// itself be an option (CR 614.13a), and it is not yet on the battlefield,
    /// so a UI reads it out of the object store rather than off the board.
    ///
    /// **`replacement_effect_source` is not always `entering_object`, and a
    /// UI that assumed so would mislabel half the population.** Devour is
    /// the entering creature's own ability, so the two coincide; an effect
    /// that modifies *someone else's* entry — the plane in CR 614.13b's
    /// example, granting devour 5 — is a different object, and "why am I
    /// being asked this" is answered by the source and by nothing else on
    /// this prompt. It is the same field [`Self::ApplyOptionalReplacement`]
    /// carries, for the same reason.
    ///
    /// `to_zone` is where the chosen objects go, which is what separates "sacrifice
    /// these" from "exile these" without the UI having to know the card.
    ChooseOtherObjectsToMoveAsObjectEnters {
        entering_object: ObjectId,
        replacement_effect_source: ObjectId,
        to_zone: Zone,
    },

    // --- Copy effects (CR 707) ---
    /// A copy effect **chooses** the permanent whose copiable values (CR 707.2)
    /// it captures: Cytoshape's "Choose a nonlegendary creature on the
    /// battlefield" as it resolves (CR 608.2d), or Clone's "any creature on the
    /// battlefield" as it enters (CR 614.12a). The options are permanents.
    ///
    /// **Not `ChooseTargets` or `ChooseWithoutTargeting`.** There the chosen
    /// object is what the effect acts on; here it is the exact opposite — the
    /// donor is the one permanent a copy effect does not change — so a
    /// heuristic keyed on either would read the donor as the victim.
    ///
    /// `copy_effect_source` is the object whose copy effect is choosing: as
    /// an effect resolves, what `source` is on every question asked then; as
    /// a permanent enters, the object whose replacement effect it is, which
    /// is the entering permanent for its own ability (Clone).
    /// A "you may" is asked here, as a pick of none; otherwise the choice is
    /// asked only with two or more candidates, since one is the only legal answer.
    ChooseObjectToCopy { copy_effect_source: ObjectId },

    // --- Commander (CR 903) ---
    /// CR 704.6d / 903.9a — `commander`, a commander, is in a graveyard or in
    /// exile, and its owner **may** put it into the command zone. A state-based action with a
    /// choice, not a replacement effect.
    PutCommanderInCommandZone { commander: ObjectId },

    // --- CR 701 keyword actions ---
    /// CR 701.9b — which card or cards the affected player discards.
    ///
    /// **One kind for both producers.** CR 514.1's cleanup discard and a
    /// resolving effect's "discards two cards" are the same keyword action
    /// asked of the same player, and a UI that had to know which was which
    /// would be reading the engine's call sites rather than the rules.
    /// `source` is the difference and is the only one: `None` is the
    /// turn-based action, `Some` the object whose effect caused it, which
    /// is the "why am I being asked this" field
    /// [`Self::ChooseOtherObjectsToMoveAsObjectEnters`] and
    /// [`Self::ApplyOptionalReplacement`] already carry.
    ///
    /// Not asked at all for CR 701.9b's "at random" shape, which chooses from
    /// `GameState::rng`, nor when the count is the whole hand, which is
    /// answered unasked.
    Discard { source: Option<ObjectId> },

    /// CR 701.22a — which of the cards looked at go on the **bottom** of the
    /// library. The options are those cards, top-most first; "any number of
    /// them" is the bounds, `(0, k)`.
    ///
    /// `how_many` is the instruction's number and `k` the cards actually there, and
    /// they differ when the library is short — CR 701.22d's "even if some or
    /// all of those actions were impossible". A UI wants the instruction's
    /// number on the prompt and the options are the truth. `source` is `None`
    /// only where a test asks with no spell or ability behind the scry.
    Scry { source: Option<ObjectId>, how_many: u64 },

    /// The order cards go into a library "in any order". CR 701.22a's scry
    /// is its one asker today. Asked once per group that has two or
    /// more cards in it — with one there is no order to choose, which is
    /// every Scry 1 and so every prompt Opt makes.
    ///
    /// `to_bottom` says which group: the cards going to the bottom when it is
    /// true, the ones staying on top when it is false. Two prompts and not two kinds, because it is one
    /// question about two piles and a UI renders it once. `source` is `None`
    /// only where a test asks with no spell or ability behind it; the rules
    /// have orders no object is behind (CR 103.5's mulligan, 712.21a,
    /// 729.3a), none asked yet.
    OrderLibraryCards { source: Option<ObjectId>, to_bottom: bool },

    // --- State-Based & Cleanup ---
    /// CR 704.5j — which of two or more legendary permanents named
    /// `legend_name` under one controller stays; the rest go to their owners'
    /// graveyards. The options are those permanents, in battlefield order,
    /// **and the question is about all of them**: the rule singles out none of them,
    /// so [`Self::referenced_object`] is `None` rather than one member the rule does not
    /// name. The name is the group's key, which is why it is here.
    ChooseLegendToKeep { legend_name: String },
}

/// What a question asked as an effect applies (CR 608.2d) says about itself
/// beside its options: which spell or ability asks, whether the answer is
/// secret, and which player the answer is for.
///
/// A secret answer is kept from the other players until a step of the same
/// resolution reveals it ("each player secretly chooses a number. Then those
/// numbers are revealed"). A seat's view reads
/// `is_secret` to withhold the answer; no seat has a view of its own yet, so
/// every answer is shown. A step's own words are not on it: they have
/// no shape that writes a card's text once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChoiceMetadata {
    /// The object whose instruction asks, as `source` is on every
    /// [`Question`] that has one.
    pub source: ObjectId,
    pub is_secret: bool,
    /// The player the answer is for, whom a later step reads it as: the
    /// player asked, except where one player answers for each ("for each
    /// player, choose friend or foe", asked of you once for each player).
    /// "They" in what the question offers ("a creature they control") is
    /// this player.
    pub choosing_for: PlayerId,
}

impl ChoiceMetadata {
    /// A question whose answer every player sees as it is given: every one
    /// but a secret choose step's.
    pub const fn non_secret(source: ObjectId, choosing_for: PlayerId) -> ChoiceMetadata {
        ChoiceMetadata { source, is_secret: false, choosing_for }
    }
}

/// What [`Question::AcceptOfferAsObjectEnters`] offers, so a client can tell a cost
/// from a gift without reading the card.
#[derive(Debug, Clone, PartialEq)]
pub enum EntryOffer {
    /// "As this enters, you may pay [cost]" (CR 614.1c, 614.12).
    PayCost(Cost),
    /// "That player may put N counters on it as it enters", the putter's own
    /// choice (tribute, CR 702.104a): `how_many` counters of the kind
    /// `counter`.
    PutCounters { counter: CounterType, how_many: u32 },
}

/// What a [`Question::ChooseAmountOfManaToPay`] counts.
#[derive(Debug, Clone, PartialEq)]
pub enum AmountOf {
    /// The X in this cost, as written: "you may pay {X}{U}" (CR 107.3f).
    XInCost(crate::types::mana::ManaCost),
    /// As many of this mana symbol as the payer chooses: "you may pay any
    /// amount of {R}".
    AnyAmountOf(crate::types::mana::ManaSymbol),
}

/// What the player [`Question::ChoosePlayerAsObjectEnters`] asks for will be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChosenPlayerWill {
    /// The opponent the permanent enters under the control of (CR 616.1b).
    ControlIt,
    /// The opponent who may put its counters on (CR 702.104a, 122.6a).
    PutCountersOnIt,
}

impl Question {
    /// The object this question is about — the spell or ability asking, or
    /// the permanent it concerns — when there is exactly one.
    ///
    /// **This method is the contract, not a field name.** The variants carry
    /// it as `source`, `for_stack_object`, `metadata.source`, `paying_for`,
    /// `ability_source`, `entering_object`, `commander`, `attacker_id` or
    /// `affected_object`, and a client that
    /// looked for one of those names would miss the rest.
    ///
    /// `None` is a decision, never a default, and each says why:
    /// - `ChoosePriorityAction`, `DeclareAttackers`, `DeclareBlockers` — the turn
    ///   asks (CR 117.1, 508.1a, 509.1a); no object does.
    /// - `ChooseLegendToKeep` — CR 704.5j names no member of the group; the options
    ///   are what the question is about.
    /// - `Discard { source: None }` — CR 514.1's turn-based discard; one a
    ///   spell or ability causes carries it.
    /// - `ChooseReplacementEffectToApply { affected_object: None }` — the event is
    ///   about the choosing player, not an object.
    /// - `Scry`/`OrderLibraryCards { source: None }` — only a test builds one; every
    ///   scry a game asks comes from a resolving spell or ability.
    ///
    /// Where a prompt carries both an effect's source and the object it
    /// affects, the source is the referenced object: "why am I being asked" is answered
    /// by the effect offering itself (`ApplyOptionalReplacement`,
    /// `ChooseOtherObjectsToMoveAsObjectEnters`).
    pub fn referenced_object(&self) -> Option<ObjectId> {
        match self {
            Question::ChoosePriorityAction => None,
            Question::DeclareAttackers => None,
            Question::DeclareBlockers => None,
            Question::AssignCombatDamage { attacker_id } => Some(*attacker_id),
            Question::AssignTrampleDamage { attacker_id, .. } => Some(*attacker_id),
            Question::ChooseModes { source, .. } => Some(*source),
            Question::ChooseXValue { source, .. } => Some(*source),
            Question::ChooseAlternativeCost { for_stack_object } => Some(*for_stack_object),
            Question::ChooseAdditionalCosts { source } => Some(*source),
            Question::ChooseTargets { for_stack_object } => Some(*for_stack_object),
            Question::ChooseWithoutTargeting { source } => Some(*source),
            Question::ChooseObjectsWithATotal { metadata, .. } => Some(metadata.source),
            Question::DivideAmongRecipients { source } => Some(*source),
            Question::ChooseManaTypesToPayGeneric { paying_for, .. } => Some(*paying_for),
            Question::OrderCostReductions { paying_for } => Some(*paying_for),
            Question::OrderCostPayments { paying_for } => Some(*paying_for),
            // Several objects at once, like `DeclareAttackers`: no one referenced object.
            Question::OrderSimultaneousTimestamps => None,
            Question::ManaAbilityWindow { paying_for, .. } => Some(*paying_for),
            Question::ChooseSacrificeForCost { paying_for, .. } => Some(*paying_for),
            Question::ChooseReplacementEffectToApply { affected_object } => *affected_object,
            Question::ApplyOptionalReplacement { replacement_effect_source, .. } => Some(*replacement_effect_source),
            Question::ApplyOptionalEffect { source } => Some(*source),
            Question::PayCostsAsEffectResolves { source, .. } => Some(*source),
            Question::ChooseAmountOfManaToPay { source, .. } => Some(*source),
            Question::AllocatePreventionAmountAmongIncomingDamageSources { prevention_effect_source, .. } => Some(*prevention_effect_source),
            Question::ChooseDamageSourceToPreventOrReplace { source } => Some(*source),
            Question::ChooseWhichSimultaneousEventTriggersDelayedAbility { ability_source } => Some(*ability_source),
            Question::ChoosePlayer { metadata }
            | Question::ChooseColor { metadata }
            | Question::ChooseCreatureType { metadata }
            | Question::ChooseCardType { metadata }
            | Question::ChooseNumber { metadata, .. }
            | Question::ChooseWord { metadata }
            | Question::Vote { metadata, .. }
            | Question::SeparateIntoPiles { metadata, .. }
            | Question::ChoosePile { metadata, .. } => Some(metadata.source),
            Question::ChoosePlayerAsObjectEnters { replacement_effect_source, .. } => Some(*replacement_effect_source),
            Question::ChooseWhatEnteringCreatureAttacks { entering_object } => Some(*entering_object),
            Question::AcceptOfferAsObjectEnters { replacement_effect_source, .. } => Some(*replacement_effect_source),
            Question::ChooseOtherObjectsToMoveAsObjectEnters { replacement_effect_source, .. } => Some(*replacement_effect_source),
            Question::ChooseObjectToCopy { copy_effect_source } => Some(*copy_effect_source),
            Question::PutCommanderInCommandZone { commander } => Some(*commander),
            Question::Discard { source } => *source,
            Question::Scry { source, .. } => *source,
            Question::OrderLibraryCards { source, .. } => *source,
            Question::ChooseLegendToKeep { .. } => None,
            // Several objects at once, like `DeclareAttackers`: no one referenced object.
            Question::OrderTriggers => None,
        }
    }

    /// The variant's name alone, `ChooseTargets` and not its fields: how
    /// the decision log, the trace, the event log's `NotAsked` lines and a
    /// setup refusal spell a kind, and what a replay compares. Not
    /// `name`, which is a card's (CR 201).
    pub fn as_str(&self) -> &'static str {
        match self {
            Question::ChoosePriorityAction => "ChoosePriorityAction",
            Question::DeclareAttackers => "DeclareAttackers",
            Question::DeclareBlockers => "DeclareBlockers",
            Question::AssignCombatDamage { .. } => "AssignCombatDamage",
            Question::AssignTrampleDamage { .. } => "AssignTrampleDamage",
            Question::ChooseModes { .. } => "ChooseModes",
            Question::ChooseXValue { .. } => "ChooseXValue",
            Question::ChooseAlternativeCost { .. } => "ChooseAlternativeCost",
            Question::ChooseAdditionalCosts { .. } => "ChooseAdditionalCosts",
            Question::ChooseTargets { .. } => "ChooseTargets",
            Question::ChooseWithoutTargeting { .. } => "ChooseWithoutTargeting",
            Question::ChooseObjectsWithATotal { .. } => "ChooseObjectsWithATotal",
            Question::DivideAmongRecipients { .. } => "DivideAmongRecipients",
            Question::ChooseManaTypesToPayGeneric { .. } => "ChooseManaTypesToPayGeneric",
            Question::OrderCostReductions { .. } => "OrderCostReductions",
            Question::OrderCostPayments { .. } => "OrderCostPayments",
            Question::OrderSimultaneousTimestamps => "OrderSimultaneousTimestamps",
            Question::ManaAbilityWindow { .. } => "ManaAbilityWindow",
            Question::ChooseSacrificeForCost { .. } => "ChooseSacrificeForCost",
            Question::ChooseReplacementEffectToApply { .. } => "ChooseReplacementEffectToApply",
            Question::ApplyOptionalReplacement { .. } => "ApplyOptionalReplacement",
            Question::ApplyOptionalEffect { .. } => "ApplyOptionalEffect",
            Question::PayCostsAsEffectResolves { .. } => "PayCostsAsEffectResolves",
            Question::ChooseAmountOfManaToPay { .. } => "ChooseAmountOfManaToPay",
            Question::AllocatePreventionAmountAmongIncomingDamageSources { .. } => "AllocatePreventionAmountAmongIncomingDamageSources",
            Question::ChooseDamageSourceToPreventOrReplace { .. } => "ChooseDamageSourceToPreventOrReplace",
            Question::ChooseWhichSimultaneousEventTriggersDelayedAbility { .. } => "ChooseWhichSimultaneousEventTriggersDelayedAbility",
            Question::ChoosePlayer { .. } => "ChoosePlayer",
            Question::ChooseColor { .. } => "ChooseColor",
            Question::ChooseCreatureType { .. } => "ChooseCreatureType",
            Question::ChooseCardType { .. } => "ChooseCardType",
            Question::ChooseNumber { .. } => "ChooseNumber",
            Question::ChooseWord { .. } => "ChooseWord",
            Question::Vote { .. } => "Vote",
            Question::SeparateIntoPiles { .. } => "SeparateIntoPiles",
            Question::ChoosePile { .. } => "ChoosePile",
            Question::ChoosePlayerAsObjectEnters { .. } => "ChoosePlayerAsObjectEnters",
            Question::ChooseWhatEnteringCreatureAttacks { .. } => "ChooseWhatEnteringCreatureAttacks",
            Question::AcceptOfferAsObjectEnters { .. } => "AcceptOfferAsObjectEnters",
            Question::ChooseOtherObjectsToMoveAsObjectEnters { .. } => "ChooseOtherObjectsToMoveAsObjectEnters",
            Question::ChooseObjectToCopy { .. } => "ChooseObjectToCopy",
            Question::PutCommanderInCommandZone { .. } => "PutCommanderInCommandZone",
            Question::Discard { .. } => "Discard",
            Question::Scry { .. } => "Scry",
            Question::OrderLibraryCards { .. } => "OrderLibraryCards",
            Question::ChooseLegendToKeep { .. } => "ChooseLegendToKeep",
            Question::OrderTriggers => "OrderTriggers",
        }
    }
}

/// A question as the engine asks it, which is one of two cases: asked for
/// the first time, or asked again after the engine refused the seat's last
/// answer to it.
///
/// No display text: a client words the question with
/// `words::display::question`, each option with `words::display::option_label`
/// and a rejection with `words::display::rejection`, which keeps presentation
/// off the boundary.
#[derive(Debug, Clone)]
pub enum DecisionContext {
    /// The question, asked for the first time.
    FirstAsk(Question),
    /// The question asked again, with why the engine refused the seat's last
    /// answer to it. Only the last: a seat that wants every refusal in a
    /// priority window keeps them itself, as the random agent does.
    AskedAgain { question: Question, rejection_reason: RejectionReason },
}

impl DecisionContext {
    /// `question` as a loop that can ask again asks it: a first ask while
    /// `rejection_reason` is `None`, and an ask again once it holds one.
    pub fn asked(question: Question, rejection_reason: Option<RejectionReason>) -> DecisionContext {
        match rejection_reason {
            Some(rejection_reason) => DecisionContext::AskedAgain { question, rejection_reason },
            None => DecisionContext::FirstAsk(question),
        }
    }

    /// The question asked, with everything it carries.
    pub const fn question(&self) -> &Question {
        match self {
            DecisionContext::FirstAsk(question) | DecisionContext::AskedAgain { question, .. } => question,
        }
    }

    /// The question, taken out of the context that asked it.
    pub fn into_question(self) -> Question {
        match self {
            DecisionContext::FirstAsk(question) | DecisionContext::AskedAgain { question, .. } => question,
        }
    }

    /// Why the engine refused the seat's last answer to this question, when
    /// this is an ask again.
    pub const fn rejection_reason(&self) -> Option<&RejectionReason> {
        match self {
            DecisionContext::FirstAsk(_) => None,
            DecisionContext::AskedAgain { rejection_reason, .. } => Some(rejection_reason),
        }
    }
}

/// Why the engine refused a seat's answer and asks again: the rule, and the parts of the
/// answer that broke it, never the engine's error text, which stays in the
/// trace's `priority_rejected` record.
#[derive(Debug, Clone, PartialEq)]
pub enum RejectionReason {
    /// CR 732.1: the action could not be completed, so it was reversed and its
    /// payments canceled. The player keeps priority and may take it again or
    /// another action (CR 732.2). Most often a cost the player stopped paying,
    /// or could not pay, in CR 601.2g's window.
    CouldNotComplete(PriorityAction),
    /// The blocks declared were illegal, so the defending player declares
    /// again; `blocks` is what was declared, each a blocker with the attacker
    /// it blocked, and `why` names the creatures and the rule (CR 509.1a–c).
    IllegalBlocks { blocks: Vec<(ObjectId, ObjectId)>, why: CombatError },
    /// The order of a payment's parts would have left this one unpayable, so
    /// the player orders them again (CR 601.2h).
    OrderLeavesACostUnpaid(Cost),
    /// The objects chosen add up to `total`, which is outside the bound the
    /// question gave, so the player chooses again (CR 608.2d: no illegal
    /// option may be chosen). `total_kind` is what was added up and `total_bound`
    /// that bound, both as [`Question::ChooseObjectsWithATotal`] gave
    /// them.
    TotalOutsideTheBound { total_kind: ObjectValue, total: i64, total_bound: TotalBound },
}

/// What the numbers of a pick must add up to
/// ([`Question::ChooseObjectsWithATotal`]), with its amount read: a card's
/// "or less" and "less than" are `AtMost`, since a total is a whole number.
///
/// Signed, as each object's number is: a creature's power can be below zero
/// and is added as it is (CR 107.1b), so a total and its bound can be too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TotalBound {
    /// "With total power 4 or less".
    AtMost(i64),
    /// "With total power 10 or greater".
    AtLeast(i64),
}

impl TotalBound {
    /// Whether a pick whose numbers add up to `total` is allowed: "4 or
    /// less" allows 4 and not 5.
    pub fn allows_total(self, total: i64) -> bool {
        match self {
            TotalBound::AtMost(most) => total <= most,
            TotalBound::AtLeast(least) => total >= least,
        }
    }

    /// Whether the pick `picked` is allowed, each a place in `contribution_of_each_option`: its
    /// numbers added up, then [`Self::allows_total`].
    pub fn allows_pick(self, contribution_of_each_option: &[i64], picked: &[usize]) -> bool {
        self.allows_total(picked.iter().map(|&option_index| contribution_of_each_option[option_index]).fold(0, i64::saturating_add))
    }

    /// A pick of `fewest` through `most` of `contribution_of_each_option` that the bound allows,
    /// as places in `contribution_of_each_option`, or `None` when it allows no pick of that many.
    ///
    /// One pick settles it: the one with the lowest total there is under "or
    /// less", the highest under "or greater". If that one is not allowed, no
    /// pick is. It holds every number that helps, up to `most` of them (a
    /// negative number under "or less": CR 107.1b adds it as it is), and of
    /// the rest only as many as `fewest` forces, the ones that cost least.
    pub fn find_an_allowed_pick_if_any(self, contribution_of_each_option: &[i64], (fewest, most): (usize, usize)) -> Option<Vec<usize>> {
        // What picking the number at a place costs the pick: the number
        // itself under "or less", its opposite under "or greater". Below
        // zero, it helps.
        let cost = |option_index: usize| match self {
            TotalBound::AtMost(_) => contribution_of_each_option[option_index],
            TotalBound::AtLeast(_) => contribution_of_each_option[option_index].saturating_neg(),
        };
        let mut picked: Vec<usize> = (0..contribution_of_each_option.len()).collect();
        picked.sort_by_key(|&option_index| cost(option_index));
        let helping = picked.iter().take(most).take_while(|&&option_index| cost(option_index) < 0).count();
        picked.truncate(helping.max(fewest.min(most)));
        picked.sort_unstable();
        self.allows_pick(contribution_of_each_option, &picked).then_some(picked)
    }
}

/// Each option's number, in `options`' order.
///
/// A question under a total ([`Question::ChooseObjectsWithATotal`]) gives
/// each object's number by the object's id, and an answer names its options by
/// their place, so whoever adds an answer up reads the numbers through this. An
/// option that is none of the question's objects counts 0.
pub fn contributions_in_option_order(object_contributions_to_total: &[(ObjectId, i64)], options: &[DecisionOption]) -> Vec<i64> {
    let number_of = |option: &DecisionOption| match option {
        DecisionOption::Object(id) => object_contributions_to_total.iter().find(|(object, _)| object == id).map(|(_, number)| *number),
        _ => None,
    };
    options.iter().map(|option| number_of(option).unwrap_or(0)).collect()
}

/// One option a seat may choose in answer to a question.
#[derive(Debug, Clone, PartialEq)]
pub enum DecisionOption {
    /// A game object (creature, card in hand, permanent, etc.)
    Object(ObjectId),
    /// An object by its last known information: the existence that left a
    /// zone (CR 400.7, 608.2h), which `Object`'s id would name the new
    /// object for. CR 609.7a's source of damage "no longer in the zone it
    /// used to be in".
    LastKnown(ObjectRef),
    /// A player, wherever one is what is chosen: a target, the player an
    /// instruction has a player choose ([`Question::ChoosePlayer`]), the
    /// player a trampling attacker's remaining damage is assigned to.
    Player(PlayerId),
    /// One thing a player with priority may do (CR 117.1): pass, cast a
    /// spell, activate an ability or play a land.
    /// [`Question::ChoosePriorityAction`]'s options.
    Action(PriorityAction),
    /// One creature attacking one thing it can attack (CR 508.1), which
    /// [`Question::DeclareAttackers`] offers once for each such pairing; an
    /// answer takes at most one of a creature's options.
    Attack {
        /// The creature that would attack.
        attacker: ObjectId,
        /// The player, planeswalker or battle it would attack.
        target: AttackTarget,
    },
    /// One creature blocking one attacker it can block (CR 509.1), which
    /// [`Question::DeclareBlockers`] offers once for each such pairing.
    Block {
        /// The creature that would block.
        blocker: ObjectId,
        /// The attacking creature it would block.
        attacker: ObjectId,
    },
    /// The spell's own mana cost, which [`Question::ChooseAlternativeCost`]
    /// offers beside each [`Self::AlternativeCost`].
    NormalCost,
    /// One cost the spell may be cast for in place of its mana cost (CR
    /// 118.9), which [`Question::ChooseAlternativeCost`] offers beside
    /// `NormalCost`.
    AlternativeCost(AlternativeCost),
    /// One optional cost the player may pay on top of the others (CR 118.8),
    /// kicker for one; [`Question::ChooseAdditionalCosts`] offers them
    /// and takes any number.
    AdditionalCost(AdditionalCost),
    /// One part of a total cost (CR 601.2h), for the order they are paid in.
    CostPart(CostPart),
    /// One number of a list of legal numbers, which a question that asks for
    /// a number offers where a rule cuts a gap in its range; a whole range
    /// is asked by `pick_number` and offers no options.
    Number(u64),
    /// One whole choice of a modal ability's modes (CR 700.2), each by its
    /// printed place, in printed order; empty for a choice of none, where the
    /// count allows it. A script names one as `DecisionOption::modes(&[1, 3])`.
    Modes(Vec<ModeIndex>),
    /// One of the five colors (CR 105.1), as [`Question::ChooseColor`]
    /// offers them.
    Color(Color),
    /// A creature type (CR 205.3m).
    CreatureType(crate::types::card_types::CreatureType),
    /// A card type (CR 205.2a).
    CardType(crate::types::card_types::CardType),
    /// A word with no rules meaning that a card prints ("silence", "foe").
    Word(&'static str),
    /// A pile a separation made (CR 700.3), by its objects in id order; an
    /// empty one is empty. The pile is not an object (700.3b).
    Pile(Vec<ObjectId>),
    /// One kind of counter (CR 122.1), where a question has the player pick
    /// which kind among several.
    CounterType(CounterType),
    /// One type of mana (CR 106.1b) in the payer's pool, a bucket of
    /// [`Question::ChooseManaTypesToPayGeneric`]'s allocation: the answer gives
    /// how much mana of this type pays the generic part of the cost.
    ManaTypeToPayGeneric(ManaType),
    /// A triggered ability waiting to be put on the stack (CR 603.3b), named
    /// by its source, its ability and what triggered it, so two triggers of
    /// one card are two options a log and a client tell apart.
    TriggerToOrder(TriggerToOrder),
    /// A replacement or prevention effect CR 616.1 offers, named by where it
    /// comes from.
    Replacement(ReplacementEffectFrom),
}

/// One part of a total cost, named by what it costs and, where the payment
/// has chosen, by the objects that pay it.
///
/// A cost's words leave its filter out, so "sacrifice an artifact" and
/// "sacrifice a creature" read alike: what pays each tells them apart, and it
/// is what a player is deciding about.
#[derive(Debug, Clone, PartialEq)]
pub struct CostPart {
    /// What this part costs.
    pub cost: Cost,
    /// The objects the payment chose to pay it with, the permanents a
    /// sacrifice takes; empty for a part that chooses none.
    pub paid_with: Vec<ObjectId>,
}

/// One of the triggers CR 603.3b's question asks a player to order, named by
/// what it is in the game: its source, its ability and what triggered it.
///
/// Never by a number the engine keeps for itself, such as a registry id or a
/// place in a queue, so a replay on another build finds the same trigger.
#[derive(Debug, Clone, PartialEq)]
pub struct TriggerToOrder {
    /// Its source, and which existence of it (CR 400.7).
    pub source: ObjectRef,
    /// Which of the source's triggered abilities.
    pub ability: AbilityThatTriggered,
    /// The objects its triggering events are about (CR 603.2c), in event
    /// order. By id: a dies trigger's event is about the card's new object in
    /// the graveyard (CR 603.6c), which no script written before the event
    /// can name.
    pub triggered_by: Vec<ObjectId>,
}

/// Which triggered ability a trigger is.
#[derive(Debug, Clone, PartialEq)]
pub enum AbilityThatTriggered {
    /// An ability its source has: printed on it, or granted or copied onto it
    /// by an effect of `granted_by`'s. `ability` names it by its definition
    /// (`AbilityId::definition`, the same whichever grant made the instance),
    /// and `number_and_text` is how it reads to a player.
    PrintedOrGranted { ability: AbilityId, granted_by: Option<ObjectId>, number_and_text: AbilityNumberAndText },
    /// A delayed triggered ability (CR 603.7), which an effect created and
    /// which is no ability of its source, named by `objects_referred_to`, the objects
    /// it refers to (CR 603.7c): Flickerwisp's "return the exiled card".
    Delayed { objects_referred_to: Vec<ObjectId> },
}

/// What a UI draws for an ability, and the log writes: its number among its
/// object's abilities and its rules text.
///
/// Both are read on the board the engine checked the ability against. An
/// entering object has its abilities only on that board (CR 614.12), so the
/// option carries the label rather than either reader taking it off the live
/// one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AbilityNumberAndText {
    /// The ability is the object's `number`th, 1 for the first, as a
    /// scenario's `ability N` names it, and its rules text is `text`.
    ObjectHasAbility { number: usize, text: &'static str },
    /// The object no longer has the ability.
    ObjectNoLongerHasAbility,
}

impl AbilityNumberAndText {
    /// The ability's rules text, which a client draws.
    pub fn text(self) -> Option<&'static str> {
        match self {
            AbilityNumberAndText::ObjectHasAbility { text, .. } => Some(text),
            AbilityNumberAndText::ObjectNoLongerHasAbility => None,
        }
    }
}

/// The log's words for the ability.
impl fmt::Display for AbilityNumberAndText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AbilityNumberAndText::ObjectHasAbility { number, .. } => write!(f, "ability {number}"),
            AbilityNumberAndText::ObjectNoLongerHasAbility => f.write_str(ABILITY_IT_NO_LONGER_HAS),
        }
    }
}

/// One of the effects CR 616.1's question asks a player to choose among,
/// named by where it comes from in the game, never by a number the engine
/// keeps for itself.
///
/// A replacement or prevention effect comes from one of four places, one arm
/// each.
#[derive(Debug, Clone, PartialEq)]
pub enum ReplacementEffectFrom {
    /// One a resolving spell or ability created (CR 614.3, 615.7): Words of
    /// Worship's "the next time you would draw a card this turn, you gain 5
    /// life instead", a "prevent the next 3 damage" shield. Named by `source`,
    /// the card it came from, and `stack_object`, the stack object that was resolving
    /// (`ResolutionStamp::source`), which tells two activations apart.
    Resolution { source: ObjectId, stack_object: ObjectId },
    /// A static ability of a permanent that is itself a replacement effect
    /// (CR 614.1a): Rest in Peace's "exile it instead", devour as its creature
    /// enters. Named by `object`, the permanent; `ability`, by its definition
    /// (with `granted_by` when an effect gave it); and `effect_index`, which
    /// of its effects when one ability makes several, counted from 0.
    /// `number_and_text` is how the ability reads to a player, as on
    /// [`AbilityThatTriggered::PrintedOrGranted`].
    StaticAbility { object: ObjectRef, ability: AbilityId, granted_by: Option<ObjectId>, effect_index: u8, number_and_text: AbilityNumberAndText },
    /// The counters of the kind `counter` on `object`, a permanent, which
    /// make a replacement or prevention effect (CR 122.1c/d/h): a finality counter's "exile it
    /// instead", and a shield counter's two effects, which `effect` tells
    /// apart.
    Counters { object: ObjectRef, counter: CounterType, effect: CounterEffectKind },
    /// A rule that acts as a replacement effect (CR 903.9b): a commander put
    /// into the command zone instead. `rule` says which rule, and `object`
    /// is the object it would move.
    GameRule { object: ObjectRef, rule: GameRuleReplacement },
}

/// An object or a player, as the option that names it.
impl From<ObjectOrPlayerId> for DecisionOption {
    fn from(object_or_player: ObjectOrPlayerId) -> DecisionOption {
        match object_or_player {
            ObjectOrPlayerId::Object(id) => DecisionOption::Object(id),
            ObjectOrPlayerId::Player(id) => DecisionOption::Player(id),
        }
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
            DecisionOption::LastKnown(existence) => format!("{} as it last existed", object(&existence.id)),
            DecisionOption::Player(player) => format!("player {player}"),
            DecisionOption::Action(PriorityAction::Pass) => "pass".to_string(),
            DecisionOption::Action(PriorityAction::CastSpell(id)) => format!("cast {}", object(id)),
            DecisionOption::Action(PriorityAction::PlayLand(id)) => format!("play {}", object(id)),
            // Offered at priority, so the board it is logged on is the one it
            // was offered on; a trigger's and a replacement's options carry
            // the reading their builder made.
            DecisionOption::Action(PriorityAction::ActivateAbility(id, ability)) => {
                format!("activate {} {}", object(id), ability_ui_label(game, *id, *ability))
            }
            DecisionOption::Attack { attacker, target } => {
                let attacked = match target {
                    AttackTarget::Player(player) => format!("player {player}"),
                    AttackTarget::Planeswalker(id) | AttackTarget::Battle(id) => object(id),
                };
                format!("{} attacks {attacked}", object(attacker))
            }
            DecisionOption::Block { blocker, attacker } => format!("{} blocks {}", object(blocker), object(attacker)),
            DecisionOption::NormalCost => "mana cost".to_string(),
            DecisionOption::AlternativeCost(cost) => format!("alternative {}", alternative_cost_label(cost)),
            DecisionOption::CostPart(CostPart { cost, paid_with }) if paid_with.is_empty() => format!("cost {}", cost_words(cost)),
            DecisionOption::CostPart(CostPart { cost, paid_with }) => format!("cost {}: {}", cost_words(cost), objects(paid_with)),
            DecisionOption::AdditionalCost(cost) => format!("additional {}", additional_cost_label(cost)),
            DecisionOption::Number(number) => format!("number {number}"),
            DecisionOption::Modes(modes) => modes_as_logged(modes),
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
            DecisionOption::TriggerToOrder(TriggerToOrder { source, ability, triggered_by }) => {
                let which = match ability {
                    AbilityThatTriggered::PrintedOrGranted { granted_by, number_and_text, .. } => format!("{number_and_text}{}", granted(granted_by)),
                    AbilityThatTriggered::Delayed { objects_referred_to } if objects_referred_to.is_empty() => "its delayed ability".to_string(),
                    AbilityThatTriggered::Delayed { objects_referred_to } => format!("its delayed ability about {}", objects(objects_referred_to)),
                };
                let about = match triggered_by.as_slice() {
                    [] => String::new(),
                    some => format!(", for {}", objects(some)),
                };
                format!("{}, {which}{about}", existence(source))
            }
            DecisionOption::Replacement(ReplacementEffectFrom::Resolution { source, stack_object }) => {
                format!("{}, made as {stack_object} resolved", object(source))
            }
            DecisionOption::Replacement(ReplacementEffectFrom::StaticAbility { object: of, granted_by, effect_index, number_and_text, .. }) => {
                let which_effect = if *effect_index == 0 { String::new() } else { format!(", its effect {}", effect_index + 1) };
                format!("{}, {number_and_text}{}{which_effect}", existence(of), granted(granted_by))
            }
            DecisionOption::Replacement(ReplacementEffectFrom::Counters { object: on, counter, effect }) => {
                let which = match effect {
                    CounterEffectKind::Replacement => "",
                    CounterEffectKind::Prevention => ", its prevention",
                };
                format!("{}, {} counter{which}", existence(on), counter.name())
            }
            DecisionOption::Replacement(ReplacementEffectFrom::GameRule { object: about, rule: GameRuleReplacement::CommanderZone }) => {
                format!("{}, the commander rule", existence(about))
            }
        }
    }
}

impl GameState {
    /// A pending trigger as CR 603.3b's question names it: its source as the
    /// existence that triggered, its ability, and what the events that
    /// triggered it are about.
    pub(crate) fn trigger_to_order(&self, trigger: &crate::types::triggers::PendingTrigger) -> TriggerToOrder {
        use crate::types::triggers::TriggerOrigin;
        let identity = trigger.origin.identity();
        let ability = match trigger.origin {
            TriggerOrigin::Object(_) => AbilityThatTriggered::PrintedOrGranted {
                ability: identity.ability.definition(),
                granted_by: self.granted_by(identity.ability),
                number_and_text: ability_ui_label(self, identity.source.id, identity.ability),
            },
            TriggerOrigin::Delayed(_) => AbilityThatTriggered::Delayed {
                objects_referred_to: trigger.binding.referred.objects.iter().map(|remembered| remembered.object.id).collect(),
            },
            TriggerOrigin::Rule(inherent) => match inherent {},
        };
        let mut triggered_by: Vec<ObjectId> = Vec::new();
        for (_, object) in trigger.binding.triggering_events.iter().flat_map(|event| event.objects.objects()) {
            if !triggered_by.contains(&object.id) {
                triggered_by.push(object.id);
            }
        }
        TriggerToOrder { source: identity.source, ability, triggered_by }
    }

    /// A replacement effect CR 616.1 offers, as its question names it: by
    /// where it comes from, a resolution's by its source and the resolution
    /// that made it. `frame` is the board the effect was checked against,
    /// which an entering object's abilities are read off (CR 614.12).
    pub(crate) fn replacement_option(
        &self,
        instance: &crate::engine::replacement::ReplacementInstance,
        frame: &crate::engine::replacement::EntryFrame<'_>,
    ) -> ReplacementEffectFrom {
        use crate::engine::replacement::ReplacementInstanceId;
        match instance.id {
            // An instance is gathered off a live row, so the row is there.
            ReplacementInstanceId::Registered(row) => ReplacementEffectFrom::Resolution {
                source: instance.source,
                stack_object: self
                    .replacement_effects
                    .iter()
                    .find(|registered| registered.id == row)
                    .map_or(instance.source, |registered| registered.resolution.source),
            },
            ReplacementInstanceId::StaticAbility { object, ability, effect_index } => ReplacementEffectFrom::StaticAbility {
                object,
                ability: ability.definition(),
                granted_by: self.granted_by(ability),
                effect_index,
                number_and_text: match frame.frame_of(object.id) {
                    Some(entering) => ui_label_in_list(&entering.abilities, ability),
                    None => ability_ui_label(self, object.id, ability),
                },
            },
            ReplacementInstanceId::Counter(object, counter, effect) => ReplacementEffectFrom::Counters { object, counter, effect },
            ReplacementInstanceId::GameRule(object, rule) => ReplacementEffectFrom::GameRule { object, rule },
        }
    }

    /// The object whose effect granted or copied `ability` onto the object
    /// that has it, while that effect lasts.
    pub(crate) fn granted_by(&self, ability: AbilityId) -> Option<ObjectId> {
        let row = ability.granting_row()?;
        self.continuous_effects.iter().find(|effect| effect.id == row).map(|effect| effect.source)
    }
}

/// `ability`'s label among `id`'s abilities as the layers give them now.
/// Read as an observer, so a game logged and one not count alike.
pub(crate) fn ability_ui_label(game: &GameState, id: ObjectId, ability: AbilityId) -> AbilityNumberAndText {
    game.unobserved(|| ui_label_in_list(&crate::oracle::characteristics::get_effective_abilities(game, id), ability))
}

/// `ability`'s label among `abilities`, a list the caller read: the live
/// board's, or an entering object's on its entry frame.
fn ui_label_in_list(abilities: &[crate::objects::card_data::AbilityDef], ability: AbilityId) -> AbilityNumberAndText {
    match crate::objects::card_data::printed_place(abilities, ability) {
        Some(index) => AbilityNumberAndText::ObjectHasAbility { number: index + 1, text: abilities[index].rules_text.words },
        None => AbilityNumberAndText::ObjectNoLongerHasAbility,
    }
}

/// Where the option a replayed answer writes as `chosen` sits in `options`:
/// the first not in `taken` whose words are those.
///
/// Every option writes what it is, so two whose words are the same are one
/// choice twice, and an answer naming those words twice takes both.
pub fn index_of_logged_text(options: &[DecisionOption], game: &GameState, chosen: &str, taken: &[usize]) -> Option<usize> {
    (0..options.len()).find(|&i| !taken.contains(&i) && options[i].as_logged(game) == chosen)
}

/// Where in `options` the option a script names sits, past the positions
/// `taken`, wherever the engine lists it; `None` when it is not offered.
///
/// Two equal options offered are one choice twice, taken in turn. A name that
/// fits two different options is refused fatally, since it would mean whichever the
/// engine lists first: a source with two effects offered needs the effect
/// named.
pub fn index_of_option(options: &[DecisionOption], game: &GameState, named: &DecisionOption, taken: &[usize]) -> Option<usize> {
    let fits = named_by_script(options, named);
    if fits.iter().any(|&i| options[i] != options[fits[0]]) {
        panic!(
            "{} names {} different options offered, so name the one meant: {:?}",
            named.as_logged(game),
            fits.len(),
            options.iter().map(|o| o.as_logged(game)).collect::<Vec<_>>(),
        );
    }
    fits.into_iter().find(|i| !taken.contains(i))
}

/// The places in `options`, in the list's order, of what a script's or a
/// setup line's `named` names: the options equal to it, or, for an object
/// no option equals, each trigger and replacement of that object offered.
fn named_by_script(options: &[DecisionOption], named: &DecisionOption) -> Vec<usize> {
    let equal: Vec<usize> = (0..options.len()).filter(|&i| options[i] == *named).collect();
    match named {
        DecisionOption::Object(id) if equal.is_empty() => {
            (0..options.len()).filter(|&i| options[i].effect_source() == Some(*id)).collect()
        }
        _ => equal,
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

impl DecisionOption {
    /// The choice of the modes `printed_modes` names, each by its place in
    /// the card's printed list counting from 1, as a script names them.
    pub fn modes(printed_modes: &[u8]) -> DecisionOption {
        DecisionOption::Modes(printed_modes.iter().map(|&mode| ModeIndex::printed(mode)).collect())
    }

    /// The object an effect's option comes from: a trigger's source, a
    /// replacement ability's or counter's object, a row's source.
    pub fn effect_source(&self) -> Option<ObjectId> {
        match self {
            DecisionOption::TriggerToOrder(trigger) => Some(trigger.source.id),
            DecisionOption::Replacement(ReplacementEffectFrom::Resolution { source, .. }) => Some(*source),
            DecisionOption::Replacement(
                ReplacementEffectFrom::StaticAbility { object, .. }
                | ReplacementEffectFrom::Counters { object, .. }
                | ReplacementEffectFrom::GameRule { object, .. },
            ) => Some(object.id),
            DecisionOption::Object(_)
            | DecisionOption::LastKnown(_)
            | DecisionOption::Player(_)
            | DecisionOption::Action(_)
            | DecisionOption::Attack { .. }
            | DecisionOption::Block { .. }
            | DecisionOption::NormalCost
            | DecisionOption::AlternativeCost(_)
            | DecisionOption::AdditionalCost(_)
            | DecisionOption::CostPart(_)
            | DecisionOption::Number(_)
            | DecisionOption::Modes(_)
            | DecisionOption::Color(_)
            | DecisionOption::CreatureType(_)
            | DecisionOption::CardType(_)
            | DecisionOption::Word(_)
            | DecisionOption::Pile(_)
            | DecisionOption::CounterType(_)
            | DecisionOption::ManaTypeToPayGeneric(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::registry::CardRegistry;
    use crate::engine::priority::PriorityResult;
    use crate::test_support::{put_in_hand, put_on_battlefield, setup_two_player_game};
    use crate::types::costs::Cost;
    use crate::decision::provider::{DecisionProvider, ScriptedDecisionProvider};

    fn card(name: &str) -> std::sync::Arc<crate::objects::card_data::CardData> {
        CardRegistry::default_registry().create(name).unwrap()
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
        let number_and_text = ability_ui_label(&game, warden, gains);
        let red = vec![Cost::Mana(ManaCost::build(&[ManaType::Red], 1))];
        let existence = |id: ObjectId| game.object_ref(id).unwrap();
        let logged = |option: DecisionOption| option.as_logged(&game);

        assert_eq!(logged(DecisionOption::Object(bears)), format!("Grizzly Bears ({bears})"));
        assert_eq!(logged(DecisionOption::Player(1)), "player 1");
        assert_eq!(logged(DecisionOption::Action(PriorityAction::Pass)), "pass");
        assert_eq!(logged(DecisionOption::Action(PriorityAction::CastSpell(bolt))), format!("cast Lightning Bolt ({bolt})"));
        assert_eq!(logged(DecisionOption::Action(PriorityAction::PlayLand(forest))), format!("play Forest ({forest})"));
        assert_eq!(
            logged(DecisionOption::Action(PriorityAction::ActivateAbility(land, mana))),
            format!("activate Forest ({land}) ability 1")
        );
        assert_eq!(
            logged(DecisionOption::Attack { attacker: bears, target: AttackTarget::Player(1) }),
            format!("Grizzly Bears ({bears}) attacks player 1")
        );
        assert_eq!(
            logged(DecisionOption::Block { blocker: wall, attacker: bears }),
            format!("Wall of Stone ({wall}) blocks Grizzly Bears ({bears})")
        );
        assert_eq!(logged(DecisionOption::NormalCost), "mana cost");
        assert_eq!(logged(DecisionOption::AlternativeCost(AlternativeCost::Flashback(red.clone()))), "alternative Flashback {1}{R}");
        assert_eq!(logged(DecisionOption::AdditionalCost(AdditionalCost::Kicker(red))), "additional Kicker {1}{R}");
        assert_eq!(logged(DecisionOption::Number(3)), "number 3");
        assert_eq!(logged(DecisionOption::Color(Color::Red)), "color red");
        assert_eq!(logged(DecisionOption::CounterType(CounterType::PlusOnePlusOne)), "counter +1/+1");
        assert_eq!(logged(DecisionOption::ManaTypeToPayGeneric(ManaType::Green)), "mana {G}");
        let triggered = |ability| TriggerToOrder { source: existence(warden), ability, triggered_by: vec![bears] };
        assert_eq!(
            logged(DecisionOption::TriggerToOrder(triggered(AbilityThatTriggered::PrintedOrGranted { ability: gains, granted_by: None, number_and_text }))),
            format!("Soul Warden ({warden}), ability 1, for Grizzly Bears ({bears})")
        );
        assert_eq!(
            logged(DecisionOption::TriggerToOrder(triggered(AbilityThatTriggered::PrintedOrGranted { ability: gains, granted_by: Some(wall), number_and_text }))),
            format!("Soul Warden ({warden}), ability 1, granted by Wall of Stone ({wall}), for Grizzly Bears ({bears})")
        );
        assert_eq!(
            logged(DecisionOption::TriggerToOrder(TriggerToOrder {
                source: existence(warden),
                ability: AbilityThatTriggered::Delayed { objects_referred_to: vec![bears] },
                triggered_by: Vec::new(),
            })),
            format!("Soul Warden ({warden}), its delayed ability about Grizzly Bears ({bears})")
        );
        assert_eq!(
            logged(DecisionOption::Replacement(ReplacementEffectFrom::Resolution { source: wall, stack_object: bolt })),
            format!("Wall of Stone ({wall}), made as {bolt} resolved")
        );
        assert_eq!(
            logged(DecisionOption::Replacement(ReplacementEffectFrom::StaticAbility {
                object: existence(warden),
                ability: gains,
                granted_by: None,
                effect_index: 1,
                number_and_text,
            })),
            format!("Soul Warden ({warden}), ability 1, its effect 2")
        );
        assert_eq!(
            logged(DecisionOption::Replacement(ReplacementEffectFrom::Counters {
                object: existence(bears),
                counter: CounterType::Finality,
                effect: CounterEffectKind::Replacement,
            })),
            format!("Grizzly Bears ({bears}), finality counter")
        );
        assert_eq!(
            logged(DecisionOption::Replacement(ReplacementEffectFrom::Counters {
                object: existence(bears),
                counter: CounterType::Shield,
                effect: CounterEffectKind::Prevention,
            })),
            format!("Grizzly Bears ({bears}), shield counter, its prevention")
        );
    }

    /// An answer names what it chose, so a list in another order, or a
    /// longer one, still finds it; and of two options with the same words, it
    /// says which.
    #[test]
    fn an_answer_is_found_wherever_another_build_lists_it() {
        let mut game = setup_two_player_game();
        let bolt = put_in_hand(&mut game, card("Lightning Bolt"), 0);
        let forest = put_in_hand(&mut game, card("Forest"), 0);
        let (pass, cast, play) = (
            DecisionOption::Action(PriorityAction::Pass),
            DecisionOption::Action(PriorityAction::CastSpell(bolt)),
            DecisionOption::Action(PriorityAction::PlayLand(forest)),
        );
        let chosen = cast.as_logged(&game);
        let reordered = [play, cast, pass];
        assert_eq!(index_of_logged_text(&reordered, &game, &chosen, &[]), Some(1));
        assert_eq!(index_of_logged_text(&reordered, &game, &chosen, &[1]), None, "a taken option is passed over");
        assert_eq!(index_of_logged_text(&reordered[..1], &game, &chosen, &[]), None, "not offered");

        // Two options whose words are the same are one choice twice: an
        // answer naming them twice takes both, whichever first.
        let twins = [DecisionOption::Number(2), DecisionOption::Number(2)];
        assert_eq!(index_of_logged_text(&twins, &game, "number 2", &[]), Some(0));
        assert_eq!(index_of_logged_text(&twins, &game, "number 2", &[0]), Some(1));
    }

    /// A test's script can name the option it picks instead of its position.
    #[test]
    fn a_script_picks_an_option_by_what_it_is() {
        let mut game = setup_two_player_game();
        let forest = put_in_hand(&mut game, card("Forest"), 0);
        let seats = ScriptedDecisionProvider::new();
        seats.expect_picks(Question::ChoosePriorityAction, vec![DecisionOption::Action(PriorityAction::PlayLand(forest))]);
        assert_eq!(game.run_priority_round(&seats), Ok(PriorityResult::ActionTaken));
        assert!(game.battlefield.contains_key(&forest), "the Forest was played");
    }

    /// An allocation names each bucket with its amount, and an order names
    /// its items, so either is found wherever the engine lists them.
    #[test]
    fn a_script_allocates_and_orders_by_what_each_option_is() {
        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, card("Grizzly Bears"), 1);
        let wall = put_on_battlefield(&mut game, card("Wall of Stone"), 1);
        let listed = [DecisionOption::Object(wall), DecisionOption::Object(bears)];
        let seats = ScriptedDecisionProvider::new();
        let damage = Question::AssignCombatDamage { attacker_id: bears };
        seats.expect_allocation(damage.clone(), vec![(DecisionOption::Object(bears), 2), (DecisionOption::Object(wall), 1)]);
        let order = Question::OrderLibraryCards { source: None, to_bottom: false };
        seats.expect_order(order.clone(), vec![DecisionOption::Object(bears), DecisionOption::Object(wall)]);

        assert_eq!(seats.allocate(&game, 0, &DecisionContext::FirstAsk(damage), 3, &listed, &[0, 0], None), vec![1, 2]);
        assert_eq!(seats.choose_ordering(&game, 0, &DecisionContext::FirstAsk(order), &listed), vec![1, 0]);
    }

    /// An allocation that leaves a bucket out is refused fatally, as a replay
    /// diverges on one: the script would otherwise give it nothing without
    /// saying so.
    #[test]
    #[should_panic(expected = "the allocation names 1 buckets")]
    fn an_allocation_names_every_bucket() {
        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, card("Grizzly Bears"), 1);
        let wall = put_on_battlefield(&mut game, card("Wall of Stone"), 1);
        let seats = ScriptedDecisionProvider::new();
        let damage = Question::AssignCombatDamage { attacker_id: bears };
        seats.expect_allocation(damage.clone(), vec![(DecisionOption::Object(bears), 3)]);
        let listed = [DecisionOption::Object(wall), DecisionOption::Object(bears)];
        seats.allocate(&game, 0, &DecisionContext::FirstAsk(damage), 3, &listed, &[0, 0], None);
    }

    /// Two equal options are one choice twice, as two alike costs are: a
    /// script naming the option twice takes both, in a pick and in an order.
    #[test]
    fn a_script_takes_two_equal_options_in_turn() {
        let game = setup_two_player_game();
        let twins = [DecisionOption::Number(2), DecisionOption::Number(2)];
        let seats = ScriptedDecisionProvider::new();
        let which = Question::ChooseReplacementEffectToApply { affected_object: None };
        seats.expect_picks(which.clone(), vec![DecisionOption::Number(2), DecisionOption::Number(2)]);
        let order = Question::OrderLibraryCards { source: None, to_bottom: false };
        seats.expect_order(order.clone(), vec![DecisionOption::Number(2), DecisionOption::Number(2)]);

        assert_eq!(seats.pick_n(&game, 0, &DecisionContext::FirstAsk(which.clone()), &twins, (2, 2)), vec![0, 1]);
        assert_eq!(seats.choose_ordering(&game, 0, &DecisionContext::FirstAsk(order.clone()), &twins), vec![0, 1]);

        // A test's recording provider finds what it names the same way.
        let twice = || [DecisionOption::Number(2), DecisionOption::Number(2)];
        let recording = crate::test_support::RecordingDecisionProvider::choosing(twice()).ordering(twice());
        assert_eq!(recording.pick_n(&game, 0, &DecisionContext::FirstAsk(which), &twins, (2, 2)), vec![0, 1]);
        assert_eq!(recording.choose_ordering(&game, 0, &DecisionContext::FirstAsk(order), &twins), vec![0, 1]);
    }

    /// A source names its one effect offered; naming a source that has two
    /// would mean whichever the engine lists first, so it is refused fatally.
    #[test]
    #[should_panic(expected = "different options offered")]
    fn a_source_with_two_effects_offered_needs_the_effect_named() {
        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, card("Grizzly Bears"), 0);
        let wall = put_on_battlefield(&mut game, card("Wall of Stone"), 0);
        let source = game.object_ref(bears).unwrap();
        let no_ability_of_the_bears = AbilityId::UNASSIGNED;
        let number_and_text = ability_ui_label(&game, bears, no_ability_of_the_bears);
        let ability = AbilityThatTriggered::PrintedOrGranted { ability: no_ability_of_the_bears, granted_by: None, number_and_text };
        let triggered = |by| DecisionOption::TriggerToOrder(TriggerToOrder { source, ability: ability.clone(), triggered_by: vec![by] });
        let seats = ScriptedDecisionProvider::new();
        let order = Question::OrderTriggers;
        seats.expect_order(order.clone(), vec![DecisionOption::Object(bears), DecisionOption::Object(bears)]);
        seats.choose_ordering(&game, 0, &DecisionContext::FirstAsk(order), &[triggered(bears), triggered(wall)]);
    }

    /// A yes answers a yes-or-no question, which offers one option, and
    /// nothing that offers two.
    #[test]
    #[should_panic(expected = "answers a question that offers one option")]
    fn a_yes_is_refused_where_two_options_are_offered() {
        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, card("Grizzly Bears"), 0);
        let wall = put_on_battlefield(&mut game, card("Wall of Stone"), 0);
        let seats = ScriptedDecisionProvider::new();
        let may = Question::ApplyOptionalEffect { source: bears };
        seats.expect_yes(may.clone());
        let two = [DecisionOption::Object(bears), DecisionOption::Object(wall)];
        seats.pick_n(&game, 0, &DecisionContext::FirstAsk(may), &two, (0, 1));
    }

    /// A no answers a yes-or-no question too, and nothing that offers two:
    /// picking none of several is `expect_picks` of nothing.
    #[test]
    #[should_panic(expected = "`expect_no` answers a question that offers one option")]
    fn a_no_is_refused_where_two_options_are_offered() {
        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, card("Grizzly Bears"), 0);
        let wall = put_on_battlefield(&mut game, card("Wall of Stone"), 0);
        let seats = ScriptedDecisionProvider::new();
        let may = Question::ApplyOptionalEffect { source: bears };
        seats.expect_no(may.clone());
        let two = [DecisionOption::Object(bears), DecisionOption::Object(wall)];
        seats.pick_n(&game, 0, &DecisionContext::FirstAsk(may), &two, (0, 1));
    }
}
