// An engine-shaped test of cloneable coroutines: procedures written straight
// down, nested three deep with a recursive effect walk, the game kept outside
// the coroutine, and a fork taken at a question asked deep inside.
#![feature(coroutines, coroutine_trait, coroutine_clone, stmt_expr_attributes)]
use std::cell::Cell;
use std::ops::{Coroutine, CoroutineState};
use std::pin::Pin;
use std::time::Instant;

#[derive(Clone, Debug, PartialEq)]
struct Game { life: [i32; 2], stack: Vec<u32>, log: Vec<String> }

#[derive(Clone, Debug, PartialEq)]
enum Question { Priority, Target { spell: u32 }, PayMana { left: u32 }, ChooseMode { of: u32 }, May(String) }
#[derive(Clone, Copy, Debug)]
enum Answer { Start, Pass, Cast(u32), Player(usize), Mana, Mode(u32), Yes, No }

#[derive(Clone, Debug)]
enum Effect { Damage(i32), Seq(Vec<Effect>), May(Box<Effect>), Modal(Vec<Effect>) }

// ---- the game, reached through an ambient pointer the driver sets per resume ----
thread_local! { static GAME: Cell<*mut Game> = const { Cell::new(std::ptr::null_mut()) }; }
/// Not Clone, so a coroutine holding one across a pause cannot be cloned,
/// and a borrow taken from one cannot outlive it.
struct GameRef(*mut Game);
impl GameRef {
    fn now() -> GameRef { GameRef(GAME.with(|g| g.get())) }
}
impl std::ops::Deref for GameRef { type Target = Game; fn deref(&self) -> &Game { unsafe { &*self.0 } } }
impl std::ops::DerefMut for GameRef { fn deref_mut(&mut self) -> &mut Game { unsafe { &mut *self.0 } } }

trait Proc<R>: Coroutine<Answer, Yield = Question, Return = R> + Unpin {
    fn clone_box<'a>(&self) -> Box<dyn Proc<R> + 'a> where Self: 'a;
}
impl<R, T> Proc<R> for T where T: Coroutine<Answer, Yield = Question, Return = R> + Unpin + Clone {
    fn clone_box<'a>(&self) -> Box<dyn Proc<R> + 'a> where Self: 'a { Box::new(self.clone()) }
}
impl<'a, R: 'a> Clone for Box<dyn Proc<R> + 'a> { fn clone(&self) -> Self { (**self).clone_box() } }

/// Ask a question: pause here, and continue with the answer.
macro_rules! ask { ($q:expr) => {{ let a = yield $q; a }} }
/// Call a procedure that may itself ask: pass its questions up, its answers down.
macro_rules! call { ($p:expr) => {{
    let mut inner = $p;
    let mut answer = Answer::Start;
    loop {
        match Pin::new(&mut inner).resume(answer) {
            CoroutineState::Yielded(q) => { answer = yield q; }
            CoroutineState::Complete(r) => break r,
        }
    }
}} }

// CR 608.2: the effect walk, recursive, so boxed.
fn resolve(effect: Effect, target: usize) -> Box<dyn Proc<i32>> {
    Box::new(#[coroutine] move |_: Answer| {
        match effect {
            Effect::Damage(n) => { GameRef::now().life[target] -= n; n }
            Effect::Seq(parts) => {
                let mut dealt = 0;
                for part in parts { dealt += call!(resolve(part, target)); }
                dealt
            }
            Effect::May(inner) => match ask!(Question::May(format!("{inner:?}"))) {
                Answer::Yes => call!(resolve(*inner, target)),
                _ => 0,
            },
            Effect::Modal(modes) => {
                let Answer::Mode(i) = ask!(Question::ChooseMode { of: modes.len() as u32 }) else { return 0 };
                call!(resolve(modes[i as usize].clone(), target))
            }
        }
    })
}

