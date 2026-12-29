//! Who and what an instruction acts on, as the words a card file writes in
//! an instruction's first argument.
//!
//! The file's order: CR 115's targets in 115's order, then every other
//! recipient by the rule that defines it, then the filters a recipient word
//! takes. A recipient pairs with every verb in
//! [`super::instructions`], so a new one works with all of them at once.

use crate::types::card_types::{CardType, CreatureType, Subtype, Supertype};
use crate::types::colors::Color;
use crate::types::effects::{
    AmountExpr, AnswerFilter, ObjectAntecedent, ChoiceKind, Condition, DividedCount, EffectRecipient,
    ObjectFilter, ObjectValue, PlayerAntecedent, Players, PlayerRef, PlayerSet, ObjectOrPlayerFilter, TargetCount, ValueIs,
};
use crate::types::triggers::EventRole;
use crate::types::zones::ZoneSet;

// ---------------------------------------------------------------------------
// CR 115's targets
// ---------------------------------------------------------------------------

/// "Target [something]" (CR 115.1): one instance of the word "target",
/// chosen as the spell or ability is put on the stack.
pub fn target(filter: ObjectOrPlayerFilter) -> EffectRecipient {
    targets(1, filter)
}

/// "Target creature".
pub fn target_creature() -> EffectRecipient {
    target(ObjectOrPlayerFilter::Creature)
}

/// "Target player".
pub fn target_player() -> EffectRecipient {
    target(ObjectOrPlayerFilter::Player(PlayerSet::Everyone))
}

/// "Target opponent": a player other than the controller (CR 102.2–3, 109.5).
pub fn target_opponent() -> EffectRecipient {
    target(ObjectOrPlayerFilter::Player(PlayerSet::Opponents))
}

/// "Target [permanent the filter describes]": "target land", "target
/// nonblack creature", "target permanent".
pub fn target_permanent(filter: ObjectFilter) -> EffectRecipient {
    target(ObjectOrPlayerFilter::Permanent(filter))
}

/// "Target spell" (CR 115.2's object that can't exist on the battlefield).
pub fn target_spell() -> EffectRecipient {
    target(ObjectOrPlayerFilter::Spell)
}

/// "Two target creatures": one instance of "target" naming `count` objects
/// (CR 115.3), each different.
pub fn targets(count: u32, filter: ObjectOrPlayerFilter) -> EffectRecipient {
    EffectRecipient::Target(filter, TargetCount::Exactly(count))
}

/// `total` "divided as you choose among" `among` targets matching `what`: one
/// instance of "target" (CR 115.3) whose announcement also divides (CR 601.2d).
pub fn divided_among_targeted(what: ObjectOrPlayerFilter, among: TargetCount, total: AmountExpr) -> EffectRecipient {
    EffectRecipient::Target(what, TargetCount::Divided(Box::new(DividedCount { among, total })))
}

/// A choose step's count that also splits `total` among the objects chosen,
/// at least one each as CR 601.2d divides among targets.
///
/// "[total] distributed among [among]", chosen and divided as the step runs
/// (CR 608.2d), none of them a target.
/// [`divided_among_targeted`] is the targeted one.
pub fn divided_among_chosen(among: TargetCount, total: impl Into<AmountExpr>) -> TargetCount {
    TargetCount::Divided(Box::new(DividedCount { among, total: total.into() }))
}

/// "It", "that creature", "them": what was chosen for the instance of
/// "target" at `target_index` this effect declares (CR 115.3), counted from
/// 0 across all of a spell's abilities, not each ability's own.
///
/// A second change in one sentence is
/// [`super::instructions::ContinuousChange`]'s to write, not this word's.
pub fn that_target(target_index: usize) -> EffectRecipient {
    EffectRecipient::SameTargetInstanceAs(target_index)
}

/// "It", "that creature", "its controller"'s "it": what the effect's one
/// instance of "target" chose. A card with two names which with
/// [`that_target`].
pub fn the_target() -> EffectRecipient {
    that_target(0)
}

/// "Any target" (CR 115.4): a creature, player, planeswalker or battle.
pub fn any_target() -> EffectRecipient {
    target(ObjectOrPlayerFilter::Any)
}

/// "Any other target" (CR 115.4): any target but what the targets before it
/// chose — Arc Trail's second.
pub fn any_other_target() -> EffectRecipient {
    another_target(ObjectOrPlayerFilter::Any)
}

