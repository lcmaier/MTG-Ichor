"""
name_sweep_coverage - which unit of the name sweep owns each source file, and
what each unit has to read.

Not a gate in the `check_*.py` family: it is the sweep's schedule, deleted
with `plans/handoffs/name-and-comment-sweep.md` when the sweep ends. It
inventories every `.rs` file under `mtgsim/src` and `devgui/src`, outside
`#[cfg(test)]`:

- the public names: top-level items, the variants of a public enum and their
  named fields, a public struct's `pub` fields, and the methods of an
  inherent `impl` or of a public trait, at any `pub` visibility;
- the private functions: every other `fn` outside a trait's `impl`, whose
  name is the trait's to choose;
- the other private names: a private struct, enum or union with its variants
  and named fields, a public struct's private fields, and each private
  constant, static, type alias and trait, one declared in a function's body
  among them.

A field of a tuple struct has no name and is not listed, and neither is a
trait's associated type or constant. An enum written inside `counted_enum!`
is read as one written outside it.

For each unit it prints the files, the counts and the state, then lists every
file no unit owns, and exits 1 if there is one.

    python plans/name_sweep_coverage.py               # the units
    python plans/name_sweep_coverage.py -v            # and each unit's files
    python plans/name_sweep_coverage.py --names TEXT  # every name of the unit whose title has TEXT
"""

import re
import sys
from fnmatch import fnmatch
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from rust_source import ATTRIBUTE, _closing, _split_top, code_only, test_files, test_items  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
TREES = ("mtgsim/src", "devgui/src")

# The units, in the sweep's order (the owner, 2026-12-05, at #341's merge):
# a title, the globs of the files it owns, and its state. A file belongs to
# the unit with its most specific glob, the one with the longest text before
# its `*`, so `types/effects.rs` is its own unit inside `types/*`.
UNITS = [
    ("decision/, the questions clients are shown", ["mtgsim/src/decision/*"],
     "public names swept in #341, private functions and locals in #342, ask.rs split and its families read in #344"),
    ("the authoring words and test helpers",
     ["mtgsim/src/cards/authoring/*", "mtgsim/src/cards/fixtures/*", "mtgsim/src/test_support/*"],
     "swept in #342 and #343, their families read and folded in #344"),
    ("types/effects.rs (2-3 PRs)", ["mtgsim/src/types/effects.rs"], "to come"),
    ("trigger, replacement and the rest of types/ (3-5 PRs)", ["mtgsim/src/types/*"], "to come"),
    ("events, then objects and oracle (2 PRs)",
     ["mtgsim/src/events/*", "mtgsim/src/objects/*", "mtgsim/src/oracle/*"], "to come"),
    ("game state's core, then its records with restrictions.rs and tally.rs (3-4 PRs)",
     ["mtgsim/src/state/*"], "to come"),
    ("layers, with their three state/ stores (1 PR)",
     ["mtgsim/src/engine/layers/*", "mtgsim/src/engine/layer_settlement.rs",
      "mtgsim/src/state/continuous_effects.rs", "mtgsim/src/state/layer_memo.rs",
      "mtgsim/src/state/duration_registry.rs"], "to come"),
    ("the engine's top-level files, then replacement, triggers, combat, costs and restriction (2 PRs)",
     ["mtgsim/src/engine/*", "mtgsim/src/lib.rs"], "to come"),
    ("display words, scenario, the card registry and the autopilots (1-2 PRs)",
     ["mtgsim/src/words/*", "mtgsim/src/scenario/*", "mtgsim/src/autopilot/*", "mtgsim/src/bin/*",
      "mtgsim/src/cards/mod.rs", "mtgsim/src/cards/registry.rs", "mtgsim/src/cards/printings.rs",
      "mtgsim/src/cards/tokens.rs", "mtgsim/src/cards/random_deck.rs"], "to come"),
    ("the dev GUI (2 PRs)", ["devgui/src/*"], "to come"),
    ("out of scope: the card sets", ["mtgsim/src/cards/sets/*"],
     "a card function is named for its card"),
    ("out of scope: types/card_types.rs", ["mtgsim/src/types/card_types.rs"],
     "the CR's word lists: each variant is a word the CR prints"),
]

VIS = r"pub(?:\([^)]*\))?\s+"
FN = re.compile(rf"^({VIS})?(?:(?:const|async|unsafe|extern\s+\S+)\s+)*fn\s+([A-Za-z_]\w*)")
ITEM = re.compile(rf"^({VIS})?(struct|enum|union|trait|type|const|static)\s+([A-Za-z_]\w*)")
IMPL = re.compile(r"^(?:unsafe\s+)?impl\b")
MOD = re.compile(rf"^({VIS})?mod\s+\w+$")
#: A macro whose braces hold an enum as written (`types/mod.rs`), read through.
ENUM_MACRO = re.compile(r"^counted_enum!$")


