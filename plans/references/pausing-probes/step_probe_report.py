"""Read `step_probe_patch.py`'s records: where a game's questions are asked.

Usage: python -I step_probe_report.py <dir> [pool ...]

Expects `probe_<pool>_<board>_<run>.tsv` for boards `2p`, `4p` and `cmd` and
runs 1 to 3, and reads `probe_<pool>_<board>_clone.tsv` where it exists (a run
with `STEP_PROBE_CLONE` set, whose clone column is filled).

A question is **a procedure's** when nothing was resolving, no event's batch
was open, and its kind is one a top-level procedure of the turn asks. Every
other question is **beneath a procedure**. Running again to a question beneath
one costs the engine time since the game's held copy was taken, and the report
prices three places to take it: at each answer to a procedure's question, also
as each stack object begins to resolve, and also as the resolver begins each
instruction of the effect it walks.
"""
import collections
import pathlib
import statistics
import sys

STEP_KINDS = {
    "ChoosePriorityAction",
    # casting and activating, CR 601.2b-d, and a trigger's placement
    "ChooseModes", "ChooseXValue", "ChooseAlternativeCost", "ChooseAdditionalCosts",
    "ChooseTargets", "DivideAmongRecipients", "ChoosePlayer",
    # CR 601.2f-h
    "OrderCostReductions", "ManaAbilityWindow", "ChooseManaTypesToPayGeneric",
    "ChooseSacrificeForCost", "OrderCostPayments",
    # CR 508.1, 509.1, 510.1
    "DeclareAttackers", "DeclareBlockers", "AssignCombatDamage", "AssignTrampleDamage",
    # CR 603.3b, 514.1, 704.5j, 903.9a
    "OrderTriggers", "Discard", "ChooseLegendToKeep", "PutCommanderInCommandZone",
}
BOARDS = ("2p", "4p", "cmd")
CLASSES = ("a procedure's", "as an effect resolves", "inside an event", "other code beneath")
Record = collections.namedtuple("Record", "tier kind engine_ns events clone_ns resolution_ns instruction_ns")


def load(path):
    games = collections.defaultdict(lambda: {"records": [], "tail": 0, "resolutions": 0, "instructions": 0})
    for line in open(path, encoding="utf-8", errors="replace"):
        field = line.rstrip("\n").split("\t")
        if field[0] == "P" and len(field) == 9:
            games[int(field[1])]["records"].append(
                Record(int(field[2]), field[3], int(field[4]), int(field[5]), int(field[6]), int(field[7]), int(field[8])))
        elif field[0] == "E" and len(field) == 5:
            games[int(field[1])]["tail"] = int(field[2])
            games[int(field[1])]["resolutions"] = int(field[3])
            games[int(field[1])]["instructions"] = int(field[4])
    return games


def class_of(record):
    if record.tier == 2:
        return CLASSES[2]
    if record.tier == 1:
        return CLASSES[1]
    return CLASSES[0] if record.kind in STEP_KINDS else CLASSES[3]


def is_a_procedures(record):
    return class_of(record) == CLASSES[0]


def is_a_priority_prompt(record):
    return record.tier == 0 and record.kind == "ChoosePriorityAction"


AT_QUESTIONS, AT_RESOLUTIONS, AT_INSTRUCTIONS = 0, 1, 2


def reruns(game, holds_a_copy, also_at=AT_QUESTIONS):
    """For each question `holds_a_copy` is false for, the engine time run
    again to reach it: back to the last question it is true for, or, with
    `also_at`, to the start of the resolution or of the instruction under
    way where that is nearer."""
    since = 0
    for record in game["records"]:
        since += record.engine_ns
        if holds_a_copy(record):
            since = 0
        elif also_at == AT_RESOLUTIONS and record.resolution_ns:
            yield record, min(since, record.resolution_ns)
        elif also_at == AT_INSTRUCTIONS and record.resolution_ns:
            yield record, min(since, record.resolution_ns, record.instruction_ns)
        else:
            yield record, since


