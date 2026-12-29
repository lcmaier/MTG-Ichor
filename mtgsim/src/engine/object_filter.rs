//! The one table that answers an [`ObjectFilter`] for one object, and the one
//! predicate that answers whether a [`PlayerRef`] names a player.
//!
//! Every asker reaches them — the layer walk deciding a continuous effect's
//! affected set, and a selection, a replacement's or restriction's `ObjectSet`,
//! a trigger's subject and a cost from outside it — and each says through its
//! [`FilterReferents`] what its text's words for itself mean where it is asked.
//! What the askers differ in is what they hold, never how a leaf is answered
//! (`layers-architecture.md` §3.4, "One leaf table for both askers").
//!
//! A leaf may have no answer for an object — it is gone, or has no power —
//! and that refusal stays inside this module: `Not` and the connectives need
//! it, and every asker outside wants a yes or a no.

use crate::types::effects::ObjectAntecedent;
use crate::engine::layers::types::EffectiveCharacteristics;
use crate::engine::targeting::{ChosenTargets, FilterIdentity, TargetInstance};
use crate::state::game_state::GameState;
use crate::state::history_log::CombatSpan;
use crate::types::effects::{AmountExpr, CounterKind, ObjectFilter, ObjectValue, PlayerRef};
use crate::types::history::ObjectFact;
use crate::types::ids::{ObjectId, ObjectOrPlayerId, ObjectRef, PlayerId};
use crate::objects::object::GameObject;
use crate::oracle::characteristics::{FrameContext, ObjectInformation};
use crate::state::battlefield::PermanentState;
use crate::state::layer_memo::GatedWalkInput;

/// What a filter's words for its own text mean where it is asked: CR 109.5's
/// "you", CR 113.7a's "this" and its owner (CR 108.3), and the instances of
/// "target" announced before this one (CR 601.2c, 115.3).
///
/// `you` and `source_owner` take `&mut self` so the layer walk can resolve
/// them on first use: resolving them eagerly there is the cost
/// `layers-architecture.md` §3.4 measured.
pub(crate) trait FilterReferents {
    fn you(&mut self) -> PlayerId;
    /// The object `NotThisObject` is other than and whose owner `Owner` names;
    /// `None` where no text is being read.
    fn source(&self) -> Option<ObjectId>;
    fn source_owner(&mut self) -> Option<PlayerId>;
    /// "Defending player" for the attacking creature `creature` names (CR
    /// 508.5): `None` where the text names no such creature, or it attacks
    /// nothing.
    fn defending_player(&self, game: &GameState, creature: ObjectAntecedent) -> Option<PlayerId>;
    /// How many counters of `kind`, or of every kind for `None`, the
    /// permanent `id` has: off the battlefield here, and off the entity the
    /// layer walk is building there, which under a look-ahead is the entering
    /// one. An object that is no permanent has none.
    fn counters_on(&self, game: &GameState, id: ObjectId, kind: Option<CounterKind>) -> u32 {
        game.battlefield.get(&id).map_or(0, |entity| entity.counters_of(kind))
    }
    /// That the asker read `input` (`GatedWalkInput`). The layer walk keeps
    /// it with the frames it stores; every other asker's answer is never
    /// kept, so it has nothing to note.
    fn note_gated_read(&self, _input: GatedWalkInput) {}
}

/// The referents of an asker outside the layer walk, given as plain values:
/// "you" as a player, and "this" and the targets announced so far as a
/// [`FilterIdentity`]. Its one lookup is "its owner", the owner of "this" in
/// the store.
///
/// The layer walk resolves "you" lazily off a registry row (`FilterPlayers`)
/// and a trigger takes its words from its candidate (`TriggerReferents`);
/// every other asker already holds the values, and this is what lets them
/// reach the table: a target's legality, a cost's "another creature", a
/// resolving effect's filter, and through [`Self::for_effect`] a replacement's
/// or restriction's set, pattern and "caused by".
pub(crate) struct TextReferents<'g, 'a> {
    pub game: &'g GameState,
    pub you: PlayerId,
    pub identity: FilterIdentity<'a>,
}

impl<'g> TextReferents<'g, 'static> {
    /// The words of an effect's text: "you" its controller, "this" its
    /// source, and no announcement.
    pub(crate) fn for_effect(game: &'g GameState, controller: PlayerId, source: ObjectId) -> Self {
        TextReferents { game, you: controller, identity: FilterIdentity::for_text_of(source, EarlierTargets::None) }
    }
}

