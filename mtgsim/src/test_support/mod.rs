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
