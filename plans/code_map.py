"""
code_map - one page that draws the code, from rust-analyzer's index.

Not a gate: it needs `rust-analyzer` on the PATH (`scip_index.py`), and what it
shows is for a person to judge. Nothing on the page is typed by hand, so it
cannot drift from the code; it is as old as the commit in its first line.

    python plans/code_map.py              # writes mtgsim/target/code-map/map.html
    python plans/code_map.py --reindex    # index both crates again first

It indexes the engine and the dev GUI where their sources are newer than the
index, about a minute each, then writes one self-contained page with three
tabs.

- **Map.** The top-level folders as boxes in rows, with an arrow from each
  box to each box it names something of and the number of places on the
  arrow. A folder opens into a picture of its own: its subfolders and files,
  among the folders outside it that they touch. The programs and the test
  helpers stand apart on top, since they use the library and it never uses
  them.
- **Words.** Every local, parameter and field that holds one value of a type
  the project declares, read two ways: a type's bindings by the word that
  names each and the folder it is in, with the words of that type that share
  a part (`source`, `source_id`); or a word's bindings by the type each
  holds. `Map.bindings` says what is counted and the one gap, a type alias.
- **Tables.** The same numbers as lists, and how far each declared name
  travels from its folder.

**What a place is.** One name written where another file declares it, as the
compiler resolves it, outside test code and outside `use` and `mod` lines. A
path is a place for each name in it: `Zone::Battlefield` is one for `Zone`
and one for `Battlefield`. Counted once, the path would be the variant's
alone, and an enum written only through its variants would read as named
nowhere. A module's name in a path is not counted, since it says where a
thing is and not what, and neither is a parameter or a local, which never
leaves its function.

**What a row is.** A box sits one row above the highest box it names more
than that box names it, where the difference is at least `COUNTS_FROM` of
all the places the box names anything in the picture. Where two boxes each
sit above the other through a chain, the weakest link of the chain is
dropped. A box that would then sit rows below every box that names it rises
to just under the lowest of them, so a small helper is drawn beside its
users. An arrow is red where it runs against the rows: to a higher row, or
along a row against the larger flow between its two boxes. It may be a
design the project chose.
"""

import datetime
import json
import math
import re
import subprocess
import sys
from collections import Counter, defaultdict, namedtuple
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import scip_index  # noqa: E402
from rust_source import USE_OR_MOD, code_only, test_files, test_items  # noqa: E402
from scip_index import (  # noqa: E402
    ENUM, FIELD, LOCAL, MODULE, PARAMETER, SELF_PARAMETER, STRUCT, TYPE_ALIAS, TYPE_PARAMETER)

ROOT, OUT = scip_index.ROOT, scip_index.OUT
PAGE = Path(__file__).resolve().with_suffix(".html")
#: Each crate drawn, with the crates of this repository it compiles against.
CRATES = (("mtgsim", ()), ("devgui", ("mtgsim",)))
#: The top-level boxes that stand on the library: what each is, drawn apart on top.
APART = {"bin": "a program", "devgui": "a program", "test_support": "test helpers"}
#: A file that declares its folder's modules, and at most a macro they share
#: (`check_module_layout.py`): it is its folder's sentence, never a box. A use
#: of such a macro is not drawn in its own folder's picture.
DECLARES_ONLY = ("mod.rs", "lib.rs")
#: The kinds of name that are never a place: the first four never leave their
#: function, and a module's name in a path says where a thing is, not what.
NEVER_A_PLACE = (PARAMETER, SELF_PARAMETER, TYPE_PARAMETER, LOCAL, MODULE)
#: The share of the places a box names that lifts it a row above one box. It
#: has to refuse a stray use, which with no threshold sets a row and draws the
#: engine's picture half again as tall, and admit a dependency a reader would
#: name: at 3% the engine is no longer drawn above `decision/`, whose
#: questions it asks.
COUNTS_FROM = 0.01
#: Arrows drawn before the reader moves the slider: about as many as the
#: larger pictures have room to write the counts of.
ARROWS_AT_FIRST = 45
#: The picture's width, a box's size, a row's height with the gap under it,
#: the space around the picture, and the most boxes on one line of a row.
WIDTH, BOX_W, BOX_H = 1120, 172, 62
PITCH, MARGIN, PER_LINE = 104, 14, 6
#: What sits above the first row where boxes stand apart: their caption, then a rule under them.
CAPTION, RULE_GAP = 20, 30
#: The other half of a folder, drawn as one box when a subfolder is open.
REST = "…"

