//! An instruction, one verb on one recipient (CR 608.2c), as the words a
//! card file writes, in the card's order.
//!
//! "Target player draws three cards" is `target_player().draw_cards(3)`, and
//! "destroy target creature" is
//! `destroy(target_creature())`. A verb the card prints after its subject
//! is a method on the subject; an imperative is a function taking its
//! recipient first. A player's verb is spelled as printed after "you"
//! (`you().scry(1)`, `each_opponent().lose_life(2)`), and an object's as
//! printed after "it" (`target_creature().gets(3, 3)`), since a bare `get`
//! or `have` reads as an accessor, not an instruction. Two player verbs keep
//! their -s: "gets" counters, for the same reason, and "life total becomes",
//! whose subject is the life total. The recipient comes from [`super::recipients`]; an
//! amount is a number or an [`AmountExpr`].
//!
//! A verb that makes a continuous effect returns a [`ContinuousChange`], which states
//! its duration as the text does (`.until_end_of_turn()`), so a spell that
//! forgets one does not compile. Only [`super::static_ability`] takes one
//! bare, since a static ability's effect applies while its source does (CR
//! 611.3b). A replacement effect or a "can't" a resolution creates is a
//! [`ContinuousRuleChange`]: it states a duration too, but it is no change
//! to an object, so it joins no `.and_…` chain and no static ability takes
//! it.
//!
//! The words run in the CR's order: CR 701's keyword actions in 701's order,
//! then the plain verbs by their rules, then the continuous changes by
//! layer (CR 613.1), then the effects a resolution creates that are not
//! changes to an object (CR 614.1, 101.2).

use crate::objects::card_data::AbilityDef;
use crate::state::game_state::PhaseType;
use crate::types::costs::Cost;
use crate::types::card_types::CardType;
use super::recipients::{the_target, they_control, you};
use crate::types::effects::{
    AmountExpr, AnsweredBy, ChoiceKind, Choosers, ColorChange, Condition, CopyException, CopyRoles, CostAnswer, CounterKind,
    DiscardChooser, Duration, Effect, EffectRecipient, ExtraPhasesAfter, ManaOutput, ObjectFilter, ObjectSet, ObjectValue, PatternFill,
    ChoiceTotalBound, Players, PlayerRef, PlayerSet, PlayersInTurnOrder, EffectPrimitive, ReturnUnder, ObjectOrPlayerFilter, TargetCount, TokenDefinition, TypeChange,
    Choice, ValueIs,
};
use crate::types::mana::{ManaCost, ManaSymbol};

use crate::types::colors::Color;
use crate::types::keywords::FlagKeyword;
use crate::types::replacement::{AmountRewrite, EventPattern, ReplacementDef, Rewrite};
use crate::types::restriction::{Restriction, RestrictionDef};
use crate::types::triggers::{DelayedTriggerTemplate, TriggerEvent};

// ---------------------------------------------------------------------------
// CR 701's keyword actions
// ---------------------------------------------------------------------------

/// "Attach [this] to [host]" (CR 701.3a): `host` is the object or player
/// the Aura, Equipment or Fortification becomes attached to.
pub fn attach_to(host: EffectRecipient) -> Effect {
    Effect::Instruction(EffectPrimitive::Attach, host)
}

/// "Counter target spell" (CR 701.6a): the spell goes to its owner's
/// graveyard.
pub fn counter_spell(recipient: EffectRecipient) -> Effect {
    Effect::Instruction(EffectPrimitive::CounterSpell, recipient)
}

impl EffectRecipient {
    /// "[Player] creates [amount] [token]s" (CR 701.7a): "create a token" is
    /// an amount of 1.
    pub fn create_tokens(self, amount: impl Into<AmountExpr>, token: TokenDefinition) -> Effect {
        Effect::Instruction(EffectPrimitive::CreateTokens(token, amount.into()), self)
    }
}

/// "Destroy [recipient]" (CR 701.8a). "It can't be regenerated" after it is
/// `.cant_be_regenerated()`.
pub fn destroy(recipient: EffectRecipient) -> Effect {
    Effect::Instruction(EffectPrimitive::Destroy { cant_be_regenerated: false }, recipient)
}

impl Effect {
    /// "Destroy [recipient]. It can't be regenerated", "They can't be
    /// regenerated": written on the destroy it follows. No regeneration
    /// shield is applied to that destruction (CR 701.19c), and the clause
    /// ends with it: a creature that lives through it regenerates as usual
    /// afterwards. "Can't be regenerated this turn" is the lasting one, a
    /// "can't" (`Restriction::ApplyReplacement`). Only a destroy has
    /// something to mark: written on anything else, it is a card mistake,
    /// which a debug build stops at. `cards::registry`'s test holds a card
    /// that prints the clause to a destroy that carries it.
    pub fn cant_be_regenerated(self) -> Effect {
        match self {
            Effect::Instruction(EffectPrimitive::Destroy { .. }, recipient) => Effect::Instruction(EffectPrimitive::Destroy { cant_be_regenerated: true }, recipient),
            other => {
                debug_assert!(false, "only a destroy can be one that can't be regenerated, and this is {other:?}");
                other
            }
        }
    }
}

impl EffectRecipient {
    /// "[Player] discards [amount] cards" (CR 701.9a), which they choose
    /// (701.9b). [`Self::discard_at_random`] is the random one.
    pub fn discard(self, amount: impl Into<AmountExpr>) -> Effect {
        Effect::Instruction(EffectPrimitive::Discard(amount.into(), DiscardChooser::Affected), self)
    }

