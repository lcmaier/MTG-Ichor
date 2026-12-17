use super::card_types::{CardType, CreatureType};
use super::colors::Color;
use super::ids::{ObjectId, ObjectRef, PlayerId};
use super::keywords::KeywordFlag;
use super::mana::{ManaAtom, ManaType};
use super::zones::{Zone, ZoneSet};
use crate::state::game_state::PhaseType;

// ---------------------------------------------------------------------------
// Supporting types
// ---------------------------------------------------------------------------

/// How numeric amounts are determined at resolution time (rule 608.2h)
#[derive(Debug, Clone, PartialEq)]
pub enum AmountExpr {
    /// A constant known at definition time
    Fixed(u64),
    /// X, chosen when the spell/ability is cast/activated (rule 107.3), or as
    /// it resolves when no cost has one: the amount a payment chose (107.3f).
    X,
    /// "equal to the number of [objects in the set]"
    CountOf(ObjectSet),
    /// "equal to the number of card **types** among [objects in the set]"
    /// — the Lhurgoyf family. Distinct from `CountOf`, which counts objects:
    /// ten artifact creatures in a graveyard are ten cards but two card types.
    CardTypesAmong(ObjectSet),
    /// "equal to that number plus N" — Tarmogoyf's toughness.
    Plus(Box<AmountExpr>, u64),
    /// "Equal to the amount of life you gained this turn" (Betor, Ancestor's
    /// Voice): a history count over a span of turns, read as a number.
    History(crate::types::history::HistorySpan, Box<crate::types::history::HistoryCount>),
    /// "equal to its mana value", where "it" is the object the continuous
    /// effect is being applied to — March of the Machines' "power and toughness
    /// each equal to its mana value".
    ///
    /// Read off the affected object's *effective* mana cost mid-layer-walk, not
    /// off `CardData`: a Layer 1 copy effect changes mana cost, and CR 202.3b
    /// makes an object with no mana cost mana value 0.
    ///
    /// Distinct from `TargetPower` and friends below, which are resolution-time
    /// and read the target of a spell. This one has meaning in a static context,
    /// which is what lets `compute.rs` evaluate it at every layer.
    AffectedManaValue,
    /// "equal to **this** creature's power" — the power of the object whose
    /// ability this is, not of anything the ability points at.
    ///
    /// Master Biomancer's "a number of additional +1/+1 counters on it equal to
    /// this creature's power". Distinct from [`Self::TargetPower`], which reads
    /// a resolved target, and from [`Self::AffectedManaValue`], which reads the
    /// object a continuous effect is being *applied to*: this one reads the
    /// source, which for a replacement effect is a permanent somewhere else on
    /// the board.
    ///
    /// **Whose board is the whole question, and only one evaluator answers it.**
    /// `replacement::evaluate_enter_amount` reads the CR 614.12 frame when the
    /// source is the entering permanent and the real battlefield otherwise
    /// (`replacement-architecture.md` §5b). The layer walk and the resolution
    /// evaluator both refuse it rather than guessing at a source they were not
    /// given.
    SourcePower,
    /// "A number of +1/+1 counters equal to the number of +1/+1 counters this
    /// had": the source's counters of a kind, where the ability expected it,
    /// or as it last existed once it has left (CR 113.7a). CR 122.8 and 122.9
    /// make what it puts new counters, never the old ones moved: a dies
    /// trigger's source and a source sacrificed to pay the cost both had
    /// theirs cease to exist as they left (CR 122.2). A resolution's question.
    SourceCounters(CounterType),
    /// "That many" on a triggered ability — the amount the matched records
    /// carry, summed over them (`triggers-architecture.md` §3.4): the damage
    /// dealt, the mana added. Read through the arm's `amount_of`, so an arm
    /// with no quantity refuses rather than answering 0.
    TriggeringAmount,
    /// "Its power" on a triggered ability: the power of the object that played
    /// the named part in its event (CR 608.2h), read off the record's frame
    /// when the event was its departure or it had left before the event, and
    /// live when it is still where the event left it
    /// (`triggers-architecture.md` §3.4, §6.3).
    TriggeringPower(crate::types::triggers::EventRole),
    /// "Its toughness", read the same way: Paladin of Atonement's "you gain
    /// life equal to its toughness" as it last existed on the battlefield.
    TriggeringToughness(crate::types::triggers::EventRole),
    /// "equal to that creature's power"
    TargetPower,
    /// "equal to that creature's toughness"
    TargetToughness,
    /// "Equal to the damage dealt this way": what the resolving spell or
    /// ability's own effect has dealt so far.
    DamageDealtThisWay,
    /// "Equal to the excess damage dealt this way" (CR 120.10): the part of
    /// that damage past lethal.
    ExcessDamageDealtThisWay,
    /// "Discard your hand, then draw that many cards": the cards the
    /// resolving spell or ability's own effect has discarded so far.
    DiscardedThisWay,
    /// CR 615.5's "that much" / "that many" — the amount the *replaced* event
    /// carried when a CR 615.5 rider was queued.
    ///
    /// Angel of Suffering's "prevent that damage and mill twice that many
    /// cards": "that many" is the damage that would have been dealt, read
    /// before the prevention emptied the event. Only a rider has one, so every
    /// other evaluator refuses it rather than reading a number off the board —
    /// there is none to read.
    ///
    /// Distinct from [`Self::DamageDealtThisWay`], which is a resolving spell's
    /// question about damage it dealt itself.
    ReplacedAmount,
    /// "twice that many" — a factor on another amount.
    ///
    /// [`Self::Plus`]'s multiplicative twin, and it arrives with the same kind
    /// of customer: Angel of Suffering is `Multiply(ReplacedAmount, 2)`. Not a
    /// general `Times(Box, Box)`, because nothing printed multiplies one
    /// computed amount by another.
    Multiply(Box<AmountExpr>, u64),
    /// "The amount of … unspent mana you have" of one type — Doubling Cube's
    /// "double the amount of each type of unspent mana you have", read off
    /// the activating player's pool when the ability resolves, restricted
    /// units included: CR 106.6 says a restriction "doesn't affect the mana's
    /// type", and the Cube's ruling counts {U}{U}{U} spendable only on
    /// artifact spells as three blue.
    ///
    /// **Its own arm, on this enum's own convention**: one arm per printed
    /// quantity, evaluated where it is read. Not a [`Self::CountOf`], because a
    /// [`Selector`] selects *objects* and mana is not one. A category rather
    /// than one card's: eight printed cards read unspent mana (Scryfall,
    /// 2026-09-15), five as an amount. Two axes wait for the cards that need
    /// them, each a compiler-forced field here and one arm at the evaluator:
    /// a **total across types** (Glissa Sunseeker) as an `Option<ManaType>`,
    /// and **another player's pool** (Drain Power, Pygmy Hippo) as a
    /// `PlayerRef`. Omnath, Locus of Mana reads the same quantity on the layer
    /// side, where `layers::compute` evaluates it and notes the read
    /// (`GatedWalkInput::ManaPools`).
    UnspentMana(crate::types::mana::ManaType),
    /// CR 615.5's "the amount of damage that was prevented" — how much the
    /// prevention effect that queued a CR 615.5 rider actually prevented.
    ///
    /// **A different number from [`Self::ReplacedAmount`], and CR 615.12 is
    /// what tells them apart.** Reverse Damage gains "life equal to the damage
    /// prevented this way"; Angel of Suffering mills "twice that many", where
    /// "that many" is the damage that *would have been dealt*. Under damage
    /// that can't be prevented both riders run (615.12), Angel still mills
    /// and Reverse Damage gains 0 — so the rider carries both numbers and each
    /// leaf reads its own. A 0 here makes the rider's `GainLife` or
    /// `DealDamage` a `never_happens` non-event (CR 614.7a, 119.10), which is
    /// why "if damage is prevented this way" needs no `Effect::Conditional`.
    ///
    /// Only a rider has one; every other evaluator refuses it.
    DamagePrevented,
    /// CR 103.4's starting life total — "your life total becomes equal to
    /// your starting life total" (Exquisite Archangel). A leaf rather than a
    /// `Fixed(20)` because v1 is Commander, where it is 40, and the number is
    /// the game's (`GameState::starting_life`) and not the card's.
    StartingLifeTotal,
    /// "Equal to the sacrificed creature's power": a value of one object,
    /// which object by the word the text uses for it. Only
    /// [`Antecedent::PaidWith`] is read here yet: the seven variants above that
    /// name one object and one value fold into this at
    /// `resolution-recipients-and-amounts`.
    ValueOf(Antecedent, ObjectValue),
    /// "The chosen number", "that many": the one answer of the last choose
    /// step of the kind in this resolution ([`Primitive::ChooseValue`]). A
    /// resolution's alone.
    TheChosen(ChoiceKind),
    /// "Loses that much life" after "each player with the highest number":
    /// the highest of the numbers chosen this way. A resolution's alone.
    HighestNumberChosen,
    /// "For each strength vote", "the number of truth votes": how many of
    /// the answers chosen this way the filter keeps. A resolution's alone.
    CountOfAnswers(AnswerFilter),
}

/// What kind of thing a choice made as an effect resolves chose, and nothing
/// else, for any number of choices of it: how a later step of the same spell
/// or ability finds it (CR 608.2d). A second choice of one kind is told from
/// the first by when it was made (`state::kept_choices`), never by a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChoiceKind {
    Color,
    CreatureType,
    CardType,
    Number,
    Player,
    Objects,
    /// A word with no rules meaning, one of the few its card prints.
    Word,
    /// Objects separated into piles (CR 700.3): which pile each is in.
    PileSeparation,
    /// The piles chosen of those a separation made, one or more, kept as
    /// their objects together.
    Pile,
}

/// What a choose step asks for ([`Primitive::ChooseValue`]).
#[derive(Debug, Clone, PartialEq)]
pub enum ValueChoice {
    /// "Choose a color": one of the five (CR 105.4).
    Color,
    /// "Choose a creature type": one of the rule's list (CR 205.3m).
    CreatureType,
    /// "Choose a card type" (CR 205.2a), or one of the few a card prints:
    /// "choose artifact or enchantment".
    CardType(Option<Vec<CardType>>),
    /// "Choose a number between 0 and 10": from `least` through `most`.
    /// "Choose a number", with none printed: from `least` up, with no most
    /// (CR 107.1b: no number below zero, and nothing above).
    Number { least: u64, most: Option<u64> },
    /// "Choose a player", "choose an opponent": one of `among` still in the
    /// game, read against the controller (CR 109.5). "Choose a second
    /// player" sets [`Primitive::ChooseValue`]'s `excludes_previous_choices`.
    Player { among: PlayerSet },
    /// "Choose up to one creature", "choose a creature you control": among
    /// what the filter matches as the step runs, by the count. No target, so
    /// hexproof and shroud do not stop it (CR 115.10a). A `Divided` count
    /// also splits its amount among what is chosen, at least one each (CR
    /// 608.2d). "With total power 4 or less" is `total`.
    Objects { among: SelectionFilter, count: TargetCount, total: Option<PickTotal> },
    /// "Chooses silence or snitch", "friend or foe": one of the words the
    /// card prints, each with no rules meaning. The engine never reads what
    /// a word says; it compares one with another, as a later step's
    /// filter does ([`AnswerFilter::Word`]).
    Word(&'static [&'static str]),
    /// "Separate all creatures target player controls into two piles" (CR
    /// 700.3): every permanent `among` describes as the step runs, each put
    /// into exactly one of `how_many_piles` piles (700.3a), any pile possibly
    /// empty (700.3d). Asked as the objects for each pile but the last, which
    /// holds the rest. Separating moves nothing (700.3c), and no object is a
    /// target.
    PileSeparation { among: SelectionFilter, how_many_piles: u32 },
    /// "The pile of that player's choice", "for each opponent, you choose
    /// one of their piles": `how_many` of the piles of the latest separation
    /// made for the player the answer is for, or of the one separation made,
    /// asked a pile at a time. Each pile is offered by its objects, never by
    /// its place. Kept as one answer, the chosen piles' objects together.
    Pile { how_many: u32 },
}

/// "With total power 4 or less": what the numbers of a choose step's objects
/// must add up to. The legal answers are sets and no object is legal alone:
/// a 3/3 is an answer by itself and is not one beside a 2/2, and a creature
/// with negative power makes room for another (CR 107.1b), so no count says
/// it.
#[derive(Debug, Clone, PartialEq)]
pub struct PickTotal {
    pub of: ObjectValue,
    pub is: ValueIs,
}

impl ValueChoice {
    /// The kind of thing this question chooses.
    pub fn kind(&self) -> ChoiceKind {
        match self {
            ValueChoice::Color => ChoiceKind::Color,
            ValueChoice::CreatureType => ChoiceKind::CreatureType,
            ValueChoice::CardType(_) => ChoiceKind::CardType,
            ValueChoice::Number { .. } => ChoiceKind::Number,
            ValueChoice::Player { .. } => ChoiceKind::Player,
            ValueChoice::Objects { .. } => ChoiceKind::Objects,
            ValueChoice::Word(_) => ChoiceKind::Word,
            ValueChoice::PileSeparation { .. } => ChoiceKind::PileSeparation,
            ValueChoice::Pile { .. } => ChoiceKind::Pile,
        }
    }
}

/// Who makes a choose step's choice, and over which players: one answer, or
/// an answer for each player of a group, asked in turn order.
#[derive(Debug, Clone, PartialEq)]
pub struct ChosenHow {
    /// `None` for one answer: "choose a color", "target opponent chooses a
    /// number".
    pub in_turn_order: Option<PlayersInTurnOrder>,
    pub answered_by: AnsweredBy,
}

/// The players a choose step asks, one after another in turn order: "each
/// player chooses" from the active player (CR 101.4, 608.2e), or "starting
/// with you, each player chooses" from the player it names (CR 701.38a).
/// Only those of the group still in the game are asked, each knowing the
/// answers before theirs (CR 101.4b), and a group without the player it
/// starts with begins with the next player after them who is in it.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayersInTurnOrder {
    pub players: PlayerGroup,
    pub starting_with: TurnOrderStart,
    /// "Each player votes" (CR 701.38): each answer is a vote, asked as
    /// one, and only a vote is "voting" to a card that reads it (701.38c).
    pub is_a_vote: bool,
}

/// The player [`PlayersInTurnOrder`] asks first, the rest following in turn
/// order (CR 701.38a): not CR 103.1's starting player, who takes the game's
/// first turn.
#[derive(Debug, Clone, PartialEq)]
pub enum TurnOrderStart {
    /// "Each player chooses", with no player named: the active player
    /// (CR 101.4, 608.2e).
    ActivePlayer,
    /// "Starting with you": the one player this recipient names, as the
    /// step runs.
    Named(EffectRecipient),
}

/// Who answers a choose step's question.
#[derive(Debug, Clone, PartialEq)]
pub enum AnsweredBy {
    /// The player this recipient names: `Controller` for "choose", a target
    /// player for "target opponent chooses". With players in turn order,
    /// that player answers once for each of them ("for each player, choose
    /// friend or foe"), and each answer is for the player reached.
    Player(EffectRecipient),
    /// "Each player chooses": each player in turn order answers for
    /// themselves. Only with players in turn order.
    EachPlayerForThemselves,
    /// "At random": drawn from the game's seeded rng, and nobody is asked.
    AtRandom,
}

impl ChosenHow {
    /// "At random", for one answer: one draw.
    pub fn at_random() -> ChosenHow {
        ChosenHow { in_turn_order: None, answered_by: AnsweredBy::AtRandom }
    }
}

/// A choose word takes who chooses where every verb takes its recipient:
/// `you()` or a target player for one answer, and `each_player()` or
/// `each_opponent()` for an answer from each of them.
impl From<EffectRecipient> for ChosenHow {
    fn from(chooser: EffectRecipient) -> Self {
        match chooser {
            EffectRecipient::EachOf(players) => PlayersInTurnOrder { players, starting_with: TurnOrderStart::ActivePlayer, is_a_vote: false }.into(),
            one => ChosenHow { in_turn_order: None, answered_by: AnsweredBy::Player(one) },
        }
    }
}

/// Players in turn order where a choose step's chooser goes: each of them
/// answers for themselves.
impl From<PlayersInTurnOrder> for ChosenHow {
    fn from(players: PlayersInTurnOrder) -> Self {
        ChosenHow { in_turn_order: Some(players), answered_by: AnsweredBy::EachPlayerForThemselves }
    }
}

/// What one choose step did as its object resolved (CR 608.2d): an answer
/// for each player it asked, in the order they answered (CR 101.4). Asking
/// players in turn order, the step opens it empty before its first
/// question, so its later questions read the answers so far; one chooser
/// gives one answer.
#[derive(Debug, Clone, PartialEq)]
pub struct KeptChoice {
    pub kind: ChoiceKind,
    /// `None`: the step ran and its choice was never made (CR 608.2b). A
    /// step that asked nobody in turn order, and objects with none to choose
    /// among, are answers that chose nothing.
    pub answers: Option<Vec<ChoiceAnswer>>,
}

/// One answer and the player it is for, as its question's `choosing_for_player`
/// named them: the player asked in turn order, or the one chooser. `None`
/// for a draw at random that is for nobody.
#[derive(Debug, Clone, PartialEq)]
pub struct ChoiceAnswer {
    pub choosing_for_player: Option<PlayerId>,
    pub value: ChosenValue,
}

/// What a choose step chose: the answer to a [`ValueChoice`], arm for arm.
#[derive(Debug, Clone, PartialEq)]
pub enum ChosenValue {
    Color(Color),
    CreatureType(CreatureType),
    CardType(CardType),
    Number(u64),
    Player(PlayerId),
    /// The objects, each as the existence chosen (CR 400.7): a choice of
    /// objects, or the pile chosen, its objects as they were separated.
    Objects(Vec<ObjectRef>),
    /// The objects an amount was divided among, each with its share.
    Divided(Vec<(ObjectRef, u64)>),
    Word(&'static str),
    /// The piles, each its objects as the existences separated (CR 400.7).
    PileSeparation(Vec<Vec<ObjectRef>>),
}

/// Keeps the answers chosen this way that a later step's words single out:
/// a printed word ("each opponent who chose silence"), or the highest
/// number ("each player with the highest number"). What the step does with
/// them is its own: the players who gave them ([`PlayerGroup`]), or whether
/// every player of a group gave one ([`Condition::EachPlayerChose`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnswerFilter {
    /// An answer that is this word.
    Word(&'static str),
    /// A number no other number chosen this way is greater than.
    HighestNumber,
    /// "With the most votes or tied for most votes": an answer of this kind
    /// given at least as often as every other answer of it, so each answer
    /// tied for most is kept.
    MostChosen(ChoiceKind),
}

impl AnswerFilter {
    /// The kind of choice whose answers the filter is applied to.
    pub fn kind(self) -> ChoiceKind {
        match self {
            AnswerFilter::Word(_) => ChoiceKind::Word,
            AnswerFilter::HighestNumber => ChoiceKind::Number,
            AnswerFilter::MostChosen(kind) => kind,
        }
    }
}

/// Which number [`AmountExpr::ValueOf`] and [`ObjectFilter::WithValue`] read
/// off an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectValue {
    Power,
    Toughness,
}

/// How [`ObjectFilter::WithValue`] compares its number, and with what.
#[derive(Debug, Clone, PartialEq)]
pub enum ValueIs {
    /// "3 or greater", "greater than or equal to".
    AtLeast(AmountExpr),
    /// "2 or less".
    AtMost(AmountExpr),
    /// "Equal to".
    Exactly(AmountExpr),
    /// "Less than", "lesser": mentor's (CR 702.134a).
    LessThan(AmountExpr),
}

impl ValueIs {
    /// What the number is compared with.
    pub(crate) fn amount(&self) -> &AmountExpr {
        match self {
            ValueIs::AtLeast(amount) | ValueIs::AtMost(amount) | ValueIs::Exactly(amount) | ValueIs::LessThan(amount) => amount,
        }
    }

    /// The same comparison with `amount` in place of what it named.
    pub(crate) fn with_amount(&self, amount: AmountExpr) -> ValueIs {
        match self {
            ValueIs::AtLeast(_) => ValueIs::AtLeast(amount),
            ValueIs::AtMost(_) => ValueIs::AtMost(amount),
            ValueIs::Exactly(_) => ValueIs::Exactly(amount),
            ValueIs::LessThan(_) => ValueIs::LessThan(amount),
        }
    }

    /// Whether `value` stands to `amount`, once read, as the comparison says.
    /// A power can be negative (CR 208.3), an amount cannot (CR 107.1b).
    pub(crate) fn satisfied_by(&self, value: i64, amount: u64) -> bool {
        let amount = i64::try_from(amount).unwrap_or(i64::MAX);
        match self {
            ValueIs::AtLeast(_) => value >= amount,
            ValueIs::AtMost(_) => value <= amount,
            ValueIs::Exactly(_) => value == amount,
            ValueIs::LessThan(_) => value < amount,
        }
    }
}

/// Reference to a player in an effect context
#[derive(Debug, Clone, PartialEq)]
pub enum PlayerRef {
    /// The controller of the spell/ability
    You,
    /// A targeted or otherwise identified opponent
    Opponent,
    /// Owner of the source object
    Owner,
    /// A specific player
    Player(PlayerId),
    /// "Defending player" for the attacking creature the text names (CR
    /// 508.5, 802.2a): its source ("an ability of an attacking creature"), or
    /// a trigger's attacker. The player it is attacking, or the controller of
    /// the planeswalker it is attacking.
    DefendingPlayer(Antecedent),
    /// "Defending player" where no creature settles which (CR 802.2a's last
    /// sentence): any of the attacking player's opponents during combat (CR
    /// 506.2, 802.2), for one target's filter or an activation's restriction,
    /// where what the controller picks is the choice. Nobody outside combat.
    AnyDefendingPlayer,
    /// The player a resolving instruction's recipient names, an object naming
    /// its controller now (CR 108.4, a spell's included): Mana Leak's "its
    /// controller" is the target spell's (`SameInstanceAs`), ward's "that
    /// player" a trigger's player (`TriggeringPlayer`, CR 702.21a). Read as the
    /// instruction applies, and only by a resolution, which writes the player
    /// into a filter before it reads one: Do or Die's "creatures target player
    /// controls".
    NamedBy(Box<EffectRecipient>),
    /// "Any player may", "unless any player pays" (CR 118.12a): each player in
    /// the game, asked in APNAP order (CR 101.4) until one does. Read only as
    /// the chooser of an `Effect::Optional` whose effect is a payment; every
    /// other reader refuses it.
    AnyPlayer,
    /// A player the text names by pointing back at one: "they" in "each
    /// player chooses a creature they control". A resolution writes the
    /// player in before anything reads the filter, as it writes a chosen
    /// value in, so every other reader refuses it.
    Named(PlayerAntecedent),
}

