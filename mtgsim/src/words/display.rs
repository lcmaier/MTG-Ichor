// Text formatting helpers for clients and logging.
//
// All functions are pure formatters over &GameState — no mutations.
// Lives in words/ because these are presentation helpers, not game-state queries.

use std::collections::HashSet;

use crate::engine::combat::validation::CombatError;
use crate::engine::replacement::{CounterEffectKind, GameRuleReplacement};
use crate::engine::costs::CannotPay;
use crate::engine::put_on_stack::SorceryTiming;
use crate::engine::layers::compute_characteristics;
use crate::engine::layers::copy::{CopiableValues, copiable_values, copiable_values_on_battlefield};
use crate::engine::layers::types::EffectiveCharacteristics;
use crate::events::cause::{EventCause, GameRule, TurnBasedAction};
use crate::events::event::{AppliedReplacement, EventRecord, GameEvent, NamesAsAnnounced};
use crate::events::unasked::{Elision, Unasked, UnaskedAnswer, UnaskedChoice};
use crate::objects::card_data::{AbilityDef, AbilityText, AbilityType, CardData, paragraphs};
use crate::oracle::characteristics::{
    controller_or_owner, get_effective_abilities, get_effective_name, get_effective_power, get_effective_toughness,
    is_creature,
};
use crate::oracle::legality::CannotPlayLand;
use crate::oracle::mana_helpers::{CannotActivate, CannotCast};
use crate::state::battlefield::AttackTarget;
use crate::state::game_state::{AbilityRef, GameState, PhaseType, StepType};
use crate::types::card_types::{CardType, CardTypes, Subtype, Subtypes, Supertype};
use crate::types::colors::Color;
use crate::types::costs::{AdditionalCost, AlternativeCost, Cost};
use crate::types::effects::{ChosenValue, CounterKind, ModeIndex, ObjectValue};
use crate::types::ids::{AbilityId, DelayedTriggerId, IdMap, ObjectId, ObjectOrPlayer, ObjectOrPlayerId, PlayerId, RowId};
use crate::types::keywords::FlagKeyword;
use crate::types::triggers::{DelayedDuration, ReflexiveForm};
use crate::types::mana::{ManaSymbol, ManaType};
use crate::decision::question::{
    AbilityOnObject, Question, DecisionOption, CostComponent, EntersWith, ChosenPlayerRole, RejectionReason, ReplacementEffectFrom, TotalBound,
    TriggerToOrder, TriggerKind,
};
use crate::decision::question::PriorityAction;

/// The name the object has now, through the layers (`get_effective_name`): a
/// Clone copying Grizzly Bears is Grizzly Bears (CR 707.2). One the store no
/// longer holds is "<unknown>".
pub fn card_name(game: &GameState, id: ObjectId) -> String {
    if !game.objects.contains_key(&id) {
        return "<unknown>".to_string();
    }
    get_effective_name(game, id)
}

/// What an ability an object no longer has is called, in a label and in
/// the log.
pub(crate) const ABILITY_IT_NO_LONGER_HAS: &str = "an ability it no longer has";

/// The name printed on the card, for a record an observer writes. A read
/// through the layers counts a walk and fills the memo, which the trace sink
/// and the dispatch audit may not do (`the_sink_changes_nothing_the_game_does`,
/// `an_audited_game_counts_and_traces_what_an_unaudited_one_does`).
pub fn printed_name(game: &GameState, id: ObjectId) -> String {
    // ALLOW(printed, as printed): the card's own name, for a record no rule reads.
    game.objects.get(&id)
        .map(|obj| obj.card_data.name.clone())
        .unwrap_or_else(|| "<unknown>".to_string())
}

/// A battlefield permanent: its name, power and toughness, keywords and status
/// on the first line, and the text of each of its other abilities on a line of
/// its own. "Elvish Archers 2/1 [first strike] (tapped)", or "Forest" then
/// "{T}: Add {G}.".
pub fn format_permanent(game: &GameState, id: ObjectId) -> String {
    let name = card_name(game, id);
    let entry = match game.battlefield.get(&id) {
        Some(e) => e,
        None => return name,
    };

    let mut parts = vec![name];

    // P/T for creatures
    if is_creature(game, id) {
        let p = get_effective_power(game, id).unwrap_or(0);
        let t = get_effective_toughness(game, id).unwrap_or(0);
        let dmg = entry.damage_marked;
        if dmg > 0 {
            parts.push(format!("{}/{} ({}dmg)", p, t, dmg));
        } else {
            parts.push(format!("{}/{}", p, t));
        }
    }

    let keywords = collect_keywords(game, id);
    if !keywords.is_empty() {
        parts.push(format!("[{}]", keywords.join(", ")));
    }

    // Status flags
    let mut flags = Vec::new();
    if entry.tapped {
        flags.push("tapped");
    }
    if crate::oracle::characteristics::has_summoning_sickness(game, id) {
        flags.push("sick");
    }
    if entry.attacking.is_some() {
        flags.push("attacking");
    }
    if entry.blocking.is_some() {
        flags.push("blocking");
    }
    if !flags.is_empty() {
        parts.push(format!("({})", flags.join(", ")));
    }

    let status = parts.join(" ");
    let mut lines = vec![status.as_str()];
    lines.extend(ability_texts(game, id));
    lines.join("\n")
}

fn collect_keywords(game: &GameState, id: ObjectId) -> Vec<&'static str> {
    compute_characteristics(game, id).map_or_else(Vec::new, |chars| keyword_words(&chars))
}

/// A frame's keywords as words, in `FlagKeyword`'s order, since the effective
/// set is a hash set: the board's text and the window's both print them so.
pub fn keyword_words(chars: &EffectiveCharacteristics) -> Vec<&'static str> {
    let mut flags: Vec<FlagKeyword> = chars.flag_keywords.iter().copied().collect();
    flags.sort();
    flags.into_iter().map(keyword_name).collect()
}

/// A keyword as it prints, one arm per flag and no wildcard: a new flag does
/// not compile until this says what it prints as.
pub fn keyword_name(flag: FlagKeyword) -> &'static str {
    match flag {
        FlagKeyword::Deathtouch => "deathtouch",
        FlagKeyword::Defender => "defender",
        FlagKeyword::DoubleStrike => "double strike",
        FlagKeyword::FirstStrike => "first strike",
        FlagKeyword::Flash => "flash",
        FlagKeyword::Flying => "flying",
        FlagKeyword::Haste => "haste",
        FlagKeyword::Hexproof => "hexproof",
        FlagKeyword::Indestructible => "indestructible",
        FlagKeyword::Intimidate => "intimidate",
        FlagKeyword::Lifelink => "lifelink",
        FlagKeyword::Menace => "menace",
        FlagKeyword::Reach => "reach",
        FlagKeyword::Shroud => "shroud",
        FlagKeyword::Trample => "trample",
        FlagKeyword::Vigilance => "vigilance",
    }
}

/// The text of each ability a permanent has that is not a keyword flag, in its
/// effective list's order: the abilities CR 305.7 or a Layer 6 effect left it,
/// never the card's printed text, which can describe abilities the object does
/// not have (a copy of a vanilla creature, a creature under Humility).
/// Abilities that share a paragraph, as CR 603.11's linked abilities do, show
/// it once, as printed, and so do their grants when one grant gave them all.
fn ability_texts(game: &GameState, id: ObjectId) -> Vec<&'static str> {
    let mut shown: Vec<(AbilityText, Option<RowId>)> = Vec::new();
    for ability in get_effective_abilities(game, id).iter() {
        match ability.ability_type {
            AbilityType::Mana(_) | AbilityType::Activated(_) | AbilityType::Triggered | AbilityType::Static => {}
            // An instant's or sorcery's (CR 113.3a), which no permanent is.
            AbilityType::Spell => continue,
        }
        let part = (ability.rules_text, ability.id.granting_row());
        if ability.rules_text.paragraph().is_some() && shown.contains(&part) {
            continue;
        }
        shown.push(part);
    }
    shown.into_iter().map(|(text, _)| text.words).collect()
}

/// The card `id` as printed, before any effect touched it, one entry per
/// face: its name and mana cost, type line, rules text and numbers, a line
/// each. Beside what the object is now, it shows what an effect changed.
pub fn printed_faces(game: &GameState, id: ObjectId) -> Vec<String> {
    // ALLOW(printed, as printed): the card itself, for a display no rule reads.
    game.objects.get(&id).map(|obj| vec![printed_face(&obj.card_data)]).unwrap_or_default()
}

fn printed_face(card: &CardData) -> String {
    let mut lines = vec![match &card.mana_cost {
        Some(cost) => format!("{} {cost}", card.name),
        None => card.name.clone(),
    }];
    lines.push(type_line(&card.supertypes, &card.types, &card.subtypes));
    lines.extend(paragraphs(&card.rules_text).map(str::to_string));
    match (card.power.zip(card.toughness), card.loyalty, card.defense) {
        (Some((power, toughness)), _, _) => lines.push(format!("{power}/{toughness}")),
        (None, Some(loyalty), _) => lines.push(format!("Loyalty {loyalty}")),
        (None, None, Some(defense)) => lines.push(format!("Defense {defense}")),
        (None, None, None) => {}
    }
    lines.join("\n")
}

/// `Legendary Creature — Elf Warrior`: a type line in printed order.
pub fn type_line(supertypes: &HashSet<Supertype>, types: &CardTypes, subtypes: &Subtypes) -> String {
    let front: Vec<String> = in_printed_order(supertypes, types).iter().map(|word| word.text()).collect();
    let subtypes: Vec<String> = subtypes.iter().map(Subtype::word).collect();
    if subtypes.is_empty() { front.join(" ") } else { format!("{} — {}", front.join(" "), subtypes.join(" ")) }
}

/// A type line word by word against the object's copiable values (CR 707.2),
/// which are what it prints unless it is a copy: [`type_line_now`].
#[derive(Debug, Default, PartialEq)]
pub struct TypeLine {
    /// The supertypes, then the card types.
    pub front: Vec<TypeWord>,
    /// The words after the long dash (CR 205.3b).
    pub subtypes: Vec<TypeWord>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeWord {
    pub text: String,
    pub status: TypeWordStatus,
}

/// Where a word of [`TypeLine`] stands against the copiable values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeWordStatus {
    Kept,
    /// The copiable values have it and the object does not.
    Lost,
    /// An effect gave it.
    Gained,
}

impl std::fmt::Display for TypeLine {
    /// The line the object has now: the words it lost are left out.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let has = |words: &[TypeWord]| -> Vec<String> {
            words.iter().filter(|w| w.status != TypeWordStatus::Lost).map(|w| w.text.clone()).collect()
        };
        let subtypes = has(&self.subtypes);
        write!(f, "{}", has(&self.front).join(" "))?;
        if !subtypes.is_empty() {
            write!(f, " — {}", subtypes.join(" "))?;
        }
        Ok(())
    }
}

/// The type line of `id` as it is now, as Arena shows one. A card type or
/// supertype stands in Oracle's order, printed or given; a subtype an effect
/// gave goes after the ones the copiable values have, in the order given; a
/// word the object lost stays where it stood, marked lost. A word given and
/// taken away is not there.
pub fn type_line_now(game: &GameState, id: ObjectId) -> TypeLine {
    match (copiable_values(game, id), compute_characteristics(game, id)) {
        (Some(base), Some(now)) => type_line_against(&base, &now),
        _ => TypeLine::default(),
    }
}

/// [`type_line_now`] for a reader asking about many objects, a board's
/// worth: the permanents' copiable values come from one pass of the board.
pub struct TypeLines(IdMap<ObjectId, CopiableValues>);

impl TypeLines {
    pub fn new(game: &GameState) -> TypeLines {
        TypeLines(copiable_values_on_battlefield(game))
    }

    /// `id`'s type line, `now` being its characteristics.
    pub fn of(&self, game: &GameState, id: ObjectId, now: &EffectiveCharacteristics) -> TypeLine {
        match self.0.get(&id) {
            Some(base) => type_line_against(base, now),
            None => copiable_values(game, id).map(|base| type_line_against(&base, now)).unwrap_or_default(),
        }
    }
}

fn type_line_against(base: &CopiableValues, now: &EffectiveCharacteristics) -> TypeLine {
    let base_front = in_printed_order(&base.supertypes, &base.types);
    let now_front = in_printed_order(&now.supertypes, &now.types);
    let mut words: Vec<FrontWord> = base_front.iter().chain(&now_front).copied().collect();
    words.sort_by_key(FrontWord::rank);
    words.dedup();
    let front = words
        .iter()
        .filter_map(|word| {
            standing(base_front.contains(word), now_front.contains(word)).map(|status| TypeWord { text: word.text(), status })
        })
        .collect();

    let mut subtypes: Vec<TypeWord> = base
        .subtypes
        .iter()
        .map(|subtype| TypeWord {
            text: subtype.word(),
            status: if now.subtypes.contains(subtype) { TypeWordStatus::Kept } else { TypeWordStatus::Lost },
        })
        .collect();
    subtypes.extend(
        now.subtypes
            .iter()
            .filter(|subtype| !base.subtypes.contains(subtype))
            .map(|subtype| TypeWord { text: subtype.word(), status: TypeWordStatus::Gained }),
    );
    if let Some(status) = standing(base.subtypes.has_every_creature_type(), now.subtypes.has_every_creature_type()) {
        subtypes.push(TypeWord { text: "(every creature type)".to_string(), status });
    }
    TypeLine { front, subtypes }
}

/// A word's status from whether the copiable values have it and the object
/// does: `None` for neither.
fn standing(in_base: bool, in_now: bool) -> Option<TypeWordStatus> {
    match (in_base, in_now) {
        (true, true) => Some(TypeWordStatus::Kept),
        (true, false) => Some(TypeWordStatus::Lost),
        (false, true) => Some(TypeWordStatus::Gained),
        (false, false) => None,
    }
}

/// A word in front of a type line's dash.
#[derive(Clone, Copy, PartialEq)]
enum FrontWord {
    Supertype(Supertype),
    CardType(CardType),
}

impl FrontWord {
    fn text(&self) -> String {
        match self {
            FrontWord::Supertype(supertype) => format!("{supertype:?}"),
            FrontWord::CardType(card_type) => format!("{card_type:?}"),
        }
    }

