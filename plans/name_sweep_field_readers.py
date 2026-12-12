"""
name_sweep_field_readers - who reads each field of a sweep unit's enums, so
a field that is the wrong shape is found before anyone names it.

Not a gate in the `check_*.py` family, and it finds no defect: it is run
before a unit's word page, and deleted with
`plans/handoffs/name-and-comment-sweep.md` when the sweep ends. `decision/`
went four rounds of names for `SelectRecipients::recipient` before anyone
asked who read it: it held a card's whole description, and its one reader
took one fact from it. One run of this lists that field first. (The
`decision/` names in this text are the ones that unit's word page began
with; its renames and reshapes have since moved each.)

For each payload of each variant of each `pub enum` the unit declares, a
named field or a tuple variant's place, it counts every pattern that matches
the variant and sorts what the pattern does with the payload:

- **whole**: bound to a name, so the reader has all of it.
- **in part**: matched against an arm or a value
  (`recipient: EffectRecipient::Choose(..)`).
- **skipped**: `_`, or left to `..`.

Readers are counted in three classes, since only the first shows that the
engine or a client uses the payload:

- **code**: the engine and its clients.
- **stand-ins**: the players that stand in for a person, `STAND_INS` below.
- **tests**: a test file, or an item under `#[cfg(test)]`.

It flags a payload **no reader**, when no code takes it whole or in part,
and **one fact**, when code only ever takes it in part and always against
the same arm. Code that matches two or more of its arms reads all of it, a
case at a time, and is not flagged.

It flags a payload **a filler only tests write**, when the value tests most
often give it, twice or more, says nothing (it holds a `None`, an empty
list, a default: `NOTHING` below) and its text is written nowhere in the
engine's or a client's code, in any position. The type may hold that value only so a test
can leave the payload out, which no engine type does (the owner, #346: an
ability's label was `AbilityUiLabel(None)` in tests alone, beside an `eq`
that ignored it). A bare `None` is never one, since code writes `None`
somewhere: whether the engine ever gives this payload a `None` is a question
a local's name cannot answer here.

**A flag is a candidate, never a verdict** (the owner, 2026-12-11: "surely
`OrderTriggers::tier` and `Vote::vote_count` will eventually graduate out of
test-only code"). The session reads each flagged payload with the evidence
printed beside it and gives it one of five verdicts. The first three go on
the unit's first page as questions of shape, ahead of any name, and the
last two stay with nothing asked:

- *one fact of a bigger type*: its readers want one fact, and the payload
  holds more (`SelectRecipients::recipient`).
- *repeats what its reader already has*: an argument of the same call, or
  another payload (`OrderTriggers::player`).
- *never varies, and no rule gives it another value*.
- *rules data waiting for a reader*: a rule says what it is, and no client
  shows it yet (`OrderTriggers::tier`, CR 603.3b's two tiers), or no card
  gives it a second value yet (`Vote::vote_count`, always 1 until an effect
  grants a second vote). Its doc says what it holds.
- *what tells two values apart*: an identity that `==` reads and no pattern
  does (`ReplacementOption::Ability::ability`, which a replay finds its
  option by).

The evidence: how code builds it (`always 1`), whether a test names its
value or reads it, whether a stand-in reads it, whether code reads the
payload of the same name on another variant, whether its variant's doc
writes its name and cites a rule, and whether its enum derives `PartialEq`.

    python plans/name_sweep_field_readers.py decision       # the flagged payloads
    python plans/name_sweep_field_readers.py decision -v    # every payload, and each flagged one's sites

**What it cannot tell.** It matches text. A variant is found as
`Enum::Variant`, and as `Self::Variant` in the enum's own file, so a use
through `use Enum::*` is missed. A pattern is told from a construction by
what follows it or a group around it (`=>`, `|`, a guard, `=`), by
`matches!` or `if let` before it on its line, or by a `..` inside it; a
construction inside such a group counts as a pattern, which `-v` shows. A
comparison reads a payload and is not counted. A payload bound whole
and then never used compiles only with a leading `_`, which counts as
skipped. A struct's fields are read as `.field`, which text cannot tie to a
type, so structs are not counted.
"""

import re
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import name_sweep_coverage as coverage  # noqa: E402
from rust_source import _closing, _doc_above, _split_top, code_only, test_files, test_items  # noqa: E402

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace", newline="\n")

ROOT = coverage.ROOT
TREES = (*coverage.TREES, "mtgsim/tests", "devgui/tests")
#: The players that stand in for a person. The scripted provider is declared
#: beside the trait and matches a question by its variant alone, so it reads
#: no payload and needs no entry.
STAND_INS = ("mtgsim/src/autopilot/random.rs", "mtgsim/src/test_support/")
ENUM = re.compile(r"(?m)^pub(?:\([^)]*\))?\s+enum\s+([A-Z]\w*)")
DERIVES_EQ = re.compile(r"#\[derive\([^)]*\bPartialEq\b[^)]*\)\]\s*(?:#\[[^\]]*\]\s*)*$")
VARIANT = re.compile(r"(?m)^ {4}([A-Z]\w*)\s*([{(])")
BINDING = re.compile(r"(?:ref\s+|mut\s+)*[a-z]\w*")
#: A value a test writes where it has nothing to say.
FILLER = re.compile(r"UNASSIGNED|::Implicit\b|::zero\(\)|Vec::new\(\)|vec!\[\]|Default::default\(\)")
#: A value that says nothing, whoever writes it: a filler, an absent option, an empty text.
NOTHING = re.compile(FILLER.pattern + r'|\bNone\b|String::new\(\)|""')
#: The code outside tests, each file's whitespace collapsed: `count` fills it.
ENGINE_TEXT: list[str] = []
CLASSES = ("code", "stand-ins", "tests")