/// A player word where a player is asked, a payer or the chooser of an
/// `Effect::Optional`, takes the recipient every verb takes: "you" is the
/// controller, and any other recipient names its player as the instruction
/// applies.
impl From<EffectRecipient> for PlayerRef {
    fn from(player: EffectRecipient) -> Self {
        match player {
            EffectRecipient::Controller => PlayerRef::You,
            other => PlayerRef::NamedBy(Box::new(other)),
        }
    }
}

/// Which player a [`PlayerRef::Named`] points back at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerAntecedent {
    /// "They" in what a choose step chooses among: the player the answer is
    /// for (its question's `choosing_for_player`), who is the player answering
    /// except where one player answers for each. Beside
    /// "you", the effect's controller: Council's Judgment has each player
    /// vote for "a nonland permanent you don't control".
    ChoosingFor,
}

/// CR 701.9b — who picks which card is discarded.
///
/// > 701.9b By default, effects that cause a player to discard a card allow the
/// > affected player to choose which card to discard. Some effects, however,
/// > require a random discard or allow another player to choose which card is
/// > discarded.
///
/// **Two arms for the rule's three shapes, and the third waits for its card.**
/// "Another player chooses" is Coercion's, which also needs the reveal §2.9
/// owns, and an arm no card can reach is worse than a missing one
/// (`replacement-architecture.md` §3.2a). Adding it is one variant and one
/// branch in the performer, with the player to ask as its payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscardChooser {
    /// 701.9b's default — the discarding player chooses. Mind Rot.
    Affected,
    /// "…at random". Hymn to Tourach. Drawn from `GameState::rng` and never
    /// from `rand::rng()`, so a seeded game replays (`CLAUDE.md`: randomness
    /// is owned, never ambient), and asked of no `DecisionProvider` at all,
    /// which is `ATOM-701.9b-001`'s own expected result.
    AtRandom,
}

/// A filter over an object's characteristics — type, subtype, supertype,
/// color, controller — plus the two object facts no layer reaches (`Token`,
/// `ByOwner`) and one relation to the filter's source (`NotSource`).
///
/// Named for what it matches: creature cards in a graveyard, cards in
/// libraries and spells on the stack, none of which is a permanent
/// (CR 110.1). The zone leaf `codebase-state.md`'s layers item 9 wants on
/// this type is still that item's.
#[derive(Debug, Clone, PartialEq)]
pub enum ObjectFilter {
    All,
    ByType(crate::types::card_types::CardType),
    BySubtype(crate::types::card_types::Subtype),
    BySupertype(crate::types::card_types::Supertype),
    ByColor(Color),
    ByController(PlayerRef),
    /// "With power 3 or greater", "with toughness 2 or less": a number read
    /// off the object, compared with another number. An object with no such
    /// number is neither side of it (CR 208.3). The table compares plain
    /// numbers, so an asker that can read amounts reads `is`'s first: a
    /// resolution does, as the instruction applies (CR 608.2h). Boxed, since
    /// an amount can count what a filter matches.
    WithValue { of: ObjectValue, is: Box<ValueIs> },
    /// "With a +1/+1 counter on it", "with three or more counters on it",
    /// "with no counters on it": how many counters of `kind` the object has,
    /// counting every kind when `kind` is `None` (CR 122.1). Read off the
    /// permanent, or off its last known information for a frame: a counter is
    /// no characteristic, and no layer writes one.
    WithCounters { kind: Option<CounterType>, count: crate::types::history::CountIs },
    /// CR 111.1 — the permanent is a token. "**Nontoken**" is `Not(Token)`.
    ///
    /// Its own leaf, and it earns its place
    /// on breadth rather than on one card: "nontoken" is a printed quality on
    /// hundreds of cards (Kalitas, Anointed Procession's mirror image, every
    /// "nontoken creature you control" anthem), and it is not derivable from
    /// any other leaf — `is_token` is a property of the *object*, not of its
    /// characteristics, so no combination of type, color or controller
    /// reaches it.
    ///
    /// It is a leaf rather than a `Not`-only helper because `Not` already
    /// composes; adding `Nontoken` as well would give one quality two spellings.
    Token,
    /// "Creatures that attacked this turn" (Relentless Assault), "each
    /// creature that blocked or was blocked this turn" (Heat Stroke): what the
    /// object did this turn, read off the combat's history, or off the
    /// permanent for its entry. A creature that left and came back is a new
    /// object that did nothing (CR 400.7). Like `Token`, a fact about the
    /// object that no layer touches.
    ThisTurn(crate::types::history::ObjectFact),
    /// "If this creature attacked or blocked this combat" (Clockwork Beast):
    /// the same, in the turn's latest combat only, which CR 500.8's
    /// additional combats make a different question. Never `Entered`.
    ThisCombat(crate::types::history::ObjectFact),
    /// CR 108.3 — the player who started the game with the card in their deck.
    ///
    /// **Not `ByController` with extra steps.** A card put into a graveyard goes
    /// to its *owner's* graveyard (CR 400.3), so every card whose text says
    /// "an opponent's graveyard" is asking this question and not the control
    /// question. The two answers diverge whenever control has moved, which the
    /// registered pool can already reach: Act of Treason steals a creature, it
    /// dies, and it goes to the graveyard of the player who owns it.
    ///
    /// Read off the `GameObject` rather than the layer frame, for the reason
    /// `Token` gives — ownership is not a characteristic, so no layer can
    /// change the answer and there is nothing on `chars` to consult.
    ByOwner(PlayerRef),
    /// "Each **other** ..." — every permanent but the effect's own source.
    ///
    /// Opalescence's "each other non-Aura enchantment", and the word on
    /// Mirrorweave's shape that `CopyRoles::exclude_donor` carries as a
    /// field; here it is a leaf because it composes with the rest of the
    /// filter. Identity is not a characteristic, so it is answered from the
    /// object id and no layer can change it. Meaningful only where the filter
    /// has a source — a static ability's affected set, a CDA's count — and
    /// the selection-side matcher refuses it rather than guessing one.
    ///
    /// **The source is the object that *has* the ability, never the one that
    /// granted it** (CR 113.7 — "the object whose ability triggered"). A
    /// granted or copied "another creature" is other than its *carrier*: the
    /// trigger matcher answers this leaf against the candidate it is asking
    /// about (`dispatch::subject_matches` passes `candidate.id`), so a Layer 6
    /// grant of Soul Warden's ability excludes the creature that has it and
    /// never the object that granted it.
    NotSource,
    And(Box<ObjectFilter>, Box<ObjectFilter>),
    /// Added for Root Maze, "Artifacts and lands enter tapped" — English "and"
    /// over two type leaves is set *union*, which is this node.
    ///
    /// Derivable as `Not(And(Not(a), Not(b)))` and deliberately not written
    /// that way: a card definition is read by whoever is checking it against
    /// the oracle text, and De Morgan's law is not something a reader should
    /// have to undo to see that a filter is right.
    Or(Box<ObjectFilter>, Box<ObjectFilter>),
    Not(Box<ObjectFilter>),
    /// "Of the chosen color", "of that type", "one of the chosen creatures":
    /// the one answer of the last choose step of the kind in this resolution
    /// ([`Primitive::ChooseValue`]). A resolution writes the kept value in
    /// just before it matches the filter, so the table never answers this
    /// leaf, and refuses it.
    TheChosen(ChoiceKind),
    /// "Of a type chosen this way", "chosen this way": any answer of the
    /// choose steps of the kind since the last one that did not exclude
    /// previous choices, read as
    /// [`Self::TheChosen`] is.
    ChosenThisWay(ChoiceKind),
    /// "Each permanent with the most votes": an object that is one of the
    /// answers the filter keeps, each found while it is still the object
    /// chosen (CR 400.7). The filter keeps answers of objects only.
    AnsweredObject(AnswerFilter),
    /// One of these objects, each the existence named (CR 400.7): what
    /// [`Self::TheChosen`] becomes for a choice of objects, so "destroy the
    /// rest" is its `Not`. Identity, which no layer changes.
    OneOf(Vec<ObjectRef>),
}

impl ObjectFilter {
    /// "Creature you control", "black nontoken": what both filters
    /// describe. A chain nests to the left, `a.and(b).and(c)` being
    /// `And(And(a, b), c)`.
    pub fn and(self, other: impl Into<ObjectFilter>) -> ObjectFilter {
        ObjectFilter::And(Box::new(self), Box::new(other.into()))
    }

    /// "Artifact or creature", and Root Maze's "artifacts and lands": what
    /// either filter describes.
    pub fn or(self, other: impl Into<ObjectFilter>) -> ObjectFilter {
        ObjectFilter::Or(Box::new(self), Box::new(other.into()))
    }

    /// "Each creature other than the chosen one", "the rest": what this
    /// filter describes that `excluded` does not.
    pub fn other_than(self, excluded: impl Into<ObjectFilter>) -> ObjectFilter {
        ObjectFilter::And(Box::new(self), Box::new(ObjectFilter::Not(Box::new(excluded.into()))))
    }

    /// Whether the filter holds a word only a resolution reads: a name a
    /// choose step kept, an amount still to be read, or a player the text
    /// points back at. One that holds none is asked as written.
    pub(crate) fn holds_a_resolutions_word(&self) -> bool {
        match self {
            ObjectFilter::TheChosen(_) | ObjectFilter::ChosenThisWay(_) | ObjectFilter::AnsweredObject(_) => true,
            ObjectFilter::WithValue { is, .. } => !matches!(is.amount(), AmountExpr::Fixed(_)),
            ObjectFilter::ByController(who) | ObjectFilter::ByOwner(who) => matches!(who, PlayerRef::Named(_) | PlayerRef::NamedBy(_)),
            ObjectFilter::And(a, b) | ObjectFilter::Or(a, b) => a.holds_a_resolutions_word() || b.holds_a_resolutions_word(),
            ObjectFilter::Not(inner) => inner.holds_a_resolutions_word(),
            ObjectFilter::All
            | ObjectFilter::ByType(_)
            | ObjectFilter::BySubtype(_)
            | ObjectFilter::BySupertype(_)
            | ObjectFilter::ByColor(_)
            | ObjectFilter::WithCounters { .. }
            | ObjectFilter::Token
            | ObjectFilter::ThisTurn(_)
            | ObjectFilter::ThisCombat(_)
            | ObjectFilter::NotSource
            | ObjectFilter::OneOf(_) => false,
        }
    }
}

/// Selects which objects an effect applies to — read by the layer walk, the
/// restriction sweep and the replacement pipeline, which is why the name is
/// the set's contents rather than any one reader's verb.
#[derive(Debug, Clone, PartialEq)]
pub enum ObjectSet {
    /// The source permanent itself ("this creature has flying").
    SourceOnly,
    /// A data-driven filter ("creatures you control").
    ///
    /// **The filter is stored unresolved.** `ObjectFilter::ByController`
    /// carries a `PlayerRef`, and `compute::object_matches_filter` resolves it
    /// during the layer walk against the source's *effective* controller:
    /// CR 109.5 makes a static ability's "you" the **current** controller of the
    /// object it's on, so a snapshot taken when the source entered is wrong the
    /// moment control of the source changes.
    ///
    /// **`zones` is which zones the filter reaches**, and it is read at a
    /// different time from `filter`: `Board::seed` asks it once per pass to
    /// decide the working set, before any layer runs, while `filter` is asked
    /// per layer per candidate. That is why it is a field here and not a leaf
    /// inside [`ObjectFilter`] — reach must be readable syntactically for the
    /// fast path to be sound, which a `Not` inside a filter tree makes
    /// impossible (`layers-architecture.md` §13c decision 3).
    ///
    /// Build with [`ObjectSet::filter`] for the battlefield (almost every row)
    /// or [`ObjectSet::filter_in`] for a row that reaches further.
    Filter { filter: ObjectFilter, zones: ZoneSet },
    /// A fixed set captured at effect creation time.
    /// Pump spells use this — the target is locked at resolution.
    Fixed(Vec<ObjectId>),
    /// Whatever the source is attached to *now* — CR 303.4m's "enchanted
    /// creature". Resolved during the walk off the source's `attached_to`,
    /// never captured, for the same reason `Filter` stores its `PlayerRef`
    /// unresolved: `register_static_effects` runs inside
    /// `perform_entry`, before the resolution attaches the Aura, so a
    /// snapshot would be empty for every Aura ever cast. An unattached source
    /// names nothing.
    Host,
}

impl ObjectSet {
    /// A set with no objects in it.
    ///
    /// Named rather than written as `Fixed(Vec::new())` at a call site, where
    /// an empty vector reads as an oversight rather than as a claim. Two kinds
    /// of effect mean it: a replacement effect that is about a **player** and
    /// no object (Angel of Suffering's "if damage would be dealt to you",
    /// paired with a [`PlayerSet`]), and a resolution whose targets have all
    /// left before the row was written.
    ///
    /// A constant and **not** an `ObjectSet::Nobody` variant: a new arm would
    /// have to be classified by all three of this type's readers — the layer
    /// walk, the restriction sweep and the replacement pipeline — where a
    /// spelling of an existing value costs them nothing.
    pub const NO_OBJECTS: ObjectSet = ObjectSet::Fixed(Vec::new());

    /// The objects a set that names them names, for `source`'s effect: the
    /// source, the fixed list, or what the source is attached to now (CR
    /// 303.4m), which an unattached source and anything not on the
    /// battlefield has nothing as. `None` for a filter, which names zones
    /// instead.
    pub fn named_objects(&self, game: &crate::state::game_state::GameState, source: ObjectId) -> Option<impl Iterator<Item = ObjectId> + '_> {
        let (one, fixed): (Option<ObjectId>, &[ObjectId]) = match self {
            ObjectSet::SourceOnly => (Some(source), &[]),
            ObjectSet::Fixed(ids) => (None, ids),
            ObjectSet::Host => (crate::oracle::board::host_of(game, source), &[]),
            ObjectSet::Filter { .. } => return None,
        };
        Some(one.into_iter().chain(fixed.iter().copied()))
    }

    /// A filter over the battlefield — what "creatures you control" means, and
    /// what every row meant before the zone field existed.
    ///
    /// Named rather than written as a struct literal at ~60 call sites: the
    /// battlefield is the overwhelming default, and a constructor that says so
    /// keeps [`ObjectSet::filter_in`] visibly exceptional at the handful of
    /// sites that reach another zone. **`battlefield_filter` and not `filter`**
    /// (owner review, 2026-09-14): a bare `filter` reads as "the filter case"
    /// rather than as one of two, which is the reading that would let a
    /// zone-reaching row be written battlefield-scoped by accident.
    pub fn battlefield_filter(filter: ObjectFilter) -> ObjectSet {
        ObjectSet::Filter { filter, zones: ZoneSet::BATTLEFIELD }
    }

    /// A filter that reaches beyond the battlefield — Yixlid Jailer's "cards in
    /// graveyards", Mycosynth Lattice's "all cards that aren't on the
    /// battlefield".
    ///
    /// The zones are named positively and cannot be a complement; see
    /// [`ZoneSet`].
    pub fn filter_in(filter: ObjectFilter, zones: ZoneSet) -> ObjectSet {
        ObjectSet::Filter { filter, zones }
    }

    /// The cards in `whose` hand, every one its owner's (CR 400.3).
    pub fn hand(whose: PlayerRef) -> ObjectSet {
        ObjectSet::Filter { filter: ObjectFilter::ByOwner(whose), zones: ZoneSet::HAND }
    }

    /// Whose whole hand this is, when it is [`Self::hand`]'s set: a hand any
    /// player may count, by its size and reading no card (CR 402.3).
    pub fn whose_hand(&self) -> Option<&PlayerRef> {
        match self {
            ObjectSet::Filter { filter: ObjectFilter::ByOwner(whose), zones } if *zones == ZoneSet::HAND => Some(whose),
            ObjectSet::Filter { .. } | ObjectSet::SourceOnly | ObjectSet::Fixed(_) | ObjectSet::Host => None,
        }
    }

    /// Which zones this set can name an object in — the union `Board::seed`
    /// and `RegistryScopeSummary` read.
    ///
    /// **Only `Filter` can answer from its own shape.** `Fixed` names objects
    /// directly and they are members wherever they are (`Board::seed` adds
    /// them unconditionally, and has since before this field existed);
    /// `SourceOnly` and `Host` name a permanent. So the other three report
    /// `EMPTY` — they add no *zone* to sweep, which is a different statement
    /// from adding no members.
    pub fn reachable_zones(&self) -> ZoneSet {
        match self {
            ObjectSet::Filter { zones, .. } => *zones,
            ObjectSet::SourceOnly | ObjectSet::Fixed(_) | ObjectSet::Host => ZoneSet::EMPTY,
        }
    }

    /// CR 400.7 — does this set refer to `object` by identity? Only a `Fixed`
    /// set does, captured as its effect began (CR 611.2c); the other three
    /// arms read the board each time they are asked, so a move leaves nothing
    /// of theirs behind.
    pub fn refers_to(&self, object: ObjectId) -> bool {
        matches!(self, ObjectSet::Fixed(ids) if ids.contains(&object))
    }

    /// CR 400.7 — stop referring to `object`, which has become a new object.
    /// Returns whether the set is still about any object, which only a
    /// `Fixed` set left empty is not.
    pub fn remove_reference_to(&mut self, object: ObjectId) -> bool {
        match self {
            ObjectSet::Fixed(ids) => {
                ids.retain(|&id| id != object);
                !ids.is_empty()
            }
            ObjectSet::SourceOnly | ObjectSet::Filter { .. } | ObjectSet::Host => true,
        }
    }
}

/// Which **players** a replacement or prevention effect applies to — CR 614.1's
/// "whatever they're affecting", for the half [`ObjectSet`] cannot name.
///
/// **A second field on `ReplacementDef`, not an `ObjectSet` variant.** That
/// type has three readers — the layer walk's `row_affected`, the restriction
/// sweep and the replacement pipeline — and a `Player` arm would be a variant
/// two of the three must reject at every match. The two sets union: an event
/// about an object asks `ObjectSet`, an event about a player asks this one.
/// The damage family is what makes it necessary — Furnace of Rath's "a
/// permanent **or player**", Circle of Protection's "damage that would be
/// dealt to **you**" (23 printed, 2026-09-08), Fog's "all combat damage"
/// (`replacement-architecture.md` §9, RD's decision 0).
///
/// Resolved against the instance's controller exactly as
/// [`ObjectFilter::ByController`]'s [`PlayerRef`] is (CR 109.5): "you" is the
/// source's *current* controller, never a snapshot taken when it entered.
#[derive(Debug, Clone, PartialEq)]
pub enum PlayerSet {
    /// No player at all — every object-scoped effect, and the default.
    Nobody,
    /// The effect's controller (CR 109.5).
    You,
    /// Everyone else. CR 102.1's "opponent" is every other player: this engine
    /// has no teams (CR 102.3), so "not you" is the whole answer and stays it
    /// until it does.
    Opponents,
    /// Every player, including the controller — Furnace of Rath, Fog.
    Everyone,
    /// A set captured when the effect was created, the way
    /// [`ObjectSet::Fixed`] captures objects: a resolution filling in the
    /// player it targeted, or an empty set for a static ability that scopes by
    /// [`Self::You`] and names no object.
    Fixed(Vec<PlayerId>),
}

impl PlayerSet {
    /// Is `player` in this set, for an effect controlled by `controller`?
    ///
    /// Needs no board: every arm is answerable from the two ids, which is what
    /// keeps this on the data type rather than in the pipeline.
    pub fn contains(&self, controller: PlayerId, player: PlayerId) -> bool {
        match self {
            PlayerSet::Nobody => false,
            PlayerSet::You => player == controller,
            PlayerSet::Opponents => player != controller,
            PlayerSet::Everyone => true,
            PlayerSet::Fixed(ids) => ids.contains(&player),
        }
    }

    /// Can this set contain a player at all? What keeps a row whose object
    /// half CR 400.7 emptied: "prevent all damage that would be dealt to you
    /// and target creature" still protects you once the creature is gone.
    pub fn can_contain_a_player(&self) -> bool {
        match self {
            PlayerSet::Nobody => false,
            PlayerSet::Fixed(ids) => !ids.is_empty(),
            PlayerSet::You | PlayerSet::Opponents | PlayerSet::Everyone => true,
        }
    }
}

/// What an effect is affecting — CR 614.1's "whatever they're affecting":
/// its objects and its players, unioned, neither half primary. A replacement
/// or prevention effect holds one and so does a "can't" (CR 614.17), and both
/// are asked the one membership question, `set_affects`.
///
/// Built from objects ([`Self::objects`]), players ([`Self::players`]) or
/// both: Furnace of Rath's "a permanent or player" is both, Angel of
/// Suffering's "you" players and no object.
#[derive(Debug, Clone, PartialEq)]
pub struct AffectedSet {
    pub objects: ObjectSet,
    pub players: PlayerSet,
}

impl AffectedSet {
    /// No object and no player: an effect a resolution creates, authored for
    /// the resolution's targets to fill in.
    pub const NOTHING: AffectedSet = AffectedSet { objects: ObjectSet::NO_OBJECTS, players: PlayerSet::Nobody };

    /// These objects and no player.
    pub fn objects(objects: ObjectSet) -> Self {
        AffectedSet { objects, players: PlayerSet::Nobody }
    }

    /// These players and no object.
    pub fn players(players: PlayerSet) -> Self {
        AffectedSet { objects: ObjectSet::NO_OBJECTS, players }
    }

    /// CR 400.7 — does it refer to `object` by identity? Only its object
    /// half can ([`ObjectSet::refers_to`]).
    pub fn refers_to(&self, object: ObjectId) -> bool {
        self.objects.refers_to(object)
    }

