"""
card_paths - one page that follows cards through the engine, call by call.

Not a gate: it needs `cargo` and `rust-analyzer` (`scip_index.py`), and what it
shows is for a person to read. `check_card_paths.py` is its gate.

    python plans/card_paths.py                     # every board in plans/card-paths
    python plans/card_paths.py --write             # the same, as the committed page
    python plans/card_paths.py BOARD.scenario ...  # these boards instead

It plays each board in the engine, writes down every function called, and draws
one self-contained page in `mtgsim/target/card-paths/`: `cards.html`, or a page
named for the first board given. The committed page is `card-paths/cards.html`,
so that reading it takes a browser and nothing else. It says which commit it
shows, and `--write` refreshes it when a unit of the name sweep lands, not with
every change: each version is about 400 KB of history.

A board is a scenario file, or the decision log of a game played from one,
which the dev GUI saves. It is played from where it stands until the stack is
empty and every player passes, with no seat acting on its own. What is cast is
what the scenario's `then:` lines cast. A question they do not answer is
answered by `BOARD.answers`, in a decision log's words, and one nothing answers
stops the run with the line to write. Where no line has anyone act, every
player passes, and the run prints what the first of them could have done.

**How the calls are recorded.** The engine holds no logger. This script copies
the crate into a build folder git ignores, wraps every function's body in the
copy, on the same lines so every line number holds, and builds
`card-paths/recorder.rs` against the copy. `card-paths/call_log.rs` writes down
each call: what it was given, what it gave back, and the line that made it.
What it cannot see: a `const fn`, which cannot call a logger; a function a
macro writes; the standard library; and a value whose type has no `Debug`. A
call made by a closure or a lazy iterator is under the function that was
running when it ran, and the line that made it says which function wrote it.

**The same game.** The recorder is also built against the engine as it is, and
plays each board there. The two must write the same events, answers and trace,
or the run fails.

**How the values are joined.** The recorder plays the board once with nothing
watching and once with the engine's trace on. The untraced calls are found, in
order, inside the traced ones; what is left over is the trace's own work. The
trace numbers its records and writes each through `TraceSink::write`, so the
k-th call of it is record k, and its place among the untraced calls is where
the record belongs. If one untraced call is not found, the run fails. A record
leads to the call it was written for, the one that asked the question or made
the thing happen: the nearest call above it of a function declared outside the
trace's own file.

**The words.** `card-paths/<board>.toml` tells one board's walk in steps, and
`card-paths/named-functions.toml` names functions in plain words for every
board. A step is tied to a function: it begins at the first call of it after
the step before, outside that step's own call, and runs to where the next step
begins. A board with no `.toml` gets a step for each spell cast, land played,
ability activated and object resolved, found in the calls. A board whose walk
is also written by hand in `engine-map.md` names that section, and every
function the section names must be called here or be listed with the reason.

**The decision/ tab.** One question of one walk followed call by call, which
`card-paths/decision.toml` names, and then every question the engine can ask.
What puts a question together, what asks for it and how it can be answered are
read out of the code's names and calls, so no list of questions is kept.

**The map.** Beside the steps, on `code_map.py`'s pictures of the folders, with
the calls between their files in place of the names and without the files the
card never calls into. It follows the step, or the call in it, that is open.
An arrow's color says whose code makes the calls, for `COLORED_FOLDERS`.
"""

import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from collections import Counter, defaultdict, namedtuple
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import code_map  # noqa: E402
import scip_index  # noqa: E402
from check_engine_map import MAP as ENGINE_MAP, NAMED as NAMED_BY_HAND  # noqa: E402
from rust_source import (  # noqa: E402
    TYPE_NAME, _closing, aliases, code_only, doc_lines_above, functions, holders, owned_types, parameter_names, return_type,
    test_files, test_items, type_declarations)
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
#: What writes an answer into the decision log, and what notes one the engine gave without asking.
LOGS_AN_ANSWER, NOTES_AN_ANSWER = "GameState::log_decision", "GameState::note_unasked"
#: An action the engine reverses takes its notes back: every one made since the mark before the action.
MARKS_THE_NOTES, TAKES_NOTES_BACK = "GameState::unasked_mark", "GameState::take_back_unasked"
#: How many times the recorder plays a board, and which of them the page shows.
PLAYS, UNWATCHED, TRACED = 3, 1, 2

