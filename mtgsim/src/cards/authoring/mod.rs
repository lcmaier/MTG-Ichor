//! Card-authoring vocabulary — the words a card file writes, above the
//! engine's type surface (the TR-1 review, theme B).
//!
//! `types/triggers.rs` is shaped for the matcher: every arm carries every
//! field it could be asked about, and `None` on one means "this arm does not
//! ask". That convention is right where it is and wrong in a card file,
//! where it leaves the reader to recognize `ZoneChange { from:
//! Some(Battlefield), to: Some(Graveyard), cause: None, owner: None,
//! multiplicity: PerOccurrence }` as the word *dies*. The constructors here
//! are that word. **The `Option`s stay at the type level**:
//! `types/replacement.rs`'s patterns share the convention
//! (`types/replacement.rs:237`), so changing it forks two surfaces or sweeps
//! both, and a GUI card builder presents "Any" itself whatever the Rust type
//! says.
//!
//! One file per subsystem whose vocabulary has landed: [`abilities`], the
//! kinds of ability every card is written in; [`instructions`], the verbs an
//! ability's effect is made of; [`recipients`], who and what each verb acts
//! on; [`modes`], CR 700.2's "choose one —"; [`replacements`], CR 614's
//! events and what happens instead; and [`triggers`], CR 603's words. A word
//! sits in its file by the CR
//! rule it names, not by the card that brought it, so the file reads in the
//! CR's order whichever card came first.

pub mod abilities;
pub mod instructions;
pub mod modes;
pub mod recipients;
pub mod replacements;
pub mod triggers;

pub use abilities::{
    activated_ability, as_long_as, equip, mana_ability, spell_ability, static_ability, static_replacement, static_restriction, you_have, StaticBody,
};
pub use instructions::{
    add_mana, add_phases, at_random_once, at_random_for_each_player, attach_to, becomes_a_blocked_creature, becomes_color, becomes_colorless, becomes_types, cant, cant_for,
    choose_card_type, choose_card_type_among, choose_color, choose_creature_type, choose_word,
    choose_number, choose_number_at_least, choose_objects, choose_one_of_the_piles, choose_several_of_the_piles, choose_objects_with_total_power_at_most, choose_player, copy, counter_spell,
    create_delayed_trigger, create_replacement, create_replacement_for, create_replacement_from_a_chosen_source, create_tokens, deal_damage,
    deal_damage_divided, deal_damage_unpreventable, destroy, discard, distribute_counters, draw_cards, each_player_starting_with_the_active_player, each_player_starting_with, exile,
    exile_until, gain_control_of,
    gain_life, gains_ability, gains_keyword, get_counters, gets, has_base_power_and_toughness, is_also_color, its_controller_adds, lose_life,
    lose_the_game, loses_all_abilities, may_pay, may_pay_any_amount_of, mill, prevent_the_next_damage_divided, prevent_the_next_n_damage_this_turn,
    put_counters, remove_counters, return_to_hand, return_to_the_battlefield, reveal_choices, sacrifice, scry, separate_into_piles, set_life_total,
    shuffle_library, switch_power_and_toughness, take_an_extra_turn_after_this_one, tap, untap, vote_for_a_word, vote_for_an_object,
    win_the_game, you_answering_for_each_opponent, you_answering_for_each_player, ContinuousChange, ContinuousRuleChange,
};
pub use modes::{
    an_opponent_chooses_one, choose, choose_one, choose_one_not_chosen_before, choose_one_or_both_if, choose_one_or_more,
    choose_each_targeting_a_different_player, choose_pawprints_worth, choose_repeatable, choose_two, choose_up_to, spree,
};
pub use recipients::{
    a_color_chosen_this_way, a_creature_type_chosen_this_way, all_their, an_opponent_controls, another_target, any_other_target, any_player,
    any_target, artifact, what_it_is_attacking, basic, chosen_by, color, controlled_by, in_a_pile_chosen_this_way, in_a_pile_not_chosen_this_way, the_chosen_pile,
    card_type, creature_type, each_opponent_chose, each_opponent_who_chose, each_player_chosen_this_way, each_player_who_chose,
    objects_chosen_this_way, one_of_the_chosen_objects, the_highest_number_chosen, the_chosen_card_type, the_chosen_color, the_chosen_creature_type,
    the_highest_number, the_word, you_chose, gets_more_votes, objects_with_the_most_votes, the_number_of_answers, PrintedOrChosen,
    creature, creatures_you_control, divided, divided_among_targeted, each, each_in, each_opponent, each_player, enchantment, host, its_controller, land, non,
    nonlegendary_creature, other_than_this, planeswalker, power_at_least, power_at_most, referred, target, target_creature, target_opponent,
    target_permanent, target_player, target_spell, targets, that_player, that_target, the_chosen_number, the_chosen_objects, the_chosen_player,
    the_target, they_control, this_object, token, toughness_at_least,
    toughness_at_most, triggering_object, with_subtype, you, you_and_that_player, you_cast, you_control, your_opponents_control,
};
pub use replacements::{
    all_damage_to_you, draw_two_instead, every_permanent_and_player, shuffles_into_library_from_anywhere, skip, tapped_for_mana,
    the_next_damage_from_a_chosen_source,
};
pub use triggers::{
    activates_an_ability_of, an_opponent_gains_control_of, another, at_beginning_of, attacks, attacks_alone, attacks_and_isnt_blocked,
    attacks_defender, becomes_attached, becomes_blocked, becomes_blocked_by, becomes_the_target_of, becomes_unattached, blocks, blocks_a_creature,
    counters_put_on, counters_removed_from, creates_a_token, damage_to_is_prevented, dies, draws_a_card, enters, functioning_in, is_attacked,
    is_sacrificed, leaves_the_battlefield, loses_the_game, persist, player_attacks, player_attacks_player, player_becomes_the_target_of,
    player_or_their_planeswalker, scries, shuffles_their_library, spell_is_countered, triggered_ability, undying, ward, when_state, when_you_do,
    when_you_dont, whenever, you_lose_control_of, CountableEvent, CounterEvent, Whose,
};
