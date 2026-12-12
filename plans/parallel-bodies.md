# Parallel bodies: the verdicts

`plans/check_parallel_bodies.py` reads this table. Each row is a family (two
or more of a swept unit's functions that each make one rare call themselves)
or a copy (two with one body), with why it stays. A family that is one
operation done twice is folded into one body instead, and has no row: the
words a card or a test writes stay, and each calls the one body
(`plans/handoffs/name-and-comment-sweep.md`, **Consolidation, the four swept
units**).

A row's members are written as the check prints them: the file under the
unit's folder, the `impl`'s type for a method, the name. When a function joins
or leaves a family the check fails, and the row is read again.

| Unit | Call | Members | Kept because |
|---|---|---|---|
| `decision/` | `note_unasked` | `ask/answer_checking.rs::answer_allocate`, `ask/answer_checking.rs::answer_pick_n`, `ask/casting.rs::ask_choose_objects_with_a_total`, `ask/casting.rs::answer_pick_number`, `ask/resolution.rs::ask_separate_into_piles` | Each question's one legal answer is its own rule: a pick's (`only_legal_pick`), a split's (`only_legal_allocation`), one number, the empty pick when no total reaches the limit, a lone object's pile. The note is the record they share, and each gives it what it answered |
| `decision/` | `trace` | `ask/answer_checking.rs::allocate_at_decision_boundary`, `ask/answer_checking.rs::choose_ordering_at_decision_boundary`, `ask/answer_checking.rs::pick_n_at_decision_boundary`, `ask/answer_checking.rs::pick_number_at_decision_boundary` | Each of the four functions at the decision boundary writes its own question's trace record, whose fields are that question's shape. What the four share, the count and the log, is one body, `record_decision_and_log_answer` |
| `decision/` | `field_u64s` | `ask/answer_checking.rs::allocate_at_decision_boundary`, `ask/answer_checking.rs::pick_n_at_decision_boundary` | A trace record's fields, each question's own: a pick's bounds, a split's minimums and maximums |
| `decision/` | `field_usizes` | `ask/answer_checking.rs::choose_ordering_at_decision_boundary`, `ask/answer_checking.rs::pick_n_at_decision_boundary` | A trace record's fields, each question's own: the indices a pick or an ordering answered |
| `decision/` | `field_u64` | `ask/answer_checking.rs::allocate_at_decision_boundary`, `ask/answer_checking.rs::pick_number_at_decision_boundary` | A trace record's fields, each question's own: a split's total, a number's least, most and answer |
| `decision/` | `definition` | `question.rs::GameState::replacement_option`, `question.rs::GameState::trigger_to_order` | Two questions' options, a pending trigger's and a replacement effect's, each naming its ability by its definition |
| `decision/` | copy of question.rs::DecisionContext::question | `question.rs::DecisionContext::into_question`, `question.rs::DecisionContext::question` | One match over a first ask and an ask again, by reference for a reader and by value for a caller that keeps the question |
| `decision/` | copy of provider.rs::AsksNobody::pick_n | `provider.rs::AsksNobody::allocate`, `provider.rs::AsksNobody::choose_ordering`, `provider.rs::AsksNobody::pick_n`, `provider.rs::AsksNobody::pick_number` | The trait gives a provider four methods, and a provider that must not be asked refuses under each alike: one panic that names the question and the player, which four signatures cannot share as one body |
| `cards/authoring/` | copy of recipients.rs::the_chosen_color | `recipients.rs::the_chosen_card_type`, `recipients.rs::the_chosen_color`, `recipients.rs::the_chosen_creature_type` | One literal, typed by each word's signature: the word a card writes for its own kind of choice, which one shared body could not type |
| `cards/authoring/` | copy of recipients.rs::a_color_chosen_this_way | `recipients.rs::a_color_chosen_this_way`, `recipients.rs::a_creature_type_chosen_this_way` | One literal, typed by each word's signature: the word a card writes for its own kind of choice, after each player chose |
| `cards/authoring/` | copy of recipients.rs::an_opponent_controls | `recipients.rs::an_opponent_controls`, `recipients.rs::your_opponents_control` | Two printed phrasings of one set, ward's and hexproof's: one printed phrase, one word (the owner, #342) |
| `test_support/` | `change_zone` | `actions.rs::sacrifice_directly`, `placement.rs::reanimate_answering` | Two moves, each naming its own act: a sacrifice to the graveyard, a put onto the battlefield |
| `test_support/` | `execute_action` | `actions.rs::add_counters`, `actions.rs::deal_damage_directly`, `games.rs::create_goblins_for_each_seat` | Three actions, each its own `GameAction` proposed through the engine's one entry |
| `test_support/` | `definition` | `answers.rs::pending_trigger_of_ability`, `answers.rs::replacement_ability_of` | Two kinds of answer, a pending trigger and a replacement ability, each found by its ability's definition |
| `test_support/` | `object_ref` | `answers.rs::replacement_ability_of`, `answers.rs::replacement_from_counter` | Two kinds of replacement answer, an ability's and a counter's, each a literal of its own variant |
| `test_support/` | `expect_choice` | `answers.rs::chooses_modes`, `answers.rs::chooses_targets`, `answers.rs::chooses_without_targeting`, `casting.rs::cast_and_resolve_targeted_spell`, `combat.rs::declare_attackers` | Each scripts its own question: modes, targets, a choice without targeting, a priority action, attackers |
| `test_support/` | `question` | `actions.rs::PickById::pick_n`, `actions.rs::copy_onto`, `providers.rs::RecordingDecisionProvider::choose_ordering`, `providers.rs::RecordingDecisionProvider::pick_n`, `providers.rs::RejectionRecorder::record`, `providers.rs::StackWatcher::pick_n`, `reads.rs::can_resume_turn_from` | Each test provider or read takes the question it was asked for its own use: to record its name, to answer one question and pass the rest on, or to tell a priority prompt from the others |
| `test_support/` | `expect_allocation` | `answers.rs::divides`, `casting.rs::cast_and_resolve_targeted_spell` | Two questions: a division among recipients, a generic cost's split |
| `test_support/` | `activate_ability` | `casting.rs::activate_and_resolve`, `casting.rs::activate_targeting` | Two activations that share only the engine's call: one by index, resolved with nothing scripted; the first activated ability, aimed and left on the stack behind a `ManaWindowStop`. A third makes them a builder, as `cast` is |
| `test_support/` | `record_events` | `games.rs::record_the_game`, `games.rs::setup_game` | Recording turned on for two games: a new board, and a built start whose decisions are logged beside it |
| `test_support/` | `set_turn_position` | `games.rs::jump_to_combat_step`, `games.rs::jump_to_upkeep`, `games.rs::setup_game` | Three positions: a new game's main phase, a seat's upkeep with its priority, a combat step |
| `test_support/` | `add_object` | `placement.rs::enter`, `placement.rs::place_bare`, `resolving.rs::resolve_uncast_on_the_stack_answering` | Each makes an object its own way: a permanent entering with its own mods, one inserted with no entry, a spell object in no zone's collection |
| `test_support/` | `num_players` | `games.rs::advance_to`, `games.rs::fill_every_library`, `games.rs::stock_libraries` | Each does its own thing to every library: a short one topped up, filler cards added, Forests added |
| `test_support/` | `with_id` | `cards.rs::textless_spell`, `cards.rs::textless_static` | Each builds its kind of ability with that kind's authoring word, and takes a fresh id of its own |
| `test_support/` | `build` | `games.rs::build_game_from`, `games.rs::fill_library`, `games.rs::try_build_scenario` | Three things built that share the method's name: a saved game's start, a scenario's text, a filler card |
| `test_support/` | `events` | `history.rs::controllers_at_entry`, `history.rs::drawn_by`, `history.rs::life_changes`, `history.rs::total_drawn`, `reads.rs::triggered` | Each reads one kind of recorded event, and its filter is the reading |
| `test_support/` | `object` | `history.rs::moves_since`, `history.rs::zone_changes_since` | Every object's moves, and one object's with whether it left last known information |
| `test_support/` | `records_from` | `history.rs::entered_since`, `history.rs::moves_since`, `history.rs::zone_changes_since` | Each reads one kind of event recorded since a mark, and its filter is the reading |
| `test_support/` | `as_logged` | `providers.rs::RecordingDecisionProvider::choose_ordering`, `providers.rs::RecordingDecisionProvider::pick_n` | A pick and an ordering check their named answers differently, a pick to its bound and its minimum, an ordering every item; each names what it was offered when it fails |
| `test_support/` | `source` | `reads.rs::pending_triggers_from`, `reads.rs::triggered` | The triggers waiting now, and the triggering the record kept: a read of the board and a read of the history |
| `test_support/` | copy of actions.rs::PickById::pick_number | `actions.rs::PickById::pick_number`, `providers.rs::StackWatcher::pick_number` | A `DecisionProvider` method every implementation writes; the least number is one line |
| `test_support/` | copy of actions.rs::PickById::choose_ordering | `actions.rs::PickById::choose_ordering`, `providers.rs::StackWatcher::choose_ordering` | A `DecisionProvider` method every implementation writes; the order given is one line |
| `test_support/` | copy of providers.rs::AtEachPrompt::client_preferences | `providers.rs::AtEachPrompt::client_preferences`, `providers.rs::RejectionRecorder::client_preferences` | Each wrapper forwards the trait's method to the provider it wraps |