    /// Its place on a type line: supertypes before card types (CR 205.4a),
    /// each in Oracle's order, which no card outside the Un-sets and playtest
    /// cards breaks for any two it prints (a Scryfall census of every pair,
    /// 2026-10-02); the CR gives none. Each word has its own place, so a
    /// sort leaves one word where two lines had it.
    fn rank(&self) -> u8 {
        match self {
            FrontWord::Supertype(supertype) => match supertype {
                Supertype::Basic => 0,
                Supertype::Legendary => 1,
                Supertype::Ongoing => 2,
                Supertype::Snow => 3,
                Supertype::World => 4,
            },
            FrontWord::CardType(card_type) => match card_type {
                CardType::Kindred => 5,
                CardType::Enchantment => 6,
                CardType::Artifact => 7,
                CardType::Land => 8,
                CardType::Creature => 9,
                CardType::Planeswalker => 10,
                CardType::Battle => 11,
                CardType::Instant => 12,
                CardType::Sorcery => 13,
                // Each the one card type on its cards.
                CardType::Conspiracy => 14,
                CardType::Dungeon => 15,
                CardType::Phenomenon => 16,
                CardType::Plane => 17,
                CardType::Scheme => 18,
                CardType::Vanguard => 19,
            },
        }
    }
}

fn in_printed_order(supertypes: &HashSet<Supertype>, types: &CardTypes) -> Vec<FrontWord> {
    let mut words: Vec<FrontWord> = supertypes
        .iter()
        .map(|supertype| FrontWord::Supertype(*supertype))
        .chain(types.iter().map(|card_type| FrontWord::CardType(*card_type)))
        .collect();
    words.sort_by_key(FrontWord::rank);
    words
}

/// "Grizzly Bears (#12)", or "Grizzly Bears (Clone, #12)" for a copy: the
/// object under the name it has now, in the shape `format_event`'s lines use,
/// so a name on the board and one in the log read the same.
pub fn named(game: &GameState, id: ObjectId) -> String {
    match compute_characteristics(game, id) {
        Some(chars) => object_label(game, id, &chars.name),
        None => format!("{id} (gone)"),
    }
}

pub fn player_name(player: PlayerId) -> String {
    format!("Player {player}")
}

/// A target of a division with its share (CR 601.2d), whatever was divided:
/// `Grizzly Bears (#12) for 2`.
pub fn target_with_share(target_name: &str, share: u64) -> String {
    format!("{target_name} for {share}")
}

pub fn attack_target_name(game: &GameState, target: &AttackTarget) -> String {
    match target {
        AttackTarget::Player(player) => player_name(*player),
        AttackTarget::Planeswalker(id) | AttackTarget::Battle(id) => named(game, *id),
    }
}

fn damage_target_name(game: &GameState, target: &ObjectOrPlayerId) -> String {
    match target {
        ObjectOrPlayerId::Player(player) => player_name(*player),
        ObjectOrPlayerId::Object(id) => named(game, *id),
    }
}

// ---------------------------------------------------------------------------
// Prompts
// ---------------------------------------------------------------------------

/// The question a prompt asks of `asked`, one arm per kind and no wildcard,
/// so a new kind is asked a question at birth.
pub fn question(game: &GameState, question: &Question, asked: PlayerId) -> String {
    let n = |id: &ObjectId| named(game, *id);
    match question {
        Question::ChoosePriorityAction => "You have priority".to_string(),
        Question::DeclareAttackers => "Declare attackers".to_string(),
        Question::DeclareBlockers => "Declare blockers".to_string(),
        Question::AssignCombatDamage { attacker_id } => format!("Assign {}'s combat damage", n(attacker_id)),
        Question::AssignTrampleDamage { attacker_id, attacked_player_or_permanent } => format!(
            "Assign {}'s trample damage; what is left goes to {}",
            n(attacker_id),
            damage_target_name(game, attacked_player_or_permanent)
        ),
        Question::ChooseModes { source, .. } => format!("Choose the modes of {}", n(source)),
        Question::ChooseXValue { source, .. } => format!("Choose X for {}", n(source)),
        Question::ChooseAlternativeCost { for_stack_object } => format!("Choose how to pay for {}", n(for_stack_object)),
        Question::ChooseAdditionalCosts { source } => format!("Choose additional costs for {}", n(source)),
        // "Choose" is no targeting (CR 115.10): an edict's pick, an Aura's
        // host as it enters (CR 303.4f), a choice as an effect applies (608.2d).
        Question::ChooseWithoutTargeting { source } => format!("Choose for {}", n(source)),
        Question::ChooseTargets { for_stack_object } => format!("Choose targets for {}", n(for_stack_object)),
        Question::ChooseObjectsWithATotal { source, is_secret_choice, choosing_for_player, total_kind, total_bound, .. } => {
            format!("Choose for {}, with {}{}", n(source), total_limit_words(*total_kind, *total_bound), ending_if_secret_or_for_another_player(*is_secret_choice, *choosing_for_player, asked))
        }
        Question::DivideAmongRecipients { source } => format!("Divide {} among those chosen, at least one each", n(source)),
        Question::ChooseManaTypesToPayGeneric { paying_for, total_mana_cost } => {
            format!("Split the generic part of {total_mana_cost} for {}", n(paying_for))
        }
        Question::OrderCostReductions { paying_for } => {
            format!("Order the cost reductions for {}; the first applies first", n(paying_for))
        }
        Question::OrderCostPayments { paying_for } => {
            format!("Order the costs of {}; the first is paid first", n(paying_for))
        }
        Question::OrderSimultaneousTimestamps => {
            "Order these objects as they arrive together; the first has the earliest timestamp".to_string()
        }
        Question::ManaAbilityWindow { paying_for, mana_cost_beyond_pool } => {
            format!("Pay {mana_cost_beyond_pool} more for {}: activate a mana ability, or stop", n(paying_for))
        }
        Question::ChooseSacrificeForCost { paying_for, how_many } => {
            format!("Sacrifice {how_many} for {}", n(paying_for))
        }
        Question::ChooseReplacementEffectToApply { affected_object } => match affected_object {
            Some(id) => format!("Choose the replacement effect that applies to {}", n(id)),
            None => "Choose the replacement effect that applies to you".to_string(),
        },
        Question::OrderTriggers => {
            "Order your triggered abilities; the first goes on the stack first and resolves last".to_string()
        }
        Question::ApplyOptionalReplacement { replacement_effect_source, .. } => format!("Apply {}'s replacement effect?", n(replacement_effect_source)),
        Question::ApplyOptionalEffect { source } => format!("{}: you may", n(source)),
        Question::PayCostsAsEffectResolves { source, costs } => format!("{}: {}?", n(source), payment_words(costs)),
        Question::ChooseAmountOfManaToPay { source, variable_cost: Cost::Mana(cost), .. } => format!("{}: choose X for {cost}", n(source)),
        Question::ChooseAmountOfManaToPay { source, variable_cost: Cost::AnyAmountOfMana(unit), .. } => {
            format!("{}: how many {unit} do you pay?", n(source))
        }
        // A cost that gains an amount to choose reads by its own words until it has a sentence.
        Question::ChooseAmountOfManaToPay { source, variable_cost, .. } => format!("{}: {}: how much?", n(source), cost_words(variable_cost)),
        Question::AllocatePreventionAmountAmongIncomingDamageSources { prevention_effect_source, prevention_amount_left } => {
            format!("Choose the damage {} prevents ({prevention_amount_left} left)", n(prevention_effect_source))
        }
        Question::ChooseDamageSourceToPreventOrReplace { source } => format!("Choose a source of damage for {}", n(source)),
        Question::ChooseWhichSimultaneousEventTriggersDelayedAbility { ability_source } => {
            format!("Choose which event triggers {}'s delayed ability", n(ability_source))
        }
        Question::ChoosePlayer { source, is_secret_choice, choosing_for_player } => format!("Choose the player {} names{}", n(source), ending_if_secret_or_for_another_player(*is_secret_choice, *choosing_for_player, asked)),
        Question::ChooseColor { source, is_secret_choice, choosing_for_player } => format!("Choose a color for {}{}", n(source), ending_if_secret_or_for_another_player(*is_secret_choice, *choosing_for_player, asked)),
        Question::ChooseCreatureType { source, is_secret_choice, choosing_for_player } => format!("Choose a creature type for {}{}", n(source), ending_if_secret_or_for_another_player(*is_secret_choice, *choosing_for_player, asked)),
        Question::ChooseCardType { source, is_secret_choice, choosing_for_player } => format!("Choose a card type for {}{}", n(source), ending_if_secret_or_for_another_player(*is_secret_choice, *choosing_for_player, asked)),
        Question::ChooseNumber { source, is_secret_choice, choosing_for_player, .. } => format!("Choose a number for {}{}", n(source), ending_if_secret_or_for_another_player(*is_secret_choice, *choosing_for_player, asked)),
        Question::ChooseWord { source, is_secret_choice, choosing_for_player } => format!("Choose a word for {}{}", n(source), ending_if_secret_or_for_another_player(*is_secret_choice, *choosing_for_player, asked)),
        Question::Vote { source, is_secret_choice, choosing_for_player, .. } => format!("Vote for one of {}'s options{}", n(source), ending_if_secret_or_for_another_player(*is_secret_choice, *choosing_for_player, asked)),
        Question::SeparateIntoPiles { source, is_secret_choice, choosing_for_player, how_many_piles_to_make, piles_already_made } => {
            let made: String = piles_already_made
                .iter()
                .enumerate()
                .map(|(at, pile)| match pile.is_empty() {
                    true => format!("pile {} is empty; ", at + 1),
                    false => format!("pile {} is {}; ", at + 1, listed(game, pile)),
                })
                .collect();
            format!(
                "Separate into {how_many_piles_to_make} piles for {}: choose pile {} ({made}pile {how_many_piles_to_make} gets the rest){}",
                n(source),
                piles_already_made.len() + 1,
                ending_if_secret_or_for_another_player(*is_secret_choice, *choosing_for_player, asked)
            )
        }
        Question::ChoosePile { source, is_secret_choice, choosing_for_player, how_many_piles_to_choose: 1, .. } => {
            format!("Choose one of the piles for {}{}", n(source), ending_if_secret_or_for_another_player(*is_secret_choice, *choosing_for_player, asked))
        }
        Question::ChoosePile { source, is_secret_choice, choosing_for_player, how_many_piles_to_choose, piles_already_chosen } => {
            let chosen: String = piles_already_chosen
                .iter()
                .map(|pile| match pile.is_empty() {
                    true => "an empty pile; ".to_string(),
                    false => format!("{}; ", listed(game, pile)),
                })
                .collect();
            let already = match chosen.is_empty() {
                true => String::new(),
                false => format!(" (chosen: {})", chosen.trim_end_matches("; ")),
            };
            format!(
                "Choose {how_many_piles_to_choose} of the piles for {}: pile {} of {how_many_piles_to_choose}{already}{}",
                n(source),
                piles_already_chosen.len() + 1,
                ending_if_secret_or_for_another_player(*is_secret_choice, *choosing_for_player, asked)
            )
        }
        Question::ChoosePlayerAsObjectEnters { entering_object, chosen_player_role, .. } => match chosen_player_role {
            ChosenPlayerRole::ControlsEnteringObject => format!("Choose the opponent who controls {} as it enters", n(entering_object)),
            ChosenPlayerRole::MayPutCountersOnEnteringObject => format!("Choose the opponent who may put counters on {} as it enters", n(entering_object)),
        },
        Question::ChooseWhatEnteringCreatureAttacks { entering_object } => {
            format!("Choose what {} attacks as it enters", n(entering_object))
        }
        Question::PayCostAsObjectEnters { entering_object, replacement_effect_source, cost } => {
            format!("{}: {} as {} enters?", n(replacement_effect_source), cost_words(cost), n(entering_object))
        }
        Question::HaveObjectEnterWith { entering_object, replacement_effect_source, enters_with } => {
            format!("{}: {} as {} enters?", n(replacement_effect_source), enters_with_words(enters_with), n(entering_object))
        }
        Question::ChooseOtherObjectsToMoveAsObjectEnters { entering_object, replacement_effect_source, to_zone } => {
            format!("Choose what goes to the {to_zone:?} as {} changes how {} enters", n(replacement_effect_source), n(entering_object))
        }
        Question::ChooseObjectToCopy { copy_effect_source } => format!("Choose what {} copies", n(copy_effect_source)),
        Question::PutCommanderInCommandZone { commander } => format!("Put {} into the command zone?", n(commander)),
        Question::Discard { source } => match source {
            Some(id) => format!("Discard for {}", n(id)),
            None => "Discard down to your maximum hand size".to_string(),
        },
        Question::Scry { how_many, .. } => format!("Scry {how_many}: choose the cards that go on the bottom"),
        Question::OrderLibraryCards { to_bottom, .. } => {
            format!("Order the cards going on the {}, top-most first", if *to_bottom { "bottom" } else { "top" })
        }
        Question::ChooseLegendToKeep { legend_name } => format!("Legend rule: choose the {legend_name} to keep"),
    }
}

