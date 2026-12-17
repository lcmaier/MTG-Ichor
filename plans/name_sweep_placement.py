"""
name_sweep_placement - the sheet a fresh reader is given to find what sits in
the wrong folder or file of a sweep unit.

Not a gate, and it flags nothing: it is the sweep's, deleted with
`plans/handoffs/name-and-comment-sweep.md` when the sweep ends. It writes one
text file holding what a reader needs to ask, of each function and type the
unit declares, whether its file is where it belongs:

1. the unit's own folder docs, whole, which say what the folder is for;
2. every other file of both crates with the first sentence of its doc, which
   is where a thing could belong instead;
3. each of the unit's files: its functions, types and constants in order,
   each with its doc comment's first sentence, the files that name it and the
   files whose functions its body calls, then its unit tests by name.

    python plans/name_sweep_placement.py decision --out SHEET.txt

`UNIT` is text from a unit's title, as `name_sweep_coverage.py` prints it.

**Why it flags nothing.** Who calls a function and what it calls do not say
where it belongs. Tried on `decision/` as it stood before five of its
functions moved (2026-12-16), "no caller in its own folder" or "its body
calls another folder more than its own" held of 59 functions in 125, nearly
every asker among them, since being called from outside is an asker's job,
and missed two of the five. So the counts are printed as evidence and a
reader judges. The handoff's method says how the sheet is read and what is
done with an answer.

It needs `rust-analyzer` (`plans/scip_index.py`).
"""

import argparse
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import code_map  # noqa: E402
import name_sweep_coverage as coverage  # noqa: E402
import scip_index as scip  # noqa: E402
from name_sweep_classes import first_sentence  # noqa: E402
from rust_source import _closing, _doc_above, code_only  # noqa: E402

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace", newline="\n")

ROOT = coverage.ROOT
FUNCTIONS = (scip.FUNCTION, scip.METHOD, scip.ASSOCIATED_FUNCTION, scip.TRAIT_METHOD)
LISTED = FUNCTIONS + (scip.STRUCT, scip.ENUM, scip.TRAIT, scip.TYPE_ALIAS, scip.CONSTANT, scip.STATIC)


def last_line_of(code: str, line: int) -> int:
    """The last line of the function declared on `line`: its body's closing
    brace, or the `;` of one with no body."""
    at = sum(len(text) + 1 for text in code.split("\n", line)[:line - 1])
    depth = 0
    for i in range(at, len(code)):
        depth += (code[i] in "([") - (code[i] in ")]")
        if depth == 0 and code[i] == ";":
            return code.count("\n", 0, i) + 1
        if depth == 0 and code[i] == "{":
            return code.count("\n", 0, _closing(code, i)) + 1
    return line


def counted(files: Counter) -> str:
    """`state/decision_log/text.rs 3, words/display.rs`, the most first."""
    return ", ".join(path + (f" {n}" if n > 1 else "") for path, n in files.most_common()) or "none"


class Sheet:
    """What the index says of the unit's declarations, and the page it makes."""

    def __init__(self, unit: int):
        self.files = code_map.read_sources()
        self.index = code_map.Index(self.files, rebuild=False)
        self.ours = [rel for rel in self.files if coverage.unit_of(rel) == unit]
        #: Each file's declarations to list, in the file's order: (line, last line, symbol).
        self.declared = {rel: [] for rel in self.ours}
        for symbol, (rel, line) in self.index.declared_in.items():
            kind = self.index.kind(symbol)
            if rel in self.declared and kind in LISTED:
                last = last_line_of(code_only("\n".join(self.files[rel].lines)), line) if kind in FUNCTIONS else line
                self.declared[rel].append((line, last, symbol))
        for listed in self.declared.values():
            listed.sort()
        self.named_by, self.calls, self.named_in_tests = defaultdict(Counter), defaultdict(Counter), Counter()
        for rel, document in self.index.documents:
            self._count(rel, document)

    def _count(self, rel: str, document: dict) -> None:
        source = self.files.get(rel)
        for line, symbol, is_definition in document["occurrences"]:
            home = self.index.declared_in.get(symbol)
            if is_definition or home is None or self.index.kind(symbol) not in LISTED:
                continue
            if source is None or line in source.test_lines:
                self.named_in_tests[symbol] += 1
            elif line not in source.use_lines:
                around = next((s for first, last, s in self.declared.get(rel, []) if first <= line <= last), None)
                if around != symbol:
                    self.named_by[symbol][self.short(rel)] += 1
                    if around and self.index.kind(symbol) in FUNCTIONS:
                        self.calls[around][self.short(home[0])] += 1

    def short(self, rel: str) -> str:
        return "/".join(self.files[rel].path)

    def lines(self) -> list:
        out = ["# What the unit's folders are for", ""]
        for rel in self.ours:
            if rel.endswith("/mod.rs"):
                doc = [line.removeprefix("//!").removeprefix(" ") for line in self.files[rel].lines if line.startswith("//!")]
                out += [f"## {self.short(rel)}", "", *(doc or ["(no doc)"]), ""]
        out += ["# Every other file, and what it says it is for", ""]
        out += [f"- {self.short(rel)}: {source.sentence or '(no doc)'}" for rel, source in sorted(self.files.items())
                if rel not in self.declared and "/cards/sets/" not in rel]
        out += ["", "# The unit, file by file"]
        for rel in self.ours:
            out += ["", f"## {self.short(rel)}: {self.files[rel].sentence or '(no doc)'}", ""]
            for line, _, symbol in self.declared[rel]:
                said = first_sentence(_doc_above(self.files[rel].lines, line)) or "(no doc)"
                out.append(f"- `{code_map.shown(symbol)}`: {said}")
                calls = f"; its body calls: {counted(self.calls[symbol])}" if self.index.kind(symbol) in FUNCTIONS else ""
                out.append(f"  named by: {counted(self.named_by[symbol])}; in tests: {self.named_in_tests[symbol]}{calls}")
            tests = [text.split("fn ")[1].split("(")[0] for n, text in enumerate(self.files[rel].lines, 1)
                     if n in self.files[rel].test_lines and text.startswith("    fn ")
                     and any("#[test]" in above for above in self.files[rel].lines[max(0, n - 4):n - 1])]
            if tests:
                out += ["", "Its unit tests: " + ", ".join(f"`{name}`" for name in tests)]
        return out


def main() -> int:
    parser = argparse.ArgumentParser(description="The sheet a fresh reader is given to find a sweep unit's misplaced code.")
    parser.add_argument("unit", help="text from the unit's title")
    parser.add_argument("--out", type=Path, required=True, help="where to write the sheet")
    args = parser.parse_args()
    matching = [i for i, (title, _, _) in enumerate(coverage.UNITS) if args.unit in title]
    if len(matching) != 1:
        print(f"name_sweep_placement: `{args.unit}` names {len(matching)} units; `name_sweep_coverage.py` lists them")
        return 1
    sheet = Sheet(matching[0])
    args.out.write_text("\n".join(sheet.lines()) + "\n", encoding="utf-8")
    listed = [s for found in sheet.declared.values() for _, _, s in found]
    print(f"name_sweep_placement: {coverage.UNITS[matching[0]][0]}: {len(sheet.ours)} files, {len(listed)} functions, "
          f"types and constants, in {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
