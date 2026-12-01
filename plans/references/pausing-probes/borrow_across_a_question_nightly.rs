// Negative tests: does the compiler refuse a borrow of the game held across a question?
#![feature(coroutines, coroutine_trait, coroutine_clone, stmt_expr_attributes)]
use std::cell::Cell;
use std::ops::Coroutine;
#[derive(Clone)]
struct Game { life: [i32; 2] }
thread_local! { static GAME: Cell<*mut Game> = const { Cell::new(std::ptr::null_mut()) }; }
struct GameRef(*mut Game);
impl GameRef { fn now() -> GameRef { GameRef(GAME.with(|g| g.get())) } }
impl std::ops::Deref for GameRef { type Target = Game; fn deref(&self) -> &Game { unsafe { &*self.0 } } }
fn needs_clone<T: Clone>(t: T) -> T { t }
fn main() {
    #[cfg(case_a)]
    {   // a reference into the game, held across the question
        let co = #[coroutine] |_: u32| {
            let game = GameRef::now();
            let life = &game.life;
            let _a = yield 1u32;
            life[0]
        };
        let _ = needs_clone(co);
    }
    #[cfg(case_b)]
    {   // the handle itself, held across the question
        let co = #[coroutine] |_: u32| {
            let game = GameRef::now();
            let _a = yield 1u32;
            game.life[0]
        };
        let _ = needs_clone(co);
    }
}