def forks_played_one_question_on(game, also_at):
    """For each question, what a copy taken there and played to the next
    question costs in engine time: the run again to reach it, none where a
    procedure asked, and then the run from its answer to the next question."""
    again = {id(record): ns for record, ns in reruns(game, is_a_procedures, also_at)}
    records = game["records"]
    for place, record in enumerate(records):
        to_the_next_question = records[place + 1].engine_ns if place + 1 < len(records) else game["tail"]
        yield record, again.get(id(record), 0) + to_the_next_question


def played_out(game):
    """For each question beneath a procedure, the engine time from its answer
    to the next procedure's question: what a run that cannot stop there
    spends playing on with answers nobody gave."""
    records = game["records"]
    after = game["tail"]
    to_the_steps_end = [0] * len(records)
    for place in range(len(records) - 1, -1, -1):
        to_the_steps_end[place] = after
        after = records[place].engine_ns if is_a_procedures(records[place]) else after + records[place].engine_ns
    return sum(ns for record, ns in zip(records, to_the_steps_end) if not is_a_procedures(record))


def engine_ns(games):
    return sum(record.engine_ns for game in games.values() for record in game["records"]) + sum(game["tail"] for game in games.values())


def rerun_share(games, holds_a_copy, also_at=AT_QUESTIONS):
    again = sum(ns for game in games.values() for _, ns in reruns(game, holds_a_copy, also_at))
    return 100 * again / engine_ns(games)


def percentile(values, share):
    ordered = sorted(values)
    return ordered[min(len(ordered) - 1, int(share * len(ordered)))]


def spread(values):
    return f"mean {statistics.mean(values) / 1e3:.1f}, p50 {percentile(values, 0.5) / 1e3:.1f}, p95 {percentile(values, 0.95) / 1e3:.1f}, max {max(values) / 1e3:.1f}"


