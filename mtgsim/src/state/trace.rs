//! The trace sink — tier 2 of
//! `trace-pages.md#the-trace-sink-and-the-engine-map` (row A4c).
//!
//! # What it is
//!
//! An observer the engine writes to at its emit points — each batch entering
//! [`GameState::execute_actions`], each CR 616.1 iteration, each top-level
//! layer walk, each prompt at the decision boundary, and each performed event
//! — as one JSON object per line. Off by default: [`GameState::trace`] is one
//! branch on an `Option`, and every payload is built inside the closure it is
//! handed, so a game nobody traces pays the branch and nothing else.
//!
//! What comes out is a page's *spine* (§7's step rows, generated) and never
//! its argument: which reads were consulted, in what order, with what answer.
//! `plans/trace_spine.py` turns one game's lines into that page.
//!
//! # What it is not
//!
//! **Not a participant.** Nothing here reads [`GameState::rng`], asks a
//! `DecisionProvider`, or changes control flow at an emit point; the check is
//! that a binary with the sink compiled in and off is `IDENTICAL` to `main` on
//! every counter, and so is one with it on (`plans/fuzz_ab.py`). **Not a
//! buffer on the state.** `GameState` derives `Clone` and a search forks it at
//! every decision (`tests/priority_fork_test.rs`), so what rides the state is a
//! [`TraceHandle`] — a pointer to the shared sink plus a branch number — and
//! its hand-written `Clone` is the fork marker: a clone writes one `fork`
//! record and every record it writes afterwards carries the new branch.
//! **Not `serde`.** Main item 141 leaves the wire format to Phase 10, and a
//! sink that pulled the dependency in first would decide it by accident; the
//! handful of record kinds are written by [`Record`], a builder that knows
//! how to escape a string and separate fields; the records themselves are
//! `engine::trace_records`, one function per kind.
//!
//! # The two traps, and where they are avoided
//!
//! Nothing here iterates `game.battlefield` or any id-keyed map into the
//! output: [`GameState::trace_objects`] sorts the store by id before it
//! writes, and every emit point names ids the engine already ordered. The
//! end-to-end check is three traced runs of one seed under three
//! `MTGSIM_HASH_SEED`s, byte-identical.

use std::cell::Cell;
use std::fmt;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use crate::engine::actions::ActionContext;
use crate::engine::layers::compute_characteristics;
use crate::events::cause::EventCause;
use crate::events::event::{EventStamp, GameEvent, NamesAsAnnounced};
use crate::state::game_state::GameState;
use crate::types::ids::ObjectId;

/// The build's commit, baked in by `stamp_commit.rs` so a trace says which engine
/// wrote it — the per-game header the two-version diff will key on.
pub const COMMIT: &str = match option_env!("MTGSIM_COMMIT") {
    Some(c) => c,
    None => "unknown",
};

// ---------------------------------------------------------------------------
// The sink
// ---------------------------------------------------------------------------

/// One output every handle writes to, shared by every branch of one game.
///
/// A `Mutex` rather than a `RefCell` so that `GameState` stays `Send`: a
/// harness builds each game on its own thread and never shares one, but a
/// state that could not be *moved* to a thread would close a door the
/// parallel-play use case walks through.
pub struct TraceSink {
    inner: Mutex<Inner>,
}

struct Inner {
    out: BufWriter<Box<dyn Write + Send>>,
    /// Total order of every record written, across branches.
    seq: u64,
    /// The next branch number a fork takes. Branch 0 is the root handle's.
    next_branch: u64,
}

impl TraceSink {
    /// A sink over any writer — a file, a shared buffer in a test.
    pub fn to_writer(out: impl Write + Send + 'static) -> Arc<TraceSink> {
        Arc::new(TraceSink {
            inner: Mutex::new(Inner {
                out: BufWriter::new(Box::new(out)),
                seq: 0,
                next_branch: 1,
            }),
        })
    }

    /// A sink writing JSON lines to `path`, created or truncated.
    pub fn to_file(path: impl AsRef<Path>) -> io::Result<Arc<TraceSink>> {
        Ok(Self::to_writer(File::create(path)?))
    }

    /// Flush what has been written so far. A `BufWriter` flushes on drop, but a
    /// handle may outlive the moment a reader wants the file whole.
    pub fn flush(&self) -> io::Result<()> {
        self.inner.lock().expect("trace sink poisoned").out.flush()
    }

    fn write(&self, branch: u64, record: Record) {
        let mut inner = self.inner.lock().expect("trace sink poisoned");
        inner.seq += 1;
        let seq = inner.seq;
        // A write failure is not the engine's to report: the sink is an
        // observer, and an observer that could fail a game would be a
        // participant. The record is dropped and the game goes on.
        let _ = write_line(&mut inner.out, seq, branch, &record.body);
    }

    /// Allocate a branch for a forked handle and record the fork.
    fn fork(&self, from: u64) -> u64 {
        let to = {
            let mut inner = self.inner.lock().expect("trace sink poisoned");
            let to = inner.next_branch;
            inner.next_branch += 1;
            to
        };
        let mut r = Record::new(RecordKind::Fork);
        r.field_u64("from", from);
        r.field_u64("to", to);
        self.write(from, r);
        to
    }
}

