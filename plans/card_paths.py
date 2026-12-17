"""
card_paths - one page that follows cards through the engine, call by call.

Not a gate: it needs `cargo` and `rust-analyzer` (`scip_index.py`), and what it
shows is for a person to read. `check_card_paths.py` is its gate.

    python plans/card_paths.py                     # every board in plans/card-paths
    python plans/card_paths.py BOARD.scenario ...  # these boards instead

It plays each board in the engine, writes down every function called, and draws
one self-contained page, `mtgsim/target/card-paths/cards.html`.

**How the calls are recorded.** The engine holds no logger. This script copies
the crate into a build folder git ignores, writes one statement after the
opening brace of every function in the copy, on the same line so every line
number holds, and builds `card-paths/recorder.rs` against the copy. What it
cannot see: a `const fn`, which cannot call a logger; a function a macro
writes; and the standard library. A call made by a closure or a lazy iterator
is under the function that was running when it ran, which is not always the one
that wrote it.

**The same game.** The recorder is also built against the engine as it is, and
plays each board there. The two must write the same events, answers and trace,
or the run fails.

**How the values are joined.** The recorder plays the board once with nothing
watching and once with the engine's trace on. The untraced calls are found, in
order, inside the traced ones; what is left over is the trace's own work. The
trace numbers its records and writes each through `TraceSink::write`, so the
k-th call of it is record k, and its place among the untraced calls is where
the record belongs. If one untraced call is not found, the run fails.

**The words.** `card-paths/<board>.toml` tells one board's walk in steps, and
`card-paths/named-functions.toml` names functions in plain words for every
board. A step is tied to a function: it begins at the first call of it after
the step before, outside that step's own call, and runs to where the next step
begins. A board with no `.toml` is one step.
"""

import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import scip_index  # noqa: E402
from rust_source import code_only, doc_lines_above, functions, test_files, test_items  # noqa: E402
from scip_index import ASSOCIATED_FUNCTION, FUNCTION, METHOD, ROOT, TRAIT_METHOD  # noqa: E402

CRATE = ROOT / "mtgsim"
SRC = CRATE / "src"
WORDS = Path(__file__).resolve().parent / "card-paths"
PAGE = Path(__file__).resolve().with_suffix(".html")
#: Everything this script makes: a build folder git ignores.
OUT = CRATE / "target" / "card-paths"
#: The call the recorder makes to play a board, once for each time it plays it.
PLAYED = "GameState::run_priority_loop"
#: The trace's one writer: its k-th call writes the trace's k-th line.
WRITES_A_RECORD = "TraceSink::write"
#: How many times the recorder plays a board, and which of them the page shows.
PLAYS, UNWATCHED, TRACED = 3, 1, 2

LOGGER = '''use std::cell::RefCell;
use std::fs::File;
use std::io::{BufWriter, Write};

struct Log { depth: usize, out: Option<BufWriter<File>> }

thread_local! {
    static LOG: RefCell<Log> = RefCell::new(Log {
        depth: 0,
        out: std::env::var("CALLS_OUT").ok().map(|path| BufWriter::new(File::create(path).expect("the call log"))),
    });
}

pub struct Call;

/// One line: how deep the call is, where the function is, and its name.
pub fn enter(function: &'static str) -> Call {
    let _ = LOG.try_with(|log| {
        let mut log = log.borrow_mut();
        let depth = log.depth;
        log.depth += 1;
        if let Some(out) = log.out.as_mut() { writeln!(out, "{depth}\\t{function}").expect("the call log"); }
    });
    Call
}

impl Drop for Call {
    fn drop(&mut self) { let _ = LOG.try_with(|log| log.borrow_mut().depth -= 1); }
}
'''

#: Debug assertions off, so the calls are those of the engine as it ships and
#: not of the audits a debug build runs beside it.
RECORDER_MANIFEST = '''[package]
name = "recorder"
version = "0.0.0"
edition = "2024"

[dependencies]
mtgsim = {{ path = "{crate}" }}

[profile.dev]
debug-assertions = false
opt-level = 1

[workspace]
'''


def fail(why: str):
    raise SystemExit(f"card_paths: {why}")


def qualified(f) -> str:
    return f"{f.owner}::{f.name}" if f.owner else f.name


