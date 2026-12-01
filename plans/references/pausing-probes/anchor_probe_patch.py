import sys, re, pathlib
root = pathlib.Path(sys.argv[1])
gs = root / "mtgsim/src/state/game_state.rs"
t = gs.read_text(encoding="utf-8")
t += '''
impl GameState {
    /// PROBE (throwaway): is a stack object resolving, and how deep are nested batches.
    pub fn probe_region(&self) -> (bool, usize) {
        (self.resolving.is_some(), self.nesting.batch_depth)
    }
}
'''
gs.write_text(t, encoding="utf-8")

fz = root / "mtgsim/src/bin/fuzz_games.rs"
t = fz.read_text(encoding="utf-8")
probe = r'''
// ---- PROBE (throwaway) ----
static PROBE_GAME: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
struct ProbeRecord { tier: u8, kind: String, engine_ns: u64 }
struct Probe<D> { inner: D, id: usize, last_exit: std::cell::Cell<Instant>, records: RefCell<Vec<ProbeRecord>> }
impl<D> Probe<D> {
    fn new(inner: D) -> Self {
        let id = PROBE_GAME.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Probe { inner, id, last_exit: std::cell::Cell::new(Instant::now()), records: RefCell::new(Vec::new()) }
    }
    fn enter(&self, game: &GameState, context: &DecisionContext) {
        let engine_ns = self.last_exit.get().elapsed().as_nanos() as u64;
        let (resolving, depth) = game.probe_region();
        let tier = if depth > 0 { 2 } else if resolving { 1 } else { 0 };
        let dbg = format!("{:?}", context.kind);
        let kind: String = dbg.chars().take_while(|c| c.is_alphanumeric()).collect();
        self.records.borrow_mut().push(ProbeRecord { tier, kind, engine_ns });
    }
    fn exit(&self) { self.last_exit.set(Instant::now()); }
}
impl<D> Drop for Probe<D> {
    fn drop(&mut self) {
        let tail = self.last_exit.get().elapsed().as_nanos() as u64;
        let mut out = String::new();
        for r in self.records.borrow().iter() {
            out.push_str(&format!("P\t{}\t{}\t{}\t{}\n", self.id, r.tier, r.kind, r.engine_ns));
        }
        out.push_str(&format!("E\t{}\t{}\n", self.id, tail));
        eprint!("{out}");
    }
}
impl<D: DecisionProvider> DecisionProvider for Probe<D> {
    fn pick_n(&self, game: &GameState, player: PlayerId, context: &DecisionContext, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        self.enter(game, context);
        let r = self.inner.pick_n(game, player, context, options, bounds);
        self.exit();
        r
    }
    fn pick_number(&self, game: &GameState, player: PlayerId, context: &DecisionContext, min: u64, max: u64) -> u64 {
        self.enter(game, context);
        let r = self.inner.pick_number(game, player, context, min, max);
        self.exit();
        r
    }
    fn allocate(&self, game: &GameState, player: PlayerId, context: &DecisionContext, total: u64, buckets: &[DecisionOption], per_bucket_mins: &[u64], per_bucket_maxs: Option<&[u64]>) -> Vec<u64> {
        self.enter(game, context);
        let r = self.inner.allocate(game, player, context, total, buckets, per_bucket_mins, per_bucket_maxs);
        self.exit();
        r
    }
    fn choose_ordering(&self, game: &GameState, player: PlayerId, context: &DecisionContext, items: &[DecisionOption]) -> Vec<usize> {
        self.enter(game, context);
        let r = self.inner.choose_ordering(game, player, context, items);
        self.exit();
        r
    }
    fn seat_mode(&self, player: PlayerId) -> SeatMode { self.inner.seat_mode(player) }
}
// ---- end PROBE ----

'''
anchor = "/// Compose the provider stack."
assert t.count(anchor) == 1
# insert the probe before the doc comment block that precedes build_stack's struct
idx = t.index("/// The provider stack, and what `--census`")
t = t[:idx] + probe + t[idx:]
a = "(true, false) => Box::new(ManaWindowStop::new(agent)),"
b = "(false, false) => Box::new(agent),"
assert t.count(a) == 1 and t.count(b) == 1
t = t.replace(a, "(true, false) => Box::new(ManaWindowStop::new(Probe::new(agent))),")
t = t.replace(b, "(false, false) => Box::new(Probe::new(agent)),")
fz.write_text(t, encoding="utf-8")
print("patched")