try:
    # The name sweep's schedule, deleted when the sweep ends; the map then shows no sweep.
    import name_sweep_coverage as sweep
except ImportError:
    sweep = None


def tree_path(rel: str) -> tuple:
    """Where a file sits on the map: `engine/actions.rs` for the engine's
    `mtgsim/src/engine/actions.rs`, and the dev GUI's files under `devgui`."""
    crate, _, rest = rel.partition("/src/")
    parts = tuple(rest.split("/"))
    return parts if crate == CRATES[0][0] else (crate, *parts)


def first_sentence(lines: list) -> str:
    """The first sentence of the comment a file opens with: its `//!` doc, or
    a plain `//` comment where it has none. A rule of dashes is read past."""
    doc = []
    for line in lines:
        if line.startswith("//") and not line.startswith("///"):
            said = line.lstrip("/!").strip()
            if said.strip("-=*"):
                doc.append(said)
        elif doc or line.strip():
            break
    text = " ".join(" ".join(doc).split())
    end = re.search(r"\.(?:\s|$)", text)
    return text[: end.start() + 1] if end else text


class SourceFile:
    """One `.rs` file outside the tests: its lines, which of them are test
    code or a `use`, and where it sits on the map."""

    def __init__(self, rel: str):
        text = (ROOT / rel).read_text(encoding="utf-8")
        self.rel, self.path = rel, tree_path(rel)
        self.lines = text.splitlines()
        code = code_only(text)
        self.test_lines, self.use_lines = set(), set()
        for found, lines in ((test_items(code), self.test_lines),
                             ([m.span() for m in USE_OR_MOD.finditer(code)], self.use_lines)):
            for start, end in found:
                lines.update(range(code.count("\n", 0, start) + 1, code.count("\n", 0, end) + 2))
        self.lines_outside_tests = sum(1 for k, line in enumerate(self.lines, 1)
                                       if line.strip() and k not in self.test_lines)
        #: The folder a name declared here leaves when another names it: two levels at most.
        self.folder = "/".join(self.path[:-1][:2])
        self.sentence = first_sentence(self.lines)


def read_sources() -> dict:
    files = {}
    for crate, _ in CRATES:
        paths = sorted((ROOT / crate / "src").rglob("*.rs"))
        tests = test_files(paths, ROOT)
        for p in paths:
            rel = p.relative_to(ROOT).as_posix()
            if rel not in tests:
                source = SourceFile(rel)
                if source.lines_outside_tests:
                    files[rel] = source
    return files


def shown(symbol: str) -> str:
    """`decision/question/impl#[TotalBound]find_an_allowed_pick_if_any().` as `TotalBound::find_an_allowed_pick_if_any`."""
    tail = symbol.split(" ", 4)[-1].rsplit("/", 1)[-1]
    tail = re.sub(r"impl#\[([^\]]*)\](?:\[[^\]]*\])*", r"\1#", tail)
    return tail.replace("().", "").rstrip(".#").replace("#", "::").replace("`", "")


class Index:
    """Both crates' indexes joined: where each symbol is declared, and for
    each pair of files the places one names what the other declares."""

    def __init__(self, files: dict, rebuild: bool):
        self.documents = [(f"{crate}/{d['path']}", d) for crate, reads in CRATES
                          for d in scip_index.read(crate, reads, rebuild)]
        ours = tuple(f"rust-analyzer cargo {crate} " for crate, _ in CRATES)
        self.declared_in, self.symbols = {}, {}
        for rel, d in self.documents:
            source = files.get(rel)
            if source is None:
                continue
            for line, symbol, is_definition in d["occurrences"]:
                if is_definition and symbol.startswith(ours) and line not in source.test_lines:
                    self.declared_in.setdefault(symbol, (rel, line))
            for symbol, info in d["symbols"].items():
                if symbol.startswith(ours):
                    self.symbols.setdefault(symbol, info)
        self.places = defaultdict(Counter)
        for rel, d in self.documents:
            source = files.get(rel)
            if source is None:
                continue
            for line, symbol, is_definition in d["occurrences"]:
                home = self.declared_in.get(symbol)
                if (is_definition or home is None or home[0] == rel or line in source.test_lines
                        or line in source.use_lines or self.kind(symbol) in NEVER_A_PLACE):
                    continue
                self.places[(rel, home[0])][symbol] += 1

    def kind(self, symbol: str) -> int:
        return self.symbols[symbol].kind if symbol in self.symbols else 0


