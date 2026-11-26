// The same procedures on STABLE Rust: `ask!` and `call!` over `async`.
// Pausing works with no thread; the paused place cannot be cloned.
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

#[derive(Clone, Debug, PartialEq)]
struct Game { life: [i32; 2], stack: Vec<u32>, log: Vec<String> }
#[derive(Clone, Debug, PartialEq)]
enum Question { Priority, Target { spell: u32 }, PayMana { left: u32 }, ChooseMode { of: u32 }, May(String) }
#[derive(Clone, Copy, Debug)]
enum Answer { Pass, Cast(u32), Player(usize), Mana, Mode(u32), Yes }
#[derive(Clone, Debug)]
enum Effect { Damage(i32), Seq(Vec<Effect>), May(Box<Effect>), Modal(Vec<Effect>) }

thread_local! {
    static GAME: Cell<*mut Game> = const { Cell::new(std::ptr::null_mut()) };
    static ASKED: RefCell<Option<Question>> = const { RefCell::new(None) };
    static ANSWER: Cell<Option<Answer>> = const { Cell::new(None) };
}
struct GameRef(*mut Game);
impl GameRef { fn now() -> GameRef { GameRef(GAME.with(|g| g.get())) } }
impl std::ops::Deref for GameRef { type Target = Game; fn deref(&self) -> &Game { unsafe { &*self.0 } } }
impl std::ops::DerefMut for GameRef { fn deref_mut(&mut self) -> &mut Game { unsafe { &mut *self.0 } } }

struct Ask(Option<Question>);
impl Future for Ask {
    type Output = Answer;
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Answer> {
        match self.0.take() {
            Some(q) => { ASKED.with(|a| *a.borrow_mut() = Some(q)); Poll::Pending }
            None => Poll::Ready(ANSWER.with(|a| a.take()).expect("resumed without an answer")),
        }
    }
}
macro_rules! ask { ($q:expr) => { Ask(Some($q)).await } }
macro_rules! call { ($p:expr) => { $p.await } }

fn resolve(effect: Effect, target: usize) -> Pin<Box<dyn Future<Output = i32>>> {
    Box::pin(async move {
        match effect {
            Effect::Damage(n) => { GameRef::now().life[target] -= n; n }
            Effect::Seq(parts) => { let mut dealt = 0; for part in parts { dealt += call!(resolve(part, target)); } dealt }
            Effect::May(inner) => match ask!(Question::May(format!("{inner:?}"))) { Answer::Yes => call!(resolve(*inner, target)), _ => 0 },
            Effect::Modal(modes) => {
                let Answer::Mode(i) = ask!(Question::ChooseMode { of: modes.len() as u32 }) else { return 0 };
                call!(resolve(modes[i as usize].clone(), target))
            }
        }
    })
}
async fn cast_spell(spell: u32, cost: u32, effect: Effect) -> i32 {
    GameRef::now().stack.push(spell);                                                  // 601.2a
    let Answer::Player(target) = ask!(Question::Target { spell }) else { return 0 };   // 601.2c
    let mut left = cost;                                                               // 601.2f
    while left > 0 {                                                                   // 601.2g-h
        let Answer::Mana = ask!(Question::PayMana { left }) else { return 0 };
        left -= 1;
    }
    GameRef::now().log.push(format!("cast {spell} at {target}"));                      // 601.2i
    GameRef::now().stack.pop();
    call!(resolve(effect, target))
}
async fn priority_round() -> i32 {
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
fn step(p: &mut Pin<Box<dyn Future<Output = i32>>>, game: &mut Game, a: Option<Answer>) -> Result<i32, Question> {
    GAME.with(|g| g.set(game));
    ANSWER.with(|slot| slot.set(a));
    let mut cx = Context::from_waker(Waker::noop());
    let r = p.as_mut().poll(&mut cx);
    GAME.with(|g| g.set(std::ptr::null_mut()));
    match r { Poll::Ready(v) => Ok(v), Poll::Pending => Err(ASKED.with(|q| q.borrow_mut().take()).expect("paused without a question")) }
}
fn main() {
    let mut game = Game { life: [20, 20], stack: vec![], log: vec![] };
    let mut run: Pin<Box<dyn Future<Output = i32>>> = Box::pin(priority_round());
    let mut last = step(&mut run, &mut game, None);
    for a in [Answer::Cast(7), Answer::Player(1), Answer::Mana, Answer::Mana, Answer::Yes] { last = step(&mut run, &mut game, Some(a)); }
    println!("paused at: {:?}  (life {:?})", last, game.life);
    let after = step(&mut run, &mut game, Some(Answer::Mode(1)));
    let done = step(&mut run, &mut game, Some(Answer::Pass));
    println!("after mode 1: {:?}; done: {:?}; life {:?}", after, done, game.life);
    assert_eq!(game.life, [20, 13]);
}