/// "Another target [filter]", "a third target [filter]" (CR 601.2c): one more
/// instance of "target", other than what the targets before it chose.
///
/// A permanent's "another target permanent" with no target before it is other
/// than the permanent: `target_permanent(another(ObjectFilter::All))`,
/// Flickerwisp's.
pub fn another_target(filter: ObjectOrPlayerFilter) -> EffectRecipient {
    target(ObjectOrPlayerFilter::Another(Box::new(filter)))
}

// ---------------------------------------------------------------------------
// Every other recipient, by its rule
// ---------------------------------------------------------------------------

/// "Each player", in APNAP order (CR 101.4).
pub fn each_player() -> EffectRecipient {
    EffectRecipient::EachOf(Players::set(PlayerSet::Everyone))
}

/// "Each opponent", in APNAP order (CR 101.4).
pub fn each_opponent() -> EffectRecipient {
    EffectRecipient::EachOf(Players::set(PlayerSet::Opponents))
}

/// "You and that player", in APNAP order (CR 101.4): you, and the player the
/// effect's first instance of "target" names.
pub fn you_and_that_player() -> EffectRecipient {
    EffectRecipient::EachOf(Players::you_and_that_player())
}

/// "Creatures you control", "each creature": every permanent the filter
/// describes (CR 109.2), read against the effect's controller.
pub fn each(filter: ObjectFilter) -> EffectRecipient {
    EffectRecipient::FilteredPermanents(filter)
}

/// "Cards in graveyards", "creature cards in your library": every object the
/// filter describes in `zones` (CR 109.2's other zones) — a static
/// ability's recipient only.
pub fn each_in(filter: ObjectFilter, zones: ZoneSet) -> EffectRecipient {
    EffectRecipient::FilteredObjectsIn(filter, zones)
}

/// "You" (CR 109.5): the controller of the spell or ability.
pub fn you() -> EffectRecipient {
    EffectRecipient::Controller
}

/// "This creature", "this permanent", the card's own name (CR 201.5): the
/// object whose ability this is.
pub fn this_object() -> EffectRecipient {
    EffectRecipient::ThisObject
}

/// "Enchanted creature" (CR 303.4m), "equipped creature" (CR 301.5a): the
/// host, the permanent this one is attached to.
pub fn host() -> EffectRecipient {
    EffectRecipient::Host
}

/// "The player or planeswalker it's attacking" (CR 506.3), for the creature
/// `attacker` names.
pub fn what_it_is_attacking(attacker: ObjectAntecedent) -> EffectRecipient {
    EffectRecipient::AttackedBy(attacker)
}

/// The objects and players a delayed triggered ability refers to (CR
/// 603.7c): "that card", "it", "that player" on one, meaning what the
/// instruction that created the delayed trigger said it refers to
/// (`referring_to`).
pub fn referenced_objects_or_players() -> EffectRecipient {
    EffectRecipient::Referenced
}

/// "The card exiled this way", "the tokens created this way": each object
/// the instruction before this one moved or made, where the move left it.
/// What a delayed trigger made next refers to, for Flickerwisp's "return
/// that card": `create_delayed_trigger(return_it).referring_to(objects_moved_or_made_this_way())`.
/// A creature the effect only changed was not moved, and is `the_target()`.
pub fn objects_moved_or_made_this_way() -> EffectRecipient {
    EffectRecipient::MovedOrMadeThisWay
}

/// "That creature", "it" on a triggered ability: the object that played
/// `role` in the triggering event (CR 608.2c).
pub fn trigger_event_object(role: EventRole) -> EffectRecipient {
    EffectRecipient::TriggerEventObject(role)
}

// ---------------------------------------------------------------------------
// What a choose step before this one chose (CR 608.2d)
// ---------------------------------------------------------------------------
//
// One word for each thing a later step can read, each written where that kind
// of thing goes: a player or objects as what a verb acts on, a number as an
// amount, a color or a type wherever the card could print one. The step that
// chose it is `super::instructions::choose_player`, `choose_objects`,
// `choose_color` and their siblings.

/// "That player", "the chosen player": the player the last choose step of
/// players chose, while they are in the game. After "choose a second
/// player" it is the second.
pub fn the_chosen_player() -> EffectRecipient {
    EffectRecipient::TheChosen(ChoiceKind::Player)
}

/// "Each player chosen this way": every player the choose steps of players
/// chose since the last one that did not exclude previous choices, each
/// once, while in the game.
///
/// A draw and a life loss act on each; any other verb takes one player.
pub fn each_player_chosen_this_way() -> EffectRecipient {
    EffectRecipient::ChosenThisWay(ChoiceKind::Player)
}

