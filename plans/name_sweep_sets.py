"""
name_sweep_sets - the names one unit cannot settle alone: enums that mirror
each other, and the words a type's parameters are held under.

Not a gate in the `check_*.py` family: it is the sweep's instrument, deleted
with `plans/handoffs/name-and-comment-sweep.md` when the sweep ends (**Before
`types/effects.rs`'s renames**). The blind read takes one name at a time, and
these two kinds of name are only wrong beside another, so this prints them
side by side for the owner to settle once.

    python plans/name_sweep_sets.py              # both readings, as markdown
    python plans/name_sweep_sets.py --mirrors    # the enum pairs alone
    python plans/name_sweep_sets.py --words      # the word tables alone
    python plans/name_sweep_sets.py --share 5    # pairs sharing five or more variant names

**Mirrors.** Every pair of enums that share `--share` variant names or more
(3), most shared first, each enum with its file and its unit's place in the
sweep's order. A pair in two units is the case the sweep has no rule for: one
PR renames a variant and its mirror is swept later, or was already.

**Words.** Each function parameter, as the word it is held under and the type
it holds, with a reference and one wrapper (`Option`, `Vec`, `Box`, `Arc`,
`Rc`, a slice) taken off the type. Two tables: the types held under `--spread`
words or more (4) by `--held` parameters or more (40), and the words that hold
`--spread` types or more.

**What it reads.** The sweep's units as `name_sweep_coverage.py` lists them,
without the two out of scope and without test code. It matches text: a
parameter list is the text between a `fn`'s parentheses, so a signature whose
generics nest a parenthesis is missed, and fields and locals are not read.
"""

import argparse
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import name_sweep_coverage as coverage  # noqa: E402
from rust_source import code_only, test_files, test_items, type_declarations  # noqa: E402

ROOT = coverage.ROOT

SIGNATURE = re.compile(r"\bfn\s+\w+\s*(?:<[^>]*>)?\s*\(([^{;]*?)\)\s*(?:->|where|\{|;)", re.S)
PARAMETER = re.compile(r"(?:^|[(,])\s*(?:mut\s+)?([a-z_]\w*)\s*:\s*([^,()]+(?:\([^()]*\))?[^,()]*)")
REFERENCE = re.compile(r"&\s*(?:'\w+\s+)?(?:mut\s+)?")
WRAPPER = re.compile(r"^(?:Option|Vec|Arc|Box|Rc)<(.*)>$")
SLICE = re.compile(r"^\[(.*)\]$")


def in_scope_sources() -> list[tuple[str, int, str]]:
    """Each file the sweep reads, as its path, its unit's index and its text."""
    paths = sorted(p for tree in coverage.TREES for p in (ROOT / tree).rglob("*.rs"))
    test_paths = test_files(paths, ROOT)
    out = []
    for p in paths:
        rel = p.relative_to(ROOT).as_posix()
        unit = coverage.unit_of(rel)
        if rel in test_paths or unit is None or coverage.UNITS[unit][0].startswith("out of scope"):
            continue
        out.append((rel, unit, p.read_text(encoding="utf-8")))
    return out


def under_src(path: str) -> str:
    """`path` as a reader of the crate names it: from its `src/` down."""
    crate, _, rest = path.partition("/src/")
    return rest if crate == "mtgsim" else f"{crate}/{rest}"


def mirrors(sources, share: int) -> list[tuple[int, object, int, object, int, list[str]]]:
    """The enum pairs sharing `share` variant names or more, most shared first."""
    enums = [(decl, unit) for rel, unit, text in sources
             for decl in type_declarations(rel, text) if decl.kind == "enum"]
    pairs = []
    for i, (a, a_unit) in enumerate(enums):
        a_variants = {member[0] for member in a.members}
        for b, b_unit in enums[i + 1:]:
            shared = sorted(a_variants & {member[0] for member in b.members})
            if len(shared) >= share:
                pairs.append((len(shared), a, a_unit, b, b_unit, shared))
    pairs.sort(key=lambda pair: (-pair[0], pair[1].name, pair[3].name))
    return pairs


