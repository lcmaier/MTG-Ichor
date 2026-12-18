"""Patch a scratch clone's `fuzz_games` to record where each question is asked.

Usage: python -I step_probe_patch.py <scratch clone>

The 2026-11-26 instrument (`anchor_probe_patch.py`) taken again for the tree
after `decision/`'s sweep: the provider's methods take a `Question` and a
`Reask`, and a seat's mode is its `ClientPreferences`. For each question that
reaches the random agent it writes one line to stderr:

    P <game> <tier> <kind> <engine ns since the last answer> <events since the last answer> <clone ns> <engine ns since the resolution began> <engine ns since the instruction began>

`tier` is 2 inside an event's batch, 1 while a stack object resolves, 0
otherwise. `clone ns` times one `GameState::clone` and its drop at the
question, outside the engine's clock, and is 0 unless `STEP_PROBE_CLONE` is
set. The last two columns are 0 unless a stack object is resolving; an
instruction is one node of the effect the resolver walks. A game's `E` line
ends with how many stack objects it resolved and how many instructions it
walked. `step_probe_report.py` reads the lines.
"""
import pathlib
import sys

root = pathlib.Path(sys.argv[1])

game_state = root / "mtgsim/src/state/game_state.rs"
text = game_state.read_text(encoding="utf-8")
text += '''
impl GameState {
    /// PROBE (throwaway): whether a stack object is resolving, how deep the
    /// nested batches are, and how many events have been recorded.
    pub fn probe_region(&self) -> (bool, usize, usize) {
        (self.resolving.is_some(), self.nesting.batch_depth, self.events.next_seq().0)
    }
}

/// PROBE (throwaway): nanoseconds the agent has spent answering, the engine's
/// clock when the resolution under way began, and resolutions begun. One
/// thread only.
pub static PROBE_AGENT_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static PROBE_RESOLUTION_BEGAN_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static PROBE_RESOLUTIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static PROBE_INSTRUCTION_BEGAN_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static PROBE_INSTRUCTIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// PROBE (throwaway): the wall clock less the agent's time.
pub fn probe_engine_clock_ns() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let wall = START.get_or_init(std::time::Instant::now).elapsed().as_nanos() as u64;
    wall.saturating_sub(PROBE_AGENT_NS.load(std::sync::atomic::Ordering::Relaxed))
}
'''
game_state.write_text(text, encoding="utf-8")

stack = root / "mtgsim/src/engine/stack.rs"
text = stack.read_text(encoding="utf-8")
entry = "    pub fn resolve_top_of_stack(&mut self, dp: &dyn DecisionProvider) -> Result<(), String> {\n"
assert text.count(entry) == 1, "resolve_top_of_stack's signature moved"
text = text.replace(entry, entry + '''        crate::state::game_state::PROBE_RESOLUTION_BEGAN_NS
            .store(crate::state::game_state::probe_engine_clock_ns(), std::sync::atomic::Ordering::Relaxed);
        crate::state::game_state::PROBE_INSTRUCTION_BEGAN_NS
            .store(crate::state::game_state::probe_engine_clock_ns(), std::sync::atomic::Ordering::Relaxed);
        crate::state::game_state::PROBE_RESOLUTIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
''')
stack.write_text(text, encoding="utf-8")

resolve = root / "mtgsim/src/engine/resolve.rs"
text = resolve.read_text(encoding="utf-8")
entry = "        let takes_an_action = match effect {\n"
assert text.count(entry) == 1, "resolve_effect_at's first line moved"
text = text.replace(entry, '''        crate::state::game_state::PROBE_INSTRUCTION_BEGAN_NS
            .store(crate::state::game_state::probe_engine_clock_ns(), std::sync::atomic::Ordering::Relaxed);
        crate::state::game_state::PROBE_INSTRUCTIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
''' + entry)
resolve.write_text(text, encoding="utf-8")

