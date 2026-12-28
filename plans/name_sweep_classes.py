"""
name_sweep_classes - a sweep unit's fields and variants, sorted by
what explains each, for a reader to go through by class.

Not a gate in the `check_*.py` family, and it finds no defect: it is the
sweep's reading list, deleted with `plans/handoffs/name-and-comment-sweep.md`
when the sweep ends. A blind read takes a name at one use and passes a field
or a variant it can guess a role for (**When a unit is done**, `decision/`'s
first draw), so these two kinds are read as tables instead:

- **Fields**, by where a reader of the declaration finds what each holds: a
  doc comment of its own, a sentence of its variant's or struct's doc that
  writes the field's name in backticks, or neither. "Neither" is a field no
  sentence names, and that is all it says.
- **One-word variants**, each beside its enum and its doc's first sentence.
  **They are candidates for a reader, never misses**: a variant is a miss
  when it leaves a question its enum's name does not answer (the owner,
  2026-12-09), and most one-word variants leave none
  (`DecisionOption::Object`).
- **Doc sentences that say only the name**: a variant's or field's first
  sentence whose every word, articles apart, is a word of its own name or
  its owner's ("A counter type" on `DecisionOption::CounterType`).
- **Variants with no doc comment**, whose fields no sentence can name.
- **Docs that write a field their own variant lacks**: a variant's or
  struct's doc with, in backticks, a word that is a field elsewhere in the
  unit and not one of its own (`source` on a variant that holds only
  `metadata`). To read, since the word may be meant for something else.
- **Names that hold a pronoun**: `it`, `its`, `them` and their kin as a word
  of the name, or `this`, `these` or `those` as its last, over every name the
  closing sample can draw, a function's among them
  (`AbilityNumberAndText::ObjectHasIt`). The reader asks what the pronoun
  stands for, and a name whose use does not say takes the noun: "the vast
  majority of the time that means it should be renamed" (the owner,
  2026-12-12, on a name two readers had passed with the answer in view).
- **Names that are one function word**: a preposition and nothing else
  (`ChooseAmountOfManaToPay::of`, "of what?": the owner, 2026-12-12). The
  reader asks what the word joins. A move's `from` and `to` are listed with
  the rest and stay, since each names its own role; a name whose answer is
  only in its type's name, written beside it, does not.
- **Identifiers that hold a ruled word**: a word the owner ruled on while
  another unit was swept, kept in `RULED_WORDS` with the ruling and where it
  was made. A unit is swept alone, so a ruling on a word reaches the names
  of later units only when their turn comes, and this is where each of them
  meets it: the ruling is neither found again nor decided another way (the
  owner, 2026-12-13). It reads every identifier in the unit's code, a local
  or a private type among them, comments and strings left out. **A ruling
  that reaches past the unit being swept goes into `RULED_WORDS` in the
  round that makes it.**

    python plans/name_sweep_classes.py decision          # the counts
    python plans/name_sweep_classes.py decision -v       # and every name in each class
    python plans/name_sweep_classes.py decision --uses   # each one-word variant's uses, from rust-analyzer's index
    python plans/name_sweep_classes.py --to-come         # the counts over every unit still to come

**What it cannot tell.** It matches text. A sentence that writes a field's
name and says nothing of what it holds counts as naming it, and a field
explained in words that never write its name counts as "neither". A doc that
writes only a path through the field (`metadata.source`) does not name the
field, and the count beside "neither" says how many those are. It sorts
fields by where a doc is, never by whether the name reads at a use: that is
a reader's, by the distinct names `-v` lists.

`--uses` needs `rust-analyzer` (`plans/scip_index.py`); the rest does not.
"""

import re
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import name_sweep_coverage as coverage  # noqa: E402
from rust_source import _doc_above, code_only, test_files  # noqa: E402

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace", newline="\n")