def write_if_changed(path: Path, text: str) -> None:
    """So that cargo builds again only what changed."""
    if not path.exists() or path.read_text(encoding="utf-8") != text:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8", newline="\n")


class Source:
    """The engine's functions, test code left out: where each is, and its text."""

    def __init__(self):
        paths = sorted(SRC.rglob("*.rs"))
        tests = test_files(paths, SRC)
        self.text, self.lines, self.functions, self.at = {}, {}, {}, {}
        for path in paths:
            rel = path.relative_to(SRC).as_posix()
            self.text[rel] = path.read_text(encoding="utf-8")
            if rel in tests:
                continue
            self.lines[rel] = self.text[rel].splitlines()
            test_spans = test_items(code_only(self.text[rel]).replace("->", "  ").replace("=>", "  "))
            self.functions[rel] = [f for f in functions(path, SRC)
                                   if not f.is_test and not any(a <= f.starts_at < b for a, b in test_spans)]
            self.at.update({(rel, f.line): f for f in self.functions[rel]})

    def logged_text(self, rel: str) -> str:
        """The file with a call to the logger at the top of every function."""
        text = self.text[rel]
        if rel.startswith("bin/") or rel not in self.functions:
            return text
        for f in sorted(self.functions[rel], key=lambda f: -f.opens_at):
            if not f.is_const:
                call = f' let _call = crate::call_log::enter("{rel}:{f.line}\\t{qualified(f)}");'
                text = text[:f.opens_at + 1] + call + text[f.opens_at + 1:]
        return text

    def innermost(self, rel: str, line: int):
        """The function whose body holds `line`, the innermost of them."""
        around = [f for f in self.functions.get(rel, ()) if f.line <= line <= f.last_line]
        return max(around, key=lambda f: f.line, default=None)


def named(name: str, source: Source):
    """The one function a words file names, `GameState::cast_spell` or
    `engine/sba.rs check`; None, or every one of them, where it is not one."""
    file, _, function = name.rpartition(" ")
    found = [f for rel, all_in in source.functions.items() if not file or rel == file
             for f in all_in if qualified(f) == function]
    return found[0] if len(found) == 1 else found or None


def build(source: Source) -> dict:
    """The recorder built against the engine and against the logged copy."""
    copy = OUT / "logged-engine"
    for name in ("Cargo.toml", "Cargo.lock", "stamp_commit.rs"):
        write_if_changed(copy / name, (CRATE / name).read_text(encoding="utf-8"))
    for rel in source.text:
        text = source.logged_text(rel)
        if rel == "lib.rs":
            text = text.replace("pub mod types;", "pub mod call_log; pub mod types;", 1)
        write_if_changed(copy / "src" / rel, text)
    write_if_changed(copy / "src" / "call_log.rs", LOGGER)
    for path in (copy / "src").rglob("*.rs"):
        rel = path.relative_to(copy / "src").as_posix()
        if rel not in source.text and rel != "call_log.rs":
            path.unlink()
    programs = {}
    for which, crate in (("engine", CRATE), ("logged", copy)):
        folder = OUT / f"recorder-{which}"
        write_if_changed(folder / "Cargo.toml", RECORDER_MANIFEST.format(crate=crate.as_posix()))
        write_if_changed(folder / "src" / "main.rs", (WORDS / "recorder.rs").read_text(encoding="utf-8"))
        print(f"card_paths: building the recorder against the {which} crate", file=sys.stderr)
        done = subprocess.run(["cargo", "build", "--quiet"], cwd=folder, capture_output=True, text=True, encoding="utf-8")
        if done.returncode:
            fail(f"the recorder does not build against the {which} crate:\n{done.stderr[-4000:]}")
        programs[which] = next(p for p in (folder / "target" / "debug").glob("recorder*") if p.suffix in ("", ".exe"))
    return programs