/// "It", "that creature", "the chosen creatures": the objects chosen, each
/// while it is still the object chosen (CR 400.7), with its share where an
/// amount was divided among them.
pub fn the_chosen_objects() -> EffectRecipient {
    EffectRecipient::TheChosen(ChoiceKind::Objects)
}

/// "The chosen color", where a card could print a color: Wash Out's
/// "permanents of the color of your choice" is
/// `each(color(the_chosen_color()))`, as "red permanents" is
/// `each(color(Color::Red))`.
pub fn the_chosen_color() -> PrintedOrChosen<Color> {
    PrintedOrChosen::TheChosen
}

/// "The chosen creature type", where a card could print one: Kindred
/// Dominance's "creatures that aren't of the chosen type" is
/// `creature().other_than(creature_type(the_chosen_creature_type()))`.
pub fn the_chosen_creature_type() -> PrintedOrChosen<CreatureType> {
    PrintedOrChosen::TheChosen
}

/// "A color chosen this way", after each player chose one: any of their
/// answers, where [`the_chosen_color`] is the one a single chooser gave.
pub fn a_color_chosen_this_way() -> PrintedOrChosen<Color> {
    PrintedOrChosen::ChosenThisWay
}

/// "A type chosen this way", after each player chose one: Harsh Mercy's
/// "creatures that aren't of a type chosen this way" is
/// `creature().other_than(creature_type(a_creature_type_chosen_this_way()))`.
///
/// Any of their answers, where [`the_chosen_creature_type`] is the one a
/// single chooser gave.
pub fn a_creature_type_chosen_this_way() -> PrintedOrChosen<CreatureType> {
    PrintedOrChosen::ChosenThisWay
}

/// "The chosen card type", where a card could print one: World Queller's
/// "a permanent of their choice of that type" picks among
/// `card_type(the_chosen_card_type())`.
pub fn the_chosen_card_type() -> PrintedOrChosen<CardType> {
    PrintedOrChosen::TheChosen
}

/// A color or a type as a card names it: the one it prints, the one a
/// choose step before this step chose, or any chosen this way.
///
/// Each filter word for a quality takes any of them, as an amount takes a
/// number or "the chosen number". Authoring only: the word turns it into a
/// filter.
pub enum PrintedOrChosen<T> {
    /// The one the card prints: "red", "Goblin".
    Printed(T),
    /// "The chosen color": the one the latest choose step of its kind chose.
    TheChosen,
    /// "A color chosen this way": any the choose steps of its kind chose,
    /// back to the last that did not exclude previous choices.
    ChosenThisWay,
}

impl<T> From<T> for PrintedOrChosen<T> {
    fn from(printed: T) -> Self {
        PrintedOrChosen::Printed(printed)
    }
}

/// "All creatures in the pile of that player's choice": the objects of the
/// pile chosen, each while it is still the object separated (CR 400.7).
pub fn the_chosen_pile() -> EffectRecipient {
    EffectRecipient::TheChosen(ChoiceKind::Pile)
}

/// "In their chosen pile", in a filter: in a pile any step choosing a pile
/// chose, for whichever player.
///
/// Make an Example's "each opponent sacrifices the creatures in their chosen
/// pile" is
/// `each_opponent().sacrifice_all(creature().and(in_a_pile_chosen_this_way()))`.
pub fn in_a_pile_chosen_this_way() -> ObjectFilter {
    ObjectFilter::ChosenThisWay(ChoiceKind::Pile)
}

/// "In the other pile", "in the other piles", in a filter: in a pile a
/// separation made, and in none a step choosing a pile chose.
///
/// Bend or Break's "tap all lands in the other piles" is
/// `tap(each(land().and(in_a_pile_not_chosen_this_way())))`.
pub fn in_a_pile_not_chosen_this_way() -> ObjectFilter {
    ObjectFilter::ChosenThisWay(ChoiceKind::PileSeparation).other_than(in_a_pile_chosen_this_way())
}

/// "One of the chosen objects", in a filter: one the latest choose step of
/// objects chose, that step's alone.
///
/// Duneblast's "destroy the rest" is
/// `destroy(each(creature().other_than(one_of_the_chosen_objects())))`;
/// [`objects_chosen_this_way`] reads every step back to the last that did
/// not exclude.
pub fn one_of_the_chosen_objects() -> ObjectFilter {
    ObjectFilter::TheChosen(ChoiceKind::Objects)
}

