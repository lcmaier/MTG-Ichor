"""
name_sweep_sample - the closing sample of a swept unit: names drawn by seed,
each at a real use, for the owner to read.

Not a gate in the `check_*.py` family: it is the sweep's measure of a unit,
deleted with `plans/handoffs/name-and-comment-sweep.md` when the sweep ends
(**When a unit is done**). A unit is done when the owner reads a draw and the
misses clear the bar, so this prints what the owner reads and decides nothing.

    python plans/name_sweep_sample.py decision --seed 1861               # 60 names, as markdown
    python plans/name_sweep_sample.py decision --seed 1861 --skip 60 --count 35   # the next 35 down the same order
    python plans/name_sweep_sample.py decision --seed 1861 --list        # the drawn names alone
    python plans/name_sweep_sample.py decision --seed 1861 --html        # the 60 as one page
    python plans/name_sweep_sample.py decision --seed 1861 --bar 3 --to-the-bar   # as many as a 3% bar asks

**The draw.** The unit's inventory as `name_sweep_coverage.py` lists it,
public names, private functions and the other private names, ordered by a
hash of the seed, the unit's title and each name. `--skip` and `--count` read
on down the same order, so a second draw never repeats the first.

**Each kind in its share** (the owner, 2026-12-10). The first draw's misses
were all fields and variants, and a draw where every name is as likely can
give a kind few names by luck. So the four kinds, fields, variants,
functions, and types and constants, each keep the seed's order and are
spread evenly down the whole one: any stretch holds each kind in the share
it has of the unit, to within a name or two. A name renamed between two
draws takes a new place in its kind, and each name of that kind between its
old place and its new one moves a step, so a draw is read on only over an
unchanged unit. `--uniform` is the order before that, for the draw made in it.

**What a result says**, printed with every draw. A sample measures the
unit and finds no name: the chance a given poor name is drawn is the share
read. So for none, one and two names marked it says how many poor names can
be left: the number as likely as not, and the number at 19 chances in 20.
Both are exact counts over the unit's size, how likely so few would be
marked were there more. Then how many names `--bar` asks: the fewest read
with none marked, with one and with two, that put the unit under the bar at
19 in 20. A small unit needs fewer than a large one, since the names read
are no longer among those left.

**The whole read** (the owner, 2026-12-12, after `decision/`'s third draw).
`--whole` is no draw: it shows every name of the unit in the order its files
declare them, so an enum's variants and a struct's fields sit together.
`--read-already FILE` leaves out the names FILE lists, the `--list` of each
draw the owner has read; a name renamed since is not in it and is shown.
`--skip` and `--count` cut the read into sittings, and a number holds for as
long as the unit's names do. A name removed or added by a round moves every
position after it, and a number the owner has read does not move:
`--first-number N` numbers a sitting from N, where the last one ended, in
place of from `--skip` plus one. The seed only picks among equal uses.

    python plans/name_sweep_sample.py decision --seed corvo --whole --read-already plans/handoffs/name-sweep-read-decision.txt --count 60 --html

**The seed** is the owner's, named after the PR's last commit that touches a
name and new for every draw: a seed known while the names are written is a
list of the names to polish. From the draw on, a session changes this script
and no drawn name.

**The site.** A use of the name outside its own declaration and outside a
`use`: a call, a path, a match arm, a literal. A use that can only be this
name's comes first, then a call before a function named as a value, then a
line that is not one of an or-pattern's list, then a use outside the
declaring folder, where a reader who does not live there meets the name,
then code outside tests, and the seed picks among equals. A name used
nowhere is shown at its declaration and says so. The lines are the source's
own, three each side, comments included, as a diff shows them.

**What is folded.** The use is read cold, so the answers sit below it and
closed: the doc sentence with where the name is declared, and the name's own
declaration. A use in the declaring file is cut so that it shows none of the name's
own doc comment. `--html` writes one page whose folds open on a click, for a
reader that shows markdown's `<details>` open or as text.

**A function's insides.** A drawn function or method is also shown whole,
its signature and its body's first `BODY` lines, since a parameter or a local
is read nowhere else: a call names neither. Each function is as likely as any
other name and all of its insides are read, so parameters and locals are read
in their own share of the unit's names with no ratio chosen. The item is
still the drawn name, and it fails on any name inside it.

**Every other name's declaration** (the owner, 2026-12-29, on a struct shown
with a doc sentence and nothing else: "it feels like the numbers in this
sample that have function bodies are chosen completely arbitrarily"). A type
shows its definition, a variant what it carries, a field its type, a
variant's field its variant, a constant its type and value, each the
source's own lines and the first `BODY` of them. A definition shows the docs
of its fields and variants, which a later item may draw: the fold is opened
after the use is read, and that item is then read with its answer seen.

**A test shown says what else there is.** A method name two types share is
this type's for sure only where its receiver is declared as the type a few
lines up, and that use comes first though it sits in a test. The line above
it then counts the lines outside tests that may use the name, and how many
of those sit outside its own file, so a name shown in a test is not read as
one only tests call. The count is of text matches: another type's field or
method of the same name is in it.

**What it cannot tell.** It matches text, not types. A use is sure when its
text names the owner: `Enum::Variant`, a field inside `Enum::Variant { .. }`
or `Struct { .. }`, a `.field` whose receiver is declared as the struct a few
lines up, a name the tree declares once, a function called in a file that
imports its module and declares none of that name. Any other is listed on
stderr as unsure, and the session reads each of those before the owner reads
the draw. A wrong site is this script's to fix; where every use the script
finds is another item's, `--at-declaration 12,40` shows those numbers at
their declarations, and the name has no caller.
"""

