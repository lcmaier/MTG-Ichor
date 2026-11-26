// What does a call cost when it could have asked a question and did not?
#![feature(coroutines, coroutine_trait, coroutine_clone, stmt_expr_attributes)]
use std::ops::{Coroutine, CoroutineState};
use std::pin::Pin;
use std::time::Instant;
use std::hint::black_box;

#[derive(Clone)]
enum Effect { Damage(i32), Seq(std::sync::Arc<[Effect]>) }

trait Proc<R>: Coroutine<(), Yield = u32, Return = R> + Unpin { fn clone_box<'a>(&self) -> Box<dyn Proc<R> + 'a> where Self: 'a; }
impl<R, T> Proc<R> for T where T: Coroutine<(), Yield = u32, Return = R> + Unpin + Clone { fn clone_box<'a>(&self) -> Box<dyn Proc<R> + 'a> where Self: 'a { Box::new(self.clone()) } }
impl<'a, R: 'a> Clone for Box<dyn Proc<R> + 'a> { fn clone(&self) -> Self { (**self).clone_box() } }
macro_rules! call { ($p:expr) => {{ let mut inner = $p; loop { match Pin::new(&mut inner).resume(()) { CoroutineState::Yielded(q) => { yield q; } CoroutineState::Complete(r) => break r } } }} }

// plain functions
fn perform_plain(life: &mut i32, n: i32) -> i32 { *life -= n; n }
fn resolve_plain(e: &Effect, life: &mut i32) -> i32 {
    match e { Effect::Damage(n) => perform_plain(life, *n), Effect::Seq(parts) => parts.iter().map(|p| resolve_plain(p, life)).sum() }
}
// the same as procedures that could ask
fn perform_co(life: *mut i32, n: i32) -> impl Proc<i32> + Clone { #[coroutine] move |_: ()| { unsafe { *life -= n; } if n < 0 { yield 0; } n } }
fn resolve_co(e: Effect, life: *mut i32) -> Box<dyn Proc<i32>> {
    Box::new(#[coroutine] move |_: ()| {
        match e {
            Effect::Damage(n) => call!(perform_co(life, n)),
            Effect::Seq(parts) => { let mut s = 0; for i in 0..parts.len() { s += call!(resolve_co(parts[i].clone(), life)); } s }
        }
    })
}
fn main() {
    let effect = Effect::Seq(vec![Effect::Damage(1), Effect::Seq(vec![Effect::Damage(2), Effect::Damage(3)].into()), Effect::Damage(1)].into());
    let n = 2_000_000;
    let mut life = 0i32;
    let t = Instant::now();
    for _ in 0..n { black_box(resolve_plain(black_box(&effect), &mut life)); }
    let plain = t.elapsed().as_nanos() as f64 / n as f64;
    let t = Instant::now();
    for _ in 0..n { let mut p = resolve_co(black_box(effect.clone()), &mut life); match Pin::new(&mut p).resume(()) { CoroutineState::Complete(r) => { black_box(r); } _ => unreachable!() } }
    let co = t.elapsed().as_nanos() as f64 / n as f64;
    println!("one effect of six nodes, four of them performs: plain {plain:.1} ns, as procedures {co:.1} ns (x{:.1}); {} boxed calls each", co / plain, 3);
    // an unboxed procedure that never asks, against the plain call
    let t = Instant::now();
    for i in 0..n { black_box(perform_plain(&mut life, black_box(i & 3))); }
    let p1 = t.elapsed().as_nanos() as f64 / n as f64;
    let t = Instant::now();
    for i in 0..n { let mut p = perform_co(&mut life, black_box(i & 3)); match Pin::new(&mut p).resume(()) { CoroutineState::Complete(r) => { black_box(r); } _ => unreachable!() } }
    let p2 = t.elapsed().as_nanos() as f64 / n as f64;
    println!("one unboxed call that does not ask: plain {p1:.2} ns, as a procedure {p2:.2} ns");
}