/// One record as a line: its `seq`, its `branch`, then the rest of its body.
/// The sink writes every line through this, and a [`TraceRecord`] read back
/// writes itself again through it.
fn write_line(out: &mut impl Write, seq: u64, branch: u64, body: &str) -> io::Result<()> {
    writeln!(out, "{{\"seq\":{seq},\"branch\":{branch},{body}}}")
}

/// A writer for a sink whose lines a reader in the same process reads: the
/// sink owns one clone, the reader keeps another, and both share the bytes.
#[derive(Clone, Debug)]
pub struct TraceMemory(Arc<Mutex<Vec<u8>>>);

impl TraceMemory {
    pub fn new() -> Self {
        Self(Arc::new(Mutex::new(Vec::new())))
    }

    /// What the sink has written so far. Flush the sink first: it buffers.
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap_or_else(PoisonError::into_inner)).into_owned()
    }
}

impl Write for TraceMemory {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// What a [`GameState`] holds: the shared sink and the branch this state
/// writes as.
///
/// **`Clone` is the fork marker.** `GameState` derives `Clone`, so cloning a
/// traced state clones this, and the clone takes a fresh branch number from
/// the sink and writes a `fork` record naming both. That is the whole of what
/// a forked search's trace needs to be read back as a tree.
pub struct TraceHandle {
    sink: Arc<TraceSink>,
    branch: u64,
    /// Writes nothing while an observer's read runs (`GameState::unobserved`).
    paused: Cell<bool>,
}

impl TraceHandle {
    /// The root handle, branch 0.
    pub fn new(sink: &Arc<TraceSink>) -> TraceHandle {
        TraceHandle { sink: Arc::clone(sink), branch: 0, paused: Cell::new(false) }
    }

    /// The sink this handle writes to.
    pub fn sink(&self) -> &Arc<TraceSink> {
        &self.sink
    }

    /// Which branch this handle writes as.
    pub fn branch(&self) -> u64 {
        self.branch
    }

    fn write(&self, record: Record) {
        self.sink.write(self.branch, record);
    }

    /// Stop writing, and say whether it had already stopped.
    pub(crate) fn pause(&self) -> bool {
        self.paused.replace(true)
    }

    /// Write again, unless it had stopped before the matching [`Self::pause`].
    pub(crate) fn resume(&self, was_paused: bool) {
        self.paused.set(was_paused);
    }
}

impl Clone for TraceHandle {
    /// A fork made while paused is an observer's (the payment-order audit
    /// plays each order on one), so it takes no branch and writes nothing,
    /// what it plays included.
    fn clone(&self) -> Self {
        if self.paused.get() {
            return TraceHandle { sink: Arc::clone(&self.sink), branch: self.branch, paused: Cell::new(true) };
        }
        TraceHandle { sink: Arc::clone(&self.sink), branch: self.sink.fork(self.branch), paused: Cell::new(false) }
    }
}

impl fmt::Debug for TraceHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TraceHandle").field("branch", &self.branch).finish()
    }
}

// ---------------------------------------------------------------------------
// Records
// ---------------------------------------------------------------------------

/// Every kind of record the sink writes: the one list the writer names a
/// record by and [`TraceRecord::read`] reads one back by. What each holds is
/// its writer's, in `engine::trace_records`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RecordKind {
    /// The per-game header.
    Game,
    /// One row of the names table.
    Object,
    /// A traced state cloned: a new branch.
    Fork,
    /// A performed event, in `words::display::format_event`'s words.
    Event,
    /// The proposals entering a batch, and their CR 616.1 subject groups.
    Batch,
    /// One pass of the replacement pipeline over an event: the replacement
    /// and prevention effects that applied to it, the one chosen, any "can't"
    /// that stopped it, and what each proposal became (CR 616.1). Written as
    /// `pipeline`, the name the trace's readers know it by.
    ReplacementPipeline,
    /// What each of a batch's proposals became.
    BatchEnd,
    /// One top-level layer walk.
    LayerWalk,
    /// A prompt at the decision boundary.
    Decision,
    /// An action a prompt offered and the engine refused.
    PriorityRejected,
    /// One trigger-matcher decision.
    Trigger,
    /// One entry leaving the trigger queue at placement.
    Pending,
}

impl RecordKind {
    pub const ALL: [RecordKind; 12] = [
        RecordKind::Game,
        RecordKind::Object,
        RecordKind::Fork,
        RecordKind::Event,
        RecordKind::Batch,
        RecordKind::ReplacementPipeline,
        RecordKind::BatchEnd,
        RecordKind::LayerWalk,
        RecordKind::Decision,
        RecordKind::PriorityRejected,
        RecordKind::Trigger,
        RecordKind::Pending,
    ];

