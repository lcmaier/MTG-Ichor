//! A clone's allocations and bytes, counted exactly: the allocator every test
//! that reads floors 2 and 3 counts with. Included by `#[path]`, because a
//! `#[global_allocator]` belongs to one binary and each of those tests is its own.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

/// `System`, counting the allocations a thread asks for while it has
/// [`COUNTING`] on. Requested sizes, so the count is the program's and not an
/// allocator's rounding, and the same under any allocator.
pub struct CountingAllocator;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
}
static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);

fn count(size: usize) {
    // `try_with`: a thread being torn down has no flag left to read.
    if COUNTING.try_with(Cell::get).unwrap_or(false) {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(size as u64, Ordering::Relaxed);
    }
}

// SAFETY: every call is forwarded to `System` unchanged; the counting beside it
// touches only atomics and a const-initialized thread-local, and allocates
// nothing.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

/// The allocations and bytes of one clone of `value`, held until counted.
pub fn clone_cost<T: Clone>(value: &T) -> (u64, u64) {
    ALLOCATIONS.store(0, Ordering::Relaxed);
    BYTES.store(0, Ordering::Relaxed);
    COUNTING.with(|on| on.set(true));
    let held = value.clone();
    COUNTING.with(|on| on.set(false));
    let cost = (ALLOCATIONS.load(Ordering::Relaxed), BYTES.load(Ordering::Relaxed));
    drop(held);
    cost
}

/// The counts above are one pair for the whole process, so two tests counting
/// at once would read each other's allocations.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// Takes this test's turn at the counts and pins the id hasher's seed. Every
/// counting test calls it first.
///
/// Bytes vary with the hasher's seed: a map doubles one checkpoint earlier
/// under some seeds (item 143's re-take). `types::ids` reads the variable once,
/// when the first id map is built, which is after this.
pub fn take_the_allocator() -> MutexGuard<'static, ()> {
    let turn = ONE_AT_A_TIME.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    // SAFETY: every test sets it holding the lock, before it builds a game,
    // and nothing else in these binaries reads the environment.
    unsafe { std::env::set_var("MTGSIM_HASH_SEED", "1") };
    turn
}
