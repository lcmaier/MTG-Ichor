#!/usr/bin/env python3
"""
check_parallel_bodies - one operation done by two bodies in a swept unit.

The name and comment sweep consolidated its first four units in #344
(`plans/handoffs/name-and-comment-sweep.md`, **Consolidation, the four swept
units**), and this holds what it consolidated. Seven cast helpers in `test_support/`
each did one cast with a different subset of its parts, and nothing that read
one name or one body at a time saw it: the bodies were short, worded
differently and named differently.

    python plans/check_parallel_bodies.py                  # exit 1 on a family or copy with no verdict
    python plans/check_parallel_bodies.py --test-helpers   # a reading list of test files' helpers, never a failure

**What it reads.** The functions and methods of the four units in `UNITS`,
`#[cfg(test)]` items and `tests.rs` files aside. `UNITS` does not grow with
the sweep: the family rule was calibrated on test helpers, and with `types`
in `UNITS` it roots no family, and with `engine` it joins none of the
`*_reads` walks that four engine files each define. The engine's copies are
`similar_functions.py`'s to list.

**The two rules.**

- **A family**: two or more of a unit's functions that each make the same
  rare call themselves. A call here is a method call to a function the crate
  defines, other than a method of the unit's own. It is rare when at most
  `RARE` of the unit's functions make it. A function that reaches the call
  through a sibling is a spelling over the sibling's body, and is not in the
  family.
- **A copy**: two of a unit's functions with one body from the brace:
  their names, signatures, comments and indentation aside.

Each family and copy has a row in `plans/parallel-bodies.md`, saying why it is
kept. A family that is one operation is folded instead, and its row goes with
it. The check fails on a family or copy with no row, and on a row whose
members are not the family's today, so a body that joins a family fails the PR
that writes it.

**What it leaves out, and why.** Fixtures, and any function that builds a
card with `CardDataBuilder`, are read for copies only: each is a card, and two
cards that use one authoring word are the vocabulary working. A
value built by a struct literal or an enum variant roots no family: nearly
every function builds one, so a literal's type would make families that say
nothing. That is a choice for precision, and what it costs is two literals
that hold the same values in different bodies, which the fresh reader of a
unit's surface is there to find. The test files are not gated. Joined to `test_support/`'s families,
nearly every new helper that scripts a choice would change one (the owner,
2026-12-06, #344), so `--test-helpers` lists them for the test folder's own
pass instead, and a helper copied word for word stays `check_test_helpers.py`'s.

**`RARE` is 7**, the smallest that holds the controls, each run on the tree
before its fold (2026-12-06, #344). Before the cast fold, the three cast
helpers that each called `cast_spell` are a family; with `--test-helpers`,
the four test files' own casts join it. Before #344 folded the copies #343's
review found by hand, `--test-helpers` lists all but the `is_resumable` pair,
whose call no `test_support/` function makes: the resolve pair's
`resolve_effect` has seven callers in `test_support/`, so six would miss it.
"""

import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from rust_source import code_only, functions, test_items  # noqa: E402

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "mtgsim/src"
TESTS = ROOT / "mtgsim/tests"
LEDGER = ROOT / "plans/parallel-bodies.md"
TEST_SUPPORT = "test_support"
#: The four units #344 consolidated, each a folder under `mtgsim/src`, and
#: whether it is read for families (fixtures are cards, read for copies only).
UNITS = {
    "decision": True,
    "cards/authoring": True,
    "cards/fixtures": False,
    TEST_SUPPORT: True,
}
RARE = 7
#: Names the crate defines that are also std's, so a call to one is as likely
#: std's: the crate's `next` or `len` says nothing a family could share.
STD = set("""new from into default clone fmt eq ne hash cmp partial_cmp len is_empty iter iter_mut into_iter
next get get_mut insert remove contains contains_key push pop extend first last map filter find position any
all count sum max min take skip as_ref as_mut to_string to_owned as_str unwrap expect unwrap_or ok err is_some
is_none and_then add sub index deref drop write flush entry keys values retain sort dedup clear split join
trim chars lines""".split())
CALL = re.compile(r"\.\s*([a-z_]\w*)\s*(?:::<[^>]*>)?\s*\(")
STRING = re.compile(r'"(?:[^"\\]|\\.)*"')
RETURNS_A_CARD = re.compile(r"->\s*(?:Arc<\s*)?CardData\b")


