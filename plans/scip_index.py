"""
scip_index - rust-analyzer's index of a crate, built and read.

Not a gate: it needs `rust-analyzer` on the PATH, which CI does not have.
`rust-analyzer scip` writes every place a crate names something, resolved the
way the compiler resolves it, and for each local, parameter and field the type
it infers. `code_map.py` draws from it; a probe that has to know who names
what can read it the same way.

    python plans/scip_index.py mtgsim     # build if stale, then say what it holds

**What an index holds.** A list of documents, one per `.rs` file:

- `path`, from the crate's folder (`src/engine/actions.rs`);
- `occurrences`: `(line, symbol, is_definition)` for each place a symbol is
  written, lines counted from 1;
- `symbols`: for each symbol the file declares, a `SymbolInfo`: its kind
  (the numbers below), its name, and its signature as rust-analyzer prints
  it, which carries a local's inferred type (`let limit: &TotalLimit`). A
  type alias is printed as what it stands for: a `PlayerId` local is `usize`.

A symbol is a string that is the same in every crate's index
(`rust-analyzer cargo mtgsim 0.1.0 decision/question/TotalLimit#`), so the dev
GUI's uses of the engine's names join to the engine's declarations.

**The format** is SCIP's protobuf, read here with no library: the wire format
is varints and length-prefixed fields, and each reader below names the fields
it wants by their numbers in `scip.proto`.
"""

import shutil
import subprocess
import sys
from collections import namedtuple
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
#: Where every index is kept: a build folder git ignores.
OUT = ROOT / "mtgsim" / "target" / "code-map"

#: `SymbolInformation.kind`: every number rust-analyzer writes for these two
#: crates, named for what the index holds under it. A function is one of four:
#: `FUNCTION` is free, `METHOD` takes `self`, `ASSOCIATED_FUNCTION` is a
#: `Type::new`, and `TRAIT_METHOD` is declared in a trait.
ASSOCIATED_TYPE, CONSTANT, ENUM, VARIANT, FIELD, FUNCTION, MACRO, METHOD, MODULE = 3, 8, 11, 12, 15, 17, 25, 26, 29
PARAMETER, SELF_PARAMETER, STRUCT, TRAIT, TYPE_ALIAS, TYPE_PARAMETER, LOCAL = 37, 44, 49, 53, 55, 58, 61
TRAIT_METHOD, ASSOCIATED_FUNCTION, STATIC = 70, 80, 82

#: What the index says of one symbol, apart from the string that is the symbol.
SymbolInfo = namedtuple("SymbolInfo", "kind name signature")


def _varint(buf, i):
    shift = value = 0
    while True:
        b = buf[i]
        i += 1
        value |= (b & 0x7F) << shift
        if b < 0x80:
            return value, i
        shift += 7


def _fields(buf, i, end):
    """(field number, wire type, value) for each field of the message in buf[i:end];
    a length-prefixed field's value is its (start, end)."""
    while i < end:
        key, i = _varint(buf, i)
        number, wire = key >> 3, key & 7
        if wire == 0:
            value, i = _varint(buf, i)
        elif wire == 2:
            size, i = _varint(buf, i)
            value = (i, i + size)
            i += size
        elif wire == 1:
            value, i = None, i + 8
        elif wire == 5:
            value, i = None, i + 4
        else:
            raise ValueError(f"wire type {wire} at byte {i}: not a SCIP index")
        yield number, wire, value


def _text(buf, span):
    return bytes(buf[span[0]:span[1]]).decode("utf-8", "replace")


def _occurrence(buf, span):
    line, symbol, roles = 0, "", 0
    for number, wire, value in _fields(buf, *span):
        if number == 1 and wire == 2:
            # Packed: start line, start column, then the end. Lines count from 0.
            line = _varint(buf, value[0])[0] + 1
        elif number == 2:
            symbol = _text(buf, value)
        elif number == 3:
            roles = value
    return line, symbol, bool(roles & 1)