fuzz = root / "mtgsim/src/bin/fuzz_games.rs"
text = fuzz.read_text(encoding="utf-8")
probe = r'''
// ---- PROBE (throwaway) ----
static PROBE_GAME: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
struct ProbeRecord { tier: u8, kind: &'static str, engine_ns: u64, events: usize, clone_ns: u64, resolution_ns: u64, instruction_ns: u64 }
struct Probe<D> {
    inner: D,
    id: usize,
    time_clones: bool,
    last_exit: std::cell::Cell<Instant>,
    asked_at: std::cell::Cell<Instant>,
    last_events: std::cell::Cell<usize>,
    resolutions_before: u64,
    instructions_before: u64,
    records: RefCell<Vec<ProbeRecord>>,
}
impl<D> Probe<D> {
    fn new(inner: D) -> Self {
        let id = PROBE_GAME.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Probe {
            inner,
            id,
            time_clones: std::env::var_os("STEP_PROBE_CLONE").is_some(),
            last_exit: std::cell::Cell::new(Instant::now()),
            asked_at: std::cell::Cell::new(Instant::now()),
            last_events: std::cell::Cell::new(0),
            resolutions_before: mtgsim::state::game_state::PROBE_RESOLUTIONS.load(std::sync::atomic::Ordering::Relaxed),
            instructions_before: mtgsim::state::game_state::PROBE_INSTRUCTIONS.load(std::sync::atomic::Ordering::Relaxed),
            records: RefCell::new(Vec::new()),
        }
    }
    fn enter(&self, game: &GameState, question: &Question) {
        let engine_ns = self.last_exit.get().elapsed().as_nanos() as u64;
        let (resolving, depth, events_so_far) = game.probe_region();
        let tier = if depth > 0 { 2 } else if resolving { 1 } else { 0 };
        let resolution_ns = if resolving {
            mtgsim::state::game_state::probe_engine_clock_ns()
                .saturating_sub(mtgsim::state::game_state::PROBE_RESOLUTION_BEGAN_NS.load(std::sync::atomic::Ordering::Relaxed))
        } else {
            0
        };
        let instruction_ns = if resolving {
            mtgsim::state::game_state::probe_engine_clock_ns()
                .saturating_sub(mtgsim::state::game_state::PROBE_INSTRUCTION_BEGAN_NS.load(std::sync::atomic::Ordering::Relaxed))
        } else {
            0
        };
        let clone_ns = if self.time_clones {
            let started = Instant::now();
            drop(std::hint::black_box(game.clone()));
            started.elapsed().as_nanos() as u64
        } else {
            0
        };
        let events = events_so_far.saturating_sub(self.last_events.get());
        self.last_events.set(events_so_far);
        self.records.borrow_mut().push(ProbeRecord { tier, kind: question.as_str(), engine_ns, events, clone_ns, resolution_ns, instruction_ns });
        self.asked_at.set(Instant::now());
    }
    fn exit(&self) {
        let answering = self.asked_at.get().elapsed().as_nanos() as u64;
        mtgsim::state::game_state::PROBE_AGENT_NS.fetch_add(answering, std::sync::atomic::Ordering::Relaxed);
        self.last_exit.set(Instant::now());
    }
}
impl<D> Drop for Probe<D> {
    fn drop(&mut self) {
        let tail = self.last_exit.get().elapsed().as_nanos() as u64;
        let mut out = String::new();
        for r in self.records.borrow().iter() {
            out.push_str(&format!("P\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n", self.id, r.tier, r.kind, r.engine_ns, r.events, r.clone_ns, r.resolution_ns, r.instruction_ns));
        }
        let resolutions = mtgsim::state::game_state::PROBE_RESOLUTIONS.load(std::sync::atomic::Ordering::Relaxed) - self.resolutions_before;
        let instructions = mtgsim::state::game_state::PROBE_INSTRUCTIONS.load(std::sync::atomic::Ordering::Relaxed) - self.instructions_before;
        out.push_str(&format!("E\t{}\t{}\t{}\t{}\n", self.id, tail, resolutions, instructions));
        eprint!("{out}");
    }
}
impl<D: DecisionProvider> DecisionProvider for Probe<D> {
    fn pick_n(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        self.enter(game, question);
        let r = self.inner.pick_n(game, player, question, reask, options, bounds);
        self.exit();
        r
    }
    fn pick_number(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, min: u64, max: u64) -> u64 {
        self.enter(game, question);
        let r = self.inner.pick_number(game, player, question, reask, min, max);
        self.exit();
        r
    }
    fn allocate(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, total: u64, buckets: &[DecisionOption], per_bucket_mins: &[u64], per_bucket_maxs: Option<&[u64]>) -> Vec<u64> {
        self.enter(game, question);
        let r = self.inner.allocate(game, player, question, reask, total, buckets, per_bucket_mins, per_bucket_maxs);
        self.exit();
        r
    }
    fn choose_ordering(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options_to_order: &[DecisionOption]) -> Vec<usize> {
        self.enter(game, question);
        let r = self.inner.choose_ordering(game, player, question, reask, options_to_order);
        self.exit();
        r
    }
    fn client_preferences(&self, player: PlayerId) -> ClientPreferences { self.inner.client_preferences(player) }
}
// ---- end PROBE ----

'''
head = "/// The provider stack, and what `--census` and `--observe` read at its"
assert text.count(head) == 1, "the provider stack's doc comment moved"
at = text.index(head)
text = text[:at] + probe + text[at:]
with_stop = "(true, false) => Box::new(ManaWindowStop::new(agent)),"
bare = "(false, false) => Box::new(agent),"
assert text.count(with_stop) == 1 and text.count(bare) == 1, "build_stack's arms moved"
text = text.replace(with_stop, "(true, false) => Box::new(ManaWindowStop::new(Probe::new(agent))),")
text = text.replace(bare, "(false, false) => Box::new(Probe::new(agent)),")
fuzz.write_text(text, encoding="utf-8")
print("patched")