class Recording:
    """One board played: every call of the unwatched play, as (depth, file,
    line), and each trace record with its place among them."""

    def __init__(self, board: Path, programs: dict):
        self.board = board
        wrote = {}
        for which, program in programs.items():
            folder = OUT / "recorded" / board.stem / which
            shutil.rmtree(folder, ignore_errors=True)
            folder.mkdir(parents=True)
            env = {**os.environ, "CALLS_OUT": str(folder / "calls.txt")}
            done = subprocess.run([str(program), str(board), str(folder)], env=env, capture_output=True, text=True, encoding="utf-8")
            if done.returncode:
                fail(f"{board.name}: {done.stderr.strip()}")
            wrote[which] = {name: (folder / name).read_text(encoding="utf-8") for name in ("game.txt", "trace.jsonl")}
            self.folder = folder
        for name, text in wrote["engine"].items():
            if text != wrote["logged"][name]:
                fail(f"{board.name}: the logged copy played another game: {name} differs under {self.folder.parent}")
        self.game = wrote["engine"]["game.txt"].splitlines()
        self.trace = [json.loads(line) for line in wrote["engine"]["trace.jsonl"].splitlines()]
        self.join()

    def join(self) -> None:
        rows = []
        with open(self.folder / "calls.txt", encoding="utf-8") as calls:
            for row in calls:
                depth, at, name = row.rstrip("\n").split("\t")
                file, line = at.rsplit(":", 1)
                rows.append((int(depth), file, int(line), name))
        starts = [i for i, row in enumerate(rows) if row[3] == PLAYED]
        if len(starts) != PLAYS:
            fail(f"{self.board.name}: {len(starts)} calls of {PLAYED}, not one for each of the {PLAYS} plays")

        def play(which):
            start = starts[which]
            end = next((i for i in range(start + 1, len(rows)) if rows[i][0] <= rows[start][0]), len(rows))
            return rows[start:end]

        unwatched, traced = play(UNWATCHED), play(TRACED)
        base = unwatched[0][0]
        written_before = sum(row[3] == WRITES_A_RECORD for row in rows[:starts[TRACED]])
        records = iter(self.trace[written_before:])
        self.calls = [(depth - base, file, line) for depth, file, line, _ in unwatched]
        #: (the call the record comes just before, how deep it is, the record)
        self.records, found, at = [], 0, 0
        while at < len(traced):
            if found < len(unwatched) and traced[at] == unwatched[found]:
                found, at = found + 1, at + 1
                continue
            # A call the unwatched play did not make, and everything below it: the trace's own.
            depth = traced[at][0]
            while True:
                if traced[at][3] == WRITES_A_RECORD:
                    self.records.append((found, depth - base, next(records)))
                at += 1
                if at == len(traced) or traced[at][0] <= depth:
                    break
        if found != len(unwatched):
            fail(f"{self.board.name}: {unwatched[found][3]}, call {found} of the unwatched play, is not in the traced one")
        self.names = {r["id"]: r["name"] for r in self.trace if r["kind"] == "object"}

    def end(self, i: int) -> int:
        """The first call after everything below call `i`."""
        depth = self.calls[i][0]
        return next((j for j in range(i + 1, len(self.calls)) if self.calls[j][0] <= depth), len(self.calls))

    def parent(self, at: int, depth: int) -> int:
        return next(i for i in range(at - 1, -1, -1) if self.calls[i][0] == depth - 1)

    # --- What a record says, in words ----------------------------------------

    def name(self, raw) -> str:
        """An object's name, with its number where two objects share the name."""
        name = self.names.get(int(raw), f"#{raw}")
        return name if sum(n == name for n in self.names.values()) < 2 else f"{name} #{raw}"

    def plain(self, text: str) -> str:
        """Engine text with each object's number read as its name."""
        def read(m):
            if m[1] is None:
                return self.name(m[2])
            # `Lightning Bolt (#1)`: the name is written already.
            return self.name(m[1]).removeprefix(self.names.get(int(m[1]), ""))

        return re.sub(r" \(#(\d+)\)|#(\d+)", read, re.sub(r", AbilityId \{[^}]*\}", "", text))

    def option(self, text: str) -> str:
        if text == "Pass":
            return "pass"
        if re.fullmatch(r"P\d+", text):
            return f"player {text[1:]}"
        for wraps, says in (("CastSpell", "cast "), ("PlayLand", "play "), ("ActivateAbility", "activate ")):
            if text.startswith(wraps + "("):
                return says + self.plain(text)[len(wraps) + 1:-1]
        return self.plain(text)

    def said(self, r: dict) -> dict:
        """A record for the page: its kind, and what it says."""
        kind = r["kind"]
        if kind == "decision":
            offered = [self.option(o) for o in r["options"]]
            answer = r["answer"]
            if r["prompt"] in ("pick_n", "choose_ordering"):
                chose = [offered[i] for i in answer]
            elif r["prompt"] == "allocate":
                chose = [f"{amount} to {offered[i]}" for i, amount in enumerate(answer)]
            else:
                offered, chose = [f"a number from {r['min']} to {r['max']}"], [str(answer)]
            return {"kind": kind, "who": r["player"], "question": r["choice"], "offered": offered,
                    "chose": chose or ["none of them"], "again": r["rejection_reason"] or ""}
        if kind == "event":
            text = self.plain(r["text"])
        elif kind == "batch":
            text = "; ".join(self.plain(m["action"]) for m in r["members"] if m["action"])
        elif kind == "batch_end":
            text = "; ".join(self.plain(m["performed"]) if m["performed"] else "nothing" for m in r["members"])
        elif kind == "pipeline":
            stopped = [f"{self.name(p['source'])} says it can't happen" for p in r["prohibited"]]
            applies = [self.name(c["source"]) for c in r["candidates"]]
            chosen = [f"applied: {self.plain(r['rewrite'])}"] if r["rewrite"] else []
            text = "; ".join(stopped + ([f"could apply: {', '.join(applies)}"] if applies else []) + chosen) or "nothing"
        elif kind == "layer_walk":
            size = f"{r['power']}/{r['toughness']} " if r["power"] is not None else ""
            text = f"{self.name(r['object'])} is a {size}{' '.join(r['types'])} player {r['controller']} controls"
        elif kind == "trigger":
            text = f"{self.name(r['source'])}: " + ("yes" if r["matched"] else f"no, {r['refused_by']}")
        elif kind == "pending":
            text = self.name(r["source"]) + (f", not put on the stack: {r['refused_by']}" if r["refused_by"] else
                                             ", put on the stack" + (f" targeting {', '.join(map(self.plain, r['targets']))}" if r["targets"] else ""))
        elif kind == "priority_rejected":
            text = f"player {r['player']}: {self.plain(r['action'])}, refused: {self.plain(r['error'])}"
        else:
            text = json.dumps({k: v for k, v in r.items() if k not in ("seq", "branch", "kind")})
        return {"kind": kind, "text": text}