    /// CR 400.7 — stop referring to `object`, which has become a new object.
    /// Returns whether it still affects anything: an object, or a player.
    pub fn remove_reference_to(&mut self, object: ObjectId) -> bool {
        self.objects.remove_reference_to(object) || self.players.can_contain_a_player()
    }
}

impl From<ObjectSet> for AffectedSet {
    fn from(objects: ObjectSet) -> Self {
        AffectedSet::objects(objects)
    }
}

impl From<PlayerSet> for AffectedSet {
    fn from(players: PlayerSet) -> Self {
        AffectedSet::players(players)
    }
}

/// The players an instruction to several players names: those standing in
/// `relation` to "you", together with those the effect's context names. A
/// new printed phrase is a new `NamedPlayers` arm, not a new recipient:
/// Zurzoth's "you and those players" is `You` with the players its trigger
/// names.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerGroup {
    pub relation: PlayerSet,
    pub named: NamedPlayers,
    /// "Each opponent who chose silence", "each player with the highest
    /// number": only those of the group whose answer the filter keeps. A
    /// resolution's alone, which reads the group as it applies.
    pub answer_filter: Option<AnswerFilter>,
}

impl PlayerGroup {
    /// "Each player", "each opponent": the players `relation` names, and no
    /// others.
    pub fn set(relation: PlayerSet) -> Self {
        PlayerGroup { relation, named: NamedPlayers::Nobody, answer_filter: None }
    }

    /// "You and that player" (Alms Collector's rider): you, and the player
    /// whose event the rider replaced.
    pub fn you_and_that_player() -> Self {
        PlayerGroup { relation: PlayerSet::You, named: NamedPlayers::ReplacedEventsPlayer, answer_filter: None }
    }

    /// The players of `relation` whose answer `filter` keeps.
    pub fn who_chose(relation: PlayerSet, filter: AnswerFilter) -> Self {
        PlayerGroup { relation, named: NamedPlayers::Nobody, answer_filter: Some(filter) }
    }
}

/// Players an effect's context names, rather than their relation to "you".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamedPlayers {
    Nobody,
    /// "That player" in a CR 615.5 rider: the player whose event the rider
    /// replaced, read off the rider's one instance, where its resolution
    /// keeps the replaced event's subject.
    ReplacedEventsPlayer,
}

/// So an amount a card prints is written as the number: `you().draw_cards(2)`.
impl From<u64> for AmountExpr {
    fn from(n: u64) -> Self {
        AmountExpr::Fixed(n)
    }
}

/// Duration for continuous effects (rule 611)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Duration {
    /// "until end of turn"
    UntilEndOfTurn,
    /// "until your next turn"
    UntilYourNextTurn,
    /// As long as the source permanent is on the battlefield (static abilities)
    WhileSourceOnBattlefield,
    /// As long as the permanent is enchanted by the source
    WhileEnchanted,
    /// As long as the permanent is equipped by the source
    WhileEquipped,
    /// "For as long as you control [this]" (Dragonlord Silumgar): ends as
    /// the source leaves the battlefield or another player gains control of
    /// it, and regaining control does not begin it again (its ruling).
    WhileYouControlSource,
    /// Lasts until end of game (or until removed)
    Indefinite,
}

impl Duration {
    /// CR 611.2b — a "for as long as" duration tied to the object that made
    /// the effect: it ends as that object leaves the battlefield (or stops
    /// enchanting or equipping), wherever the effect is registered.
    pub fn ends_with_its_source(self) -> bool {
        match self {
            Duration::WhileSourceOnBattlefield
            | Duration::WhileEnchanted
            | Duration::WhileEquipped
            | Duration::WhileYouControlSource => true,
            Duration::UntilEndOfTurn | Duration::UntilYourNextTurn | Duration::Indefinite => false,
        }
    }

    /// CR 611.2b — a duration that also ends as its source changes hands
    /// away from the effect's controller.
    pub fn ends_with_control_of_its_source(self) -> bool {
        match self {
            Duration::WhileYouControlSource => true,
            Duration::WhileSourceOnBattlefield
            | Duration::WhileEnchanted
            | Duration::WhileEquipped
            | Duration::UntilEndOfTurn
            | Duration::UntilYourNextTurn
            | Duration::Indefinite => false,
        }
    }
}

/// A condition a card's text tests: a resolving effect's "if" (CR 608.2c),
/// a triggered ability's intervening "if" (CR 603.4), and a static
/// ability's "as long as" (CR 604.2).
///
/// For the last, a conditional static's effect exists exactly while its
/// condition holds, and
/// `engine::layers::condition::holds` is the evaluator that says so during
/// the layer pass. That sharing is `layers-architecture.md` §13b decision 5 —
/// the enum is extended, never duplicated, and grows a leaf only when a
/// registered card needs one.
#[derive(Debug, Clone, PartialEq)]
pub enum Condition {
    /// "[Players] [fact]": a fact about each player `players` names, now — "you
    /// control a Forest", "an opponent has 10 or less life". It holds when any
    /// player the set names, among those still in the game, meets the fact: an
    /// opponent is one opponent, and `PlayerSet::You` is CR 109.5's "you".
    ///
    /// **It quantifies and does not sum**, which is how it differs from the
    /// history leaves' [`crate::types::history::HistoryCount`]: "a creature
    /// died this turn" is every row added up, while a life total is not a
    /// count and "an opponent controls three artifacts" is one opponent's three.
    Player { players: PlayerSet, fact: PlayerFact },
    /// "If defending player controls an artifact" (CR 508.5): the fact about
    /// the defending player of the creature `of` names, and false while it
    /// attacks nothing.
    DefendingPlayer { of: Antecedent, fact: PlayerFact },
    SpellWasKicked,
    ModeChosen(ModeIndex),
    /// "If you are one of those players": the player is in the group as the
    /// resolution reads it, its answer filter included. A resolution's
    /// alone.
    PlayerIsAmong(PlayerRef, PlayerGroup),
    /// "If each opponent chose silence": every player of the group still in
    /// the game gave an answer the filter keeps, and there is at least one
    /// such player. A resolution's alone.
    EachPlayerChose(PlayerGroup, AnswerFilter),
    /// "If time gets more votes": the word was chosen this way more often
    /// than any other word, so a tie is no word's. A resolution's alone.
    GetsMoreVotes(&'static str),
    /// Every clause holds — Wonder's "in your graveyard **and** you control an
    /// Island".
    ///
    /// `layers-architecture.md` §15.1 planned `And`/`Or`/`Not` and Wonder is
    /// the first registered card to need any of them, which is §13b decision
    /// 5's rule for when the enum grows. The other two are not written ahead
    /// of a card, and `Not` in particular is the one
    /// `zone_function::stated_zones` will have to refuse rather than guess at
    /// (§13d decision 1b).
    ///
    /// An empty vector is vacuously true, which is what `all()` means and what
    /// no card writes.
    All(Vec<Condition>),
    /// The clause does not hold: Emperor Crocodile's "you control **no** other
    /// creatures", Immortal Coil's "there are **no** cards in your graveyard".
    /// Each states the absence of what a positive fact finds, so the fact is
    /// written once and negated here rather than given a "no" twin.
    Not(Box<Condition>),
    /// "as long as enchanted/equipped [permanent] is [X]" — a predicate on
    /// whatever the source is attached to (CR 303.4m reads it fresh, as
    /// `ObjectSet::Host` does). Rune of Flight's two clauses are both this
    /// leaf. `Host` rather than `AttachedTo` for the reason §13a decision 4
    /// gives: one word for one relationship across the whole engine.
    ///
    /// False when the source is attached to nothing, which is what makes an
    /// unattached Aura's conditional effect simply not exist.
    HostMatches(ObjectFilter),
    /// "As long as this artifact is untapped" — Trinisphere, Winter Orb,
    /// Static Orb. Tapped is a status (CR 110.5), not a characteristic, so
    /// no layer writes it and `board::condition_reads` declares nothing for
    /// it: it can never be a CR 613.8 dependency.
    SourceUntapped,
    /// "As long as Archelos is tapped" — the other value of the same status,
    /// a leaf of its own because a `Not` is the one wrapper
    /// `zone_function::stated_zones` would have to refuse.
    SourceTapped,
    /// How many counters of `kind` an object has, or had, counting every kind
    /// for `None` (the counting `ObjectFilter::WithCounters` does): "as long as
    /// Kaito has one or more loyalty counters on him" (`ThisObject`,
    /// `AtLeast(1)`), CR 711.2a's leveler, "level N1 or more" (`AtLeast(N1)`),
    /// persist's "if it had no -1/-1 counters on it" (`Triggering(Object)`,
    /// `AtMost(0)`, CR 702.79a), undying's on +1/+1 counters (CR 702.93a), and
    /// Angelic Sleuth's "if it had counters on it" (`None`, `AtLeast(1)`).
    ///
    /// Read off the entity, which under a look-ahead is the one the entry
    /// would build, or off the object's last known information once it has
    /// left (CR 113.7a), which is how persist reads a creature that died. No
    /// layer writes a counter, so it is never a CR 613.8 dependency; a
    /// counter write bumps the layer epoch.
    CounterCount { object: Antecedent, kind: Option<CounterType>, count: crate::types::history::CountIs },
    /// "If you lost life this turn", "if an opponent was dealt damage this
    /// turn" (bloodthirst): a count over the turn in progress, off the history
    /// log (`triggers-architecture.md` §12, TR-5h).
    ThisTurn(crate::types::history::HistoryCount, crate::types::history::CountIs),
    /// "If you lost life last turn" (Paladin of Atonement): the game's
    /// previous turn, whoever's it was, as that card's ruling reads it.
    LastTurn(crate::types::history::HistoryCount, crate::types::history::CountIs),
    /// "If you haven't been dealt combat damage since your last turn"
    /// (Marchesa, Resolute Monarch): every turn after your most recent one
    /// before this, through the turn in progress.
    SinceYourLastTurn(crate::types::history::HistoryCount, crate::types::history::CountIs),
    /// "If this spell is the first spell you've cast this game" (First
    /// Contact): every turn so far.
    ThisGame(crate::types::history::HistoryCount, crate::types::history::CountIs),
    /// CR 122.7's "when the Nth [kind] counter is put on [it]", and CR
    /// 714.2b's Saga chapter, which words it as this "if": the count was less
    /// than `n` before the triggering event's counters and at least `n`
    /// after. Read off the records the trigger holds, each of which keeps
    /// the count it left (`now`) and how many it put (`n`), so it answers
    /// the same at the trigger and at resolution (CR 603.4) with no board
    /// read. One record of the event crossing `n` is the event crossing it,
    /// since one event's puts on one object chain their counts. Only a
    /// counter-put arm read once per subject has those records
    /// (`TriggerDef::readings_its_arms_cannot_give`).
    CounterCountReached { counter_type: CounterType, n: u32 },
    /// "If this is the [Nth] time this ability has resolved this turn"
    /// (Ashling the Pilgrim; Omnath, Locus of Creation): CR 603.7h's count, read
    /// inside the resolution. The count advances off `AbilityResolved`, the
    /// resolution's last step (CR 608.2n), so the Nth resolution reads N - 1.
    /// A resolution's question, like [`Self::ModeChosen`].
    ResolvedThisTurn(u32),
    /// "If you do", "if you don't", "if you can't" (CR 118.12): the answer the
    /// action before the clause gave. Only the resolver's walk has it, so the
    /// walk answers this leaf before any evaluator sees it; a static ability
    /// never has one.
    CostAnswer(CostAnswer),
}

/// The antecedent of a word in an ability's text that means an object: which
/// object "this", "it" or "that creature" refers to. A condition, a recipient
/// and "defending player" each name one (`ConditionReferents::object_for`
/// finds it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Antecedent {
    /// "This": the object whose ability it is (CR 113.7a).
    ThisObject,
    /// "It": the object with this event role in the triggering event, a
    /// triggered ability's alone. A static ability has none, and the leaf
    /// answers no.
    Triggering(crate::types::triggers::EventRole),
    /// "The sacrificed creature": the one object this spell or ability's
    /// payment used by that act (CR 601.2h), read as it last existed once it
    /// has left (CR 608.2h). A resolution's alone, so every other reader
    /// answers no.
    PaidWith(crate::types::costs::PaymentAct),
}

impl Condition {
    /// Does this read its source's own status or counters, which an entry
    /// sets as the permanent arrives?
    ///
    /// The last row of the feeds table (`replacement-architecture.md` §3.5):
    /// an entering object whose own characteristics change under
    /// such a condition makes every status and counter write feed every
    /// characteristic. Matched in full, so a new leaf says which it is.
    pub fn reads_entry_state(&self) -> bool {
        match self {
            Condition::SourceUntapped | Condition::SourceTapped => true,
            Condition::CounterCount { object, .. } => *object == Antecedent::ThisObject,
            Condition::All(clauses) => clauses.iter().any(Condition::reads_entry_state),
            Condition::Not(clause) => clause.reads_entry_state(),
            // The rest read players, histories, the host, a trigger, or a
            // resolution.
            Condition::Player { .. }
            | Condition::DefendingPlayer { .. }
            | Condition::SpellWasKicked
            | Condition::ModeChosen(_)
            | Condition::HostMatches(_)
            | Condition::ThisTurn(..)
            | Condition::LastTurn(..)
            | Condition::SinceYourLastTurn(..)
            | Condition::ThisGame(..)
            | Condition::ResolvedThisTurn(_)
            | Condition::CounterCountReached { .. }
            | Condition::CostAnswer(_)
            | Condition::PlayerIsAmong(..)
            | Condition::EachPlayerChose(..)
            | Condition::GetsMoreVotes(_) => false,
        }
    }

    /// Does this name a choice made casting the spell, a cost (a kicker's)
    /// or a mode, which CR 601.2c lets a target be required only under? A
    /// target under any other condition is announced always, and read past
    /// when the condition is false. Matched in full, so a new leaf says which
    /// it is.
    pub fn names_a_casting_choice(&self) -> bool {
        match self {
            Condition::SpellWasKicked | Condition::ModeChosen(_) => true,
            Condition::All(clauses) => clauses.iter().any(Condition::names_a_casting_choice),
            Condition::Not(clause) => clause.names_a_casting_choice(),
            Condition::Player { .. }
            | Condition::DefendingPlayer { .. }
            | Condition::HostMatches(_)
            | Condition::SourceUntapped
            | Condition::SourceTapped
            | Condition::CounterCount { .. }
            | Condition::ThisTurn(..)
            | Condition::LastTurn(..)
            | Condition::SinceYourLastTurn(..)
            | Condition::ThisGame(..)
            | Condition::ResolvedThisTurn(_)
            | Condition::CounterCountReached { .. }
            | Condition::CostAnswer(_)
            | Condition::PlayerIsAmong(..)
            | Condition::EachPlayerChose(..)
            | Condition::GetsMoreVotes(_) => false,
        }
    }
}

/// CR 118.12's answer, in the rule's words: whether the player "does,
/// doesn't, or can't" take the action a clause after it asks about. It is
/// the choice or the start of the action, "regardless of what events
/// actually occurred": a "may" whose damage is prevented is still `Does`
/// (Wicked Guardian's ruling).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CostAnswer {
    /// The optional action was chosen, or the mandatory one was started.
    Does,
    /// The optional action was declined, or could not be chosen.
    Doesnt,
    /// The mandatory action could not be started: Standstill, exiled before
    /// its trigger resolves, is not there to sacrifice.
    Cant,
}

/// A fact about one player now, which [`Condition::Player`] asks of each
/// player its `whose` names. Each arm is one printed shape; a new fact is one
/// arm here and one in `engine::layers::condition`, and a new "whose" costs
/// nothing.
#[derive(Debug, Clone, PartialEq)]
pub enum PlayerFact {
    /// "Controls a [filter]": a permanent on the battlefield (Kird Ape's
    /// Forest). The controller test is the fact's and not the filter's, and it
    /// reads the effective controller, so a Layer 2 steal moves the answer.
    ControlsPermanent(ObjectFilter),
    /// "Has N or more life": Felidar Sovereign, Divinity of Pride.
    LifeAtLeast(AmountExpr),
    /// "Has N or less life": the fateful hour cycle, Phyrexian Unlife, and
    /// Bloodghast's "an opponent has 10 or less life".
    LifeAtMost(AmountExpr),
    /// "[Whose] library has no cards in it": Laboratory Maniac and Jace,
    /// Wielder of Mysteries. Its first reader is a replacement effect's "as
    /// long as", asked by `replacement::gather` at each proposal through
    /// `condition::settled_holds`, the evaluator every condition shares.
    LibraryEmpty,
    /// "[Whose] hand has no cards in it": hellbent, and CR 603.8's own
    /// example, "whenever you have no cards in hand, draw a card".
    HandEmpty,
    /// "There's a [filter] card in [whose] graveyard". The filter is an
    /// `ObjectFilter`, and CR 108.4a makes `ByController` answer off the
    /// battlefield too: a card with no controller uses its owner.
    CardInGraveyard(ObjectFilter),
}

/// A mode's printed place among its ability's modes, the first being 1 (CR
/// 700.2): what a chosen mode is named by on the stack, in an answer and in
/// the log. The card fixes it, so a mode the board makes illegal is left out
/// of an offer without renumbering the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModeIndex(u8);

impl ModeIndex {
    /// The mode printed `place`th, counting from 1.
    pub const fn printed(place: u8) -> ModeIndex {
        ModeIndex(place)
    }

    /// The mode stored at `ModalNode::modes[list_position]`: the printed
    /// place one more, since the list counts from 0 and the card from 1.
    /// `None` past the 255th, which no ability prints.
    pub fn from_list_position(list_position: usize) -> Option<ModeIndex> {
        u8::try_from(list_position + 1).ok().map(ModeIndex)
    }

    /// The inverse of [`ModeIndex::from_list_position`]: where the mode is
    /// stored in `ModalNode::modes`. `None` for a place of 0, which names no
    /// mode.
    fn list_position(self) -> Option<usize> {
        usize::from(self.0).checked_sub(1)
    }
}

/// Its printed place, as a log and a client write it.
impl std::fmt::Display for ModeIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// How many modes a modal ability's player chooses (CR 700.2), one arm a
/// printed count rule. Where modes may not repeat (CR 700.2d), a range's most
/// past the number of modes takes them all, and a fewest past it allows no
/// choice at all; where they may, the most is the printed number (Moment of
/// Reckoning's "up to four", of two modes).
#[derive(Debug, Clone, PartialEq)]
pub enum ModalCount {
    /// "You may choose two" (Shadrix Silverquill's ruling: "exactly zero
    /// modes or two modes. You can't choose only one"): none, or exactly `n`.
    NoneOr(u32),
    /// CR 700.2i: "choose up to [budget] {P} worth of modes": any modes whose
    /// pawprints ([`Mode::pawprints`]) total no more than the budget, none
    /// among them.
    Pawprints(u32),
    /// "Choose one", "choose two": that many different modes.
    Exactly(u32),
    /// "Choose one or both" (1 to 2), "up to N" (0 to N): numbers the card
    /// prints.
    Range { fewest: u32, most: u32 },
    /// "Choose one or more" (Casualties of War, spree's, Vindictive Lich's):
    /// one mode to every mode printed, a count the node's own modes settle.
    OneOrMore,
    /// "Choose X": the X announced for the spell, which is asked first since
    /// the groups of modes cannot be listed before it is known (CR 601.2b
    /// announces both in one step).
    X,
    /// "Choose one. If [condition] as you cast this spell, you may choose both
    /// instead": `raised` while the condition holds as the modes are chosen,
    /// read once then (Will of the Abzan's ruling), and `usual` otherwise.
    /// "You may choose both instead" raises `Exactly(1)` to `Range { 1, 2 }`,
    /// and "choose both instead" to `Exactly(2)`.
    RaisedIf { usual: Box<ModalCount>, raised: Box<ModalCount>, condition: Box<Condition> },
}

/// Who chooses a modal ability's modes: its controller (CR 700.2a, 700.2b),
/// or another player (700.2e). The targets stay the controller's to choose
/// (601.2c). A choice at random, from the game's own generator, is
/// `breadth-features`' arm, with its first card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeChooser {
    Controller,
    /// "An opponent chooses one —" (CR 700.2e): the opponent chooses as the
    /// controller would have, and with more than one the controller first
    /// picks which.
    AnOpponent,
}

/// "Choose one —" and the bulleted list under it (CR 700.2): how many modes,
/// who chooses them, the node's own rules, and the modes.
#[derive(Debug, Clone, PartialEq)]
pub struct ModalNode {
    pub count: ModalCount,
    pub chooser: ModeChooser,
    pub rules: ModeRules,
    pub modes: Vec<Mode>,
}

/// The rules a modal node may print beside its count, each one a plain
/// "choose one" leaves off (`choices-architecture.md`, decision 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModeRules {
    /// CR 700.2d's "You may choose the same mode more than once": a mode is
    /// chosen as often as the count allows, its copies resolving in sequence.
    pub may_repeat: bool,
    /// "Each mode must target a different player": no player is a target of
    /// two chosen modes. Written once on the node, never as an instance
    /// number, since which instances exist depends on the modes chosen.
    pub each_mode_targets_a_different_player: bool,
    /// "Choose one that hasn't been chosen [this turn]": a mode this
    /// object's ability chose before is not offered.
    pub not_chosen_before: Option<ChosenBefore>,
}

impl ModeRules {
    /// A plain "choose one"'s: no mode repeats, no rule on players, and
    /// every mode offered whatever was chosen before.
    pub const DEFAULT: ModeRules = ModeRules { may_repeat: false, each_mode_targets_a_different_player: false, not_chosen_before: None };
}

/// How long a mode an ability chose is no longer offered to it
/// ([`ModeRules::not_chosen_before`]): the record is the ability's on that
/// object (CR 400.7), whoever controls it (Demonic Pact's rulings).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChosenBefore {
    /// "That hasn't been chosen this turn".
    ThisTurn,
    /// "That hasn't been chosen": for as long as the object exists.
    WhileItExists,
}