    /// "[Player] discards [amount] cards at random" (CR 701.9b): nobody
    /// chooses.
    pub fn discard_at_random(self, amount: impl Into<AmountExpr>) -> Effect {
        Effect::Instruction(EffectPrimitive::Discard(amount.into(), DiscardChooser::AtRandom), self)
    }
}

/// "Exile [recipient]" (CR 701.13a).
pub fn exile(recipient: EffectRecipient) -> Effect {
    Effect::Instruction(EffectPrimitive::Exile, recipient)
}


impl EffectRecipient {
    /// "[Player] mills [amount] cards" (CR 701.17a).
    pub fn mill(self, amount: impl Into<AmountExpr>) -> Effect {
        Effect::Instruction(EffectPrimitive::Mill(amount.into()), self)
    }
}

/// "Sacrifice [recipient]" (CR 701.21a): "sacrifice it", "sacrifice the
/// chosen creatures". You sacrifice it, if you control it. A
/// player who sacrifices is the subject of [`EffectRecipient::sacrifice`]
/// or [`EffectRecipient::sacrifice_all`].
pub fn sacrifice(recipient: EffectRecipient) -> Effect {
    Effect::Instruction(EffectPrimitive::Sacrifice { sacrificed_by: you() }, recipient)
}

impl EffectRecipient {
    /// "[Players] sacrifice [count] [filter]", "each player sacrifices a
    /// creature" (CR 701.21a): each player chooses that many of their own
    /// permanents `filter` describes, and sacrifices them.
    ///
    /// A target player is announced once, as who sacrifices, and chooses as
    /// [`the_target`]: the effect's one instance of "target". A card with a
    /// target ahead of this one writes the instruction itself.
    pub fn sacrifice(self, count: impl Into<AmountExpr>, filter: ObjectFilter) -> Effect {
        let choosers = match &self {
            EffectRecipient::Target(..) => the_target(),
            named => named.clone(),
        };
        let choice = Choice::Objects {
            among: ObjectOrPlayerFilter::Permanent(filter.and(they_control())),
            count: TargetCount::ExactAmount(count.into()),
            total: None,
        };
        Effect::Instruction(
            EffectPrimitive::Sacrifice { sacrificed_by: self },
            EffectRecipient::Choose { choice: Box::new(choice), choosers: Box::new(choosers.into()) },
        )
    }

    /// "[Players] sacrifice all [filter] they control" (CR 701.21a): every
    /// permanent `filter` describes that one of them controls, each
    /// player's own theirs to sacrifice, and nobody chooses.
    pub fn sacrifice_all(self, filter: ObjectFilter) -> Effect {
        Effect::Instruction(EffectPrimitive::Sacrifice { sacrificed_by: self }, EffectRecipient::FilteredPermanents(filter))
    }

    /// "[Player] scries [amount]" (CR 701.22a).
    pub fn scry(self, amount: impl Into<AmountExpr>) -> Effect {
        Effect::Instruction(EffectPrimitive::Scry(amount.into()), self)
    }

    /// "[Player] shuffles their library" (CR 701.24a); an object's subject
    /// is its owner, "shuffle it into its owner's library".
    pub fn shuffle_their_library(self) -> Effect {
        Effect::Instruction(EffectPrimitive::ShuffleLibrary, self)
    }
}

/// "Tap [recipient]" (CR 701.26a).
pub fn tap(recipient: EffectRecipient) -> Effect {
    Effect::Instruction(EffectPrimitive::Tap, recipient)
}

/// "Untap [recipient]" (CR 701.26a).
pub fn untap(recipient: EffectRecipient) -> Effect {
    Effect::Instruction(EffectPrimitive::Untap, recipient)
}

// ---------------------------------------------------------------------------
// The plain verbs, by their rules
// ---------------------------------------------------------------------------

impl EffectRecipient {
    /// "[Player] wins the game" (CR 104.2b).
    pub fn win_the_game(self) -> Effect {
        Effect::Instruction(EffectPrimitive::WinGame, self)
    }

    /// "[Player] loses the game" (CR 104.3e).
    pub fn lose_the_game(self) -> Effect {
        Effect::Instruction(EffectPrimitive::LoseGame, self)
    }
}

/// "Add [mana]" (CR 106.4): the ability's controller adds it, so the
/// instruction names no player.
pub fn add_mana(output: ManaOutput) -> Effect {
    Effect::Instruction(EffectPrimitive::ProduceMana(output), EffectRecipient::NoneNamed)
}

/// "Its controller adds [mana]" (CR 106.4): the controller of the object the
/// recipient names, Wild Growth's enchanted land.
pub fn its_controller_adds(recipient: EffectRecipient, output: ManaOutput) -> Effect {
    Effect::Instruction(EffectPrimitive::ProduceMana(output), recipient)
}

/// `costs` offered to `player`: the `Effect::Optional` a payment is the whole
/// of, its chooser the payer and its recipient the instruction's own player.
/// The costs' mana is gathered into the one component `EffectPrimitive::Pay` holds.
fn optional_payment_by(player: PlayerRef, costs: Vec<Cost>) -> Effect {
    let (mana, others) = Cost::split_out_mana_costs(costs);
    let pay = EffectPrimitive::Pay { mana: mana.map(ManaCost::from_symbols), others };
    Effect::Optional { chooser: player, effect: Box::new(Effect::Instruction(pay, EffectRecipient::NoneNamed)) }
}

impl Effect {
    /// "[This effect] unless [player] pays [costs]" (CR 118.12a), written in
    /// the order the card prints it: Mana Leak is
    /// `counter_spell(target_spell()).unless(its_controller(the_target()), three)`.
    /// It "means the same thing as" "[player] may pay [costs]. If they don't,
    /// [this effect]", and is built as that sentence. `player` is any player
    /// word: `you()`, `that_player()`, `its_controller(…)`, `any_player()`.
    pub fn unless(self, player: impl Into<PlayerRef>, costs: Vec<Cost>) -> Effect {
        let offer = optional_payment_by(player.into(), costs);
        Effect::Sequence(vec![offer, Effect::Conditional(Condition::CostAnswer(CostAnswer::Doesnt), Box::new(self))])
    }
}

