#!/usr/bin/env python3
"""
name_sweep_words - a unit's vocabulary: every word its names are built from,
with the names each word is in, for the owner to rule on a word once.

Not a gate in the `check_*.py` family: it is the sweep's instrument, deleted
with `plans/handoffs/name-and-comment-sweep.md` when the sweep ends. A closing
sample draws 60 unrelated names and meets the same few words many times; this
is read before it, so that a word is read once, beside every name it is in.

    python plans/name_sweep_words.py decision                       # every word, as text
    python plans/name_sweep_words.py decision --groups G --page P   # the owner's page

**What it counts.** The unit's names as the closing sample lists them
(`name_sweep_sample.py`), and each function's parameters, split at `_` and at
a capital. A parameter is printed in parentheses. Beside each word is the
number of names that hold it in the sweep's other units, which is how far a
ruling on it carries.

**The groups file** is written by the session and holds what the code cannot
say: which words name one thing, what each means here, and what the session
would change. The page takes every name, count and code line from the tree.

    # A heading                 one thing the unit has words for
    Prose until the first row.
    word, word: what it means here
      ! what the session flags on that row
    show: Owner::name           one real use of that name, as the sample finds it
    => what the session would do, and what it reaches
    rules: word word            the rules' own words, each meaning what the CR means
    plain: word word            plain English and Rust's own conventions

A page is refused, exit 1, when a word of the unit is in no row and no list,
or a row names a word the unit does not have: the list is whole or it is not
a list.
"""

import argparse
import html
import random
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import name_sweep_coverage as coverage  # noqa: E402
import name_sweep_sample as sample  # noqa: E402
from rust_source import test_files  # noqa: E402

ROOT = coverage.ROOT
AROUND = 2
WORD = re.compile(r"[A-Z]+(?![a-z])|[A-Z]?[a-z]+|\d+")
PARAMETER = re.compile(r"[(,]\s*(?:mut\s+)?([a-z_]\w*)\s*:")


def words_of(name: str) -> set:
    return {w.lower() for part in name.split("_") for w in WORD.findall(part)}


def census(want: str) -> tuple:
    """(the unit's title, its names, {word: the names holding it, a parameter in
    parentheses}, {word: how many names of the other units hold it})."""
    title, names = sample.unit_names(want)
    by_rel = {s.rel: s for s in sample.sources()}
    here = defaultdict(set)
    for n in names:
        for w in words_of(n.name):
            here[w].add(n.name)
        if n.kind in ("fn", "method"):
            span = sample.signature_and_body(n, by_rel[n.path])
            if span is None:
                continue
            signature = " ".join(by_rel[n.path].code[span[0] - 1 : span[0] + 14]).split("{")[0]
            for p in PARAMETER.findall(signature):
                for w in words_of(p):
                    here[w].add(f"({p})")
    own = {(n.path, n.line) for n in names}
    elsewhere = Counter()
    tests = test_files(sorted(p for t in coverage.TREES for p in (ROOT / t).rglob("*.rs")), ROOT)
    for tree in coverage.TREES:
        for p in sorted((ROOT / tree).rglob("*.rs")):
            rel = p.relative_to(ROOT).as_posix()
            if rel in tests or coverage.unit_of(rel) is None:
                continue
            for n in coverage.inventory(rel, p.read_text(encoding="utf-8")):
                if (n.public or n.is_private_function()) and (n.path, n.line) not in own:
                    elsewhere.update(words_of(n.name))
    return title, names, here, elsewhere


class Group:
    def __init__(self, heading: str):
        self.heading, self.prose, self.rows, self.shown, self.would = heading, [], [], [], []


def read_groups(path: Path) -> tuple:
    """(the groups, the rules' words, the plain words)."""
    groups, rules, plain = [], [], []
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line:
            continue
        if line.startswith("# "):
            groups.append(Group(line[2:]))
        elif line.startswith("rules:"):
            rules += line[6:].split()
        elif line.startswith("plain:"):
            plain += line[6:].split()
        elif line.startswith("!"):
            groups[-1].rows[-1][2].append(line[1:].strip())
        elif line.startswith("show:"):
            groups[-1].shown.append(line[5:].strip())
        elif line.startswith("=>"):
            groups[-1].would.append(line[2:].strip())
        elif re.match(r"[a-z0-9, ]+:", line) and not raw.startswith(" "):
            head, meaning = line.split(":", 1)
            groups[-1].rows.append(([w.strip() for w in head.split(",")], meaning.strip(), []))
        else:
            groups[-1].prose.append(line)
    return groups, rules, plain


STYLE = sample.PAGE_STYLE + """
table { border-collapse: collapse; width: 100%; margin: 1rem 0; }
th, td { text-align: left; vertical-align: top; padding: .45rem .6rem;
         border-bottom: 1px solid color-mix(in srgb, currentColor 16%, transparent); }
td.names { font-size: 13px; overflow-wrap: anywhere; }
td.n { white-space: nowrap; }
.flag { background: color-mix(in srgb, gold 24%, transparent); padding: .1rem .35rem; border-radius: 4px; }
.would { border-left: 4px solid color-mix(in srgb, currentColor 45%, transparent); padding: .1rem .9rem; margin: 1rem 0; }
.lists code { margin-right: .5rem; white-space: nowrap; }
"""