/// One bulleted option of a modal ability (CR 700.2).
#[derive(Debug, Clone, PartialEq)]
pub struct Mode {
    pub effect: Effect,
    /// The instances of "target" this mode declares, which only its choice
    /// announces (CR 700.2c), counted from the mode's first: a back-reference
    /// inside a mode names one of its own. Read off the effect as the mode is
    /// made, so neither a cast nor castability walks the tree.
    pub instances: Vec<EffectRecipient>,
    /// CR 700.2i: the pawprints printed for it, which a count of
    /// [`ModalCount::Pawprints`] spends; 1 unless printed.
    pub pawprints: u32,
    /// CR 700.2h: the cost printed before its effect (spree's "+ {2} —"), an
    /// additional cost the spell's total includes for each time it is chosen;
    /// empty for a mode that prints none.
    pub cost: Vec<crate::types::costs::Cost>,
    /// Its line of the ability's text, a bullet's words without the bullet
    /// ("Counter target spell.", "+ {2} — Destroy target artifact."): what a
    /// client shows for it. Written by [`ModalNode::take_words_from`] as the
    /// ability is made; empty where the text does not cut into the modes.
    pub words: &'static str,
}

impl Mode {
    /// A mode doing `effect`, with its instances of "target", one pawprint
    /// and no cost of its own.
    pub fn new(effect: Effect) -> Mode {
        let instances = effect.instances();
        Mode { effect, instances, pawprints: 1, cost: Vec::new(), words: "" }
    }

    /// `effect` behind its printed cost (CR 700.2h).
    pub fn with_cost(cost: Vec<crate::types::costs::Cost>, effect: Effect) -> Mode {
        Mode { cost, ..Mode::new(effect) }
    }

    /// `effect` printed with `pawprints` pawprint symbols (CR 700.2i).
    pub fn with_pawprints(pawprints: u32, effect: Effect) -> Mode {
        Mode { pawprints, ..Mode::new(effect) }
    }
}

impl ModalNode {
    /// The mode printed at `mode`, if the node has one.
    pub fn mode(&self, mode: ModeIndex) -> Option<&Mode> {
        self.modes.get(mode.list_position()?)
    }


    /// Whether a mode prints a cost of its own (CR 700.2h): the modes are
    /// then chosen ahead of X, and each set's total is its own.
    pub fn modes_carry_costs(&self) -> bool {
        self.modes.iter().any(|mode| !mode.cost.is_empty())
    }

    /// The additional costs `chosen` adds to the spell's total (CR 700.2h):
    /// each chosen mode's own, a repeated mode's once per copy, mandatory once
    /// it is chosen.
    pub fn costs_of(&self, chosen: &[ModeIndex]) -> Vec<crate::types::costs::AdditionalCost> {
        chosen
            .iter()
            .filter_map(|&mode| self.mode(mode))
            .filter(|mode| !mode.cost.is_empty())
            .map(|mode| crate::types::costs::AdditionalCost::Mandatory(mode.cost.clone()))
            .collect()
    }

    /// Every mode with its printed place, in printed order.
    pub fn indexed_modes(&self) -> impl Iterator<Item = (ModeIndex, &Mode)> {
        self.modes.iter().enumerate().filter_map(|(at, mode)| Some((ModeIndex::from_list_position(at)?, mode)))
    }

    /// Each mode's words, cut from `text`, the whole ability's: its first
    /// line is the count ("Choose two —", "Spree"), and each line after it
    /// one mode, in printed order, a bullet's "• " dropped. A text with other
    /// than a line per mode after its first writes none, since no line can
    /// then be told to be a mode's.
    pub fn take_words_from(&mut self, text: &'static str) {
        let lines: Vec<&'static str> = text.lines().skip(1).collect();
        if lines.len() != self.modes.len() {
            return;
        }
        for (mode, line) in self.modes.iter_mut().zip(lines) {
            mode.words = line.strip_prefix("• ").unwrap_or(line).trim();
        }
    }

    /// Each mode with words, by its printed place: what a client is handed
    /// to show the modes by.
    pub fn words(&self) -> Vec<(ModeIndex, &'static str)> {
        self.indexed_modes().filter(|(_, mode)| !mode.words.is_empty()).map(|(place, mode)| (place, mode.words)).collect()
    }
}

/// What an effect acts on.
///
/// Two orthogonal concerns, kept apart:
/// - **Who/what** the effect acts on (filter + count)
/// - **Whether targeting rules apply** (hexproof/shroud/protection)
///
/// `Target` = the MTG rules concept of "targeting" (hexproof, shroud,
/// protection all apply; fizzles if target becomes illegal).
/// `Choose` = "choose" / non-targeting selection, made as the effect applies
/// (CR 115.10, 608.2d; hexproof/shroud do NOT apply, does NOT fizzle).
#[derive(Debug, Clone, PartialEq)]
pub enum EffectRecipient {
    /// No object involved: a mana ability's production, an instruction to the
    /// controller that names nothing, a replacement row scoped by its own
    /// filter and player set. Never "this object", which is [`Self::ThisObject`].
    Implicit,
    /// "This creature", "this permanent", a card's own name: the object whose
    /// ability this is (CR 113.7a), or the spell or replacement source itself
    /// when no ability is resolving. On a static ability it is the source, read
    /// live (`ObjectSet::SourceOnly`), and CR 604.3a(3) makes it every CDA's
    /// recipient.
    ///
    /// At resolution it is found by identity: an ability's source that left
    /// its zone and came back is a new object (CR 400.7), and the effect finds
    /// nothing. A primitive that reads only a fact the move keeps, such as
    /// `ShuffleLibrary`'s owner (CR 108.3), reads it wherever the object is.
    ThisObject,
    /// The controller of this spell/ability (e.g. Night's Whisper "you draw",
    /// Angel's Mercy "you gain"). Not targeting.
    Controller,
    /// Select with targeting rules — hexproof/shroud/protection apply,
    /// fizzles if all targets become illegal (rule 608.2b).
    Target(SelectionFilter, TargetCount),
    /// A choice of objects without targeting them (CR 115.10), as an error
    /// names a choose step's objects ([`ValueChoice::Objects`]). The question
    /// asked is `Question::ChooseWithoutTargeting`, which holds no filter. No
    /// card writes it as what a verb acts on: a
    /// card chooses with a choose step, and the registry's tests refuse one
    /// that does not.
    Choose(SelectionFilter, TargetCount),
    /// CR 115.3 — an instance of "target" that an **earlier atom of this same
    /// effect** already announced.
    ///
    /// A `Target` atom *declares* an instance; this refers back to
    /// one, by its position in [`Effect::instances`]' pre-order list. A spell
    /// counts across all its spell abilities (`card_data::spell_effect`), so
    /// a later paragraph names an earlier one's target by the spell's count.
    ///
    /// **An atom is an *effect*, not a clause**, and that is why the card has
    /// to say this rather than the engine working it out. The tree records what
    /// happens, not how many times the card said "target", and effects per
    /// clause is whatever the wording needs.
    ///
    /// Two registered cards make it exact. Written with each atom carrying the
    /// clause it acts on, these are the **same tree**:
    ///
    /// ```text
    /// Act of Treason     Sequence[ Atom(GainControl,          Target(Creature, Exactly(1))),
    ///                              Atom(Untap,                Target(Creature, Exactly(1))),
    ///                              Atom(GrantKeywordFlag,     Target(Creature, Exactly(1))) ]
    ///
    /// Seeds of Strength  Sequence[ Atom(ModifyPowerToughness, Target(Creature, Exactly(1))),
    ///                              Atom(ModifyPowerToughness, Target(Creature, Exactly(1))),
    ///                              Atom(ModifyPowerToughness, Target(Creature, Exactly(1))) ]
    /// ```
    ///
    /// Three atoms each, every recipient identical, and the only field that
    /// differs is the `Primitive` — which says *what happens*, never *to whom*.
    /// **Act of Treason is one instance and Seeds of Strength is three**,
    /// because Act of Treason prints "target creature" once and says "that
    /// creature" and "it" afterwards. No rule reading the tree separates them:
    /// the difference was never in the tree. It is in the card's text, which is
    /// what this variant carries.
    ///
    /// The atom resolves against the declaring instance's targets *and* its
    /// recipient, so `player_acted_on` and the filtered-sweep arms see
    /// what the declaring atom saw.
    ///
    /// **Named for how it reads at a call site.** `Instance(0)` says "this
    /// atom's recipient *is* instance 0"; what it means is "this atom *reuses*
    /// the instance declared at 0", which is what a card author needs to see
    /// without opening this file.
    SameInstanceAs(usize),
    /// "That creature", "it", "them" on a triggered ability: the object that
    /// played the named part in each triggering event, which the card states
    /// (CR 608.2c), so the damage's source after "[a creature] deals damage"
    /// and its recipient after "[a creature] is dealt damage". One object for a
    /// trigger on each event, each event's for "one or more" (CR 603.2c). Each
    /// is found by id **and** epoch (CR 603.6's "unable to be found", CR 400.7
    /// in one comparison): a creature that died and was returned before the
    /// trigger resolves is a new object, and is not found.
    Triggering(crate::types::triggers::EventRole),
    /// "That player" on a triggered ability — the arm's `player_of` on the
    /// matched records.
    TriggeringPlayer,
    /// CR 603.7c — "return that card", "sacrifice it", "that player" on a
    /// delayed triggered ability: what the instruction its creator
    /// remembered acted on ([`Effect::Remember`]), each object found only
    /// while it is the same object (CR 400.7). Never an instance of "target".
    Referred,
    /// "The player or planeswalker it's attacking" (CR 506.3): what the
    /// creature named is attacking, read as CR 608.2h reads that creature.
    /// While it is on the battlefield it is its attack now, and nothing once
    /// it has left combat; once it has left the battlefield, the attack its
    /// last known information kept (Fathom Fleet Swordjack's ruling).
    AttackedBy(Antecedent),
    /// "Defending player" as the player acted on: "defending player loses 2
    /// life" (CR 508.5), for the creature named, read as `AttackedBy` reads
    /// it. Nobody while it attacks nothing.
    DefendingPlayer(Antecedent),
    /// "Each player", "each opponent", "you and that player": every player the
    /// group names, over the seats still in the game, each once, in CR 101.4's
    /// APNAP order at resolution. A draw instruction to several players is
    /// performed one player at a time in that order (CR 121.2c).
    EachOf(PlayerGroup),
    /// Filter-based recipient: every permanent matching the filter.
    ///
    /// Read by the ETB hook to register a static ability's continuous effect,
    /// and at **resolution**, where every primitive receives the permanents the
    /// filter matches as the instruction applies (`affected_permanents`, CR
    /// 611.2c's set fixed as the effect begins): one row per matching permanent
    /// for `CreateReplacement` (CR 615.11), one batch member each for
    /// `DealDamage`, one fixed row for a characteristic or control change. Each
    /// is the battlefield's walk filtered against the resolution's
    /// controller **now**, never captured. A "can't" (`Restrict`) is the
    /// exception: CR 611.2c's second sentence keeps its set the filter, read at
    /// each query.
    ///
    /// **The filter is not written into `ResolutionContext::targets`**: "each
    /// creature" is not a targeting fact (CR 115.1 announces targets as the
    /// spell is cast), and filling the targets would change what this variant
    /// means to the static-ability path that shares it.
    ///
    /// Use `ByController(PlayerRef::You)` in the filter to express "you control".
    /// The filter is stored verbatim; `compute::object_matches_filter`
    /// resolves the `PlayerRef` during the layer walk (CR 109.5).
    FilteredPermanents(ObjectFilter),
    /// Every object matching the filter, in any of the named zones — Yixlid
    /// Jailer's "cards in graveyards", Mycosynth Lattice's "all cards that
    /// aren't on the battlefield".
    ///
    /// **The general form; [`Self::FilteredPermanents`] is the battlefield
    /// spelling and stays the one to use for permanents**, exactly as
    /// [`ObjectSet::filter`] is the battlefield spelling of
    /// [`ObjectSet::filter_in`] one layer down. They lower through the same
    /// function to the same value, so there is nowhere for them to disagree.
    ///
    /// **Static abilities only.** A resolution primitive that sweeps this
    /// would need a zone sweep at resolution time, and no printed card asks
    /// for one, so `resolve.rs` refuses it by name rather than falling into a
    /// catch-all — an arm the engine cannot apply is worse than a missing one.
    FilteredObjectsIn(ObjectFilter, ZoneSet),
    /// The permanent this one is attached to — "enchanted creature" on an
    /// Aura (CR 303.4m), "equipped creature" on an Equipment (CR 301.5a).
    /// Static abilities only, like `FilteredPermanents`; lowers to
    /// `ObjectSet::Host`, which reads `attached_to` during the
    /// layer walk rather than capturing it, because registration happens
    /// before the attach.
    Host,
    /// "Destroy that creature and this creature" (Loyal Sentry), "destroy it
    /// and all creatures it blocked this turn": each member found as it would
    /// be alone, and every object they find acted on in one instruction (CR
    /// 608.2f), so a destroy is one batch. A member is a bound fact, this
    /// object or a filtered sweep: an instance of "target" or "choose" would
    /// need its own place in the announcement and its own CR 608.2b fizzle,
    /// and waits for its first card (Hunting Kavu).
    Group(Vec<EffectRecipient>),
    /// Objects a player chooses as the effect applies (CR 608.2d), from a set
    /// defined relative to them: an edict's "a creature of their choice". Each
    /// player the chooser names picks in APNAP order (CR 101.4), and the verb
    /// then acts on every chosen object in one batch. `Choice`'s fields are
    /// one slot per axis the printed cards vary on (`triggers-architecture.md`
    /// §12, TR-2b's decision 4).
    ChosenBy(Box<Choice>),
    /// "It", "that player", "the chosen creatures": the objects, or the
    /// player, of the one answer of the last choose step of the kind in this
    /// resolution ([`Primitive::ChooseValue`]). Each object is found only
    /// while it is the existence chosen (CR 400.7), and a divided choice
    /// hands the verb each one's share. A choice never made is nothing to
    /// act on.
    TheChosen(ChoiceKind),
    /// "Each player chosen this way": what every answer of the choose steps
    /// of the kind since the last one that did not exclude previous choices
    /// chose, each once, found as
    /// [`Self::TheChosen`]'s are.
    ChosenThisWay(ChoiceKind),
}

/// A choice made as an effect applies ([`EffectRecipient::ChosenBy`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    /// Who picks: `Controller`, a target player, or `EachOf` a group.
    pub chooser: EffectRecipient,
    /// Whose objects are picked from, and where.
    pub among: ChoiceScope,
    /// One pick per category: an edict's one. Several picks by one player
    /// ("an artifact, a creature, an enchantment, and a land", Cataclysm)
    /// are a choose step's ([`ValueChoice::Objects`]), with their first
    /// card.
    pub picks: Vec<Pick>,
    /// What the verb acts on: what was chosen.
    pub acts_on: ChoiceSide,
}

/// Whose objects a [`Choice`] picks from, and where. "A permanent they
/// don't control" is a choose step's ([`ValueChoice::Objects`]), whose
/// filter reads "they" as the player answering; a graveyard and a hand are
/// arms with their first cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChoiceScope {
    /// The permanents the chooser controls: an edict's "a creature".
    ChoosersPermanents,
}

/// What the verb acts on once the picks are made. "Choose …, then sacrifice
/// the rest" (Slaughter the Strong, Cataclysm) is no arm here: it is a
/// choose step, then the verb on every object no answer chose
/// ([`PickCount::All`] where each player acts on their own).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChoiceSide {
    Chosen,
}

/// One category of a [`Choice`]: which objects qualify and how many. Built
/// through its constructors, so a field added with its first card (a rank,
/// "with the greatest mana value among") changes no card's literal.
#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    /// "You" in it is the effect's controller, as in every filter.
    pub filter: ObjectFilter,
    pub count: PickCount,
}

impl Pick {
    /// "[N] [filter]": that many, or as many as there are (CR 101.3).
    pub fn exactly(n: impl Into<AmountExpr>, filter: ObjectFilter) -> Pick {
        Pick { filter, count: PickCount::Exactly(n.into()) }
    }

    /// "All [filter]": every one of them.
    pub fn all(filter: ObjectFilter) -> Pick {
        Pick { filter, count: PickCount::All }
    }
}

/// How many a [`Pick`] takes. "Up to N" and a fraction of the scope are arms
/// with their first cards.
#[derive(Debug, Clone, PartialEq)]
pub enum PickCount {
    /// That many, or as many as there are (CR 101.3).
    Exactly(AmountExpr),
    /// "Each player sacrifices all other creatures they control": every one
    /// the filter describes among the chooser's own, with nothing to choose
    /// and no question. Only a permanent's controller can sacrifice it (CR
    /// 701.21a), so "sacrifice [those]" acts on the effect's controller's
    /// alone, and this is how each of several players acts on their own.
    All,
}

/// What kind of object(s) can be selected.
///
/// Shared by both `Target` and `Choose` variants of `EffectRecipient`.
#[derive(Debug, Clone, PartialEq)]
pub enum SelectionFilter {
    /// Creature on the battlefield
    Creature,
    /// A player in the set: "target player" is `Everyone`, "target opponent"
    /// `Opponents` (742 printed cards), read against the controller (CR
    /// 109.5) at the announcement and at CR 608.2b's re-check. The set is
    /// the one a replacement scopes players by; a target names `Everyone` or
    /// `Opponents`, and a fixed set or `You` only where a card prints one.
    Player(PlayerSet),
    /// "any target" — creature, player, or planeswalker
    Any,
    /// Permanent matching a filter
    Permanent(ObjectFilter),
    /// Spell on the stack
    Spell,
    /// CR 609.7a — a **source of damage**: any permanent, or any spell on the
    /// stack.
    ///
    /// > 609.7a If an effect requires a player to choose a source of damage,
    /// > they may choose a permanent; a spell on the stack (including a
    /// > permanent spell); any object referred to by an object on the stack, by
    /// > a replacement or prevention effect that's waiting to apply, or by a
    /// > delayed triggered ability that's waiting to trigger ...; or a face-up
    /// > object in the command zone. **A source doesn't need to be capable of
    /// > dealing damage to be a legal choice.**
    ///
    /// The last sentence is free — the enumeration does not ask — and it is
    /// the reason this is its own filter rather than `Any` with a wider net:
    /// `Any` is CR 115.4's target list, which is about what can be *dealt*
    /// damage.
    ///
    /// **Three of the rule's four categories are reachable**, enumerated once
    /// by `oracle::legality::damage_sources`: a permanent, a spell on the
    /// stack, and an object referred to by an object on the stack, a waiting
    /// replacement or prevention effect, or a waiting delayed trigger. "A
    /// face-up object in the command zone" needs that zone populated, which is
    /// `game-formats`'s (`codebase-state.md` item 99), and `ATOM-609.7a-001` is
    /// `COVERS-PARTIAL` for it.
    DamageSource,
    /// CR 115.4's "**any other** target", CR 601.2c's "**another** target
    /// creature", "a **third** target creature": what the wrapped filter
    /// admits, other than anything an earlier instance of "target" in the same
    /// scope chose (the effect's, or one mode's). CR 601.2c lets one object be
    /// chosen once for each instance "as long as it fits the targeting
    /// criteria", and "another" is how a card puts the exclusion into those
    /// criteria, over a player as over a permanent (Arc Trail). "Another"
    /// after earlier instances is other than every one of them, so no
    /// instance is named: Incremental Growth's second and third clauses are
    /// the same filter. With no "target" before it, a permanent's "another
    /// target permanent" is other than the permanent itself, which is
    /// `ObjectFilter::NotSource` (Flickerwisp), not this.
    ///
    /// Identity is not a characteristic, so no layer can change it. Answered
    /// only where the asker holds the instances chosen so far — CR 601.2c's
    /// loop and CR 608.2b's re-check — and refused elsewhere rather than
    /// silently matching everything.
    Another(Box<SelectionFilter>),
}

impl SelectionFilter {
    /// The filter "another" is said of: this one, unwrapped.
    pub fn without_another(&self) -> &SelectionFilter {
        match self {
            SelectionFilter::Another(inner) => inner.without_another(),
            other => other,
        }
    }
}

/// Which phase a [`Primitive::ExtraPhases`] run follows (CR 500.8's
/// "directly after the specified phase").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtraPhasesAfter {
    /// "After this phase" (26 cards, `o:"after this phase, there is an
    /// additional"`): the phase the effect resolves in, whichever it is.
    ThisPhase,
    /// "After this main phase" (7 cards; Relentless Assault, Aggravated
    /// Assault): only when the effect resolves in a main phase, and nothing
    /// otherwise (Relentless Assault's first ruling).
    ThisMainPhase,
}

/// What a [`Primitive::CreateReplacement`] fills into the def's **pattern** at
/// resolution, beside what the recipient fills into its affected set.
///
/// **One mechanism for one rule.** CR 609.7a's "the source is chosen when the
/// effect is created" is the only thing in the CR that puts a *resolution's*
/// choice inside a pattern rather than inside an affected set, and the two
/// halves genuinely differ: Circle of Protection: Red's row is around **you**
/// (its recipient) and watches damage from **one chosen object** (this). A
/// `Choose` recipient could carry the object but would then have nothing left
/// to say what the row is about.
///
/// A closed enum with two arms rather than a `bool`, because the arm names the
/// rule it serves; a second arm needs a second CR rule that puts a resolution's
/// choice in a pattern. An object it writes is one CR 400.7 ends when the
/// object moves, which `move_object`'s prune reads through
/// `EventPattern::chosen_damage_source`, so that arm adds its read there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternFill {
    /// Nothing is asked; the pattern is the card's, as written.
    Authored,
    /// CR 609.7a — the row's controller chooses a source of damage as the
    /// effect is created, and it is written into the def's
    /// `EventPattern::DealDamage`'s `source.object`.
    ///
    /// The card authors that field as `None` and the resolution overwrites it,
    /// which is [`Primitive::Restrict`]'s shape one level down: the *shape* is
    /// the card's and the *object* is the resolution's.
    ChosenDamageSource,
}

/// Whose control a returned permanent enters under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReturnUnder {
    /// "Under its owner's control", and CR 610.3c's default for a return
    /// that does not say.
    Owner,
    /// "Under your control": the effect's controller.
    You,
}