#: Where a board's steps are found when nobody has written them: what one round
#: of priority calls to do a thing, the step's title, and the call inside it
#: whose argument is the object the title names.
PRIORITY_ROUND, CHECKS = "GameState::run_priority_round", "GameState::perform_sba_and_triggers"
#: The folders whose calls the map draws in a color of their own, in the palette's order. Three, since no four of its
#: colors stay apart when any two arrows may run side by side; these make nearly every call from one folder to another.
COLORED_FOLDERS = ("engine", "state", "oracle")
BETWEEN = "The checks, then who wants to act"
DOES = {
    "GameState::cast_spell": ("{} is cast", "GameState::cast_spell", "card_id"),
    "GameState::play_land": ("{} is played", "GameState::play_land", "card_id"),
    "GameState::activate_ability": ("An ability of {} is activated", "GameState::activate_ability", "source_id"),

    "GameState::resolve_top_of_stack": ("{} resolves", "GameState::take_stack_entry", "id"),
}

#: One line of the call log. `came_from` is the file and line that made the
#: call, None where the standard library did; `given` is each argument that can
#: be printed, by its name; `gave` is what came back, None where that can't be.
Call = namedtuple("Call", "depth file line name came_from given gave")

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
        """The file with every function logging its call and what it gives
        back. `#[track_caller]` is how Rust tells a function the line that
        called it."""
        text = self.text[rel]
        if rel.startswith("bin/") or rel not in self.functions:
            return text
        code = code_only(text)
        added = []  # (where, its place among what is added there, the text)
        for f in self.functions[rel]:
            if f.is_const:
                continue
            line_starts = text.rfind("\n", 0, f.starts_at) + 1
            before_fn = re.search(r"(pub(\([^)]*\))?\s+)?((async|unsafe)\s+)*$", text[line_starts:f.starts_at])
            added.append((line_starts + before_fn.start(), 0, "#[track_caller] "))
            given = ", ".join(f'("{name}", crate::shown!({name}))' for name in parameter_names(f, code))
            top = (f' let _call = crate::call_log::enter("{rel}:{f.line}\\t{qualified(f)}", '
                   f'std::panic::Location::caller(), &[{given}]);')
            gives = return_type(f, code)
            # `impl Iterator` can't be the type of a local, and has no value to print.
            if gives and gives != "!" and "impl " not in gives:
                top += f" let _gave: {gives} = crate::call_log::run(move || -> {gives} {{"
                added.append((f.closes_at, 1, " }); _call.gave(crate::shown!(_gave)); _gave "))
            added.append((f.opens_at + 1, 0, top))
        for where, _, more in sorted(added, reverse=True):
            text = text[:where] + more + text[where:]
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
    write_if_changed(copy / "src" / "call_log.rs", (WORDS / "call_log.rs").read_text(encoding="utf-8"))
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


#: A printed set or map of plain words: `{Blue, Green}`, `{Red: 1, Green: 2}`.
#: A struct's fields have a space inside the braces.
UNORDERED = re.compile(r"\{(\w+(?:: \w+)?(?:, \w+(?:: \w+)?)+)\}")


def in_the_engine(called_from: str):
    """The (file, line) of the engine's own code a call was made on, None for
    a line of the standard library or the recorder."""
    _, ours, at = called_from.replace("\\", "/").partition("/logged-engine/src/")
    file, _, line = at.rpartition(":")
    return (file, int(line)) if ours else None


