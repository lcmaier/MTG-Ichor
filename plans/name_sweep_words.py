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
say: which words name one thing, what each means here, and each change the
session proposes. The page takes every name, count and code line from the tree.

    # A heading                 one thing the unit has words for
    Prose until the first row.
    word, word: what it means here
      ! what the session flags on that row, naming the change that answers it
    change 1: what changes, in one line
      status: settled           or withdrawn; left out, the change is open
      said: the owner's answer so far, in their words or close to them
      why: the reason
      at: Owner::name           a site: one real use of that name
      line: path.rs:N           a site: this line, with the lines around it
      swap: Old -> New          the one answer proposed, applied to each site
      candidate a: a name, and what it costs or buys
        swap: Old -> New        that candidate's own, applied to each site
        sketch: code            a line the session wrote, not the tree's
      pick: the session's own choice among the candidates, and why
      reach: how many lines it touches
      or: another answer the owner may prefer
    rules: word word            the rules' own words, each meaning what the CR means
    plain: word word            plain English and Rust's own conventions

A change takes any number of sites and of candidates. At each site the line
that uses the name is shown as it is today and again under each candidate,
among the lines around it as they are today.

**The owner answers a change by its group and its number**, and the changes
of each group are numbered from 1, so a round's new change goes at the end of
its group and no page has the owner answer 43 and then 6. A flag names a
change of its own group (`See change 2`) or of another (`See change 2 of
group 5`). A page is refused, exit 1, when a flag names no change that exists
and does not say the word is `left as it is` or `waits for` another unit; when
a group's numbers are not 1 through its highest, or one is written twice; when
a candidate's swaps change no site's line; or when a word of the unit is in no
row and no list, a row names a word the unit does not have, or a word is
placed twice. `decision/`'s groups file predates the rule and is numbered in
one run down its page.

**A number the owner has seen never moves, and neither does the page's
order.** A change that a round splits keeps its number with a part after a
dot (`27.1`, `27.2`) where it stood, and a question that follows from a
settled change is a part of that change (`26.1`). Each group shows its open
changes, then the answered ones folded under one line. A group may hold
changes and no words: a question of shape is asked ahead of any name.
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
CHANGE_KEYS = ("why", "swap", "at", "line", "reach", "or", "said", "status", "pick", "sketch")
STATUSES = ("open", "settled", "withdrawn")
NO_CHANGE = ("left as it is", "waits for")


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


class Candidate:
    def __init__(self, letter: str, text: str):
        self.letter, self.text, self.swap, self.sketch = letter, text, [], []


class Change:
    def __init__(self, group: int, number: str, title: str):
        self.group, self.number, self.title, self.status = group, number, title, "open"
        self.why, self.swap, self.sites, self.reach, self.others = [], [], [], [], []
        self.said, self.pick, self.sketch, self.candidates = [], [], [], []

    def where(self) -> str:
        return f"group {self.group}, change {self.number}"

    def anchor(self) -> str:
        return f"change-{self.group}-{self.number}"


class Group:
    def __init__(self, heading: str):
        self.heading, self.prose, self.rows, self.changes = heading, [], [], []