def held_type(written: str) -> str:
    """A parameter's type without its reference and one wrapper."""
    bare = REFERENCE.sub("", " ".join(written.split()))
    for wrapper in (WRAPPER, SLICE):
        bare = wrapper.sub(r"\1", bare)
    return bare.strip()


def parameter_words(sources) -> tuple[dict[str, Counter], dict[str, Counter]]:
    """Every parameter outside test code: the types each word holds, and the words each type is held under."""
    types_of_word, words_of_type = defaultdict(Counter), defaultdict(Counter)
    for _, _, text in sources:
        code = code_only(text)
        for start, end in test_items(code):
            code = code[:start] + re.sub(r"[^\n]", " ", code[start:end]) + code[end:]
        for signature in SIGNATURE.finditer(code):
            for parameter in PARAMETER.finditer(signature.group(1)):
                word, held = parameter.group(1), held_type(parameter.group(2))
                if word == "self" or not held[:1].isupper():
                    continue
                types_of_word[word][held] += 1
                words_of_type[held][word] += 1
    return types_of_word, words_of_type


def counted(tally: Counter) -> str:
    return ", ".join(f"`{name}` {count}" for name, count in tally.most_common())


def print_mirrors(sources, share: int) -> None:
    pairs = mirrors(sources, share)
    apart = sum(1 for _, _, a_unit, _, b_unit, _ in pairs if a_unit != b_unit)
    print(f"## Enums that mirror each other\n\n{len(pairs)} pairs share {share} variant names or more, "
          f"{apart} of them across two units. A unit is its place in the sweep's order:\n")
    for index, (title, _, state) in enumerate(coverage.UNITS):
        if not title.startswith("out of scope"):
            print(f"{index + 1}. {title.split(' (')[0]}{'' if state == 'to come' else ', swept'}")
    print("\n| Shared | Enum | Unit | Enum | Unit | The shared variants |\n|---|---|---|---|---|---|")
    for shared_count, a, a_unit, b, b_unit, shared in pairs:
        cell = lambda decl: f"`{decl.name}`, {len(decl.members)} variants, `{under_src(decl.path)}`"
        print(f"| {shared_count} | {cell(a)} | {a_unit + 1} | {cell(b)} | {b_unit + 1} "
              f"| {', '.join(f'`{name}`' for name in shared)} |")


def print_words(sources, spread: int, held: int) -> None:
    types_of_word, words_of_type = parameter_words(sources)
    print(f"## One type under several words\n\nA type {held} parameters or more hold, under {spread} words or more.\n")
    print("| Type | Parameters | Words | Each word, with its parameters |\n|---|---|---|---|")
    rows = [(sum(words.values()), held_as, words) for held_as, words in words_of_type.items()
            if len(words) >= spread and sum(words.values()) >= held]
    for parameters, held_as, words in sorted(rows, key=lambda row: (-row[0], row[1])):
        print(f"| `{held_as}` | {parameters} | {len(words)} | {counted(words)} |")
    print(f"\n## One word holding several types\n\nA parameter word that holds {spread} types or more.\n")
    print("| Word | Parameters | Types | Each type, with its parameters |\n|---|---|---|---|")
    rows = [(len(types), word, types) for word, types in types_of_word.items() if len(types) >= spread]
    for type_count, word, types in sorted(rows, key=lambda row: (-row[0], row[1])):
        print(f"| `{word}` | {sum(types.values())} | {type_count} | {counted(types)} |")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.strip().splitlines()[0])
    parser.add_argument("--mirrors", action="store_true", help="the enum pairs alone")
    parser.add_argument("--words", action="store_true", help="the word tables alone")
    parser.add_argument("--share", type=int, default=3, help="variant names a pair shares, at least")
    parser.add_argument("--spread", type=int, default=4, help="words a type is under, or types a word holds, at least")
    parser.add_argument("--held", type=int, default=40, help="parameters holding a type, at least")
    args = parser.parse_args()
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    sources = in_scope_sources()
    if args.mirrors or not args.words:
        print_mirrors(sources, args.share)
    if not args.mirrors and not args.words:
        print()
    if args.words or not args.mirrors:
        print_words(sources, args.spread, args.held)
    return 0


if __name__ == "__main__":
    sys.exit(main())
