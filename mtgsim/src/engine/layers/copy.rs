//! CR 707.2 — copiable values: what a copy effect captures, and the one place
//! it is captured.
//!
//! > **613.2c** After all rules and effects in layer 1 have been applied, the
//! > object's characteristics are its copiable values. (See rule 707.2.)
//!
//! So copiable values are the *output* of layer 1, not an input to it, and the
//! capture is a pass stopped at the ceiling just past layer 1. Every
//! producer in `copy-effects-architecture.md` §3.3 — a resolution, an entry
//! replacement, a token, a stack copy — captures here and differs only in what
//! carries the result.

use crate::engine::layers::board::{compute_board_to, frame_at_ceiling};
use crate::engine::layers::cda::{self, CdaCharacteristic};
use crate::engine::layers::compute::LAYER_ORDER;
use crate::engine::layers::types::{EffectModification, EffectiveCharacteristics, Layer};
use crate::objects::card_data::AbilityDef;
use crate::state::game_state::GameState;
use crate::types::card_types::{CardTypes, Subtypes, Supertype};
use crate::types::colors::Color;
use crate::types::effects::{Characteristic, CharacteristicChange, CopyException};
use crate::types::ids::{IdMap, ObjectId};
use crate::types::keywords::FlagKeyword;
use crate::types::mana::ManaCost;

use std::collections::HashSet;
use std::sync::Arc;

/// The layer ceiling CR 613.2c names: every layer-1 sublayer applied and
/// nothing after it.
///
/// A named constant rather than a literal at each call site, because the
/// relationship it asserts is the one a later sublayer split breaks. CR 613.2
/// gives layer 1 two sublayers — 1a copy, 1b face-down — and `LAYER_ORDER`
/// collapses them into one slot today. `face-down-and-morph` will split them; a capture that
/// still stopped at index 1 would then read the values *before* CR 708.2a
/// synthesized a face-down creature's 2/2, and the bug would appear only on
/// boards with a face-down creature being copied. The `debug_assert` in
/// `copiable_values` is what makes that a test failure instead.
pub const END_OF_LAYER_1: usize = 1;

/// CR 707.2 — the values a copy acquires, captured once (CR 707.2b/2c).
///
/// This is `EffectiveCharacteristics` as of the end of layer 1 (CR 613.2c),
/// minus the two fields CR 707.2 excludes because they are control rather than
/// characteristics. It is a **value**: nothing in it points at the object it
/// was captured from, which is what makes a copy row independent of every other
/// layer 1 effect under CR 613.8a(b) — and so what keeps copy work off
/// critical-path item 7 (`copy-effects-architecture.md` §5.2).
///
/// **Not the whole of a CR 707.10 spell copy, and deliberately not.** A copy of
/// a *spell* keeps its modes, targets, X and the objects paid as costs — none
/// of which are characteristics, and none of which belong here. CR 707.10 makes
/// a spell copy a new object on the stack with **no row and no layer**
/// (`copy-effects-architecture.md` §3.3, producer 4), so it needs this type for
/// the characteristics half and a `StackEntry` half for the rest. The second is
/// `spell-copies`'s to build; putting its fields here now would be a payload no producer
/// writes and no reader reads.
///
/// **Deliberately not `EffectiveCharacteristics` reused.** That type carries
/// `controller` and `control_since_turn`, and the oracle's
/// `any_control_changing` fast path (`get_effective_controller`) proves its
/// own correctness on the claim that *Layer 2 is the only channel that writes
/// a controller*. A copy row that could carry one would make that claim false
/// by accident. The duplicated field list is the price of an existing
/// optimization's soundness argument.
#[derive(Debug, Clone, PartialEq)]
pub struct CopiableValues {
    pub name: String,
    /// `Option`, matching `EffectiveCharacteristics`. CR 708.2a's face-down
    /// characteristics include *no* mana cost and CR 111.6 gives a token none
    /// either — both are capture subjects in later CV phases, so a bare
    /// `ManaCost` could not represent them.
    pub mana_cost: Option<ManaCost>,
    pub colors: HashSet<Color>,
    pub types: CardTypes,
    pub subtypes: Subtypes,
    pub supertypes: HashSet<Supertype>,
    pub flag_keywords: HashSet<FlagKeyword>,
    /// CR 707.2a — a copy acquires abilities because they derive from rules
    /// text, not by copying "the abilities" as a separate characteristic.
    ///
    /// Carries each `AbilityDef.is_characteristic_defining` **verbatim**: CR
    /// 604.3a(2)'s third clause makes a CDA ride along on a copy, unlike a
    /// Layer 6 grant, which must clear it. CR 707.9d's drop for "except"
    /// clauses is the one case that removes a CDA, in [`Self::except`].
    ///
    /// Shared by allocation and still a value: every writer to a frame's list
    /// goes through `Arc::make_mut`, which copies before it writes while this
    /// capture holds the list, so what the capture read is what it keeps.
    pub abilities: Arc<Vec<AbilityDef>>,
    pub power: Option<i32>,
    pub toughness: Option<i32>,
    /// CR 707.2 lists loyalty among the copiable values, so a copy of a
    /// planeswalker enters with the copied number's worth of counters
    /// (CR 306.5b), not its own card's.
    pub loyalty: Option<i32>,
}