impl EffectRecipient {
    /// "[Player] may pay [costs]" (CR 118.12): a cost paid as the effect
    /// resolves, offered only when that player can pay (CR 118.3). An "if
    /// [they] do" or "if [they] don't" after it reads their answer. The costs
    /// are written as the card prints them, an {X} among them.
    pub fn may_pay(self, costs: Vec<Cost>) -> Effect {
        optional_payment_by(self.into(), costs)
    }

    /// "[Player] may pay any amount of [symbol]" (CR 107.1c): Leyline
    /// Tyrant's "any amount of {R}", and `ManaSymbol::Generic` for "any
    /// amount of mana". How many is chosen as they pay, none included, and
    /// it is the resolution's X.
    pub fn may_pay_any_amount_of(self, symbol: ManaSymbol) -> Effect {
        optional_payment_by(self.into(), vec![Cost::AnyAmountOfMana(symbol)])
    }

    /// "[Player] gains [amount] life" (CR 119.3).
    pub fn gain_life(self, amount: impl Into<AmountExpr>) -> Effect {
        Effect::Instruction(EffectPrimitive::GainLife(amount.into()), self)
    }

    /// "[Player] loses [amount] life" (CR 119.3).
    pub fn lose_life(self, amount: impl Into<AmountExpr>) -> Effect {
        Effect::Instruction(EffectPrimitive::LoseLife(amount.into()), self)
    }

    /// "[Player's] life total becomes [amount]" (CR 119.5).
    pub fn life_total_becomes(self, amount: impl Into<AmountExpr>) -> Effect {
        Effect::Instruction(EffectPrimitive::SetLifeTotal(amount.into()), self)
    }
}

/// "[This] deals [amount] damage to [recipient]" (CR 120.1).
pub fn deal_damage(recipient: EffectRecipient, amount: impl Into<AmountExpr>) -> Effect {
    Effect::Instruction(EffectPrimitive::DealDamage { amount: amount.into(), unpreventable: false }, recipient)
}

/// "[This] deals [amount] damage to [recipient]. The damage can't be
/// prevented." (CR 120.1, 615.12): a word of its own, so a card that prints
/// the clause says so by the word it picks.
pub fn deal_damage_unpreventable(recipient: EffectRecipient, amount: impl Into<AmountExpr>) -> Effect {
    Effect::Instruction(EffectPrimitive::DealDamage { amount: amount.into(), unpreventable: true }, recipient)
}

/// What a divided shield's count is written as: each row's is its target's
/// share, read as the row is made, so no row ever holds this.
const EACH_TARGETS_SHARE: u64 = 0;

/// The amount `division` divides, which the atom prints too. A recipient
/// that divides nothing is a card written with the wrong word, refused where
/// every card is built, in the registry's tests.
fn total_divided(division: &EffectRecipient) -> AmountExpr {
    let EffectRecipient::Target(_, TargetCount::Divided(divided)) = division else {
        debug_assert!(false, "{division:?} divides nothing: write it with `divided_among_targeted`");
        return AmountExpr::Fixed(0);
    };
    divided.total.clone()
}

/// "[This] deals [total] damage divided as you choose among [division]": its
/// targets announced and divided as it is cast (CR 601.2d).
///
/// The atom prints the division's total. A division among objects not targeted
/// is a choose step's (`choose_objects` with a [`super::divided_among_chosen`]
/// count), and the verb after it acts on `the_chosen` by their shares.
pub fn deal_damage_divided(division: EffectRecipient) -> Effect {
    let total = total_divided(&division);
    deal_damage(division, total)
}

/// "Distribute [total] [counter]s among [division]", put by you: targets
/// announced and divided as it is cast (CR 601.2d).
pub fn distribute_counters(division: EffectRecipient, counter: CounterKind) -> Effect {
    let total = total_divided(&division);
    put_counters(division, counter, total)
}

/// "Prevent the next [total] damage that would be dealt this turn to
/// [division], divided as you choose" (CR 615.7): a shield on each target,
/// preventing that target's share.
///
/// The total is the one `division` was announced with, so this takes no amount.
pub fn prevent_the_next_damage_divided(division: EffectRecipient) -> Effect {
    prevent_the_next_n_damage_this_turn(division, EACH_TARGETS_SHARE)
}

impl EffectRecipient {
    /// "[Player] draws [amount] cards" (CR 121.1), one at a time (121.2):
    /// "draw a card" is an amount of 1.
    pub fn draw_cards(self, amount: impl Into<AmountExpr>) -> Effect {
        Effect::Instruction(EffectPrimitive::DrawCards(amount.into()), self)
    }
}

/// "Put [amount] [kind] counters on [on]" (CR 122.1), put by you.
pub fn put_counters(on: EffectRecipient, kind: CounterKind, amount: impl Into<AmountExpr>) -> Effect {
    Effect::Instruction(EffectPrimitive::AddCounters { kind, amount: amount.into(), put_by: PlayerRef::You }, on)
}

/// "Remove [amount] [kind] counters from [from]" (CR 122.1).
pub fn remove_counters(from: EffectRecipient, kind: CounterKind, amount: impl Into<AmountExpr>) -> Effect {
    Effect::Instruction(EffectPrimitive::RemoveCounters(kind, amount.into()), from)
}