class Recording:
    """One board played: every `Call` of the unwatched play, and each trace
    record with its place among them."""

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
            if which == "engine" and done.stderr.strip():
                print(f"{board.name}: {done.stderr.strip()}", file=sys.stderr)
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
            for written in calls:
                first, at, rest, *given = written.rstrip("\n").split("\t")
                if first == "gave":
                    rows[int(at)] = rows[int(at)]._replace(gave=rest)
                    continue
                file, line = at.rsplit(":", 1)
                name, called_from, *given = rest, *given
                rows.append(Call(int(first), file, int(line), name, in_the_engine(called_from),
                                 dict(value.split("=", 1) for value in given), None))
        starts = [i for i, row in enumerate(rows) if row.name == PLAYED]
        if len(starts) != PLAYS:
            fail(f"{self.board.name}: {len(starts)} calls of {PLAYED}, not one for each of the {PLAYS} plays")

        def play(which):
            start = starts[which]
            end = next((i for i in range(start + 1, len(rows)) if rows[i].depth <= rows[start].depth), len(rows))
            return rows[start:end]

        unwatched, traced = play(UNWATCHED), play(TRACED)
        base = unwatched[0].depth
        written_before = sum(row.name == WRITES_A_RECORD for row in rows[:starts[TRACED]])
        records = iter(self.trace[written_before:])
        self.calls = [call._replace(depth=call.depth - base) for call in unwatched]
        #: (the call the record comes just before, how deep it is, the record)
        self.records, found, at = [], 0, 0
        while at < len(traced):
            # The same call: as deep, and of the same function. What it was given may hold an address or a count.
            if found < len(unwatched) and traced[at][:4] == unwatched[found][:4]:
                found, at = found + 1, at + 1
                continue
            # A call the unwatched play did not make, and everything below it: the trace's own.
            depth = traced[at].depth
            while True:
                if traced[at].name == WRITES_A_RECORD:
                    self.records.append((found, depth - base, next(records)))
                at += 1
                if at == len(traced) or traced[at].depth <= depth:
                    break
        if found != len(unwatched):
            fail(f"{self.board.name}: {unwatched[found].name}, call {found} of the unwatched play, is not in the traced one")
        self.names = {r["id"]: r["name"] for r in self.trace if r["kind"] == "object"}

    def end(self, i: int) -> int:
        """The first call after everything below call `i`."""
        depth = self.calls[i].depth
        return next((j for j in range(i + 1, len(self.calls)) if self.calls[j].depth <= depth), len(self.calls))

    def parent(self, at: int, depth: int) -> int:
        return next(i for i in range(at - 1, -1, -1) if self.calls[i].depth == depth - 1)

    def recorded_for(self, at: int, depth: int, trace_file: str) -> int:
        """The call a record was written for: the nearest one above it of a
        function declared outside the trace's own file. What is declared there
        writes a record down for whoever called it."""
        i = self.parent(at, depth)
        while self.calls[i].file == trace_file and self.calls[i].depth:
            i = self.parent(i, self.calls[i].depth)
        return i

    def value(self, text):
        """What a call was given or gave back, with each object's number
        beside its name; None for what can't be printed. An unordered set is
        put in order, since each run prints it in another."""
        if text is None:
            return None
        if text.startswith("GameState {"):
            return "the whole game"
        text = UNORDERED.sub(lambda m: "{" + ", ".join(sorted(m[1].split(", "))) + "}", text)
        return re.sub(r"ObjectId\((\d+)\)", lambda m: f"{self.names[int(m[1])]} #{m[1]}" if int(m[1]) in self.names else m[0], text)

    # --- What a record says, in words ----------------------------------------

    def name(self, raw) -> str:
        """An object's name, with its number where two objects share the name."""
        name = self.names.get(int(raw), f"#{raw}")
        return name if sum(n == name for n in self.names.values()) < 2 else f"{name} #{raw}"

    def plain(self, text: str) -> str:
        """Engine text with each object's number read as its name."""
        def read(m):
            if m["copy"]:
                return self.name(m["copy"])
            if m["named"] is None:
                return self.name(m["id"])
            # `Lightning Bolt (#1)`: the name is written already.
            return self.name(m["named"]).removeprefix(self.names.get(int(m["named"]), ""))

        # A copy is `Soul Warden (Spark Double, #1)`: what it is now, then its card.
        return re.sub(r" \(#(?P<named>\d+)\)|(?<=\()[^(),]+, #(?P<copy>\d+)(?=\))|#(?P<id>\d+)", read,
                      re.sub(r", AbilityId \{[^}]*\}", "", text))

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


def found_steps(recording: Recording) -> list:
    """The steps of a board nobody has written words for: one for each thing
    a priority round does, and one for the checks and passes between two."""
    steps, calls = [], recording.calls
    in_round = -1
    for i, call in enumerate(calls):
        if call.name == PRIORITY_ROUND:
            in_round = call.depth
        if call.depth != in_round + 1:
            continue
        if call.name in DOES:
            title, names_it, parameter = DOES[call.name]
            given = next((c.given for c in calls[i:recording.end(i)] if c.name == names_it), {})
            if parameter not in given:
                raise SystemExit(f"card_paths: no call of {names_it} with a `{parameter}` inside {call.name}, "
                                 "so a step has no object to name: correct DOES")
            about = re.sub(r"^ObjectId\((\d+)\)$", r"An ability (#\1)", recording.value(given[parameter]))
            refused = ", and the engine refuses it" * (call.gave or "").startswith("Err(")
            steps.append({"title": title.format(about) + refused, "says": "", "start": i})
        elif call.name == CHECKS and (not steps or steps[-1]["title"] != BETWEEN):
            steps.append({"title": BETWEEN, "says": "", "start": i})
    return steps or [{"title": "The whole game", "says": "", "start": 0}]