/// An option as a client labels it, one arm per kind of option and no
/// wildcard. An activation is its object and the ability's own text:
/// "Five-Color Land Fixture (#20) · {T}: Add {W}.".
pub fn option_label(game: &GameState, option: &DecisionOption) -> String {
    let n = |id: &ObjectId| named(game, *id);
    match option {
        DecisionOption::Object(id) => n(id),
        DecisionOption::ObjectLKI(existence) => format!("{} as it last existed", n(&existence.id)),
        DecisionOption::Player(player) => player_name(*player),
        DecisionOption::PriorityAction(PriorityAction::Pass) => "Pass".to_string(),
        DecisionOption::PriorityAction(PriorityAction::CastSpell(id)) => format!("Cast {}", n(id)),
        DecisionOption::PriorityAction(PriorityAction::PlayLand(id)) => format!("Play {}", n(id)),
        DecisionOption::PriorityAction(PriorityAction::ActivateAbility(id, ability)) => {
            format!("{} · {}", n(id), ability_text(game, *id, *ability))
        }
        DecisionOption::SingleAttackDeclaration { attacker, attacked_player_or_permanent } => {
            format!("{} attacks {}", n(attacker), attack_target_name(game, attacked_player_or_permanent))
        }
        DecisionOption::SingleBlockDeclaration { blocker, blocked_attacker } => format!("{} blocks {}", n(blocker), n(blocked_attacker)),
        DecisionOption::PrintedManaCost => "Its mana cost".to_string(),
        DecisionOption::AlternativeCost(cost) => alternative_cost_label(cost),
        DecisionOption::CostComponent(CostComponent { cost, paid_with }) if paid_with.is_empty() => cost_words(cost),
        DecisionOption::CostComponent(CostComponent { cost, paid_with }) => format!("{}: {}", cost_words(cost), listed(game, paid_with)),
        DecisionOption::AdditionalCost(cost) => additional_cost_label(cost),
        DecisionOption::Number(number) => number.to_string(),
        DecisionOption::ModeSet(modes) => match modes.as_slice() {
            [] => "No modes".to_string(),
            [one] => format!("Mode {one}"),
            several => format!("Modes {}", several.iter().map(ToString::to_string).collect::<Vec<_>>().join(" and ")),
        },
        DecisionOption::Color(color) => color_name(*color).to_string(),
        DecisionOption::CreatureType(creature_type) => crate::types::card_types::Subtype::Creature(*creature_type).word(),
        DecisionOption::CardType(card_type) => format!("{card_type:?}"),
        DecisionOption::Word(word) => word.to_string(),
        DecisionOption::Pile(pile) if pile.is_empty() => "The empty pile".to_string(),
        DecisionOption::Pile(pile) => format!("The pile of {}", listed(game, pile)),
        DecisionOption::CounterKind(counter) => counter.name().to_string(),
        DecisionOption::ManaTypeToPayGeneric(mana) => ManaSymbol::Colored(*mana).to_string(),
        DecisionOption::TriggerToOrder(TriggerToOrder { trigger_source, trigger_kind, objects_in_trigger_event }) => {
            let which = match trigger_kind {
                TriggerKind::PrintedOrGranted { granted_by, ability_on_object, .. } => ability_words(game, *ability_on_object, *granted_by),
                TriggerKind::Delayed { objects_referred_to } if objects_referred_to.is_empty() => "its delayed ability".to_string(),
                TriggerKind::Delayed { objects_referred_to } => format!("its delayed ability about {}", listed(game, objects_referred_to)),
            };
            let about = if objects_in_trigger_event.is_empty() { String::new() } else { format!(" (for {})", listed(game, objects_in_trigger_event)) };
            format!("{} · {which}{about}", n(&trigger_source.id))
        }
        DecisionOption::Replacement(ReplacementEffectFrom::Resolution { source, created_by_stack_object }) => {
            format!("{} · {}", n(source), resolution_words(game, *source, *created_by_stack_object))
        }
        DecisionOption::Replacement(ReplacementEffectFrom::StaticAbility { object, granted_by, ability_on_object, .. }) => {
            format!("{} · {}", n(&object.id), ability_words(game, *ability_on_object, *granted_by))
        }
        DecisionOption::Replacement(ReplacementEffectFrom::Counters { object, counter_type, effect }) => {
            let which = match effect {
                CounterEffectKind::Replacement => "",
                CounterEffectKind::Prevention => "'s prevention",
            };
            format!("{} · its {} counter{which}", n(&object.id), counter_type.name())
        }
        DecisionOption::Replacement(ReplacementEffectFrom::GameRule { affected_object, rule: GameRuleReplacement::CommanderZone }) => {
            format!("{} · the commander rule", n(&affected_object.id))
        }
    }
}

/// One mode as a client lists it at a choice of modes: its printed place and
/// its words, "1. Counter target spell.", or "Mode 1" where `question` carries
/// none for it.
pub fn mode_label(question: &Question, mode: ModeIndex) -> String {
    let words = match question {
        Question::ChooseModes { mode_texts, .. } => mode_texts.iter().find(|(place, _)| *place == mode).map(|(_, words)| *words),
        _ => None,
    };
    match words {
        Some(words) => format!("{mode}. {words}"),
        None => format!("Mode {mode}"),
    }
}

/// What `option` does, in the rule's own words, for a client that shows them
/// beside the short [`option_label`], as Arena does on a hover
/// (`backlog.md`'s "What a client is handed"). `None` where the label says it
/// all: an ability's text stays in its label, which is what tells two
/// abilities of one object apart. CR 122.1c, d and h state each counter's effect.
pub fn what_the_option_does(option: &DecisionOption) -> Option<&'static str> {
    let DecisionOption::Replacement(ReplacementEffectFrom::Counters { counter_type, effect, .. }) = option else { return None };
    match (counter_type, effect) {
        (CounterKind::Shield, CounterEffectKind::Replacement) => {
            Some("If this permanent would be destroyed as the result of an effect, instead remove a shield counter from it.")
        }
        (CounterKind::Shield, CounterEffectKind::Prevention) => {
            Some("If damage would be dealt to this permanent, prevent that damage and remove a shield counter from it.")
        }
        (CounterKind::Stun, _) => Some("If a permanent with a stun counter on it would become untapped, instead remove a stun counter from it."),
        (CounterKind::Finality, _) => Some("If this permanent would be put into a graveyard from the battlefield, exile it instead."),
        _ => None,
    }
}

/// What made a row, as a person reads it. A spell is its own source, so the
/// name beside this already shows its id and its text is its card's (CR 405.4).
/// An ability's text is the row's, with the stack object that tells two
/// activations apart. Either way its targets follow, since two activations
/// aimed at two creatures differ by nothing else. The row is on the board: CR
/// 616.1 offered it.
fn resolution_words(game: &GameState, source: ObjectId, resolution: ObjectId) -> String {
    let rows = || game.replacement_effects.iter().filter(|row| row.source == source && row.resolution.source == resolution);
    let spell = (source == resolution).then(|| game.objects.get(&source)).flatten().map(|spell| spell.card_data.rules_text.as_str());
    let made_by = match (spell.filter(|text| !text.is_empty()), rows().next().and_then(|row| row.made_by_text)) {
        (Some(text), _) => text.to_string(),
        (None, Some(text)) => format!("{text} ({resolution})"),
        (None, None) => format!("the effect made as {resolution} resolved"),
    };
    // A division's shields hold a target each, and the option names their
    // resolution: its targets are every row's.
    let mut targets: Vec<ObjectOrPlayer> = Vec::new();
    for target in rows().flat_map(|row| &row.targets) {
        if !targets.contains(target) {
            targets.push(*target);
        }
    }
    match targets.is_empty() {
        true => made_by,
        false => format!("{}, targeting {}", made_by.trim_end_matches('.'), targets_listed(game, &targets)),
    }
}

/// `targets`, each as the board names it, as a list a label reads.
fn targets_listed(game: &GameState, targets: &[ObjectOrPlayer]) -> String {
    targets.iter().map(|target| damage_target_name(game, &target.id())).collect::<Vec<_>>().join(" and ")
}

/// An option's ability as a person reads it: its text as the engine read it,
/// and its granter's name when an effect gave it.
fn ability_words(game: &GameState, ability_on_object: AbilityOnObject, granted_by: Option<ObjectId>) -> String {
    let text = ability_on_object.rules_text().unwrap_or(ABILITY_IT_NO_LONGER_HAS);
    granted_by.map_or(text.to_string(), |by| format!("{text}, granted by {}", named(game, by)))
}

/// `ids`, each by its name, as a list a label reads.
fn listed(game: &GameState, ids: &[ObjectId]) -> String {
    ids.iter().map(|id| named(game, *id)).collect::<Vec<_>>().join(" and ")
}

/// Why a seat is being asked again: the answer the engine rejected, and the
/// rule that rejected it.
pub fn rejection(game: &GameState, rejection_reason: &RejectionReason) -> String {
    match rejection_reason {
        RejectionReason::CouldNotComplete(_) => {
            let (words, _) = rejection_words(game, rejection_reason);
            format!("{words} (CR 732.1)")
        }
        RejectionReason::IllegalBlocks { why, .. } => format!("Those blocks are illegal: {}", combat_error(game, why)),
        RejectionReason::PaymentOrderLeavesACostUnpaid(_) => {
            let (words, _) = rejection_words(game, rejection_reason);
            format!("{words} (CR 601.2h)")
        }
        RejectionReason::TotalOutsideItsBound { .. } => {
            let (words, _) = rejection_words(game, rejection_reason);
            format!("{words} (CR 608.2d)")
        }
    }
}

/// What a choose step's question adds after its words, for `asked`: ",
/// secretly" for a secret one, so the player answering knows the others are
/// not to see it; and ", answering for Player 2" where the answer is
/// another player's ("for each player, choose friend or foe").
fn ending_if_secret_or_for_another_player(is_secret_choice: bool, choosing_for_player: PlayerId, asked: PlayerId) -> String {
    let secretly = if is_secret_choice { ", secretly" } else { "" };
    match choosing_for_player == asked {
        true => secretly.to_string(),
        false => format!("{secretly}, answering for {}", player_name(choosing_for_player)),
    }
}

/// "Total power 4 or less", without its capital: what the numbers of a pick
/// must add up to.
pub fn total_limit_words(of: ObjectValue, total_bound: TotalBound) -> String {
    let of = match of {
        ObjectValue::Power => "power",
        ObjectValue::Toughness => "toughness",
    };
    match total_bound {
        TotalBound::AtMost(most) => format!("total {of} {most} or less"),
        TotalBound::AtLeast(least) => format!("total {of} {least} or greater"),
    }
}

/// [`rejection`]'s words with the rule apart, for a client that shows the
/// rule on its own.
pub fn rejection_words(game: &GameState, rejection_reason: &RejectionReason) -> (String, Option<&'static str>) {
    match rejection_reason {
        RejectionReason::CouldNotComplete(action) => (
            format!(
                "{} could not be completed, so it was reversed and its payments canceled",
                option_label(game, &DecisionOption::PriorityAction(action.clone())),
            ),
            Some("732.1"),
        ),
        RejectionReason::PaymentOrderLeavesACostUnpaid(cost) => {
            (format!("That order leaves \"{}\" unpaid, and unpayable costs can't be paid", cost_words(cost)), Some("601.2h"))
        }
        RejectionReason::IllegalBlocks { why, .. } => {
            let (words, rule) = combat_refusal(game, why, Declaring::Blockers);
            (format!("Those blocks are illegal: {words}"), rule)
        }
        RejectionReason::TotalOutsideItsBound { total_kind, total, total_bound } => {
            (format!("Those add up to {total}, and the choice is of {}", total_limit_words(*total_kind, *total_bound)), Some("608.2d"))
        }
    }
}

/// Which declaration a combat error refused, since CR 508.1a and 509.1a
/// state the same requirement for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Declaring {
    Attackers,
    Blockers,
}

/// The rule a combat declaration broke, as the re-asked question shows it.
fn combat_error(game: &GameState, error: &CombatError) -> String {
    match combat_refusal(game, error, Declaring::Blockers) {
        (words, Some(rule)) => format!("{words} (CR {rule})"),
        (words, None) => words,
    }
}

/// Why a creature can't attack or block as `error` says, and the rule: one
/// arm per error and no wildcard.
pub fn combat_refusal(game: &GameState, error: &CombatError, refused: Declaring) -> (String, Option<&'static str>) {
    let n = |id: &ObjectId| named(game, *id);
    let declaration_rule = match refused {
        Declaring::Attackers => "508.1a",
        Declaring::Blockers => "509.1a",
    };
    match error {
        CombatError::NotOnBattlefield(id) => (format!("{} is not on the battlefield", n(id)), None),
        CombatError::NotACreature(id) => (format!("{} is not a creature", n(id)), None),
        CombatError::IsABattle(id) => (format!("{} is also a battle", n(id)), Some(declaration_rule)),
        CombatError::NotControlledByPlayer(id, player) => {
            (format!("{} is not controlled by {}", n(id), player_name(*player)), None)
        }
        CombatError::CreatureIsTapped(id) => (format!("{} is tapped", n(id)), Some(declaration_rule)),
        CombatError::CreatureHasSummoningSickness(id) => (
            format!("{} has not been under its controller's control since their turn began", n(id)),
            Some("302.6"),
        ),
        CombatError::InvalidAttackTarget(id) => (format!("{} can't attack that", n(id)), None),

        CombatError::AttackerNotAttackingThisPlayer(blocker, attacker) => (
            format!("{} is not attacking you, so {} can't block it", n(attacker), n(blocker)),
            Some("509.1a"),
        ),
        CombatError::TooManyBlocks(id, 1) => (format!("{} can block only one attacker", n(id)), Some("509.1a")),
        CombatError::TooManyBlocks(id, max) => (format!("{} can block only {max} attackers", n(id)), None),
        CombatError::HasDefender(id) => (format!("{} has defender and can't attack", n(id)), Some("702.3b")),
        CombatError::CantBlockFlyer(blocker, attacker) => (
            format!("{} has flying, and {} has neither flying nor reach", n(attacker), n(blocker)),
            Some("702.9b"),
        ),
        // A restriction's own words, until `combat-restrictions` gives restrictions ids.
        CombatError::ConstraintViolation(text) => (text.clone(), None),
    }
}

/// The end of a sentence saying which of CR 307.1's conditions `player` misses.
fn timing_miss(player: PlayerId, miss: SorceryTiming) -> String {
    match miss {
        SorceryTiming::NotYourTurn => format!("it is not {}'s turn", player_name(player)),
        SorceryTiming::NotAMainPhase => "it is not a main phase".to_string(),
        SorceryTiming::StackNotEmpty => "the stack is not empty".to_string(),
    }
}