impl CopiableValues {
    /// Take the copiable half of a ceiling-1 frame.
    ///
    /// Consumes the frame so the capture is a move rather than a clone; the
    /// frame has no other reader.
    fn from_frame(frame: EffectiveCharacteristics) -> Self {
        // Destructured rather than field-by-field, so that adding a field to
        // `EffectiveCharacteristics` is a compile error here. Whether a new
        // characteristic is copiable is a CR 707.2 question and must be
        // answered, not defaulted.
        let EffectiveCharacteristics {
            name,
            mana_cost,
            colors,
            types,
            subtypes,
            supertypes,
            flag_keywords,
            abilities,
            power,
            toughness,
            loyalty,
            controller: _,
            control_since_turn: _,
        } = frame;
        CopiableValues {
            name,
            mana_cost,
            colors,
            types,
            subtypes,
            supertypes,
            flag_keywords,
            abilities,
            power,
            toughness,
            loyalty,
        }
    }

    /// Overwrite every characteristic channel in `chars` with these values.
    ///
    /// This is what layer 1a *is*: not an adjustment to a frame but a
    /// replacement of the values later layers then modify. `controller` and
    /// `control_since_turn` are untouched, which is the field list above
    /// restated as behavior.
    pub(super) fn apply_to(&self, chars: &mut EffectiveCharacteristics) {
        chars.name = self.name.clone();
        chars.mana_cost = self.mana_cost.clone();
        chars.colors = self.colors.clone();
        chars.types = self.types;
        chars.subtypes = self.subtypes.clone();
        chars.supertypes = self.supertypes.clone();
        chars.flag_keywords = self.flag_keywords.clone();
        chars.abilities = Arc::clone(&self.abilities);
        chars.power = self.power;
        chars.toughness = self.toughness;
        chars.loyalty = self.loyalty;
    }

    /// CR 707.9a–d — make `exceptions`' modifications to these values, which
    /// are then the copy's copiable values (707.9b), so a copy of the copy has
    /// them too. 707.9e's additional effects are the entry's and pass through
    /// untouched; 707.9f's conditions are the caller's, which hands over only
    /// the exceptions that apply. `own` is the copying object's own values,
    /// which a `DoesNotCopy` keeps (707.9c).
    pub(crate) fn except(&mut self, exceptions: &[&CopyException], own: Option<&CopiableValues>) -> Result<(), String> {
        // CR 707.9d, over the copied list before any exception adds to it: an
        // ability an exception gives is not one "of the object being copied".
        for characteristic in exceptions.iter().filter_map(|exception| characteristic_it_fixes(exception)) {
            if self.abilities.iter().any(|ability| cda::defines(ability, characteristic)) {
                Arc::make_mut(&mut self.abilities).retain(|ability| !cda::defines(ability, characteristic));
            }
        }
        for exception in exceptions {
            match exception {
                CopyException::Modifies(CharacteristicChange::GainsThisAbility) => {
                    return Err("\"this ability\" is the resolving ability's def, made a `GainsAbility` at the capture".into());
                }
                CopyException::Modifies(edit) => self.modify(edit),
                CopyException::DoesNotCopy(characteristic) => {
                    let own = own.ok_or("a copy that keeps its own value was not handed the copying object's values")?;
                    match characteristic {
                        Characteristic::Color => self.colors = own.colors.clone(),
                    }
                }
                CopyException::Additionally(_) => {}
                CopyException::If(..) => {
                    return Err("a conditional exception reaches the values only once CR 707.9f has checked it".into());
                }
            }
        }
        Ok(())
    }