def steps_of(recording: Recording, source: Source) -> tuple:
    """(title, the board in words, the steps as {title, says, start})."""
    words = recording.board.with_suffix(".toml")
    if not words.exists():
        return recording.board.stem, "", found_steps(recording)
    told = tomllib.loads(words.read_text(encoding="utf-8"))
    steps, search_from = [], 0
    for step in told["step"]:
        f = told_function(step["at"], source, words.name)
        start = next((i for i in range(search_from, len(recording.calls)) if recording.calls[i][1:3] == f), None)
        if start is None:
            fail(f"{words.name}: \"{step['title']}\" begins at {step['at']}, which is not called after the step before")
        steps.append({"title": step["title"], "says": flowed(step["says"]), "start": start})
        search_from = recording.end(start)
    return told["title"], flowed(told["board"]), steps


def written_by_hand(recording: Recording, source: Source, number: dict):
    """How the recording compares with the walk of the same board in
    `engine-map.md`, where the board's words name one: the section, the
    functions it names that were called, and the ones that were not, each with
    the reason the words give."""
    words = recording.board.with_suffix(".toml")
    told = tomllib.loads(words.read_text(encoding="utf-8")) if words.exists() else {}
    if "by_hand" not in told:
        return None
    heading, named_there = section_by_hand(told, words.name, source)
    called, reached, missing = {call[1:3] for call in recording.calls}, [], []
    for found in named_there:
        run = [f for f in found if (f.path, f.line) in called]
        reason = told.get("by_hand_only", {}).get(qualified(found[0]))
        if run and reason:
            fail(f"{words.name}: by_hand_only lists {qualified(found[0])}, which the recording calls")
        if not run and not reason:
            fail(f"{recording.board.name}: the walk written by hand names {qualified(found[0])}, and no call of it was recorded")
        reached += [number[(f.path, f.line)] for f in run]
        if not run:
            missing.append([qualified(found[0]), reason])
    return {"section": heading, "reached": list(dict.fromkeys(reached)), "missing": missing}


def section_by_hand(told: dict, words: str, source: Source) -> tuple:
    """(heading, the functions it names) of the section of `engine-map.md` a
    board's words name. Each is a list, of every function the name fits."""
    sections = re.split(r"^#+ (.+)$", ENGINE_MAP.read_text(encoding="utf-8"), flags=re.M)
    anchors = [re.sub(r"[^\w\- ]", "", heading.lower()).replace(" ", "-") for heading in sections[1::2]]
    if told["by_hand"] not in anchors:
        fail(f"{words}: engine-map.md has no section `{told['by_hand']}`")
    at = anchors.index(told["by_hand"])
    names = dict.fromkeys((m[1], m[2]) for m in NAMED_BY_HAND.finditer(sections[2::2][at]))
    everywhere = [f for all_in in source.functions.values() for f in all_in]
    # A name may stand beside the line that calls it. One no function has is an enum's variant, named the same way.
    found = [[f for f in source.functions.get(rel, ()) if name in (f.name, qualified(f))]
             or [f for f in everywhere if name in (f.name, qualified(f))] for name, rel in names]
    found = [f for f in found if f]
    astray = set(told.get("by_hand_only", {})) - {qualified(f[0]) for f in found}
    if astray:
        fail(f"{words}: by_hand_only lists {', '.join(sorted(astray))}, which the section does not name")
    return sections[1::2][at], found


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



def kept_doc(lines: list, line: int) -> str:
    """The doc comment above `line`, less any line that quotes: the
    repository holds no rules text, so the page adds no second copy of some."""
    return "\n".join(text for text in doc_lines_above(lines, line) if not text.lstrip().startswith(">"))