def steps_of(recording: Recording, source: Source) -> tuple:
    """(title, the board in words, the steps as {title, says, start})."""
    words = recording.board.with_suffix(".toml")
    if not words.exists():
        return recording.board.stem, "", [{"title": "The whole game", "says": "", "start": 0}]
    told = tomllib.loads(words.read_text(encoding="utf-8"))
    steps, search_from = [], 0
    for step in told["step"]:
        f = named(step["at"], source)
        if f is None or isinstance(f, list):
            fail(f"{words.name}: `{step['at']}` names {'no function' if f is None else 'more than one function'}")
        start = next((i for i in range(search_from, len(recording.calls))
                      if recording.calls[i][1:] == (f.path, f.line)), None)
        if start is None:
            fail(f"{words.name}: \"{step['title']}\" begins at {step['at']}, which is not called after the step before")
        steps.append({"title": step["title"], "says": flowed(step["says"]), "start": start})
        search_from = recording.end(start)
    return told["title"], flowed(told["board"]), steps


def flowed(text: str) -> str:
    return " ".join(text.split())


def signature(f, lines: list) -> str:
    """The declaration up to its body, as written."""
    text = "\n".join(lines[f.line - 1:f.last_line])
    code = code_only(text)
    depth = 0
    for i, c in enumerate(code):
        depth += (c in "([") - (c in ")]")
        if c == "{" and depth == 0:
            text = text[:i].rstrip()
            break
    first, *rest = text.split("\n")
    indent = len(first) - len(first.lstrip())
    return "\n".join([first.strip()] + [line[indent:] for line in rest])


def callers(source: Source) -> dict:
    """For each function, (file, line), the functions whose bodies name it, as
    rust-analyzer resolves the names, and how many times each does."""
    documents = scip_index.read("mtgsim")
    declared = {}
    for d in documents:
        rel = d["path"].removeprefix("src/")
        for line, symbol, is_definition in d["occurrences"]:
            if is_definition and (rel, line) in source.at:
                info = d["symbols"].get(symbol)
                if info and info.kind in (FUNCTION, METHOD, TRAIT_METHOD, ASSOCIATED_FUNCTION):
                    declared[symbol] = (rel, line)
    found = defaultdict(Counter)
    for d in documents:
        rel = d["path"].removeprefix("src/")
        if rel not in source.functions:
            continue
        for line, symbol, is_definition in d["occurrences"]:
            if not is_definition and symbol in declared:
                caller = source.innermost(rel, line)
                if caller is not None:
                    found[declared[symbol]][(rel, caller.line)] += 1
    return found


