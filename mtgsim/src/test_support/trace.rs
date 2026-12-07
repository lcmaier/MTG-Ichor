// ---------------------------------------------------------------------------
// The trace sink, for a test that wants its own spine
// ---------------------------------------------------------------------------

use crate::state::game_state::GameState;
use crate::types::ids::PlayerId;
use crate::state::trace::{TraceHandle, TraceSink};

/// A trace sink over a buffer the test can read back — `state::trace`'s
/// third consumer.
///
/// It is how a page's spine is regenerated after a refactor: install one on
/// the board a `// COVERS:` test builds, run the test, hand
/// [`Self::lines`] to the script that writes a spine.
pub struct TraceBuffer {
    memory: crate::state::trace::TraceMemory,
    sink: std::sync::Arc<TraceSink>,
}

impl TraceBuffer {
    /// Every line written so far, flushed first.
    pub fn lines(&self) -> Vec<String> {
        self.flushed_text().lines().map(str::to_string).collect()
    }

    /// Every record written so far, read back.
    pub fn records(&self) -> Vec<crate::state::trace::TraceRecord> {
        crate::state::trace::TraceRecord::read_all(&self.flushed_text()).expect("the sink's lines read back")
    }

    fn flushed_text(&self) -> String {
        self.sink.flush().expect("trace flush");
        self.memory.text()
    }

    /// The lines whose `kind` is `kind`.
    pub fn of_kind(&self, kind: &str) -> Vec<String> {
        let tag = format!("\"kind\":\"{}\"", kind);
        self.lines().into_iter().filter(|l| l.contains(&tag)).collect()
    }

    /// The sink, for a second game that should share it.
    pub fn sink(&self) -> &std::sync::Arc<TraceSink> {
        &self.sink
    }
}

/// The game log's lines for the questions the engine answered without asking
/// (`events::unasked`), oldest first. The game must be recording.
pub fn not_asked_log_lines(game: &GameState) -> Vec<String> {
    crate::words::display::format_event_log(game).into_iter().filter(|line| line.starts_with("NotAsked: ")).collect()
}

/// Panic unless the log says the engine answered `player`'s `kind` question
/// without asking, for the reason whose words `why` ends the line with.
pub fn assert_not_asked(game: &GameState, player: PlayerId, kind: &str, why: &str) {
    let lines = not_asked_log_lines(game);
    let head = format!("NotAsked: P{player} {kind}");
    assert!(lines.iter().any(|line| line.starts_with(&head) && line.ends_with(why)), "no `{head} … {why}` among {lines:#?}");
}

/// Attach a buffer-backed sink to `game` and write its header. `label` is the
/// trace's own name for the board, usually the test's.
pub fn install_trace(game: &mut GameState, label: &str) -> TraceBuffer {
    let memory = crate::state::trace::TraceMemory::new();
    let sink = TraceSink::to_writer(memory.clone());
    attach_sink(game, &sink, label);
    TraceBuffer { memory, sink }
}

/// Attach a file-backed sink to `game` — for regenerating a page's spine from
/// a test: `install_trace_file(&mut game, "target/traces/rd-2-a.jsonl", ..)`,
/// then the spine script on the file.
pub fn install_trace_file(
    game: &mut GameState,
    path: impl AsRef<std::path::Path>,
    label: &str,
) -> std::sync::Arc<TraceSink> {
    if let Some(dir) = path.as_ref().parent() {
        std::fs::create_dir_all(dir).expect("trace directory");
    }
    let sink = TraceSink::to_file(path).expect("trace file");
    attach_sink(game, &sink, label);
    sink
}

/// `sink` installed as `game`'s trace, its header written with `label`.
fn attach_sink(game: &mut GameState, sink: &std::sync::Arc<TraceSink>, label: &str) {
    game.install_trace(TraceHandle::new(sink));
    game.trace_game(label, None);
}
