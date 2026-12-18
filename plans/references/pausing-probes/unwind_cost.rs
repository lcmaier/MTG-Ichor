//! What it costs to stop a run by unwinding: `resume_unwind` from the bottom
//! of `depth` frames, each holding a `Vec` to drop, caught at the top; beside
//! the same frames returning an `Err` by hand.
use std::hint::black_box;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::time::Instant;

struct Stop;

#[inline(never)]
fn down_unwinding(depth: u32, board: &mut Vec<u64>) -> u64 {
    let held: Vec<u64> = vec![depth as u64; 4];
    board.push(depth as u64);
    let below = if depth == 0 { resume_unwind(Box::new(Stop)) } else { down_unwinding(depth - 1, board) };
    black_box(held.len() as u64 + below)
}

#[inline(never)]
fn down_returning(depth: u32, board: &mut Vec<u64>) -> Result<u64, Stop> {
    let held: Vec<u64> = vec![depth as u64; 4];
    board.push(depth as u64);
    let below = if depth == 0 { return Err(Stop) } else { down_returning(depth - 1, board)? };
    Ok(black_box(held.len() as u64 + below))
}

#[inline(never)]
fn down_finishing(depth: u32, board: &mut Vec<u64>) -> u64 {
    let held: Vec<u64> = vec![depth as u64; 4];
    board.push(depth as u64);
    let below = if depth == 0 { 1 } else { down_finishing(depth - 1, board) };
    black_box(held.len() as u64 + below)
}

fn main() {
    let rounds = 200_000u32;
    for depth in [10u32, 30, 60] {
        let mut board = Vec::with_capacity(128);
        let start = Instant::now();
        for _ in 0..rounds {
            board.clear();
            black_box(down_finishing(depth, &mut board));
        }
        let finishing = start.elapsed().as_nanos() as f64 / rounds as f64;

        let start = Instant::now();
        for _ in 0..rounds {
            board.clear();
            let _ = black_box(down_returning(depth, &mut board));
        }
        let returning = start.elapsed().as_nanos() as f64 / rounds as f64;

        let start = Instant::now();
        for _ in 0..rounds {
            board.clear();
            let caught = catch_unwind(AssertUnwindSafe(|| down_unwinding(depth, &mut board)));
            black_box(caught.is_err());
        }
        let unwinding = start.elapsed().as_nanos() as f64 / rounds as f64;
        println!("depth {depth}: no stop {finishing:.0} ns, an Err returned {returning:.0} ns, unwound {unwinding:.0} ns, so an unwind costs {:.1} us", (unwinding - finishing) / 1e3);
    }
}
