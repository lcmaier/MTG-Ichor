//! Typed `ask_*` free functions — the engine-side bridge to the 4-primitive
//! `DecisionProvider` trait.
//!
//! Each function:
//! 1. Constructs a `DecisionContext` with the appropriate `DecisionKind`
//! 2. Packs options into `Vec<DecisionOption>`
//! 3. Calls the appropriate DP primitive (`pick_n`, `pick_number`, `allocate`, `choose_ordering`)
//! 4. Validates the response (bounds, count, sum, permutation)
//! 5. Unpacks indices back into typed results
//!
//! Engine call sites and tests use these exclusively — never raw DP methods.
//!
//! **A prompt with one legal answer is not asked.** No CR rule says so: the
//! claim is the engine's, that such a question gets that answer from any
//! provider, so asking changes nothing (`plans/elisions.md` §2). Every one is
//! decided here, by the predicate the decision count uses: a pick through
//! [`pick_n_unless_forced`], a split through [`allocate_unless_forced`], and X
//! through `XOffer::has_one_value`. Each is recorded for the game's log
//! (`events::unasked`). Out of process each would be a round trip for an
//! answer the engine already has, spending CPU against the ratchet's numerator
//! without producing a decision to count (`codebase-state.md` item 145).
//!
//! The four `validate_*` helpers also carry `codebase-state.md` item 138's
//! **decision** count — a prompt with two or more legal answers, the unit
//! `engineering-practices.md#the-budget`'s ratchet reads CPU in. They are where
//! it belongs rather than in the 25 bodies: each runs exactly once per prompt,
//! with the candidate list and the bounds both in scope, so "two or more
//! answers" is decided once per primitive rather than once per caller.

mod answer_checking;
mod casting;
mod combat;
mod priority;
mod replacement;
mod resolution;
mod sba;
mod triggers;

#[cfg(test)]
mod tests;

pub(crate) use answer_checking::*;
pub use casting::*;
pub use combat::*;
pub use priority::*;
pub use replacement::*;
pub use resolution::*;
pub use sba::*;
pub use triggers::*;