// CR 601.2a to 601.2i, top to bottom.
fn cast_spell(spell: u32, cost: u32, effect: Effect) -> impl Proc<i32> + Clone {
    #[coroutine] move |_: Answer| {
        GameRef::now().stack.push(spell);                                   // 601.2a
        let Answer::Player(target) = ask!(Question::Target { spell }) else { return 0 };  // 601.2c
        let mut left = cost;                                                 // 601.2f
        while left > 0 {                                                     // 601.2g-h
            let Answer::Mana = ask!(Question::PayMana { left }) else { return 0 };
            left -= 1;
        }
        GameRef::now().log.push(format!("cast {spell} at {target}"));        // 601.2i
        GameRef::now().stack.pop();
        call!(resolve(effect, target))                                       // and it resolves
    }
}

// CR 117: the priority round.
fn priority_round() -> impl Proc<i32> + Clone {
    #[coroutine] move |_: Answer| {
        let mut dealt = 0;
        loop {
            match ask!(Question::Priority) {
                Answer::Cast(spell) => {
                    let effect = Effect::Seq(vec![Effect::Damage(1), Effect::May(Box::new(Effect::Modal(vec![Effect::Damage(2), Effect::Damage(5)]))), Effect::Damage(1)]);
                    dealt += call!(cast_spell(spell, 2, effect));
                }
                _ => return dealt,
            }
        }
    }
}

fn step<P: Proc<i32> + ?Sized>(p: &mut P, game: &mut Game, a: Answer) -> CoroutineState<Question, i32> {
    GAME.with(|g| g.set(game));
    let r = Pin::new(p).resume(a);
    GAME.with(|g| g.set(std::ptr::null_mut()));
    r
}

fn main() {
    let mut game = Game { life: [20, 20], stack: vec![], log: vec![] };
    let mut run = priority_round();
    let script = [Answer::Start, Answer::Cast(7), Answer::Player(1), Answer::Mana, Answer::Mana, Answer::Yes];
    let mut last = None;
    for a in script { last = Some(step(&mut run, &mut game, a)); }
    // Paused at the modal choice: inside resolve, inside resolve, inside cast_spell, inside the round.
    println!("paused at: {:?}  (life {:?})", last, game.life);

    // Fork: one clone of the procedures' place, one clone of the game.
    let mut fork_run = run.clone();
    let mut fork_game = game.clone();

    let a = step(&mut run, &mut game, Answer::Mode(0));
    let b = step(&mut fork_run, &mut fork_game, Answer::Mode(1));
    println!("original after mode 0: {:?} life {:?}", a, game.life);
    println!("fork after mode 1:     {:?} life {:?}", b, fork_game.life);
    let a = step(&mut run, &mut game, Answer::Pass);
    let b = step(&mut fork_run, &mut fork_game, Answer::Pass);
    println!("original done: {:?} life {:?} log {:?}", a, game.life, game.log);
    println!("fork done:     {:?} life {:?} log {:?}", b, fork_game.life, fork_game.log);
    assert_eq!(game.life, [20, 16]);
    assert_eq!(fork_game.life, [20, 13]);

    println!("size of the suspended round: {} bytes", std::mem::size_of_val(&run));

    // Rough costs: a question-and-answer round trip four procedures deep, and a fork there.
    let n = 200_000u32;
    let mut g = Game { life: [20, 20], stack: vec![], log: vec![] };
    let t = Instant::now();
    let mut asked = 0u64;
    for _ in 0..n / 8 {
        let mut r = priority_round();
        for a in [Answer::Start, Answer::Cast(7), Answer::Player(1), Answer::Mana, Answer::Mana, Answer::Yes, Answer::Mode(0), Answer::Pass] {
            if let CoroutineState::Yielded(_) = step(&mut r, &mut g, a) { asked += 1; }
        }
        g.log.clear();
    }
    let per = t.elapsed().as_nanos() as f64 / asked as f64;
    println!("{asked} questions, {per:.0} ns each including the procedures' own work");
    let mut r = priority_round();
    for a in [Answer::Start, Answer::Cast(7), Answer::Player(1), Answer::Mana, Answer::Mana, Answer::Yes] { step(&mut r, &mut g, a); }
    let t = Instant::now();
    let mut keep = 0usize;
    for _ in 0..n { let f = r.clone(); keep += std::mem::size_of_val(&f); std::hint::black_box(&f); }
    println!("fork of the place at the deep question: {:.0} ns  ({keep} bytes copied in all)", t.elapsed().as_nanos() as f64 / n as f64);
}