import argparse
import hashlib
import html
import random
import re
import sys
from collections import Counter, namedtuple
from fractions import Fraction
from math import ceil, comb
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import name_sweep_coverage as coverage  # noqa: E402
from rust_source import USE_OR_MOD, _closing, _doc_above, _split_top, code_only, test_files, test_items  # noqa: E402

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace", newline="\n")

ROOT = coverage.ROOT
USES = ("mtgsim/src", "mtgsim/tests", "devgui/src", "devgui/tests")
AROUND = 3
#: How far above a `.field` its receiver's declaration may sit and still vouch for it.
NEAR = 40
#: Method names the standard library's collections, options and strings also have.
ALSO_STD_METHODS = frozenset(
    "is_empty len iter get contains push pop insert remove clear first last clone eq fmt next take extend "
    "join to_string into_iter is_some is_none any all find position sum count min max map filter".split())
#: The lines of a drawn function shown, signature first. Five of the two
#: swept units' 714 functions run longer.
BODY = 40
DECLARES = re.compile(r"\b(?:fn|struct|enum|union|trait|type|const|static)\s+([A-Za-z_]\w*)")
#: A path through a type, `PlayerWord::Cast`: its last segment is a variant or
#: an associated item, never the type of that name.
THROUGH_A_TYPE = re.compile(r"\b[A-Z]\w*::$")
ITEM_HEADER = re.compile(r"\b(?:struct|enum|union|impl|trait|fn)\b")
KIND_WORD = {"fn": "function", "method": "method", "struct": "struct", "enum": "enum", "union": "union",
             "trait": "trait", "type": "type alias", "const": "constant", "static": "static",
             "variant": "variant", "field": "field"}


class Source:
    """One `.rs` file: its lines, its code with comments and strings blanked,
    and which lines are test code."""

    def __init__(self, path: Path, test_files: set):
        self.rel = path.relative_to(ROOT).as_posix()
        text = path.read_text(encoding="utf-8")
        self.lines = text.splitlines()
        self.text = code_only(text)
        self.code = self.text.splitlines()
        self.is_test_file = self.rel in test_files or "/tests/" in self.rel
        self.folder = self.rel.rsplit("/", 1)[0]
        self.test_lines = set()
        for a, b in test_items(self.text):
            self.test_lines.update(range(self.line_at(a), self.line_at(b) + 1))
        # The lines of each `use` and `mod`, a braced list's among them, and the words they name.
        self.import_lines, self.imports = set(), set()
        for m in USE_OR_MOD.finditer(self.text):
            self.import_lines.update(range(self.line_at(m.start()), self.line_at(m.end()) + 1))
            self.imports.update(re.findall(r"\w+", m.group(0)))
        self.declares = {m.group(1) for m in DECLARES.finditer(self.text)}

    def line_at(self, offset: int) -> int:
        return self.text.count("\n", 0, offset) + 1

    def is_test(self, line: int) -> bool:
        return self.is_test_file or line in self.test_lines


def sources() -> list:
    paths = sorted(p for tree in USES if (ROOT / tree).exists() for p in (ROOT / tree).rglob("*.rs"))
    tests = test_files(paths, ROOT)
    return [Source(p, tests) for p in paths]


def unit_names(want: str) -> tuple:
    """(the unit's title, its inventory) for the one unit whose title holds `want`."""
    hits = [i for i, (title, _, _) in enumerate(coverage.UNITS) if want.lower() in title.lower()]
    if len(hits) != 1:
        sys.exit(f"{want!r} names {len(hits)} units; name one: " + "; ".join(t for t, _, _ in coverage.UNITS))
    paths = sorted(p for tree in coverage.TREES for p in (ROOT / tree).rglob("*.rs"))
    tests = test_files(paths, ROOT)
    names = []
    for p in paths:
        rel = p.relative_to(ROOT).as_posix()
        if rel not in tests and coverage.unit_of(rel) == hits[0]:
            names += coverage.inventory(rel, p.read_text(encoding="utf-8"))
    return coverage.UNITS[hits[0]][0], names


def braced(n, src: Source, head: str):
    """The lines where the field `n` is named inside the braces after `head`,
    a literal's or a pattern's path."""
    field = re.compile(rf"(?:ref\s+|mut\s+)*{re.escape(n.name)}\b\s*(?::(?!:)|$)")
    for m in re.finditer(head + r"\s*\{", src.text):
        before = src.text[src.text.rfind("\n", 0, m.start()) + 1 : m.start()]
        if ITEM_HEADER.search(before):
            continue
        opening = m.end() - 1
        body = src.text[opening + 1 : _closing(src.text, opening)]
        for offset, part in _split_top(body):
            if field.match(part):
                yield src.line_at(opening + 1 + offset)