class Name:
    """One name a file declares: where, what kind, whose, and whether it is
    public. A variant or a field is public when code outside its module can
    name it: its type is, and a struct's field says `pub` itself."""

    __slots__ = ("path", "line", "kind", "name", "owner", "public")

    def __init__(self, path, line, kind, name, owner, public):
        self.path, self.line, self.kind, self.name, self.owner, self.public = path, line, kind, name, owner, public

    def full(self) -> str:
        return f"{self.owner}::{self.name}" if self.owner else self.name

    def is_private_function(self) -> bool:
        return not self.public and self.kind in ("fn", "method")

    def is_other_private_name(self) -> bool:
        """A private type, one of its variants or fields, a public struct's
        private field, or a private constant, static, alias or trait."""
        return not self.public and self.kind not in ("fn", "method")


def _impl_target(header: str) -> tuple[str, str]:
    """(`impl` or `trait_impl`, the implementing type's last path segment)."""
    rest = re.sub(r"^(?:unsafe\s+)?impl\s*", "", header).replace("->", "  ")
    depth, flat = 0, []
    for c in rest:
        depth += (c == "<") - (c == ">")
        flat.append(c if depth == 0 and c != ">" else " ")
    flat_text = "".join(flat).split(" where ")[0]
    kind = "trait_impl" if re.search(r"\bfor\b", flat_text) else "impl"
    target = re.split(r"\bfor\b", flat_text)[-1].strip()
    return kind, (re.match(r"[\w:]*", target).group(0).split("::")[-1] or "?")


def inventory(path: str, text: str) -> list[Name]:
    """Every name `text` declares outside `#[cfg(test)]`: the public names,
    the private functions and the other private names."""
    code = code_only(text)
    blank = lambda s: "".join("\n" if c == "\n" else " " for c in s)
    for a, b in test_items(code):
        code = code[:a] + blank(code[a:b]) + code[b:]
    code = ATTRIBUTE.sub(lambda m: blank(m.group(0)), code)
    line_of = lambda offset: code.count("\n", 0, offset) + 1
    out: list[Name] = []

    def add(offset, kind, name, owner, public):
        # `const _: () = ...` is a compile-time check and declares no name.
        if name != "_":
            out.append(Name(path, line_of(offset), kind, name, owner, public))

    def members(kind, owner, public, k):
        body = code[k + 1 : _closing(code, k)]
        for offset, part in _split_top(body):
            at = k + 1 + offset
            if kind in ("struct", "union"):
                field = re.match(rf"({VIS})?([A-Za-z_]\w*)\s*:", part)
                if field:
                    add(at, "field", field.group(2), owner, public and bool(field.group(1)))
                continue
            arm = re.match(r"([A-Z]\w*)\s*(\{)?", part)
            if not arm:
                continue
            add(at, "variant", arm.group(1), owner, public)
            if arm.group(2):
                for _, fld in _split_top(part[arm.end() : part.rfind("}")]):
                    field = re.match(r"([A-Za-z_]\w*)\s*:", fld)
                    if field:
                        add(at, "field", field.group(1), f"{owner}::{arm.group(1)}", public)

    def walk(start, end, context, owner, owner_public):
        """The items between `start` and `end`, in a module, `impl` or trait body."""
        i, seg, depth = start, start, 0
        while i < end:
            c = code[i]
            if c in "([":
                depth += 1
            elif c in ")]":
                depth -= 1
            elif c == ";" and depth == 0:
                header = code[seg:i].strip()
                at = seg + len(code[seg:i]) - len(code[seg:i].lstrip())
                fn, item = FN.match(header), ITEM.match(header)
                if fn and context == "trait":
                    add(at, "method", fn.group(2), owner, owner_public)
                elif item and context not in ("trait_impl", "trait"):
                    add(at, item.group(2), item.group(3), owner if context == "impl" else "", bool(item.group(1)))
                seg = i + 1
            elif c == "{" and depth == 0:
                header = code[seg:i].strip()
                at = seg + len(code[seg:i]) - len(code[seg:i].lstrip())
                close = _closing(code, i)
                fn, item = FN.match(header), ITEM.match(header)
                if fn:
                    if context == "trait":
                        add(at, "method", fn.group(2), owner, owner_public)
                    elif context == "fn_body":
                        add(at, "fn", fn.group(2), "", False)
                    elif context != "trait_impl":
                        kind = "method" if context == "impl" else "fn"
                        add(at, kind, fn.group(2), owner, bool(fn.group(1)))
                    # A function declared in a body, outside an `impl` there.
                    walk(i + 1, close, "fn_body", "", False)
                elif item and item.group(2) in ("struct", "enum", "union"):
                    public = bool(item.group(1))
                    add(at, item.group(2), item.group(3), "", public)
                    members(item.group(2), item.group(3), public, i)
                elif item and item.group(2) == "trait":
                    public = bool(item.group(1))
                    add(at, "trait", item.group(3), "", public)
                    walk(i + 1, close, "trait", item.group(3), public)
                elif item and item.group(2) in ("const", "static"):
                    # A struct literal in the initializer: the item ends at its
                    # `;`, which must not read the header a second time.
                    if context not in ("trait_impl", "trait"):
                        add(at, item.group(2), item.group(3), owner if context == "impl" else "", bool(item.group(1)))
                    i = seg = close + 1
                    continue
                elif IMPL.match(header):
                    kind, target = _impl_target(header)
                    walk(i + 1, close, kind, target, True)
                elif MOD.match(header):
                    walk(i + 1, close, "module", "", True)
                elif ENUM_MACRO.match(header):
                    walk(i + 1, close, context, owner, owner_public)
                i = seg = close + 1
                continue
            i += 1

    walk(0, len(code), "module", "", True)
    return out