/// Why `player` is not offered `card` to cast, and the rule: one arm per
/// reason and no wildcard.
pub fn cannot_cast(game: &GameState, player: PlayerId, card: ObjectId, reason: &CannotCast) -> (String, Option<&'static str>) {
    let who = player_name(player);
    match reason {
        CannotCast::NotInHand => (format!("it is not in {who}'s hand, and a spell is cast from its caster's hand"), Some("601.3")),
        CannotCast::Land => ("a land is played, never cast".to_string(), Some("305.9")),
        CannotCast::NoSpellAbility => ("it has no spell ability, so nothing would resolve".to_string(), None),
        CannotCast::Timing(miss) => (
            format!(
                "it is not an instant and has no flash, so it is cast only in its caster's main phase with the stack empty, and {}",
                timing_miss(player, *miss),
            ),
            Some("117.1a"),
        ),
        CannotCast::NoLegalTarget => ("one of its targets has no legal choice".to_string(), Some("601.2c")),
        CannotCast::NoLegalModes => (NO_LEGAL_MODES.to_string(), Some("700.2a")),
        CannotCast::AdditionalCost(cost) => {
            let (words, rule) = cannot_pay(player, cost);
            (format!("its additional cost can't be paid: {words}"), rule)
        }
        CannotCast::ManaShort => {
            // The total CR 601.2f would lock in, which is what the
            // enumeration compared (`cost-architecture.md` §3.6).
            let printed = game.objects.get(&card).and_then(|obj| obj.card_data.mana_cost.clone());
            let cost = printed.map_or_else(String::new, |printed| {
                format!(" {}", crate::engine::cost_determination::preview_mana_cost(game, card, &printed))
            });
            (format!("the mana {who} can make now does not cover its cost{cost}"), Some("601.2h"))
        }
    }
}

/// Why `player` is not offered `card` to play as a land, and the rule.
pub fn cannot_play_land(reason: &CannotPlayLand, player: PlayerId) -> (String, Option<&'static str>) {
    let who = player_name(player);
    match reason {
        CannotPlayLand::NotInHand => (format!("it is not in {who}'s hand, and a land is played from its owner's hand"), Some("305.1")),
        CannotPlayLand::NotALand => ("it is not a land".to_string(), Some("305.1")),
        CannotPlayLand::Timing(miss) => (
            format!("a land is played only in its owner's main phase with the stack empty, and {}", timing_miss(player, *miss)),
            Some("305.1"),
        ),
        CannotPlayLand::NoLandDropLeft { played: 1, allowed: 1 } => {
            (format!("{who} has played a land this turn already"), Some("305.2"))
        }
        CannotPlayLand::NoLandDropLeft { played, allowed } => {
            (format!("{who} has played {played} of the {allowed} lands they may play this turn"), Some("305.2a"))
        }
    }
}

/// Why `player` is not offered `ability` of `source` to activate, and the
/// rule.
pub fn cannot_activate(
    game: &GameState,
    player: PlayerId,
    source: ObjectId,
    ability: &AbilityDef,
    reason: &CannotActivate,
) -> (String, Option<&'static str>) {
    let who = player_name(player);
    match reason {
        CannotActivate::NotOnBattlefield => {
            ("it is not on the battlefield, where its abilities function".to_string(), Some("113.6"))
        }
        CannotActivate::NotYours => {
            let controller = controller_or_owner(game, source).map_or_else(|| "another player".to_string(), player_name);
            (format!("{controller} controls it, and only its controller activates its abilities"), Some("602.2"))
        }
        CannotActivate::ManaAbility => (
            "this engine offers a mana ability only while a cost asks for mana, though a player may activate one whenever they have priority".to_string(),
            Some("605.3a"),
        ),
        CannotActivate::NotActivated => ("it is not an activated ability".to_string(), Some("602.1")),
        CannotActivate::Timing(miss) => (
            format!(
                "it is activated only as a sorcery, in its controller's main phase with the stack empty, and {}",
                timing_miss(player, *miss),
            ),
            Some("602.5d"),
        ),
        CannotActivate::SummoningSick => {
            let controller = controller_or_owner(game, source).map_or_else(|| who.clone(), player_name);
            (
                format!(
                    "it has not been under {controller}'s control since their most recent turn began, so an ability with {{T}} or {{Q}} can't begin to be activated"
                ),
                Some("602.5a"),
            )
        }
        CannotActivate::Cost(cost) => cannot_pay(player, cost),
        CannotActivate::ManaShort => {
            let cost = ability.costs().iter().find_map(|cost| match cost {
                Cost::Mana(mana) => Some(format!(" {mana}")),
                _ => None,
            });
            (format!("the mana {who} can make now does not cover its cost{}", cost.unwrap_or_default()), Some("602.2b"))
        }
        CannotActivate::NoLegalTarget => ("one of its targets has no legal choice".to_string(), Some("601.2c")),
        CannotActivate::NoLegalModes => (NO_LEGAL_MODES.to_string(), Some("700.2a")),
    }
}

/// Why a modal spell or ability is not offered: no group of modes its count
/// allows has every target it needs.
const NO_LEGAL_MODES: &str = "no choice of its modes can be made, since a mode whose targets have no legal choice can't be chosen";

/// Why a cost can't be paid by `player`, and the rule.
pub fn cannot_pay(player: PlayerId, reason: &CannotPay) -> (String, Option<&'static str>) {
    let who = player_name(player);
    match reason {
        CannotPay::SourceGone(_) => ("it is not on the battlefield to pay with".to_string(), Some("118.3")),
        CannotPay::AlreadyTapped => ("it is already tapped, so it can't be tapped to pay {T}".to_string(), Some("118.3")),
        CannotPay::NotTapped => ("it is untapped, so it can't be untapped to pay {Q}".to_string(), Some("118.3")),

        CannotPay::PoolShort => (format!("{who}'s mana pool does not hold the mana"), Some("601.2h")),
        CannotPay::TooLittleLife { life, amount } => (format!("{who} has {life} life, less than the {amount} it costs"), Some("119.4")),
        CannotPay::TooFewToSacrifice { matching: 0, .. } => (format!("{who} controls nothing it could sacrifice"), Some("701.21a")),
        CannotPay::TooFewToSacrifice { matching, needed } => (
            format!("{who} controls only {matching} of the {needed} permanents it sacrifices"),
            Some("701.21a"),
        ),
        CannotPay::Unchecked => ("the engine checks no cost of this kind yet, so it never pays one".to_string(), None),
    }
}

/// The text of the ability with this id on the object's effective list, which
/// is where the activation's options came from.
fn ability_text(game: &GameState, id: ObjectId, ability: AbilityId) -> &'static str {
    crate::oracle::characteristics::effective_ability(game, id, ability)
        .map_or(ABILITY_IT_NO_LONGER_HAS, |def| def.rules_text.words)
}

pub(crate) fn alternative_cost_label(cost: &AlternativeCost) -> String {
    match cost {
        AlternativeCost::Flashback(costs) => keyword_and_cost("Flashback", costs),
        AlternativeCost::Overload(costs) => keyword_and_cost("Overload", costs),
        AlternativeCost::Dash(costs) => keyword_and_cost("Dash", costs),
        AlternativeCost::Escape(costs) => keyword_and_cost("Escape", costs),
        AlternativeCost::Evoke(costs) => keyword_and_cost("Evoke", costs),
        AlternativeCost::Bestow(costs) => keyword_and_cost("Bestow", costs),
        AlternativeCost::Custom(text, _) => text.clone(),
    }
}

/// One cost as a sentence says it: "pay {2}{G}{G}", "sacrifice 1".
pub(crate) fn cost_words(cost: &Cost) -> String {
    match cost {
        Cost::TapSelf => "tap it".to_string(),
        Cost::UntapSelf => "untap it".to_string(),
        Cost::Mana(mana) => format!("pay {mana}"),
        Cost::AnyAmountOfMana(unit) => format!("pay any amount of {unit}"),
        Cost::PayLife(n) => format!("pay {n} life"),
        Cost::SacrificeSelf => "sacrifice it".to_string(),
        Cost::Sacrifice(_, n) => format!("sacrifice {n}"),
        Cost::Discard(_, n) => format!("discard {n}"),
        Cost::ExileFromGraveyard(_, n) => format!("exile {n} from your graveyard"),
        Cost::RemoveCounters(_, n) => format!("remove {n} counters"),
        Cost::AddCounters(_, n) => format!("put {n} counters"),
    }
}

/// A payment's costs as a sentence says them, in the order written: "pay
/// {3}", "sacrifice 1 and pay 2 life", "pay {U} and pay any amount of {1}",
/// "pay any amount of {R}".
pub(crate) fn payment_words(costs: &[Cost]) -> String {
    costs.iter().map(cost_words).collect::<Vec<_>>().join(" and ")
}

pub(crate) fn additional_cost_label(cost: &AdditionalCost) -> String {
    match cost {
        AdditionalCost::Kicker(costs) => keyword_and_cost("Kicker", costs),
        AdditionalCost::Buyback(costs) => keyword_and_cost("Buyback", costs),
        AdditionalCost::Entwine(costs) => keyword_and_cost("Entwine", costs),
        AdditionalCost::Casualty(n) => format!("Casualty {n}"),
        AdditionalCost::Bargain => "Bargain".to_string(),
        // An ability word (CR 207.2c), with no "[keyword] [cost]" form.
        AdditionalCost::Strive(_) => "Strive".to_string(),
        AdditionalCost::Custom(text, _) => text.clone(),
        // CR 601.2b announces only an optional cost, so this is never an
        // option; it prints with no name.
        AdditionalCost::Mandatory(_) => "Its additional cost".to_string(),
    }
}

/// What a permanent would enter with, as the question asking about it says
/// it: "put 2 +1/+1 counters on it", or "put one +1/+1 counter on it".
pub(crate) fn enters_with_words(enters_with: &EntersWith) -> String {
    match enters_with {
        EntersWith::Counters { counter_type, how_many: 1 } => format!("put one {} counter on it", counter_type.name()),
        EntersWith::Counters { counter_type, how_many } => format!("put {how_many} {} counters on it", counter_type.name()),
        EntersWith::Tapped => "have it tapped".to_string(),
    }
}

/// A keyworded cost as its option names it: the keyword and the whole cost,
/// its mana and then each other part by its kind and its amount ("Escape
/// {G}{G}{U}{U}, exile 5 from your graveyard"), so two costs of one keyword
/// that differ only past their mana read apart.
fn keyword_and_cost(keyword: &str, costs: &[Cost]) -> String {
    let mana: String = costs
        .iter()
        .filter_map(|cost| match cost {
            Cost::Mana(mana) if mana.symbols.is_empty() => Some("{0}".to_string()),
            Cost::Mana(mana) => Some(mana.to_string()),
            _ => None,
        })
        .collect();
    let parts: Vec<String> = costs
        .iter()
        .filter(|cost| !matches!(cost, Cost::Mana(_)))
        .map(cost_words)
        .collect();
    let whole: Vec<String> = std::iter::once(mana).filter(|mana| !mana.is_empty()).chain(parts).collect();
    match whole.as_slice() {
        [] => keyword.to_string(),
        parts => format!("{keyword} {}", parts.join(", ")),
    }
}

/// A type of mana as a sentence says it: "two red".
pub(crate) fn mana_type_name(mana_type: ManaType) -> &'static str {
    match mana_type {
        ManaType::White => "white",
        ManaType::Blue => "blue",
        ManaType::Black => "black",
        ManaType::Red => "red",
        ManaType::Green => "green",
        ManaType::Colorless => "colorless",
    }
}

pub(crate) fn color_name(color: Color) -> &'static str {
    match color {
        Color::White => "White",
        Color::Blue => "Blue",
        Color::Black => "Black",
        Color::Red => "Red",
        Color::Green => "Green",
    }
}

/// Format the current phase/step for display.
pub fn format_phase(game: &GameState) -> String {
    let phase = phase_name(game.phase.phase_type);
    match game.phase.step {
        Some(step) => format!("{} — {}", phase, step_name(step)),
        None => phase.to_string(),
    }
}

/// A phase as a person reads it.
pub fn phase_name(phase: PhaseType) -> &'static str {
    match phase {
        PhaseType::Beginning => "Beginning",
        PhaseType::Precombat => "Precombat Main",
        PhaseType::Combat => "Combat",
        PhaseType::Postcombat => "Postcombat Main",
        PhaseType::Ending => "Ending",
    }
}

/// A step as a person reads it.
pub fn step_name(step: StepType) -> &'static str {
    match step {
        StepType::Untap => "Untap",
        StepType::Upkeep => "Upkeep",
        StepType::Draw => "Draw",
        StepType::BeginCombat => "Begin Combat",
        StepType::DeclareAttackers => "Declare Attackers",
        StepType::DeclareBlockers => "Declare Blockers",
        StepType::FirstStrikeDamage => "First Strike Damage",
        StepType::CombatDamage => "Combat Damage",
        StepType::EndCombat => "End Combat",
        StepType::End => "End",
        StepType::Cleanup => "Cleanup",
    }
}

// ---------------------------------------------------------------------------
// Event log formatting
// ---------------------------------------------------------------------------

/// "Grizzly Bears (#12)", the shape every line naming an object uses, or
/// "Grizzly Bears (Clone, #12)" when `name` is not its card's, so a copy reads
/// as what it is.
pub fn object_label(game: &GameState, id: ObjectId, name: &str) -> String {
    // ALLOW(printed, as printed): the card's own name, beside the one it has now.
    match game.objects.get(&id).map(|obj| obj.card_data.name.as_str()) {
        Some(card) if card != name => format!("{name} ({card}, {id})"),
        _ => format!("{name} ({id})"),
    }
}

/// The object under the name the record kept for it, where a copy made it
/// other than its card's, else its card's; the bare id for an object the
/// store no longer holds.
fn name_with_id(game: &GameState, id: ObjectId, announced: &NamesAsAnnounced) -> String {
    let kept = announced.as_deref().and_then(|names| names.iter().find(|(named, _)| *named == id));
    match (kept, game.objects.get(&id)) {
        (Some((_, name)), _) => object_label(game, id, name),
        // ALLOW(printed, as printed): no name was kept, so the card's own.
        (None, Some(obj)) => format!("{} ({})", obj.card_data.name, id),
        (None, None) => format!("{}", id),
    }
}

/// An object as `event`'s line names it: as it last existed, where the record
/// keeps a frame of it (`GameEvent::frame_of`, CR 113.7a), and under the name
/// the record kept for it otherwise.
fn named_in(game: &GameState, event: &GameEvent, id: ObjectId, announced: &NamesAsAnnounced) -> String {
    match event.frame_of(id, &game.lki_store) {
        Some(lki) => object_label(game, id, &lki.characteristics().name),
        None => name_with_id(game, id, announced),
    }
}

