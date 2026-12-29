#!/usr/bin/env python3
"""
check_module_layout - a `mod.rs` declares and re-exports; it does not define.
And no file holds more than 1,500 lines of its own code.

Every `mod.rs` in this crate was a pure re-exporter for the first two years,
by convention and without anyone writing the convention down. Then two phases
in a row put a few hundred lines of working code in one, because "the module
is small enough to be one file" is a locally reasonable thought that produces
a globally inconsistent tree: `engine/replacement/` splits into `gather.rs`,
`instance.rs` and `pipeline.rs`, so a reader looking for the equivalent of
`gather.rs` under `engine/restriction/` should find a file, not a `mod.rs`.

The cost of the drift is not aesthetic. `mod.rs` is the file a reader opens to
find out *what a module contains*; once it also contains the implementation,
that question needs a second read, and every subsequent file added to the
module has to argue about where it goes.

This is the mechanism, and it fails the way a warning fails.

    python plans/check_module_layout.py       # exit 1 if a mod.rs defines items

**What is allowed in a `mod.rs`:** module docs, `mod`/`pub mod` declarations,
`use`/`pub use` re-exports, attributes, and `macro_rules!`. **What is not:**
`fn`, `struct`, `enum`, `trait`, `impl`, `type`, `const`, and `static`. A macro
is metacode rather than implementation, and a `macro_rules!` is in scope only
after its definition, so a parent `mod.rs`, above its `mod` lines, is where a
macro its children share belongs.

`src/lib.rs` and `src/main.rs` are exempt: they are crate roots rather than
module roots, and `lib.rs` in particular is where a crate-level re-export lives.

**The ceiling.** A file's own code is every line of it outside an item under
`#[cfg(test)]` or `#[cfg(any(test, ...))]`; a file that is test code whole,
declared `#[cfg(test)] mod x;`, has none, and a file of `test_support/` is
counted in full. Past 1,500 lines of it a file is holding more than one job, and it is
split into files that each do one (the owner's number, #342's review).
`STILL_TO_SPLIT` names the files that were over when the rule landed. A file
leaves the list in the PR that splits it, and the gate fails on a listed file
that is no longer over, so the list only gets shorter. No file is exempt by
kind: a card set's file that reaches the ceiling is a question for the PR that
takes it there.
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from rust_source import code_only, test_files, test_items  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
#: The engine's crate, and the dev GUI's beside it.
CRATE_SRCS = [ROOT / "mtgsim" / "src", ROOT / "devgui" / "src"]

#: The most lines of its own code a file may hold.
CEILING = 1500
#: The files over the ceiling when the rule landed, each still to split, by
#: its path from the repository's root.
STILL_TO_SPLIT = [
    "devgui/src/editor.rs",
    "devgui/src/view_model.rs",
    "mtgsim/src/bin/fuzz_games.rs",
    "mtgsim/src/engine/actions.rs",
    "mtgsim/src/engine/layers/board.rs",
    "mtgsim/src/engine/replacement/pipeline.rs",
    "mtgsim/src/engine/resolve.rs",
    "mtgsim/src/engine/triggers/dispatch.rs",
    "mtgsim/src/state/game_state.rs",
    "mtgsim/src/types/effects.rs",
    "mtgsim/src/types/replacement.rs",
    "mtgsim/src/types/triggers.rs",
    "mtgsim/src/words/display.rs",
]

# Item keywords, anchored at the start of a line so a mention inside a doc
# comment or a string does not count. `pub`, `pub(crate)` and friends may
# precede; `unsafe`/`async`/`default` may too.
ITEM = re.compile(
    r"^\s*(?:pub(?:\s*\([^)]*\))?\s+)?"
    r"(?:default\s+|unsafe\s+|async\s+|extern\s+\"[^\"]*\"\s+)*"
    r"(fn|struct|enum|union|trait|impl|type|const|static)\b"
)

# `pub use`/`use` and `mod`/`pub mod` are the whole allowed vocabulary, and
# neither can be confused with an item by the regex above.


def strip_block_comments(text: str) -> str:
    """Blank out /* ... */ so an item named inside one does not count.

    Line comments are left alone: `ITEM` is anchored to the start of a line and
    a `//` prefix already fails that anchor.
    """
    out, depth, i = [], 0, 0
    while i < len(text):
        if text.startswith("/*", i):
            depth += 1
            i += 2
        elif text.startswith("*/", i) and depth:
            depth -= 1
            i += 2
        else:
            out.append(" " if (depth and text[i] != "\n") else text[i])
            i += 1
    return "".join(out)


MACRO = re.compile(r"^\s*(?:#\[[^\]]*\]\s*)*macro_rules!\s*\w+\s*([{(\[])", re.M)
CLOSE = {"{": "}", "(": ")", "[": "]"}


def strip_macro_bodies(text: str) -> str:
    """Blank out each `macro_rules!` body, whose `impl` and `const` are the
    expansion's, not the `mod.rs`'s."""
    out, i = [], 0
    for m in MACRO.finditer(text):
        if m.start() < i:
            continue
        open_, depth, j = m.group(1), 1, m.end()
        while j < len(text) and depth:
            depth += {open_: 1, CLOSE[open_]: -1}.get(text[j], 0)
            j += 1
        out.append(text[i:m.end()])
        out.append("".join(c if c == "\n" else " " for c in text[m.end():j]))
        i = j
    out.append(text[i:])
    return "".join(out)


def offenders(root: Path):
    """Every `mod.rs` under `root` that defines an item, with the lines."""
    for path in sorted(root.rglob("mod.rs")):
        source = strip_macro_bodies(strip_block_comments(path.read_text(encoding="utf-8")))
        hits = [
            (n, line.rstrip())
            for n, line in enumerate(source.splitlines(), 1)
            if ITEM.match(line)
        ]
        if hits:
            yield path, hits


def own_lines(text: str) -> int:
    """How many lines of `text`, a file's source, are its own code: all of
    them but the lines of each item under `#[cfg(test)]` or
    `#[cfg(any(test, ...))]`."""
    code = code_only(text)
    in_tests, counted_to = 0, 0
    for start, end in sorted(test_items(code)):
        # An item under `#[cfg(test)]` inside another is already counted.
        if start >= counted_to:
            in_tests += code.count("\n", start, end) + 1
            counted_to = end
    return len(text.splitlines()) - in_tests


def ceiling_failures() -> tuple[list[str], int]:
    """What the ceiling refuses, a line each, and how many files it read."""
    sizes = {}
    for src in CRATE_SRCS:
        paths = sorted(src.rglob("*.rs"))
        whole_test_files = test_files(paths, ROOT)
        for path in paths:
            rel = path.relative_to(ROOT).as_posix()
            if rel not in whole_test_files:
                sizes[rel] = own_lines(path.read_text(encoding="utf-8"))

    failures = []
    for rel, lines in sorted(sizes.items()):
        if lines > CEILING and rel not in STILL_TO_SPLIT:
            failures.append(f"{rel} holds {lines:,} lines of its own code, over the ceiling of {CEILING:,}. Split it into files that each do one job.")
    for rel in STILL_TO_SPLIT:
        if rel not in sizes:
            failures.append(f"{rel} is listed in STILL_TO_SPLIT and is not a file of either crate. Take it off the list.")
        elif sizes[rel] <= CEILING:
            failures.append(f"{rel} is listed in STILL_TO_SPLIT and holds {sizes[rel]:,} lines of its own code, no longer over the ceiling. Take it off the list.")
    return failures, len(sizes)


def main() -> int:
    for src in CRATE_SRCS:
        if not src.is_dir():
            print(f"no crate source at {src}", file=sys.stderr)
            return 2

    refused_by_ceiling, files_read = ceiling_failures()
    if refused_by_ceiling:
        print("module layout: the ceiling on a file's own code.\n")
        for line in refused_by_ceiling:
            print(f"  {line}")
        print("\nSee `plans/engineering-practices.md#module-layout`.\n")

    found = [hit for src in CRATE_SRCS for hit in offenders(src)]
    checked = sum(1 for src in CRATE_SRCS for _ in src.rglob("mod.rs"))

    if not found:
        if refused_by_ceiling:
            return 1
        print(
            f"module layout: {checked} mod.rs files, none holds implementation; "
            f"{files_read} files, none over {CEILING:,} lines of its own code but the {len(STILL_TO_SPLIT)} still to split."
        )
        return 0

    print("module layout: a `mod.rs` defines items. Move them to a named file.\n")
    for path, hits in found:
        rel = path.relative_to(ROOT)
        print(f"  {rel}")
        for n, line in hits[:8]:
            print(f"    {n:>5}  {line[:88]}")
        if len(hits) > 8:
            print(f"          ... and {len(hits) - 8} more")
        print()
    print(
        "A `mod.rs` declares and re-exports; the code goes in a sibling named for\n"
        "what it does — `engine/replacement/` is the pattern to copy. See\n"
        "`plans/engineering-practices.md#module-layout`."
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