    /// The `kind` field's value.
    pub fn name(self) -> &'static str {
        match self {
            RecordKind::Game => "game",
            RecordKind::Object => "object",
            RecordKind::Fork => "fork",
            RecordKind::Event => "event",
            RecordKind::Batch => "batch",
            RecordKind::ReplacementPipeline => "pipeline",
            RecordKind::BatchEnd => "batch_end",
            RecordKind::LayerWalk => "layer_walk",
            RecordKind::Decision => "decision",
            RecordKind::PriorityRejected => "priority_rejected",
            RecordKind::Trigger => "trigger",
            RecordKind::Pending => "pending",
        }
    }

    fn named(name: &str) -> Option<RecordKind> {
        RecordKind::ALL.into_iter().find(|kind| kind.name() == name)
    }
}

/// One JSON object in progress — the fields of a record after its `seq`,
/// `branch` and `kind`, which every record carries.
///
/// A builder rather than a value tree because there is nothing to hold: a
/// record is written the moment it is complete, and the only work a value
/// tree would save is the comma bookkeeping this does with a stack of
/// "first element" flags. Nested objects and arrays open and close through
/// [`Self::begin_object`], [`Self::begin_array`] and [`Self::end`].
pub struct Record {
    body: String,
    /// One entry per open container: whether its next element is the first,
    /// and whether it closes with `]` or `}`.
    open: Vec<Container>,
    /// A key was just written, so the next value takes no separator.
    after_key: bool,
}

struct Container {
    first: bool,
    array: bool,
}

impl Record {
    /// A record of the given kind, with no other field yet.
    pub fn new(kind: RecordKind) -> Record {
        let mut r = Record {
            body: String::new(),
            open: vec![Container { first: true, array: false }],
            after_key: false,
        };
        r.field_str("kind", kind.name());
        r
    }

    fn separate(&mut self) {
        if self.after_key {
            self.after_key = false;
            return;
        }
        if let Some(container) = self.open.last_mut() {
            if container.first {
                container.first = false;
            } else {
                self.body.push(',');
            }
        }
    }

    fn push_string(&mut self, s: &str) {
        self.body.push('"');
        for c in s.chars() {
            match c {
                '"' => self.body.push_str("\\\""),
                '\\' => self.body.push_str("\\\\"),
                '\n' => self.body.push_str("\\n"),
                '\r' => self.body.push_str("\\r"),
                '\t' => self.body.push_str("\\t"),
                c if (c as u32) < 0x20 => {
                    self.body.push_str(&format!("\\u{:04x}", c as u32));
                }
                c => self.body.push(c),
            }
        }
        self.body.push('"');
    }

    /// A key; the next value written is its value.
    pub fn key(&mut self, key: &str) -> &mut Self {
        self.separate();
        self.push_string(key);
        self.body.push(':');
        self.after_key = true;
        self
    }

    pub fn str(&mut self, value: &str) -> &mut Self {
        self.separate();
        self.push_string(value);
        self
    }

    pub fn u64(&mut self, value: u64) -> &mut Self {
        self.separate();
        self.body.push_str(&value.to_string());
        self
    }

    pub fn i64(&mut self, value: i64) -> &mut Self {
        self.separate();
        self.body.push_str(&value.to_string());
        self
    }

    pub fn bool(&mut self, value: bool) -> &mut Self {
        self.separate();
        self.body.push_str(if value { "true" } else { "false" });
        self
    }

    pub fn null(&mut self) -> &mut Self {
        self.separate();
        self.body.push_str("null");
        self
    }

    pub fn begin_object(&mut self) -> &mut Self {
        self.separate();
        self.body.push('{');
        self.open.push(Container { first: true, array: false });
        self
    }

    pub fn begin_array(&mut self) -> &mut Self {
        self.separate();
        self.body.push('[');
        self.open.push(Container { first: true, array: true });
        self
    }

    /// Close the innermost open object or array.
    pub fn end(&mut self) -> &mut Self {
        // The record's own object is closed by the writer, never here.
        debug_assert!(self.open.len() > 1, "end() with no open container");
        if let Some(container) = self.open.pop() {
            self.body.push(if container.array { ']' } else { '}' });
        }
        self
    }

    pub fn field_str(&mut self, key: &str, value: &str) -> &mut Self {
        self.key(key).str(value)
    }

    pub fn field_u64(&mut self, key: &str, value: u64) -> &mut Self {
        self.key(key).u64(value)
    }

    pub fn field_i64(&mut self, key: &str, value: i64) -> &mut Self {
        self.key(key).i64(value)
    }

    pub fn field_bool(&mut self, key: &str, value: bool) -> &mut Self {
        self.key(key).bool(value)
    }

    pub fn field_opt_u64(&mut self, key: &str, value: Option<u64>) -> &mut Self {
        self.key(key);
        match value {
            Some(v) => self.u64(v),
            None => self.null(),
        }
    }

    pub fn field_opt_i64(&mut self, key: &str, value: Option<i64>) -> &mut Self {
        self.key(key);
        match value {
            Some(v) => self.i64(v),
            None => self.null(),
        }
    }

