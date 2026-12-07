//! The engine's question boundary: what a seat is asked, the kinds and
//! options it is asked in, and the `DecisionProvider` trait every client
//! answers through.
//!
//! Beside them are the providers built with it: a seat router, the engine's
//! own two for a rule's draw and an audit's clone, and a scripted provider
//! for tests.
pub mod question;
pub mod ask;
pub mod provider;