def read_groups(path: Path) -> tuple:
    """(the groups, the rules' words, the plain words)."""
    groups, rules, plain = [], [], []
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        key = line.split(":", 1)[0]
        new_change = re.match(r"change (\d+(?:\.\d+)?): (.+)", line)
        new_candidate = re.match(r"candidate ([a-z]): (.+)", line)
        if not line:
            continue
        if line.startswith("# "):
            groups.append(Group(line[2:]))
        elif line.startswith("rules:"):
            rules += line[6:].split()
        elif line.startswith("plain:"):
            plain += line[6:].split()
        elif new_change:
            groups[-1].changes.append(Change(len(groups), new_change.group(1), new_change.group(2)))
        elif raw.startswith(" ") and new_candidate:
            groups[-1].changes[-1].candidates.append(Candidate(new_candidate.group(1), new_candidate.group(2)))
        elif raw.startswith(" ") and key in CHANGE_KEYS:
            change, value = groups[-1].changes[-1], line.split(":", 1)[1].strip()
            # A swap or a sketch after a candidate is that candidate's.
            holder = change.candidates[-1] if change.candidates and key in ("swap", "sketch") else change
            if key == "swap":
                old, new = value.split(" -> ")
                holder.swap.append((old, new))
            elif key == "sketch":
                holder.sketch.append(raw.split("sketch:", 1)[1].removeprefix(" "))
            elif key in ("at", "line"):
                change.sites.append((key, value))
            elif key == "status":
                change.status = value
            else:
                {"why": change.why, "reach": change.reach, "or": change.others, "said": change.said, "pick": change.pick}[key].append(value)
        elif line.startswith("!"):
            groups[-1].rows[-1][2].append(line[1:].strip())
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
.change { border-left: 4px solid color-mix(in srgb, currentColor 45%, transparent); padding: .1rem 1rem; margin: 1.5rem 0; }
.change.done { border-left-color: color-mix(in srgb, currentColor 18%, transparent); margin: .9rem 0; }
.change h3 { margin: .6rem 0; overflow-wrap: anywhere; }
.change.done h3 { font-size: 1rem; font-weight: 600; }
.change p { margin: .5rem 0; }
.said { border-left: 3px solid color-mix(in srgb, currentColor 30%, transparent); padding-left: .7rem; font-style: italic; }
.tag { font-size: 12px; font-weight: 600; padding: .05rem .45rem; border-radius: 4px; margin-right: .5rem;
       border: 1px solid color-mix(in srgb, currentColor 45%, transparent); white-space: nowrap; }
pre .who { display: inline-block; min-width: 3.6em; opacity: .65; }
.lists code { margin-right: .5rem; white-space: nowrap; }
"""


def prose(text: str) -> str:
    return re.sub(r"`([^`]+)`", r"<code>\1</code>", html.escape(text))


def some_names(names: set, most: int = 7) -> str:
    listed = sorted(names, key=lambda x: (x.startswith("("), x))
    more = f" and {len(listed) - most} more" if len(listed) > most else ""
    return ", ".join(f"<code>{html.escape(x)}</code>" for x in listed[:most]) + more


def shown_at(change: Change, names: list, all_sources: list, declared: Counter) -> list:
    """Each (source, line) the change shows: a `line:`'s, or one real use of an `at:`'s name."""
    shown = []
    for key, value in change.sites:
        if key == "line":
            rel, k = value.rsplit(":", 1)
            src = next((s for s in all_sources if s.rel == rel), None)
            if src is None or not 1 <= int(k) <= len(src.lines):
                sys.exit(f"{change.where()}: no line {value}")
            shown.append((src, int(k)))
            continue
        hits = [n for n in names if n.full() == value] or [n for n in names if n.name == value]
        if len(hits) != 1:
            sys.exit(f"{change.where()}: at {value!r} names {len(hits)} of the unit's names")
        found = sample.site(hits[0], all_sources, declared, random.Random(f"words:{hits[0].full()}"))
        if found is None:
            sys.exit(f"{change.where()}: {value!r} is used nowhere")
        shown.append((found[0], found[1]))
    return shown


def swapped(line: str, swaps: list) -> str:
    for old, new in swaps:
        line = re.sub(rf"\b{re.escape(old)}\b", new, line) if re.fullmatch(r"\w+", old) else line.replace(old, new)
    return line


def answers_of(change: Change) -> list:
    """(label, swaps) for each answer a site shows under today's line."""
    answers = [("after", change.swap)] if change.swap else []
    return answers + [(c.letter, c.swap) for c in change.candidates if c.swap]