class Types:
    """The structs and enums the functions belong to: for each, its name,
    where it is declared and its doc comment."""

    def __init__(self, source: Source):
        self.source, self.told, self.number = source, [], {}
        self.declared = defaultdict(list)
        for rel in source.functions:
            for t in type_declarations(rel, source.text[rel]):
                self.declared[t.name].append(t)

    def of(self, f) -> int:
        """The number of `f`'s type among `told`, -1 where it has none or two
        files declare the name and neither is `f`'s."""
        found = [t for t in self.declared[f.owner] if t.path == f.path] or self.declared[f.owner]
        if len(found) != 1:
            return -1
        t = found[0]
        if (t.path, t.line) not in self.number:
            self.number[(t.path, t.line)] = len(self.told)
            self.told.append({"name": t.name, "at": f"{t.path}:{t.line}", "doc": kept_doc(self.source.lines[t.path], t.line)})
        return self.number[(t.path, t.line)]


class HeldByTheGame:
    """The types a game is made of, its layer cache aside, and whether a
    function could change one."""

    def __init__(self, source: Source):
        by_type, alias_of = defaultdict(list), {}
        for rel in source.functions:
            for holder in holders(rel, source.text[rel]):
                by_type[holder.owner].append(holder)
            alias_of.update(aliases(source.text[rel]))
        self.declared = set(by_type)
        self.held = owned_types(by_type, "GameState", {"LayerMemo"}, alias_of) | {"Game"}

    def could_be_changed_by(self, f, lines: list) -> bool:
        """Whether `f` is handed something to write that is, or may be, part of
        a game. The compiler holds it to its signature, so one this is false of
        can fill a cache or add to a counter and no more. One it is true of may
        write a list of its own: the type doesn't say whose the list is."""
        told = signature(f, lines)
        for m in re.finditer(r"&(?:'\w+ )?mut ", told):
            depth, end = 0, m.end()
            while end < len(told) and (depth > 0 or told[end] not in ",)>"):
                depth += (told[end] in "<([") - (told[end] in ">)]")
                end += 1
            names = {f.owner} if told.startswith("self", m.end()) else set(TYPE_NAME.findall(told[m.end():end]))
            if names & self.held or not names & self.declared and "Formatter" not in names:
                return True
        return False


def sweep_unit(rel: str) -> list:
    """The unit of the name sweep that reads a file's names, and how far it
    is; empty once the sweep is over and its schedule gone."""
    if not code_map.sweep:
        return []
    unit = code_map.sweep.unit_of(f"mtgsim/src/{rel}")
    if unit is None:
        fail(f"no unit of the name sweep reads {rel}")
    title = re.sub(r" \(\d[^()]*PRs?\)$", "", code_map.sweep.UNITS[unit][0])
    return [unit, title, code_map.sweep.unit_states()[unit]]


def pictures(called: list) -> dict:
    """`code_map.py`'s pictures of the engine, for the calls to be drawn on:
    the top folders, and each folder that opens and holds a function called.
    `box_of` gives each picture the box every function of `called` is in."""
    the_map = code_map.Map(rebuild=False)
    tree = the_map.tree
    path_of = {rel: code_map.tree_path(f"mtgsim/src/{rel}") for rel, _ in called}
    opened = [()] + sorted(box for box in tree.under if box and tree.opens(box) and tree.drawn(box[:1]) == box[:1]
                           and any(path[:len(box)] == box for path in path_of.values()))
    views, box_of = {}, {}
    for box in opened:
        view, name = the_map.view(box), code_map.name_of(box)
        number = {b["id"]: i for i, b in enumerate(view["boxes"])}
        seen = {rel: tree.seen_as(path, box) for rel, path in path_of.items()}
        box_of[name] = [number.get(code_map.name_of(seen[rel]), -1) if seen[rel] else -1 for rel, _ in called]
        views[name] = {
            "boxes": [{"id": b["id"], "x": b["x"], "y": b["y"], "role": b["role"],
                       "folder": "rest" in b or the_map.boxes[b["id"]]["kind"] == "folder",
                       "holds": "" if "rest" in b else the_map.boxes[b["id"]]["sentence"]} for b in view["boxes"]],
            "arrows": [[a["from"], a["to"], a["places"]] for a in view["arrows"]],
        }
    return {"width": code_map.WIDTH, "box_w": code_map.BOX_W, "box_h": code_map.BOX_H, "views": views, "box_of": box_of,
            "colored": list(COLORED_FOLDERS)}


class Numbered:
    """A list with no value in it twice, and each value's place in it."""

    def __init__(self):
        self.all, self.place = [], {}

    def of(self, value) -> int:
        key = json.dumps(value)
        if key not in self.place:
            self.place[key] = len(self.all)
            self.all.append(value)
        return self.place[key]


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, encoding="utf-8").stdout.strip()