def read(folder: Path, root: Path) -> list:
    """Every non-test function under `folder`, methods included."""
    out = []
    for path in sorted(folder.rglob("*.rs")):
        if path.name == "tests.rs" or "/tests/" in path.relative_to(folder).as_posix():
            continue
        spans = test_items(code_only(path.read_text(encoding="utf-8")))
        for f in functions(path, root):
            if not f.is_test and not any(a <= f.line <= b for a, b in _lines(path, spans)):
                out.append(f)
    return out


def _lines(path: Path, spans: list) -> list:
    """`test_items`' offsets as line numbers."""
    text = path.read_text(encoding="utf-8")
    return [(text.count("\n", 0, a) + 1, text.count("\n", 0, b) + 1) for a, b in spans]


def member(f, unit: str) -> str:
    """How a ledger row names `f`: its file under the unit's folder, its impl's type, its name."""
    where = f.path.split(f"mtgsim/src/{unit}/", 1)[-1] if f.path.startswith("mtgsim/src/") else f.path
    return f"{where}::{f.owner + '::' if f.owner else ''}{f.name}"


def calls(f) -> set:
    """The methods `f`'s body calls itself."""
    body = STRING.sub('""', f.body[f.body.find("{"):])
    return {m.group(1) for m in CALL.finditer(body)} - STD


def builds_a_card(f) -> bool:
    """A card's definition, read for copies only, as fixtures are: it returns
    the card. A helper that builds a throwaway card to do something else with
    it is read as any helper is."""
    return "CardDataBuilder::new" in f.body and RETURNS_A_CARD.search(f.body[:f.body.find("{")]) is not None


def families(fns: list, crate: set, attached: list = ()) -> dict:
    """{frozenset of calls: frozenset of members}: each rare call's makers, two
    or more, calls with the same makers merged. Rarity counts `fns` alone;
    an `attached` function joins the family of any rare call it makes."""
    own_methods = {f.name for f in fns if f.is_method}
    fns = [f for f in fns if not builds_a_card(f)]
    attached = [f for f in attached if not builds_a_card(f)]
    made = {id(f): calls(f) & crate - own_methods for f in list(fns) + list(attached)}
    rarity = Counter(c for f in fns for c in made[id(f)])
    makers = defaultdict(set)
    for f in list(fns) + list(attached):
        for c in made[id(f)]:
            if 0 < rarity[c] <= RARE:
                makers[c].add(f)
    merged = defaultdict(set)
    for c, fs in makers.items():
        if len(fs) >= 2:
            merged[frozenset(fs)].add(c)
    return {frozenset(cs): fs for fs, cs in merged.items()}


def copies(fns: list) -> list:
    """Each body two or more of `fns` share, as their list. The body starts at
    its brace, so two whose signatures differ, and whose bodies do not, are
    one."""
    by_body = defaultdict(list)
    for f in fns:
        by_body[f.body[f.body.find("{"):]].append(f)
    return [fs for fs in by_body.values() if len(fs) >= 2]


def found() -> dict:
    """{(unit, call): set of members} for every family and copy in the swept units."""
    crate = {f.name for f in read(SRC, ROOT)}
    out = {}
    for unit, read_families in UNITS.items():
        fns = read(SRC / unit, ROOT)
        if not fns:
            return {}
        if read_families:
            for cs, fs in families(fns, crate).items():
                out[(unit, ", ".join(f"`{c}`" for c in sorted(cs)))] = {member(f, unit) for f in fs}
        for fs in copies(fns):
            out[(unit, "copy of " + member(fs[0], unit))] = {member(f, unit) for f in fs}
    return out