class Tree:
    """The folders and files as boxes. A folder that holds one box is drawn as
    that box (`bin/fuzz_games.rs`), so no picture has a box to open onto one."""

    def __init__(self, files: dict):
        self.children, self.under, self.file_at = defaultdict(set), defaultdict(list), {}
        for source in files.values():
            p = source.path
            boxes = len(p) - 1 if p[-1] in DECLARES_ONLY else len(p)
            for k in range(boxes):
                self.children[p[:k]].add(p[:k + 1])
            for k in range(len(p)):
                self.under[p[:k]].append(source)
            if boxes == len(p):
                self.file_at[p] = source

    def is_folder(self, box: tuple) -> bool:
        return box in self.under

    def drawn(self, box: tuple) -> tuple:
        while self.is_folder(box) and len(self.children[box]) == 1:
            box = next(iter(self.children[box]))
        return box

    def opens(self, box: tuple) -> bool:
        """Whether the folder has a picture of its own: the map opens two levels down."""
        return self.is_folder(box) and len(box) <= 2 and len(self.children[box]) >= 2

    def files(self, box: tuple) -> list:
        return self.under[box] if self.is_folder(box) else [self.file_at[box]]

    def sentence(self, box: tuple) -> str:
        """What the box holds, in its own words: a file's opening sentence, a
        folder's `mod.rs`'s, and for a folder drawn as its one file, either."""
        if not self.is_folder(box):
            own = self.file_at[box].sentence
            if own or len(self.children[box[:-1]]) != 1:
                return own
            box = box[:-1]
        return next((s.sentence for s in self.under[box]
                     if s.path[:-1] == box and s.path[-1] in DECLARES_ONLY), "")

    def seen_as(self, p: tuple, opened: tuple):
        """The box the file at `p` is drawn in when `opened` is the open
        folder, or None for the open folder's own `mod.rs`."""
        k = len(opened)
        if p[:k] == opened:
            return None if len(p) == k + 1 and p[-1] in DECLARES_ONLY else self.drawn(p[:k + 1])
        if k == 2 and p[:1] == opened[:1]:
            return (opened[0], REST)
        return None if p[0] in DECLARES_ONLY else self.drawn(p[:1])


def a_cycle(graph: dict):
    state, stack = {}, []

    def visit(box):
        state[box] = 1
        stack.append(box)
        for nxt in graph.get(box, ()):
            if state.get(nxt) == 1:
                return stack[stack.index(nxt):] + [nxt]
            if nxt not in state:
                found = visit(nxt)
                if found:
                    return found
        stack.pop()
        state[box] = 2
        return None

    for box in list(graph):
        if box not in state:
            found = visit(box)
            if found:
                return found
    return None


def rows_of(boxes: list, places: Counter) -> tuple:
    """(each box's row counted from the bottom, the arrows that point up).
    The module's docstring says what a row is."""
    kept = {}
    for (a, b), n in sorted(places.items()):
        if n > places.get((b, a), 0):
            kept[(a, b)] = n - places.get((b, a), 0)
    while True:
        graph = defaultdict(list)
        for a, b in kept:
            graph[a].append(b)
        cycle = a_cycle(graph)
        if cycle is None:
            break
        del kept[min(zip(cycle, cycle[1:]), key=lambda link: kept[link])]
    names = Counter()
    for (a, _), n in places.items():
        names[a] += n
    row = {}

    def row_of(box):
        if box not in row:
            below = [b for (a, b), n in kept.items() if a == box and n >= COUNTS_FROM * names[box]]
            row[box] = 1 + max((row_of(b) for b in below), default=-1)
        return row[box]

    for box in boxes:
        row_of(box)
    # A box that names little would sit rows below the boxes that name it: it
    # rises to just under the lowest of them, the higher boxes settled first.
    named_by = defaultdict(list)
    for a, b in kept:
        named_by[b].append(a)
    for box in sorted(boxes, key=lambda box: (-row[box], box)):
        if named_by[box]:
            row[box] = max(row[box], min(row[a] for a in named_by[box]) - 1)
    up = {(a, b) for (a, b) in places
          if row[a] < row[b] or (row[a] == row[b] and (a, b) not in kept and (b, a) in kept)}
    return row, up