def unit_of(path: str) -> int | None:
    """The unit whose most specific glob matches `path`, or None."""
    hits = [(len(g.split("*")[0]), i) for i, (_, globs, _) in enumerate(UNITS) for g in globs if fnmatch(path, g)]
    return max(hits)[1] if hits else None


HANDOFF = ROOT / "plans" / "handoffs" / "name-and-comment-sweep.md"
#: A unit's state as one word. The first three are a Result in the handoff's
#: table of draws; the code map's page has a line of its own for each.
STATES = ("not passed", "to read", "passed", "to come", "out of scope")
RESULTS = STATES[:3]


def unit_states() -> list[str]:
    """Each unit's state as one of `STATES`, where `UNITS` says it in a
    sentence for a person: `out of scope` and `to come` as `UNITS` has them,
    and for a swept unit the Result of its last row in the handoff's table of
    draws, or `to read` where it has no row yet."""
    states = ["out of scope" if title.startswith("out of scope") else "to come" if sentence == "to come" else "to read"
              for title, _, sentence in UNITS]
    table = "the handoff's table of draws (the one whose header starts `| Unit | Seed |`)"
    lines = HANDOFF.read_text(encoding="utf-8").splitlines() if HANDOFF.exists() else []
    header = next((i for i, line in enumerate(lines) if line.startswith("| Unit | Seed |")), None)
    columns = [cell.strip() for cell in lines[header].strip("|").split("|")] if header is not None else []
    if "Result" not in columns:
        sys.exit(f"name_sweep_coverage: {table} was not found with a Result column in {HANDOFF.relative_to(ROOT).as_posix()}")
    for line in lines[header + 2:]:
        if not line.startswith("|"):
            break
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        result = cells[columns.index("Result")] if len(cells) == len(columns) else None
        unit = [i for i, (title, _, _) in enumerate(UNITS) if title.startswith(cells[0].strip("`"))]
        if len(unit) != 1 or result not in RESULTS:
            sys.exit(f"name_sweep_coverage: {table} has the row {line!r}; a row has a cell for each column, "
                     f"names one unit by the start of its title, and its Result is one of {RESULTS}")
        states[unit[0]] = result
    return states


def main() -> int:
    paths = sorted(p for tree in TREES for p in (ROOT / tree).rglob("*.rs"))
    tests = test_files(paths, ROOT)
    by_unit: dict[int, list[tuple[str, list[Name]]]] = {}
    unowned = []
    for p in paths:
        rel = p.relative_to(ROOT).as_posix()
        if rel in tests:
            continue
        unit = unit_of(rel)
        if unit is None:
            unowned.append(rel)
            continue
        by_unit.setdefault(unit, []).append((rel, inventory(rel, p.read_text(encoding="utf-8"))))

    if "--names" in sys.argv:
        want = sys.argv[sys.argv.index("--names") + 1].lower()
        for i, (title, _, _) in enumerate(UNITS):
            if want in title.lower():
                for rel, names in by_unit.get(i, []):
                    for n in names:
                        print(f"{rel}:{n.line}\t{'pub' if n.public else 'private'}\t{n.kind}\t{n.full()}")
        return 0

    for i, (title, _, state) in enumerate(UNITS):
        files = by_unit.get(i, [])
        public = sum(n.public for _, ns in files for n in ns)
        private = sum(n.is_private_function() for _, ns in files for n in ns)
        other = sum(n.is_other_private_name() for _, ns in files for n in ns)
        print(f"{title}: {len(files)} files, {public} public names, {private} private functions, {other} other private names. {state}")
        if "-v" in sys.argv:
            for rel, ns in files:
                print(f"    {rel}: {sum(n.public for n in ns)} public, {sum(n.is_private_function() for n in ns)} private functions, "
                      f"{sum(n.is_other_private_name() for n in ns)} other private names")
    if tests:
        print(f"\nnot read, test code in a file of its own: {', '.join(sorted(tests))}")
    if unowned:
        print("\nowned by no unit:")
        for rel in unowned:
            print(f"    {rel}")
        return 1
    print("\nevery file has a unit")
    return 0


if __name__ == "__main__":
    sys.exit(main())