    pub fn field_opt_str(&mut self, key: &str, value: Option<&str>) -> &mut Self {
        self.key(key);
        match value {
            Some(v) => self.str(v),
            None => self.null(),
        }
    }

    pub fn field_strs<S: AsRef<str>>(&mut self, key: &str, values: &[S]) -> &mut Self {
        self.key(key).begin_array();
        for v in values {
            self.str(v.as_ref());
        }
        self.end()
    }

    pub fn field_u64s(&mut self, key: &str, values: &[u64]) -> &mut Self {
        self.key(key).begin_array();
        for v in values {
            self.u64(*v);
        }
        self.end()
    }

    pub fn field_usizes(&mut self, key: &str, values: &[usize]) -> &mut Self {
        self.key(key).begin_array();
        for v in values {
            self.u64(*v as u64);
        }
        self.end()
    }
}

/// `{:?}` of an engine value with every `ObjectId(N)` read as `#N` — the
/// spelling `ObjectId`'s `Display` uses, so an id looks the same in a record,
/// a log line and a page.
pub fn render_debug(value: &impl fmt::Debug) -> String {
    tidy_ids(&format!("{:?}", value))
}

/// What a proposed event is about (`replacement::subject_of`), as a record
/// writes it: the object or player, or `Game` for an event about neither.
pub fn render_subject(subject: Option<crate::types::ids::ObjectOrPlayerId>) -> String {
    subject.map_or_else(|| "Game".to_string(), |subject| render_debug(&subject))
}

