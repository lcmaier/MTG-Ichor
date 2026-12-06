#!/usr/bin/env python3
"""
check_test_helpers - a test helper copied into a second file, or named for a
function it is not.

A helper two test files need lives once, in `mtgsim/src/test_support/`, or in
`mtgsim/tests/support/` if only integration tests use it
(`engineering-practices.md#names`). A copy drifts, and the next reader cannot
tell which of its differences matter. A test file's own helper named for a
test_support function or an authoring word reads, where it is called, as the
function it shadows: tr3c's `sacrifice` built an effect a player may choose,
and a reader took it for the sacrifice itself.

    python plans/check_test_helpers.py      # exit 1 on a copy or a borrowed name

**The rules.** For every `fn` in `mtgsim/tests/` that is not a `#[test]` and
not a method (an `impl`'s names are its trait's or its type's to choose):

- **a copy**: its body, name aside, is another test file's helper's, or a
  test_support function's. Comments and whitespace do not count, and a string
  literal does, so two helpers that differ only in a card's name are two.
- **a test_support name**: it has the name of a public function of
  `mtgsim/src/test_support/`.
- **an authoring word**: it has the name of a public function or method of
  `mtgsim/src/cards/authoring/`.

A helper nested in a test, or inside a `mod`, is a helper. The families
`test_support/mod.rs` documents are where a moved or renamed helper goes.
"""

import re
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from rust_source import code_only  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
TESTS = ROOT / "mtgsim/tests"
TEST_SUPPORT = ROOT / "mtgsim/src/test_support"
AUTHORING = ROOT / "mtgsim/src/cards/authoring"

FN = re.compile(r"\bfn\s+([A-Za-z_]\w*)")
BLOCK = re.compile(r"\b(mod\s+\w+\s*|impl\b[^{;]*|trait\s+\w+[^{;]*)\{")
TEST_ATTRIBUTE = re.compile(r"#\[(?:\w+::)?test\b")
PUB = re.compile(r"\bpub\b")


def closing(code: str, i: int) -> int:
    """The index of the bracket closing the one at `i`."""
    opener = code[i]
    closer = {"{": "}", "(": ")", "<": ">", "[": "]"}[opener]
    depth = 0
    for j in range(i, len(code)):
        depth += (code[j] == opener) - (code[j] == closer)
        if depth == 0:
            return j
    return len(code)


class Fn:
    def __init__(self, path: Path, text: str, kept: str, name: str, start: int, end: int, prefix: str, enclosing: list[str]):
        self.path = path.relative_to(ROOT).as_posix()
        self.name = name
        self.line = text.count("\n", 0, start) + 1
        self.is_test = bool(TEST_ATTRIBUTE.search(prefix))
        self.is_pub = bool(PUB.search(prefix))
        self.is_method = "impl" in enclosing or "trait" in enclosing
        self.is_top = not enclosing
        source = kept[start : end + 1]
        lines = [line.strip() for line in source.splitlines() if line.strip()]
        self.body = re.sub(r"^fn\s+\w+", "fn _", "\n".join(lines))


def functions(path: Path) -> list[Fn]:
    """Every `fn` with a body in `path`, with what encloses it."""
    text = path.read_text(encoding="utf-8")
    # `->` and `=>` would read as closing a generic's `<`.
    code = code_only(text).replace("->", "  ").replace("=>", "  ")
    spans = []  # (open, close, kind)
    for m in BLOCK.finditer(code):
        open_ = m.end() - 1
        spans.append((open_, closing(code, open_), re.match(r"[a-z]+", m.group(1)).group(0)))
    found = []
    for m in FN.finditer(code):
        j = m.end()
        while j < len(code) and code[j].isspace():
            j += 1
        if j < len(code) and code[j] == "<":
            j = closing(code, j) + 1
        j = code.find("(", j)
        if j < 0:
            continue
        j = closing(code, j) + 1
        depth = 0
        while j < len(code) and not (depth == 0 and code[j] in "{;"):
            depth += (code[j] in "([") - (code[j] in ")]")
            j += 1
        if j >= len(code) or code[j] == ";":
            continue  # a trait's declaration, with no body
        open_, close = j, closing(code, j)
        spans.append((open_, close, "fn"))
        back = m.start()
        while back > 0 and code[back - 1] not in ";{}":
            back -= 1
        found.append((m, open_, close, code[back : m.start()]))
    out = []
    kept = code_only(text, keep_strings=True)
    for m, open_, close, prefix in found:
        enclosing = [kind for (o, c, kind) in spans if o < m.start() < c and o != open_]
        out.append(Fn(path, text, kept, m.group(1), m.start(), close, prefix, enclosing))
    return out


def main() -> int:
    test_files = sorted(TESTS.rglob("*.rs"))
    helpers = [f for p in test_files for f in functions(p) if not f.is_test and not f.is_method]
    shared = [f for p in sorted(TEST_SUPPORT.glob("*.rs")) for f in functions(p) if f.is_top and f.is_pub]
    words = {f.name for p in sorted(AUTHORING.rglob("*.rs")) for f in functions(p) if f.is_pub and not f.is_test}
    if not helpers or not shared or not words:
        print("test helpers: found no test helpers, no test_support function or no authoring word; "
              "the layout this gate reads has changed.")
        return 2

    by_body = defaultdict(list)
    for f in helpers + shared:
        by_body[f.body].append(f)
    copies = [
        fs for fs in by_body.values()
        if len({f.path for f in fs}) >= 2 and any(f.path.startswith("mtgsim/tests/") for f in fs)
    ]
    shared_names = {f.name for f in shared}
    named_for_shared = [f for f in helpers if f.name in shared_names]
    named_for_word = [f for f in helpers if f.name in words]

    print(f"test helpers: {len(helpers)} in {len(test_files)} test files, against {len(shared)} "
          f"test_support functions and {len(words)} authoring words")
    if not (copies or named_for_shared or named_for_word):
        print("\nno helper is copied, and none borrows a test_support function's name or an authoring word.")
        return 0

    if copies:
        print(f"\n{len(copies)} helper(s) copied:\n")
        for fs in copies:
            print("  " + ", ".join(f"{f.name} at {f.path}:{f.line}" for f in fs))
        print("\nOne copy goes to test_support/ (tests/support/ if only integration tests use it),\n"
              "and each file imports it; test_support/mod.rs's families say what to call it.")
    if named_for_shared:
        print(f"\n{len(named_for_shared)} helper(s) named for a test_support function:\n")
        for f in named_for_shared:
            print(f"  {f.path}:{f.line}  {f.name}")
        print("\nIf it does what test_support's does, delete it and import that one; otherwise\n"
              "rename it for what it does.")
    if named_for_word:
        print(f"\n{len(named_for_word)} helper(s) named for an authoring word:\n")
        for f in named_for_word:
            print(f"  {f.path}:{f.line}  {f.name}")
        print("\nA helper that performs the word's action now is `<word>_directly`; one that builds\n"
              "something else is named for what it builds.")
    return 1


if __name__ == "__main__":
    sys.exit(main())