/// "Chosen this way", in a filter: one any choose step of objects chose,
/// back to the last step that did not exclude previous choices
/// (`Effect::excluding_previous_choices`).
///
/// Slaughter the Strong's "all other
/// creatures" is `creature().other_than(objects_chosen_this_way())`, and
/// Druid of Purification's "destroy each permanent chosen this way" is
/// `destroy(each(objects_chosen_this_way()))`, where
/// [`one_of_the_chosen_objects`] reads the last step's alone.
pub fn objects_chosen_this_way() -> ObjectFilter {
    ObjectFilter::ChosenThisWay(ChoiceKind::Objects)
}

/// "With the most votes or tied for most votes", in a filter: one of the
/// objects voted for this way that no other object got more votes than.
///
/// Council's Judgment's "exile each permanent with the most votes" is
/// `exile(each(objects_with_the_most_votes()))`.
pub fn objects_with_the_most_votes() -> ObjectFilter {
    ObjectFilter::AnsweredObject(AnswerFilter::MostChosen(ChoiceKind::Objects))
}

/// "For each strength vote", "the number of truth votes", as an amount: how
/// many answers chosen this way `filter` keeps.
pub fn the_number_of_answers(filter: AnswerFilter) -> AmountExpr {
    AmountExpr::CountOfAnswers(filter)
}

/// "If time gets more votes": whether `word`, spelled as its vote offers it,
/// was voted for more often than each other word.
///
/// "If knowledge gets more
/// votes or the vote is tied", after a vote between two words, is
/// `Condition::Not` of the other word's.
pub fn gets_more_votes(word: &'static str) -> Condition {
    Condition::GetsMoreVotes(word)
}

/// "The highest number", among every number chosen this way: keeps the
/// answers no other is greater than.
///
/// A later step says what it wants of
/// them: the players ([`each_player_who_chose`]), or whether you are among
/// them ([`you_chose`]).
pub fn the_highest_number() -> AnswerFilter {
    AnswerFilter::HighestNumber
}

/// "Silence", among every word chosen this way: keeps the answers that are
/// `word`, spelled as its choose step offers it.
pub fn the_word(word: &'static str) -> AnswerFilter {
    AnswerFilter::Word(word)
}

/// "Each player with the highest number": every player in the game whose
/// answer `filter` keeps, in APNAP order (CR 101.4).
pub fn each_player_who_chose(filter: AnswerFilter) -> EffectRecipient {
    EffectRecipient::EachOf(Players::who_chose(PlayerSet::Everyone, filter))
}

/// "Each opponent who chose silence": every opponent whose answer `filter`
/// keeps, in APNAP order (CR 101.4).
pub fn each_opponent_who_chose(filter: AnswerFilter) -> EffectRecipient {
    EffectRecipient::EachOf(Players::who_chose(PlayerSet::Opponents, filter))
}

/// "Loses that much life" after "each player with the highest number": the
/// highest number chosen this way, as an amount.
pub fn the_highest_number_chosen() -> AmountExpr {
    AmountExpr::HighestNumberChosen
}

/// "If you are one of those players", after "each player with the highest
/// number": whether your answer is one `filter` keeps.
pub fn you_chose(filter: AnswerFilter) -> Condition {
    Condition::PlayerIsAmong(PlayerRef::You, Players::who_chose(PlayerSet::Everyone, filter))
}

/// "If each opponent chose silence": whether every opponent still in the
/// game gave an answer `filter` keeps, and there is one.
pub fn each_opponent_chose(filter: AnswerFilter) -> Condition {
    Condition::EachPlayerChose(Players::set(PlayerSet::Opponents), filter)
}

/// "The chosen number", "that many" after a number is chosen, as an amount:
/// Expel the Interlopers' "power greater than or equal to the chosen number"
/// is `power_at_least(the_chosen_number())`.
pub fn the_chosen_number() -> AmountExpr {
    AmountExpr::TheChosen(ChoiceKind::Number)
}

// ---------------------------------------------------------------------------
// The player who does a resolving instruction
// ---------------------------------------------------------------------------

/// "Its controller" (CR 108.4): the player who controls what `it` names as
/// the instruction applies, Mana Leak's target spell's.
///
/// A payer only until a
/// recipient can name an object's controller, and then a verb's subject too.
pub fn its_controller(it: EffectRecipient) -> PlayerRef {
    PlayerRef::ControllerOf(Box::new(it))
}