def at_a_site(change: Change, src, k: int, around: int) -> tuple:
    """(the site as HTML, how many answers changed its line): the lines around
    line `k` as they are today, and line `k` again under each answer."""
    lo, hi = max(1, k - around), min(len(src.lines), k + around)
    lines = src.lines[lo - 1 : hi]
    indent = min((len(x) - len(x.lstrip()) for x in lines if x.strip()), default=0)
    row = lambda who, x, use: (f'<span class="line{" use" if use else ""}"><span class="who">{who}</span>'
                               f'{html.escape(x) or " "}</span>')
    out, changed = [], 0
    for number, x in enumerate(lines, lo):
        out.append(row("today" if number == k else "", x[indent:], False))
        if number == k:
            for label, swaps in answers_of(change):
                after = swapped(x, swaps)
                changed += after != x
                out.append(row(label, after[indent:], True) if after != x else row(label, "(as today)", False))
    return f"<p><code>{html.escape(src.rel)}:{k}</code></p><pre>{''.join(out)}</pre>", changed


def sketched(lines: list) -> str:
    return "<pre>" + "".join(f'<span class="line">{html.escape(x) or " "}</span>' for x in lines) + "</pre>"


def a_change(change: Change, names: list, all_sources: list, declared: Counter) -> str:
    done = change.status != "open"
    out = [f'<div class="change{" done" if done else ""}" id="{change.anchor()}">'
           f'<h3><span class="tag">{change.status}</span>Change {change.number}. {prose(change.title)}</h3>']
    out += [f'<p class="said">You said: {prose(s)}</p>' for s in change.said]
    out += [f"<p>{prose(w)}</p>" for w in change.why]
    shown = [at_a_site(change, src, k, 0 if done else AROUND) for src, k in shown_at(change, names, all_sources, declared)]
    if shown and answers_of(change) and not any(changed for _, changed in shown):
        sys.exit(f"{change.where()}: its swaps change none of the lines it shows")
    for candidate in change.candidates:
        if candidate.swap and shown and not any(swapped(src.lines[k - 1], candidate.swap) != src.lines[k - 1]
                                                for src, k in shown_at(change, names, all_sources, declared)):
            sys.exit(f"{change.where()}: candidate {candidate.letter}'s swaps change none of the lines it shows")
    if change.sketch:
        out.append(sketched(change.sketch))
    out += [site for site, _ in shown]
    for candidate in change.candidates:
        out.append(f"<p><b>{candidate.letter}.</b> {prose(candidate.text)}</p>")
        if candidate.sketch:
            out.append(sketched(candidate.sketch))
    out += [f"<p><b>My pick:</b> {prose(p)}</p>" for p in change.pick]
    out += [f"<p><b>It touches</b> {prose(r)}</p>" for r in change.reach]
    out += [f"<p><b>Or:</b> {prose(o)}</p>" for o in change.others]
    return "\n".join(out) + "</div>"


def as_page(title: str, intro: str, names: list, here: dict, elsewhere: Counter, groups: list, rules: list, plain: list) -> str:
    all_sources = sample.sources()
    declared = Counter(m.group(1) for s in all_sources for code in s.code for m in sample.DECLARES.finditer(code))
    out = [f'<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>{html.escape(title)}</title>',
           f'<meta name="color-scheme" content="light dark"><style>{STYLE}</style></head><body>',
           f"<h1>{html.escape(title)}</h1>\n<p>{prose(intro)}</p>"]
    changes = [c for g in groups for c in g.changes]
    still_open = [c for c in changes if c.status == "open"]
    if still_open:
        by_group = [(number, [c for c in g.changes if c.status == "open"]) for number, g in enumerate(groups, 1)]
        out.append(f"<p><b>Open, {len(still_open)}:</b> "
                   + "; ".join(f"group {number}: " + ", ".join(f'<a href="#{c.anchor()}">{c.number}</a>' for c in open_here)
                               for number, open_here in by_group if open_here)
                   + (f". The other {len(changes) - len(still_open)} are answered, and folded under each group.</p>"
                      if len(still_open) < len(changes) else ".</p>"))
    for number, g in enumerate(groups, 1):
        out.append(f"<h2>Group {number}. {prose(g.heading)}</h2>")
        out += [f"<p>{prose(p)}</p>" for p in g.prose]
        if g.rows:
            out.append(f"<details><summary>The group's {sum(len(words) for words, _, _ in g.rows)} words, to look one up</summary>")
            out.append("<table><tr><th>Word</th><th>Names here</th><th>Elsewhere</th><th>What it means here</th></tr>")
            for words, meaning, flags in g.rows:
                held = set().union(*(here[w] for w in words))
                flagged = "".join(f'<br><span class="flag">{prose(f)}</span>' for f in flags)
                out.append(f'<tr><td class="n">{", ".join(f"<code>{w}</code>" for w in words)}</td>'
                           f'<td class="names">{len(held)}: {some_names(held)}</td>'
                           f'<td class="n">{sum(elsewhere[w] for w in words)}</td><td>{prose(meaning)}{flagged}</td></tr>')
            out.append("</table></details>")
        out += [a_change(c, names, all_sources, declared) for c in g.changes if c.status == "open"]
        answered = [c for c in g.changes if c.status != "open"]
        if answered and len(answered) < len(changes):
            out.append(f"<details><summary>Answered in this group: {', '.join(c.number for c in answered)}</summary>")
            out += [a_change(c, names, all_sources, declared) for c in answered]
            out.append("</details>")
        elif answered:
            out += [a_change(c, names, all_sources, declared) for c in answered]
    for heading, listed in (("The rules' own words", rules), ("Plain words", plain)):
        out.append(f"<h2>{heading}</h2><p class=\"lists\">"
                   + " ".join(f"<code>{w}</code>&nbsp;{len(here[w])}" for w in sorted(listed)) + "</p>")
    out.append("</body></html>")
    return "\n".join(out)