impl FilterReferents for TextReferents<'_, '_> {
    fn you(&mut self) -> PlayerId {
        self.you
    }

    fn source(&self) -> Option<ObjectId> {
        self.identity.source
    }

    fn source_owner(&mut self) -> Option<PlayerId> {
        self.identity.source.and_then(|source| self.game.owner_of(source))
    }

    fn defending_player(&self, game: &GameState, creature: ObjectAntecedent) -> Option<PlayerId> {
        self.identity.named_objects.object_for(creature, self.identity.source?)?.defending_player(game, &|_| {})
    }
}

/// What the announced instances look like to `ObjectOrPlayerFilter::Another`,
/// without copying them.
///
/// Read only by a spell or ability with more than one "target" whose later
/// one says "another": Incremental Growth's "target creature, another target
/// creature, and a third target creature" (CR 115.3 lets one object be chosen
/// once per instance, so "another" is what forbids the repeat), and Arc
/// Trail's "any other target". The second instance's filter is wrapped in
/// `Another`, which asks what the instances before it chose.
///
/// Two shapes answer the same question. Inside CR 601.2c's loop the earlier
/// choices are a [`ChosenTargets`] being built; inside CR 608.2b's re-check
/// they are the `&[TargetInstance]` already sitting on the `StackEntry`, and
/// collecting *that* into a `ChosenTargets` was a whole copy of the
/// announcement per resolution to serve one by-index read.
///
/// An enum rather than a trait object because both arms are known here, it
/// stays `Copy`, and `NONE` needs no promoted static.
#[derive(Clone, Copy)]
pub enum EarlierTargets<'a> {
    /// Outside both, where the leaf is refused rather than answered.
    None,
    /// CR 601.2c's loop: the instances announced so far.
    Chosen(&'a ChosenTargets),
    /// CR 608.2b's re-check: the announcement on the entry, borrowed.
    Announced(&'a [TargetInstance]),
}

impl EarlierTargets<'_> {
    /// Did an earlier instance choose `target`? By id: "another target" asks
    /// whether the announcement named this object, and an announcement names
    /// objects as they were at one moment.
    pub(crate) fn names(&self, target: ObjectOrPlayerId) -> bool {
        match self {
            EarlierTargets::None => false,
            EarlierTargets::Chosen(c) => c.all().contains(&target),
            EarlierTargets::Announced(i) => i.iter().any(|inst| inst.as_resolved_targets().any(|t| t == target)),
        }
    }

    /// How many targets the earlier instances chose, all told.
    pub(crate) fn targets_taken(&self) -> usize {
        match self {
            EarlierTargets::None => 0,
            EarlierTargets::Chosen(c) => c.all().len(),
            EarlierTargets::Announced(i) => i.iter().map(|inst| inst.targets().count()).sum(),
        }
    }
}

/// Why a leaf could not say whether an object matches it: every refusal the
/// table can make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FilterRefusal {
    /// The object is gone from the store, and nothing the asker holds
    /// answers the leaf: whether it is a token, which last known information
    /// does not carry, its owner without that information, or any leaf asked
    /// with no frame at all.
    ObjectGone(ObjectId),
    /// `NotThisObject`, or a `PlayerRef::Owner`, asked where nothing names a
    /// source.
    NoSource(ObjectId),
    /// `WithValue` asked of an object with no such number: a noncreature's
    /// power or toughness (CR 208.3).
    NoSuchValue(ObjectId),
    /// `WithValue` comparing with an amount its asker did not read first:
    /// the table compares plain numbers.
    AmountNotRead(ObjectId),
    /// `TheChosen` or `ChosenThisWay` asked as written: a resolution writes what its choose
    /// step kept into the filter before it asks, and no other asker has a
    /// choice to read.
    ChoiceNotRead(ObjectId),
    /// A fact the characteristics do not carry (counters, combat, what it did
    /// this turn) asked of a frame from a moment that does not keep it, which
    /// the board now cannot answer for (`FrameContext`).
    NotInCharacteristics(ObjectId),
}

impl FilterRefusal {
    /// A question the filter should never have been asked: a leaf the card
    /// wrote where the asking site cannot answer it, or a site that did not
    /// pass what it knows. Not a gone object, which is the rules' "no" until
    /// last known information answers it, nor an object with no power, of
    /// which CR 208.3 makes "power N or less" and its negation both false.
    fn is_malformed_question(self) -> bool {
        match self {
            FilterRefusal::ObjectGone(_) | FilterRefusal::NoSuchValue(_) => false,
            FilterRefusal::NoSource(_)
            | FilterRefusal::NotInCharacteristics(_)
            | FilterRefusal::AmountNotRead(_)
            | FilterRefusal::ChoiceNotRead(_) => true,
        }
    }
}