    /// CR 707.9a–b — one edit, made to the copiable values: the copy
    /// placement of `replacement-architecture.md` §3.5's vocabulary.
    fn modify(&mut self, edit: &CharacteristicChange) {
        match edit {
            // Lowered as `EffectPrimitive::ChangeType` lowers, so the two placements
            // and the continuous effect say one thing one way.
            CharacteristicChange::Types(change) => {
                for modification in change.modifications() {
                    match modification {
                        EffectModification::AddType(t) => {
                            self.types.insert(t);
                        }
                        EffectModification::RemoveType(t) => {
                            self.types.remove(&t);
                        }
                        EffectModification::SetTypes(types) => self.types = types,
                        EffectModification::AddSubtype(s) => {
                            self.subtypes.insert(s);
                        }
                        EffectModification::RemoveSubtype(s) => {
                            self.subtypes.remove(&s);
                        }
                        EffectModification::SetSubtypes(subtypes) => self.subtypes = subtypes,
                        EffectModification::AddSupertype(s) => {
                            self.supertypes.insert(s);
                        }
                        EffectModification::RemoveSupertype(s) => {
                            self.supertypes.remove(&s);
                        }
                        EffectModification::SetSupertypes(supertypes) => self.supertypes = supertypes,
                        other => debug_assert!(false, "a type change lowers to layer 4 alone, not {other:?}"),
                    }
                }
            }
            CharacteristicChange::GainsAbility(ability) => Arc::make_mut(&mut self.abilities).push(ability.clone()),
            // Refused in `except`, before any edit is made.
            CharacteristicChange::GainsThisAbility => {}
            CharacteristicChange::GainsFlagKeyword(keyword) => {
                self.flag_keywords.insert(*keyword);
            }
            CharacteristicChange::PowerToughness(power, toughness) => {
                self.power = Some(*power);
                self.toughness = Some(*toughness);
            }
            CharacteristicChange::Name(name) => self.name = name.clone(),
        }
    }

    /// The static abilities in the captured list, for the CR 613.7a rows a copy
    /// owes (`copy-effects-architecture.md` §4.7 leg 2).
    ///
    /// CDAs are skipped for the reason `register_static_effects` skips them:
    /// CR 604.3a(3) makes a CDA apply to exactly the object that has it, so
    /// `layers::cda` applies it off the effective ability list and a row here
    /// would apply it twice.
    pub fn registrable_static_abilities(&self) -> impl Iterator<Item = &AbilityDef> {
        use crate::objects::card_data::AbilityType;
        self.abilities
            .iter()
            .filter(|a| a.ability_type == AbilityType::Static && !a.is_characteristic_defining)
    }
}

/// CR 707.9d — the characteristic a CDA could define that an exception sets
/// or keeps. `None` for an exception that only adds ("in addition to its
/// other types"), and for one that fixes something no CDA can define: a card
/// type ("except it's an artifact"), a supertype, a name, an ability.
fn characteristic_it_fixes(exception: &CopyException) -> Option<CdaCharacteristic> {
    match exception {
        CopyException::Modifies(CharacteristicChange::Types(change)) => {
            change.set_subtypes.is_some().then_some(CdaCharacteristic::Subtypes)
        }
        CopyException::Modifies(CharacteristicChange::PowerToughness(..)) => Some(CdaCharacteristic::PowerToughness),
        CopyException::DoesNotCopy(Characteristic::Color) => Some(CdaCharacteristic::Colors),
        CopyException::Modifies(
            CharacteristicChange::GainsAbility(_)
            | CharacteristicChange::GainsThisAbility
            | CharacteristicChange::GainsFlagKeyword(_)
            | CharacteristicChange::Name(_),
        )
        | CopyException::Additionally(_)
        | CopyException::If(..) => None,
    }
}

/// CR 707.2 — capture `id`'s copiable values.
///
/// The single capture point. `None` when `id` names no object.
///
/// **Reads `game.objects`, not `game.battlefield`**, so a card in a graveyard
/// has copiable values too (CR 707.2 is not a battlefield rule): Dimir
/// Doppelganger becomes a copy of a creature card it exiles from a graveyard.
pub fn copiable_values(game: &GameState, id: ObjectId) -> Option<CopiableValues> {
    debug_assert_eq!(
        LAYER_ORDER[END_OF_LAYER_1],
        Layer::Layer2Control,
        "END_OF_LAYER_1 must be the ceiling just past every layer-1 sublayer \
         (CR 613.2c). A sublayer added to LAYER_ORDER moves it."
    );

    // A capture is a walk, and the measurement's frames-per-walk ratio is what
    // CR 604.2's existence re-check costs. Counting it here keeps a copy-heavy
    // board honest in the same table as an anthem-heavy one.
    game.diagnostics.record_layer_walk();
    let frame = frame_at_ceiling(game, id, END_OF_LAYER_1)?;
    Some(CopiableValues::from_frame(frame))
}

/// [`copiable_values`] for every permanent at once, from one pass of the
/// board, where asking it of each permanent passes the board each time.
pub fn copiable_values_on_battlefield(game: &GameState) -> IdMap<ObjectId, CopiableValues> {
    game.diagnostics.record_layer_walk();
    compute_board_to(game, None, None, END_OF_LAYER_1)
        .into_frames()
        .into_iter()
        .filter(|(id, _)| game.battlefield.contains_key(id))
        .map(|(id, frame)| (id, CopiableValues::from_frame(frame)))
        .collect()
}