/// How many targets/choices to select
#[derive(Debug, Clone, PartialEq)]
pub enum TargetCount {
    Exactly(u32),
    UpTo(u32),
    /// "Up to X target creatures, where X is ..." (CR 601.2c, 603.3d): a
    /// number of targets the text defines, read as the targets are
    /// announced, off the trigger's binding or the X announced for the
    /// spell or ability, and fixed from then on.
    UpToAmount(AmountExpr),
    /// "X target creatures" (CR 601.2c): exactly as many targets as the
    /// amount, read the same way. Every printed one is the X announced
    /// before its targets (CR 601.2b).
    ExactAmount(AmountExpr),
    /// "One, two, or three targets": at least the first, at most the second.
    Between(u32, u32),
    /// "Any number of targets".
    AnyNumber,
    /// "Divided as you choose among one, two, or three targets" (CR 601.2d),
    /// or on a `Choose`, "distribute … among any number of creatures you
    /// control" (608.2d). Boxed, since every recipient carries a count and
    /// few divide.
    Divided(Box<DividedCount>),
}

impl EffectRecipient {
    /// Whether this clause divides an effect among its targets (CR 601.2d).
    pub fn is_divided(&self) -> bool {
        matches!(self, EffectRecipient::Target(_, TargetCount::Divided(_)))
    }

    /// The filter and count of an instance of "target" that targets players,
    /// "another" ones among them: what "each mode must target a different
    /// player" constrains. The offer, the announcement and the players a mode
    /// took all read this one answer. A choice is no target (CR 115.1), and
    /// "any target" is not a player's: no printed mode under the rule has
    /// either.
    pub fn player_target(&self) -> Option<(&SelectionFilter, &TargetCount)> {
        match self {
            EffectRecipient::Target(filter, count) if matches!(filter.without_another(), SelectionFilter::Player(_)) => {
                Some((filter, count))
            }
            _ => None,
        }
    }
}

/// A division's count: how many objects or players a clause may divide
/// among, and what it divides. Among targets it is announced with them (CR
/// 601.2d); among objects chosen, made as the effect applies (608.2d).
#[derive(Debug, Clone, PartialEq)]
pub struct DividedCount {
    pub among: TargetCount,
    /// The amount divided. Among targets it is read as they are announced,
    /// which fixes it (CR 608.2d's last sentence); among objects chosen, as
    /// the effect applies. The announcement or the choice is its reader: the
    /// atom that prints the amount acts by each share.
    pub total: AmountExpr,
}

/// The fewest and most targets an instance of "target" may have, once its
/// count is read (CR 601.2c).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetBounds {
    pub fewest: usize,
    pub most: usize,
}

impl TargetCount {
    /// The bounds the instance announces, `amount` reading a count the text
    /// defines as the announcement starts.
    ///
    /// A division's targets each receive at least one (CR 601.2d), so its
    /// total caps them, and a count the total cannot reach cannot be announced.
    pub fn bounds(&self, amount: &dyn Fn(&AmountExpr) -> Result<u64, String>) -> Result<TargetBounds, String> {
        let (fewest, most) = match self {
            TargetCount::Exactly(n) => (*n as usize, *n as usize),
            TargetCount::UpTo(n) => (0, *n as usize),
            TargetCount::UpToAmount(x) => (0, amount(x)? as usize),
            TargetCount::ExactAmount(x) => {
                let n = amount(x)? as usize;
                (n, n)
            }
            TargetCount::Between(fewest, most) => (*fewest as usize, *most as usize),
            TargetCount::AnyNumber => (0, usize::MAX),
            TargetCount::Divided(divided) => {
                let total = amount(&divided.total)? as usize;
                let among = divided.among.bounds(amount)?;
                if among.fewest > total {
                    return Err(format!("{} targets can't each receive at least one of {total} (CR 601.2d)", among.fewest));
                }
                (among.fewest, among.most.min(total))
            }
        };
        Ok(TargetBounds { fewest, most })
    }

    /// The fewest targets the instance must have before its amount is read:
    /// none for a count the text defines, whose X may be 0, and which an
    /// announcement that cannot meet it rewinds (CR 601.2c, 732.1).
    pub fn fewest(&self) -> usize {
        match self {
            TargetCount::Exactly(n) | TargetCount::Between(n, _) => *n as usize,
            TargetCount::Divided(divided) => divided.among.fewest(),
            TargetCount::UpTo(_) | TargetCount::UpToAmount(_) | TargetCount::ExactAmount(_) | TargetCount::AnyNumber => 0,
        }
    }
}

/// Mana output from a mana ability or mana-producing spell.
///
/// Dual-track, mirroring `ManaPool`:
/// - `mana`: fast-path unrestricted mana (added via `pool.add()`)
/// - `special`: sidecar atoms with restrictions, grants, or persistence
///   (added via `pool.add_special()`)
///
/// Amounts use `AmountExpr` so they can be evaluated at resolution time
/// (e.g. "Add {G} equal to target creature's power" → `TargetPower`).
/// Most cards use `AmountExpr::Fixed`.
///
/// Most cards only use `mana`. Cards like Cavern of Souls use `special`.
#[derive(Debug, Clone, PartialEq)]
pub struct ManaOutput {
    pub mana: Vec<(ManaType, AmountExpr)>,
    pub special: Vec<ManaAtom>,
}

/// Zone filter for Search effects
#[derive(Debug, Clone, PartialEq)]
pub enum ZoneFilter {
    Library,
    Graveyard,
    Exile,
}

/// What a token is created *as* — CR 111.3's "text", the characteristics
/// the creating effect defines.
///
/// **A description, not a card.** CR 111.4 says the effect *sets* the
/// token's name and subtypes, and CR 111.3 that a token "doesn't have any
/// characteristics not defined by the spell or ability that created it";
/// so this carries exactly what an effect can say and nothing a card has
/// that a token cannot — no mana cost (CR 111.6), no cast-time costs, no
/// color indicator. [`Self::card_data`] lowers it into the `CardData` a
/// `GameObject` reads, once per creation.
///
/// Every field a printed token needs is here. What is *not* here is
/// CR 111.10's twenty predefined tokens, which are constructors of this type
/// and wait on the facilities their abilities need (`backlog.md` §2.27).
#[derive(Debug, Clone, PartialEq)]
pub struct TokenDef {
    /// `None` is CR 111.4's default — "its name is the same as its
    /// subtype(s) plus the word 'Token'", so Kalitas's Zombie is named
    /// "Zombie Token". `Some` is CR 111.9's "create [name], a …" (Boo) and
    /// CR 111.10's named tokens (Walker).
    pub name: Option<String>,
    pub colors: Vec<Color>,
    pub types: Vec<crate::types::card_types::CardType>,
    /// CR 111.4: set by the effect together with the name, and the source
    /// of the name when none is given. Legendary is a *supertype* and goes
    /// in [`Self::supertypes`].
    pub subtypes: Vec<crate::types::card_types::Subtype>,
    /// CR 111.9's "a legendary 1/1 red Hamster" and CR 111.10d's Walker are
    /// the printed shapes; fifty-five printed effects create a legendary
    /// token (§2.27).
    pub supertypes: Vec<crate::types::card_types::Supertype>,
    /// `None` for a noncreature token — CR 208.3 gives a noncreature no
    /// power or toughness, and eighteen of CR 111.10's twenty predefined
    /// tokens are noncreature. A creature token carries both.
    pub power: Option<i32>,
    pub toughness: Option<i32>,
    pub keyword_flags: Vec<KeywordFlag>,
    /// The abilities the effect writes onto the token — CR 111.10a's
    /// Treasure is an activated ability, the Roles are static ones, and
    /// 211 printed effects quote one inline (§2.27). Provenance for
    /// `AbilityDef::is_characteristic_defining` is the *creating effect*
    /// (CR 604.3a(2)'s second clause), so an author sets it as for a
    /// printed card.
    pub abilities: Vec<crate::objects::card_data::AbilityDef>,
    /// The token's text as a reader sees it. Display only, like
    /// `CardData::rules_text`; the engine reads [`Self::abilities`].
    pub rules_text: String,
    /// CR 303.4 for an Aura token — CR 111.10j–r's Roles print "enchant
    /// creature". `None` for everything that is not an Aura.
    pub enchant_filter: Option<SelectionFilter>,
    /// "Create a tapped Treasure token" — how the creating effect says the
    /// token enters. Merged into the entry's seed mods ahead of any
    /// replacement, the way CR 110.5b's "enters tapped" on a printed card is
    /// the card's own before anything else modifies the entry.
    pub enters_tapped: bool,
    /// "Tapped and attacking": the creating effect's word that the token is
    /// put onto the battlefield attacking (CR 508.4). The resolution reads it
    /// into the entry, which decides and performs it.
    pub enters_attacking: Option<EntersAttacking>,
}

/// What an effect that puts a creature onto the battlefield attacking says it
/// attacks (CR 508.4): the controller's choice, unless the effect specifies.
/// Read by the resolution, which holds the binding a specified defender
/// names, into the entry's [`crate::types::replacement::EntersAttackingCandidates`].
#[derive(Debug, Clone, PartialEq)]
pub enum EntersAttacking {
    /// CR 508.4: its controller chooses among everything that can be
    /// attacked.
    Chosen,
    /// "Attacking that player": a player the instruction names, in the
    /// vocabulary its other player instructions use, and `among`, what of
    /// theirs it may attack (the player, a planeswalker they control, a battle
    /// they protect), which the controller chooses between: "that player" is
    /// `DefenderFilter::Player(None)`, and "that player or a planeswalker they
    /// control" is the `Or` of it and a planeswalker filter.
    Player { player: EffectRecipient, among: crate::types::triggers::DefenderFilter },
    /// CR 702.49c: what another creature is attacking, or was as it left.
    SameAs(Antecedent),
}

impl TokenDef {
    /// "A 1/1 white Soldier creature token", in the order an effect prints
    /// it: a creature token of `colors` and `creature_types` with nothing the
    /// effect does not say (CR 111.3), named by CR 111.4's default.
    pub fn creature(power: i32, toughness: i32, colors: &[Color], creature_types: &[crate::types::card_types::CreatureType]) -> TokenDef {
        TokenDef {
            name: None,
            colors: colors.to_vec(),
            types: vec![crate::types::card_types::CardType::Creature],
            subtypes: creature_types.iter().map(|t| crate::types::card_types::Subtype::Creature(*t)).collect(),
            supertypes: Vec::new(),
            power: Some(power),
            toughness: Some(toughness),
            keyword_flags: Vec::new(),
            abilities: Vec::new(),
            rules_text: String::new(),
            enchant_filter: None,
            enters_tapped: false,
            enters_attacking: None,
        }
    }

    /// "… with flying and vigilance".
    pub fn with_keywords(mut self, keywords: &[KeywordFlag]) -> TokenDef {
        self.keyword_flags = keywords.to_vec();
        self
    }

    /// "… tapped and attacking" (CR 508.4), its controller choosing what it
    /// attacks.
    pub fn tapped_and_attacking(mut self) -> TokenDef {
        self.enters_tapped = true;
        self.enters_attacking = Some(EntersAttacking::Chosen);
        self
    }

    /// CR 111.4's name: the given one, or "[subtypes] Token" when the
    /// effect gave none — "Dwarf Berserker Token" for the rule's own
    /// example, "Token" for a token with neither.
    pub fn effective_name(&self) -> String {
        match &self.name {
            Some(name) => name.clone(),
            None => {
                let mut words: Vec<String> =
                    self.subtypes.iter().map(|s| s.word()).collect();
                words.push("Token".to_string());
                words.join(" ")
            }
        }
    }

    /// Lower this description into the `CardData` a `GameObject` reads.
    ///
    /// CR 111.3: the values defined this way "are functionally equivalent
    /// to the characteristic values that are printed on a card" — which is
    /// why a token's `CardData` is built by the same builder a card's is
    /// and read by the same layer walk. No mana cost is set, so CR 111.6's
    /// mana value of 0 falls out of the builder's default.
    ///
    /// One `Arc` per call; a plural creation shares one across the tokens
    /// of one def, which is what `Arc<CardData>` means everywhere else in
    /// this engine — separate objects, one printed text.
    pub fn card_data(&self) -> std::sync::Arc<crate::objects::card_data::CardData> {
        let mut builder =
            crate::objects::card_data::CardDataBuilder::new(&self.effective_name());
        if let (Some(power), Some(toughness)) = (self.power, self.toughness) {
            builder = builder.power_toughness(power, toughness);
        }
        for color in &self.colors {
            builder = builder.color(*color);
        }
        for card_type in &self.types {
            builder = builder.card_type(*card_type);
        }
        for supertype in &self.supertypes {
            builder = builder.supertype(*supertype);
        }
        for subtype in &self.subtypes {
            builder = builder.subtype(subtype.clone());
        }
        for keyword in &self.keyword_flags {
            builder = builder.keyword_flag(*keyword);
        }
        for ability in &self.abilities {
            builder = builder.ability(ability.clone());
        }
        if !self.rules_text.is_empty() {
            builder = builder.rules_text(&self.rules_text);
        }
        if let Some(filter) = &self.enchant_filter {
            builder = builder.enchant_filter(filter.clone());
        }
        builder.build()
    }
}

counted_enum! {
/// Counter types that can be placed on permanents/players.
///
/// One enum for both subjects — CR 701.34a's proliferate gives "each one
/// additional counter of each kind that permanent or player already has" in
/// one sweep, and a kind is a kind wherever it sits. `Ord` because a player's
/// counters are a `BTreeMap` keyed on this: a map that iterates in enum order
/// is process-independent, which `CLAUDE.md`'s determinism rule asks of any
/// collection that reaches a count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CounterType {
    PlusOnePlusOne,
    MinusOneMinusOne,
    Loyalty,
    Charge,
    /// Simic Ascendancy's: no rule gives it a meaning, so only the cards
    /// that count it read it.
    Growth,
    // --- Counters a player has (CR 122.1's "or player") ---
    /// CR 122.1f — ten or more and the player loses (CR 704.5c). Read off
    /// `PlayerState::counter_count`; infect's poison half (CR 120.3b) is the
    /// producer that is not built yet.
    Poison,
    /// CR 107.14 — the energy symbol {E} is one of these. Live Fast's "get
    /// {E}{E}" is the producer; paying {E} is a cost that waits for its card.
    Energy,
    // Keyword counters (rule 122.1b)
    Flying,
    Deathtouch,
    Lifelink,
    Trample,
    FirstStrike,
    DoubleStrike,
    Hexproof,
    Indestructible,
    Menace,
    Reach,
    Vigilance,
    Haste,

    // --- Counters that create a replacement effect (rule 122.1c/d/h) ---
    //
    // No card says what these three do; the rule does, across 164 printed cards
    // (RB's census, 2026-08-26), and `replacement::gather` synthesizes their
    // effects from the counter, quoting the rule verbatim.
    /// CR 122.1c. Creates *two* effects: a replacement against destruction by
    /// an effect, and a prevention effect against damage.
    Shield,
    /// CR 122.1d. "If a permanent with a stun counter on it would become
    /// untapped, instead remove a stun counter from it."
    Stun,
    /// CR 122.1h. "If this permanent would be put into a graveyard from the
    /// battlefield, exile it instead."
    Finality,
    // Non-evergreen counter types added as relevant cards are implemented
}
}

impl CounterType {
    /// The kind as a person reads it: `+1/+1`, `loyalty`, `first strike`. One
    /// table for everything that prints or parses a kind — the dev GUI, the
    /// scenario parser and its writer — so a new kind fails to compile until
    /// it has a name.
    pub fn name(self) -> &'static str {
        match self {
            CounterType::PlusOnePlusOne => "+1/+1",
            CounterType::MinusOneMinusOne => "-1/-1",
            CounterType::Loyalty => "loyalty",
            CounterType::Charge => "charge",
            CounterType::Growth => "growth",
            CounterType::Poison => "poison",
            CounterType::Energy => "energy",
            CounterType::Flying => "flying",
            CounterType::Deathtouch => "deathtouch",
            CounterType::Lifelink => "lifelink",
            CounterType::Trample => "trample",
            CounterType::FirstStrike => "first strike",
            CounterType::DoubleStrike => "double strike",
            CounterType::Hexproof => "hexproof",
            CounterType::Indestructible => "indestructible",
            CounterType::Menace => "menace",
            CounterType::Reach => "reach",
            CounterType::Vigilance => "vigilance",
            CounterType::Haste => "haste",
            CounterType::Shield => "shield",
            CounterType::Stun => "stun",
            CounterType::Finality => "finality",
        }
    }

    /// Whether a counter of this kind generates a replacement effect: CR
    /// 122.1c's shield, 122.1d's stun and 122.1h's finality.
    ///
    /// **Three is the whole of CR 122.1, audited rather than assumed.** 122.1a
    /// is Layer 7c, 122.1e/f/g are SBA inputs, 122.1i is a trigger, and 122.1b's
    /// fifteen keyword counters grant a keyword. **None of those fifteen is CR
    /// 614-shaped**, and the two that come closest are the two the rules
    /// deliberately put elsewhere — indestructible is a "can't" (CR 702.12b, so
    /// `is_prohibited` rather than a `ReplacementDef`) and lifelink is a further
    /// result of the damage event (CR 120.3f), not a replacement of it. The rest
    /// are evasion, targeting, blocking, combat-damage-step, damage-assignment or
    /// turn-based rules; vigilance's "attacking doesn't cause it to tap"
    /// (702.20b) modifies the CR 508.1f turn-based action and proposes no event
    /// to replace. Exhaustive, so a new kind says which side it is on.
    pub fn makes_a_replacement(self) -> bool {
        match self {
            CounterType::Shield | CounterType::Stun | CounterType::Finality => true,
            CounterType::PlusOnePlusOne
            | CounterType::MinusOneMinusOne
            | CounterType::Loyalty
            | CounterType::Charge
            | CounterType::Growth
            | CounterType::Poison
            | CounterType::Energy
            | CounterType::Flying
            | CounterType::Deathtouch
            | CounterType::Lifelink
            | CounterType::Trample
            | CounterType::FirstStrike
            | CounterType::DoubleStrike
            | CounterType::Hexproof
            | CounterType::Indestructible
            | CounterType::Menace
            | CounterType::Reach
            | CounterType::Vigilance
            | CounterType::Haste => false,
        }
    }

    /// The kind [`Self::name`] spells as `name`.
    pub fn named(name: &str) -> Option<CounterType> {
        CounterType::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// The keyword this counter grants (CR 122.1b), or `None` if it is not a
    /// keyword counter.
    ///
    /// > A keyword counter on a permanent or on a card in a zone other than the
    /// > battlefield causes that object to gain that keyword.
    ///
    /// CR 122.1b names fifteen keywords plus their variants. Twelve of them are
    /// `CounterType` variants today; the missing three are decayed, exalted and
    /// shadow. Decayed and exalted are not `KeywordFlag`s at all -- they are
    /// quadrant-3 keywords with ability bodies (CR 702.147, 702.83), so they
    /// will arrive as `AbilityDef`s and want a different bridge than this one.
    /// Shadow is a plain flag and just has no card needing it yet.
    ///
    /// Applied in Layer 6 by `compute::apply_effects`, read straight off
    /// `PermanentState::counters` rather than registered as a continuous
    /// effect -- same treatment as the +1/+1 counters in Layer 7c, and for the
    /// same reason: the state is already owned, and reconciling registry rows
    /// against every counter mutation is the pattern that turns effect
    /// existence into a fixpoint.
    pub fn keyword_granted(self) -> Option<crate::types::keywords::KeywordFlag> {
        use crate::types::keywords::KeywordFlag as K;
        Some(match self {
            CounterType::Flying => K::Flying,
            CounterType::Deathtouch => K::Deathtouch,
            CounterType::Lifelink => K::Lifelink,
            CounterType::Trample => K::Trample,
            CounterType::FirstStrike => K::FirstStrike,
            CounterType::DoubleStrike => K::DoubleStrike,
            CounterType::Hexproof => K::Hexproof,
            CounterType::Indestructible => K::Indestructible,
            CounterType::Menace => K::Menace,
            CounterType::Reach => K::Reach,
            CounterType::Vigilance => K::Vigilance,
            CounterType::Haste => K::Haste,
            // CR 122.1b names fifteen keywords; none of these is one. The
            // three replacement counters are emphatically not keyword counters
            // — an indestructible counter grants a keyword and a shield counter
            // creates a replacement effect, and conflating them would give a
            // shielded permanent permanent protection instead of one use.
            CounterType::PlusOnePlusOne
            | CounterType::MinusOneMinusOne
            | CounterType::Loyalty
            | CounterType::Charge
            | CounterType::Growth
            | CounterType::Poison
            | CounterType::Energy
            | CounterType::Shield
            | CounterType::Stun
            | CounterType::Finality => return None,
        })
    }
}

/// Color change description for ChangeColor primitive (layer 5).
///
/// Three operations map 1:1 to the three `EffectModification` variants:
/// - `Add(Color)` → `AddColor(Color)` — adds a color without removing existing ones
/// - `Set(HashSet<Color>)` → `SetColors(HashSet<Color>)` — replaces all colors
/// - `RemoveAll` → `RemoveAllColors` — makes the object colorless
#[derive(Debug, Clone, PartialEq)]
pub enum ColorChange {
    /// Add a single color (e.g. "becomes blue in addition to its other colors")
    Add(Color),
    /// Set colors to exactly this set (e.g. "becomes red" = Set({Red}))
    Set(std::collections::HashSet<Color>),
    /// Remove all colors (e.g. "becomes colorless")
    RemoveAll,
}

/// Type change description for ChangeType primitive (layer 4).
///
/// Supports both additive/subtractive operations and overwrite ("set") operations.
/// When a `set_*` field is `Some`, it takes priority over the corresponding
/// add/remove fields. A single card effect can combine these
/// (e.g., "becomes an artifact creature" sets types while adding subtypes).
#[derive(Debug, Clone, PartialEq)]
pub struct TypeChange {
    pub add_types: Vec<crate::types::card_types::CardType>,
    pub remove_types: Vec<crate::types::card_types::CardType>,
    /// If Some, replaces all card types with this set (ignores add_types/remove_types).
    pub set_types: Option<crate::types::card_types::CardTypes>,
    pub add_subtypes: Vec<crate::types::card_types::Subtype>,
    pub remove_subtypes: Vec<crate::types::card_types::Subtype>,
    /// If Some, sets the subtypes as CR 205.1a does, replacing those from each
    /// set it names (ignores add_subtypes/remove_subtypes).
    pub set_subtypes: Option<crate::types::card_types::Subtypes>,
    pub add_supertypes: Vec<crate::types::card_types::Supertype>,
    pub remove_supertypes: Vec<crate::types::card_types::Supertype>,
    /// If Some, replaces all supertypes with this set (ignores add_supertypes/remove_supertypes).
    pub set_supertypes: Option<std::collections::HashSet<crate::types::card_types::Supertype>>,
}