/// `ObjectId(17)` → `#17`, everywhere in `s`. Whether `#17` is the right
/// spelling at all is `backlog.md` §2.36's question; this follows the log's
/// convention until it is answered.
pub fn tidy_ids(s: &str) -> String {
    const TAG: &str = "ObjectId(";
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find(TAG) {
        out.push_str(&rest[..at]);
        let after = &rest[at + TAG.len()..];
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 && after.as_bytes().get(digits) == Some(&b')') {
            out.push('#');
            out.push_str(&after[..digits]);
            rest = &after[digits + 1..];
        } else {
            out.push_str(TAG);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

// ---------------------------------------------------------------------------
// Reading the lines back
// ---------------------------------------------------------------------------

/// A field's value as a line holds it. The writer writes no fraction, so a
/// number is whole, and `i128` holds both the `u64`s and the `i64`s it writes.
#[derive(Clone, Debug, PartialEq)]
pub enum FieldValue {
    Null,
    Bool(bool),
    Number(i128),
    Text(String),
    List(Vec<FieldValue>),
    Fields(Vec<(String, FieldValue)>),
}

impl FieldValue {
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            FieldValue::Number(n) => u64::try_from(*n).ok(),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            FieldValue::Number(n) => i64::try_from(*n).ok(),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            FieldValue::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            FieldValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// A list's items; nothing for any other value.
    pub fn items(&self) -> &[FieldValue] {
        match self {
            FieldValue::List(items) => items,
            _ => &[],
        }
    }

    /// A nested object's field `key`.
    pub fn get(&self, key: &str) -> Option<&FieldValue> {
        match self {
            FieldValue::Fields(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn write(&self, r: &mut Record) {
        match self {
            FieldValue::Null => r.null(),
            FieldValue::Bool(b) => r.bool(*b),
            FieldValue::Number(n) => match u64::try_from(*n) {
                Ok(n) => r.u64(n),
                Err(_) => r.i64(*n as i64),
            },
            FieldValue::Text(text) => r.str(text),
            FieldValue::List(items) => {
                r.begin_array();
                items.iter().for_each(|item| item.write(r));
                r.end()
            }
            FieldValue::Fields(fields) => {
                r.begin_object();
                for (key, value) in fields {
                    r.key(key);
                    value.write(r);
                }
                r.end()
            }
        };
    }
}

/// One line of a trace, read back: where it sits in the trace, which branch
/// wrote it, its kind, and the rest of its fields in the order written.
#[derive(Clone, Debug, PartialEq)]
pub struct TraceRecord {
    pub seq: u64,
    pub branch: u64,
    pub kind: RecordKind,
    pub fields: Vec<(String, FieldValue)>,
}

impl TraceRecord {
    /// A line as the sink writes one; anything else is refused, saying where.
    pub fn read(line: &str) -> Result<TraceRecord, String> {
        let mut reader = LineReader { line, at: 0 };
        let FieldValue::Fields(mut fields) = reader.value()? else {
            return Err("a record is an object".to_string());
        };
        if reader.at != line.len() {
            return Err(format!("something follows the record at byte {}", reader.at));
        }
        let mut lead = |key: &str| match fields.first() {
            Some((k, _)) if k == key => Ok(fields.remove(0).1),
            _ => Err(format!("a record opens with `{key}`")),
        };
        let seq = lead("seq")?.as_u64().ok_or("`seq` is a count")?;
        let branch = lead("branch")?.as_u64().ok_or("`branch` is a count")?;
        let kind = lead("kind")?;
        let kind = kind.as_str().and_then(RecordKind::named).ok_or_else(|| format!("no record kind {kind:?}"))?;
        Ok(TraceRecord { seq, branch, kind, fields })
    }

    /// Every line of `text`, as a sink wrote them, numbering the one refused.
    pub fn read_all(text: &str) -> Result<Vec<TraceRecord>, String> {
        let lines = text.lines().enumerate().filter(|(_, line)| !line.is_empty());
        lines.map(|(i, line)| TraceRecord::read(line).map_err(|why| format!("line {}: {why}", i + 1))).collect()
    }

    /// The line again, as the sink writes it: the round trip's other half.
    pub fn line(&self) -> String {
        let mut r = Record::new(self.kind);
        for (key, value) in &self.fields {
            r.key(key);
            value.write(&mut r);
        }
        let mut out = Vec::new();
        let _ = write_line(&mut out, self.seq, self.branch, &r.body);
        String::from_utf8_lossy(&out).trim_end().to_string()
    }

    pub fn get(&self, key: &str) -> Option<&FieldValue> {
        self.fields.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn u64(&self, key: &str) -> Option<u64> {
        self.get(key)?.as_u64()
    }

    pub fn str(&self, key: &str) -> Option<&str> {
        self.get(key)?.as_str()
    }

    pub fn bool(&self, key: &str) -> Option<bool> {
        self.get(key)?.as_bool()
    }

    /// A list field's items; nothing when the field is absent or not a list.
    pub fn items(&self, key: &str) -> &[FieldValue] {
        self.get(key).map_or(&[], FieldValue::items)
    }
}

/// The writer's JSON and nothing wider: no whitespace, no fractions, and the
/// escapes [`Record`] writes.
struct LineReader<'a> {
    line: &'a str,
    at: usize,
}

impl LineReader<'_> {
    fn rest(&self) -> &str {
        &self.line[self.at..]
    }

    fn take(&mut self, expected: &str) -> Result<(), String> {
        if !self.rest().starts_with(expected) {
            return Err(format!("expected `{expected}` at byte {}", self.at));
        }
        self.at += expected.len();
        Ok(())
    }

    fn value(&mut self) -> Result<FieldValue, String> {
        match self.rest().chars().next() {
            Some('{') => self.fields(),
            Some('[') => self.list(),
            Some('"') => self.text().map(FieldValue::Text),
            Some('t') => self.take("true").map(|()| FieldValue::Bool(true)),
            Some('f') => self.take("false").map(|()| FieldValue::Bool(false)),
            Some('n') => self.take("null").map(|()| FieldValue::Null),
            Some('-' | '0'..='9') => {
                let len = self.rest().char_indices().find(|&(i, c)| !(c.is_ascii_digit() || (i == 0 && c == '-'))).map_or(self.rest().len(), |(i, _)| i);
                let number = self.rest()[..len].parse().map_err(|_| format!("a malformed number at byte {}", self.at))?;
                self.at += len;
                Ok(FieldValue::Number(number))
            }
            other => Err(format!("unexpected {other:?} at byte {}", self.at)),
        }
    }

    fn fields(&mut self) -> Result<FieldValue, String> {
        self.take("{")?;
        let mut fields = Vec::new();
        while !self.rest().starts_with('}') {
            if !fields.is_empty() {
                self.take(",")?;
            }
            let key = self.text()?;
            self.take(":")?;
            fields.push((key, self.value()?));
        }
        self.take("}")?;
        Ok(FieldValue::Fields(fields))
    }

    fn list(&mut self) -> Result<FieldValue, String> {
        self.take("[")?;
        let mut items = Vec::new();
        while !self.rest().starts_with(']') {
            if !items.is_empty() {
                self.take(",")?;
            }
            items.push(self.value()?);
        }
        self.take("]")?;
        Ok(FieldValue::List(items))
    }

    fn text(&mut self) -> Result<String, String> {
        self.take("\"")?;
        let mut out = String::new();
        let mut chars = self.rest().chars();
        loop {
            let c = chars.next().ok_or("a string is not closed")?;
            match c {
                '"' => break,
                '\\' => out.push(match chars.next().ok_or("an escape is not finished")? {
                    '"' => '"',
                    '\\' => '\\',
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'u' => {
                        let hex: String = chars.by_ref().take(4).collect();
                        u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).ok_or("a malformed \\u escape")?
                    }
                    other => return Err(format!("an escape the writer does not write: \\{other}")),
                }),
                c => out.push(c),
            }
        }
        self.at = self.line.len() - chars.as_str().len();
        Ok(out)
    }
}

// ---------------------------------------------------------------------------
// The state's side
// ---------------------------------------------------------------------------

impl GameState {
    /// Attach a handle; every emit point writes to it from here on.
    pub fn install_trace(&mut self, handle: TraceHandle) {
        self.trace = Some(handle);
    }

    /// Detach the handle, returning it.
    pub fn take_trace(&mut self) -> Option<TraceHandle> {
        self.trace.take()
    }

    /// The handle, if one is installed.
    pub fn trace_handle(&self) -> Option<&TraceHandle> {
        self.trace.as_ref()
    }

    /// Is a sink attached? The one branch an emit point pays when it is not.
    #[inline]
    pub fn trace_is_on(&self) -> bool {
        self.trace.is_some()
    }

    /// Write a record, building it only if a sink is attached.
    ///
    /// **This is the whole cost model.** `build` runs behind the `Option`
    /// check, so an emit point pays for its payload — rendering an action,
    /// sorting a type set — only in a traced game.
    #[inline]
    pub fn trace(&self, build: impl FnOnce() -> Record) {
        if let Some(handle) = &self.trace
            && !handle.paused.get()
        {
            handle.write(build());
        }
    }

    /// The per-game header: who wrote this trace and from what.
    ///
    /// `seed` is the harness's game seed where there is one; a scripted test
    /// has none and says so.
    pub fn trace_game(&self, label: &str, seed: Option<u64>) {
        self.trace(|| {
            let mut r = Record::new(RecordKind::Game);
            r.field_str("label", label);
            r.field_opt_u64("seed", seed);
            r.field_u64("players", self.players.len() as u64);
            r.field_str("commit", COMMIT);
            r
        });
    }

    /// The names table, one record per object in the store, by id.
    ///
    /// Written once, at the end, so every record before it can name an object
    /// by id alone. Sorted by id: the store is a hash map and its order is
    /// the process's.
    pub fn trace_objects(&self) {
        if !self.trace_is_on() {
            return;
        }
        let ids: Vec<ObjectId> = self.objects.keys().collect();
        for id in ids {
            self.trace(|| {
                let object = &self.objects[&id];
                let mut r = Record::new(RecordKind::Object);
                r.field_u64("id", id.raw());
                r.field_str("name", &crate::words::display::printed_name(self, id));
                r.field_u64("owner", object.owner as u64);
                r.field_bool("token", object.is_token);
                r
            });
        }
    }

    /// Record and log a performed event, caused by `cause`, into the open
    /// batch if there is one — the door every emitter uses. A record outside
    /// every batch is its own window, dispatched before this returns.
    ///
    /// The text is `words::display::format_event`'s, the same line
    /// `--dump-events` writes, so the dump is a projection of the trace and
    /// not a second rendering that could drift from it.
    ///
    /// Bare beside its two siblings, the one exception to twins naming their
    /// case (`engineering-practices.md#names`): its dispatch asks no player
    /// anything, and each sibling's name says what it adds to that.
    pub(crate) fn emit_event(&mut self, event: GameEvent, cause: EventCause) -> Result<(), String> {
        let stamp = self.events.stamp_caused_by(cause);
        self.emit_record(event, stamp, None)
    }

    /// The same door for a record emitted outside any batch whose dispatch
    /// may need a player's choice about a trigger, asked through `ctx`'s
    /// provider. Two kinds of record:
    ///
    /// - `AttackersDeclared` and `BlockersDeclared`, each one event that can
    ///   hold several attacks or blocks. A delayed trigger waiting for "the
    ///   next time a creature you control attacks" sees two creatures attack
    ///   at once, and its controller chooses which attack triggers it
    ///   (CR 603.7b).
    /// - `AbilityActivated`, since a triggered mana ability resolves at the
    ///   dispatch, right after the mana ability that triggered it (CR 605.4a):
    ///   Fertile Ground's "adds an additional one mana of any color" asks for
    ///   the color there.
    ///
    /// The action that emits each holds the provider, and its context names
    /// the cause.
    pub(crate) fn emit_event_with_trigger_choices(&mut self, event: GameEvent, ctx: &ActionContext) -> Result<(), String> {
        let stamp = self.events.stamp_caused_by(ctx.cause);
        self.emit_record(event, stamp, Some(ctx))
    }

    /// The same door for a record that joins no batch whatever is open —
    /// `GameEvent::AbilityTriggered`, a consequence of an event rather than
    /// part of it (`triggers-architecture.md` §4.8).
    pub(crate) fn emit_event_unbatched(&mut self, event: GameEvent, cause: EventCause) -> Result<(), String> {
        self.emit_record(event, EventStamp { batch: None, cause }, None)
    }

    /// `Err` is an unbatched record's dispatch failing, which its emitter
    /// passes on as a batch's caller does (a batched record's dispatch is the
    /// batch's, at its close).
    fn emit_record(&mut self, event: GameEvent, stamp: EventStamp, ctx: Option<&ActionContext>) -> Result<(), String> {
        let names = self.names_as_announced(&event, &stamp.cause);
        self.trace(|| {
            let mut r = Record::new(RecordKind::Event);
            r.field_u64("index", self.events.next_seq().0 as u64);
            r.field_opt_u64("batch", stamp.batch.map(|b| b.0));
            r.field_opt_u64("resolution", stamp.cause.resolution().map(|s| s.source.raw()));
            r.field_str("text", &crate::words::display::format_event(self, &event, &names, &stamp.cause));
            r
        });
        let seq = self.events.next_seq();
        self.events.push(event, stamp, names);
        // CR 603.2 — an event outside any batch is its own window, and the
        // matcher runs before this returns (§4.1). A batched record waits for
        // its batch's close in `execute_actions`.
        if stamp.batch.is_none() {
            return self.dispatch_unbatched(seq, ctx);
        }
        Ok(())
    }

    /// The names `event`'s objects and its `cause`'s are announced under,
    /// where one is not its card's; `None` on nearly every event. The source
    /// of the ability the record is about, or of the one resolving, is named
    /// as it last existed once it has left the battlefield, while an ability
    /// that reads it remains (CR 113.7a), where the card's own name would
    /// read as the card in its new zone.
    fn names_as_announced(&mut self, event: &GameEvent, cause: &EventCause) -> NamesAsAnnounced {
        let mut named: Vec<ObjectId> = Vec::new();
        event.for_each_object_named(|id| named.push(id));
        named.extend(cause.object_named());
        let source = event.ability_source().or_else(|| self.resolving.as_ref()?.identity.map(|identity| identity.source));
        let departed = source.filter(|&source| self.find(source).is_none()).and_then(|source| self.lki_as_a_keeper_reads(source));
        let departed = departed.map(|lki| (lki.object().id, lki.characteristics().name.clone()));
        let mut names: Vec<(ObjectId, String)> = Vec::new();
        for id in named {
            if names.iter().any(|(kept, _)| *kept == id) {
                continue;
            }
            let name = match &departed {
                Some((left, name)) if *left == id && !self.battlefield.contains_key(&id) => {
                    (self.objects.get(&id).is_none_or(|object| object.card_data.name != *name)).then(|| name.clone())
                }
                _ => self.name_unless_printed(id),
            };
            if let Some(name) = name {
                names.push((id, name));
            }
        }
        (!names.is_empty()).then(|| Arc::new(names))
    }

    /// `id`'s name now, where it is not its card's. A name is written by a row
    /// ([`EffectModification::writes_name`]: a copy, or a text-changing rename,
    /// which can reach a card off the battlefield, CR 612.9) or by a permanent's
    /// own state (the copy it entered as, a face-down status). While no row
    /// writes one, the copy it entered as names it, and anything else that is
    /// not face down has its card's: a lookup, where a walk would be a pass over
    /// the board for each copy entering. Otherwise read as the dispatch audit
    /// reads, off the memo or inside the bracket that puts the memo, the
    /// diagnostics and the trace back: naming is not engine work.
    ///
    /// [`EffectModification::writes_name`]: crate::engine::layers::types::EffectModification::writes_name
    fn name_unless_printed(&mut self, id: ObjectId) -> Option<String> {
        let permanent = self.battlefield.get(&id);
        if !self.continuous_effects.summary().any_name_writing_row && !permanent.is_some_and(|p| p.face_down) {
            let name = permanent.and_then(|p| p.entered_as.copy.as_ref()).map(|copy| copy.name.clone())?;
            return (self.objects.get(&id)?.card_data.name != name).then_some(name);
        }
        let name = match self.layer_memo.get(id, self.layer_epoch()) {
            Some(frame) => frame.name.clone(),
            None => {
                self.unobserved(|| compute_characteristics(self, id).map(|chars| chars.name.clone()))?
            }
        };
        (self.objects.get(&id)?.card_data.name != name).then_some(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(r: Record) -> String {
        r.body
    }

    #[test]
    fn a_record_separates_fields_and_nests_containers() {
        let mut r = Record::new(RecordKind::Game);
        r.field_u64("n", 3).field_str("s", "a\"b\\c\n");
        r.key("list").begin_array().u64(1).str("x").end();
        r.key("obj").begin_object().field_bool("b", true).key("inner").begin_array().end().end();
        r.field_opt_u64("none", None);
        assert_eq!(
            body(r),
            r#""kind":"game","n":3,"s":"a\"b\\c\n","list":[1,"x"],"obj":{"b":true,"inner":[]},"none":null"#
        );
    }

    /// The reader is the writer's inverse: every kind of record, written by
    /// its own writer on a board that reaches it, reads back to the line it
    /// came from.
    #[test]
    fn every_record_kind_reads_back_to_the_line_it_came_from() {
        use crate::engine::actions::ActionContext;
        use crate::engine::trace_records;
        use crate::test_support::{install_trace, put_in_graveyard, put_on_battlefield, setup_two_player_game, RecordingDecisionProvider};
        use crate::types::zones::{Zone, ZoneChangeAct};
        use crate::decision::question::{DecisionContext, DecisionKind, DecisionOption};
        use crate::decision::provider::PriorityAction;

        let mut game = setup_two_player_game();
        put_on_battlefield(&mut game, crate::cards::printings::soul_warden(), 0);
        let bears = put_in_graveyard(&mut game, crate::cards::printings::grizzly_bears(), 0);
        let trace = install_trace(&mut game, "a \"quoted\" label");
        // A walk the memo cannot serve writes a `layer_walk`.
        game.bump_layer_epoch();
        let dp = RecordingDecisionProvider::picking(0);
        // The entry's `batch`, `pipeline`, `event` and `batch_end`, and Soul
        // Warden's `trigger`; then its `pending` as it is put on the stack.
        game.change_zone(bears, Zone::Battlefield, ZoneChangeAct::Put, &ActionContext::new(&dp)).unwrap();
        game.place_pending_triggers(&dp).unwrap();
        let ctx = DecisionContext::new(DecisionKind::ChoosePriorityAction);
        game.trace(|| trace_records::decision("pick_n", 0, &ctx, &[DecisionOption::Action(PriorityAction::Pass)]));
        game.trace(|| trace_records::priority_rejected(0, &PriorityAction::CastSpell(bears), "a reason\nover two lines", 1));
        let _fork = game.clone();
        game.trace_objects();

        let mut kinds = std::collections::HashSet::new();
        for line in trace.lines() {
            let record = TraceRecord::read(&line).unwrap_or_else(|why| panic!("{why}: {line}"));
            assert_eq!(record.line(), line);
            kinds.insert(record.kind);
        }
        let unwritten: Vec<RecordKind> = RecordKind::ALL.into_iter().filter(|kind| !kinds.contains(kind)).collect();
        assert!(unwritten.is_empty(), "no {unwritten:?} record was written");

        let negative = r#"{"seq":1,"branch":0,"kind":"layer_walk","power":-2,"toughness":null}"#;
        let record = TraceRecord::read(negative).unwrap();
        assert_eq!((record.get("power").and_then(FieldValue::as_i64), record.line().as_str()), (Some(-2), negative));
        assert!(TraceRecord::read(r#"{"seq":1,"branch":0,"kind":"layer_walk"} "#).is_err(), "a byte after the record");
        assert!(TraceRecord::read(r#"{"branch":0,"seq":1,"kind":"game"}"#).is_err(), "the sink writes `seq` first");
    }

    #[test]
    fn tidy_ids_rewrites_only_well_formed_ids() {
        assert_eq!(tidy_ids("Object(ObjectId(17)) ObjectId(x) ObjectId(3"), "Object(#17) ObjectId(x) ObjectId(3");
    }

    /// A copy's name is read for its record without a walk counted, a frame
    /// left in the memo or a line written to the trace, as the audit reads.
    #[test]
    fn a_copys_name_is_kept_without_a_trace_of_the_read() {
        use crate::engine::actions::ActionContext;
        use crate::test_support::{
            install_trace, put_in_graveyard, put_on_battlefield, setup_two_player_game, RecordingDecisionProvider,
        };
        use crate::types::zones::{Zone, ZoneChangeAct};

        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, crate::cards::printings::grizzly_bears(), 0);
        let clone = put_in_graveyard(&mut game, crate::cards::printings::clone(), 0);
        let dp = RecordingDecisionProvider::picking(0);
        game.change_zone(clone, Zone::Battlefield, ZoneChangeAct::Put, &ActionContext::new(&dp)).unwrap();
        let trace = install_trace(&mut game, "names");
        game.bump_layer_epoch();
        let (diagnostics, lines) = (format!("{:?}", game.diagnostics), trace.lines().len());

        let names = game.names_as_announced(&GameEvent::Tapped { object: game.object_ref(clone).unwrap() }, &EventCause::Harness);
        assert_eq!(names.as_deref(), Some(&vec![(clone, "Grizzly Bears".to_string())]));
        assert_eq!(game.names_as_announced(&GameEvent::Tapped { object: game.object_ref(bears).unwrap() }, &EventCause::Harness), None);
        assert_eq!(format!("{:?}", game.diagnostics), diagnostics);
        assert!(game.layer_memo.get(clone, game.layer_epoch()).is_none(), "the walk's frame stayed in the memo");
        assert_eq!(trace.lines().len(), lines);
    }

    /// A row that writes a name can reach a card off the battlefield, as a
    /// name sticker does (CR 612.9); a copy row stands in for one here.
    #[test]
    fn a_row_that_writes_a_name_reaches_a_card_off_the_battlefield() {
        use crate::engine::layers::types::{EffectModification, Layer};
        use crate::test_support::{put_in_library, put_on_battlefield, continuous_effect_on, setup_two_player_game};
        use crate::cards::printings::forest;

        let mut game = setup_two_player_game();
        let bears = put_on_battlefield(&mut game, crate::cards::printings::grizzly_bears(), 0);
        let card = put_in_library(&mut game, forest(), 0);
        let values = crate::engine::layers::copy::copiable_values(&game, bears).unwrap();
        let timestamp = game.allocate_timestamp();
        let row = continuous_effect_on(card, Layer::Layer1Copy, timestamp, EffectModification::CopyFrom(Arc::new(values)));
        game.continuous_effects.add(row);

        let names = game.names_as_announced(&GameEvent::CardDrawn { player_id: 0, card: game.object_ref(card).unwrap() }, &EventCause::Harness);
        assert_eq!(names.as_deref(), Some(&vec![(card, "Grizzly Bears".to_string())]));
    }
}