ROW = re.compile(r"^\|\s*`([^`]+)/`\s*\|\s*(.+?)\s*\|\s*(.+?)\s*\|\s*(.*?)\s*\|\s*$")


HEADER = "| Unit | Call | Members | Kept because |"


def ledger() -> dict | None:
    """{(unit, call): (members, reason)} from the ledger's table; None when
    the table's header is gone."""
    text = LEDGER.read_text(encoding="utf-8")
    if HEADER not in text:
        return None
    rows = {}
    for line in text.splitlines():
        m = ROW.match(line)
        if m:
            unit, call, members, reason = m.groups()
            rows[(unit, call)] = ({x.strip(" `") for x in members.split(",")}, reason)
    return rows


def row(unit: str, call: str, members: set) -> str:
    return f"| `{unit}/` | {call} | {', '.join(f'`{x}`' for x in sorted(members))} |  |"


def test_helpers() -> int:
    """The reading list: test files' helpers joined to test_support's families."""
    crate = {f.name for f in read(SRC, ROOT)}
    own = read(SRC / TEST_SUPPORT, ROOT)
    helpers = [f for p in sorted(TESTS.rglob("*.rs")) for f in functions(p, ROOT)
               if not f.is_test and not f.is_method]
    listed = []
    for cs, fs in families(own, crate, helpers).items():
        theirs = sorted((f for f in fs if f.path.startswith("mtgsim/tests/")), key=lambda f: (f.path, f.line))
        if theirs:
            ours = sorted(member(f, TEST_SUPPORT) for f in fs if not f.path.startswith("mtgsim/tests/"))
            listed.append((len(theirs), sorted(cs), ours, theirs))
    print(f"test helpers: {len(helpers)} helpers joined to test_support's {len(own)} functions; "
          f"{len(listed)} families hold one or more\n")
    for n, cs, ours, theirs in sorted(listed, key=lambda r: (-r[0], r[1])):
        print(f"{', '.join(cs)}: test_support's {', '.join(ours) or '(none)'}; {n} helper(s):")
        for f in theirs:
            print(f"    {f.path}:{f.line}  {f.name}")
    return 0


def main() -> int:
    if "--test-helpers" in sys.argv:
        return test_helpers()
    now, rows = found(), ledger()
    if not now or rows is None:
        print("parallel bodies: a swept unit has no functions, or the ledger no table; "
              "the layout this gate reads has changed.")
        return 2
    missing = [(k, v) for k, v in now.items() if k not in rows]
    changed = [(k, now[k], rows[k][0]) for k in now if k in rows and now[k] != rows[k][0]]
    unreasoned = [k for k in now if k in rows and not rows[k][1]]
    stale = [k for k in rows if k not in now]
    print(f"parallel bodies: {len(now)} families and copies in {len(UNITS)} swept units, "
          f"{len(rows)} rows in {LEDGER.relative_to(ROOT).as_posix()}")
    if not (missing or changed or unreasoned or stale):
        print("\nevery family and copy has a verdict, and every row is a family or copy today.")
        return 0
    if missing:
        print(f"\n{len(missing)} with no row. Fold each that is one operation into one body; "
              "give the rest a row saying why they stay:\n")
        for (unit, call), members in missing:
            print(row(unit, call, members))
    if changed:
        print(f"\n{len(changed)} whose members changed:\n")
        for (unit, call), now_members, then in changed:
            print(f"  {unit}/ {call}: joined {sorted(now_members - then) or '-'}, left {sorted(then - now_members) or '-'}")
    if unreasoned:
        print(f"\n{len(unreasoned)} row(s) with no reason:\n")
        for unit, call in unreasoned:
            print(f"  {unit}/ {call}")
    if stale:
        print(f"\n{len(stale)} row(s) whose family or copy is gone; delete each:\n")
        for unit, call in stale:
            print(f"  {unit}/ {call}")
    return 1


if __name__ == "__main__":
    sys.exit(main())