impl std::fmt::Display for FilterRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FilterRefusal::ObjectGone(id) => write!(f, "Object {id} not found"),
            FilterRefusal::NoSource(id) => {
                write!(f, "a filter asked of {id} names a source, \"another\" or \"its owner\", and nothing is being read")
            }
            FilterRefusal::NoSuchValue(id) => write!(f, "Object {id} has no power or toughness to compare"),
            FilterRefusal::AmountNotRead(id) => write!(
                f,
                "a filter asked of {id} compares a number with an amount nothing read first: \
                 the asker reads it, as a resolution does, and the table compares plain numbers"
            ),
            FilterRefusal::ChoiceNotRead(id) => write!(
                f,
                "a filter asked of {id} names what a choose step kept, and nothing wrote the kept value in: \
                 a resolution does before it asks, and no other asker has a choice to read"
            ),
            FilterRefusal::NotInCharacteristics(id) => write!(
                f,
                "a filter asked {id}, read by a frame from another moment, for a fact the frame does not \
                 keep and the board now does not answer: its counters, its combat, or what it did this turn"
            ),
        }
    }
}

/// Does `object` match `filter`, over a frame `frame` supplies on demand
/// (`None` for an object with none) and the words `referents` gives its text?
/// `object` says where a leaf finds what the frame does not carry: the board
/// now, its last known information, which says who owned it once the store
/// has lost it (CR 108.3) and which counters it had (CR 122.1), or nowhere,
/// for a frame from a moment that keeps characteristics only.
///
/// A refusal reads as no. A malformed question — a leaf the card wrote where
/// the asker cannot answer it — is loud in a debug build and `cargo test`,
/// since its card would otherwise silently do nothing (`codebase-state.md`
/// item 103).
pub(crate) fn evaluate<'f>(
    game: &GameState,
    filter: &ObjectFilter,
    object: ObjectInformation<'_>,
    frame: &impl Fn() -> Option<&'f EffectiveCharacteristics>,
    referents: &mut impl FilterReferents,
) -> bool {
    match answer_or_refuse(game, filter, object.id(), &object, frame, referents) {
        Ok(matches) => matches,
        Err(refusal) => {
            debug_assert!(!refusal.is_malformed_question(), "a filter was asked a malformed question: {refusal}");
            false
        }
    }
}