# --- decision/ ---------------------------------------------------------------

#: Where the questions are declared, and where most are put together.
QUESTIONS, ASK = "decision/question.rs", "decision/ask/"
#: One answer of a recorded game, and one the engine gave without asking.
ANSWER = re.compile(r"answer \d+ \[[^\]]*\] player (\d+) (\w+) (only_legal )?(.*)")
NOT_ASKED = re.compile(r"NotAsked: P(\d+) (\w+) (?:[^:]*: )?(.*)")


def told_function(name: str, source: Source, words: str) -> tuple:
    """(file, line) of the one function a words file names."""
    f = named(name, source)
    if f is None or isinstance(f, list):
        fail(f"{words}: `{name}` names {'no function' if f is None else 'more than one function'}")
    return f.path, f.line


def in_ask(at: tuple) -> bool:
    return at[0].startswith(ASK)


def question_mentions(source: Source) -> tuple:
    """(`Question`'s declaration, the functions that name each question to ask
    it, the ones that name it to note the answer they gave without asking):
    those of the engine and those of `decision/ask/`, with a test's left out."""
    declared = next(t for t in type_declarations(QUESTIONS, source.text[QUESTIONS]) if t.name == "Question")
    asking, noting = ({name: set() for name, _, _ in declared.members} for _ in range(2))
    for rel in source.functions:
        if rel.startswith(("engine/", ASK)):
            code = code_only(source.text[rel])
            notes = [(m.end(), _closing(code, m.end() - 1)) for name in (LOGS_AN_ANSWER, NOTES_AN_ANSWER)
                     for m in re.finditer(rf"\b{name.split('::')[-1]}\(", code)]
            for m in re.finditer(r"\bQuestion::([A-Z]\w*)", code):
                f = source.innermost(rel, code.count("\n", 0, m.start()) + 1)
                if f is not None and m[1] in asking:
                    (noting if any(a <= m.start() < b for a, b in notes) else asking)[m[1]].add((rel, f.line))
    return declared, asking, noting


def builders_of(mentioned: set) -> tuple:
    """(the functions that put a question together, their file of
    `decision/ask/`), or the engine's own with no file where none of those
    does: a plain yes or no, or a plain order."""
    builders = {at for at in mentioned if in_ask(at)}
    return (builders, min(builders)[0].removeprefix(ASK)) if builders else (mentioned, "")


def decision_words() -> dict:
    return tomllib.loads((WORDS / "decision.toml").read_text(encoding="utf-8"))


def check_groups(words: dict, asking: dict) -> None:
    nobody = [name for name, found in asking.items() if not found]
    if nobody:
        fail(f"nothing in the engine asks Question::{', Question::'.join(nobody)}")
    astray = {builders_of(found)[1] for found in asking.values()} ^ set(words["groups"])
    if astray:
        fail(f"decision.toml: [groups] and the files that put a question together differ by {', '.join(sorted(astray))}")


def questions(source: Source, who_calls: dict, ways: list, declared, asking: dict, noting: dict) -> list:
    """Every `Question`, and the functions that deal with it: the ones that put
    it together, the ones in the engine that ask for it, the ones that answer
    it themselves, and which of `ways` it can be answered by."""
    put_together = {at for found in asking.values() for at in found if in_ask(at)}
    calls = defaultdict(set)
    for called, callers_of_it in who_calls.items():
        for caller in callers_of_it:
            calls[caller].add(called)

    def reached(start: set, following: dict, go_on) -> set:
        seen, left = set(start), list(start)
        while left:
            for at in following[left.pop()]:
                if at not in seen:
                    seen.add(at)
                    if go_on(at):
                        left.append(at)
        return seen - set(start)

    lines, out = source.lines[QUESTIONS], []
    for name, fields, _ in declared.members:
        builders, file = builders_of(asking[name])
        # Up from where it is put together, through decision/, to the engine.
        asked_by = {at for at in reached(builders, who_calls, in_ask) if not in_ask(at)} if file else builders
        # Down from there to the calls that take an answer, through no function that puts another question together.
        answered = reached(builders, calls, lambda at: in_ask(at) and at not in ways and at not in put_together)
        line = next(i for i in range(declared.line, len(lines)) if re.match(rf"    {name}\b", lines[i])) + 1
        out.append({
            "name": name, "fields": fields, "at": f"{QUESTIONS}:{line}", "doc": kept_doc(lines, line),
            "file": file, "put_together": sorted(builders), "asked_by": sorted(asked_by),
            "answered_by_engine": sorted(noting[name]),
            "ways": [i for i, way in enumerate(ways) if way in answered],
        })
        if not out[-1]["ways"]:
            fail(f"Question::{name}: no function found that takes its answer")
    return out