def dotted(n, src: Source, call: bool = False):
    """(unsure, line) for each `.field` read, or with `call` each `.method(`
    call: sure when the receiver is declared as the owner within `NEAR` lines
    above, or is `self` in the owner's own `impl`."""
    owner, name = re.escape(n.owner), re.escape(n.name)
    access = re.compile(rf"\b([a-z_]\w*)\.{name}" + (r"\s*(?:::<[^>]*>)?\(" if call else r"\b(?!\s*\()"))
    for k, code in enumerate(src.code, 1):
        for m in access.finditer(code):
            receiver = re.escape(m.group(1))
            above = src.code[max(0, k - 1 - NEAR) : k]
            if m.group(1) == "self":
                impls = [line for line in src.code[:k] if re.match(r"\s*(?:unsafe\s+)?impl\b", line)]
                sure = bool(impls) and re.search(rf"\b{owner}\b", impls[-1]) is not None
            else:
                declared = re.compile(rf"\b{receiver}\s*:\s*&?\s*(?:'\w+\s+)?(?:mut\s+)?{owner}\b"
                                      rf"|\blet\s+(?:mut\s+)?{receiver}\s*=\s*{owner}\b")
                sure = any(declared.search(line) for line in above)
            yield (not sure, k)


def uses(n, src: Source, declared: Counter):
    """(unsure, how far from a plain use, line) for each use of `n` in `src`.
    `declared` counts each name the tree declares, a variant's among them."""
    name = re.escape(n.name)
    once = declared[n.name] <= 1
    # The using file sits in the name's folder or imports it. The folder and not the file's stem:
    # `trace` is `state/trace.rs` and `test_support/trace.rs`.
    home = Path(n.path).parent
    imported = src.folder == home.as_posix() or home.name in src.imports
    if n.kind == "field":
        parts = n.owner.split("::")
        if len(parts) == 2:
            for k in braced(n, src, rf"\b{re.escape(parts[0])}::{re.escape(parts[1])}"):
                yield (False, 0, k)
        else:
            for k in braced(n, src, rf"\b{re.escape(n.owner)}"):
                yield (False, 0, k)
            for unsure, k in dotted(n, src):
                yield (unsure, 1, k)
        return
    if n.kind == "variant":
        tried = [(False, rf"\b{re.escape(n.owner)}::{name}\b"), (True, rf"(?<![\w:]){name}\b")]
    elif n.kind == "method":
        # A method name two types share is this owner's where the file names the owner or imports its module.
        vouched = once or imported or re.search(rf"\b{re.escape(n.owner)}\b", src.text) is not None
        tried = [(False, rf"\b{re.escape(n.owner)}::{name}\b"), (not vouched, rf"\.{name}\s*(?:::<[^>]*>)?\(")]
        if not once:
            # Two types declare a method of this name, and a file can name both: `ctx.effect_source()` in a
            # file that imports `DecisionOption` is `ResolutionContext`'s. A call whose receiver is declared
            # as this owner comes before the rest.
            for unsure, k in dotted(n, src, call=True):
                if not unsure:
                    yield (False, 0, k)
        if n.name in ALSO_STD_METHODS:
            # `found.is_empty()` on a `Vec` in a file that imports the owner's module is not the
            # owner's `is_empty`, so such a call is this method's only where its receiver says so.
            tried = tried[:1]
            for unsure, k in dotted(n, src, call=True):
                yield (unsure, 1, k)
    elif n.kind == "fn":
        # A file that imports the function's module, declares no function of that name and binds
        # no local or closure of it, calls this one.
        shadowed = (n.name in src.declares and src.rel != n.path) or re.search(
            rf"\blet\s+(?:mut\s+)?{name}\b|\|[^|\n]*\b{name}\b[^|\n]*\|", src.text) is not None
        vouched = (once or imported) and not shadowed
        # A call, then the function named as a value by its path. The bare word only in the
        # function's own file, where a table lists functions as values: elsewhere a local can share it.
        tried = [(not vouched, rf"(?<![\w.]){name}\s*(?:::<[^>]*>)?\("), (not vouched, rf"::{name}\b(?!\s*[(:])")]
        if src.rel == n.path:
            tried.append((not once or shadowed, rf"(?<![\w.:]){name}\b(?!\s*[(:!=])"))
    elif n.kind in ("struct", "enum", "union", "trait", "type"):
        # Where a type is written: after `:`, `->`, `&`, `<`, `impl`, `for`, or before `::`, `<`, `{`, `(`,
        # and a trait before the `for` of its `impl`.
        # A variant can share the word, so a type the tree declares twice is this one where it is imported.
        tried = [(not (once or imported), rf"(?:[:&<(,=|]|->|\bimpl\b|\bfor\b|\bas\b|\bdyn\b)\s*(?:mut\s+)?(?:'\w+\s+)?{name}\b"
                            rf"|\b{name}\s*(?:::|<|\{{|\()|\b{name}\s+for\b")]
    else:
        tried = [(not once, rf"\b{name}\b")]
    is_type = n.kind in ("struct", "enum", "union", "trait", "type")
    # A line that is the word and its payload alone declares a variant of that word.
    declares_a_variant = re.compile(rf"\s*{name}\s*(?:\{{[^}}]*\}}|\([^)]*\))?\s*,?\s*$")
    for weak, (unsure, pattern) in enumerate(tried):
        for k, code in enumerate(src.code, 1):
            if is_type and (declares_a_variant.match(code)
                            or (n.kind != "trait" and re.match(r"\s*(?:unsafe\s+)?impl\b", code))):
                continue
            for m in re.finditer(pattern, code):
                at = m.start() + m.group(0).find(n.name)
                if n.kind not in ("fn", "method", "variant") and THROUGH_A_TYPE.search(code[:at]):
                    continue
                yield (unsure, weak, k)
                break