/// [`evaluate`]'s three values: yes, no, or no answer. A refusal is a leaf with
/// no truth value. `Not` keeps it, and `And` and `Or` are Kleene's: an arm
/// that decides decides on either side, so a filter's answer does not depend
/// on the order its arms were written in.
fn answer_or_refuse<'f>(
    game: &GameState,
    filter: &ObjectFilter,
    id: ObjectId,
    object: &ObjectInformation<'_>,
    frame: &impl Fn() -> Option<&'f EffectiveCharacteristics>,
    referents: &mut impl FilterReferents,
) -> Result<bool, FilterRefusal> {
    let chars = || frame().ok_or(FilterRefusal::ObjectGone(id));
    match filter {
        ObjectFilter::All => Ok(true),
        ObjectFilter::ByType(card_type) => Ok(chars()?.types.contains(card_type)),
        ObjectFilter::BySubtype(subtype) => Ok(chars()?.subtypes.contains(subtype)),
        ObjectFilter::BySupertype(supertype) => Ok(chars()?.supertypes.contains(supertype)),
        ObjectFilter::ByColor(color) => Ok(chars()?.colors.contains(color)),
        ObjectFilter::ByController(who) => {
            let controller = chars()?.controller;
            player_ref_names(game, who, controller, referents).ok_or(FilterRefusal::NoSource(id))
        }
        // CR 111.1 / 707.2 — being a token is a property of the object, not of
        // its characteristics: a copy effect does not make a nontoken
        // permanent a token.
        ObjectFilter::Token => match object.lki() {
            Some(lki) => Ok(lki.was_token()),
            None => Ok(in_store(game, id, object)?.is_token),
        },
        // The existence it is, or the one its frame kept (CR 400.7). An entry
        // is the permanent's own fact, and every other is the combat's.
        ObjectFilter::ThisTurn(fact) | ObjectFilter::ThisCombat(fact) => {
            let span = match filter {
                ObjectFilter::ThisCombat(_) => CombatSpan::ThisCombat,
                _ => CombatSpan::ThisTurn,
            };
            let (log, turn) = (&game.history.log, game.turn_number);
            let note = |input| referents.note_gated_read(input);
            let existence = || existence_of(game, id, object);
            Ok(match fact {
                ObjectFact::Attacked => log.attacked(existence()?, turn, span, &note),
                ObjectFact::Blocked => log.blocked(existence()?, turn, span, &note),
                ObjectFact::WasBlocked => log.was_blocked(existence()?, turn, span, &note),
                ObjectFact::Entered => {
                    note(GatedWalkInput::TurnNumber);
                    let entered = match object.lki() {
                        Some(lki) => lki.entered_turn(),
                        None => board_entry(game, id, object)?.map(|entry| entry.entered_battlefield_turn),
                    };
                    span == CombatSpan::ThisTurn && entered == Some(turn)
                }
                ObjectFact::WasDealtDamage => log.was_dealt_damage(existence()?, turn, span, &note),
                ObjectFact::WasDealtExcessDamage => log.was_dealt_excess_damage(existence()?, turn, span, &note),
                ObjectFact::Died => log.died(existence()?, turn, span, &note),
                ObjectFact::PutHere { from, act } => log.put_there(existence()?, *from, *act, turn, span, &note),
                ObjectFact::WasCast => {
                    note(GatedWalkInput::TurnNumber);
                    let entry = board_entry(game, id, object)?.ok_or(FilterRefusal::ObjectGone(id))?;
                    span == CombatSpan::ThisTurn && entry.cast.is_some() && entry.entered_battlefield_turn == turn
                }
                ObjectFact::CameUnderControl => {
                    note(GatedWalkInput::TurnNumber);
                    span == CombatSpan::ThisTurn && chars()?.control_since_turn == turn
                }
                ObjectFact::DealtDamageTo { player, combat } => {
                    let dealt: Vec<PlayerId> = log.players_dealt_damage_by(existence()?, *combat, turn, span, &note).collect();
                    match player {
                        None => !dealt.is_empty(),
                        Some(who) => {
                            let mut named = false;
                            for dealt_to in dealt {
                                named |= player_ref_names(game, who, dealt_to, referents).ok_or(FilterRefusal::NoSource(id))?;
                            }
                            named
                        }
                    }
                }
            })
        }
        // CR 108.3 / 400.3 — ownership, not control, which no layer touches.
        ObjectFilter::ByOwner(who) => {
            let owner = match object.lki() {
                Some(lki) => lki.owner(),
                None => in_store(game, id, object)?.owner,
            };
            player_ref_names(game, who, owner, referents).ok_or(FilterRefusal::NoSource(id))
        }
        ObjectFilter::WithValue { value, is } => {
            let chars = chars()?;
            let value = match value {
                ObjectValue::Power => chars.power,
                ObjectValue::Toughness => chars.toughness,
            };
            let value = value.ok_or(FilterRefusal::NoSuchValue(id))?;
            let AmountExpr::Fixed(amount) = is.amount() else {
                return Err(FilterRefusal::AmountNotRead(id));
            };
            Ok(is.satisfied_by(i64::from(value), *amount))
        }
        ObjectFilter::WithCounters { kind, count } => {
            let n = match object {
                ObjectInformation::LastKnown(lki) => lki.counters_of(*kind),
                ObjectInformation::Current(_) | ObjectInformation::Characteristics(_, _, FrameContext::Now) => {
                    referents.counters_on(game, id, *kind)
                }
                ObjectInformation::Characteristics(..) => return Err(FilterRefusal::NotInCharacteristics(id)),
            };
            Ok(count.satisfied_by(u64::from(n)))
        }
        // Identity, off the ids: no layer makes an object other than itself.
        ObjectFilter::NotThisObject => referents.source().map(|source| id != source).ok_or(FilterRefusal::NoSource(id)),
        ObjectFilter::OneOf(these) => Ok(these.contains(&existence_of(game, id, object)?)),
        ObjectFilter::TheChosen(_) | ObjectFilter::ChosenThisWay(_) | ObjectFilter::AnsweredObject(_) => Err(FilterRefusal::ChoiceNotRead(id)),
        ObjectFilter::And(a, b) => {
            let left = answer_or_refuse(game, a, id, object, frame, referents);
            if left == Ok(false) {
                return left;
            }
            let right = answer_or_refuse(game, b, id, object, frame, referents);
            if right == Ok(false) || left.is_ok() { right } else { left }
        }
        ObjectFilter::Or(a, b) => {
            let left = answer_or_refuse(game, a, id, object, frame, referents);
            if left == Ok(true) {
                return left;
            }
            let right = answer_or_refuse(game, b, id, object, frame, referents);
            if right == Ok(true) || left.is_ok() { right } else { left }
        }
        ObjectFilter::Not(inner) => answer_or_refuse(game, inner, id, object, frame, referents).map(|matches| !matches),
    }
}