impl TypeChange {
    /// Changes nothing: the base a literal names its one axis over.
    pub const NONE: TypeChange = TypeChange {
        add_types: Vec::new(),
        remove_types: Vec::new(),
        set_types: None,
        add_subtypes: Vec::new(),
        remove_subtypes: Vec::new(),
        set_subtypes: None,
        add_supertypes: Vec::new(),
        remove_supertypes: Vec::new(),
        set_supertypes: None,
    };

    /// "[It] is a [type] in addition to its other types" (CR 205.1b): each
    /// listed supertype, card type and subtype added, and every other kept.
    /// The lists run in the order a type line prints them (CR 205.4a), so
    /// Super-Soldier Serum's "a legendary Soldier" is
    /// `adding(&[Legendary], &[], &[Soldier])`.
    pub fn adding(supertypes: &[crate::types::card_types::Supertype], types: &[crate::types::card_types::CardType], subtypes: &[crate::types::card_types::Subtype]) -> TypeChange {
        TypeChange { add_types: types.to_vec(), add_subtypes: subtypes.to_vec(), add_supertypes: supertypes.to_vec(), ..TypeChange::NONE }
    }

    /// CR 613.1d — the layer 4 modifications this change makes, axis by axis,
    /// a `set_*` taking the place of its axis' adds and removes. One lowering
    /// for `Primitive::ChangeType` and a [`CharacteristicEdit::Types`], so the
    /// two say the same thing the same way.
    pub(crate) fn modifications(&self) -> Vec<crate::engine::layers::types::EffectModification> {
        use crate::engine::layers::types::EffectModification;
        let mut mods = Vec::new();
        match &self.set_types {
            Some(set) => mods.push(EffectModification::SetTypes(*set)),
            None => {
                mods.extend(self.add_types.iter().map(|t| EffectModification::AddType(*t)));
                mods.extend(self.remove_types.iter().map(|t| EffectModification::RemoveType(*t)));
            }
        }
        match &self.set_subtypes {
            Some(set) => mods.push(EffectModification::SetSubtypes(set.clone())),
            None => {
                mods.extend(self.add_subtypes.iter().map(|s| EffectModification::AddSubtype(s.clone())));
                mods.extend(self.remove_subtypes.iter().map(|s| EffectModification::RemoveSubtype(s.clone())));
            }
        }
        match &self.set_supertypes {
            Some(set) => mods.push(EffectModification::SetSupertypes(set.clone())),
            None => {
                mods.extend(self.add_supertypes.iter().map(|s| EffectModification::AddSupertype(*s)));
                mods.extend(self.remove_supertypes.iter().map(|s| EffectModification::RemoveSupertype(*s)));
            }
        }
        mods
    }
}

/// One edit to one characteristic (`replacement-architecture.md` §3.5).
/// Where it is made decides whether it is copiable, never the edit:
/// made as a permanent enters it is not (CR 707.2's last sentence), and made
/// inside a copy it is (CR 707.9b). An arm lands with its first placement's
/// consumer, so the list is the arms something applies.
#[derive(Debug, Clone, PartialEq)]
pub enum CharacteristicEdit {
    /// Layer 4 — Master Biomancer's "as a Mutant in addition to its other
    /// types". Inside a copy: Copy Artifact's "it's an enchantment in
    /// addition to its other types", Spark Double's "it isn't legendary".
    Types(TypeChange),
    /// "It has [ability]" — Phantasmal Image's "it has 'When this creature
    /// becomes the target of a spell or ability, sacrifice it'". Its authored
    /// `is_characteristic_defining` stands: CR 604.3a(2) counts an ability "acquired
    /// ... as the result of a copy effect".
    GainsAbility(crate::objects::card_data::AbilityDef),
    /// "Except it has this ability" — Cryptoplasm, Dimir Doppelganger, and
    /// every "this creature becomes a copy" that keeps the ability that did
    /// it. [`Self::GainsAbility`] of the ability resolving, which a card
    /// cannot write as data, since the def would contain itself. Only a
    /// resolution's copy has one, and it is made a `GainsAbility` at the
    /// capture.
    GainsThisAbility,
    /// "It has flying" — Mockingbird.
    GainsKeyword(KeywordFlag),
    /// "It's 7/7" — Quicksilver Gargantuan: base power and toughness.
    PowerToughness(i32, i32),
    /// "Its name is Sakashima the Impostor".
    Name(String),
}

impl CharacteristicEdit {
    /// Does this edit only add, "in addition to" what is there? An adding
    /// edit can turn a filter leaf only from not matching to matching, which
    /// is the direction the feeds table's order question never asks about
    /// (`replacement-architecture.md` §3.5). CR 707.9d reads the same fact:
    /// an adding edit inside a copy drops no characteristic-defining ability.
    pub fn adds(&self) -> bool {
        match self {
            CharacteristicEdit::Types(change) => {
                change.set_types.is_none()
                    && change.set_subtypes.is_none()
                    && change.set_supertypes.is_none()
                    && change.remove_types.is_empty()
                    && change.remove_subtypes.is_empty()
                    && change.remove_supertypes.is_empty()
            }
            CharacteristicEdit::GainsAbility(_)
            | CharacteristicEdit::GainsThisAbility
            | CharacteristicEdit::GainsKeyword(_) => true,
            CharacteristicEdit::PowerToughness(..) | CharacteristicEdit::Name(_) => false,
        }
    }

    /// Can an "enters as" effect make this edit? The vocabulary has two uses
    /// (`replacement-architecture.md` §3.5): an edit a permanent enters as,
    /// like Master Biomancer's Mutant, applied at the edit's own layer from
    /// then on; and an edit inside a copy, like Spark Double's "isn't
    /// legendary", made on the copied values. Only `Types` has the first use
    /// built. The other arms exist for copy exceptions and no card enters
    /// as one yet, so `evaluate_enter_template` refuses an entry edit that
    /// makes one, rather than let it do nothing.
    pub fn has_entry_placement(&self) -> bool {
        matches!(self, CharacteristicEdit::Types(_))
    }

    /// What this edit does at each layer, as the board pass applies it to the
    /// permanent that entered with it.
    pub(crate) fn modifications(
        &self,
    ) -> Vec<(crate::engine::layers::types::Layer, crate::engine::layers::types::EffectModification)> {
        use crate::engine::layers::types::Layer;
        match self {
            CharacteristicEdit::Types(change) => {
                change.modifications().into_iter().map(|m| (Layer::Layer4Type, m)).collect()
            }
            CharacteristicEdit::GainsAbility(_)
            | CharacteristicEdit::GainsThisAbility
            | CharacteristicEdit::GainsKeyword(_)
            | CharacteristicEdit::PowerToughness(..)
            | CharacteristicEdit::Name(_) => {
                debug_assert!(false, "{self:?} has no entry placement, and the entry door refuses it");
                Vec::new()
            }
        }
    }
}

/// CR 707.9 — one exception to a copy effect. One arm per sub-rule that
/// permits one, so a new arm needs a new rule, and a new card is data
/// (`copy-effects-architecture.md` §4.1a).
#[derive(Debug, Clone, PartialEq)]
pub enum CopyException {
    /// 707.9a–b: one edit to one characteristic, and the result is part of
    /// the copy's copiable values, so a copy of the copy has it too.
    Modifies(CharacteristicEdit),
    /// 707.9c: "it doesn't copy that creature's color": Vesuvan
    /// Doppelganger, the only printed card that uses it. The copy keeps its
    /// own value.
    DoesNotCopy(Characteristic),
    /// 707.9e: "an additional effect rather than a modification of the
    /// affected object's characteristics": a status or counters on the
    /// entry. A later copy in the same entry takes it back. An edit here is
    /// refused: it is `Modifies`.
    Additionally(crate::types::replacement::EnterModsTemplate),
    /// 707.9f: these apply only if the copy, checked without them, matches.
    /// Spark Double's "if it's a creature". Not nested: `ObjectFilter::And`
    /// already says "if it's both".
    If(ObjectFilter, Vec<CopyException>),
}

impl CopyException {
    /// Hand `f` every ability this exception gives the copy: the leg of
    /// `Effect::for_each_ability_def_mut` into a copy exception.
    /// `CardDataBuilder::build` is the caller, and it writes each def's
    /// printed id and instances of "target", which is why the def is `&mut`.
    /// The closure is `FnMut` because it counts the ordinal the ids derive
    /// from, and it is passed as `&mut` so that one closure, and one count,
    /// runs through every nested call.
    pub fn for_each_ability_def_mut(&mut self, f: &mut impl FnMut(&mut crate::objects::card_data::AbilityDef)) {
        match self {
            CopyException::Modifies(CharacteristicEdit::GainsAbility(def)) => {
                f(def);
                def.effect.for_each_ability_def_mut(f);
            }
            CopyException::If(_, inner) => {
                for exception in inner {
                    exception.for_each_ability_def_mut(f);
                }
            }
            CopyException::Modifies(_) | CopyException::DoesNotCopy(_) | CopyException::Additionally(_) => {}
        }
    }
}

/// A characteristic a copy can decline to copy (CR 707.9c). An arm lands
/// with a card that names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Characteristic {
    /// Vesuvan Doppelganger's.
    Color,
}

/// Which role a `Primitive::Copy`'s own recipients play, and where the other
/// role comes from (CR 707.4).
///
/// **One arm per role binding, not per card**, and the printed corpus needs
/// both because cards bind the atom's target to opposite ends of the same
/// sentence: Cytoshape targets the permanent that *becomes* a copy, Mirrorweave
/// and Mirrorform target the one being copied.
///
/// Rejected: a `{ from, to }` product of two enums. Two of its four
/// combinations are nonsense — a recipient copying itself, and "each other"
/// with no donor to be other than — and an unreachable state is how an arm
/// eventually gets written for one.
#[derive(Debug, Clone, PartialEq)]
pub enum CopyRoles {
    /// The recipients become copies of a permanent **chosen** as the effect
    /// resolves (CR 707.4). A choice, not a target: hexproof and shroud do not
    /// apply, and nothing fizzles if it leaves. Cytoshape, Polymorphous Rush.
    RecipientsCopyChosen(SelectionFilter),
    /// The atom's recipient supplies the values and the object whose
    /// ability this is becomes a copy of it: "you may have this creature
    /// become a copy of another target creature" (Cryptoplasm). The family's
    /// usual shape, alongside Vesuvan Doppelganger's upkeep and Lazav's.
    ThisObjectCopiesRecipient,
    /// The atom's target supplies the values, and every permanent matching
    /// `filter` becomes a copy of it. Mirrorweave, Mirrorform.
    FilteredCopyRecipient {
        /// Which permanents become copies, evaluated as the effect begins to
        /// apply and then locked (CR 611.2c).
        filter: ObjectFilter,
        /// **Whether the donor is excluded, and it is data because the cards
        /// disagree.** Mirrorweave says "each **other** creature"; Mirrorform
        /// says "each nonland permanent you control", which *includes* the
        /// target whenever you control it.
        ///
        /// A permanent copying *itself* is very nearly a no-op — the capture
        /// is its own post-layer-1 state, so applying it changes nothing at the
        /// instant it is made. Not exactly one, and CR-correctly so: the row
        /// has its own `Duration`, so it holds those values after an earlier
        /// copy row would have expired.
        exclude_donor: bool,
    },
}

// ---------------------------------------------------------------------------
// Primitives — atomic game actions (rule 610, 701)
// ---------------------------------------------------------------------------

/// What an effect does when it resolves (one-shot effects, rule 610).
///
/// Each variant is a single atomic game action. Complex effects are built
/// by combining primitives via the `Effect` combinator enum.
#[derive(Debug, Clone, PartialEq)]
pub enum Primitive {
    // === Zone movement (rule 701) ===
    /// Destroy a permanent (rule 701.8) — respects indestructible/regenerate.
    /// `cant_be_regenerated` is the card's "It can't be regenerated": no
    /// regeneration shield is applied to this destruction (CR 701.19c), and
    /// the clause ends with it.
    Destroy { cant_be_regenerated: bool },
    /// Exile an object (rule 701.13)
    Exile,
    /// CR 610.3 — "exile [it] until [a specified event occurs]": the exile,
    /// and the return it waits to make, which CR 610.3 creates immediately
    /// after the event and which uses no stack. The event is read as a
    /// trigger arm is: "until this leaves the battlefield" is a leaving of
    /// `TriggerSubject::ThisObject`, Palace Jailer's "until an opponent
    /// becomes the monarch" a designation's arm. If the event has already
    /// happened since the spell was cast or the ability triggered (610.3a,
    /// 610.3b), nothing moves.
    ExileUntil {
        until: Box<crate::types::triggers::TriggerEvent>,
        /// The target the event refers to as `TriggerSubject::Referred`,
        /// "until target enchantment you control leaves the battlefield"
        /// (Calix, Destiny's Hand): an `EffectRecipient::Target` declared
        /// after the instruction's own, so it is announced and re-checked (CR
        /// 608.2b) as any target is.
        refers_to: Option<EffectRecipient>,
        under: ReturnUnder,
    },
    /// Sacrifice (CR 701.21a): "its controller moves it from the battlefield
    /// directly to its owner's graveyard". The recipient is the permanent, as
    /// [`Self::Destroy`]'s is: `ThisObject` for "sacrifice this enchantment",
    /// `Triggering(..)` for "sacrifice that creature", and
    /// [`EffectRecipient::ChosenBy`] for an edict's "a creature of their
    /// choice", whose count is a ceiling (CR 101.3).
    ///
    /// The player who sacrifices is the chooser, or for a named permanent the
    /// resolution's controller, and a permanent that player doesn't control is
    /// not sacrificed. When nothing is, the atom answers CR 118.12's `Cant`:
    /// Standstill exiled before its trigger resolves, a stolen source, an empty
    /// choice. One resolution's sacrifices are one batch (CR 101.4), which is
    /// what a second permanent makes observable.
    Sacrifice,
    /// Return to owner's hand ("bounce")
    ReturnToHand,
    /// Return to the battlefield from wherever it is, under the control
    /// [`ReturnUnder`] says (CR 610.3c's owner unless the card says
    /// otherwise), "with a -1/-1 counter on it" as `counters` says (CR
    /// 122.6, persist's and undying's return). Every object one resolution
    /// returns enters as one event, and an Aura chooses what it enchants as it
    /// enters (CR 303.4f).
    ReturnToBattlefield {
        under: ReturnUnder,
        counters: Vec<crate::types::replacement::EntryCounters>,
        /// "Return it to the battlefield tapped": the returning effect's own
        /// word on how it enters, as a token's `enters_tapped` is.
        tapped: bool,
        /// "Tapped and attacking" (CR 508.4): Phoenix Chick's "return this card
        /// from your graveyard to the battlefield tapped and attacking".
        attacking: Option<EntersAttacking>,
    },
    /// Put on top of owner's library
    PutOnTopOfLibrary,
    /// Put on bottom of owner's library
    PutOnBottomOfLibrary,
    /// Shuffle into owner's library
    ShuffleIntoLibrary,
    /// Shuffle a library (CR 701.24a). Whose is the recipient's: `Controller`
    /// is "shuffle your library", `Implicit` the source's **owner's** — the
    /// rider of "shuffle it into its owner's library" once the substitute
    /// has made the move (Darksteel Colossus), where "it" is the source — and
    /// a target is a player or an object standing for its owner. Proposes
    /// `GameAction::ShuffleLibrary`.
    ShuffleLibrary,
    /// Mill N cards (rule 701.17)
    Mill(AmountExpr),
    /// Put the top N cards of the recipient's library into their hand without
    /// drawing them (CR 121.5): a zone change and never a draw, so no draw
    /// trigger fires and no draw replacement applies. An empty library does
    /// nothing, where a draw from it is CR 704.5b's loss.
    PutTopCardsIntoHand(AmountExpr),
    /// Discard N cards (rule 701.9), chosen as [`DiscardChooser`] says.
    ///
    /// The recipient is who discards — `EffectRecipient::Target` on a player
    /// for Mind Rot's and Hymn to Tourach's "target player discards two
    /// cards". The amount is a ceiling: CR 101.3 does as much as it can, so a
    /// hand shorter than the count discards the whole hand.
    Discard(AmountExpr, DiscardChooser),

    // === Damage & life ===
    /// Deal damage (rule 120).
    ///
    /// A struct variant because of the field: CR 615.12's "the damage can't be
    /// prevented" is a property of the event this primitive proposes, so the
    /// primitive is where the card says it. A card file says it by the word
    /// it picks, `deal_damage` or `deal_damage_that_cant_be_prevented`, never
    /// by a default: nine cards in the whole game print the clause, and a
    /// default would let the tenth forget it silently.
    DealDamage {
        amount: AmountExpr,
        /// Pinpoint Avalanche's last sentence. Becomes
        /// `GameAction::DealDamage::unpreventable` on every member of the
        /// batch this proposes.
        unpreventable: bool,
    },
    /// Gain life
    GainLife(AmountExpr),
    /// Lose life
    LoseLife(AmountExpr),
    /// CR 119.5 — "your life total becomes N": the player gains or loses the
    /// difference, proposed as a `GainLife` or a `LoseLife` so that both
    /// replacement families and every "can't gain life" see it. Rhox
    /// Faithmender's ruling — "becomes 10" from 3 becomes 17 — and Skullcrack's
    /// — "becomes N" higher than the current total does nothing — both fall
    /// out of that rather than being coded.
    SetLifeTotal(AmountExpr),

    // === The game's end (CR 104.2b, 104.3e) ===
    /// "Target player loses the game" — a `GameAction::PlayerLoses` caused by
    /// the effect, so it can be replaced or refused like a state-based loss.
    LoseGame,
    /// "You win the game" — a `GameAction::PlayerWins`.
    WinGame,

    // === Card flow ===
    /// Draw N cards
    DrawCards(AmountExpr),
    /// Scry N (rule 701.22) — one `GameAction::Scry` for the recipient.
    ///
    /// The whole keyword action is the performer's: it looks, asks, and
    /// reorders the library, proposing no zone change (CR 701.22 moves no card
    /// between zones).
    Scry(AmountExpr),
    /// Surveil N (rule 701.25)
    Surveil(AmountExpr),

    // === Turn structure (rule 500.7) ===
    /// Take an extra turn after this one (CR 500.7).
    ///
    /// **The turn queue's only producer**, and it schedules rather than
    /// mutates: the extra turn is an entry on `GameState::turn_queue`, and the
    /// turn itself is proposed as a `GameAction::BeginTurn` when the drainer
    /// reaches it — which is what lets a skip replace it (CR 614.10a's "the
    /// first occurrence that isn't skipped").
    ///
    /// "The most recently created turn will be taken first" is the push: the
    /// queue is a stack, so two of these resolving in one turn are taken in
    /// the reverse of the order they resolved, which is Time Walk's own ruling.
    ///
    /// The recipient names the player, which is `Controller` for every printed
    /// card in reach ("take an extra turn"). CR 500.7's other sentence — extra
    /// turns for *several* players are added in APNAP order — has no producer,
    /// because no recipient this primitive accepts resolves to more than one
    /// player; the first that does adds the sort and says so.
    ExtraTurn,

    /// Extra phases, spliced into **this** turn directly after the one the
    /// effect resolved in (CR 500.8).
    ///
    /// A `Vec` rather than one phase, because one effect creates a run of them
    /// — Aggravated Assault's *"an additional combat phase followed by an
    /// additional main phase"* is one resolution and two phases, and their
    /// printed order has to be the order they are spliced in rather than an
    /// accident of which of two splices ran second.
    ///
    /// > 500.8. ... If a phase or step is created after the current one, ...
    /// > if multiple extra phases are created after the same phase, the most
    /// > recently created phase will occur first.
    ///
    /// That last sentence needs no comparator: a later splice at the same
    /// index pushes the earlier one further back, which is the ordering the
    /// rule describes — the same shape CR 500.7's "most recently created turn"
    /// turned out to be `Vec::pop` for.
    ///
    /// Scheduling and not a board mutation, as [`Self::ExtraTurn`] is: each
    /// spliced phase becomes a `GameAction::BeginPhase` proposal when the
    /// drainer reaches it, which is what a skip replaces (CR 614.10).
    ExtraPhases { phases: Vec<PhaseType>, after: ExtraPhasesAfter },

    // === Delayed triggered abilities (rule 603.7) ===
    /// Create a delayed triggered ability (CR 603.7, 610.2): "at the
    /// beginning of the next end step, ...", "when this creature leaves the
    /// battlefield, ...". Registered, not performed: nothing happens until
    /// its event, and the registry entry is what the dispatcher asks.
    ///
    /// The template is the card's; the source, the controller and X are the
    /// creating instant's (CR 603.7d–f, 107.3n), read off the resolution:
    /// an ability's source (`ResolutionContext::ability_source`), else the
    /// resolving spell or the replacement's object. The recipient is
    /// `Controller`, and names nothing the trigger reads.
    CreateDelayedTrigger(Box<crate::types::triggers::DelayedTriggerTemplate>),

    // === Mana ===
    /// Produce mana (for mana abilities, rule 605)
    ProduceMana(ManaOutput),

