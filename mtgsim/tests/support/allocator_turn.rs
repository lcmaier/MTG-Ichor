//! The lock a test binary's counting tests take turns on. `counting_allocator.rs`
//! keeps one pair of counts for the whole process, so two tests counting at
//! once would read each other's allocations. Included by `#[path]` beside it,
//! in each binary that has more than one counting test.

use std::sync::Mutex;

/// The two tests share the allocator's counts.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// Takes this test's turn and pins the id hasher's seed.
///
/// Bytes vary with the hasher's seed: a map doubles one checkpoint earlier
/// under some seeds (item 143's re-take). `types::ids` reads the variable once,
/// when the first id map is built, which is after this.
pub fn take_the_allocator() -> std::sync::MutexGuard<'static, ()> {
    let turn = ONE_AT_A_TIME.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    // SAFETY: both tests set it holding the lock, before either builds a game,
    // and nothing else in this binary reads the environment.
    unsafe { std::env::set_var("MTGSIM_HASH_SEED", "1") };
    turn
}
