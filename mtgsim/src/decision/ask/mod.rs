//! Typed `ask_*` free functions — the engine-side bridge to the 4-primitive
//! `DecisionProvider` trait.
//!
//! Each function:
//! 1. Constructs a `DecisionContext` with the appropriate `Question`
//! 2. Packs options into `Vec<DecisionOption>`
//! 3. Calls the appropriate DP primitive (`pick_n`, `pick_number`, `allocate`, `choose_ordering`)
//! 4. Validates the response (bounds, count, sum, permutation)
//! 5. Unpacks indices back into typed results
//!
//! Engine call sites and tests use these exclusively — never raw DP methods.
//!
//! **A question has a function of its own only where that function does
//! something**: builds the options, maps the answer back, or guards a rule.
//! A question that is only a yes or no, or only an order of objects, is asked
//! through [`ask_yes_or_no`] or [`ask_order_of_objects`], which take the
//! `Question` first so a call reads as what is asked.
//!
//! **A prompt with one legal answer is not asked.** No CR rule says so: the
//! claim is the engine's, that such a question gets that answer from any
//! provider, so asking changes nothing. Every one is
//! decided here, by the predicate the decision count uses: a pick through
//! [`answer_pick_n`], a split through [`answer_allocate`], and a
//! number, X among them, through `answer_pick_number`. Each is recorded for
//! the game's log (`events::unasked`). Out of process each would be a round
//! trip for an answer the engine already has, spending CPU against the
//! ratchet's numerator without producing a decision to count.
//!
//! The four `validate_*` helpers also carry the **decision** count — a
//! prompt with two or more legal answers, the unit the ratchet measures CPU
//! in. They are where it belongs rather than in the `ask_*` bodies: each runs
//! exactly once per prompt, with the candidate list and the bounds both in
//! scope, so "two or more answers" is decided once per primitive rather than
//! once per caller.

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