def report(directory, pool):
    print(f"# pool `{pool}`")
    for board in BOARDS:
        runs = [load(path) for run in (1, 2, 3) if (path := directory / f"probe_{pool}_{board}_{run}.tsv").exists()]
        if not runs:
            continue
        games = runs[0]
        count = len(games)
        by_class = collections.Counter()
        kinds = collections.defaultdict(collections.Counter)
        gaps = []
        followed = followed_by_events = 0
        for game in games.values():
            last_was_a_steps = False
            for record in game["records"]:
                asked_from = class_of(record)
                by_class[asked_from] += 1
                kinds[asked_from][record.kind] += 1
                gaps.append(record.engine_ns)
                if last_was_a_steps:
                    followed += 1
                    followed_by_events += record.events > 0
                last_was_a_steps = asked_from == CLASSES[0]
        questions = sum(by_class.values())
        engine_ms = statistics.median(engine_ns(run) / len(run) / 1e6 for run in runs)
        resolutions = sum(game["resolutions"] for game in games.values()) / count
        instructions = sum(game["instructions"] for game in games.values()) / count
        print(f"\n## {board}: {count} games, {questions / count:.1f} questions a game, {engine_ms:.1f} ms of engine a game, "
              f"{statistics.mean(gaps) / 1e3:.1f} µs of engine a question, {resolutions:.1f} stack objects resolved a game, "
              f"{instructions:.1f} instructions walked")
        for name in CLASSES:
            top = ", ".join(f"{kind} {n / count:.2f}" for kind, n in kinds[name].most_common(8))
            print(f"  {name}: {by_class[name] / count:.2f} a game ({100 * by_class[name] / questions:.2f}%)  {top}")
        beneath = questions - by_class[CLASSES[0]]
        print(f"  beneath a procedure in all: {beneath / count:.2f} a game, {100 * beneath / questions:.2f}% of questions")
        print(f"  answers to a procedure's question followed by an event before the next question: "
              f"{100 * followed_by_events / max(followed, 1):.1f}%")
        for label, holds_a_copy, also_at in (
            ("priority prompts only (the 2026-11-01 anchors, the control row)", is_a_priority_prompt, AT_QUESTIONS),
            ("every procedure's question", is_a_procedures, AT_QUESTIONS),
            ("every procedure's question, and each resolution's start", is_a_procedures, AT_RESOLUTIONS),
            ("every procedure's question, and each instruction's start", is_a_procedures, AT_INSTRUCTIONS),
        ):
            shares = [rerun_share(run, holds_a_copy, also_at) for run in runs]
            print(f"  a copy at {label}: +{statistics.median(shares):.2f}% of engine time run again (runs {min(shares):.2f} to {max(shares):.2f})")
        for label, also_at in (("a copy at every procedure's question", AT_QUESTIONS), ("and at each resolution's start", AT_RESOLUTIONS),
                               ("and at each instruction's start", AT_INSTRUCTIONS)):
            by_kind = collections.defaultdict(list)
            for game in games.values():
                for record, ns in reruns(game, is_a_procedures, also_at):
                    by_kind[(class_of(record), record.kind)].append(ns)
            if not by_kind:
                continue
            everything = [ns for values in by_kind.values() for ns in values]
            print(f"  run again before a question beneath a procedure, {label}, µs: {spread(everything)}")
            for asked_from in CLASSES[1:3]:
                of_class = [ns for (its_class, _), values in by_kind.items() if its_class == asked_from for ns in values]
                if of_class:
                    print(f"      {asked_from}: {spread(of_class)}")
            if also_at == AT_QUESTIONS:
                for (asked_from, kind), values in sorted(by_kind.items(), key=lambda item: -len(item[1])):
                    print(f"    {kind:55s} {asked_from:22s} {len(values) / count:6.2f} a game  {spread(values)}")
        finishing = [100 * sum(played_out(game) for game in run.values()) / engine_ns(run) for run in runs]
        print(f"  a run that plays on to the next procedure's question where it cannot stop: +{statistics.median(finishing):.2f}% of engine time more (runs {min(finishing):.2f} to {max(finishing):.2f})")
        clone_path = directory / f"probe_{pool}_{board}_clone.tsv"
        if clone_path.exists():
            clones = [record.clone_ns for game in load(clone_path).values() for record in game["records"]]
            print(f"  one clone and its drop at a question, µs: {spread(clones)}")
            clone_ms = statistics.mean(clones) / 1e6
            print(f"  a clone at every answer: +{100 * clone_ms * questions / count / engine_ms:.2f}% of engine time; "
                  f"a clone as each stack object begins to resolve: +{100 * clone_ms * resolutions / engine_ms:.2f}%; "
                  f"a clone as each instruction begins: +{100 * clone_ms * instructions / engine_ms:.2f}%")
            clone_us = statistics.mean(clones) / 1e3
            print("  a copy played one question on, a clone and the run again and the run to the next question, mean µs:")
            for label, also_at in (("copies at every procedure's question", AT_QUESTIONS), ("and at each resolution's start", AT_RESOLUTIONS),
                                   ("and at each instruction's start", AT_INSTRUCTIONS)):
                by_class = collections.defaultdict(list)
                for game in games.values():
                    for record, ns in forks_played_one_question_on(game, also_at):
                        by_class[class_of(record)].append(ns)
                everything = [ns for values in by_class.values() for ns in values]
                beneath = [ns for name in CLASSES[1:] for ns in by_class[name]]
                cells = [f"at any question {clone_us + statistics.mean(everything) / 1e3:.1f}"]
                if beneath:
                    cells.append(f"at one beneath a procedure {clone_us + statistics.mean(beneath) / 1e3:.1f}")
                cells += [f"{name} {clone_us + statistics.mean(by_class[name]) / 1e3:.1f}" for name in CLASSES[1:3] if by_class[name]]
                print(f"      {label}: {'; '.join(cells)}")
    print()


directory = pathlib.Path(sys.argv[1])
for pool in sys.argv[2:] or ("performance", "stress"):
    report(directory, pool)