/// Why a spell or ability fizzled, in CR 608.2b's words.
const DOES_NOT_RESOLVE: &str = "doesn't resolve: every target is illegal (CR 608.2b)";

/// "P1", a player as every line of the log names one.
pub fn player_in_log(player: PlayerId) -> String {
    format!("P{player}")
}

/// "Blessed Wine (#7)'s delayed trigger 1": a delayed triggered ability by
/// its source and the number its creation's line gave it (CR 603.7).
pub fn delayed_trigger_in_log(source: &str, id: DelayedTriggerId) -> String {
    format!("{source}'s delayed trigger {}", id.0)
}

/// An ability as the ability of its source, the way a countered or fizzled
/// line names it: "Soul Warden (#3)'s ability", or a delayed trigger by its
/// number.
fn ability_of_its_source_in_log(source: String, identity: AbilityRef) -> String {
    match identity.ability.delayed_trigger() {
        Some(id) => delayed_trigger_in_log(&source, id),
        None => format!("{source}'s ability"),
    }
}

/// An ability as its source alone, the way a triggered or resolved line names
/// it: "Soul Warden (#3)", or a delayed trigger by its number.
fn ability_as_its_source_in_log(source: String, identity: AbilityRef) -> String {
    match identity.ability.delayed_trigger() {
        Some(id) => delayed_trigger_in_log(&source, id),
        None => source,
    }
}

/// What caused a record, as its log line says it (`replacement-architecture.md`
/// §2b.3): the rule's or the action's name, or whose spell or ability's effect,
/// cost, cast or activation it was, each object as `named` names it.
fn cause_words(cause: &EventCause, named: impl Fn(ObjectId) -> String) -> String {
    match cause {
        EventCause::Effect { resolution, generated_by } => {
            format!("{generated_by:?} of {} [{}]", named(resolution.source), player_in_log(resolution.controller))
        }
        EventCause::Cost { player, paying_for } => format!("Cost of {} [{}]", named(*paying_for), player_in_log(*player)),
        EventCause::Casting(player) => format!("Casting [{}]", player_in_log(*player)),
        EventCause::Activating(player) => format!("Activating [{}]", player_in_log(*player)),
        EventCause::SpecialAction { player, action } => format!("{action:?} [{}]", player_in_log(*player)),
        EventCause::TurnBasedAction(action) => format!("{action:?}"),
        EventCause::StateBasedAction(action) => format!("{action:?}"),
        EventCause::GameRule(rule) => format!("{rule:?}"),
        EventCause::Harness => "Harness".to_string(),
    }
}

/// ", replaced by …": each replacement effect that applied to a move, in
/// order (CR 614.5), marked where it changed where the move goes.
fn replaced_by_words(applied: Option<&[AppliedReplacement]>, named: impl Fn(ObjectId) -> String) -> String {
    let Some(applied) = applied else { return String::new() };
    let each: Vec<String> = applied
        .iter()
        .map(|a| format!("{}{}", cause_words(&a.by, &named), if a.redirected { " (redirected)" } else { "" }))
        .collect();
    format!(", replaced by {}", each.join(", "))
}

/// [`format_event`] of a performed record.
pub fn format_record(game: &GameState, record: &EventRecord) -> String {
    format_event(game, &record.event, &record.names, &record.stamp.cause)
}

/// Format one event, each object named as its record kept it, and a zone
/// change with its act and its cause.
pub fn format_event(game: &GameState, event: &GameEvent, announced: &NamesAsAnnounced, cause: &EventCause) -> String {
    use crate::events::event::GameEvent::*;
    let named = |id: ObjectId| named_in(game, event, id, announced);
    let object_or_player_named = |named_one: ObjectOrPlayer| match named_one {
        ObjectOrPlayer::Object(object) => named(object.id),
        ObjectOrPlayer::Player(player) => player_in_log(player),
    };
    match event {
        ZoneChange { departed, from, to, act, applied, new_epoch: _ } => {
            // The act says what was done and the CR 603.10a frame says every
            // type it had, which is what a Gideon or an artifact creature needs.
            let was = departed.lki().map(|f| {
                // Sorted: `types` is a `HashSet`, and an unsorted log line
                // differs run to run.
                let mut names: Vec<String> = f.characteristics().types.iter().map(|t| format!("{:?}", t)).collect();
                names.sort();
                format!(" ({})", names.join(" "))
            }).unwrap_or_default();
            format!("ZoneChange: {}{} [{}] {:?} -> {:?} [{:?}] by {}{}",
                    named(departed.object().id), was, player_in_log(departed.owner()), from, to, act, cause_words(cause, named), replaced_by_words(applied.as_deref(), named))
        }
        ControlChanged { to, lki } => {
            let from = lki.characteristics().controller;
            format!("ControlChanged: {} [{} -> {}]", named(lki.object().id), player_in_log(from), player_in_log(*to))
        }
        SameZoneMove { zone, act, lki, applied } => {
            format!("SameZoneMove: {} [{}] stays in {:?} [{:?}] by {}{}",
                    named(lki.object().id), player_in_log(lki.owner()), zone, act, cause_words(cause, named), replaced_by_words(applied.as_deref(), named))
        }
        AbilityActivated { identity, controller, .. } => format!(
            "AbilityActivated: {} [{}]", named(identity.source.id), player_in_log(*controller)),
        AbilityTriggered { trigger, origin, controller, .. } => {
            let ability = ability_as_its_source_in_log(named(origin.source()), origin.identity());
            // An object's own trigger also by the number that orders it among
            // the waiting ones; a delayed trigger's name is its number.
            let number = if origin.identity().ability.delayed_trigger().is_some() { String::new() } else { format!(" #{}", trigger.0) };
            format!("AbilityTriggered: {ability} [{}]{number}", player_in_log(*controller))
        }
        AbilityResolved { identity, controller } => format!(
            "AbilityResolved: {} [{}]", ability_as_its_source_in_log(named(identity.source.id), *identity), player_in_log(*controller)),
        DelayedTriggerCreated { id, source, controller, rules_text, duration } => {
            let fires = match duration {
                DelayedDuration::Once => "once",
                DelayedDuration::ThisTurn => "each time this turn",
                DelayedDuration::Reflexive(ReflexiveForm::Does) => "reflexive, if it was done",
                DelayedDuration::Reflexive(ReflexiveForm::Doesnt) => "reflexive, if it was not done",
            };
            format!(
                "DelayedTriggerCreated: {} [{}], {fires}: \"{}\"",
                delayed_trigger_in_log(&named(source.id), *id),
                player_in_log(*controller),
                rules_text.words
            )
        }
        UntilReturnMade { id, source, controller, returns } => {
            let returns: Vec<String> = returns.iter().map(|object| named(object.id)).collect();
            format!("UntilReturnMade: {}'s return {} [{}]: {}", named(source.id), id.0, player_in_log(*controller), returns.join(", "))
        }
        Targeted { target, by, ability_source, controller, instances } => {
            let target = match target {
                ObjectOrPlayer::Object(object) => named(object.id),
                ObjectOrPlayer::Player(player) => player_in_log(*player),
            };
            let by = match ability_source {
                Some(source) => format!("{}'s ability", named(source.id)),
                None => named(by.id),
            };
            let instances = if *instances > 1 { format!(", chosen for {instances} instances") } else { String::new() };
            format!("Targeted: {target} by {by} [{}]{instances}", player_in_log(*controller))
        }
        Tapped { object } => format!("Tapped: {}", named(object.id)),
        Untapped { object } => format!("Untapped: {}", named(object.id)),
        CardDrawn { player_id, card, .. } => {
            format!("CardDrawn: {} drew {}", player_in_log(*player_id), named(card.id))
        }
        ManaAdded { player_id, source, mana, tapped_for_mana, .. } => {
            let mana_str: Vec<String> = mana.iter()
                .map(|(t, v)| format!("{:?}:{}", t, v))
                .collect();
            format!(
                "ManaAdded: {} from {} [{}]{}",
                player_in_log(*player_id),
                named(source.id),
                mana_str.join(", "),
                if *tapped_for_mana { " tapped for mana" } else { "" },
            )
        }
        DamageDealt { source, source_lki: _, recipient, amount, excess, is_combat } => {
            let recipient = object_or_player_named(*recipient);
            let source = named(source.id);
            let excess = if *excess > 0 { format!(", {excess} excess") } else { String::new() };
            format!(
                "DamageDealt: {} -> {} for {}{}{}",
                source,
                recipient,
                amount,
                excess,
                if *is_combat { " (combat)" } else { "" },
            )
        }
        DamagePrevented { recipient, amount, by: _ } => {
            let recipient = object_or_player_named(*recipient);
            format!("DamagePrevented: {} to {} by {}", amount, recipient, cause_words(cause, named))
        }
        PhaseBegin { phase, player } => format!("PhaseBegin: {:?} [{}]", phase, player_in_log(*player)),
        StepBegin { step, player } => format!("StepBegin: {:?} [{}]", step, player_in_log(*player)),
        TurnBegin { player, turn_number } => format!("TurnBegin: {} turn {}", player_in_log(*player), turn_number),
        PermanentEnteredBattlefield { object, controller } => {
            format!("ETB: {} [{}]", named(object.id), player_in_log(*controller))
        }
        LifeChanged { player_id, old, new, source, .. } => {
            let src = match source {
                Some(source) => format!(" (source: {})", named(source.id)),
                None => String::new(),
            };
            format!("LifeChanged: {} {} -> {}{}", player_in_log(*player_id), old, new, src)
        }
        AttackersDeclared { attackers } => {
            let attacks: Vec<String> = attackers
                .iter()
                .map(|&(attacker, target)| {
                    let attacked = match target {
                        AttackTarget::Player(player) => player_in_log(player),
                        AttackTarget::Planeswalker(id) | AttackTarget::Battle(id) => named(id),
                    };
                    format!("{} -> {}", named(attacker.id), attacked)
                })
                .collect();
            format!("AttackersDeclared: [{}]", attacks.join(", "))
        }
        RemovedFromCombat { removed } => {
            let exits: Vec<String> = removed
                .iter()
                .map(|exit| {
                    let name = named(exit.object.id);
                    match (exit.attacking, exit.blocking.as_slice()) {
                        (Some(AttackTarget::Player(player)), _) => format!("{name} attacking {}", player_in_log(player)),
                        (Some(AttackTarget::Planeswalker(id) | AttackTarget::Battle(id)), _) => {
                            format!("{name} attacking {}", named(id))
                        }
                        (None, []) => name,
                        (None, blocked) => {
                            let blocked: Vec<String> = blocked.iter().map(|attacker| named(attacker.id)).collect();
                            format!("{name} blocking {}", blocked.join(" and "))
                        }
                    }
                })
                .collect();
            format!("RemovedFromCombat: [{}]", exits.join(", "))
        }
        BlockersDeclared { blocks, unblocked } => {
            let pairs: Vec<String> = blocks.iter()
                .map(|(b, a)| format!("{} blocks {}", named(b.id), named(a.id)))
                .chain(unblocked.iter().map(|a| format!("{} unblocked", named(a.id))))
                .collect();
            format!("BlockersDeclared: [{}]", pairs.join(", "))
        }
        BecameBlocked { attacker } => format!("BecameBlocked: {}", named(attacker.id)),
        SpellCast { spell, caster } => {
            format!("SpellCast: {} casts {}", player_in_log(*caster), named(spell.id))
        }
        SpellCountered { countered_by, lki } => format!(
            "SpellCountered: {} [{}] countered by {}",
            named(lki.object().id),
            player_in_log(lki.characteristics().controller),
            named(countered_by.id)
        ),
        AbilityCountered { identity, controller, countered_by } => format!(
            "AbilityCountered: {} [{}] countered by {}",
            ability_of_its_source_in_log(named(identity.source.id), *identity), player_in_log(*controller), named(countered_by.id)),
        SpellFizzled { spell, controller } => format!("SpellFizzled: {} [{}] {DOES_NOT_RESOLVE}", named(spell.id), player_in_log(*controller)),
        AbilityFizzled { identity, controller } => format!(
            "AbilityFizzled: {} [{}] {DOES_NOT_RESOLVE}", ability_of_its_source_in_log(named(identity.source.id), *identity), player_in_log(*controller)),
        PlayerLost { player_id } => format!("PlayerLost: {} by {}", player_in_log(*player_id), cause_words(cause, named)),
        PlayerWon { player_id } => format!("PlayerWon: {}", player_in_log(*player_id)),
        GameEndedInADraw => format!("GameEndedInADraw: by {}", cause_words(cause, named)),
        CountersPutOn { subject, counter_type, n, by, now } => format!(
            "CountersPutOn: {} {} counter(s) put on {} by {} (now {})",
            n, counter_type.name(), object_or_player_named(*subject), player_in_log(*by), now
        ),
        CountersRemovedFrom { subject, counter_type, n, by, now } => {
            let whom = by.map_or_else(|| "a rule".to_string(), player_in_log);
            format!(
                "CountersRemovedFrom: {} {} counter(s) removed from {} by {} (now {})",
                n, counter_type.name(), object_or_player_named(*subject), whom, now
            )
        }
        Scried { player_id, n, looked_at } => {
            // Both numbers, and they differ only on a short library — which is
            // the case Elrond, Master of Healing's ruling is about, so a log
            // that showed one would hide it.
            format!("Scried: {} scry {} (looked at {})", player_in_log(*player_id), n, looked_at)
        }
        LibraryShuffled { player_id } => format!("LibraryShuffled: {}", player_in_log(*player_id)),
        ChoicesRevealed { answers } => {
            let each: Vec<String> = answers
                .iter()
                .map(|answer| {
                    let who = answer.choosing_for_player.map_or_else(|| "at random".to_string(), player_in_log);
                    let chose = match &answer.value {
                        ChosenValue::Color(color) => color_name(*color).to_string(),
                        ChosenValue::CreatureType(creature_type) => crate::types::card_types::Subtype::Creature(*creature_type).word(),
                        ChosenValue::CardType(card_type) => format!("{card_type:?}"),
                        ChosenValue::Number(number) => number.to_string(),
                        ChosenValue::Word(word) => word.to_string(),
                        ChosenValue::Player(player) => player_in_log(*player),
                        ChosenValue::Objects(objects) => objects.iter().map(|object| named(object.id)).collect::<Vec<_>>().join(", "),
                        ChosenValue::PileSeparation(piles) => piles
                            .iter()
                            .map(|pile| format!("[{}]", pile.iter().map(|object| named(object.id)).collect::<Vec<_>>().join(", ")))
                            .collect::<Vec<_>>()
                            .join(" "),
                        ChosenValue::Divided(shares) => {
                            shares.iter().map(|(object, share)| format!("{} ({share})", named(object.id))).collect::<Vec<_>>().join(", ")
                        }
                    };
                    format!("{who} chose {chose}")
                })
                .collect();
            format!("ChoicesRevealed: {}", each.join("; "))
        }
        Attached { attachment, host, former_host } => match former_host {
            Some(former) => format!(
                "Attached: {} to {} (from {})",
                named(attachment.id), named(host.id), named(former.id)
            ),
            None => format!("Attached: {} to {}", named(attachment.id), named(host.id)),
        },
        Unattached { attachment, former_host, route, .. } => format!(
            "Unattached: {} from {} ({:?})",
            named(attachment.id), named(former_host.id), route
        ),
        LeftTheGame { departed, from } => {
            format!("LeftTheGame: {} ({}, from {:?})", named(departed.object().id), player_in_log(departed.owner()), from)
        }
        TokenCreated { token, owner, zone, .. } => {
            format!("TokenCreated: {} ({}, in {:?})", named(token.id), player_in_log(*owner), zone)
        }
        TokenCeasedToExist { token } => {
            format!("TokenCeasedToExist: {}", named(token.id))
        }
        StateBasedActionPerformed => "StateBasedActionPerformed".to_string(),
    }
}