impl EffectRecipient {
    /// "[Player] gets [amount] [kind] counters", a player's counters such as
    /// energy (CR 122.1, 107.14), given by you.
    pub fn gets_counters(self, kind: CounterKind, amount: impl Into<AmountExpr>) -> Effect {
        Effect::Instruction(EffectPrimitive::GetCounters { kind, amount: amount.into(), put_by: PlayerRef::You }, self)
    }
}

/// "Return [recipient] to its owner's hand" (CR 400.6).
pub fn return_to_hand(recipient: EffectRecipient) -> Effect {
    Effect::Instruction(EffectPrimitive::ReturnToHand, recipient)
}

/// "Return [recipient] to the battlefield under [whose] control" (CR 400.6),
/// untapped and with no counters.
pub fn return_to_the_battlefield(recipient: EffectRecipient, under: ReturnUnder) -> Effect {
    Effect::Instruction(EffectPrimitive::ReturnToBattlefield { under, counters: Vec::new(), tapped: false, attacking: None }, recipient)
}

impl EffectRecipient {
    /// "[Player] takes an extra turn after this one" (CR 500.7): the turn
    /// it is added after is the one in progress.
    pub fn take_an_extra_turn_after_this_one(self) -> Effect {
        Effect::Instruction(EffectPrimitive::TakeExtraTurn, self)
    }
}

/// "After [after], there is an additional [phases]" (CR 500.8): `after` is
/// the phase they are added after, and the phases run in their order, in
/// the recipient's turn.
pub fn add_phases(recipient: EffectRecipient, phases: Vec<PhaseType>, after: ExtraPhasesAfter) -> Effect {
    Effect::Instruction(EffectPrimitive::AddPhases { phases, after }, recipient)
}

impl EffectRecipient {
    /// "[Creature] becomes a blocked creature" (CR 509.1h).
    pub fn becomes_a_blocked_creature(self) -> Effect {
        Effect::Instruction(EffectPrimitive::BecomeBlocked, self)
    }
}

/// "At [the event], [effect]" as an instruction (CR 603.7a): a delayed
/// triggered ability, controlled by whoever controlled the spell or ability
/// that made it (CR 603.7d–e), so the instruction names no player. One whose
/// text says "that card", "it" or "that player" says which with
/// [`Effect::referring_to`].
pub fn create_delayed_trigger(template: DelayedTriggerTemplate) -> Effect {
    Effect::Instruction(EffectPrimitive::CreateDelayedTrigger(Box::new(template)), EffectRecipient::NoneNamed)
}

/// "Exile [recipient] until [event]" (CR 610.3): returned as the event
/// happens, under `under`'s control, which is its owner's unless the card
/// says otherwise (610.3c).
pub fn exile_until(recipient: EffectRecipient, until: impl Into<TriggerEvent>, under: ReturnUnder) -> Effect {
    Effect::Instruction(EffectPrimitive::ExileUntil { until: Box::new(until.into()), refers_to: None, under }, recipient)
}

// ---------------------------------------------------------------------------
// A choice made as the effect resolves (CR 608.2d)
// ---------------------------------------------------------------------------
//
// A step that chooses and does nothing else: "[chooser] chooses [something]".
// What it chose is kept under the name of its kind for the steps after it,
// which read it with `recipients::chosen` and `recipients::the_chosen`. The
// chooser is a recipient naming one player, `you()` nearly always;
// `each_player()` or `each_opponent()` for an answer from each of them, the
// active player first (CR 101.4); or `at_random_once()`.

fn choose_step(chooser: impl Into<Choosers>, choice: Choice) -> Effect {
    let step = EffectPrimitive::Choose { choice, choosers: chooser.into(), excludes_previous_choices: false, is_secret_choice: false };
    Effect::Instruction(step, EffectRecipient::NoneNamed)
}

/// "Then those numbers are revealed", "then the choices are revealed": every
/// answer chosen this way of `kind`, shown to every player (CR 608.2c's
/// next instruction after a secret choice).
pub fn reveal_choices(kind: ChoiceKind) -> Effect {
    Effect::Instruction(EffectPrimitive::RevealChoices(kind), EffectRecipient::NoneNamed)
}

impl Effect {
    /// "Choose a second player", "choose another creature", "a creature
    /// card that hasn't been chosen this way": this choose step is not
    /// offered what the earlier steps of its kind in the same effect chose,
    /// back to the last one that did not exclude, nor what an earlier player
    /// it asked chose; and "chosen this way" after it reads its answers with
    /// theirs. Only a choose step can exclude: written on anything else, it
    /// is a card mistake, which a debug build stops at.
    pub fn excluding_previous_choices(self) -> Effect {
        match self {
            Effect::Instruction(EffectPrimitive::Choose { choice, choosers, is_secret_choice, .. }, recipient) => {
                Effect::Instruction(EffectPrimitive::Choose { choice, choosers, excludes_previous_choices: true, is_secret_choice }, recipient)
            }
            other => {
                debug_assert!(false, "only a choose step can exclude previous choices, and this is {other:?}");
                other
            }
        }
    }

    /// "Each player secretly chooses a number": each answer of the choose
    /// step is kept from the other players until a later step reveals it
    /// ([`reveal_choices`]), and its question says so. Only a choose step
    /// can be secret: written on anything else, it is a card mistake, which
    /// a debug build stops at.
    pub fn secretly(self) -> Effect {
        match self {
            Effect::Instruction(EffectPrimitive::Choose { choice, choosers, excludes_previous_choices, .. }, recipient) => {
                Effect::Instruction(EffectPrimitive::Choose { choice, choosers, excludes_previous_choices, is_secret_choice: true }, recipient)
            }
            other => {
                debug_assert!(false, "only a choose step can be secret, and this is {other:?}");
                other
            }
        }
    }