def lay_out(apart: list, rows: list, places: Counter) -> tuple:
    """((x, y) of each box, the picture's height, the y of the rule under the
    boxes set apart). Each row is ordered so a box sits near what it is joined to."""
    order = ([sorted(apart)] if apart else []) + [sorted(row) for row in rows]
    joined = defaultdict(list)
    for (a, b), n in places.items():
        joined[a].append((b, n))
        joined[b].append((a, n))
    center = {}

    def spread(row):
        for j, box in enumerate(row):
            center[box] = WIDTH / len(row) * (j + 0.5)

    for row in order:
        spread(row)
    for sweep_number in range(8):
        for row in order if sweep_number % 2 == 0 else reversed(order):
            inside = set(row)

            def pull(box):
                outside = [(center[other], n) for other, n in joined[box] if other not in inside and other in center]
                total = sum(n for _, n in outside)
                return sum(x * n for x, n in outside) / total if total else center[box]

            row.sort(key=lambda box: (pull(box), box))
            spread(row)
    at, y, rule = {}, MARGIN + (CAPTION if apart else 0), None
    for index, row in enumerate(order):
        lines = math.ceil(len(row) / PER_LINE)
        size = math.ceil(len(row) / lines)
        for start in range(0, len(row), size):
            line = row[start:start + size]
            slot = WIDTH / size
            left = (WIDTH - slot * len(line)) / 2
            for j, box in enumerate(line):
                at[box] = (round(left + slot * (j + 0.5) - BOX_W / 2, 1), y)
            y += PITCH
        if apart and index == 0:
            rule = y - PITCH + BOX_H + RULE_GAP / 2
            y += RULE_GAP
    return at, y - PITCH + BOX_H + MARGIN, rule


def name_of(box: tuple) -> str:
    return "/".join(box)


#: A declared name and how far it travels: the file that declares it, how many
#: other folders name it, and in how many places.
Traveler = namedtuple("Traveler", "symbol rel folders places")
#: One local, parameter or field (`l`, `p`, `f`) that holds one value of a
#: type the project declares: the type's symbol, the word, and where it is.
Binding = namedtuple("Binding", "type_symbol word folder kind path line code")


def farthest_first(traveler: Traveler) -> tuple:
    return -traveler.folders, -traveler.places, traveler.symbol