/// The object store's entry for `object`, read only by the leaves no frame
/// answers, and never of an object whose last known information the asker
/// holds: that object has left, and the store answers for whatever it is now
/// (CR 608.2h).
fn in_store<'g>(game: &'g GameState, id: ObjectId, object: &ObjectInformation<'_>) -> Result<&'g GameObject, FilterRefusal> {
    debug_assert!(object.lki().is_none(), "a filter leaf asked the store about {id}, which has left");
    game.objects.get(&id).ok_or(FilterRefusal::ObjectGone(id))
}

/// `object`'s battlefield entry, for a fact the frame does not carry: the
/// board's now for a frame of now, and for a history row's object only while
/// the board still holds the existence the row names, since the turn a
/// permanent entered and how it was cast never change for it (CR 400.7).
fn board_entry<'g>(
    game: &'g GameState,
    id: ObjectId,
    object: &ObjectInformation<'_>,
) -> Result<Option<&'g PermanentState>, FilterRefusal> {
    match object {
        ObjectInformation::Current(_) | ObjectInformation::Characteristics(_, _, FrameContext::Now) => Ok(game.battlefield.get(&id)),
        ObjectInformation::Characteristics(_, _, FrameContext::HistoryRow(row_object))
            if row_object.is_some() && game.object_ref(id) == *row_object =>
        {
            Ok(game.battlefield.get(&id))
        }
        ObjectInformation::Characteristics(..) => Err(FilterRefusal::NotInCharacteristics(id)),
        ObjectInformation::LastKnown(_) => Err(FilterRefusal::ObjectGone(id)),
    }
}

/// The existence a "this turn" fact is asked of (CR 400.7): the one its frame
/// kept, the one a history row names, or the one now. An entering permanent
/// is a new object with no turn behind it yet, which the log cannot name.
fn existence_of(game: &GameState, id: ObjectId, object: &ObjectInformation<'_>) -> Result<ObjectRef, FilterRefusal> {
    match object {
        ObjectInformation::LastKnown(lki) => Ok(lki.object()),
        ObjectInformation::Characteristics(_, _, FrameContext::HistoryRow(row_object)) => {
            (*row_object).ok_or(FilterRefusal::ObjectGone(id))
        }
        ObjectInformation::Characteristics(_, _, FrameContext::Entering) => Err(FilterRefusal::NotInCharacteristics(id)),
        ObjectInformation::Current(_) | ObjectInformation::Characteristics(_, _, FrameContext::Now) => {
            game.object_ref(id).ok_or(FilterRefusal::ObjectGone(id))
        }
    }
}

/// Does `who` name `player`, for text whose words mean `referents`? `None`
/// when it names the source's owner and nothing names a source.
///
/// `Opponent` is a predicate, not an id: CR 102.3 makes "your opponents" a set
/// above two players. `Owner` is the source's owner, what "its owner" names in
/// a predicate (Xantcha's "planeswalkers its owner controls"); an action's
/// `Owner` is the owner of the object acted on, and its readers' own
/// (`compute::resolve_set_controller`).
pub(crate) fn player_ref_names(
    game: &GameState,
    who: &PlayerRef,
    player: PlayerId,
    referents: &mut impl FilterReferents,
) -> Option<bool> {
    Some(match who {
        PlayerRef::You => player == referents.you(),
        PlayerRef::Opponent => player != referents.you(),
        PlayerRef::Owner => player == referents.source_owner()?,
        PlayerRef::Player(pid) => player == *pid,
        // CR 102.1. It changes only as a turn begins, with the turn number.
        PlayerRef::ActivePlayer => {
            referents.note_gated_read(GatedWalkInput::TurnNumber);
            player == game.active_player
        }
        PlayerRef::DefendingPlayer(creature) => referents.defending_player(game, *creature) == Some(player),
        PlayerRef::AnyDefendingPlayer => game.is_defending_player(player),
        // A resolving instruction's payer, never a predicate's; and a player
        // the text points back at, which a resolution writes in before it
        // asks, so one that reaches the table was never read.
        PlayerRef::NamedBy(_) | PlayerRef::ControllerOf(_) | PlayerRef::AnyPlayer | PlayerRef::Named(_) => return None,
    })
}