    /// "Return that card", "sacrifice it", "when that token dies", "that
    /// player" on the delayed trigger this instruction makes: what the
    /// trigger refers to (CR 603.7c), which its own effect reads back with
    /// `referenced_objects_or_players()`. Ray of Command's is
    /// `the_target()`, the creature it took. Flickerwisp's is
    /// `objects_moved_or_made_this_way()`, the card its exile put into
    /// exile. Only the instruction that makes a delayed trigger refers:
    /// written on anything else, it is a card mistake, which a debug build
    /// stops at.
    pub fn referring_to(self, referenced: EffectRecipient) -> Effect {
        match self {
            Effect::Instruction(makes @ EffectPrimitive::CreateDelayedTrigger(_), _) => Effect::Instruction(makes, referenced),
            other => {
                debug_assert!(false, "only the instruction that makes a delayed trigger refers, and this is {other:?}");
                other
            }
        }
    }
}

/// "At random", where a choose step's chooser goes: one answer is drawn,
/// and nobody is asked. [`at_random_for_each_player`] draws one for each.
pub fn at_random_once() -> Choosers {
    Choosers::at_random()
}

/// "Starting with you, each player chooses", "starting with you, each
/// player votes": each player from `starting` in turn order (CR 701.38a).
///
/// It goes where a choose step's chooser goes, each player answering for
/// themselves, or as a vote's voters. [`super::each_player`] chooses from the
/// active player.
/// It is no vote until [`PlayersInTurnOrder::vote_for_a_word`] or
/// [`PlayersInTurnOrder::vote_for_an_object`] marks it one.
pub fn each_player_starting_with(starting: EffectRecipient) -> PlayersInTurnOrder {
    PlayersInTurnOrder { players: Players::set(PlayerSet::Everyone), starting_with: PlayerRef::from(starting), is_a_vote: false }
}

/// "Each player votes", with no player named to start: each player from the
/// active player in turn order (CR 101.4), as a vote's voters. A choose
/// step's chooser writes the same as [`super::each_player`].
pub fn each_player_starting_with_the_active_player() -> PlayersInTurnOrder {
    PlayersInTurnOrder { players: Players::set(PlayerSet::Everyone), starting_with: PlayerRef::ActivePlayer, is_a_vote: false }
}

/// "For each player, choose friend or foe", where a choose step's chooser
/// goes: you answer once for each player, from the active player in turn
/// order.
///
/// Each answer is that player's to a later step ("each friend"). CR 101.4c
/// lets one player making several choices at once pick their
/// order, and nothing happens between them, so no order changes what they
/// can answer: turn order is the one the engine asks in.
pub fn you_answering_for_each_player() -> Choosers {
    in_turn_order_from_the_active_player(PlayerSet::Everyone, AnsweredBy::Player(EffectRecipient::Controller))
}

/// "For each opponent, you choose one of their piles", where a choose
/// step's chooser goes: [`you_answering_for_each_player`], for each opponent
/// alone.
pub fn you_answering_for_each_opponent() -> Choosers {
    in_turn_order_from_the_active_player(PlayerSet::Opponents, AnsweredBy::Player(EffectRecipient::Controller))
}

/// "Each player chooses one of their piles at random", where a choose
/// step's chooser goes: nobody is asked, and each player's answer is drawn.
///
/// The answers are drawn from the active player in turn order, each that
/// player's to a later step.
pub fn at_random_for_each_player() -> Choosers {
    in_turn_order_from_the_active_player(PlayerSet::Everyone, AnsweredBy::AtRandom)
}

fn in_turn_order_from_the_active_player(players: PlayerSet, answered_by: AnsweredBy) -> Choosers {
    let in_turn_order = PlayersInTurnOrder { players: Players::set(players), starting_with: PlayerRef::ActivePlayer, is_a_vote: false };
    Choosers { in_turn_order: Some(in_turn_order), answered_by }
}

/// What a choose step's chooser can choose, written after it as the card
/// prints it: "you choose a color" is `you().choose_a_color()`.
///
/// Anything
/// that names a chooser has these: a recipient naming players, players in
/// turn order, or a way of answering such as [`at_random_once`].
pub trait Chooser: Into<Choosers> + Sized {
    /// "[Chooser] chooses a color" (CR 105.4).
    fn choose_a_color(self) -> Effect {
        choose_step(self, Choice::Color)
    }

    /// "[Chooser] chooses a creature type" (CR 205.3m).
    fn choose_a_creature_type(self) -> Effect {
        choose_step(self, Choice::CreatureType)
    }

    /// "[Chooser] chooses a card type" (CR 205.2a).
    fn choose_a_card_type(self) -> Effect {
        choose_step(self, Choice::CardType(None))
    }

    /// "[Chooser] chooses artifact or enchantment": one of the card types
    /// the text prints.
    fn choose_a_card_type_among(self, card_types: impl IntoIterator<Item = CardType>) -> Effect {
        choose_step(self, Choice::CardType(Some(card_types.into_iter().collect())))
    }

    /// "[Chooser] chooses a number between [least] and [most]".
    fn choose_a_number(self, least: u64, most: u64) -> Effect {
        choose_step(self, Choice::Number { least, most: Some(most) })
    }

    /// "[Chooser] chooses a number", "a number greater than 0": any number
    /// from `least` up, with no most (CR 107.1c).
    fn choose_a_number_at_least(self, least: u64) -> Effect {
        choose_step(self, Choice::Number { least, most: None })
    }