def answers_given(recording: Recording) -> list:
    """Every answer of the recorded game, in the order of the calls that wrote
    it down: (the call, the question, the player, whether anyone was asked, the
    answer in words)."""
    out = []
    for writes, pattern in ((LOGS_AN_ANSWER, ANSWER), (NOTES_AN_ANSWER, NOT_ASKED)):
        made, marked = [], 0
        for i, call in enumerate(recording.calls):
            if call.name == writes:
                made.append(i)
            elif call.name == MARKS_THE_NOTES:
                marked = len(made)
            elif call.name == TAKES_NOTES_BACK and writes == NOTES_AN_ANSWER:
                del made[marked:]
        told = [m for line in recording.game if (m := pattern.fullmatch(line))]
        if len(made) != len(told):
            fail(f"{recording.board.name}: {len(made)} calls of {writes} and {len(told)} lines it wrote")
        for i, m in zip(made, told):
            asked = pattern is ANSWER and not m[3]
            out.append((i, m[2], int(m[1]), asked, recording.plain(m[4].removeprefix("picks ") if pattern is ANSWER else m[3])))
    return sorted(out)


def decisions(recordings: list, source: Source, who_calls: dict) -> dict:
    """The `decision/` tab: its words, the question they follow, and every
    question with its functions and where the recorded games ask it. Functions
    are (file, line) here."""
    words, (declared, asking, noting) = decision_words(), question_mentions(source)
    check_groups(words, asking)
    ways = [told_function(way, source, "decision.toml") for way in words["ways"]]
    every = questions(source, who_calls, ways, declared, asking, noting)
    given = [answers_given(r) for r in recordings]
    for q in every:
        q["answers"] = [[k, at, player, asked, text] for k, answers in enumerate(given)
                        for at, name, player, asked, text in answers if name == q["name"]]
    stages, example, card = [], words["example"], next((k for k, r in enumerate(recordings) if r.board.stem == words["example"]["board"]), -1)
    if card >= 0:
        r = recordings[card]
        written = next((at for at, name, _, asked, _ in given[card] if name == example["question"] and asked), None)
        if written is None:
            fail(f"decision.toml: nobody is asked {example['question']} in {example['board']}")
        at = None
        for stage in words["stage"]:
            f = told_function(stage["at"], source, "decision.toml")
            among = range(written, -1, -1) if at is None else range(at + 1, r.end(stages[0]["call"]))
            at = next((i for i in among if r.calls[i][1:3] == f), None)
            if at is None:
                fail(f"decision.toml: \"{stage['title']}\" is at {stage['at']}, which is not called after the stage before")
            stages.append({"title": stage["title"], "says": flowed(stage["says"]), "call": at, "shows": stage["shows"]})
    return {"title": words["title"], "says": flowed(words["says"]), "ways": [[at, name] for at, name in zip(ways, words["ways"].values())],
            "groups": [[file, when] for file, when in words["groups"].items()], "questions": every,
            "example": {"card": card, "title": example["title"], "says": example["says"], "stages": stages},
            "module": "\n".join(line[3:].removeprefix(" ") for line in source.lines["decision/mod.rs"] if line.startswith("//!"))}