def prose(text: str) -> str:
    return re.sub(r"`([^`]+)`", r"<code>\1</code>", html.escape(text))


def some_names(names: set, most: int = 7) -> str:
    listed = sorted(names, key=lambda x: (x.startswith("("), x))
    more = f" and {len(listed) - most} more" if len(listed) > most else ""
    return ", ".join(f"<code>{html.escape(x)}</code>" for x in listed[:most]) + more


def a_use(full: str, names: list, all_sources: list, declared: Counter) -> str:
    """The lines around one real use of the name `full`, the use marked."""
    hits = [n for n in names if n.full() == full] or [n for n in names if n.name == full]
    if len(hits) != 1:
        sys.exit(f"show: {full!r} names {len(hits)} of the unit's names")
    n = hits[0]
    found = sample.site(n, all_sources, declared, random.Random(f"words:{n.full()}"))
    if found is None:
        sys.exit(f"show: {full!r} is used nowhere")
    src, k, _ = found
    lo, hi = max(1, k - AROUND), min(len(src.lines), k + AROUND)
    lines = src.lines[lo - 1 : hi]
    indent = min((len(x) - len(x.lstrip()) for x in lines if x.strip()), default=0)
    rows = "".join(f'<span class="line{" use" if number == k else ""}">{html.escape(x[indent:]) or " "}</span>'
                   for number, x in enumerate(lines, lo))
    return f"<p><code>{html.escape(full)}</code> at <code>{html.escape(src.rel)}:{k}</code></p><pre>{rows}</pre>"


def as_page(title: str, intro: str, names: list, here: dict, elsewhere: Counter, groups: list, rules: list, plain: list) -> str:
    all_sources = sample.sources()
    declared = Counter(m.group(1) for s in all_sources for code in s.code for m in sample.DECLARES.finditer(code))
    out = [f'<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>{html.escape(title)}</title>',
           f'<meta name="color-scheme" content="light dark"><style>{STYLE}</style></head><body>',
           f"<h1>{html.escape(title)}</h1>\n<p>{prose(intro)}</p>"]
    for number, g in enumerate(groups, 1):
        out.append(f"<h2>{number}. {prose(g.heading)}</h2>")
        out += [f"<p>{prose(p)}</p>" for p in g.prose]
        out.append("<table><tr><th>Word</th><th>Names here</th><th>Elsewhere</th><th>What it means here</th></tr>")
        for words, meaning, flags in g.rows:
            held = set().union(*(here[w] for w in words))
            flagged = "".join(f'<br><span class="flag">{prose(f)}</span>' for f in flags)
            out.append(f'<tr><td class="n">{", ".join(f"<code>{w}</code>" for w in words)}</td>'
                       f'<td class="names">{len(held)}: {some_names(held)}</td>'
                       f'<td class="n">{sum(elsewhere[w] for w in words)}</td><td>{prose(meaning)}{flagged}</td></tr>')
        out.append("</table>")
        out += [a_use(full, names, all_sources, declared) for full in g.shown]
        out += [f'<div class="would"><p>{prose(w)}</p></div>' for w in g.would]
    for heading, listed in (("The rules' own words", rules), ("Plain words", plain)):
        out.append(f"<h2>{heading}</h2><p class=\"lists\">"
                   + " ".join(f"<code>{w}</code>&nbsp;{len(here[w])}" for w in sorted(listed)) + "</p>")
    out.append("</body></html>")
    return "\n".join(out)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("unit", help="a word of the unit's title, as name_sweep_coverage.py lists it")
    parser.add_argument("--groups", type=Path, help="the session's groups file")
    parser.add_argument("--page", type=Path, help="write the owner's page here; needs --groups")
    parser.add_argument("--intro", default="", help="the page's opening paragraph")
    args = parser.parse_args()

    title, names, here, elsewhere = census(args.unit)
    if args.groups is None:
        print(f"{title}: {len(names)} names, {len(here)} words; "
              f"{sum(1 for w in here if elsewhere[w])} of them in another unit's names too")
        for w in sorted(here, key=lambda w: (-len(here[w]), w)):
            print(f"{w}\t{len(here[w])}\t{elsewhere[w]}\t" + ", ".join(sorted(here[w])))
        return 0

    groups, rules, plain = read_groups(args.groups)
    placed = Counter(w for g in groups for words, _, _ in g.rows for w in words)
    placed.update(rules)
    placed.update(plain)
    unplaced = sorted(set(here) - set(placed))
    unknown = sorted(set(placed) - set(here))
    twice = sorted(w for w, k in placed.items() if k > 1)
    for label, listed in (("in no row and no list", unplaced), ("not a word of the unit", unknown), ("placed twice", twice)):
        if listed:
            print(f"{label}: {' '.join(listed)}", file=sys.stderr)
    if unplaced or unknown or twice:
        return 1
    flagged = sum(1 for g in groups for _, _, flags in g.rows if flags)
    print(f"{len(here)} words: {sum(len(words) for g in groups for words, _, _ in g.rows)} in {len(groups)} groups "
          f"({flagged} rows flagged), {len(rules)} of the rules' own, {len(plain)} plain", file=sys.stderr)
    if args.page is not None:
        args.page.write_text(as_page(f"The words of {title}", args.intro, names, here, elsewhere, groups, rules, plain),
                             encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
