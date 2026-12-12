//! Shared test helpers, visible to both `src/` unit tests and `tests/` integration tests.
//!
//! # Why this lives in the library
//!
//! Integration tests in `mtgsim/tests/` link the crate as an external dependency, so
//! they cannot see `#[cfg(test)]` items in `src/`. Unit tests inside `src/` cannot see
//! `tests/common/mod.rs`. Nothing shared can live in either place, so the helpers had
//! forked — the same "place a vanilla creature" and "build a Forest" code existed in
//! several modules with subtly different bodies.
//!
//! The module is gated behind the `test-support` feature, which the crate turns on for
//! itself via a dev-dependency on itself (see `Cargo.toml`). `cargo test` and
//! `cargo build --all-targets` enable it; a plain `cargo build`/`cargo build --release`
//! does not, so none of this ships in a release artifact.
//!
//! # The two battlefield-placement idioms are NOT interchangeable
//!
//! [`put_on_battlefield`] routes through [`place_on_battlefield`], the entry's
//! performer (`GameState::perform_entry`), with the [`EnterMods`] its own
//! intrinsic abilities give it, so CR 306.5b's loyalty counters and
//! `register_static_effects` both fire and the arrival is announced.
//! [`place_bare`] inserts a [`PermanentState`] directly and does none of it —
//! which is what a fixture wants when the test counts the events its own action
//! emitted.
//!
//! Existing tests depend on the difference: the combat tests place vanilla creatures with
//! no static abilities and no ETB counters, and registering effects for them would put
//! rows in the continuous-effects registry that those tests do not expect. Do not
//! "simplify" these into one function — pick the one whose hooks the test actually wants.
//!
//! # The families
//!
//! A helper's name says which family it is in, and the family says what the
//! engine sees of it, the property a test most often gets wrong. "Both" means
//! replacement effects can change it and triggers can see it; "triggers only"
//! means it is announced but never proposed, so no replacement effect applies.
//! A helper outside these families names its whole job (`copy_onto`).
//!
//! | Family | File | What it does | What the engine sees | Why the name |
//! |---|---|---|---|---|
//! | `setup_*`, `game_with_*`, `build_*` | `games.rs` | Makes a new game | — | — |
//! | `advance_to`, `pass_turn`, `to_the_end_step`, `take_the_draw_step` | `games.rs` | Plays the turn forward to a step | Both: each step's actions and triggers happen | Words of motion: the game gets there by playing |
//! | `jump_to_*`, `set_active_player` | `games.rs` | Moves the turn position | Nothing: no step between happens | "Jump" says the steps between are skipped |
//! | `test_dp`, `*_ctx` and the providers | `providers.rs` | Answers decisions; `test_dp` answers none, so a question nobody expected fails the test | — | — |
//! | `chooses_modes`, `chooses_targets`, `chooses_without_targeting`, `divides` | `answers.rs` | Scripts a player's next answer | — | Third person: what the player does |
//! | `put_on_battlefield*`, `put_land_on_battlefield`, `place_on_battlefield` | `placement.rs` | Puts a permanent onto the battlefield | Triggers only | The board as the test begins |
//! | `place_bare`, `place_vanilla_creature`, `place_forest`, `place_damage_source` | `placement.rs` | Inserts a permanent, with no entry | Nothing | Not interchangeable with `put_on_battlefield`; see above |
//! | `put_in_*`, `put_spell_on_stack`, `put_on_stack_with_effect` | `placement.rs` | Creates an object in another zone | Nothing | The board as the test begins |
//! | `reanimate*` | `placement.rs` | Moves a card from the graveyard onto the battlefield | Both | — |
//! | `set_*` | `combat.rs`, `actions.rs`, `games.rs` | Writes a value straight into the state | Nothing | "Set" overwrites |
//! | `declare_attackers` | `combat.rs` | Sets the turn to the declare attackers step and runs the declaration | Nothing for the step; both for the declaration | — |
//! | `cast`, `cast_and_resolve_targeted_spell`, `steal_with_ray_of_command`, `activate_targeting`, `activate_and_resolve` | `casting.rs` | Casts or activates through the rules for it | Both: costs are paid and cast triggers fire | A cast names each part it sets (`.by`, `.paying_with`, `.targeting`, `.answering`, `.and_resolve`) and leaves the rest at their defaults; `_and_resolve` resolves after |
//! | `resolve_*`, `draw_one` | `resolving.rs` | Resolves an effect, or a card's spell abilities, with nothing cast | Both, for the effect's events | `_uncast_` says nothing was cast |
//! | `place_triggers`, `sba`, `resolve_top` | `resolving.rs` | One of priority's steps: state-based actions until none apply and then pending triggers onto the stack (CR 117.5), one state-based check, the top object resolved | Both | — |
//! | `*_directly` | `actions.rs`, test files | Performs now the action the authoring word of the same name builds for a card | Both | The bare word builds an instruction; the suffix says this one acts |
//! | `add_*_effect` | `actions.rs` | Registers a continuous or replacement effect as if one had resolved | Nothing: nothing resolves | — |
//! | `add_counters`, `steal`, `pump` | `actions.rs` | Performs a common action, or resolves the effect of the card that does it (Act of Treason's, Giant Growth's) | Both | Plain verbs, where no authoring word shares the name |
//! | `*_answering` | any | The twin that takes the provider the test scripts | — | The bare twin asks nothing |
//! | `*_then_place_triggers` | any | The twin that then does what `place_triggers` does | — | The bare twin leaves its triggers pending |
//! | Reads | `reads.rs` | The board now | — | A noun for what it returns; a `bool` read is an adjective (`tapped`) or the question (`can_resume_turn_from`) |
//! | History | `history.rs` | The recorded events | — | `_since` reads from a mark; the rest read the whole game |
//! | Factories | `cards.rs` | Builds a card from its arguments | — | Fixed invented cards live in `cards::fixtures`, printed ones in `cards::printings` |
//! | Trace | `trace.rs` | Captures and checks the engine's trace output | — | — |

mod games;
mod providers;
mod answers;
mod placement;
mod combat;
mod cards;
mod casting;
mod actions;
mod reads;
mod history;
mod resolving;
mod trace;

pub use games::*;
pub use providers::*;
pub use answers::*;
pub use placement::*;
pub use combat::*;
pub use cards::*;
pub use casting::*;
pub use actions::*;
pub use reads::*;
pub use history::*;
pub use resolving::*;
pub use trace::*;