    /// "[Chooser] chooses silence or snitch", "friend or foe": one of
    /// `words`, the card's own, each with no rules meaning. A later step
    /// names one as `the_word("silence")`, spelled as it is offered here.
    fn choose_a_word(self, words: &'static [&'static str]) -> Effect {
        choose_step(self, Choice::Word(words))
    }

    /// "[Chooser] chooses a player", "an opponent": one of `among`, read
    /// against the controller (CR 109.5).
    fn choose_a_player(self, among: PlayerSet) -> Effect {
        choose_step(self, Choice::Player { among })
    }

    /// "[Chooser] chooses up to one creature", "a creature you control":
    /// `count` of the permanents `among` describes, none of them a target
    /// (CR 115.10a).
    fn choose_objects(self, among: ObjectFilter, count: TargetCount) -> Effect {
        choose_step(self, Choice::Objects { among: ObjectOrPlayerFilter::Permanent(among), count, total: None })
    }

    /// "[Chooser] chooses any number of creatures they control with total
    /// power 4 or less": `count` of the permanents `among` describes, whose
    /// power adds up to `at_most` or less. A creature with negative power
    /// takes from the total (CR 107.1b).
    fn choose_objects_with_total_power_at_most(self, among: ObjectFilter, count: TargetCount, at_most: impl Into<AmountExpr>) -> Effect {
        let total = ChoiceTotalBound { value: ObjectValue::Power, is: ValueIs::AtMost(at_most.into()) };
        choose_step(self, Choice::Objects { among: ObjectOrPlayerFilter::Permanent(among), count, total: Some(total) })
    }

    /// "[Separator] separates all creatures target player controls into two
    /// piles" (CR 700.3): each permanent `among` describes goes into one of
    /// `how_many_piles` piles, any of which may be empty (CR 700.3d), and nothing
    /// moves (CR 700.3c). [`Self::choose_one_of_the_piles`] reads the piles.
    fn separate_into_piles(self, among: ObjectFilter, how_many_piles: u32) -> Effect {
        choose_step(self, Choice::PileSeparation { among: ObjectOrPlayerFilter::Permanent(among), how_many_piles })
    }

    /// "The pile of that player's choice", "for each opponent, you choose one
    /// of their piles": one pile of those [`Self::separate_into_piles`] last
    /// made. Where it made a set of piles per player, the pile comes from the
    /// set of the player the answer is for.
    fn choose_one_of_the_piles(self) -> Effect {
        choose_step(self, Choice::Pile { how_many: 1 })
    }

    /// "That player chooses two of the piles": [`Self::choose_one_of_the_piles`],
    /// for `how_many` piles, asked a pile at a time.
    fn choose_several_of_the_piles(self, how_many: u32) -> Effect {
        choose_step(self, Choice::Pile { how_many })
    }
}

impl<T: Into<Choosers>> Chooser for T {}

impl PlayersInTurnOrder {
    /// "Starting with you, each player votes for time or knowledge" (CR
    /// 701.38a): each of these players in turn votes for one of `words`, the
    /// card's own, as [`Chooser::choose_a_word`] offers them.
    pub fn vote_for_a_word(self, words: &'static [&'static str]) -> Effect {
        vote_step(self, Choice::Word(words))
    }

    /// "Starting with you, each player votes for a nonland permanent you
    /// don't control": each of these players in turn votes for one of the
    /// permanents `among` describes, none of them a target, with "you" the
    /// controller and not the voter.
    pub fn vote_for_an_object(self, among: ObjectFilter) -> Effect {
        vote_step(self, Choice::Objects { among: ObjectOrPlayerFilter::Permanent(among), count: TargetCount::Exactly(1), total: None })
    }
}

/// A vote is each voter's own answer, given in turn (CR 701.38a): each of
/// `voters` answers for themselves, and each answer is a vote. Taking
/// players in turn order, never a chooser, is what keeps one player from
/// casting every vote.
fn vote_step(voters: PlayersInTurnOrder, choice: Choice) -> Effect {
    choose_step(PlayersInTurnOrder { is_a_vote: true, ..voters }, choice)
}


// ---------------------------------------------------------------------------
// Continuous changes, by layer (CR 613.1)
// ---------------------------------------------------------------------------

/// A continuous effect awaiting its duration (CR 611.2a): one or more
/// changes to one recipient.
///
/// Each change is a step, a function from the
/// duration to its `EffectPrimitive`, since every continuous primitive carries
/// its duration and the text states it last: `target_creature().gets(3,
/// 3)` holds one step, `.and_gains_keyword(Trample)` adds a second, and
/// `.until_end_of_turn()` calls each with `UntilEndOfTurn`. End it with the
/// text's duration, or hand it bare to [`super::static_ability`].
///
/// "Gets +1/+0 **and** gains first strike" is one sentence and one
/// recipient, and the engine holds it as two instructions: the second acts
/// on what the first did, so when the first names a target the second is
/// [`super::that_target`] of it rather than a second target. That
/// back-reference is the work the chain does. It names the first instance
/// of "target" its effect declares, so a chain whose target is not the
/// first (a spell's second paragraph after a targeted first) writes its
/// changes as separate instructions on `that_target(n)`;
/// `cards::registry`'s authoring check catches the other spelling.
#[must_use = "a change lasts as long as its text says: end it with its duration"]
pub struct ContinuousChange {
    recipient: EffectRecipient,
    steps: Vec<Box<dyn FnOnce(Duration) -> EffectPrimitive>>,
}

impl ContinuousChange {
    fn new(recipient: EffectRecipient, step: impl FnOnce(Duration) -> EffectPrimitive + 'static) -> Self {
        ContinuousChange { recipient, steps: vec![Box::new(step)] }
    }

    fn and(mut self, step: impl FnOnce(Duration) -> EffectPrimitive + 'static) -> Self {
        self.steps.push(Box::new(step));
        self
    }