/// "That player" on a triggered ability: the player of its triggering
/// event, ward's opponent whose spell or ability targeted (CR 702.21a).
pub fn that_player() -> EffectRecipient {
    EffectRecipient::TriggerEventPlayer
}

/// "Any player" (CR 118.12a's "unless any player pays"): each player, asked
/// in APNAP order (CR 101.4) until one does. A payer only, never a verb's
/// subject: no one player draws or loses life for it.
pub fn any_player() -> PlayerRef {
    PlayerRef::AnyPlayer
}

// ---------------------------------------------------------------------------
// The filters a recipient word takes
// ---------------------------------------------------------------------------
//
// A word for each quality two cards print, in the CR's order, joined by
// `ObjectFilter::and` and `ObjectFilter::or` as the text joins them. A
// quality one card prints is the enum written out, as `ObjectFilter::All` is.

/// "Non[quality]": "nonblack" (CR 105.2), "nontoken", "nonbasic" (CR
/// 205.4c): every object `filter` does not describe.
pub fn non(filter: ObjectFilter) -> ObjectFilter {
    ObjectFilter::Not(Box::new(filter))
}

/// "Black", "red source" (CR 105.2): an object that is `which`, among any
/// others it is; or of the color a choose step chose.
pub fn color(which: impl Into<PrintedOrChosen<Color>>) -> ObjectFilter {
    match which.into() {
        PrintedOrChosen::Printed(color) => ObjectFilter::ByColor(color),
        PrintedOrChosen::TheChosen => ObjectFilter::TheChosen(ChoiceKind::Color),
        PrintedOrChosen::ChosenThisWay => ObjectFilter::ChosenThisWay(ChoiceKind::Color),
    }
}

/// "Elf", "Goblin" (CR 205.3m): an object of the creature type, or of the
/// creature type a choose step chose.
pub fn creature_type(which: impl Into<PrintedOrChosen<CreatureType>>) -> ObjectFilter {
    match which.into() {
        PrintedOrChosen::Printed(creature_type) => ObjectFilter::BySubtype(Subtype::Creature(creature_type)),
        PrintedOrChosen::TheChosen => ObjectFilter::TheChosen(ChoiceKind::CreatureType),
        PrintedOrChosen::ChosenThisWay => ObjectFilter::ChosenThisWay(ChoiceKind::CreatureType),
    }
}

/// "Artifact", "enchantment" (CR 205.2a): an object of the card type, or of
/// the card type a choose step chose.
pub fn card_type(which: impl Into<PrintedOrChosen<CardType>>) -> ObjectFilter {
    match which.into() {
        PrintedOrChosen::Printed(card_type) => ObjectFilter::ByType(card_type),
        PrintedOrChosen::TheChosen => ObjectFilter::TheChosen(ChoiceKind::CardType),
        PrintedOrChosen::ChosenThisWay => ObjectFilter::ChosenThisWay(ChoiceKind::CardType),
    }
}

/// "You control" (CR 110.2), read against the effect's controller (CR
/// 109.5): off the battlefield, its owner (CR 108.4a), so a card in a
/// graveyard means its owner's.
pub fn you_control() -> ObjectFilter {
    ObjectFilter::ByController(PlayerRef::You)
}

/// "They control", in what a choose step chooses among: the player the
/// answer is for.
///
/// That is each player in turn for "each player chooses a creature they
/// control", and the one chooser for "target opponent chooses
/// a creature they control". Beside [`you_control`], the effect's
/// controller, which the same text may also name. "They don't control" is
/// `non(they_control())`.
pub fn they_control() -> ObjectFilter {
    ObjectFilter::ByController(PlayerRef::Named(PlayerAntecedent::ChoosingFor))
}

/// "Creatures target player controls": controlled by the player `player`
/// names as the instruction applies, Do or Die's target player.
pub fn controlled_by(player: EffectRecipient) -> ObjectFilter {
    ObjectFilter::ByController(PlayerRef::NamedBy(Box::new(player)))
}

/// "An opponent controls" (CR 110.2): an object whose controller is an
/// opponent of the effect's controller (CR 102.2–3), ward's wording (CR
/// 702.21a).
///
/// Each object has one controller, so this is the same set as
/// hexproof's [`your_opponents_control`]; the two follow the printed words.
pub fn an_opponent_controls() -> ObjectFilter {
    ObjectFilter::ByController(PlayerRef::Opponent)
}