class Map:
    def __init__(self, rebuild: bool):
        self.files = read_sources()
        self.index = Index(self.files, rebuild)
        self.tree = Tree(self.files)
        # A file no unit of the sweep owns is given no state: the sweep's own script lists it.
        states = sweep.unit_states() if sweep else []
        self.state_of = {rel: states[unit] for rel in self.files
                         if (unit := sweep.unit_of(rel)) is not None} if sweep else {}
        reached, across = defaultdict(set), Counter()
        for (a, b), symbols in self.index.places.items():
            if self.files[a].folder != self.files[b].folder:
                for symbol, n in symbols.items():
                    reached[symbol].add(self.files[a].folder)
                    across[symbol] += n
        self.travel = sorted((Traveler(symbol, rel, len(reached[symbol]), across[symbol])
                              for symbol, (rel, _) in self.index.declared_in.items()
                              if self.index.kind(symbol) not in NEVER_A_PLACE), key=farthest_first)
        self.travel_in = defaultdict(list)
        for traveler in self.travel:
            self.travel_in[traveler.rel].append(traveler)
        self.boxes = {}

    def box(self, box: tuple, opened: tuple) -> dict:
        """What the page says of one box. `opened` is the open folder, which
        the rest of its parent is everything but."""
        tree, rest = self.tree, box[-1] == REST
        files = [s for s in tree.under[box[:1]] if s.path[:2] != opened] if rest else tree.files(box)
        swept = Counter()
        for source in files:
            swept[self.state_of.get(source.rel, "")] += source.lines_outside_tests
        travelers = sorted((t for source in files for t in self.travel_in[source.rel] if t.folders),
                           key=farthest_first)[:8]
        is_folder = rest or tree.is_folder(box)
        return {
            "kind": "folder" if is_folder else "file",
            "lines": sum(source.lines_outside_tests for source in files), "files": len(files),
            "sentence": "" if rest else tree.sentence(box),
            "opens": not rest and tree.opens(box),
            "apart": APART.get(box[0], "") if tree.drawn(box[:1]) == box else "",
            "sweep": [[state, swept[state]] for state in (sweep.STATES if sweep else ()) if swept[state]],
            "travelers": [[shown(t.symbol), t.folders, t.places] for t in travelers],
            "largest": [[name_of(s.path if rest else s.path[len(box):]), s.lines_outside_tests]
                        for s in sorted(files, key=lambda s: (-s.lines_outside_tests, s.rel))[:8]] if is_folder else [],
        }

    def view(self, opened: tuple) -> dict:
        """One picture: the boxes of the folder `opened`, the boxes outside it
        that they touch, where each is drawn, and the arrows between them."""
        tree = self.tree
        seen = {rel: tree.seen_as(source.path, opened) for rel, source in self.files.items()}
        places, named = Counter(), defaultdict(Counter)
        for (a, b), symbols in self.index.places.items():
            x, y = seen[a], seen[b]
            if x is not None and y is not None and x != y:
                places[(x, y)] += sum(symbols.values())
                named[(x, y)].update(symbols)
        inside = {box for box in seen.values() if box is not None and box[:len(opened)] == opened and box[-1] != REST}
        # Outside the open folder, only what its boxes touch is drawn, and only their arrows.
        boxes = sorted(inside | {end for pair in places if inside & set(pair) for end in pair})
        drawn = Counter({pair: n for pair, n in places.items() if inside & set(pair)})
        apart = [box for box in boxes if box[0] in APART and box[:1] != opened[:1]]
        layered = [box for box in boxes if box not in apart]
        # The rows read every place among the boxes, drawn or not, so a folder outside sits where it does at the top.
        row, up = rows_of(layered, Counter({pair: n for pair, n in places.items() if set(pair) <= set(layered)}))
        rows = [[box for box in layered if row[box] == r] for r in sorted(set(row.values()), reverse=True)]
        at, height, rule = lay_out(apart, rows, drawn)
        number = {box: i for i, box in enumerate(boxes)}
        for box in [*boxes, opened]:
            if box and box[-1] != REST and name_of(box) not in self.boxes:
                self.boxes[name_of(box)] = self.box(box, opened)
        arrows = sorted(drawn.items(), key=lambda arrow: (-arrow[1], arrow[0]))
        return {
            "boxes": [dict({"id": name_of(box), "x": at[box][0], "y": at[box][1],
                            "role": "apart" if box in apart else "inside" if box in inside else "outside"},
                           **({"rest": self.box(box, opened)} if box[-1] == REST else {})) for box in boxes],
            "arrows": [{"from": number[a], "to": number[b], "places": n,
                        "up": (a, b) in up or (b in apart and a not in apart),
                        "names": [[shown(symbol), count] for symbol, count in
                                  sorted(named[(a, b)].items(), key=lambda s: (-s[1], s[0]))[:5]]}
                       for (a, b), n in arrows],
            "height": height, "rule": rule,
            "floor": arrows[min(ARROWS_AT_FIRST, len(arrows)) - 1][1] if arrows else 1,
        }

    def bindings(self) -> tuple:
        """(every `Binding`, where each name that two types share is declared,
        how many bindings of such a name could not be told apart).

        The type is the one rust-analyzer infers, with one exception: it
        prints an alias as what it stands for (`PlayerId` as `usize`), so an
        alias is read off the source line, and a local whose alias is not
        written there is not found."""
        types = defaultdict(list)
        for symbol in self.index.declared_in:
            if self.index.kind(symbol) in (STRUCT, ENUM, TYPE_ALIAS):
                types[self.index.symbols[symbol].name].append(symbol)
        aliases = {name for name, symbols in types.items() if any(self.index.kind(s) == TYPE_ALIAS for s in symbols)}
        found, untold = [], 0
        for rel, d in self.index.documents:
            source = self.files.get(rel)
            if source is None or not source.folder:
                continue
            at = {symbol: line for line, symbol, is_definition in d["occurrences"] if is_definition}
            named_on, named_here = defaultdict(set), set()
            for line, symbol, _ in d["occurrences"]:
                named_on[line].add(symbol)
                named_here.add(symbol)
            for symbol, info in d["symbols"].items():
                line = at.get(symbol)
                if (info.kind not in (LOCAL, PARAMETER, FIELD) or line is None or line in source.test_lines
                        or info.name.startswith("_")):
                    continue
                code = source.lines[line - 1]
                name, many = one_type(written_type(info.name, code))
                if many or name not in aliases:
                    name, many = one_type(written_type(info.name, info.signature.replace("\n", " ")))
                if many or name not in types:
                    continue
                # Two types of one name: the one this line names, or failing that the one this file does.
                declared = types[name]
                if len(declared) > 1:
                    declared = ([s for s in declared if s in named_on[line]]
                                or [s for s in declared if s in named_here])
                if len(declared) != 1:
                    untold += 1
                    continue
                found.append(Binding(declared[0], info.name, source.folder, {LOCAL: "l", PARAMETER: "p", FIELD: "f"}[info.kind],
                                     name_of(source.path), line, code.strip()[:120]))
        shared = {name: sorted(name_of(self.files[self.index.declared_in[s][0]].path) for s in symbols)
                  for name, symbols in types.items() if len(symbols) > 1}
        return found, shared, untold


