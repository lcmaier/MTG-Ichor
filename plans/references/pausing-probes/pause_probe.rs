// THROWAWAY. The unmodified engine, paused three ways, same games each way:
//   direct     the engine calls the agent (today's shape)
//   coroutine  the engine runs on a stackful coroutine (corosensei) and
//              suspends at each question; the agent answers from outside
//   thread     the engine runs on its own thread and blocks on a channel
// Usage: pause_probe <games> <players> <deck_size> <life> <stack_kb>
#![allow(clippy::all)]

use std::sync::mpsc;
use std::time::Instant;

use corosensei::stack::{DefaultStack, Stack};
use corosensei::{Coroutine, CoroutineResult, Yielder};
use rand::rngs::StdRng;
use rand::SeedableRng;

use mtgsim::autopilot::mana_window_stop::ManaWindowStop;
use mtgsim::autopilot::random::RandomDecisionProvider;
use mtgsim::cards::random_deck::random_deck;
use mtgsim::cards::registry::CardRegistry;
use mtgsim::decision::provider::DecisionProvider;
use mtgsim::decision::question::{DecisionContext, DecisionOption};
use mtgsim::state::game::{Game, RandomStreams};
use mtgsim::state::game_config::GameConfig;
use mtgsim::state::game_state::GameState;
use mtgsim::types::ids::PlayerId;

#[derive(Clone, Copy)]
enum Shape {
    PickN { options: *const [DecisionOption], bounds: (usize, usize) },
    Number { min: u64, max: u64 },
    Allocate { total: u64, buckets: *const [DecisionOption], mins: *const [u64], maxs: Option<*const [u64]> },
    Order { items: *const [DecisionOption] },
}
/// A question as pointers into the suspended engine's stack, valid while it waits.
#[derive(Clone, Copy)]
struct Q { game: *const GameState, player: PlayerId, ctx: *const DecisionContext, shape: Shape }
unsafe impl Send for Q {}
enum A { Start, Picks(Vec<usize>), Number(u64), Alloc(Vec<u64>) }

fn answer(agent: &RandomDecisionProvider, q: Q) -> A {
    unsafe {
        match q.shape {
            Shape::PickN { options, bounds } => A::Picks(agent.pick_n(&*q.game, q.player, &*q.ctx, &*options, bounds)),
            Shape::Number { min, max } => A::Number(agent.pick_number(&*q.game, q.player, &*q.ctx, min, max)),
            Shape::Allocate { total, buckets, mins, maxs } => A::Alloc(agent.allocate(&*q.game, q.player, &*q.ctx, total, &*buckets, &*mins, maxs.map(|m| &*m))),
            Shape::Order { items } => A::Picks(agent.choose_ordering(&*q.game, q.player, &*q.ctx, &*items)),
        }
    }
}

/// A seat that hands each question to `ask` and returns what comes back.
struct Seat<F>(F);
impl<F: Fn(Q) -> A> DecisionProvider for Seat<F> {
    fn pick_n(&self, game: &GameState, player: PlayerId, ctx: &DecisionContext, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        match (self.0)(Q { game, player, ctx, shape: Shape::PickN { options, bounds } }) { A::Picks(v) => v, _ => unreachable!() }
    }
    fn pick_number(&self, game: &GameState, player: PlayerId, ctx: &DecisionContext, min: u64, max: u64) -> u64 {
        match (self.0)(Q { game, player, ctx, shape: Shape::Number { min, max } }) { A::Number(v) => v, _ => unreachable!() }
    }
    fn allocate(&self, game: &GameState, player: PlayerId, ctx: &DecisionContext, total: u64, buckets: &[DecisionOption], mins: &[u64], maxs: Option<&[u64]>) -> Vec<u64> {
        match (self.0)(Q { game, player, ctx, shape: Shape::Allocate { total, buckets, mins, maxs: maxs.map(|m| m as *const [u64]) } }) { A::Alloc(v) => v, _ => unreachable!() }
    }
    fn choose_ordering(&self, game: &GameState, player: PlayerId, ctx: &DecisionContext, items: &[DecisionOption]) -> Vec<usize> {
        match (self.0)(Q { game, player, ctx, shape: Shape::Order { items } }) { A::Picks(v) => v, _ => unreachable!() }
    }
}

