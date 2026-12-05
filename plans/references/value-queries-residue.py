"""How far a design note's Scryfall queries can be trusted: the queries read
against a second instrument, then a broad net's residue.

    python plans/references/value-queries-residue.py              # the three checks
    python plans/references/value-queries-residue.py --narrowings # how cards narrow a value question

Behind `values-kept-past-the-resolution`'s design note
(`plans/handoffs/values-chosen-at-resolution.md`, "How far the queries can be
trusted" and decision 6), after the owner asked at round 1 how the note knew
its ten queries were exhaustive.

WHAT IT DOES
------------
No regex over printed text proves itself exhaustive. What bounds its misses
is a second instrument read against it, with every disagreement read by hand:

1. The note's queries 1-9 (a change whose value is chosen) and query 10 (a
   card name at a resolution), rewritten from Scryfall's syntax, against
   `choice-kinds-census.py`'s clause-level families and
   `chosen-value-readers-census.py`'s readers. Each side's cards the other
   lacks are printed.
2. A broad net (any value-choice wording) less both instruments. The residue
   that names a value is printed by phrase, to be read.
3. `--narrowings`: how a card narrows what a value question offers, across
   every kind and every timing (decision 6's table).

INPUT
-----
`.census-cast.json` beside this script, `cast-census.py`'s cache of every
Commander-legal paper card. The card's own name is read as "~", as Scryfall's
`~` reads it, and reminder text is stripped first.
"""
import importlib.util
import os
import re
import sys
from collections import OrderedDict, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, file))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


ck = load("ck", "choice-kinds-census.py")
cv = load("cv", "chosen-value-readers-census.py")
R = lambda p: re.compile(p, re.I)

KEYWORDS = r"(?:flying|first strike|hexproof|indestructible|vigilance|lifelink|deathtouch|trample|haste|menace|reach|double strike)"
AS_IT_ENTERS = R(r"as (?:this|~)[^.]* enters|enters, (?:you may )?choose")
# The note's queries, numbered as the note numbers them. The flag says whether
# the note took "as it enters" out.
QUERIES = OrderedDict([
    (1, (R(r"becomes? (?:the creature type of your choice|that type|the chosen (?:creature )?type|that creature type)"), True)),
    (2, (R(r"creature type other than"), False)),
    (3, (R(r"in addition to its other (?:colors|types|creature types)"), True)),
    (4, (R(r"basic land type of your choice|choose a basic land type"), False)),
    (5, (R(r"becomes? (?:the chosen color|that color|the color (?:or colors )?of your choice|the colors? of your choice)"), False)),
    (6, (R(r"colors? or colors of your choice"), False)),
    (7, (R(r"gains? your choice of"), False)),
    (8, (R(r"choose " + KEYWORDS + r"[^.]*(?: or |, )"), False)),
    (9, (R(r"protection from (?:the chosen color|that color|the color of your choice|the colors? of your choice|each color with|the chosen"
           r"|the card type of your choice|the creature type of your choice)|hexproof from (?:the chosen|that color|the color of your choice)"
           r"|landwalk of (?:the chosen|your choice|that)"), False)),
    (10, (R(r"choose a [a-z ]*card name"), False)),
])
QUERY_3_ALSO = R(r"chosen|of your choice|that type|that color")
QUERY_10_LESS = R(r"enters, (?:you may )?(?:choose|look)|before the game")

NET = R(r"\b(?:of (?:your|their|its controller's|that player's) choice|your choice of|the chosen|last chosen"
        r"|chosen (?:color|colors|type|name|names|creature type|land type|card type|keyword|number|quality|player)"
        r"|that (?:color|creature type|land type|card type|name|card name|keyword|quality)\b"
        r"|chooses? (?:a|an|one|two|any) [\w -]{0,25}?(?:color|type|name|keyword|quality|ability)\b|name a card|named card|guess)")