ROOT = coverage.ROOT
ARTICLES = {"a", "an", "the"}
ONE_WORD = re.compile(r"[A-Z][a-z0-9]*")
#: Words that stand for something the name does not say. "that" and "which"
#: are left out: in a name they open a clause about a word the name holds
#: (`creatures_that_attacked`).
PRONOUNS = frozenset("it its itself they them their theirs".split())
#: These count only as a name's last word: before a noun they point at it (`ThisTurn`).
DEMONSTRATIVES = frozenset("this these those".split())
#: A name that is one of these and no other word says a relation and neither of its ends.
FUNCTION_WORDS = frozenset("of to from by for with in on at as per than via into onto".split())
#: (the words, the ruling). A capitalized word matches that `CamelCase` word
#: as written, so `Lki` finds `LkiStore` and leaves `ObjectLKI` and
#: `lki_store`; a lowercase word matches in either case.
RULED_WORDS = [
    (("Lki",), "last known information is `LKI` in capitals, as `DecisionOption::ObjectLKI`, or the words in full "
               "(the owner, 2026-12-13, decision/'s whole read, page 5: \"why go lowercase on an abbreviation?\")"),
    (("part", "parts"), "a part of what? One cost of a total cost is a component, as `CostComponent` "
                        "(the owner, 2026-12-13, decision/'s whole read, page 5: \"`Part` reads so loose\")"),
    (("triggering",), "the event a triggered ability triggers on is a \"trigger event\" (CR 603.2), which the CR "
                      "never writes as \"triggering event\" "
                      "(the owner, 2026-12-13, decision/'s whole read, page 6: \"CR uses 'trigger event' for this, we should mirror\")"),
    (("def", "defs"), "written in full, `Definition`: `TokenDefinition` in `types/effects.rs`'s unit, and `AbilityDef`, "
                      "`TriggerDef`, `ReplacementDef`, `RestrictionDef`, `CostModificationDef` and `TriggerMultiplierDef` "
                      "as their units come, with fields and locals `definition`. The fields that hold a "
                      "`TokenDefinition`, `GameAction::CreateTokens.defs` and `GameActionTemplate::CreateTokens.def`, "
                      "and the locals bound off them, come with the units that declare them "
                      "(the owner, 2026-12-23, `types/effects.rs`'s words, group 10 change 1: \"a\"; raised 2026-12-15, "
                      "decision/'s whole read, page 6: that there are both \"is itself a problem\")"),
    (("atom", "atoms"), "the leaf of an effect's tree is an instruction, `Effect::Instruction`, and a function, a local "
                        "or a test that names one says `instruction`; `ManaAtom` is another thing, one unit of mana, "
                        "and keeps its word (the owner, 2026-12-23, `types/effects.rs`'s words, group 2 change 1: \"a\")"),
    (("Source",), "in a type a card is written in, the object whose ability it is takes the card's word, `ThisObject`, "
                  "as `ObjectSet::ThisObjectOnly` and `Condition::ThisObjectUntapped`; the engine's fields and locals "
                  "keep `source`, and `DamageSource` is CR 609.7's source of damage, another thing "
                  "(the owner, 2026-12-23, `types/effects.rs`'s words, group 5 change 2: \"a\")"),
    (("referred",), "what a delayed trigger refers to (CR 603.7c) is \"referenced\" where it is read, as "
                    "`referenced_objects_or_players()` and the arms `EffectRecipient::Referenced` and "
                    "`TriggerSubject::Referenced`, and \"referring to\" where the link is made, as `.referring_to(..)`; "
                    "`decision/`'s `objects_referred_to` was settled before it "
                    "(the owner, 2026-12-28, `types/effects.rs`'s words, group 2 change 4: "
                    "\"Can we do `.referring_to` but a for the rest?\")"),
]
IDENTIFIER = re.compile(r"\b[A-Za-z_][A-Za-z0-9_]*\b")
WORD = re.compile(r"[A-Z]?[a-z0-9]+|[A-Z]+(?![a-z])")


def holds_a_pronoun(name: str) -> bool:
    words = [w.lower() for w in re.findall(r"[A-Z]?[a-z0-9]+|[A-Z]+(?![a-z])", name)]
    return any(w in PRONOUNS for w in words) or (bool(words) and words[-1] in DEMONSTRATIVES)


