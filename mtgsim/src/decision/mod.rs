//! The engine's question boundary: what a seat is asked, the kinds and
//! options it is asked in, and the `DecisionProvider` trait every client
//! answers through.
//!
//! # How a question travels
//!
//! Whenever the rules give a player a choice, the engine stops and asks, and
//! this module is the one door the question goes through. A person at a
//! window, a random player, a test's script and a replayed log all answer
//! through it.
//!
//! | Piece | Type | What it is |
//! |---|---|---|
//! | The question | [`question::Question`] | One variant for each kind of question the rules ask: `Scry`, `DeclareBlockers`, `ChooseColor`. Its fields say what the question is about. |
//! | The options | [`question::DecisionOption`] | The legal answers, which the engine has already worked out: one for each thing that can be picked, a card, a player, a color, a pile. |
//! | Asked again? | [`question::Reask`] | Whether the question is being asked again, and why the last answer was refused. |
//! | The provider | [`provider::DecisionProvider`] | Whoever answers. A signature holds one as `dp`. |
//! | The askers | [`ask`]'s `ask_*` functions | One for each question, except that every plain yes or no shares one, and so does every plain order of objects. The engine calls these and never a provider. |
//!
//! A provider is asked in one of four ways: to pick some of the options
//! (`pick_n`), to pick a number in a range (`pick_number`), to divide a total
//! among the options (`allocate`, which calls them buckets), or to put the
//! options in order (`choose_ordering`).
//!
//! ## One question, start to finish: scry 2
//!
//! 1. A resolving spell says scry 2, and the engine calls [`ask::ask_scry`]
//!    with the library's top two cards.
//! 2. `ask_scry` builds the question, `Question::Scry { source, how_many: 2 }`,
//!    and the options, which are the two cards.
//! 3. It calls the provider's `pick_n`: any number of these, from none to
//!    both, go to the bottom.
//! 4. The provider answers with places in the list of options: `[1]` is the
//!    second card.
//! 5. The answer's shape is checked as it comes back: its count, and that
//!    each place exists. A malformed answer is the provider's bug, and the
//!    engine panics.
//! 6. For the cards staying on top, and again for those going to the bottom,
//!    it asks a second question, `OrderLibraryCards`, where that pile holds
//!    two or more.
//!
//! ## The rules this module keeps
//!
//! - **A question with one legal answer is not asked.** The engine takes
//!   that answer and logs it as unasked. Such an answer is the *only legal*
//!   one, which `who_answers_pick_n` and its siblings find; [`ask`] decides it.
//! - **An answer of a legal shape can still break a rule**, as blocks that
//!   are illegal together do. The engine asks the same question again, and
//!   a [`question::Reask`] carries the [`question::RejectionReason`] that says why.
//! - **The engine writes no sentence into a question.** A question holds ids,
//!   the rules' own terms, and where a client needs to tell two modes or two
//!   abilities apart, the card's own text. The words a player reads are built
//!   from it in `words`.
//!
//! ## Who answers
//!
//! [`provider::DecisionProviderDispatcher`] holds one provider for each player
//! and hands each question to the right one. Behind it sit a client's seat,
//! `autopilot`'s random player, the decision log's replay, a scenario's setup
//! lines, and [`provider::ScriptedDecisionProvider`], a test's queue of the
//! questions it expects with its answer to each. The engine has two of its
//! own, for a rule's draw and for an audit's clone.
pub mod question;
pub mod ask;
pub mod provider;