class Payload:
    """One named field or tuple place of a variant, and what was counted."""

    def __init__(self, enum, variant, key, label, doc, compared):
        self.enum, self.variant, self.key, self.label, self.compared = enum, variant, key, label, compared
        self.arms = set()
        self.named_in_doc = isinstance(key, str) and f"`{key}`" in doc
        self.rule = re.search(r"CR \d{3}(?:\.\d+[a-z]?)?", doc)
        self.reads = {c: {"whole": 0, "in part": 0, "skipped": 0} for c in CLASSES}
        self.built = {c: [] for c in CLASSES}
        self.sites = []

    def name(self) -> str:
        return f"{self.enum}::{self.variant}.{self.label}"

    def flag(self) -> str:
        code = self.reads["code"]
        if not code["whole"]:
            if not code["in part"]:
                return "no reader"
            if len(self.arms) == 1:
                return "one fact"
        return "a filler only tests write" if self.filler_only_tests_write() else ""

    def filler_only_tests_write(self) -> tuple[str, int, int] | None:
        """(the value, the times tests write it, the times tests write any)
        when the value tests most often give the payload says nothing and no
        code writes it anywhere."""
        written = [" ".join(value.split()) for value in self.built["tests"]]
        if not written:
            return None
        value, times = Counter(written).most_common(1)[0]
        if times < 2 or not NOTHING.search(value) or any(value in text for text in ENGINE_TEXT):
            return None
        return value, times, len(written)

    def evidence(self, same_name: list) -> list[str]:
        """What to weigh the flag against. `same_name` is the payloads of
        its enum's other variants that have its name."""
        out = []
        read_elsewhere = [p.variant for p in same_name if p.reads["code"]["whole"]]
        if read_elsewhere:
            out.append(f"code reads `{self.label}` on {', '.join(read_elsewhere)}")
        values = sorted(set(self.built["code"]))
        if len(values) == 1 and re.fullmatch(r"\d+|true|false|None", values[0]):
            out.append(f"always `{values[0]}`")
        stand_in = self.reads["stand-ins"]
        if stand_in["whole"] + stand_in["in part"]:
            out.append("a stand-in reads it")
        tests = self.reads["tests"]
        named = sum(1 for v in self.built["tests"] if not FILLER.search(v))
        if tests["whole"] + tests["in part"] or named:
            out.append(f"tests read it {tests['whole'] + tests['in part']} times and name its value {named} of {len(self.built['tests'])}")
        elif self.built["tests"]:
            out.append(f"tests fill it {len(self.built['tests'])} times and never name its value")
        if self.rule:
            out.append(f"its variant's doc cites {self.rule.group(0)}" + (" and writes its name" if self.named_in_doc else ""))
        if self.compared:
            out.append("its enum derives PartialEq, so a comparison reads it")
        if filler := self.filler_only_tests_write():
            out.append(f"tests write `{filler[0]}` {filler[1]} of {filler[2]} times, and no code writes it anywhere")
        return out


def declared(unit: int) -> list[tuple[str, str, dict]]:
    """(file, enum, {variant: (bracket, [Payload])}) for each `pub enum` the unit's files declare."""
    out = []
    for tree in coverage.TREES:
        for p in sorted((ROOT / tree).rglob("*.rs")):
            rel = p.relative_to(ROOT).as_posix()
            if coverage.unit_of(rel) != unit:
                continue
            text = p.read_text(encoding="utf-8")
            code, lines = code_only(text), text.splitlines()
            for enum in ENUM.finditer(code):
                open_at = code.find("{", enum.end())
                compared = bool(DERIVES_EQ.search(code[max(0, enum.start() - 400):enum.start()]))
                body = code[open_at:_closing(code, open_at) + 1]
                variants = {}
                for v in VARIANT.finditer(body):
                    start = v.end() - 1
                    inner = body[start + 1:_closing(body, start)]
                    doc = _doc_above(lines, code.count("\n", 0, open_at + v.start(1)) + 1)
                    parts = [part for _, part in _split_top(inner)]
                    if v.group(2) == "{":
                        names = [part.split(":")[0].split()[-1] for part in parts if ":" in part]
                        payloads = [Payload(enum.group(1), v.group(1), name, name, doc, compared) for name in names]
                    else:
                        payloads = [Payload(enum.group(1), v.group(1), i, f"{i} ({' '.join(part.split())})", doc, compared) for i, part in enumerate(parts)]
                    variants[v.group(1)] = (v.group(2), payloads)
                if variants:
                    out.append((rel, enum.group(1), variants))
    return out