NAMES_A_VALUE = R(r"\b(?:the |a |an |one |two )?(?:color|colors|creature type|land type|basic land type|nonbasic land type|planeswalker type"
                  r"|card type|type|name|card name|keyword|ability|abilities|number|quality)(?: or colors)? of (?:your|their|its controller's|that player's) choice"
                  r"|your choice of [^.]{0,60}|the chosen (?:color|colors|type|name|creature type|land type|card type|keyword|number|quality)"
                  r"|that (?:color|creature type|land type|card type|name|card name|keyword|quality)\b"
                  r"|choose (?:a|an|any) [\w -]{0,25}?(?:color|type|name|keyword|quality)\b|chooses (?:a|an|one) [\w -]{0,25}?(?:color|type|name)\b|guess")

KIND = (r"(?:colou?rs?|creature types?|land types?|basic land types?|nonbasic land types?|planeswalker types?|card types?|permanent types?"
        r"|[\w,-]+(?: [\w,-]+){0,3} card names?|card names?|names?|keywords?|numbers?|abilit(?:y|ies))")
KEYWORDS_ALL = (r"(?:flying|first strike|double strike|deathtouch|hexproof|indestructible|lifelink|menace|reach|trample|vigilance|haste|defender"
                r"|shroud|fear|intimidate|horsemanship|banding|flanking|shadow|islandwalk|swampwalk|forestwalk|mountainwalk|plainswalk)")
NARROWINGS = OrderedDict([
    ("not at all: the kind's whole list", R(
        r"\bchooses? (?:a|one|two|three|any) (?:colors?|creature types?|land types?|card types?|planeswalker types?|card names?)\b(?! other| of a| among| from| that)"
        r"|\b(?:the )?(?:color|creature type|card type|basic land type)s? of (?:your|their) choice\b")),
    ("a sub-kind the rules name", R(
        r"\bchooses? an? (?:basic|nonbasic) land type\b|\bbasic land type of (?:your|their) choice\b|\bchooses? (?:a|an|any) (?:[\w,-]+ ){1,4}card names?\b")),
    ("a printed list", R(
        r"\byour choice of (?:a |an )?" + KEYWORDS_ALL + r"\b|\bchoose " + KEYWORDS_ALL + r"(?:,| or)"
        r"|\bchooses? (?:artifact|creature|enchantment|instant|sorcery|land|planeswalker|battle)(?:, [a-z]+)*,? or [a-z]+\b"
        r"|\bfrom among [A-Z][\w' ,]+, and [A-Z][\w' ]+"
        r"|\bchooses? (?:\d|one|two|three|four|five|zero)(?:, (?:\d|one|two|three|four|five))*,? or (?:\d|one|two|three|four|five|six|seven|eight|nine|ten)\b"
        r"|\bchooses? (?:white|blue|black|red|green)(?:, (?:white|blue|black|red|green))*,? or (?:white|blue|black|red|green)\b")),
    ("the kind less a printed value, \"other than\"", R(
        r"\bchooses? (?:a|an|any) " + KIND + r" other than\b|\b" + KIND + r" of (?:your|their) choice other than\b")),
    ("the values some objects have", R(
        r"\bchooses? (?:a|an|one|the) (?:colou?r|creature type|card type|land type|name|card name|mana value|power)s? (?:of|among|from among|shared by|that)\b(?! your choice)"
        r"|\bchoose the name of\b|\bamong (?:the )?(?:colors|creature types|card types) (?:of|among)\b")),
    ("less this resolution's earlier answers, \"another\"", R(
        r"\bchooses? (?:another|a second|a third|a different|two different|three different) (?:colou?rs?|creature types?|card types?|card names?|land types?|basic land types?|numbers?)\b")),
    ("less the ability's earlier answers, \"that hasn't been chosen\"", R(
        r"\b(?:hasn't|has not|haven't) been chosen\b|\bnot (?:previously )?chosen\b")),
])


def texts():
    fetched, cards = ck.load()
    out = {}
    for card in cards:
        text = ck.REMINDER.sub("", card.get("text") or "")
        for name in card["name"].split(" // "):
            if name:
                text = text.replace(name, "~")
        out[card["name"]] = text
    return fetched, cards, out