def site(n, all_sources: list, declared: Counter, rng: random.Random):
    """(source, line, unsure, (how many lines outside tests may use it, how many
    of those outside its own file)) for one use of `n`, or None when it is
    used nowhere."""
    found = []
    home = n.path.rsplit("/", 1)[0]
    for src in all_sources:
        for unsure, weak, k in uses(n, src, declared):
            code = src.code[k - 1]
            if (src.rel == n.path and k == n.line) or k in src.import_lines:
                continue
            if any(m.group(1) == n.name for m in DECLARES.finditer(code)):
                continue
            in_a_list = code.lstrip().startswith("|")
            # `effect: CounterEffectKind::Replacement` reads as the field's declaration, its type
            # beside its name, so a use that binds the field or fills it from a local comes first.
            spells_its_type = n.kind == "field" and re.search(rf"\b{re.escape(n.name)}\s*:\s*&?\s*(?:\w+::)*[A-Z]\w*", code) is not None
            found.append(((unsure, weak, spells_its_type, in_a_list, src.folder == home, src.is_test(k)), src.rel, k))
    if not found:
        return None
    best = min(f[0] for f in found)
    rel, k = rng.choice(sorted({(rel, k) for rank, rel, k in found if rank == best}))
    outside_tests = {(rel, k) for rank, rel, k in found if not rank[-1]}
    in_other_files = sum(1 for rel, _ in outside_tests if rel != n.path)
    return next(s for s in all_sources if s.rel == rel), k, best[0], (len(outside_tests), in_other_files)


def first_sentence(doc: str) -> str:
    doc = " ".join(doc.split())
    end = re.search(r"\.(?:\s|$)", doc)
    return doc[: end.start() + 1] if end else doc


def doc_of(n, declared_in: Source) -> str:
    """`n`'s doc comment's first sentence. A field with none is explained, if it
    is, in its variant's or struct's doc comment, which names it in backticks,
    or for a variant's field in its enum's, which says once what a field on
    many variants is."""
    if n.kind != "field":
        doc = first_sentence(_doc_above(declared_in.lines, n.line))
        return f"Doc: {doc}" if doc else "Doc: none."
    in_a_variant = "::" in n.owner
    own_line, owner_line = n.line, n.line
    if in_a_variant:
        # Inventoried at its variant's line, so its own line is found below it.
        own_line = None
        own = re.compile(rf"^\s*{re.escape(n.name)}\s*:")
        for k in range(n.line + 1, min(len(declared_in.code), n.line + 80) + 1):
            if own.match(declared_in.code[k - 1]):
                own_line = k
                break
            if declared_in.code[k - 1].startswith("    }") or declared_in.code[k - 1].startswith("}"):
                break
    else:
        header = re.compile(rf"\b(?:struct|union)\s+{re.escape(n.owner)}\b")
        owner_line = next((k for k in range(n.line - 1, max(0, n.line - 200), -1) if header.search(declared_in.code[k - 1])), None)
    doc = first_sentence(_doc_above(declared_in.lines, own_line)) if own_line else ""
    if doc:
        return f"Doc: {doc}"
    owner = "variant" if in_a_variant else "struct"
    whole = " ".join(_doc_above(declared_in.lines, owner_line).split()) if owner_line else ""
    naming = [s for s in re.split(r"(?<=[.;])\s+", whole) if f"`{n.name}`" in s]
    if naming:
        return f"Doc: none on the field. Its {owner}'s doc says: {naming[0]}"
    if in_a_variant:
        enum_name = n.owner.split("::")[0]
        header = re.compile(rf"\benum\s+{re.escape(enum_name)}\b")
        enum_line = next((k for k in range(n.line - 1, 0, -1) if header.search(declared_in.code[k - 1])), None)
        enum_doc = " ".join(_doc_above(declared_in.lines, enum_line).split()) if enum_line else ""
        naming = [s for s in re.split(r"(?<=[.;])\s+", enum_doc) if f"`{n.name}`" in s]
        if naming:
            return f"Doc: none on the field or in its variant's doc. Its enum's doc says: {' '.join(naming)}"
    doc = first_sentence(whole)
    return f"Doc: none on the field, and its {owner}'s doc does not name it. The {owner}'s: {doc}" if doc else "Doc: none."