    // === Counters ===
    /// Put `amount` `counter` counters on each recipient permanent
    /// (CR 122.1).
    ///
    /// `by` is who puts them on — the fact Vorinclex, Monstrous Raider reads
    /// off `GameAction::AddCounters::by`. `PlayerRef::You` is the effect's
    /// controller, which is every printed one-shot and is written out rather
    /// than defaulted; anything else is an effect whose text names another
    /// player, Bold Plagiarist's "*they* put the same number and kind of
    /// counters on this creature" — the opponent puts counters on a creature
    /// they do not control, and neither the effect's controller nor the
    /// object's is the answer. Resolved at resolution (`resolve_player_ref`):
    /// `You` the controller, `Player` itself, `Owner` the source's owner,
    /// `Opponent` the resolution's player target or the only opponent.
    AddCounters {
        counter: CounterType,
        amount: AmountExpr,
        by: PlayerRef,
    },
    /// Remove N counters of a type from target
    RemoveCounters(CounterType, AmountExpr),
    /// A player gets `amount` `counter` counters — Oracle's verb for a player
    /// ("you get {E}{E}", "that player gets a poison counter"), and its own
    /// primitive because [`Self::AddCounters`] resolves its recipient as
    /// permanents and one primitive answering for both would make
    /// `EffectRecipient::Controller` mean two things. The recipient is
    /// resolved as `GainLife`'s is; `by` as [`Self::AddCounters`]'s.
    GetCounters {
        counter: CounterType,
        amount: AmountExpr,
        by: PlayerRef,
    },

    // === Tokens ===
    /// Create N tokens (CR 701.7a) — resolved as one
    /// `GameAction::CreateTokens` carrying the def N times, so CR 614.16's
    /// doublers see one event and the N entries are one batch.
    CreateToken(TokenDef, AmountExpr),

    // === Regeneration (rule 701.19) ===
    /// Regenerate a permanent (CR 701.19a).
    ///
    /// A *keyword action*, not a shorthand: CR 701.19a spells out what it means
    /// and the engine implements that text rather than a paraphrase — "the next
    /// time [permanent] would be destroyed this turn, instead remove all damage
    /// marked on it and its controller taps it. If it's an attacking or
    /// blocking creature, remove it from combat."
    ///
    /// A keyword action rather than a [`Self::CreateReplacement`] because the
    /// rule spells out the whole def — duration, rewrite and rider — and the
    /// engine builds it once here rather than asking each card to spell it
    /// again.
    Regenerate,

    // === Replacement and prevention effects from a resolution (CR 614.3, 615.7) ===
    /// A resolving spell or ability creates a replacement or prevention effect
    /// with a duration — Mending Hands' "prevent the next 4 damage that would
    /// be dealt to any target this turn", Safe Passage's "prevent all damage
    /// that would be dealt to you and creatures you control this turn".
    ///
    /// **The third instance of one pattern**, beside [`Self::Restrict`] and
    /// `cost-architecture.md`'s `ModifyCost`: a def the card authors, a
    /// `Duration` the card authors (CR 608.2c hands scope to a human reader, so
    /// no engine may infer it — `cant-effects-architecture.md` §9 finding 1),
    /// and a registry row carrying controller and turn that expires through the
    /// CR 514.2 hooks the registry already runs. A prevention effect *is* a
    /// `ReplacementDef` whose rewrite prevents (CR 615.1 opens "like
    /// replacement effects"), so there is no second def type for it.
    ///
    /// **What the resolution fills in follows [`Self::Regenerate`] and
    /// [`Self::Restrict`].** With a `Target`/`Choose` recipient, one row per
    /// resolved target, the authored empty `Fixed` filled with that object or
    /// player. With a `FilteredPermanents` recipient, one row per matching
    /// permanent at resolution — CR 615.11's "creates a prevention shield for
    /// each applicable creature when the spell or ability … resolves", so a
    /// creature that enters afterwards has none. With an `Implicit` recipient,
    /// the def as authored: a `Filter` and/or a `PlayerSet`, evaluated at each
    /// event, which is Safe Passage's ruling that creatures entering after it
    /// resolved are covered.
    ///
    /// The row keeps the resolution's targets. A rider that must act on "the
    /// thing this effect targeted at resolution" rather than on the event's
    /// subject — Divine Deflection's "deals that much damage to any target",
    /// chosen at cast — has nowhere else to read them from
    /// (`codebase-state.md` item 90).
    ///
    /// The [`PatternFill`] is the other half of "what the resolution fills
    /// in", and it is a *third* argument rather than a recipient because the
    /// recipient is spoken for: Circle of Protection: Red's row is about
    /// **you**, and the source it chooses is a fact about the events it
    /// watches. See that type.
    CreateReplacement(
        Box<crate::types::replacement::ReplacementDef>,
        Duration,
        PatternFill,
    ),

    // === "Can't" effects (CR 101.2, 614.17) ===
    /// A resolving spell or ability creates a CR 101.2 prohibition.
    ///
    /// **The `Duration` is authored, never inferred, and that is the whole
    /// point of it being an argument.** CR 608.2c says of "Destroy target
    /// creature. It can't be regenerated" that later text modifies the meaning
    /// of earlier text, and instructs the reader to "apply the rules of English
    /// to the text" — scope determination handed to a human. Two cards with
    /// identical restriction text can have different scopes because of the
    /// sentence before them, so no engine can derive this
    /// (`cant-effects-architecture.md` §9 finding 1). Same reason
    /// [`Self::ModifyPowerToughness`] takes one.
    ///
    /// `ObjectSet::Fixed` inside the def is how a card names its resolved
    /// targets; the primitive does not fill it in, because a restriction on
    /// *players* ("players can't gain life this turn") has no targets to fill.
    Restrict(crate::types::restriction::RestrictionDef, Duration),

    // === Combat ===
    /// Remove a permanent from combat (CR 506.4).
    ///
    /// Half of CR 701.19a's regeneration rider. Not a zone change and not
    /// CR 614-observable: no card replaces "is removed from combat", so it has
    /// no `GameAction` and writes `PermanentState` directly, the way the
    /// cleanup step's damage wipe does.
    RemoveFromCombat,
    /// CR 509.1h's "an effect says that it becomes blocked": an unblocked
    /// attacking creature becomes a blocked creature that no creature blocks
    /// ("target unblocked attacking creature becomes blocked"). One already
    /// blocked stays as it is, and is announced as nothing (CR 603.2e).
    BecomeBlocked,

    /// Remove all damage marked on a permanent (CR 120.3, the CR 514.2 wipe's
    /// on-demand form).
    ///
    /// The other half of CR 701.19a's rider, and the half that makes
    /// regeneration mean anything: without it a regenerated creature meets
    /// CR 704.5g again on the very next state-based check, spends nothing
    /// (the shield is `Uses::Once` and already gone), and dies.
    RemoveAllDamage,

    /// Attach the source permanent to the target (CR 701.3a) — Equip's verb,
    /// "[Cost]: Attach this permanent to target creature you control"
    /// (CR 702.6a).
    ///
    /// The *attachment* is the resolving ability's source permanent
    /// (`ResolutionContext::ability_source`), the *host* is the recipient.
    /// Legality is the recipient's job: CR 608.2b re-checks the target against
    /// the filter it was chosen under, which is how "creature you control"
    /// at resolution (CR 301.5b) and "doesn't move" against a non-creature
    /// (CR 701.3b) both fall out with no second check here. Attaching to the
    /// host it is already on does nothing (CR 701.3b), which the performer
    /// decides — it is the transition that gets a timestamp (CR 613.7e) and an
    /// event, not the state.
    Attach,
    /// Two creatures fight (rule 701.14)
    Fight,
    /// Tap a permanent (rule 701.26)
    Tap,
    /// Untap a permanent (rule 701.26)
    Untap,

    // === Continuous effect primitives (applied via layer system) ===
    /// Set power/toughness to specific values (layer 7b)
    SetPowerToughness(AmountExpr, AmountExpr, Duration),
    /// Modify power/toughness by +X/+Y (layer 7c)
    ModifyPowerToughness(AmountExpr, AmountExpr, Duration),
    /// Switch power and toughness (layer 7d)
    SwitchPowerToughness(Duration),
    /// Grant a keyword flag (layer 6).
    ///
    /// **Named for what it carries, not for what a card says.** Puresteel
    /// Paladin's "Equipment you control have equip {0}" grants a keyword, and it
    /// is a `GrantAbility`, not this — because `equip {0}` is an activated
    /// ability with a cost and `KeywordFlag` holds no cost. Only the CR 702
    /// keywords whose entire meaning is their presence live in `KeywordFlag`,
    /// and this variant reaches exactly those. If the keyword you want is not in
    /// that enum, that is the answer, not an omission: use `GrantAbility` with
    /// a fully parameterized `AbilityDef`. See `KeywordFlag` for the map.
    GrantKeywordFlag(KeywordFlag, Duration),
    /// Remove a keyword flag (layer 6). CR 113.10b — removing an ability
    /// removes all instances of it; a `HashSet` gives that structurally.
    ///
    /// Named `RemoveAbility` until the Layer 6 phase, which was simply wrong:
    /// it takes a `KeywordFlag`, never an ability. To remove a parameterized
    /// keyword — an equip ability, protection from a quality — use
    /// `LoseAbility` with the ability's id.
    RemoveKeywordFlag(KeywordFlag, Duration),
    /// Grant a whole ability (layer 6).
    ///
    /// The channel for one-off granted text *and* for every CR 702 keyword that
    /// is not a bare flag — equip, ward, protection, landwalk, cycling, and the
    /// ~170 others whose keyword name abbreviates an ability with a body. A card
    /// that says "gains equip {2}" comes through here, not through
    /// `GrantKeywordFlag`.
    ///
    /// Behind an `Arc` because `AbilityDef` contains an `Effect`, which contains
    /// `Primitive` — the recursion is real and needs an indirection. It also
    /// keeps `Primitive` small, since this variant is otherwise the largest,
    /// and registering the grant shares the def rather than copying it
    /// (`EffectModification::GrantAbility`).
    ///
    /// CR 604.3a(2): the granted def's `is_characteristic_defining` is cleared
    /// when it is applied, whatever the card author wrote. A Layer 6 grant is
    /// none of 604.3a(2)'s routes to a CDA — printed, granted to a token by the
    /// effect that created it, or acquired through a copy or text-changing
    /// effect.
    GrantAbility(std::sync::Arc<crate::objects::card_data::AbilityDef>, Duration),
    /// Remove one ability by id (layer 6). CR 113.10b — *all* instances of it.
    LoseAbility(crate::types::ids::AbilityId, Duration),
    /// Remove every ability and keyword (layer 6). Humility, Merfolk Trickster.
    LoseAllAbilities(Duration),
    /// Change color (layer 5)
    ChangeColor(ColorChange, Duration),
    /// Change types (layer 4)
    ChangeType(TypeChange, Duration),
    /// Layer 2: `to` gains control. "You" for every card that takes a
    /// permanent; "an opponent" (Akroan Horse) is chosen as the instruction
    /// applies (CR 608.2d), and on a static ability it is read each walk.
    GainControl { to: PlayerRef, duration: Duration },

    // === Copy effects (CR 707, layer 1a) ===
    /// One or more permanents become a copy of another (CR 707.4).
    ///
    /// The `Duration` is authored for the reason [`Self::Restrict`]'s is: CR
    /// 611.2's scope comes from the card's English, not from the mechanism. A
    /// card that states none is `Duration::Indefinite` (CR 611.2a: "it lasts
    /// until the end of the game"), which ends when its subject moves (CR
    /// 400.7), since neither expiry nor `remove_rows_ending_with` reaches it
    /// (`copy-effects-architecture.md` §5.3).
    ///
    /// The affected set is `ObjectSet::Fixed`, locked as the effect begins
    /// (CR 611.2c), and the captured values are locked with it (CR 707.2b/2c) —
    /// which is what makes a copy row independent of every other layer 1 effect
    /// and so keeps this off critical-path item 7.
    ///
    /// `except` is CR 707.9a–c's, made on the captured values as the effect
    /// begins: "except it has this ability" and the rest. 707.9e's additions
    /// and 707.9f's conditions are about an entry, so a resolution refuses them.
    Copy { roles: CopyRoles, except: Vec<CopyException>, duration: Duration },

    // === Counter spells/abilities (rule 701.6) ===
    /// Counter a spell on the stack (rule 701.6a).
    /// The countered spell is moved to its owner's graveyard.
    CounterSpell,
    /// Counter an activated or triggered ability on the stack (rule 701.6b).
    /// The countered ability ceases to exist — it is simply removed from the stack.
    CounterAbility,
    /// "Counter that spell or ability" (Frost Titan, Kira, ward): whichever
    /// the stack object it is handed is, a spell to its owner's graveyard and
    /// an ability off the stack (CR 701.6a).
    Counter,

    // === A cost paid as the effect resolves (CR 118.12) ===
    /// "You may pay {1}", "unless its controller pays {3}" (CR 118.12a), ward's
    /// (702.21a), "sacrifice this unless you sacrifice a creature": paid as the
    /// effect resolves by the chooser of the `Effect::Optional` it is the whole
    /// of, offered only when that player can pay (CR 118.3), with mana
    /// abilities activated first (CR 605.3a).
    ///
    /// `mana` is the payment's one mana component, `None` where it has none,
    /// since one payment plan splits one component's generic part. It is paid
    /// first, and `others` after it in the order written (CR 608.2c): where a
    /// card prints its mana among the rest is no order anyone sees, since the
    /// window that makes the mana runs before anything is paid. An X in
    /// `mana` is the resolving spell's or ability's (CR 107.3a, 107.3i), or,
    /// with none, its controller's choice as the payment is taken (107.3f).
    /// A `Cost::AnyAmountOfMana` among `others` is "any amount of {R}": the
    /// payer chooses how many of it they add to `mana` as they pay, which is
    /// the resolution's X. One payment chooses one amount.
    Pay {
        mana: Option<super::mana::ManaCost>,
        others: Vec<crate::types::costs::Cost>,
    },

    // === A choice made as the effect resolves (CR 608.2d) ===
    /// "Choose a number between 0 and 10", "choose a creature type", "choose
    /// up to one creature": ask for `value` as this step runs, or draw it at
    /// random, and keep the answer as its kind for the steps after it, which
    /// read it as what they act on ([`EffectRecipient::TheChosen`]), as a
    /// number ([`AmountExpr::TheChosen`]) or in a filter
    /// ([`ObjectFilter::TheChosen`]). Nothing else happens. Its atom's
    /// recipient is `Implicit`: who chooses is `how`'s.
    ///
    /// `excludes_previous_choices` is "a second player", "another", "that
    /// hasn't been chosen this way": the step is offered nothing an earlier
    /// choose step of its kind chose, nor what an earlier player it asked chose,
    /// and keeps its answers beside theirs. A step without it replaces what
    /// the earlier steps of its kind kept (`state::kept_choices`).
    ///
    /// `is_secret_choice` is "secretly chooses": each answer is kept from the other
    /// players until a later step reveals it ([`Self::RevealChoices`]), and
    /// its question says so (its own `is_secret_choice`). A seat's view is what withholds
    /// it, and until `information-model` builds one every answer is shown. A
    /// secret choice of objects is not built: it errs as the step resolves.
    ChooseValue { value: ValueChoice, how: ChosenHow, excludes_previous_choices: bool, is_secret_choice: bool },
    /// "Then those numbers are revealed", "then the choices are revealed":
    /// every answer kept as the kind that "chosen this way" reads, each with
    /// the player it is for, written as one record every player sees
    /// (`GameEvent::ChoicesRevealed`). Nothing else happens; a kind nothing
    /// chose reveals nothing.
    RevealChoices(ChoiceKind),
}