def query_hits(text_by_name):
    hits = defaultdict(set)
    for name, text in text_by_name.items():
        for number, (rx, less_as_it_enters) in QUERIES.items():
            if not rx.search(text):
                continue
            if number == 3 and not QUERY_3_ALSO.search(text):
                continue
            if less_as_it_enters and AS_IT_ENTERS.search(text):
                continue
            if number == 10 and QUERY_10_LESS.search(text):
                continue
            hits[number].add(name)
    return hits


def excerpt(text, match, before=60, after=110):
    return text[max(0, match.start() - before):match.end() + after].replace("\n", " / ")


def checks():
    fetched, cards, text_by_name = texts()
    print(f"corpus fetched {fetched}, {len(cards)} cards")
    hits = query_hits(text_by_name)
    changes = set().union(*(hits[n] for n in range(1, 10)))
    print("queries:", ", ".join(f"{n}: {len(hits[n])}" for n in QUERIES), f"; 1-9 together: {len(changes)}")

    _, found = cv.rows()
    by_name = {f["name"]: f for f in found}
    not_a_change = ("a player", "a word", "a number", "a card name")
    census_changes = {f["name"] for f in found
                      if ("a change's parameter" in f["readers"] or f["inline"])
                      and not any(k.startswith(not_a_change) for k in f["kinds"])}
    print(f"\n1. Changes. The census's changes and inline choices: {len(census_changes)}; the queries miss {len(census_changes - changes)}:")
    for name in sorted(census_changes - changes):
        print(f"     {name} {by_name[name]['kinds']} | {by_name[name]['text'][:150]}")

    census_names = {f["name"] for f in found if "a card name" in f["kinds"]}
    print(f"\n   Card names at a resolution: the census {len(census_names)}, query 10 {len(hits[10])}")
    for name in sorted(census_names - hits[10]):
        print(f"     the census alone: {name} | {by_name[name]['text'][:140]}")
    for name in sorted(hits[10] - census_names):
        print(f"     the query alone: {name} | {text_by_name[name][:150].replace(chr(10), ' / ')}")

    value_families = [k for k in ck.FAMILIES if k.startswith("value ") or "card name narrowed" in k or "printed few" in k]
    in_census = {c["name"] for c in cards
                 if any(ck.FAMILIES[k](c, ck.REMINDER.sub("", c.get("text") or "")) for k in value_families)}
    net = {name for name, text in text_by_name.items() if NET.search(text)}
    residue = sorted(net - changes - hits[10] - in_census)
    by_phrase = defaultdict(list)
    for name in residue:
        match = NAMES_A_VALUE.search(text_by_name[name])
        if match:
            phrase = re.sub(r"your choice of .*", "your choice of ...", match.group(0).lower())
            by_phrase[phrase].append((name, excerpt(text_by_name[name], match, 90, 110)))
    named = sum(len(v) for v in by_phrase.values())
    print(f"\n2. The broad net: {len(net)} cards; {len(residue)} in neither the queries nor the census; {named} name a value:")
    for phrase, rows in sorted(by_phrase.items(), key=lambda kv: -len(kv[1])):
        print(f"\n   {len(rows)} {phrase!r}")
        for name, text in rows:
            print(f"     {name} | {text}")


def narrowings():
    fetched, cards, text_by_name = texts()
    print(f"corpus fetched {fetched}, {len(cards)} cards; every timing")
    for label, rx in NARROWINGS.items():
        rows = [(name, excerpt(text, m, 50, 70)) for name, text in text_by_name.items() for m in [rx.search(text)] if m]
        print(f"\n{len(rows):5d}  {label}")
        for name, text in rows if len(rows) <= 40 else rows[:10]:
            print(f"         {name} | {text}")


if __name__ == "__main__":
    narrowings() if "--narrowings" in sys.argv else checks()