def signature_and_body(n, declared_in: Source) -> tuple[int, int] | None:
    """The first and last line of the function `n`: its signature through its
    body's closing brace, or through the `;` of a trait's declaration."""
    # `->` and `=>` would read as closing a generic's `<`.
    code = declared_in.text.replace("->", "  ").replace("=>", "  ")
    from_its_line = sum(len(line) + 1 for line in declared_in.code[: n.line - 1])
    head = re.compile(rf"\bfn\s+{re.escape(n.name)}\b").search(code, from_its_line)
    if head is None or declared_in.line_at(head.start()) > n.line + 3:
        return None
    j = head.end()
    while j < len(code) and code[j].isspace():
        j += 1
    if j < len(code) and code[j] == "<":
        j = _closing(code, j) + 1
    j = _closing(code, code.find("(", j)) + 1
    depth = 0
    while j < len(code) and not (depth == 0 and code[j] in "{;"):
        depth += (code[j] in "([") - (code[j] in ")]")
        j += 1
    last = _closing(code, j) if j < len(code) and code[j] == "{" else j
    return declared_in.line_at(head.start()), declared_in.line_at(min(last, len(code) - 1))


#: What a drawn name's own declaration is shown as, folded below its doc
#: sentence: the fold's title, the line above the listing, the declaration's
#: first and last line, and the words for the lines past `BODY`.
Declaration = namedtuple("Declaration", "summary lead first last runs_on")
TYPE_KINDS = ("struct", "enum", "union", "trait")


def declaration(n, declared_in: Source) -> Declaration | None:
    """What declares `n`: a function's signature and body, a type's definition
    through its closing brace, a variant with its payload, a field's own line
    (its variant's, for a variant's field), a constant through its `;`."""
    if n.kind in ("fn", "method"):
        span = signature_and_body(n, declared_in)
        return None if span is None else Declaration("Its signature and body", "Its parameters and locals", *span, "Its body runs")
    # `->` and `=>` would read as closing a generic's `<`.
    code = declared_in.text.replace("->", "  ").replace("=>", "  ")
    start = sum(len(line) + 1 for line in declared_in.code[: n.line - 1])
    if n.kind in TYPE_KINDS:
        head = re.compile(rf"\b{n.kind}\s+{re.escape(n.name)}\b").search(code, start)
        if head is None or declared_in.line_at(head.start()) != n.line:
            return None
        j = head.end()
        depth = 0
        while j < len(code) and not (depth == 0 and code[j] in "{(;"):
            depth += (code[j] == "<") - (code[j] == ">")
            j += 1
        if j < len(code) and code[j] == "(":
            j = code.find(";", _closing(code, j))
        elif j < len(code) and code[j] == "{":
            j = _closing(code, j)
        return Declaration("Its definition", "What it holds", n.line, declared_in.line_at(min(j, len(code) - 1)), "Its definition runs")
    # A variant, a field, a constant, a type alias: through the `,` or `;` that ends it, or to
    # the brace that closes its type where it is the last one and has no comma.
    j, depth = start, 0
    while j < len(code):
        depth += (code[j] in "({[<") - (code[j] in ")}]>")
        if depth < 0 or (depth == 0 and code[j] in ",;"):
            break
        j += 1
    last = max(n.line, declared_in.line_at(min(j, len(code) - 1)) - (depth < 0))
    if n.kind == "variant":
        return Declaration("Its declaration", "What it carries", n.line, last, "Its declaration runs")
    if n.kind == "field" and "::" in n.owner:
        # Inventoried at its variant's line, and read with the variant's other fields.
        return Declaration("Its variant's declaration", "The variant it is a field of", n.line, last, "The variant runs")
    return Declaration("Its declaration", "Its type" if n.kind == "field" else "Its type and value", n.line, last, "Its declaration runs")


def without_its_own_doc(n, src: Source, k: int, lo: int, hi: int) -> tuple[int, int]:
    """The window `lo..hi` around a use at line `k` of the file that declares
    `n`, cut so that it shows none of `n`'s doc comment."""
    doc_starts = n.line
    while doc_starts > 1 and src.lines[doc_starts - 2].lstrip().startswith(("///", "#[")):
        doc_starts -= 1
    if doc_starts == n.line:
        return lo, hi
    if k < doc_starts <= hi:
        hi = doc_starts - 1
    elif n.line <= k:
        lo = max(lo, n.line)
    return lo, hi


def subject(n, src: Source, k: int, lo: int) -> tuple[str, int, int] | None:
    """(the word, its first line, its last) for the local or parameter that the
    method `n` is called on, or the field `n` read off, at line `k`: the
    statement that declares it, when that sits above the lines shown."""
    # `limit.name(`, `game.state.players[p].name`: the chain's first word, a call only after a `.word`.
    chain = r"(?:\s*\.\s*\w+(?:\([^()]*\))?|\[[^\]]*\]|\?)*"
    read_off = re.search(rf"(?<![\w.:])([a-z_]\w*){chain}\s*\.\s*{re.escape(n.name)}\b", src.code[k - 1])
    if read_off is None or read_off.group(1) == "self":
        return None
    word = re.compile(rf"\b{re.escape(read_off.group(1))}\b")
    its_function = next((j for j in range(k, 0, -1) if re.search(r"\bfn\s+\w+", src.code[j - 1])), None)
    if its_function is None:
        return None
    first = next((j for j in range(its_function, k) if word.search(src.code[j - 1])), None)
    if first is None or first >= lo:
        return None
    last = first
    while last < min(first + 2, lo - 1) and not src.code[last - 1].rstrip().endswith((";", "{", ",", ")")):
        last += 1
    return read_off.group(1), first, last


