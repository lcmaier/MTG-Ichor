// No rule the engine implements needs `unsafe`, so the first block of it is
// a compile error here, not a line in a diff.
#![forbid(unsafe_code)]

pub mod types;
pub mod objects;
pub mod state;
pub mod engine;
pub mod events;
pub mod cards;
pub mod decision;
pub mod autopilot;
pub mod words;
pub mod oracle;
pub mod scenario;

#[cfg(feature = "test-support")]
pub mod test_support;