/// Which of `records` are lines in a game's log: every record but the ones
/// the log leaves implicit, a rule's sweep with no choice in it (the end of
/// combat's removal, CR 511.3, and the untap step's untaps, CR 502.3) and a
/// mana ability's activation, which its tap and its mana already say (CR
/// 605.3b). One a triggered ability read is a line: each `AbilityTriggered` names
/// the record it matched, and that record's whole event shows, every record
/// of it for a "one or more" trigger (CR 603.2c). The triggers are read off
/// `game`'s whole recorded stream, since they come after the event they
/// read. The full event log (`format_event_log`) keeps every record.
pub fn log_lines<'a>(game: &GameState, records: &'a [EventRecord]) -> Vec<&'a EventRecord> {
    let recorded = game.recorded_events();
    let all = recorded.records();
    let read: Vec<_> = all
        .iter()
        .filter_map(|record| match record.event {
            GameEvent::AbilityTriggered { caused_by, .. } => caused_by,
            _ => None,
        })
        .collect();
    let read_events: Vec<_> = all.iter().filter(|record| read.contains(&record.seq)).filter_map(|record| record.stamp.batch).collect();
    records
        .iter()
        .filter(|record| {
            !the_log_leaves_implicit(record)
                || read.contains(&record.seq)
                || record.stamp.batch.is_some_and(|batch| read_events.contains(&batch))
        })
        .collect()
}

/// A rule's sweep over many permanents with no choice in it, or a mana
/// ability's activation.
fn the_log_leaves_implicit(record: &EventRecord) -> bool {
    matches!(
        (&record.event, record.stamp.cause),
        (GameEvent::RemovedFromCombat { .. }, EventCause::GameRule(GameRule::CombatEnds))
            | (GameEvent::Untapped { .. }, EventCause::TurnBasedAction(TurnBasedAction::Untap))
            | (GameEvent::AbilityActivated { mana_ability: true, .. }, _)
    )
}

/// Format every recorded event with resolved card names, and each question
/// the engine answered without asking before the record it preceded. The
/// game must be recording (`GameState::record_events`).
pub fn format_event_log(game: &GameState) -> Vec<String> {
    let recorded = game.recorded_events();
    let mut unasked = recorded.unasked().iter().peekable();
    let mut lines = Vec::new();
    for record in recorded.records() {
        while let Some(question) = unasked.next_if(|question| question.before <= record.seq) {
            lines.push(format_unasked(game, question));
        }
        lines.push(format_record(game, record));
    }
    lines.extend(unasked.map(|question| format_unasked(game, question)));
    lines
}