#: One drawn name as it is shown: its use at line `k` of `src`, the lines
#: `lo..hi` around it, its doc line, its own declaration, and the subject its
#: use reads it off.
Item = namedtuple("Item", "number name note src k lo hi doc declared_in declaration subject")


def declared_line(n) -> str:
    return f"A {'public' if n.public else 'private'} {KIND_WORD.get(n.kind, n.kind)}, declared at `{n.path}:{n.line}`."


def as_markdown(heading: str, intro: str, items: list) -> str:
    """The sample for a reader that folds `<details>`, as GitHub does."""
    out = [f"# {heading}\n", intro + "\n"]
    for item in items:
        n = item.name
        out.append(f"## {item.number}. `{n.full()}`\n")
        out.append(f"{item.note} `{item.src.rel}:{item.k}`\n")
        if item.subject is not None:
            word, first, last = item.subject
            out.append(f"What `{word}` is there, `{item.src.rel}:{first}`:\n")
            out.append("```rust\n" + "\n".join(item.src.lines[first - 1 : last]) + "\n```\n")
        out.append("```rust\n" + "\n".join(item.src.lines[item.lo - 1 : item.hi]) + "\n```\n")
        out.append(f"<details><summary>Its doc sentence</summary>\n\n{declared_line(n)}\n{item.doc}\n\n</details>\n")
        if item.declaration is not None:
            d = item.declaration
            shown = min(d.last, d.first + BODY - 1)
            out.append(f"<details><summary>{d.summary}</summary>\n")
            out.append(f"{d.lead}, `{n.path}:{d.first}`:\n")
            out.append("```rust\n" + "\n".join(item.declared_in.lines[d.first - 1 : shown]) + "\n```\n")
            if shown < d.last:
                out.append(f"{d.runs_on} {d.last - shown} lines more, not shown.\n")
            out.append("</details>\n")
    return "\n".join(out)


PAGE_STYLE = """
body { font: 16px/1.55 system-ui, sans-serif; max-width: 1100px; margin: 2rem auto; padding: 0 1.25rem; }
h2 { margin-top: 2.75rem; padding-top: 1rem; border-top: 1px solid color-mix(in srgb, currentColor 22%, transparent);
     overflow-wrap: anywhere; }
code, pre { font-family: ui-monospace, Consolas, "Cascadia Mono", monospace; }
p code { overflow-wrap: anywhere; }
pre { font-size: 13px; line-height: 1.5; padding: .75rem 0; border-radius: 6px; white-space: pre-wrap;
      overflow-wrap: anywhere; border: 1px solid color-mix(in srgb, currentColor 22%, transparent); }
pre .line { display: block; padding: 0 .9rem; }
pre .comment { opacity: .6; }
pre .use { background: color-mix(in srgb, gold 24%, transparent); }
details { margin: .6rem 0; }
summary { cursor: pointer; font-weight: 600; }
"""


def as_html(heading: str, intro: str, items: list) -> str:
    """The sample as one page: the doc sentence and the body each open on a click."""
    prose = lambda text: re.sub(r"`([^`]+)`", r"<code>\1</code>", html.escape(text))

    def listing(lines: list, first_number: int, use: int = 0) -> str:
        # A long line wraps in a narrow pane, so the indent every line shares is taken off.
        shared_indent = min((len(line) - len(line.lstrip()) for line in lines if line.strip()), default=0)
        rows = []
        for number, line in enumerate(lines, first_number):
            kinds = "line" + (" comment" if line.lstrip().startswith("//") else "") + (" use" if number == use else "")
            rows.append(f'<span class="{kinds}">{html.escape(line[shared_indent:]) or " "}</span>')
        return "<pre>" + "".join(rows) + "</pre>"

    out = [f'<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>{html.escape(heading)}</title>',
           f'<meta name="color-scheme" content="light dark"><style>{PAGE_STYLE}</style></head><body>',
           f"<h1>{html.escape(heading)}</h1>\n<p>{prose(intro)}</p>"]
    for item in items:
        n = item.name
        out.append(f"<h2>{item.number}. <code>{html.escape(n.full())}</code></h2>")
        out.append(f"<p>{html.escape(item.note)} <code>{html.escape(item.src.rel)}:{item.k}</code></p>")
        if item.subject is not None:
            word, first, last = item.subject
            out.append(f"<p>What <code>{html.escape(word)}</code> is there, <code>{html.escape(item.src.rel)}:{first}</code>:</p>")
            out.append(listing(item.src.lines[first - 1 : last], first))
        out.append(listing(item.src.lines[item.lo - 1 : item.hi], item.lo, item.k))
        out.append(f"<details><summary>Its doc sentence</summary><p>{prose(declared_line(n))}<br>{prose(item.doc)}</p></details>")
        if item.declaration is not None:
            d = item.declaration
            shown = min(d.last, d.first + BODY - 1)
            more = f"<p>{d.runs_on} {d.last - shown} lines more, not shown.</p>" if shown < d.last else ""
            out.append(f"<details><summary>{html.escape(d.summary)}</summary>"
                       f"<p>{html.escape(d.lead)}, <code>{html.escape(n.path)}:{d.first}</code>:</p>"
                       f"{listing(item.declared_in.lines[d.first - 1 : shown], d.first)}{more}</details>")
    out.append("</body></html>")
    return "\n".join(out)