#[derive(Clone, Copy)]
struct Table { players: usize, deck_size: usize, life: i64 }
type Summary = (u32, Vec<i64>);

/// One game, dealt and played as `fuzz_games` deals and plays it.
fn play(registry: &CardRegistry, game_seed: u64, table: Table, dp: &dyn DecisionProvider) -> Summary {
    let mut deck_rng = StdRng::seed_from_u64(game_seed);
    let RandomStreams { game: shuffle_seed, .. } = RandomStreams::from_seed(game_seed);
    let decks: Vec<_> = (0..table.players).map(|_| random_deck(registry, &mut deck_rng, &[], 0, table.deck_size)).collect();
    let mut config = GameConfig::unrestricted();
    config.starting_life = table.life;
    let mut game = Game::new(config, decks).expect("game");
    game.reseed(shuffle_seed);
    game.setup(dp).expect("setup");
    let mut turns = 0u32;
    while !game.is_over() && turns < 200 {
        game.run_turn(dp).expect("turn");
        turns += 1;
    }
    (turns, game.state.players.iter().map(|p| p.life_total).collect())
}

fn agent_for(game_seed: u64) -> RandomDecisionProvider {
    RandomDecisionProvider::seeded(RandomStreams::from_seed(game_seed).agents)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let games: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(20);
    let table = Table {
        players: args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4),
        deck_size: args.get(3).and_then(|s| s.parse().ok()).unwrap_or(100),
        life: args.get(4).and_then(|s| s.parse().ok()).unwrap_or(40),
    };
    let stack_bytes: usize = args.get(5).and_then(|s| s.parse::<usize>().ok()).unwrap_or(8192) * 1024;
    let stress = args.get(6).map(|s| s == "stress").unwrap_or(false);
    let registry: &'static CardRegistry = Box::leak(Box::new(if stress { CardRegistry::default_registry() } else { CardRegistry::performance_pool() }));
    let seeds: Vec<u64> = (0..games).map(|g| 12345 + g).collect();

    // The game thread, alive for the whole run, its registry built before any timing.
    enum Msg { Ready, Ask(Q), Done(Summary) }
    let (to_main, from_game) = mpsc::channel::<Msg>();
    let (to_game, from_main) = mpsc::channel::<A>();
    let (next_tx, next_rx) = mpsc::channel::<Option<u64>>();
    let worker = std::thread::Builder::new().stack_size(64 << 20).spawn(move || {
        let registry = if std::env::args().nth(6).as_deref() == Some("stress") { CardRegistry::default_registry() } else { CardRegistry::performance_pool() };
        to_main.send(Msg::Ready).unwrap();
        while let Ok(Some(seed)) = next_rx.recv() {
            let ask_tx = to_main.clone();
            let dp = ManaWindowStop::new(Seat(|q| { ask_tx.send(Msg::Ask(q)).unwrap(); from_main.recv().unwrap() }));
            let s = play(&registry, seed, table, &dp);
            to_main.send(Msg::Done(s)).unwrap();
        }
    }).unwrap();
    assert!(matches!(from_game.recv().unwrap(), Msg::Ready));

    let mut high_water = 0usize;
    for round in 0..3 {
        // direct
        let t = Instant::now();
        let mut prompts = 0u64;
        let mut direct = Vec::new();
        for &seed in &seeds {
            let agent = agent_for(seed);
            let count = std::cell::Cell::new(0u64);
            let dp = ManaWindowStop::new(Seat(|q| { count.set(count.get() + 1); answer(&agent, q) }));
            direct.push(play(registry, seed, table, &dp));
            prompts += count.get();
        }
        let t_direct = t.elapsed();

        // coroutine
        let t = Instant::now();
        let mut co_out = Vec::new();
        for &seed in &seeds {
            let agent = agent_for(seed);
            let stack = DefaultStack::new(stack_bytes).unwrap();
            let (base, limit) = (stack.base().get(), stack.limit().get());
            let mut co = Coroutine::with_stack(stack, move |yielder: &Yielder<A, Q>, _start: A| {
                let dp = ManaWindowStop::new(Seat(|q| yielder.suspend(q)));
                play(registry, seed, table, &dp)
            });
            let mut a = A::Start;
            let summary = loop {
                match co.resume(a) {
                    CoroutineResult::Yield(q) => a = answer(&agent, q),
                    CoroutineResult::Return(s) => break s,
                }
            };
            if round == 0 {
                // how much of the coroutine's stack the engine touched
                let mut p = (limit + 4096) as *const u8;
                unsafe { while (p as usize) < base && std::ptr::read_volatile(p) == 0 { p = p.add(1); } }
                high_water = high_water.max(base - p as usize);
            }
            co_out.push(summary);
        }
        let t_co = t.elapsed();

        // thread
        let t = Instant::now();
        let mut th_out = Vec::new();
        for &seed in &seeds {
            let agent = agent_for(seed);
            next_tx.send(Some(seed)).unwrap();
            let summary = loop {
                match from_game.recv().unwrap() {
                    Msg::Ask(q) => to_game.send(answer(&agent, q)).unwrap(),
                    Msg::Done(s) => break s,
                    Msg::Ready => unreachable!(),
                }
            };
            th_out.push(summary);
        }
        let t_th = t.elapsed();

        assert_eq!(direct, co_out, "the coroutine's games differ from the direct ones");
        assert_eq!(direct, th_out, "the thread's games differ from the direct ones");
        let per = |d: std::time::Duration| d.as_secs_f64() * 1e6 / prompts as f64;
        println!(
            "round {round}: {} prompts/game; engine {:.1} us/prompt direct; coroutine +{:.3} us/prompt ({:+.1}%); thread +{:.2} us/prompt ({:+.1}%)",
            prompts / games, per(t_direct), per(t_co) - per(t_direct), 100.0 * (t_co.as_secs_f64() / t_direct.as_secs_f64() - 1.0),
            per(t_th) - per(t_direct), 100.0 * (t_th.as_secs_f64() / t_direct.as_secs_f64() - 1.0),
        );
    }
    next_tx.send(None).unwrap();
    worker.join().unwrap();
    println!("identical games all three ways: yes ({} games)", games);
    println!("coroutine stack touched: {} KB of {} KB", high_water / 1024, stack_bytes / 1024);

    // What a fresh place to run a fork costs: a coroutine made, entered, left and dropped.
    let n = 20_000;
    let t = Instant::now();
    for _ in 0..n {
        let mut co = Coroutine::with_stack(DefaultStack::new(stack_bytes).unwrap(), |y: &Yielder<u32, u32>, x: u32| { y.suspend(x); 0u32 });
        std::hint::black_box(co.resume(1));
        std::hint::black_box(co.resume(2));
    }
    let fresh = t.elapsed().as_nanos() as f64 / n as f64;
    let mut stack = DefaultStack::new(stack_bytes).unwrap();
    let t = Instant::now();
    for _ in 0..n {
        let mut co = Coroutine::with_stack(stack, |y: &Yielder<u32, u32>, x: u32| { y.suspend(x); 0u32 });
        std::hint::black_box(co.resume(1));
        std::hint::black_box(co.resume(2));
        stack = co.into_stack();
    }
    let reused = t.elapsed().as_nanos() as f64 / n as f64;
    println!("a coroutine made and run to its end: {fresh:.0} ns with a fresh stack, {reused:.0} ns reusing one");
}