/// "Your opponents control" (CR 110.2): an object whose controller is any
/// opponent of the effect's controller (CR 102.2–3), hexproof's wording (CR
/// 702.11b).
///
/// Each object has one controller, so this is the same set as
/// ward's [`an_opponent_controls`]; the two follow the printed words. A
/// teammate's are not among them (CR 102.3), though today's reader takes
/// every other player as an opponent until teams are designed.
pub fn your_opponents_control() -> ObjectFilter {
    ObjectFilter::ByController(PlayerRef::Opponent)
}

/// "Spells you cast", for a cost effect (CR 601.2f), read while the spell is
/// being cast, when its controller is its caster (CR 601.2a).
///
/// Once control of
/// a spell changes the two differ (CR 112.2), and a reader after casting asks
/// who cast it, as `TriggerEvent::CastsSpell`'s `caster` does.
pub fn you_cast(filter: ObjectFilter) -> ObjectFilter {
    filter.and(you_control())
}

/// "Token" (CR 111.1); "nontoken" is `non(token())`.
pub fn token() -> ObjectFilter {
    ObjectFilter::Token
}

/// "Other", "each other": any object but the one whose ability this is
/// (CR 113.7), which a granted or copied ability reads as its carrier.
pub fn other_than_this() -> ObjectFilter {
    ObjectFilter::NotThisObject
}

/// "Forest", "Aura", "Elf" (CR 205.3): an object with `subtype`.
pub fn with_subtype(subtype: Subtype) -> ObjectFilter {
    ObjectFilter::BySubtype(subtype)
}

/// "With power 3 or greater", "with power greater than or equal to the
/// chosen number" (CR 208).
pub fn power_at_least(amount: impl Into<AmountExpr>) -> ObjectFilter {
    ObjectFilter::WithValue { value: ObjectValue::Power, is: Box::new(ValueIs::AtLeast(amount.into())) }
}

/// "With power 2 or less" (CR 208).
pub fn power_at_most(amount: impl Into<AmountExpr>) -> ObjectFilter {
    ObjectFilter::WithValue { value: ObjectValue::Power, is: Box::new(ValueIs::AtMost(amount.into())) }
}

/// "With toughness 4 or greater" (CR 208).
pub fn toughness_at_least(amount: impl Into<AmountExpr>) -> ObjectFilter {
    ObjectFilter::WithValue { value: ObjectValue::Toughness, is: Box::new(ValueIs::AtLeast(amount.into())) }
}

/// "With toughness 2 or less" (CR 208).
pub fn toughness_at_most(amount: impl Into<AmountExpr>) -> ObjectFilter {
    ObjectFilter::WithValue { value: ObjectValue::Toughness, is: Box::new(ValueIs::AtMost(amount.into())) }
}

/// "Basic" (CR 205.4c); "nonbasic land" is `land().and(non(basic()))`.
pub fn basic() -> ObjectFilter {
    ObjectFilter::BySupertype(Supertype::Basic)
}

/// "Artifact" (CR 301).
pub fn artifact() -> ObjectFilter {
    ObjectFilter::ByType(CardType::Artifact)
}

/// "Creature" (CR 302).
pub fn creature() -> ObjectFilter {
    ObjectFilter::ByType(CardType::Creature)
}

/// "Enchantment" (CR 303).
pub fn enchantment() -> ObjectFilter {
    ObjectFilter::ByType(CardType::Enchantment)
}

/// "Land" (CR 305).
pub fn land() -> ObjectFilter {
    ObjectFilter::ByType(CardType::Land)
}

/// "Planeswalker" (CR 306).
pub fn planeswalker() -> ObjectFilter {
    ObjectFilter::ByType(CardType::Planeswalker)
}

/// "Creatures you control" as a filter, which the layer walk reads against
/// the effect's controller (CR 109.5).
///
/// Off the battlefield that is the source's owner (CR 108.4a), so a card in a
/// graveyard means its owner's creatures.
pub fn creatures_you_control() -> ObjectFilter {
    creature().and(you_control())
}

/// "Nonlegendary creature" — the filter Cytoshape and Mirrorweave scope
/// their copy source with.
///
/// It is why CR 707 cards say it at all: a copy of a legend meets CR 704.5j
/// the moment it exists, so the printed text keeps the effect from being a
/// sacrifice.
pub fn nonlegendary_creature() -> ObjectFilter {
    creature().and(non(ObjectFilter::BySupertype(Supertype::Legendary)))
}