def faults(here: dict, groups: list, rules: list, plain: list) -> list:
    """What makes the groups file no list the owner can answer."""
    placed = Counter(w for g in groups for words, _, _ in g.rows for w in words)
    placed.update(rules)
    placed.update(plain)
    found = [f"in no row and no list: {w}" for w in sorted(set(here) - set(placed))]
    found += [f"not a word of the unit: {w}" for w in sorted(set(placed) - set(here))]
    found += [f"placed twice: {w}" for w, k in sorted(placed.items()) if k > 1]
    # A split change's parts share its whole number, which a flag names.
    numbers = {}
    for group, g in enumerate(groups, 1):
        written = [c.number for c in g.changes]
        numbers[group] = sorted({int(number.split(".")[0]) for number in written})
        if numbers[group] != list(range(1, len(numbers[group]) + 1)):
            found.append(f"group {group}: its changes' numbers are not 1 through {max(numbers[group], default=0)}: {numbers[group]}")
        found += [f"group {group}: change {number} is written twice" for number, k in sorted(Counter(written).items()) if k > 1]
        found += [f"{c.where()}: no status {c.status!r}" for c in g.changes if c.status not in STATUSES]
    for group, g in enumerate(groups, 1):
        for words, _, flags in g.rows:
            for flag in flags:
                # "change 2" is this group's, and "change 2 of group 5" another's.
                named = [(int(m.group(2) or group), int(k))
                         for m in re.finditer(r"\bchanges? (\d+(?:(?:, | and )\d+)*)(?: of group (\d+))?", flag)
                         for k in re.findall(r"\d+", m.group(1))]
                answered = ((named and all(k in numbers.get(of_group, ()) for of_group, k in named))
                            or any(phrase in flag for phrase in NO_CHANGE))
                if not answered:
                    found.append(f"a flag on {', '.join(words)} names no change: {flag}")
    return found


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
    found = faults(here, groups, rules, plain)
    for fault in found:
        print(fault, file=sys.stderr)
    if found:
        return 1
    flagged = sum(1 for g in groups for _, _, flags in g.rows if flags)
    by_status = Counter(c.status for g in groups for c in g.changes)
    print(f"{len(here)} words: {sum(len(words) for g in groups for words, _, _ in g.rows)} in {len(groups)} groups "
          f"({flagged} rows flagged, {sum(by_status.values())} changes: "
          + ", ".join(f"{by_status[s]} {s}" for s in STATUSES if by_status[s]) + "), "
          f"{len(rules)} of the rules' own, {len(plain)} plain", file=sys.stderr)
    if args.page is not None:
        args.page.write_text(as_page(f"The words of {title}", args.intro, names, here, elsewhere, groups, rules, plain),
                             encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