#: The kinds a draw holds in proportion, and the inventory's words for each.
#: Every other inventory kind is a type or a constant.
KINDS = {"fields": ("field",), "variants": ("variant",), "functions": ("fn", "method")}
TYPES_AND_CONSTANTS = "types and constants"
#: How sure "at most" is, and how sure a bar must be met.
SURE = 0.95


def kind_of(n) -> str:
    return next((kind for kind, words in KINDS.items() if n.kind in words), TYPES_AND_CONSTANTS)


def by_kind(names: list) -> str:
    """`20 fields, 17 variants, 19 functions and 4 types and constants`, leaving out a kind with none."""
    held = Counter(kind_of(n) for n in names)
    parts = [f"{held[kind]} {kind}" for kind in (*KINDS, TYPES_AND_CONSTANTS) if held[kind]]
    return parts[0] if len(parts) == 1 else ", ".join(parts[:-1]) + " and " + parts[-1]


def draw(want: str, seed: str, skip: int, count: int | None, uniform: bool, bar: float) -> tuple:
    """(the unit's title, its names in the seed's order, the ones drawn).
    `count` is how many, or `None` for as many as `bar` asks with none marked."""
    title, names = unit_names(want)
    place = lambda n: hashlib.sha256(f"{seed}:{title}:{n.kind}:{n.full()}".encode()).hexdigest()
    names.sort(key=lambda n: (place(n), n.path, n.line))
    if not uniform:
        # Each kind keeps the seed's order and is spread evenly down the
        # whole one, so any stretch of it holds each kind in its share.
        size, met, spot = Counter(kind_of(n) for n in names), Counter(), []
        for n in names:
            kind = kind_of(n)
            spot.append(Fraction(2 * met[kind] + 1, 2 * size[kind]))
            met[kind] += 1
        names = [n for _, n in sorted(zip(spot, names), key=lambda pair: pair[0])]
    if count is None:
        count = names_the_bar_asks(len(names), bar, 0)
    return title, names, names[skip : skip + count]


def left_to_read(want: str, read_already: str) -> tuple:
    """(the unit's title, its names in the order its files declare them, the
    ones no line of the file `read_already` names): a line is one of
    `--list`'s, and a name is the same one by its kind, its full name and its file."""
    title, names = unit_names(want)
    read = set()
    if read_already:
        for line in Path(read_already).read_text(encoding="utf-8").splitlines():
            parts = line.split("\t")
            if len(parts) == 4:
                read.add((parts[1], parts[2], parts[3].rsplit(":", 1)[0]))
    return title, names, [n for n in names if (n.kind, n.full(), n.path) not in read]


def chance_of_so_few(size: int, poor: int, read: int, marked: int) -> float:
    """How likely `read` names drawn from `size`, `poor` of them poor, hold `marked` poor ones or fewer."""
    return sum(comb(poor, k) * comb(size - poor, read - k) for k in range(marked + 1)) / comb(size, read)


def poor_names_left(size: int, read: int, marked: int, sure: float) -> int:
    """The most poor names the unit can still hold, the marked ones fixed,
    for a reading with so few marked to be at least `1 - sure` likely."""
    poor = marked
    while poor < size - read + marked and chance_of_so_few(size, poor + 1, read, marked) > 1 - sure:
        poor += 1
    return poor - marked


def names_the_bar_asks(size: int, bar: float, marked: int) -> int:
    """The fewest names read, `marked` of them marked, that put the unit under `bar` at `SURE`."""
    poor = ceil(bar * size)
    return next((read for read in range(marked + 1, size + 1) if chance_of_so_few(size, poor, read, marked) <= 1 - SURE), size)