    /// "… and is [types]", "… and becomes [types]":
    /// [`EffectRecipient::becomes_types`] to the same recipient.
    pub fn and_becomes_types(self, change: TypeChange) -> Self {
        self.and(move |duration| EffectPrimitive::ChangeType(change, duration))
    }

    /// "… and becomes [colors]": [`EffectRecipient::becomes_color`] to the
    /// same recipient.
    pub fn and_becomes_color(self, colors: impl IntoIterator<Item = Color>) -> Self {
        let colors = colors.into_iter().collect();
        self.and(move |duration| EffectPrimitive::ChangeColor(ColorChange::Set(colors), duration))
    }

    /// "… and gains [keyword]": [`EffectRecipient::gains_keyword`] to the
    /// same recipient.
    pub fn and_gains_keyword(self, keyword: FlagKeyword) -> Self {
        self.and(move |duration| EffectPrimitive::GrantFlagKeyword(keyword, duration))
    }

    /// "… and loses all abilities": [`EffectRecipient::loses_all_abilities`]
    /// to the same recipient.
    pub fn and_loses_all_abilities(self) -> Self {
        self.and(EffectPrimitive::LoseAllAbilities)
    }

    /// "… with base power and toughness [p]/[t]":
    /// [`EffectRecipient::has_base_power_and_toughness`] to the same
    /// recipient.
    pub fn and_has_base_power_and_toughness(self, power: impl Into<AmountExpr>, toughness: impl Into<AmountExpr>) -> Self {
        let (power, toughness) = (power.into(), toughness.into());
        self.and(move |duration| EffectPrimitive::SetPowerToughness(power, toughness, duration))
    }

    /// "… and gets +[p]/+[t]": [`EffectRecipient::gets`] to the same
    /// recipient.
    pub fn and_gets(self, power: impl Into<AmountExpr>, toughness: impl Into<AmountExpr>) -> Self {
        let (power, toughness) = (power.into(), toughness.into());
        self.and(move |duration| EffectPrimitive::ModifyPowerToughness(power, toughness, duration))
    }

    /// "Until end of turn" (CR 514.2).
    pub fn until_end_of_turn(self) -> Effect {
        self.lasting(Duration::UntilEndOfTurn)
    }


    /// No duration printed: CR 611.2a's "until the end of the game".
    pub fn until_end_of_game(self) -> Effect {
        self.lasting(Duration::Indefinite)
    }

    /// The instructions, each lasting `duration`.
    pub(super) fn lasting(self, duration: Duration) -> Effect {
        let again = match &self.recipient {
            EffectRecipient::Target(..) => EffectRecipient::SameTargetInstanceAs(0),
            recipient => recipient.clone(),
        };
        let mut steps = self.steps.into_iter();
        let mut atoms = Vec::new();
        if let Some(first) = steps.next() {
            atoms.push(Effect::Instruction(first(duration), self.recipient));
        }
        atoms.extend(steps.map(|step| Effect::Instruction(step(duration), again.clone())));
        match atoms.len() {
            1 => atoms.remove(0),
            _ => Effect::Sequence(atoms),
        }
    }
}

/// Layer 1 (CR 707.2): a copy effect.
///
/// `roles` says which object becomes the
/// copy and which supplies the values (the recipient copying a chosen
/// permanent, this object copying the recipient, and so on); `except` lists
/// what the copy does not take on (CR 707.9).
pub fn copy(recipient: EffectRecipient, roles: CopyRoles, except: Vec<CopyException>) -> ContinuousChange {
    ContinuousChange::new(recipient, move |duration| EffectPrimitive::Copy { roles, except, duration })
}

/// Layer 2 (CR 613.1b): "gain control of [recipient]".
pub fn gain_control_of(recipient: EffectRecipient) -> ContinuousChange {
    ContinuousChange::new(recipient, |duration| EffectPrimitive::GainControl { new_controller: PlayerRef::You, duration })
}

impl EffectRecipient {
    /// Layer 4 (CR 613.1d): "[object] is a [type] in addition to its other
    /// types", "becomes an artifact creature".
    pub fn becomes_types(self, change: TypeChange) -> ContinuousChange {
        ContinuousChange::new(self, move |duration| EffectPrimitive::ChangeType(change, duration))
    }

    /// Layer 5 (CR 613.1e): "[object] becomes [colors]", which replaces its
    /// colors.
    pub fn becomes_color(self, colors: impl IntoIterator<Item = Color>) -> ContinuousChange {
        let colors = colors.into_iter().collect();
        ContinuousChange::new(self, move |duration| EffectPrimitive::ChangeColor(ColorChange::Set(colors), duration))
    }

    /// Layer 5 (CR 613.1e): "[object] is [color] in addition to its other
    /// colors".
    pub fn is_also_color(self, color: Color) -> ContinuousChange {
        ContinuousChange::new(self, move |duration| EffectPrimitive::ChangeColor(ColorChange::Add(color), duration))
    }

    /// Layer 5 (CR 613.1e, 105.2c): "[object] becomes colorless".
    pub fn becomes_colorless(self) -> ContinuousChange {
        ContinuousChange::new(self, |duration| EffectPrimitive::ChangeColor(ColorChange::RemoveAll, duration))
    }

    /// Layer 6 (CR 613.1f): "[object] gains [keyword]", "has [keyword]", for
    /// a keyword held as a flag; any other ability is [`Self::gains_ability`].
    pub fn gains_keyword(self, keyword: FlagKeyword) -> ContinuousChange {
        ContinuousChange::new(self, move |duration| EffectPrimitive::GrantFlagKeyword(keyword, duration))
    }