def written_type(name: str, text: str) -> str:
    """The type `text` writes after `name:`, up to the comma, bracket or `=`
    that ends it, and nothing where `text` gives `name` no type."""
    start = re.search(rf"\b{re.escape(name)}\s*:(?!:)\s*", text)
    if not start:
        return ""
    depth, end = 0, len(text)
    for i in range(start.end(), len(text)):
        if text[i] in "<([":
            depth += 1
        elif text[i] in ">)]" and depth:
            depth -= 1
        elif text[i] in ">)],={;" and not depth:
            end = i
            break
    return text[start.end():end].strip()


def one_type(written: str) -> tuple:
    """(`ObjectId`, False) for `&Option<ObjectId>`, and (`ObjectId`, True)
    for a Vec, a slice or a set of it: many values are not one binding."""
    t, many = written.strip(), False
    for _ in range(6):
        t = re.sub(r"^&(?:'\w+\s+)?(?:mut\s+)?", "", t.strip())
        wrapped = re.match(r"^(?:Option|Box|Rc|Arc|Cow<'\w+,)\s*<?(.*)>$", t)
        held = re.match(r"^(?:Vec|VecDeque|HashSet|BTreeSet|SmallVec)<(.*)>$", t) or re.match(r"^\[(.*?)(?:;\s*\w+)?\]$", t)
        if wrapped:
            t = wrapped.group(1)
        elif held:
            t, many = held.group(1), True
        else:
            break
    return re.sub(r"<.*$", "", t).rsplit("::", 1)[-1], many