def page_data(recordings: list, source: Source) -> dict:
    in_words = {}
    for name, told in tomllib.loads((WORDS / "named-functions.toml").read_text(encoding="utf-8")).items():
        in_words[told_function(name, source, "named-functions.toml")] = (told["title"], flowed(told["says"]))
    called = sorted({call[1:3] for r in recordings for call in r.calls})
    who_calls, types, game = callers(source), Types(source), HeldByTheGame(source)
    asked = decisions(recordings, source, who_calls)
    dealing = ("put_together", "asked_by", "answered_by_engine")
    shown = called + sorted({at for q in asked["questions"] for kind in dealing for at in q[kind]}
                            .union(at for at, _ in asked["ways"]).difference(called))
    number = {at: i for i, at in enumerate(shown)}
    for q in asked["questions"]:
        q.update({kind: [number[at] for at in q[kind]] for kind in dealing})
    asked["ways"] = [[number[at], name] for at, name in asked["ways"]]
    code = {rel: code_only(source.text[rel]) for rel, _ in shown}
    out, parameters = [], {}
    for at in shown:
        rel, line = at
        f, lines = source.at[at], source.lines[rel]
        parameters[at] = parameter_names(f, code[rel])
        title, says = in_words.get(at, ("", ""))
        out.append({"name": qualified(f), "at": f"{rel}:{line}", "signature": signature(f, lines),
                    "doc": kept_doc(lines, line), "title": title, "says": says, "type": types.of(f),
                    "parameters": parameters[at], "changes": game.could_be_changed_by(f, lines), "gives": bool(return_type(f, code[rel])), "sweep": sweep_unit(rel),
                    "callers": [[number.get(caller, -1), f"{caller[0]}:{caller[1]}", qualified(source.at[caller]), n]
                                for caller, n in sorted(who_calls[at].items(), key=lambda c: (-c[1], c[0]))]})
    cards, trace_file = [], told_function(WRITES_A_RECORD, source, "card_paths.py")[0]
    for r in recordings:
        title, board, steps = steps_of(r, source)
        values, places, calls = Numbered(), Numbered(), []
        for call in r.calls:
            row = [r.value(call.given.get(name)) for name in parameters[call[1:3]]] + [r.value(call.gave)]
            place = None
            if call.came_from:
                written_in = source.innermost(*call.came_from)
                place = [":".join(map(str, call.came_from)), qualified(written_in) if written_in else "",
                         number.get((written_in.path, written_in.line), -1) if written_in else -1]
            calls += (call.depth, number[call[1:3]], values.of(row), places.of(place))
        answers = r.board.with_suffix(".answers")
        cards.append({
            "title": title, "board": board, "scenario": r.board.read_text(encoding="utf-8"),
            "answers": answers.read_text(encoding="utf-8") if answers.exists() else "", "steps": steps,
            "by_hand": written_by_hand(r, source, number),
            #: Four numbers a call: how deep it is, its function, its row of `values`, and the line of `places` it was made on.
            "calls": calls, "values": values.all, "places": places.all,
            #: A record: the call it comes just before, the call it was written for, and what it says.
            "records": [[at, r.recorded_for(at, depth, trace_file), r.said(record)] for at, depth, record in r.records],
        })
    remote = re.sub(r"\.git$", "", git("remote", "get-url", "origin"))
    changed = git("status", "--porcelain", "--", "mtgsim/src")
    return {
        # The commit that last changed the engine: its lines are the ones shown, and it is on GitHub once merged.
        "commit": git("log", "-1", "--format=%H", "--", "mtgsim/src"), "changed": bool(changed),
        "date": git("log", "-1", "--format=%cs", "--", "mtgsim/src"),
        "source": remote if remote.startswith("https://github.com/") else "",
        "const_functions": sum(f.is_const for rel in source.functions for f in source.functions[rel]),
        "functions": out, "types": types.told, "map": pictures(called), "cards": cards, "decision": asked,
    }


def main() -> int:
    given = sys.argv[1:]
    commits_it = given == ["--write"]
    boards = [] if commits_it else [Path(a).resolve() for a in given]
    if any(not b.is_file() for b in boards):
        print(__doc__.split("\n\n")[2], file=sys.stderr)
        return 2
    ours, boards = not boards, boards or sorted(WORDS.glob("*.scenario"))
    source = Source()
    programs = build(source)
    recordings = [Recording(board, programs) for board in boards]
    if ours:
        recordings.sort(key=lambda r: len(r.calls))  # the shortest walk first
    data = page_data(recordings, source)
    page = code_map.filled(PAGE, data)
    out = (WORDS if commits_it else OUT) / ("cards.html" if ours else f"{boards[0].stem}.html")
    out.write_text(page, encoding="utf-8", newline="\n")
    print(f"{out.relative_to(ROOT).as_posix()}: {len(page.encode()) // 1024} KB, {len(data['functions'])} functions")
    for r, card in zip(recordings, data["cards"]):
        print(f"  {card['title']}: {len(r.calls):,} calls, steps {len(card['steps'])}, {len(r.records)} trace records joined; "
              f"the logged copy played the engine's game ({len(r.game)} events and answers, {len(r.trace)} trace lines)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