def _symbol(buf, span):
    symbol, kind, name, signature = "", 0, "", ""
    for number, _, value in _fields(buf, *span):
        if number == 1:
            symbol = _text(buf, value)
        elif number == 5:
            kind = value
        elif number == 6:
            name = _text(buf, value)
        elif number == 7:
            # A nested Document whose text (its field 5) is the signature.
            signature = next((_text(buf, v) for n, _, v in _fields(buf, *value) if n == 5), "")
    return symbol, SymbolInfo(kind, name, signature)


def _document(buf, span):
    path, occurrences, symbols = "", [], {}
    for number, _, value in _fields(buf, *span):
        if number == 1:
            path = _text(buf, value).replace("\\", "/")
        elif number == 2:
            occurrences.append(_occurrence(buf, value))
        elif number == 3:
            symbol, info = _symbol(buf, value)
            symbols[symbol] = info
    return {"path": path, "occurrences": occurrences, "symbols": symbols}


def decode(index: Path) -> list:
    """Every document of the `.scip` file at `index`."""
    buf = memoryview(index.read_bytes())
    return [_document(buf, value) for number, _, value in _fields(buf, 0, len(buf)) if number == 2]


def _newest_source(crate: str, depends_on: tuple) -> float:
    """When the sources the index of `crate` is built from last changed: its
    own and those of each crate it compiles against. A folder is read with
    its files, since deleting a file changes only the folder it was in."""
    newest = 0.0
    for name in (crate, *depends_on):
        folder = ROOT / name
        trees = [tree for tree in (folder / "src", folder / "tests") if tree.is_dir()]
        for p in [folder / "Cargo.toml", *trees, *(p for tree in trees for p in tree.rglob("*"))]:
            if p.is_dir() or p.suffix == ".rs" or p.name == "Cargo.toml":
                newest = max(newest, p.stat().st_mtime)
    return newest


def read(crate: str, depends_on: tuple = (), rebuild: bool = False) -> list:
    """The documents of `crate`'s index, built first where no index is newer
    than the crate's sources. `depends_on` names the crates in this
    repository it compiles against, whose changes also make its index stale."""
    index = OUT / f"{crate}.scip"
    if rebuild or not index.exists() or index.stat().st_mtime < _newest_source(crate, depends_on):
        if shutil.which("rust-analyzer") is None:
            raise SystemExit("scip_index: `rust-analyzer` is not on the PATH. `rustup component add rust-analyzer` "
                             "installs the one that matches the pinned toolchain.")
        OUT.mkdir(parents=True, exist_ok=True)
        print(f"scip_index: indexing {crate} (about a minute)", file=sys.stderr)
        # It prints a line for each symbol it meets twice, a few hundred of them; they go to a log.
        with open(OUT / f"{crate}.scip.log", "w", encoding="utf-8") as log:
            done = subprocess.run(["rust-analyzer", "scip", ".", "--output", str(index)],
                                  cwd=ROOT / crate, stdout=log, stderr=subprocess.STDOUT)
        if done.returncode != 0 or not index.exists():
            raise SystemExit(f"scip_index: rust-analyzer failed on {crate}; see {OUT / (crate + '.scip.log')}")
    return decode(index)


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__.split("\n\n")[0].strip(), file=sys.stderr)
        print("usage: python plans/scip_index.py CRATE", file=sys.stderr)
        return 2
    documents = read(sys.argv[1])
    occurrences = sum(len(d["occurrences"]) for d in documents)
    declared = sum(len(d["symbols"]) for d in documents)
    print(f"{sys.argv[1]}: {len(documents)} files, {occurrences:,} occurrences, {declared:,} symbols declared")
    for d in sorted(documents, key=lambda d: -len(d["occurrences"]))[:5]:
        print(f"  {d['path']}: {len(d['occurrences']):,} occurrences, {len(d['symbols']):,} symbols")
    return 0


if __name__ == "__main__":
    sys.exit(main())