def _opener_around(code: str, at: int) -> int | None:
    """The `{` or `(` that encloses offset `at`, looked for a short way back."""
    depth = 0
    for i in range(at - 1, max(at - 600, -1), -1):
        if code[i] in ")}":
            depth += 1
        elif code[i] in "({":
            if depth == 0:
                return i
            depth -= 1
    return None


def is_pattern(code: str, start: int, end: int) -> bool:
    """Whether the group `code[start..=end]`, or a group around it, is a pattern."""
    before = code[code.rfind("\n", 0, start) + 1:start]
    if any(word in before for word in ("matches!(", "if let", "while let")):
        return True
    opener = code.find("{", start) if "{" in code[start:end + 1] else code.find("(", start)
    for _ in range(4):
        after = code[end + 1:end + 60].lstrip(" )\n\t")
        if after.startswith(("=>", "|", "if ")) or (after.startswith("=") and not after.startswith("==")):
            return True
        if ".." in [part for _, part in _split_top(code[opener + 1:end])]:
            return True
        opener = _opener_around(code, opener)
        if opener is None:
            return False
        end = _closing(code, opener)
    return False


def count(found: list) -> None:
    paths = sorted(p for tree in TREES for p in (ROOT / tree).rglob("*.rs"))
    test_paths = test_files(paths, ROOT)
    for p in paths:
        rel = p.relative_to(ROOT).as_posix()
        code = code_only(p.read_text(encoding="utf-8"), keep_strings=True)
        whole_file_is_tests = "/tests/" in rel or rel in test_paths
        spans = [] if whole_file_is_tests else test_items(code)
        if not whole_file_is_tests and "/test_support/" not in rel:
            kept, at = [], 0
            for a, b in sorted(spans):
                kept.append(code[at:a])
                at = max(at, b)
            ENGINE_TEXT.append(" ".join("".join(kept + [code[at:]]).split()))
        for decl_file, enum, variants in found:
            prefix = rf"(?:{enum}|Self)" if rel == decl_file else enum
            for m in re.finditer(rf"\b{prefix}::([A-Z]\w*)\s*([{{(])", code):
                if m.group(1) not in variants or variants[m.group(1)][0] != m.group(2):
                    continue
                payloads = variants[m.group(1)][1]
                start = m.end() - 1
                end = _closing(code, start)
                inner = code[start + 1:end]
                parts = [part for _, part in _split_top(inner)]
                pattern = is_pattern(code, m.start(), end)
                in_tests = whole_file_is_tests or any(a <= m.start() < b for a, b in spans)
                reader = "tests" if in_tests else "stand-ins" if rel.startswith(STAND_INS) else "code"
                site = f"{rel}:{code.count(chr(10), 0, m.start()) + 1}"
                given = {}
                if m.group(2) == "{":
                    for part in parts:
                        name, _, value = part.partition(":")
                        given[name.strip()] = value.strip() or name.strip()
                elif ".." not in parts:
                    given = dict(enumerate(parts))
                else:
                    given = dict(enumerate(parts[:parts.index("..")]))
                for payload in payloads:
                    value = given.get(payload.key)
                    if not pattern:
                        if value is not None:
                            payload.built[reader].append(value)
                            payload.sites.append(f"{site}  built {reader}: {value}")
                        continue
                    did = "skipped" if value is None or value.startswith("_") else "whole" if BINDING.fullmatch(value) else "in part"
                    payload.reads[reader][did] += 1
                    if did == "in part" and reader == "code":
                        payload.arms.add(re.split(r"[({\s]", value, maxsplit=1)[0])
                    if did != "skipped":
                        payload.sites.append(f"{site}  {did}, {reader}: {value}")


def main() -> int:
    args = [a for a in sys.argv[1:] if a != "-v"]
    verbose = "-v" in sys.argv
    units = [i for i, (title, _, _) in enumerate(coverage.UNITS) if args and args[0].lower() in title.lower()]
    if len(args) != 1 or len(units) != 1:
        print("usage: python plans/name_sweep_field_readers.py UNIT [-v]   (UNIT is text one unit's title holds)", file=sys.stderr)
        return 2
    found = declared(units[0])
    count(found)
    payloads = [p for _, _, variants in found for _, group in variants.values() for p in group]
    flagged = [p for p in payloads if p.flag()]
    print(f"{coverage.UNITS[units[0]][0]}: {len(payloads)} payloads in {len(found)} enums, {len(flagged)} to read")
    for p in payloads if verbose else flagged:
        code = p.reads["code"]
        print(f"  {p.name()}: code takes it whole {code['whole']}, in part {code['in part']}, skips it {code['skipped']}"
              + (f"  [{p.flag()}]" if p.flag() else ""))
        if p.flag():
            same_name = [q for q in payloads if q is not p and q.enum == p.enum and q.key == p.key and isinstance(p.key, str)]
            for line in p.evidence(same_name):
                print(f"      {line}")
            if verbose:
                for site in p.sites:
                    print(f"      at {site}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
