// Can the game be handed in with each answer, as `&mut Game`, instead of
// through an ambient pointer?
#![feature(coroutines, coroutine_trait, coroutine_clone, stmt_expr_attributes)]
use std::ops::{Coroutine, CoroutineState};
use std::pin::Pin;
#[derive(Clone, Debug)]
struct Game { life: i32 }
fn main() {
    let mut game = Game { life: 20 };
    let mut co = #[coroutine] |mut g: &mut Game| {
        g.life -= 1;
        g = yield 1u32;
        g.life -= 2;
        g = yield 2u32;
        g.life -= 3;
    };
    let _ = Pin::new(&mut co).resume(&mut game);
    let _ = Pin::new(&mut co).resume(&mut game);
    let mut fork = co.clone();
    let mut fork_game = game.clone();
    let _ = Pin::new(&mut co).resume(&mut game);
    let _ = Pin::new(&mut fork).resume(&mut fork_game);
    println!("{:?} {:?}", game, fork_game);
}