def what_a_result_says(size: int, read: int, bar: float) -> str:
    """The plain reading of none, one or two names marked among the `read` so far."""
    says = []
    for marked, word in enumerate(("none", "one", "two")):
        likely, most = poor_names_left(size, read, marked, 0.5), poor_names_left(size, read, marked, SURE)
        says.append(f"{word} marked, and as likely as not {likely} or fewer poor names are left in the unit, and {most} or fewer at 19 chances in 20")
    asks = [names_the_bar_asks(size, bar, marked) for marked in range(3)]
    return (f"What a result says once names 1 to {read} are read: " + "; ".join(says) + ". "
            f"A bar of {bar:.0%} asks for none marked in {asks[0]} of this unit's {size} names, one in {asks[1]} or two in {asks[2]}; "
            "three marked means a class was missed.")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("unit", help="text in the unit's title, as name_sweep_coverage.py prints it")
    parser.add_argument("--seed", required=True, help="the owner's, named after the PR's last commit that touches a name")
    parser.add_argument("--skip", type=int, default=0)
    parser.add_argument("--count", type=int, default=None, help="how many names: 60 of a draw, or every name left of --whole")
    parser.add_argument("--whole", action="store_true", help="every name of the unit in the order its files declare them, in place of a draw")
    parser.add_argument("--read-already", default="", help="with --whole: a file of --list lines, the draws the owner has read, whose names are left out")
    parser.add_argument("--bar", type=float, default=5.0, help="the miss rate a unit must be under, in percent")
    parser.add_argument("--to-the-bar", action="store_true", help="draw as many names as the bar asks with none marked, in place of --count")
    parser.add_argument("--uniform", action="store_true", help="the order before 2026-12-10: every name as likely, no kind given its share")
    parser.add_argument("--list", action="store_true", help="the drawn names alone")
    parser.add_argument("--html", action="store_true", help="one page, for a reader that does not fold markdown's <details>")
    parser.add_argument("--at-declaration", default="", help="numbers the session found no use of, comma-separated")
    parser.add_argument("--first-number", type=int, default=None, help="the number the sitting's first name is shown with, where an earlier sitting's numbers must not move")
    args = parser.parse_args()
    no_use = {int(x) for x in args.at_declaration.split(",") if x}
    first_number = args.skip + 1 if args.first_number is None else args.first_number

    bar = args.bar / 100
    if args.whole:
        title, names, left = left_to_read(args.unit, args.read_already)
        drawn = left[args.skip : args.skip + (len(left) if args.count is None else args.count)]
        size = len(left)
        if not size:
            print(f"Nothing is left to read: all {len(names)} names {title} declares are in {args.read_already}.", file=sys.stderr)
            return 0
        reading = (f"The unit holds {by_kind(names)}. {len(names) - size} were read in a draw under the name they have now, "
                   f"and these {len(drawn)} are {by_kind(drawn)} of the other {size}.")
        heading = f"The whole read: {title}"
        which = (f"Names {first_number} to {first_number + len(drawn) - 1} of the {size} left to read, in the order the unit's files "
                 "declare them, so an enum's variants and a struct's fields sit together. ")
    else:
        count = None if args.to_the_bar else 60 if args.count is None else args.count
        title, names, drawn = draw(args.unit, args.seed, args.skip, count, args.uniform, bar)
        size = len(names)
        reading = (f"The unit holds {by_kind(names)}, and these {len(drawn)} are {by_kind(drawn)}. "
                   + what_a_result_says(size, args.skip + len(drawn), bar))
        heading = f"The closing sample: {title}"
        which = f"Names {args.skip + 1} to {args.skip + len(drawn)} of the unit's {size}, in seed {args.seed}'s order. "
    if args.list:
        for i, n in enumerate(drawn, first_number):
            print(f"{i}\t{n.kind}\t{n.full()}\t{n.path}:{n.line}")
        print(reading, file=sys.stderr)
        return 0

    all_sources = sources()
    by_rel = {s.rel: s for s in all_sources}
    declared = Counter(m.group(1) for s in all_sources for code in s.code for m in DECLARES.finditer(code))
    # A variant shares its word with a type or a function often enough to count as a declaration of it.
    for tree in coverage.TREES:
        for p in sorted((ROOT / tree).rglob("*.rs")):
            declared.update(v.name for v in coverage.inventory("", p.read_text(encoding="utf-8")) if v.kind == "variant")
    intro = (which +
             "Every name is declared in this unit, and each is shown at one real use, "
             "which is most often in another folder: a reader meets a name where it is used, "
             "with its declaration nowhere in sight. Say what the name is or does from the use alone. "
             "Then open its doc sentence and its own declaration, a function's signature and body, "
             "a type's definition, a variant with what it carries, a field with its type: "
             "both are folded away below the use, so that neither is read first. "
             "Mark a number where, reviewing a diff that held these lines, you would open another file "
             "to say what the name is or does; where the sentence misleads; "
             "or where a parameter or local of the function does not read. " + reading)
    items = []
    for i, n in enumerate(drawn, first_number):
        rng = random.Random(f"{args.seed}:{n.path}:{n.line}:{n.full()}")
        declared_in = by_rel[n.path]
        found = None if i in no_use else site(n, all_sources, declared, rng)
        if found is None:
            # From its own line down: the lines above it are its doc comment.
            src, k, note = declared_in, n.line, "Used nowhere else; its declaration:"
            lo, hi = k, min(len(src.lines), k + AROUND)
        else:
            src, k, unsure, (outside_tests, in_other_files) = found
            note = "Used:"
            if src.is_test(k):
                # The count is of text matches, another type's field or method of the same name among them.
                lines = "1 line" if outside_tests == 1 else f"{outside_tests} lines"
                note = (f"Shown in a test. Outside tests {lines} may use it, {in_other_files} outside its own file, "
                        "and the script could put none first:" if outside_tests else "Used in a test:")
            if unsure:
                print(f"unsure: {i}. {n.full()} at {src.rel}:{k}", file=sys.stderr)
            lo, hi = max(1, k - AROUND), min(len(src.lines), k + AROUND)
            if src is declared_in:
                lo, hi = without_its_own_doc(n, src, k, lo, hi)
        read_off = subject(n, src, k, lo) if found is not None and n.kind in ("method", "field") else None
        items.append(Item(i, n, note, src, k, lo, hi, doc_of(n, declared_in), declared_in, declaration(n, declared_in), read_off))
    print((as_html if args.html else as_markdown)(heading, intro, items))
    return 0


if __name__ == "__main__":
    sys.exit(main())