    /// Layer 6 (CR 613.1f): "[object] gains '[ability]'", "has '[ability]'".
    pub fn gains_ability(self, ability: AbilityDef) -> ContinuousChange {
        let ability = std::sync::Arc::new(ability);
        ContinuousChange::new(self, move |duration| EffectPrimitive::GrantAbility(ability, duration))
    }

    /// Layer 6 (CR 613.1f): "[object] loses all abilities".
    pub fn loses_all_abilities(self) -> ContinuousChange {
        ContinuousChange::new(self, EffectPrimitive::LoseAllAbilities)
    }

    /// Layer 7b (CR 613.4b): "[object] has base power and toughness [p]/[t]".
    pub fn has_base_power_and_toughness(self, power: impl Into<AmountExpr>, toughness: impl Into<AmountExpr>) -> ContinuousChange {
        let (power, toughness) = (power.into(), toughness.into());
        ContinuousChange::new(self, move |duration| EffectPrimitive::SetPowerToughness(power, toughness, duration))
    }

    /// Layer 7c (CR 613.4c): "[object] gets +[p]/+[t]".
    pub fn gets(self, power: impl Into<AmountExpr>, toughness: impl Into<AmountExpr>) -> ContinuousChange {
        let (power, toughness) = (power.into(), toughness.into());
        ContinuousChange::new(self, move |duration| EffectPrimitive::ModifyPowerToughness(power, toughness, duration))
    }
}

/// Layer 7d (CR 613.4d): "switch [recipient's] power and toughness".
pub fn switch_power_and_toughness(recipient: EffectRecipient) -> ContinuousChange {
    ContinuousChange::new(recipient, EffectPrimitive::SwitchPowerToughness)
}

// ---------------------------------------------------------------------------
// What a resolution creates that changes no object
// ---------------------------------------------------------------------------

/// A replacement effect or a "can't" a resolution creates (CR 614.1,
/// 101.2), awaiting its duration (CR 611.2a).
///
/// It is CR 611.1's continuous effect that affects players or the rules of
/// the game, where a
/// [`ContinuousChange`] changes an object's characteristics or control. One
/// about an object, as Plague Spores' "They can't be regenerated", changes
/// what may happen to it, not it, so nothing chains to it, and a static
/// ability, whose effects last while it does, never writes one.
#[must_use = "a rule change lasts as long as its text says: end it with its duration"]
pub struct ContinuousRuleChange(ContinuousChange);

impl ContinuousRuleChange {
    /// "This turn", "until end of turn" (CR 514.2).
    pub fn until_end_of_turn(self) -> Effect {
        self.0.lasting(Duration::UntilEndOfTurn)
    }

    /// No duration printed: CR 611.2a's "until the end of the game".
    pub fn until_end_of_game(self) -> Effect {
        self.0.lasting(Duration::Indefinite)
    }
}

/// A replacement or prevention effect a resolution creates (CR 614.1,
/// 615.1), applying to what its def names: "prevent all combat damage that
/// would be dealt this turn".
pub fn create_replacement(def: ReplacementDef) -> ContinuousRuleChange {
    create_replacement_for(EffectRecipient::NoneNamed, def)
}

/// [`create_replacement`] with a recipient: a target or a filter, which the
/// resolution writes into the def's objects ("prevent the next 3 damage
/// that would be dealt to any target this turn").
///
/// A def that names its own
/// players is complete as authored, and is `create_replacement`'s.
pub fn create_replacement_for(recipient: EffectRecipient, def: ReplacementDef) -> ContinuousRuleChange {
    let def = Box::new(def);
    ContinuousRuleChange(ContinuousChange::new(recipient, move |duration| EffectPrimitive::CreateReplacement(def, duration, PatternFill::Authored)))
}

/// [`create_replacement`] for "a source of your choice" (CR 609.7a): the
/// source is chosen as the effect is created and written into the def.
pub fn create_replacement_from_a_chosen_source(def: ReplacementDef) -> ContinuousRuleChange {
    let def = Box::new(def);
    ContinuousRuleChange(ContinuousChange::new(EffectRecipient::NoneNamed, move |duration| EffectPrimitive::CreateReplacement(def, duration, PatternFill::ChosenDamageSource)))
}

/// "Prevent the next `n` damage that would be dealt to … this turn" — the def
/// every card that counts the damage it prevents shares.
///
/// [`AmountRewrite::PreventRemaining`] reads the count off
/// `Uses::NextDamage(n)`, so the number is written once; the object set is the
/// empty `Fixed` the resolution fills with its target — or, for Samite
/// Censer-Bearer, with each creature its filter finds — and the duration is the
/// card's "this turn", authored here because a duration the text did not state
/// would last the game (CR 611.2a).
pub fn prevent_the_next_n_damage_this_turn(recipient: EffectRecipient, n: u64) -> Effect {
    create_replacement_for(
        recipient,
        ReplacementDef::new(
            EventPattern::DealDamage { source: None, combat: None },
            ObjectSet::NO_OBJECTS,
            Rewrite::Amount(AmountRewrite::PreventRemaining),
        )
        .next_damage(n),
    )
    .until_end_of_turn()
}

/// "[What] can't happen" from a resolution (CR 101.2, 614.17), complete as
/// authored: "players can't gain life this turn".
pub fn cant(what: Restriction) -> ContinuousRuleChange {
    cant_for(EffectRecipient::NoneNamed, what)
}

/// [`cant`] with a recipient: a target's or a filter's objects, which the
/// resolution writes into what can't happen ("target creature can't be
/// regenerated").
pub fn cant_for(recipient: EffectRecipient, what: Restriction) -> ContinuousRuleChange {
    let def = RestrictionDef::new(what);
    ContinuousRuleChange(ContinuousChange::new(recipient, move |duration| EffectPrimitive::Restrict(def, duration)))
}