impl Primitive {
    /// The zone this verb puts what it acts on into, or `None` for a verb
    /// that moves nothing. What [`Effect::Remember`] checks a performed move
    /// against: a replacement can send the object elsewhere (Rest in Peace
    /// exiles a card bound for a graveyard, CR 903.9b sends a commander bound
    /// for a hand to the command zone), and then it is not "that card".
    pub fn moves_into(&self) -> Option<Zone> {
        match self {
            Primitive::Destroy { .. }
            | Primitive::Sacrifice
            | Primitive::Mill(_)
            | Primitive::Discard(..)
            | Primitive::CounterSpell
            | Primitive::Counter => Some(Zone::Graveyard),
            Primitive::Exile | Primitive::ExileUntil { .. } => Some(Zone::Exile),
            Primitive::ReturnToHand | Primitive::PutTopCardsIntoHand(_) => Some(Zone::Hand),
            Primitive::ReturnToBattlefield { .. } | Primitive::CreateToken(..) => Some(Zone::Battlefield),
            Primitive::PutOnTopOfLibrary | Primitive::PutOnBottomOfLibrary | Primitive::ShuffleIntoLibrary => {
                Some(Zone::Library)
            }
            Primitive::ShuffleLibrary
            | Primitive::DealDamage { .. }
            | Primitive::GainLife(_)
            | Primitive::LoseLife(_)
            | Primitive::SetLifeTotal(_)
            | Primitive::LoseGame
            | Primitive::WinGame
            | Primitive::DrawCards(_)
            | Primitive::Scry(_)
            | Primitive::Surveil(_)
            | Primitive::ExtraTurn
            | Primitive::ExtraPhases { .. }
            | Primitive::CreateDelayedTrigger(_)
            | Primitive::ProduceMana(_)
            | Primitive::AddCounters { .. }
            | Primitive::RemoveCounters(..)
            | Primitive::GetCounters { .. }
            | Primitive::Regenerate
            | Primitive::CreateReplacement(..)
            | Primitive::Restrict(..)
            | Primitive::RemoveFromCombat
            | Primitive::BecomeBlocked
            | Primitive::RemoveAllDamage
            | Primitive::Attach
            | Primitive::Fight
            | Primitive::Tap
            | Primitive::Untap
            | Primitive::SetPowerToughness(..)
            | Primitive::ModifyPowerToughness(..)
            | Primitive::SwitchPowerToughness(_)
            | Primitive::GrantKeywordFlag(..)
            | Primitive::RemoveKeywordFlag(..)
            | Primitive::GrantAbility(..)
            | Primitive::LoseAbility(..)
            | Primitive::LoseAllAbilities(_)
            | Primitive::ChangeColor(..)
            | Primitive::ChangeType(..)
            | Primitive::GainControl { .. }
            | Primitive::Copy { .. }
            | Primitive::CounterAbility
            // A sacrifice it pays is the cost's own move, which no
            // `Effect::Remember` marks.
            | Primitive::Pay { .. }
            | Primitive::ChooseValue { .. }
            | Primitive::RevealChoices(_) => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Effect — the combinator layer
// ---------------------------------------------------------------------------

/// What an ability or spell does when it resolves.
///
/// Effects are composable: `Sequence` chains multiple effects,
/// `Conditional` gates on a condition, `Modal` offers choices, etc.
/// Each leaf is an `Atom` that applies a `Primitive` to targets.
///
/// **Continuous effects** (e.g. "+3/+3 until end of turn") are modeled as
/// an `Atom` containing a continuous `Primitive` (like `ModifyPowerToughness`)
/// that registers a modifier in the GameState. The layer system (rule 613)
/// reads these modifiers to compute effective characteristics.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Apply a primitive to resolved targets
    Atom(Primitive, EffectRecipient),

    /// Execute effects in order (e.g. "deal 3 damage and draw a card"). On a
    /// static ability, the effects its one paragraph makes, of any kinds
    /// (`Effect::static_members`).
    Sequence(Vec<Effect>),

    /// "If [condition], [effect]" — intervening if (rule 603.4)
    Conditional(Condition, Box<Effect>),

    /// CR 113.6b's statement around an ability's whole effect: a static
    /// ability's "as long as this card is in your graveyard" (Wonder) or 113.6c's
    /// complement, "as long as this card isn't on the battlefield"
    /// (`ZoneSet::EVERYWHERE_BUT_BATTLEFIELD`); a triggered ability's "if this
    /// card is in your graveyard" (Bridge from Below). A fact about the
    /// ability, where it functions, and not a predicate about the game, so it
    /// is no `Condition`. At an ability's root only: `functioning_zones`
    /// places the ability by it, CR 604.2's existence check asks it of a
    /// static ability's source at every layer, and a trigger's binding takes
    /// it as the ability triggers, for the dispatch and the resolution to ask
    /// beside the intervening "if" (CR 603.4).
    FunctionsIn(ZoneSet, Box<Effect>),

    /// "[Chooser] may [effect]" (CR 603.5): asked as the effect resolves,
    /// never as the ability triggers. The chooser is `You` unless the text
    /// names another player. The answer it leaves (CR 118.12) is the choice:
    /// declined is `Doesnt`, and taken is the action's own, since CR 118.3
    /// lets no player pay a cost they can't (`triggers-architecture.md` §6.2).
    Optional { chooser: PlayerRef, effect: Box<Effect> },

    /// CR 603.7c — what this instruction acts on is what a delayed triggered
    /// ability this resolution creates afterwards refers to: Flickerwisp's
    /// "return that card", Kiki-Jiki's "sacrifice it", "when that token
    /// dies". The resolution remembers each object the instruction moved or
    /// made as the move left it (CR 400.7), so long as it went where the
    /// instruction put it, each object it acted on without moving it, and
    /// each player it named; [`EffectRecipient::Referred`] and
    /// `TriggerSubject::Referred` read them back. One instruction per
    /// resolution.
    Remember(Box<Effect>),

    /// "Choose one —" (CR 700.2). At an ability's root only, so its chosen
    /// modes' targets are announced and resolved in one order
    /// (`cards::registry`'s test refuses it anywhere else). The stack keeps
    /// it whole and records the modes chosen beside it
    /// (`StackEntry::announced`); resolution walks only those. Boxed, since
    /// its count may carry a condition.
    Modal(Box<ModalNode>),

    /// "For each [thing], [effect]"
    ForEach(ObjectSet, Box<Effect>),

    /// "Do this N times"
    Repeat(AmountExpr, Box<Effect>),

    /// CR 614/615 — this ability generates a replacement or prevention effect.
    ///
    /// On a **static** ability it produces no layer rows: `register_static_effects`
    /// skips it, and `engine::replacement::gather` discovers it by reading the
    /// source's *effective* ability list at the instant an event is proposed.
    /// That is not a shortcut — it is what makes Humility and Blood Moon strip a
    /// replacement ability for free, and it is CR 614.4's "must exist before the
    /// event" asked at the one moment that matters.
    ///
    /// A **resolving** spell or ability does not create one through this
    /// variant: CR 614.3 gives such an effect a duration ("prevent all damage
    /// that would be dealt this turn") and this carries none, so
    /// `resolve_effect` rejects it by name. The durational form is
    /// [`Primitive::CreateReplacement`], which takes the `Duration` as an
    /// argument; CR 701.19a's regeneration shield is a keyword action and
    /// comes through [`Primitive::Regenerate`], which knows its duration and
    /// builds its own def.
    ///
    /// Boxed because `ReplacementDef` carries an `Effect` of its own (the
    /// CR 615.5 rider), so the recursion is real.
    Replacement(Box<crate::types::replacement::ReplacementDef>),

    /// CR 101.2 / 614.17 — this ability states that something can't happen.
    ///
    /// The same shape as [`Self::Replacement`] and for the same reasons. On a
    /// **static** ability it produces no layer rows: `register_static_effects`
    /// skips it and `engine::restriction::is_prohibited` discovers it by reading
    /// the source's *effective* ability list at the instant the question is
    /// asked, which is what makes Humility strip a "can't" for free.
    ///
    /// A **resolving** spell or ability does not create one through this
    /// variant, because this carries no duration and CR 608.2c will not let the
    /// engine infer one (§9 finding 1). Skullcrack's "Players can't gain life
    /// this turn" comes through [`Primitive::Restrict`], which takes the
    /// `Duration` as an argument.
    ///
    /// Boxed to mirror [`Self::Replacement`] and to keep `Effect` small.
    Restriction(Box<crate::types::restriction::RestrictionDef>),

    /// CR 601.2f / 613.11 — this ability changes what spells cost to cast.
    ///
    /// The third static shape with no layer rows, and the same reasons as
    /// the two above: a cost effect has no layer (CR 613.11 applies it after
    /// all of them) and applies to no object — it applies to a *cost being
    /// determined* — so `register_static_effects` skips it and
    /// `engine::cost_determination::cost_modifications_for` reads it off the source's
    /// *effective* ability list at CR 601.2f. That read is CR 604.2's
    /// existence check, which is what makes Humility strip a tax for free.
    /// Through an "as long as" wrapper too — Trinisphere's shape — and beside
    /// other kinds in one ability, which [`Self::cost_modifications`] reads.
    ///
    /// A **resolving** spell or ability does not create one through this
    /// variant: "spells cost {1} more this turn" needs a CR 611.2a duration
    /// this carries none of (`cost-architecture.md` §3.10).
    CostModification(Box<crate::types::cost_modification::CostModificationDef>),

    /// CR 603.2d — "triggers an additional time". A static shape with no
    /// layer rows, as the three above are: it applies to no object but to
    /// how many times a triggered ability triggers, so
    /// `register_static_effects` skips it and the dispatch reads it off the
    /// source's effective ability list as it queues what a window
    /// triggered. Through an "as long as" wrapper too, and beside other kinds
    /// in one ability, which [`Self::trigger_multipliers`] reads.
    TriggerMultiplier(Box<crate::types::triggers::TriggerMultiplierDef>),

    /// CR 603 — this ability is a triggered ability: a condition, an optional
    /// intervening "if", an optional once-per-turn limit, and the effect.
    ///
    /// The fourth arm-in-the-tree shape, on an `AbilityDef` whose
    /// `ability_type` is `Triggered`. It produces no layer rows and is never
    /// resolved as written: the dispatcher reads it off the source's
    /// *effective* ability list as a batch closes (`engine::triggers`), and
    /// what reaches the stack is the def's inner `effect` with the binding
    /// beside it. Reaching this arm in `resolve_effect` is a wiring error.
    ///
    /// Behind an `Arc` because `TriggerDef` carries an `Effect` of its own, and
    /// so that a trigger's binding shares the def the dispatcher matched
    /// rather than copying it at every match.
    Triggered(std::sync::Arc<crate::types::triggers::TriggerDef>),

    // Future phases:
    // ApplyContinuous(ContinuousEffectDef),
    // Custom(CardId),  // escape hatch
}

impl Effect {
    /// Visit every `AbilityDef` nested in this effect: a granted ability
    /// (`Primitive::GrantAbility`), a created token's abilities
    /// (`Primitive::CreateToken`, and the token a replacement creates
    /// instead), and whatever a replacement's rider nests in turn. The order
    /// is the recursion's — each def, then the defs inside its own effect —
    /// and nothing reads it except as a fixed order: `CardDataBuilder::build`
    /// is the caller, numbering these after the printed list so that a def
    /// that never sits in that list still gets an id derived from the card.
    pub fn for_each_ability_def_mut(
        &mut self,
        f: &mut impl FnMut(&mut crate::objects::card_data::AbilityDef),
    ) {
        use crate::types::replacement::{GameActionTemplate, Rewrite};
        match self {
            Effect::Atom(Primitive::GrantAbility(def, _), _) => {
                // A card's defs are built before anything shares them, so
                // `make_mut` writes in place here.
                let def = std::sync::Arc::make_mut(def);
                f(def);
                def.effect.for_each_ability_def_mut(f);
            }
            Effect::Atom(Primitive::CreateToken(token, _), _) => {
                for def in &mut token.abilities {
                    f(def);
                    def.effect.for_each_ability_def_mut(f);
                }
            }
            Effect::Atom(Primitive::Copy { except, .. }, _) => {
                for exception in except {
                    exception.for_each_ability_def_mut(f);
                }
            }
            // A def the delayed trigger's effect grants or makes, which the
            // card builds with it.
            Effect::Atom(Primitive::CreateDelayedTrigger(template), _) => {
                std::sync::Arc::make_mut(&mut template.def).effect.for_each_ability_def_mut(f);
            }
            Effect::Atom(..) | Effect::Restriction(_) | Effect::CostModification(_) | Effect::TriggerMultiplier(_) => {}
            Effect::Sequence(effects) => {
                for effect in effects {
                    effect.for_each_ability_def_mut(f);
                }
            }
            Effect::Modal(node) => {
                for mode in &mut node.modes {
                    mode.effect.for_each_ability_def_mut(f);
                }
            }
            Effect::Conditional(_, effect)
            | Effect::FunctionsIn(_, effect)
            | Effect::Optional { effect, .. }
            | Effect::Remember(effect)
            | Effect::ForEach(_, effect)
            | Effect::Repeat(_, effect) => effect.for_each_ability_def_mut(f),
            Effect::Replacement(def) => {
                if let Rewrite::Instead(GameActionTemplate::CreateTokens { def: token, .. }) =
                    &mut def.rewrite
                {
                    for def in &mut token.abilities {
                        f(def);
                        def.effect.for_each_ability_def_mut(f);
                    }
                }
                if let Rewrite::EnterAsCopy(template) = &mut def.rewrite {
                    for exception in &mut template.except {
                        exception.for_each_ability_def_mut(f);
                    }
                }
                if let Some(then) = &mut def.then {
                    then.for_each_ability_def_mut(f);
                }
            }
            Effect::Triggered(def) => std::sync::Arc::make_mut(def).effect.for_each_ability_def_mut(f),
        }
    }

    /// The instances of "target" this effect declares, in printed order
    /// (CR 601.2c) — what the announcement asks for and CR 608.2b re-checks.
    ///
    /// Each `Target` atom **declares** an instance; an
    /// `EffectRecipient::SameInstanceAs` atom refers back to one and declares
    /// nothing. That is what separates Ensoul Artifact's two atoms — one
    /// instance, acted on twice — from Seeds of Strength's three clauses, which
    /// are three; written without the back-reference the two cards are the same
    /// shape, and `EffectRecipient::SameInstanceAs`'s doc has the worked
    /// comparison.
    ///
    /// **Run once per card, by `CardDataBuilder::build`**, which stores the
    /// answer on every def it reaches (`AbilityDef::instances`) and on the card
    /// (`CardData::spell_instances`). The engine reads the stored lists: the
    /// castability check asks per card in hand per priority pass, and this
    /// allocates. `cards::registry`'s test checks the stored lists against this
    /// walk. CR 603.3d will want the same walk for a triggered ability.
    ///
    /// **It stops at a `Modal` node**: CR 601.2b chooses modes before 601.2c,
    /// and an unchosen mode announces no targets (CR 700.2c), so each mode
    /// keeps its own list (`Mode::instances`) and the announcement reads the
    /// chosen modes' lists after this one.
    pub fn instances(&self) -> Vec<EffectRecipient> {
        let mut out = Vec::new();
        self.for_each_instance(&mut |recipient| {
            out.push(recipient.clone());
            true
        });
        out
    }

    /// The clause of the `ix`th instance this effect declares, found without
    /// collecting them — what a `SameInstanceAs(ix)` atom resolves against when
    /// nothing was announced (`targeting::DeclaredInstances::Effect`).
    pub fn instance(&self, ix: usize) -> Option<&EffectRecipient> {
        let mut remaining = ix;
        let mut found = None;
        self.for_each_instance(&mut |recipient| {
            if remaining == 0 {
                found = Some(recipient);
                return false;
            }
            remaining -= 1;
            true
        });
        found
    }

    /// [`Self::instances`]' walk: each declaring atom in pre-order, stopping
    /// when `f` returns `false`.
    fn for_each_instance<'a>(&'a self, f: &mut impl FnMut(&'a EffectRecipient) -> bool) -> bool {
        match self {
            Effect::Atom(primitive, recipient) => {
                let own = match recipient {
                    EffectRecipient::Target(_, _) => f(recipient),
                    // "Target player sacrifices a creature": the chooser is the instance.
                    EffectRecipient::ChosenBy(choice) => match &choice.chooser {
                        chooser @ EffectRecipient::Target(_, _) => f(chooser),
                        _ => true,
                    },
                    // A choice is made as the instruction applies (CR 608.2d).
                    _ => true,
                };
                // "Until target enchantment leaves the battlefield": the verb's
                // second instance, after its own.
                own && match primitive {
                    Primitive::ExileUntil { refers_to: Some(target), .. } => f(target),
                    // "Target opponent chooses a number": the chooser is the instance.
                    Primitive::ChooseValue {
                        how: ChosenHow { answered_by: AnsweredBy::Player(chooser @ EffectRecipient::Target(..)), .. }, ..
                    } => f(chooser),
                    _ => true,
                }
            }
            Effect::Sequence(effects) => effects.iter().all(|sub| sub.for_each_instance(f)),
            // CR 603.3d — a trigger's targets are its effect's, announced at
            // placement; item 153's note said this walk would want the arm.
            Effect::Triggered(def) => def.effect.for_each_instance(f),
            // A statement of where it functions changes nothing it targets.
            Effect::FunctionsIn(_, inner) => inner.for_each_instance(f),
            // A "may" changes nothing about what is targeted: the target is
            // chosen as the ability is put on the stack and the choice made as
            // it resolves (CR 603.3d, 603.5; Cryptoplasm's first ruling).
            Effect::Optional { effect, .. } => effect.for_each_instance(f),
            // CR 601.2c: a target under "if they don't" is announced as any
            // other is. One a kicker or a mode requires is announced only when
            // it was chosen, which a list stored on the def cannot know, so it
            // is not walked.
            Effect::Conditional(condition, effect) if !condition.names_a_casting_choice() => effect.for_each_instance(f),
            // Remembering what an instruction acts on changes nothing about
            // what it targets.
            Effect::Remember(effect) => effect.for_each_instance(f),
            _ => true,
        }
    }

    /// The modal node at this ability's root (CR 700.2), read through a
    /// trigger's def and CR 113.6b's statement: what an announcement asks the
    /// modes of. `None` for an effect with no modes.
    pub fn modal(&self) -> Option<&ModalNode> {
        match self {
            Effect::Modal(node) => Some(node),
            Effect::FunctionsIn(_, inner) => inner.modal(),
            Effect::Triggered(def) => def.effect.modal(),
            _ => None,
        }
    }

    /// [`Self::modal`], to write: an ability's words onto its modes as it is
    /// made.
    pub fn modal_mut(&mut self) -> Option<&mut ModalNode> {
        match self {
            Effect::Modal(node) => Some(node),
            Effect::FunctionsIn(_, inner) => inner.modal_mut(),
            Effect::Triggered(def) => std::sync::Arc::make_mut(def).effect.modal_mut(),
            _ => None,
        }
    }

    /// A static body and the CR 604.2 "as long as" clause around it, if
    /// there is one: the one peel [`Self::static_members`] reads through, and
    /// the clause a layer row exists under when its member carries none of
    /// its own (`RowClause::Ability`).
    pub(crate) fn with_its_condition(&self) -> (Option<&Condition>, &Effect) {
        let body = match self {
            Effect::FunctionsIn(_, inner) => inner,
            body => body,
        };
        match body {
            Effect::Conditional(condition, inner) => (Some(condition), inner),
            body => (None, body),
        }
    }

    /// The zones an ability's text states it functions in (CR 113.6b,
    /// 113.6c), when its effect says so: [`Effect::FunctionsIn`].
    pub(crate) fn stated_zones(&self) -> Option<ZoneSet> {
        match self {
            Effect::FunctionsIn(zones, _) => Some(*zones),
            _ => None,
        }
    }

    /// The effects a static body makes, each with the CR 604.2 "as long as"
    /// it exists under: one paragraph is one ability (CR 113.2c), and one
    /// ability can make effects of several kinds, as Aether Tunnel's "gets
    /// +1/+0 and can't be blocked" makes a layer change and a "can't".
    ///
    /// A body is a member, or an `Effect::Sequence` of them, perhaps inside
    /// an "as long as" and a CR 113.6b statement. A member is its own
    /// clause's when it has one ("as long as …, it can't attack. Otherwise,
    /// …"), else the whole list's. Never both: the lowering is loud on a
    /// list whose members carry their own inside one around them all, since
    /// one condition each is all a member reads.
    ///
    /// The readers below each take their own kind and leave the rest. None
    /// evaluates a condition: it is asked at each proposal, against the board
    /// as it is then, by the gather, sweep or count that reads the member.
    pub(crate) fn static_members(&self) -> impl Iterator<Item = (Option<&Condition>, &Effect)> {
        let (ability_condition, list) = self.with_its_condition();
        let members = match list {
            Effect::Sequence(members) => members.as_slice(),
            member => std::slice::from_ref(member),
        };
        members.iter().map(move |member| match member {
            Effect::Conditional(own, member) => (Some(own), &**member),
            member => (ability_condition, member),
        })
    }

    /// The cost modifications a static body makes (CR 601.2f, 613.11), each
    /// with its "as long as": read by every leg of
    /// `engine::cost_determination::cost_modifications_for`'s gate and by the
    /// gather itself, so a conditional cost effect is seen everywhere an
    /// unconditional one is.
    pub fn cost_modifications(&self) -> impl Iterator<Item = (Option<&Condition>, &crate::types::cost_modification::CostModificationDef)> {
        self.static_members().filter_map(|(condition, member)| match member {
            Effect::CostModification(def) => Some((condition, &**def)),
            _ => None,
        })
    }

    /// The replacement effects a static body makes (CR 614.1a), each with
    /// its "as long as": "as long as you control an Island, if X would
    /// happen, Y happens instead" is still a replacement effect. Each is its
    /// own effect, so CR 614.5 tracks each apart: the gather numbers them by
    /// their place in this list.
    pub fn replacements(&self) -> impl Iterator<Item = (Option<&Condition>, &crate::types::replacement::ReplacementDef)> {
        self.static_members().filter_map(|(condition, member)| match member {
            Effect::Replacement(def) => Some((condition, &**def)),
            _ => None,
        })
    }

    /// The restrictions a static body makes (CR 101.2), each with its "as
    /// long as": asked by the prohibition gate's every leg and by the sweep,
    /// which alone evaluates the condition. Arrest's "can't attack or block,
    /// and its activated abilities can't be activated" is two.
    pub fn restrictions(&self) -> impl Iterator<Item = (Option<&Condition>, &crate::types::restriction::RestrictionDef)> {
        self.static_members().filter_map(|(condition, member)| match member {
            Effect::Restriction(def) => Some((condition, &**def)),
            _ => None,
        })
    }

    /// The triggered ability's def, for an ability that is one (CR 603). Its
    /// tag says the same (`registry`'s test), and this is the one the
    /// dispatcher, the state check and the gate's filing read.
    pub fn as_trigger(&self) -> Option<&std::sync::Arc<crate::types::triggers::TriggerDef>> {
        match self {
            Effect::Triggered(def) => Some(def),
            // CR 113.6b's statement wraps the whole ability.
            Effect::FunctionsIn(_, inner) => match &**inner {
                Effect::Triggered(def) => Some(def),
                _ => None,
            },
            _ => None,
        }
    }

    /// The trigger multipliers a static body makes (CR 603.2d), each with its
    /// "as long as": asked by every leg of the dispatch's count and by the
    /// count itself, which alone evaluates the condition.
    pub fn trigger_multipliers(&self) -> impl Iterator<Item = (Option<&Condition>, &crate::types::triggers::TriggerMultiplierDef)> {
        self.static_members().filter_map(|(condition, member)| match member {
            Effect::TriggerMultiplier(def) => Some((condition, &**def)),
            _ => None,
        })
    }
}

#[cfg(test)]
mod static_members {
    use super::*;
    use crate::types::cost_modification::{CostChange, CostModificationDef};
    use crate::types::replacement::{AmountRewrite, EventPattern, ReplacementDef, Rewrite};
    use crate::types::restriction::{Restriction, RestrictionDef};
    use crate::types::triggers::TriggerMultiplierDef;

    fn layer_change() -> Effect {
        Effect::Atom(
            Primitive::ModifyPowerToughness(AmountExpr::Fixed(1), AmountExpr::Fixed(0), Duration::WhileSourceOnBattlefield),
            EffectRecipient::Host,
        )
    }
    fn replacement() -> Effect {
        Effect::Replacement(Box::new(ReplacementDef::new(EventPattern::GainLife, PlayerSet::You, Rewrite::Amount(AmountRewrite::Multiplier(2)))))
    }
    fn restriction() -> Effect {
        Effect::Restriction(Box::new(RestrictionDef::new(Restriction::Event {
            pattern: crate::types::replacement::EventPattern::GainLife,
            affected: AffectedSet::players(PlayerSet::You),
            by: None,
        })))
    }
    fn cost_modification() -> Effect {
        Effect::CostModification(Box::new(CostModificationDef::itself(CostChange::ReduceGeneric(AmountExpr::Fixed(1)))))
    }
    fn trigger_multiplier() -> Effect {
        Effect::TriggerMultiplier(Box::new(TriggerMultiplierDef { caused_by: None, abilities_of: ObjectFilter::All, additional: 1 }))
    }
    fn holds(fact: PlayerFact) -> Condition {
        Condition::Player { players: PlayerSet::You, fact }
    }

    /// CR 113.2c — one paragraph is one ability, and each kind's reader
    /// takes its members of a list and leaves the rest: a layer change beside
    /// one of each other kind, and two of one kind, which are two.
    #[test]
    fn each_reader_takes_every_member_of_its_kind_from_one_list() {
        let body = Effect::Sequence(vec![
            layer_change(),
            replacement(),
            restriction(),
            cost_modification(),
            trigger_multiplier(),
            replacement(),
        ]);
        assert_eq!(body.replacements().count(), 2);
        assert_eq!(body.restrictions().count(), 1);
        assert_eq!(body.cost_modifications().count(), 1);
        assert_eq!(body.trigger_multipliers().count(), 1);
        assert_eq!(body.static_members().count(), 6, "the layer change is a member the lowering takes");
    }

    /// CR 604.2 — a member exists under its own "as long as", or else under
    /// the one around the whole list; and a CR 113.6b statement around the
    /// ability changes neither.
    #[test]
    fn each_member_carries_its_own_as_long_as_or_the_lists() {
        let forest = holds(PlayerFact::ControlsPermanent(ObjectFilter::BySubtype(crate::types::card_types::Subtype::Land(
            crate::types::card_types::LandType::Forest,
        ))));
        let own = Effect::FunctionsIn(
            ZoneSet::BATTLEFIELD,
            Box::new(Effect::Sequence(vec![
                Effect::Conditional(forest.clone(), Box::new(restriction())),
                Effect::Conditional(Condition::Not(Box::new(forest.clone())), Box::new(replacement())),
                cost_modification(),
            ])),
        );
        assert_eq!(own.restrictions().map(|(condition, _)| condition).collect::<Vec<_>>(), vec![Some(&forest)]);
        assert_eq!(own.replacements().map(|(condition, _)| condition.cloned()).collect::<Vec<_>>(), vec![Some(Condition::Not(Box::new(forest.clone())))]);
        assert_eq!(own.cost_modifications().map(|(condition, _)| condition).collect::<Vec<_>>(), vec![None]);

        let under_one_condition = Effect::Conditional(forest.clone(), Box::new(Effect::Sequence(vec![layer_change(), trigger_multiplier()])));
        assert_eq!(under_one_condition.trigger_multipliers().map(|(condition, _)| condition).collect::<Vec<_>>(), vec![Some(&forest)]);
        assert_eq!(under_one_condition.with_its_condition().0, Some(&forest), "the layer row's clause is the list's");
    }

    /// CR 601.2d's "at least one" read into the count: the total caps the
    /// targets on every shape, and a floor past the total is refused.
    #[test]
    fn a_division_counts_no_more_targets_than_its_total() {
        let count = |among, total: u64| TargetCount::Divided(Box::new(DividedCount { among, total: AmountExpr::Fixed(total) }));
        let read = |count: TargetCount, x: u64| {
            count.bounds(&|amount| match amount {
                AmountExpr::Fixed(n) => Ok(*n),
                _ => Ok(x),
            })
        };
        let between = |fewest, most| TargetBounds { fewest, most };

        assert_eq!(read(count(TargetCount::Between(1, 3), 3), 0), Ok(between(1, 3)));
        assert_eq!(read(count(TargetCount::Between(1, 3), 7), 0), Ok(between(1, 3)), "Sundering Stroke's seven among three");
        assert_eq!(read(count(TargetCount::Between(1, 3), 2), 0), Ok(between(1, 2)), "two can't reach a third target");
        assert_eq!(read(count(TargetCount::UpTo(2), 0), 0), Ok(between(0, 0)), "zero is no target at all, and legal");
        assert_eq!(read(count(TargetCount::AnyNumber, 4), 0), Ok(between(0, 4)));
        assert_eq!(read(count(TargetCount::ExactAmount(AmountExpr::X), 8), 2), Ok(between(2, 2)));
        assert!(read(count(TargetCount::ExactAmount(AmountExpr::X), 8), 9).is_err(), "nine can't each receive one of eight");
        assert!(read(count(TargetCount::Between(1, 2), 0), 0).is_err(), "one or two can't each receive one of none");
    }
}