def words_of(name: str) -> set[str]:
    """The lowercase words of a `CamelCase` or `snake_case` name."""
    return {w.lower() for w in re.findall(r"[A-Z]?[a-z0-9]+|[A-Z]+(?![a-z])", name)}


def first_sentence(doc: str) -> str:
    return re.split(r"(?<=[.:;])\s", doc, maxsplit=1)[0]


def says_only_the_name(doc: str, name: str, owner: str) -> bool:
    said = {w.lower() for w in re.findall(r"[A-Za-z0-9.]+", first_sentence(doc).rstrip("."))} - ARTICLES
    return bool(said) and said <= words_of(name) | words_of(owner.replace("::", "_"))


class Field:
    """A field: where it is declared, and the two docs that could say
    what it holds."""

    __slots__ = ("path", "line", "name", "owner", "own_doc", "owner_doc")

    def __init__(self, path, line, name, owner, own_doc, owner_doc):
        self.path, self.line, self.name, self.owner, self.own_doc, self.owner_doc = path, line, name, owner, own_doc, owner_doc

    def explained_by(self) -> str:
        """`own doc`, `owner's doc` or `neither`."""
        if self.own_doc:
            return "own doc"
        return "owner's doc" if f"`{self.name}`" in self.owner_doc else "neither"

    def written_only_as_a_path(self) -> bool:
        """Whether its owner's doc writes `name.x` and never `name` alone."""
        return self.explained_by() == "neither" and f"`{self.name}." in self.owner_doc


def unit_files(unit: int):
    """(path, text) for each file `unit` owns, test files left out."""
    paths = sorted(p for tree in coverage.TREES for p in (ROOT / tree).rglob("*.rs"))
    tests = test_files(paths, ROOT)
    for p in paths:
        rel = p.relative_to(ROOT).as_posix()
        if rel not in tests and coverage.unit_of(rel) == unit:
            yield rel, p.read_text(encoding="utf-8")


def with_a_pronoun(unit: int) -> list:
    """(path, name) for each of `unit`'s names that holds a pronoun, among
    the names the closing sample draws: every one the inventory lists."""
    return [(rel, n) for rel, text in unit_files(unit) for n in coverage.inventory(rel, text) if holds_a_pronoun(n.name)]


def one_function_word(unit: int) -> list:
    """(path, name) for each of `unit`'s names that is one function word and
    nothing else, among the names the closing sample draws."""
    return [(rel, n) for rel, text in unit_files(unit) for n in coverage.inventory(rel, text) if n.name.lower() in FUNCTION_WORDS]


def with_a_ruled_word(unit: int) -> list:
    """(ruling, identifier, uses, path:line of its first use) for each identifier
    in the code of `unit`'s files that holds a word of `RULED_WORDS`."""
    found: dict = {}
    for rel, text in unit_files(unit):
        code = code_only(text)
        for m in IDENTIFIER.finditer(code):
            words = WORD.findall(m.group(0))
            for ruled, ruling in RULED_WORDS:
                if any(w == r if r[0].isupper() else w.lower() == r for w in words for r in ruled):
                    first = found.setdefault((ruling, m.group(0)), [0, f"{rel}:{code.count(chr(10), 0, m.start()) + 1}"])
                    first[0] += 1
    return [(ruling, name, uses, where) for (ruling, name), (uses, where) in found.items()]