def folder_of(rel: str) -> str:
    """`engine/layers` for a file of the engine's own folders, `engine` for a
    file beside them, and the top folder everywhere else."""
    parts = rel.split("/")
    return "/".join(parts[:2]) if parts[0] == "engine" and len(parts) > 2 else parts[0]


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, encoding="utf-8").stdout.strip()


def page_data(recordings: list, source: Source) -> dict:
    in_words = {}
    for name, told in tomllib.loads((WORDS / "named-functions.toml").read_text(encoding="utf-8")).items():
        f = named(name, source)
        if f is None or isinstance(f, list):
            fail(f"named-functions.toml: `{name}` names {'no function' if f is None else 'more than one function'}")
        in_words[(f.path, f.line)] = (told["title"], flowed(told["says"]))
    called = sorted({call[1:] for r in recordings for call in r.calls})
    number = {at: i for i, at in enumerate(called)}
    who_calls = callers(source)
    quoted = 0
    out = []
    for at in called:
        rel, line = at
        f, lines = source.at[at], source.lines[rel]
        doc = doc_lines_above(lines, line)
        # The repository holds no rules text, so the page adds no second copy of a line that quotes some.
        kept = [text for text in doc if not text.lstrip().startswith(">")]
        quoted += len(doc) - len(kept)
        title, says = in_words.get(at, ("", ""))
        out.append({"name": qualified(f), "at": f"{rel}:{line}", "folder": folder_of(rel), "signature": signature(f, lines),
                    "doc": "\n".join(kept), "title": title, "says": says,
                    "callers": [[number.get(caller, -1), f"{caller[0]}:{caller[1]}", qualified(source.at[caller]), n]
                                for caller, n in sorted(who_calls[at].items(), key=lambda c: (-c[1], c[0]))]})
    cards = []
    for r in recordings:
        title, board, steps = steps_of(r, source)
        cards.append({
            "title": title, "board": board, "scenario": r.board.read_text(encoding="utf-8"), "steps": steps,
            "calls": [x for depth, *at in r.calls for x in (depth, number[tuple(at)])],
            "records": [[at, r.parent(at, depth), r.said(record)] for at, depth, record in r.records],
        })
    remote = re.sub(r"\.git$", "", git("remote", "get-url", "origin"))
    changed = git("status", "--porcelain", "--", "mtgsim/src")
    return {
        # The commit that last changed the engine: its lines are the ones shown, and it is on GitHub once merged.
        "commit": git("log", "-1", "--format=%H", "--", "mtgsim/src"), "changed": bool(changed),
        "date": git("log", "-1", "--format=%cs", "--", "mtgsim/src"),
        "source": remote if remote.startswith("https://github.com/") else "",
        "const_functions": sum(f.is_const for rel in source.functions for f in source.functions[rel]),
        "quoted_lines_left_out": quoted, "functions": out, "cards": cards,
    }


def main() -> int:
    boards = [Path(a).resolve() for a in sys.argv[1:]]
    if any(not b.is_file() for b in boards):
        print(__doc__.split("\n\n")[2], file=sys.stderr)
        return 2
    boards = boards or sorted(WORDS.glob("*.scenario"))
    source = Source()
    programs = build(source)
    recordings = [Recording(board, programs) for board in boards]
    data = page_data(recordings, source)
    page = PAGE.read_text(encoding="utf-8").replace(
        "__DATA__", json.dumps(data, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/"))
    out = OUT / "cards.html"
    out.write_text(page, encoding="utf-8", newline="\n")
    print(f"{out.relative_to(ROOT).as_posix()}: {len(page.encode()) // 1024} KB, {len(data['functions'])} functions")
    for r, card in zip(recordings, data["cards"]):
        print(f"  {card['title']}: {len(r.calls):,} calls in {len(card['steps'])} steps, {len(r.records)} trace records joined; "
              f"the logged copy played the engine's game ({len(r.game)} events and answers, {len(r.trace)} trace lines)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