def filled(page: Path, data: dict) -> str:
    """A page with its data in it and, where it draws a picture, the drawing
    code the two pages share."""
    drawing = Path(__file__).resolve().with_name("map_picture.js").read_text(encoding="utf-8").strip()
    return page.read_text(encoding="utf-8").replace("__MAP_PICTURE__", drawing).replace(
        "__DATA__", json.dumps(data, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/"))


def main() -> int:
    unknown = [a for a in sys.argv[1:] if a != "--reindex"]
    if unknown:
        print(f"code_map: unknown argument {unknown[0]}\n" + __doc__.split("\n\n")[2], file=sys.stderr)
        return 2
    the_map = Map(rebuild="--reindex" in sys.argv)
    tree, files = the_map.tree, the_map.files
    opened = [()] + sorted(box for box in tree.under if box and tree.opens(box) and tree.drawn(box[:1]) == box[:1])
    views = {name_of(box): the_map.view(box) for box in opened}

    # The folders, in the top picture's order: the rows of the Words tab.
    top = {b["id"].split("/")[0]: (b["y"], b["x"]) for b in views[""]["boxes"]}
    folders = sorted({s.folder for s in files.values() if s.folder}, key=lambda f: (top.get(f.split("/")[0], (0, 0)), f))
    sentence_of = {f: tree.sentence(tree.drawn(tuple(f.split("/")))) for f in folders}
    bindings, shared, untold = the_map.bindings()
    held = Counter(b.type_symbol for b in bindings)

    def type_label(symbol: str) -> str:
        """`ObjectId`, and `Zone (devgui/editor.rs)` where two types share the name."""
        name = the_map.index.symbols[symbol].name
        return f"{name} ({name_of(files[the_map.index.declared_in[symbol][0]].path)})" if name in shared else name

    types = sorted(held, key=lambda symbol: (-held[symbol], type_label(symbol)))
    type_number = {symbol: i for i, symbol in enumerate(types)}
    travel = [t for t in the_map.travel if files[t.rel].folder]
    across = sum(t.places for t in travel)
    most_places_first = sorted(travel, key=lambda t: -t.places)
    reach = Counter(min(t.folders, 6) for t in travel)
    carried = []
    for share in (0.01, 0.05, 0.10, 0.20):
        names = int(len(travel) * share)
        carried.append([share, names, round(sum(t.places for t in most_places_first[:names]) / max(1, across), 3)])
    units = []
    if sweep:
        lines = Counter()
        for rel, source in files.items():
            if (unit := sweep.unit_of(rel)) is not None:
                lines[unit] += source.lines_outside_tests
        units = [[title, state, lines[i]] for i, ((title, _, _), state) in enumerate(zip(sweep.UNITS, sweep.unit_states()))]
    commit = subprocess.run(["git", "rev-parse", "--short=8", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    changed = subprocess.run(["git", "status", "--porcelain", "--", "mtgsim/src", "devgui/src"],
                             cwd=ROOT, capture_output=True, text=True).stdout.strip()
    data = {
        "commit": commit + (" with uncommitted changes" if changed else ""), "date": datetime.date.today().isoformat(),
        "width": WIDTH, "box_w": BOX_W, "box_h": BOX_H,
        "boxes": the_map.boxes, "views": views,
        "folders": [f + "/" for f in folders],
        "unsaid": [f + "/" for f in folders if not sentence_of[f]],
        "types": [type_label(symbol) for symbol in types],
        "bindings": [[type_number[b.type_symbol], b.word, folders.index(b.folder), b.kind, b.path, b.line, b.code]
                     for b in bindings],
        "shared": sorted(shared.items()), "untold": untold,
        "travel": {
            "names": len(travel), "by_reach": [reach[i] for i in range(7)], "carried": carried,
            "top": [[shown(t.symbol), files[t.rel].folder + "/", t.folders, t.places] for t in travel[:40]],
        },
        "totals": {"lines": sum(s.lines_outside_tests for s in files.values()), "files": len(files)},
        "units": units,
    }
    OUT.mkdir(parents=True, exist_ok=True)
    page = filled(PAGE, data)
    out = OUT / "map.html"
    out.write_text(page, encoding="utf-8", newline="\n")

    top_view = views[""]
    places = sum(a["places"] for a in top_view["arrows"])
    up = sum(a["places"] for a in top_view["arrows"] if a["up"])
    print(f"{out.relative_to(ROOT).as_posix()}: {len(page) // 1024} KB at {data['commit']}")
    print(f"  {data['totals']['lines']:,} lines in {len(files)} files; {len(views)} pictures; "
          f"{len(top_view['boxes'])} boxes at the top, {places:,} places between them, {up:,} against the rows ({up / places:.1%})")
    print(f"  {len(travel):,} declared names, {reach[0]:,} never named outside their folder; "
          f"{len(bindings):,} bindings of {len(types)} types, {untold} of a shared name not told apart; "
          f"{len(data['unsaid'])} of {len(folders)} folders with no sentence")
    return 0


if __name__ == "__main__":
    sys.exit(main())