def classes(unit: int) -> tuple[list, list]:
    """(the fields, the variants as (path, name, doc)) of the files `unit` owns."""
    fields, variants = [], []
    for rel, text in unit_files(unit):
        lines = text.splitlines()
        names = coverage.inventory(rel, text)
        starts = {n.name: n.line for n in names if n.kind in ("struct", "enum", "union")}
        starts.update({f"{n.owner}::{n.name}": n.line for n in names if n.kind == "variant"})
        for n in names:
            if n.kind == "variant":
                variants.append((rel, n, _doc_above(lines, n.line)))
            elif n.kind == "field":
                start = starts.get(n.owner, n.line)
                declares = re.compile(rf"\b{re.escape(n.name)}\s*:")
                line = next((i + 1 for i in range(start - 1, len(lines)) if declares.search(lines[i].split("//")[0])), n.line)
                # A field written on its variant's own line has no room for a doc of its own.
                own_doc = "" if line == start else _doc_above(lines, line)
                fields.append(Field(rel, line, n.name, n.owner, own_doc, _doc_above(lines, start)))
    return fields, variants


def foreign_fields(fields: list, variants: list) -> list:
    """(owner, the field names its doc writes in backticks that are fields
    elsewhere in the unit and none of its own)."""
    every = {f.name for f in fields}
    own: dict[str, set] = {}
    docs = {n.full(): doc for _, n, doc in variants}
    for f in fields:
        own.setdefault(f.owner, set()).add(f.name)
        docs.setdefault(f.owner, f.owner_doc)
    out = []
    for owner, doc in docs.items():
        written = set(re.findall(r"`([a-z_][a-z0-9_]*)`", doc)) & every - own.get(owner, set())
        if written:
            out.append((owner, sorted(written)))
    return out


def uses(variants: list) -> dict:
    """Each variant's uses, as (path, line), from rust-analyzer's index of
    both crates: a variant is the symbol declared at its own file and line."""
    import scip_index
    declared = {(rel, n.line): n.full() for rel, n, _ in variants}
    documents = [(crate, doc) for crate, depends_on in (("mtgsim", ()), ("devgui", ("mtgsim",)))
                 for doc in scip_index.read(crate, depends_on)]
    symbol_of = {}
    for crate, doc in documents:
        for line, symbol, is_definition in doc["occurrences"]:
            full = declared.get((f"{crate}/{doc['path']}", line))
            if is_definition and full and symbol.endswith(f"#{full.split('::')[-1]}#"):
                symbol_of[symbol] = full
    found: dict[str, list] = {full: [] for full in declared.values()}
    for crate, doc in documents:
        for line, symbol, is_definition in doc["occurrences"]:
            if not is_definition and symbol in symbol_of:
                found[symbol_of[symbol]].append((f"{crate}/{doc['path']}", line))
    return found