/// A question the engine answered without asking: whose it was, the
/// question, the answer, and why (`plans/elisions.md`).
pub fn format_unasked(game: &GameState, unasked: &UnaskedChoice) -> String {
    let UnaskedChoice { player, question, answer, why, .. } = unasked;
    let named = |option: &DecisionOption| match option {
        DecisionOption::Player(player) => player_in_log(*player),
        other => other.as_logged(game),
    };
    let listed = |options: &[DecisionOption]| match options {
        [] => "none".to_string(),
        some => some.iter().map(named).collect::<Vec<_>>().join(", "),
    };
    let answered = match answer {
        UnaskedAnswer::Picks(picks) => listed(picks),
        UnaskedAnswer::Number(number) => number.to_string(),
        UnaskedAnswer::Allocation(parts) => {
            parts.iter().map(|(part, amount)| format!("{amount} to {}", named(part))).collect::<Vec<_>>().join(", ")
        }
        UnaskedAnswer::Order(items) => format!("{} in that order", listed(items)),
    };
    let referenced_object = question.referenced_object().map(|id| format!(" for {}", name_with_id(game, id, &None))).unwrap_or_default();
    let reason = match why {
        Unasked::OneLegalAnswer => "its one legal answer",
        Unasked::OneGame(Elision::ReplacementOrder) => "every order leaves one game (CR 616.1)",
        Unasked::OneGame(Elision::TriggerOrder) => "every order leaves one game (CR 603.3b)",
        Unasked::OneGame(Elision::DelayedTriggerCause) => "every event leaves one game (CR 603.7b)",
        Unasked::OneGame(Elision::CostReductionOrder) => "every order leaves one game (CR 601.2f)",
        Unasked::OneGame(Elision::PaymentOrder) => "every order leaves one game (CR 601.2h)",
        Unasked::OneGame(Elision::EntryOrder) => "every order leaves one game (CR 613.7m)",
    };
    format!("NotAsked: {} {}{referenced_object}: {answered}, {reason}", player_in_log(*player), question.as_str())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::cards::{fixtures, printings};
    use crate::events::event::DepartedObject;
    use crate::objects::card_data::CardDataBuilder;
    use crate::objects::object::GameObject;
    use crate::state::battlefield::PermanentState;
    use crate::state::game_state::{GameState, Phase};
    use crate::types::card_types::{CardType, CreatureType};
    use crate::types::effects::TokenDefinition;
    use crate::types::zones::Zone;

    #[test]
    fn a_target_reads_with_its_share() {
        assert_eq!(target_with_share(&player_name(1), 2), "Player 1 for 2");
    }

    /// A mode reads as its place and its line of Cryptic Command's text, and
    /// as its place alone where the question carries no words for it.
    #[test]
    fn a_mode_reads_as_its_place_and_its_words() {
        let cryptic = printings::cryptic_command();
        let node = cryptic.abilities[0].effect.modal().expect("Cryptic Command is modal");
        let question = Question::ChooseModes { source: ObjectId::UNASSIGNED, mode_texts: node.words() };
        assert_eq!(mode_label(&question, ModeIndex::printed(1)), "1. Counter target spell.");
        assert_eq!(mode_label(&question, ModeIndex::printed(4)), "4. Draw a card.");
        let wordless = Question::ChooseModes { source: ObjectId::UNASSIGNED, mode_texts: Vec::new() };
        assert_eq!(mode_label(&wordless, ModeIndex::printed(2)), "Mode 2");
    }

    #[test]
    fn a_counters_words_sit_beside_its_short_label() {
        let mut game = GameState::new(2, 20);
        let bears = game.add_object(GameObject::new(printings::grizzly_bears(), 0, Zone::Battlefield));
        let object = game.object_ref(bears).expect("the Bears are in the store");
        let counter = |counter_type, effect| DecisionOption::Replacement(ReplacementEffectFrom::Counters { object, counter_type, effect });

        let finality = counter(CounterKind::Finality, CounterEffectKind::Replacement);
        assert_eq!(option_label(&game, &finality), format!("Grizzly Bears ({bears}) · its finality counter"));
        assert_eq!(what_the_option_does(&finality), Some("If this permanent would be put into a graveyard from the battlefield, exile it instead."));

        let shield = what_the_option_does(&counter(CounterKind::Shield, CounterEffectKind::Replacement));
        let its_prevention = what_the_option_does(&counter(CounterKind::Shield, CounterEffectKind::Prevention));
        assert_ne!(shield, its_prevention, "CR 122.1c's two effects are worded apart");
        assert!(what_the_option_does(&counter(CounterKind::Stun, CounterEffectKind::Replacement)).is_some());
        assert_eq!(what_the_option_does(&DecisionOption::Object(bears)), None, "an object's label says it all");
    }

    #[test]
    fn test_card_name() {
        let mut game = GameState::new(2, 20);
        let data = CardDataBuilder::new("Forest").card_type(CardType::Land).build();
        let obj = GameObject::new(data, 0, Zone::Hand);
        let id = game.add_object(obj);

        assert_eq!(card_name(&game, id), "Forest");
    }

    #[test]
    fn test_format_permanent_creature() {
        let mut game = GameState::new(2, 20);
        let data = CardDataBuilder::new("Grizzly Bears")
            .card_type(CardType::Creature)
            .power_toughness(2, 2)
            .build();
        let obj = GameObject::new(data, 0, Zone::Battlefield);
        let id = game.add_object(obj);
        let entry = PermanentState::new(id, 0, 0);
        game.insert_battlefield_entity(id, entry);

        let display = format_permanent(&game, id);
        assert!(display.contains("Grizzly Bears"));
        assert!(display.contains("2/2"));
    }

    #[test]
    fn test_format_permanent_tapped() {
        let mut game = GameState::new(2, 20);
        let data = CardDataBuilder::new("Forest")
            .card_type(CardType::Land)
            .build();
        let obj = GameObject::new(data, 0, Zone::Battlefield);
        let id = game.add_object(obj);
        let mut entry = PermanentState::new(id, 0, 0);
        entry.tapped = true;
        game.insert_battlefield_entity(id, entry);

        let display = format_permanent(&game, id);
        assert!(display.contains("tapped"));
    }

    #[test]
    fn test_format_phase() {
        let mut game = GameState::new(2, 20);
        game.set_turn_position(Phase::new(PhaseType::Precombat));
        assert_eq!(format_phase(&game), "Precombat Main");

        game.set_turn_position(Phase::new(PhaseType::Beginning));
        assert!(format_phase(&game).contains("Untap"));
    }

    #[test]
    fn test_format_permanent_with_mana_ability() {
        use crate::types::card_types::*;
        use crate::types::mana::ManaType;

        let mut game = GameState::new(2, 20);
        let forest = CardDataBuilder::new("Forest")
            .card_type(CardType::Land)
            .supertype(Supertype::Basic)
            .mana_ability_single(ManaType::Green)
            .build();
        let obj = GameObject::new(forest, 0, Zone::Battlefield);
        let id = game.add_object(obj);
        let entry = PermanentState::new(id, 0, 0);
        game.insert_battlefield_entity(id, entry);

        assert_eq!(format_permanent(&game, id), "Forest\n{T}: Add {G}.");
    }

    #[test]
    fn a_clone_copying_grizzly_bears_shows_as_grizzly_bears() {
        use crate::engine::actions::ActionContext;
        use crate::test_support::{put_in_graveyard, put_on_battlefield, setup_two_player_game, RecordingDecisionProvider};
        use crate::types::zones::ZoneChangeAct;

        let mut game = setup_two_player_game();
        put_on_battlefield(&mut game, crate::cards::printings::grizzly_bears(), 0);
        let clone = put_in_graveyard(&mut game, crate::cards::printings::clone(), 0);
        let dp = RecordingDecisionProvider::picking(0);
        game.change_zone(clone, Zone::Battlefield, ZoneChangeAct::Put, &ActionContext::new(&dp)).unwrap();
        assert!(dp.kinds()[0] == "ChooseObjectToCopy", "{:?}", dp.kinds());

        assert_eq!(card_name(&game, clone), "Grizzly Bears");
        assert_eq!(format_permanent(&game, clone), "Grizzly Bears 2/2 (sick)");
        assert_eq!(
            printed_faces(&game, clone),
            ["Clone {3}{U}\nCreature — Shapeshifter\nYou may have this creature enter as a copy of any creature on the battlefield.\n0/0"],
            "as printed, it is still Clone"
        );
    }
    #[test]
    fn the_log_names_a_copy_as_it_was_at_each_event() {
        use crate::engine::actions::{ActionContext, GameAction};
        use crate::test_support::{
            put_in_graveyard, put_on_battlefield, setup_two_player_game, test_ctx, RecordingDecisionProvider,
        };
        use crate::types::zones::ZoneChangeAct;

        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, crate::cards::printings::grizzly_bears(), 0);
        let clone = put_in_graveyard(&mut game, crate::cards::printings::clone(), 0);
        let dp = RecordingDecisionProvider::picking(0);
        game.change_zone(clone, Zone::Battlefield, ZoneChangeAct::Put, &ActionContext::new(&dp)).unwrap();
        game.execute_action(GameAction::Tap { object: clone }, &test_ctx()).unwrap();
        game.change_zone(clone, Zone::Graveyard, ZoneChangeAct::Destroyed, &test_ctx()).unwrap();
        // And one made a copy by a row, as Cytoshape does (CR 707.2), until
        // the row ends.
        let shaped = put_on_battlefield(&mut game, crate::test_support::vanilla_creature(1, 1, &[]), 0);
        let values = crate::engine::layers::copy::copiable_values(&game, bears).unwrap();
        let timestamp = game.allocate_timestamp();
        let row = crate::test_support::continuous_effect_on(
            shaped,
            crate::engine::layers::types::Layer::Layer1Copy,
            timestamp,
            crate::engine::layers::types::EffectModification::CopyFrom(Arc::new(values)),
        );
        let row = game.continuous_effects.add(row);
        game.execute_action(GameAction::Tap { object: shaped }, &test_ctx()).unwrap();
        game.continuous_effects.remove(row);
        game.execute_action(GameAction::Untap { object: shaped }, &test_ctx()).unwrap();

        // Formatted after it died: each line names it as it was then. A zone
        // change names the object as it was in the zone it left.
        let log = format_event_log(&game);
        let has = |line: String| assert!(log.contains(&line), "{line}\n{log:#?}");
        // Its own CR 707.9 replacement applied to its entry, and is named. A
        // card leaving a graveyard carries its frame (CR 603.10a), so its type
        // there is printed as a permanent's is.
        has(format!(
            "ZoneChange: Clone ({clone}) (Creature) [P0] Graveyard -> Battlefield [Put] by Harness, replaced by StaticAbility of Clone ({clone}) [P0]"
        ));
        has(format!("ETB: Grizzly Bears (Clone, {clone}) [P0]"));
        has(format!("Tapped: Grizzly Bears (Clone, {clone})"));
        has(format!("ZoneChange: Grizzly Bears (Clone, {clone}) (Creature) [P0] Battlefield -> Graveyard [Destroyed] by Harness"));
        has(format!("Tapped: Grizzly Bears (Test Creature, {shaped})"));
        has(format!("Untapped: Test Creature ({shaped})"));
    }

    #[test]
    fn a_type_line_prints_in_printed_order() {
        let line = |card: Arc<CardData>| type_line(&card.supertypes, &card.types, &card.subtypes);
        assert_eq!(line(printings::containment_priest()), "Creature — Human Cleric");
        assert_eq!(line(printings::dryad_arbor()), "Land Creature — Forest Dryad");
        assert_eq!(line(printings::nykthos_paragon()), "Enchantment Creature — Human Soldier");
        assert_eq!(line(printings::archelos_lagoon_mystic()), "Legendary Creature — Turtle Shaman");
        assert_eq!(line(printings::bayou()), "Land — Swamp Forest");
    }

    fn words(section: &[TypeWord]) -> Vec<(&str, TypeWordStatus)> {
        section.iter().map(|word| (word.text.as_str(), word.status)).collect()
    }

    #[test]
    fn blood_moon_leaves_bayous_land_types_in_place_as_lost_and_adds_mountain_last() {
        use crate::test_support::{put_on_battlefield, setup_two_player_game};
        use TypeWordStatus::{Gained, Kept, Lost};

        let mut game = setup_two_player_game();
        let bayou = put_on_battlefield(&mut game, crate::cards::printings::bayou(), 0);
        assert_eq!(type_line_now(&game, bayou).to_string(), "Land — Swamp Forest");
        put_on_battlefield(&mut game, crate::cards::printings::blood_moon(), 1);

        let line = type_line_now(&game, bayou);
        assert_eq!(words(&line.front), [("Land", Kept)]);
        assert_eq!(words(&line.subtypes), [("Swamp", Lost), ("Forest", Lost), ("Mountain", Gained)]);
        assert_eq!(line.to_string(), "Land — Mountain");
    }

    #[test]
    fn a_gained_type_takes_its_place_and_a_gained_subtype_goes_last() {
        use crate::engine::layers::types::{EffectModification, Layer};
        use crate::test_support::{put_on_battlefield, continuous_effect_on, setup_two_player_game};
        use crate::types::card_types::CreatureType;
        use TypeWordStatus::{Gained, Kept, Lost};

        let mut game = setup_two_player_game();
        let bear = CardDataBuilder::new("Test Bear")
            .card_type(CardType::Creature)
            .subtype(Subtype::Creature(CreatureType::Bear))
            .power_toughness(2, 2)
            .build();
        let bear = put_on_battlefield(&mut game, bear, 0);
        for modification in [
            EffectModification::AddType(CardType::Artifact),
            EffectModification::AddSupertype(Supertype::Legendary),
            EffectModification::AddSubtype(Subtype::Creature(CreatureType::Elf)),
            EffectModification::SetSubtypes(Subtypes::from([Subtype::Creature(CreatureType::Goblin)])),
        ] {
            let timestamp = game.allocate_timestamp();
            game.continuous_effects.add(continuous_effect_on(bear, Layer::Layer4Type, timestamp, modification));
        }

        let line = type_line_now(&game, bear);
        assert_eq!(words(&line.front), [("Legendary", Gained), ("Artifact", Gained), ("Creature", Kept)]);
        assert_eq!(words(&line.subtypes), [("Bear", Lost), ("Goblin", Gained)], "the Elf came and went");
        assert_eq!(line.to_string(), "Legendary Artifact Creature — Goblin");
    }

    #[test]
    fn a_copy_reads_against_what_it_copied_and_every_creature_type_is_one_word() {
        use crate::engine::actions::ActionContext;
        use crate::test_support::{put_in_graveyard, put_on_battlefield, setup_two_player_game, RecordingDecisionProvider};
        use crate::types::card_types::CreatureType;
        use crate::types::zones::ZoneChangeAct;

        let mut game = setup_two_player_game();
        put_on_battlefield(&mut game, crate::cards::printings::samite_healer(), 0);
        let clone = put_in_graveyard(&mut game, crate::cards::printings::clone(), 0);
        let dp = RecordingDecisionProvider::picking(0);
        game.change_zone(clone, Zone::Battlefield, ZoneChangeAct::Put, &ActionContext::new(&dp)).unwrap();
        let line = type_line_now(&game, clone);
        assert!(line.front.iter().chain(&line.subtypes).all(|word| word.status == TypeWordStatus::Kept), "{line:?}");
        assert_eq!(line.to_string(), "Creature — Human Cleric", "its own Shapeshifter is no part of it");

        let mut every = (*CardDataBuilder::new("Every-Type Fixture")
            .card_type(CardType::Creature)
            .subtype(Subtype::Creature(CreatureType::Shapeshifter))
            .power_toughness(1, 1)
            .build())
        .clone();
        every.subtypes.insert_every_creature_type();
        let every = put_on_battlefield(&mut game, Arc::new(every), 0);
        assert_eq!(type_line_now(&game, every).to_string(), "Creature — Shapeshifter (every creature type)");

        // One pass of the board gives every object the line a pass for it alone would.
        use crate::test_support::put_in_hand;
        put_on_battlefield(&mut game, crate::cards::printings::bayou(), 1);
        put_on_battlefield(&mut game, crate::cards::printings::blood_moon(), 1);
        put_in_hand(&mut game, crate::cards::printings::dryad_arbor(), 1);
        put_in_graveyard(&mut game, crate::cards::printings::archelos_lagoon_mystic(), 1);
        let lines = TypeLines::new(&game);
        for id in game.objects.keys() {
            let now = compute_characteristics(&game, id).unwrap();
            assert_eq!(lines.of(&game, id, &now), type_line_now(&game, id), "{}", named(&game, id));
        }
    }

    #[test]
    fn every_flag_keyword_prints_in_the_enums_order() {
        use crate::test_support::{put_on_battlefield, setup_two_player_game, vanilla_creature};

        let mut game = setup_two_player_game();
        let flags = [FlagKeyword::Shroud, FlagKeyword::Flying, FlagKeyword::Intimidate, FlagKeyword::Flash];
        let id = put_on_battlefield(&mut game, vanilla_creature(1, 1, &flags), 0);
        assert_eq!(format_permanent(&game, id), "Test Creature 1/1 [flash, flying, intimidate, shroud]");
    }

    fn activation_labels(game: &GameState, id: ObjectId) -> Vec<String> {
        get_effective_abilities(game, id)
            .iter()
            .filter(|ability| matches!(ability.ability_type, AbilityType::Mana(_) | AbilityType::Activated(_)))
            .map(|ability| option_label(game, &DecisionOption::PriorityAction(PriorityAction::ActivateAbility(id, ability.id))))
            .collect()
    }

    /// An activation is its object and the ability's own text: a five-color
    /// land's five, a cost that sacrifices the source, a life payment, a
    /// sequence, and an amount above one.
    #[test]
    fn an_activation_is_labeled_by_its_object_and_its_text() {
        use crate::test_support::{put_on_battlefield, setup_two_player_game};

        let mut game = setup_two_player_game();
        for (card, texts) in [
            (fixtures::five_color_land_fixture(), vec!["{T}: Add {W}.", "{T}: Add {U}.", "{T}: Add {B}.", "{T}: Add {R}.", "{T}: Add {G}."]),
            (printings::mind_stone(), vec!["{T}: Add {C}.", "{1}, {T}, Sacrifice this artifact: Draw a card."]),
            (printings::yawgmoths_bargain(), vec!["Pay 1 life: Draw a card."]),
            (
                printings::elvish_warmaster(),
                vec!["{5}{G}{G}: Elves you control get +2/+2 and gain deathtouch until end of turn."],
            ),
            (printings::sol_ring(), vec!["{T}: Add {C}{C}."]),
        ] {
            let id = put_on_battlefield(&mut game, card, 0);
            let expected: Vec<String> = texts.iter().map(|text| format!("{} · {text}", named(&game, id))).collect();
            assert_eq!(activation_labels(&game, id), expected);
        }
    }

    /// What a permanent's abilities say is read off its effective list: Blood
    /// Moon leaves a dual CR 305.7's Mountain ability, and a creature lists and
    /// activates the ability Citanul Hierophants grants it.
    #[test]
    fn a_permanent_shows_the_text_of_the_abilities_it_has_now() {
        use crate::test_support::{put_on_battlefield, setup_two_player_game};

        let mut game = setup_two_player_game();
        let sea = put_on_battlefield(&mut game, printings::underground_sea(), 0);
        assert_eq!(format_permanent(&game, sea), "Underground Sea\n{T}: Add {U}.\n{T}: Add {B}.");
        put_on_battlefield(&mut game, printings::blood_moon(), 1);
        assert_eq!(format_permanent(&game, sea), "Underground Sea\n{T}: Add {R}.");

        let bears = put_on_battlefield(&mut game, printings::grizzly_bears(), 0);
        put_on_battlefield(&mut game, printings::citanul_hierophants(), 0);
        assert_eq!(format_permanent(&game, bears), "Grizzly Bears 2/2\n{T}: Add {G}.");
        assert_eq!(activation_labels(&game, bears), [format!("Grizzly Bears ({bears}) · {{T}}: Add {{G}}.")]);
    }

    /// A paragraph shows once: Platinum Angel's second is one ability making
    /// two "can't"s, and CR 603.11's is two abilities. The same words are two
    /// abilities when one is printed and one granted: Dryad Arbor's own mana
    /// ability and the one Citanul Hierophants grants it.
    #[test]
    fn a_printed_ability_shows_once_and_a_granted_one_beside_it() {
        use crate::test_support::{put_on_battlefield, setup_two_player_game};

        let mut game = setup_two_player_game();
        let angel = put_on_battlefield(&mut game, printings::platinum_angel(), 0);
        assert_eq!(
            format_permanent(&game, angel),
            "Platinum Angel 4/4 [flying]\nYou can't lose the game and your opponents can't win the game."
        );
        let etchings = put_on_battlefield(&mut game, crate::test_support::one_paragraph_two_abilities(), 0);
        assert_eq!(
            format_permanent(&game, etchings),
            "Fixture Etchings\nReveal the first card you draw each turn. Whenever you reveal a basic land card this way, draw a card."
        );
        let arbor = put_on_battlefield(&mut game, printings::dryad_arbor(), 0);
        put_on_battlefield(&mut game, printings::citanul_hierophants(), 0);
        assert_eq!(format_permanent(&game, arbor), "Dryad Arbor 1/1\n{T}: Add {G}.\n{T}: Add {G}.");
    }

    /// A cost keyword's option prints its keyword and its whole cost, its
    /// mana and then each other part, so two escapes that exile different
    /// amounts read apart; a custom cost prints its own sentence.
    #[test]
    fn a_cost_option_prints_its_keyword_and_its_whole_cost() {
        use crate::test_support::setup_two_player_game;
        use crate::types::effects::ObjectFilter;
        use crate::types::mana::{ManaCost, ManaType};

        let game = setup_two_player_game();
        let label = |option: DecisionOption| option_label(&game, &option);
        let kicker = fixtures::kicked_lesson().additional_costs[0].clone();
        assert_eq!(label(DecisionOption::AdditionalCost(kicker)), "Kicker {2}");
        let custom = fixtures::bargain_lesson().alternative_costs[0].clone();
        assert_eq!(label(DecisionOption::AlternativeCost(custom)), "Pay {R} rather than pay this spell's mana cost");
        let escape = AlternativeCost::Escape(vec![
            Cost::Mana(ManaCost::build(&[ManaType::Black, ManaType::Black], 3)),
            Cost::ExileFromGraveyard(ObjectFilter::All, 5),
        ]);
        assert_eq!(label(DecisionOption::AlternativeCost(escape.clone())), "Escape {3}{B}{B}, exile 5 from your graveyard");
        let narrower = AlternativeCost::Escape(vec![
            Cost::Mana(ManaCost::build(&[ManaType::Black, ManaType::Black], 3)),
            Cost::ExileFromGraveyard(ObjectFilter::All, 3),
        ]);
        assert_ne!(label(DecisionOption::AlternativeCost(narrower)), label(DecisionOption::AlternativeCost(escape)), "apart past their mana");
        let sacrificing = AdditionalCost::Kicker(vec![Cost::Sacrifice(ObjectFilter::All, 1)]);
        assert_eq!(label(DecisionOption::AdditionalCost(sacrificing)), "Kicker sacrifice 1");
    }

    /// A shield counter makes two effects (CR 122.1c), and a client reads its
    /// two options apart.
    #[test]
    fn a_shield_counters_two_effects_read_apart() {
        use crate::test_support::{put_on_battlefield, setup_two_player_game, vanilla_creature};

        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, vanilla_creature(2, 2, &[]), 0);
        let shield = |effect| {
            let object = game.object_ref(bears).unwrap();
            option_label(&game, &DecisionOption::Replacement(ReplacementEffectFrom::Counters { object, counter_type: CounterKind::Shield, effect }))
        };
        assert_eq!(shield(CounterEffectKind::Replacement), format!("Test Creature ({bears}) · its shield counter"));
        assert_eq!(shield(CounterEffectKind::Prevention), format!("Test Creature ({bears}) · its shield counter's prevention"));
    }

    /// A question names its object as it is now: a Clone copying Grizzly Bears
    /// is Grizzly Bears, and says it is a Clone.
    #[test]
    fn a_question_names_its_object_as_it_is_now() {
        use crate::engine::actions::ActionContext;
        use crate::test_support::{put_in_graveyard, put_on_battlefield, setup_two_player_game, RecordingDecisionProvider};
        use crate::types::zones::ZoneChangeAct;

        let mut game = setup_two_player_game();
        put_on_battlefield(&mut game, crate::cards::printings::grizzly_bears(), 0);
        let clone = put_in_graveyard(&mut game, crate::cards::printings::clone(), 0);
        let dp = RecordingDecisionProvider::picking(0);
        game.change_zone(clone, Zone::Battlefield, ZoneChangeAct::Put, &ActionContext::new(&dp)).unwrap();
        assert_eq!(
            question(&game, &Question::AssignCombatDamage { attacker_id: clone }, 0),
            format!("Assign Grizzly Bears (Clone, {clone})'s combat damage")
        );
    }

    /// A re-ask says what it rejected by the board's names and the rule.
    #[test]
    fn a_rejection_names_the_answer_and_the_rule() {
        use crate::test_support::{put_in_hand, put_on_battlefield, setup_two_player_game};

        let mut game = setup_two_player_game();
        let bears = put_in_hand(&mut game, crate::cards::printings::grizzly_bears(), 0);
        let blocker = put_on_battlefield(&mut game, crate::cards::printings::grizzly_bears(), 1);
        let attacker = put_on_battlefield(&mut game, crate::cards::printings::grizzly_bears(), 0);
        assert_eq!(
            rejection(&game, &RejectionReason::CouldNotComplete(PriorityAction::CastSpell(bears))),
            format!("Cast Grizzly Bears ({bears}) could not be completed, so it was reversed and its payments canceled (CR 732.1)")
        );
        let blocks = RejectionReason::IllegalBlocks {
            blocks: vec![(blocker, attacker), (blocker, attacker)],
            why: CombatError::TooManyBlocks(blocker, 1),
        };
        assert_eq!(
            rejection(&game, &blocks),
            format!("Those blocks are illegal: Grizzly Bears ({blocker}) can block only one attacker (CR 509.1a)")
        );

    }

    /// One record of every `GameEvent` variant, each object it carries a
    /// fresh permanent of `game`'s, and each player a seat.
    fn every_record(game: &mut GameState) -> Vec<GameEvent> {
        use crate::engine::replacement::ReplacementInstanceId;
        use crate::types::ids::ObjectOrPlayer;
        use crate::events::event::{CombatExit, EventId, UnattachRoute};
        use crate::state::game_state::{AbilityRef, StepType};
        use crate::types::effects::CounterKind;
        use crate::types::ids::{AbilityId, UntilReturnId};
        use crate::types::triggers::{DelayedDuration, TriggerOrigin, TriggerId};
        use crate::types::zones::ZoneChangeAct;

        let mut object = || crate::test_support::put_on_battlefield(game, crate::test_support::vanilla_creature(1, 1, &[]), 0);
        let ids: Vec<ObjectId> = std::iter::repeat_with(&mut object).take(48).collect();
        let mut fresh = ids.into_iter();
        let mut id = || fresh.next().expect("enough objects");
        let reference = |game: &GameState, id: ObjectId| game.object_ref(id).expect("on the battlefield");
        let identity = |game: &GameState, source: ObjectId| AbilityRef { source: reference(game, source), ability: AbilityId::printed("x", 0) };
        let lki = |game: &GameState, id: ObjectId| game.lki_now(id).expect("a frame");
        let (a, b, c, d) = (id(), id(), id(), id());
        let (counted, countered, controlled, kept) = (id(), id(), id(), id());
        let (attached, host, former, unattached, unhosted) = (id(), id(), id(), id(), id());
        let (attacker, walker, blocker, blocked, unblocked, exit, exit_blocked) = (id(), id(), id(), id(), id(), id(), id());
        vec![
            GameEvent::ZoneChange {
                departed: DepartedObject::WithoutLki { object: reference(game, id()), owner: 0 },
                from: Zone::Battlefield,
                to: Zone::Graveyard,
                act: ZoneChangeAct::Destroyed,
                applied: None,
                new_epoch: 1,
            },
            GameEvent::Tapped { object: reference(game, id()) },
            GameEvent::Untapped { object: reference(game, id()) },
            GameEvent::CardDrawn { player_id: 0, card: reference(game, id()) },
            GameEvent::ManaAdded { player_id: 0, source: reference(game, id()), mana: Vec::new(), tapped_for_mana: true, source_lki: None },
            GameEvent::DamageDealt {
                source: reference(game, a),
                recipient: ObjectOrPlayer::Object(reference(game, b)),
                amount: 1,
                excess: 0,
                is_combat: false,
                source_lki: None,
            },
            GameEvent::DamagePrevented { recipient: ObjectOrPlayer::Object(reference(game, c)), amount: 1, by: ReplacementInstanceId::StaticAbility { object: reference(game, d), ability: AbilityId::printed("x", 0), effect_index: 0 } },
            GameEvent::PhaseBegin { phase: PhaseType::Precombat, player: 0 },
            GameEvent::StepBegin { step: StepType::Upkeep, player: 0 },
            GameEvent::TurnBegin { player: 0, turn_number: 1 },
            GameEvent::PermanentEnteredBattlefield { object: reference(game, id()), controller: 0 },
            GameEvent::LifeChanged { player_id: 0, old: 20, new: 21, source: Some(reference(game, id())) },
            GameEvent::AttackersDeclared { attackers: vec![(reference(game, attacker), AttackTarget::Planeswalker(walker))] },
            GameEvent::BlockersDeclared {
                blocks: vec![(reference(game, blocker), reference(game, blocked))],
                unblocked: vec![reference(game, unblocked)],
            },
            GameEvent::BecameBlocked { attacker: reference(game, id()) },
            GameEvent::RemovedFromCombat {
                removed: vec![CombatExit { object: reference(game, exit), attacking: None, blocking: vec![reference(game, exit_blocked)] }],
            },
            GameEvent::SpellCast { spell: reference(game, id()), caster: 0 },
            GameEvent::AbilityResolved { identity: identity(game, id()), controller: 0 },
            GameEvent::AbilityActivated { identity: identity(game, id()), controller: 0, mana_ability: false, from: Zone::Battlefield, source_lki: None },
            GameEvent::Targeted {
                target: ObjectOrPlayer::Object(reference(game, id())),
                by: reference(game, id()),
                ability_source: Some(reference(game, id())),
                controller: 0,
                instances: 1,
            },
            GameEvent::AbilityTriggered { trigger: TriggerId(0), origin: TriggerOrigin::Object(identity(game, id())), controller: 0, caused_by: Some(EventId(0)) },
            GameEvent::DelayedTriggerCreated {
                id: crate::types::ids::DelayedTriggerId(1),
                source: reference(game, id()),
                controller: 0,
                rules_text: "".into(),
                duration: DelayedDuration::Once,
            },
            GameEvent::UntilReturnMade {
                id: UntilReturnId(1),
                source: reference(game, id()),
                controller: 0,
                returns: vec![reference(game, id())],
            },
            GameEvent::SpellCountered { countered_by: reference(game, id()), lki: lki(game, counted) },
            GameEvent::AbilityCountered { identity: identity(game, id()), controller: 0, countered_by: reference(game, countered) },
            GameEvent::SpellFizzled { spell: reference(game, id()), controller: 0 },
            GameEvent::AbilityFizzled { identity: identity(game, id()), controller: 0 },
            GameEvent::PlayerLost { player_id: 1 },
            GameEvent::PlayerWon { player_id: 0 },
            GameEvent::GameEndedInADraw,
            GameEvent::Scried { player_id: 0, n: 1, looked_at: 1 },
            GameEvent::LibraryShuffled { player_id: 0 },
            GameEvent::ChoicesRevealed {
                answers: vec![crate::types::effects::ChoiceAnswer { choosing_for_player: Some(1), value: ChosenValue::Objects(vec![reference(game, id())]) }],
            },
            GameEvent::CountersPutOn { subject: ObjectOrPlayer::Object(reference(game, id())), counter_type: CounterKind::PlusOnePlusOne, n: 1, by: 0, now: 1 },
            GameEvent::CountersRemovedFrom { subject: ObjectOrPlayer::Object(reference(game, id())), counter_type: CounterKind::PlusOnePlusOne, n: 1, by: None, now: 0 },
            GameEvent::Attached {
                attachment: reference(game, attached),
                host: reference(game, host),
                former_host: Some(reference(game, former)),
            },
            GameEvent::Unattached {
                attachment: reference(game, unattached),
                former_host: reference(game, unhosted),
                route: UnattachRoute::HostLeft,
                attachment_left: false,
                former_host_left: false,
            },
            GameEvent::ControlChanged { to: 1, lki: lki(game, controlled) },
            GameEvent::LeftTheGame { departed: DepartedObject::WithoutLki { object: reference(game, id()), owner: 1 }, from: Zone::Battlefield },
            GameEvent::SameZoneMove { zone: Zone::Battlefield, act: ZoneChangeAct::Destroyed, applied: None, lki: lki(game, kept) },
            GameEvent::TokenCreated { token: reference(game, id()), owner: 0, zone: Zone::Battlefield, definition: Arc::new(TokenDefinition::creature(1, 1, &[Color::Red], &[CreatureType::Goblin])) },
            GameEvent::TokenCeasedToExist { token: reference(game, id()) },
            GameEvent::StateBasedActionPerformed,
        ]
    }

    /// Which variant `event` is, by its place in `every_record`. No wildcard,
    /// so a new variant fails to compile here until it has a place, and then
    /// fails the coverage check until `every_record` builds one.
    fn variant(event: &GameEvent) -> usize {
        match event {
            GameEvent::ZoneChange { .. } => 0,
            GameEvent::Tapped { .. } => 1,
            GameEvent::Untapped { .. } => 2,
            GameEvent::CardDrawn { .. } => 3,
            GameEvent::ManaAdded { .. } => 4,
            GameEvent::DamageDealt { .. } => 5,
            GameEvent::DamagePrevented { .. } => 6,
            GameEvent::PhaseBegin { .. } => 7,
            GameEvent::StepBegin { .. } => 8,
            GameEvent::TurnBegin { .. } => 9,
            GameEvent::PermanentEnteredBattlefield { .. } => 10,
            GameEvent::LifeChanged { .. } => 11,
            GameEvent::AttackersDeclared { .. } => 12,
            GameEvent::BlockersDeclared { .. } => 13,
            GameEvent::RemovedFromCombat { .. } => 14,
            GameEvent::SpellCast { .. } => 15,
            GameEvent::AbilityResolved { .. } => 16,
            GameEvent::AbilityActivated { .. } => 17,
            GameEvent::Targeted { .. } => 18,
            GameEvent::AbilityTriggered { .. } => 19,
            GameEvent::DelayedTriggerCreated { .. } => 20,
            GameEvent::UntilReturnMade { .. } => 21,
            GameEvent::SpellCountered { .. } => 22,
            GameEvent::AbilityCountered { .. } => 23,
            GameEvent::SpellFizzled { .. } => 24,
            GameEvent::AbilityFizzled { .. } => 25,
            GameEvent::PlayerLost { .. } => 26,
            GameEvent::PlayerWon { .. } => 27,
            GameEvent::GameEndedInADraw => 28,
            GameEvent::Scried { .. } => 29,
            GameEvent::LibraryShuffled { .. } => 30,
            GameEvent::CountersPutOn { .. } => 31,
            GameEvent::CountersRemovedFrom { .. } => 32,
            GameEvent::Attached { .. } => 33,
            GameEvent::Unattached { .. } => 34,
            GameEvent::ControlChanged { .. } => 35,
            GameEvent::LeftTheGame { .. } => 36,
            GameEvent::SameZoneMove { .. } => 37,
            GameEvent::TokenCreated { .. } => 38,
            GameEvent::TokenCeasedToExist { .. } => 39,
            GameEvent::StateBasedActionPerformed => 40,
            GameEvent::BecameBlocked { .. } => 41,
            GameEvent::ChoicesRevealed { .. } => 42,
        }
    }

    /// The two lists of the objects a record names agree: each object
    /// `for_each_object_named` gives a kept name is printed under it by
    /// `format_event`, and every object a line prints is one the record
    /// keeps a name or a frame for, but a zone change's own, which is named
    /// as it was in the zone it left. Each object is given a sentinel name.
    #[test]
    fn every_object_a_line_prints_is_one_its_record_keeps_a_name_for() {
        let mut game = GameState::new(2, 20);
        let records = every_record(&mut game);
        let mut covered: Vec<usize> = records.iter().map(variant).collect();
        covered.sort_unstable();
        covered.dedup();
        assert_eq!(covered, (0..=42).collect::<Vec<_>>(), "every variant has a record");

        let sentinel = |id: ObjectId| format!("Sentinel{}", id.raw());
        for event in &records {
            let mut named: Vec<ObjectId> = Vec::new();
            event.for_each_object_named(|id| named.push(id));
            let names: NamesAsAnnounced = Some(Arc::new(named.iter().map(|&id| (id, sentinel(id))).collect()));
            let line = format_event(&game, event, &names, &EventCause::Harness);
            for &id in &named {
                let expected = match event.frame_of(id, &game.lki_store) {
                    Some(lki) => lki.characteristics().name.clone(),
                    None => sentinel(id),
                };
                assert!(line.contains(&format!("{expected} (")), "{line:?} does not print {id} as {expected}");
            }
            let moved = match event {
                GameEvent::ZoneChange { departed, .. } | GameEvent::LeftTheGame { departed, .. } => Some(departed.object().id),
                _ => None,
            };
            // Every "#12)", the shape a line names an object in.
            let printed = line.split('#').skip(1).filter_map(|tail| {
                let digits: String = tail.chars().take_while(char::is_ascii_digit).collect();
                tail[digits.len()..].starts_with(')').then(|| digits.parse::<u64>().ok()).flatten()
            });
            for printed in printed {
                let id = ObjectId::from_trace(printed);
                assert!(named.contains(&id) || moved == Some(id), "{line:?} prints {id}, which its record keeps no name for");
            }
        }
    }
}