def report(title: str, fields: list, variants: list, pronouns: list, function_words: list, ruled: list, verbose: bool) -> None:
    by = {kind: [f for f in fields if f.explained_by() == kind] for kind in ("own doc", "owner's doc", "neither")}
    one_word = [(rel, n, doc) for rel, n, doc in variants if ONE_WORD.fullmatch(n.name)]
    undocumented = [(rel, n) for rel, n, doc in variants if not doc]
    restated = [(rel, n.line, n.full(), doc) for rel, n, doc in variants if doc and says_only_the_name(doc, n.name, n.owner)]
    restated += [(f.path, f.line, f"{f.owner}::{f.name}", f.own_doc) for f in fields
                 if f.own_doc and says_only_the_name(f.own_doc, f.name, f.owner)]
    print(f"{title}")
    paths = sum(f.written_only_as_a_path() for f in fields)
    foreign = foreign_fields(fields, variants)
    print(f"  fields: {len(fields)}, under {len({f.name for f in fields})} names. A doc of its own {len(by['own doc'])}, "
          f"named in its variant's or struct's doc {len(by["owner's doc"])}, neither {len(by['neither'])} "
          f"({paths} of them written only as a path, `name.x`)")
    print(f"  variants: {len(variants)}. One word {len(one_word)} (candidates for a reader, not misses), "
          f"no doc comment {len(undocumented)}")
    print(f"  doc sentences that say only the name: {len(restated)}")
    print(f"  docs that write a field their own variant lacks: {len(foreign)} (to read)")
    print(f"  names that hold a pronoun: {len(pronouns)} (each is asked what the pronoun stands for)")
    print(f"  names that are one function word: {len(function_words)} (each is asked what the word joins)")
    print(f"  identifiers that hold a ruled word: {len(ruled)}, written {sum(uses for _, _, uses, _ in ruled)} times "
          f"(each takes the ruling, or the unit says why not)")
    if not verbose:
        return
    names = Counter(f.name for f in fields)
    unnamed = Counter(f.name for f in by["neither"])
    print("\n  -- the field names, for a reader, each with how many fields it names and how many no sentence names")
    for name, count in names.most_common():
        print(f"    {name}  {count}" + (f"  ({unnamed[name]} by neither)" if unnamed[name] else ""))
    for kind in ("neither", "owner's doc", "own doc"):
        print(f"\n  -- fields, {kind}")
        for f in by[kind]:
            print(f"    {f.path}:{f.line}  {f.owner}::{f.name}")
    print("\n  -- one-word variants: candidates for a reader, not misses")
    for rel, n, doc in one_word:
        print(f"    {rel}:{n.line}  {n.full()}  /// {first_sentence(doc) or '(no doc comment)'}")
    print("\n  -- variants with no doc comment")
    for rel, n in undocumented:
        print(f"    {rel}:{n.line}  {n.full()}")
    print("\n  -- doc sentences that say only the name")
    for rel, line, full, doc in restated:
        print(f"    {rel}:{line}  {full}  /// {first_sentence(doc)}")
    print("\n  -- docs that write a field their own variant lacks (to read)")
    for owner, written in foreign:
        print(f"    {owner}: {', '.join(written)}")
    print("\n  -- names that hold a pronoun: what does it stand for, at a use?")
    for rel, n in pronouns:
        print(f"    {rel}:{n.line}  {n.full()}")
    print("\n  -- names that are one function word: of what, to what, by what?")
    for rel, n in function_words:
        print(f"    {rel}:{n.line}  {n.full()}")
    print("\n  -- identifiers that hold a ruled word, under each ruling, with how often each is written and where first")
    for _, ruling in RULED_WORDS:
        print(f"    {ruling}")
        for name, uses, where in sorted((name, uses, where) for r, name, uses, where in ruled if r == ruling):
            print(f"      {name}  {uses}  {where}")


def main() -> int:
    args = [a for a in sys.argv[1:] if a not in ("-v", "--uses")]
    verbose = "-v" in sys.argv
    if args == ["--to-come"]:
        fields, variants, pronouns, function_words, ruled = [], [], [], [], []
        for i, (_, _, state) in enumerate(coverage.UNITS):
            if state == "to come":
                unit_fields, unit_variants = classes(i)
                fields += unit_fields
                variants += unit_variants
                pronouns += with_a_pronoun(i)
                function_words += one_function_word(i)
                ruled += with_a_ruled_word(i)
        report("every unit still to come", fields, variants, pronouns, function_words, ruled, verbose)
        return 0
    units = [i for i, (title, _, _) in enumerate(coverage.UNITS) if args and args[0].lower() in title.lower()]
    if len(args) != 1 or len(units) != 1:
        print("usage: python plans/name_sweep_classes.py UNIT [-v | --uses]   (UNIT is text one unit's title holds), or --to-come",
              file=sys.stderr)
        return 2
    fields, variants = classes(units[0])
    if "--uses" in sys.argv:
        one_word = [(rel, n, doc) for rel, n, doc in variants if ONE_WORD.fullmatch(n.name)]
        found = uses(one_word)
        print(f"{coverage.UNITS[units[0]][0]}: the one-word variants, candidates for a reader, and their uses, tests included")
        for _, n, _ in one_word:
            print(f"  {n.full()}  {len(found[n.full()])}")
        print(f"  {len(one_word)} variants, {sum(len(sites) for sites in found.values())} uses")
        return 0
    unit = units[0]
    report(coverage.UNITS[unit][0], fields, variants, with_a_pronoun(unit), one_function_word(unit), with_a_ruled_word(unit), verbose)
    return 0


if __name__ == "__main__":
    sys.exit(main())
