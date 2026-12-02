"""Check the kept list's rules against what the cards mean, exhaustively.

Two things are run side by side over every sequence of choose steps up to a
length:

  the LIST      what the note's rules build: one record for each choose step
                that ran, an unmarked step first removing the earlier records
                of its kind.
  the MEANING   nothing is ever removed. Every step that ran stays in a
                history, and each read is worked out from the whole history:
                "the chosen" is what the most recent step of its kind chose;
                "chosen this way" is everything chosen by the steps of its
                kind since the last one that was not marked.

After every step both are asked both reads, and before every question both
say which options a marked step leaves out. Any difference is printed.

`--old` runs the rules as the note first wrote them (a marked step whose
choice is never made keeps a record with no answers, an unmarked one keeps
nothing, and a record with no answers reads as never made). It is the
control: the check has to be able to fail.
"""
import itertools
import sys

OLD = "--old" in sys.argv
UNIVERSE = 3  # values a choice can pick from; small, so options run out

NEVER = "never-made"


# --- the LIST ---------------------------------------------------------------
class KeptList:
    def __init__(self):
        self.records = []  # [kind, marked, answers]; answers None = never made

    def keep_as(self, kind, answers, marked):
        if not marked:
            self.records = [r for r in self.records if r[0] != kind]
        if OLD:
            if answers is None and not marked:
                return  # as today: nothing of the kind is left
            answers = [] if answers is None else answers
        self.records.append([kind, marked, None if answers is None else list(answers)])

    def add_answer(self, kind, answer):
        last = [r for r in self.records if r[0] == kind][-1]
        last[2].append(answer)

    def last_kept_as(self, kind):
        mine = [r for r in self.records if r[0] == kind]
        if not mine or mine[-1][2] is None:
            return NEVER
        if OLD and not mine[-1][2]:
            return NEVER  # "a record with no answer is a choice never made"
        return tuple(mine[-1][2])

    def all_kept_as(self, kind):
        mine = [r for r in self.records if r[0] == kind]
        made = [r for r in mine if r[2] is not None]
        if not mine or not made:
            return NEVER
        return tuple(a for r in made for a in r[2])

    def invariant_problem(self):
        for kind in {r[0] for r in self.records}:
            mine = [r for r in self.records if r[0] == kind]
            if any(not r[1] for r in mine[1:]):
                return f"an unmarked record of kind {kind} is not the first of its kind"
        return None


# --- the MEANING ------------------------------------------------------------
class History:
    def __init__(self):
        self.steps = []  # [kind, marked, outcome]; nothing is ever removed

    def begin(self, kind, marked, outcome):
        self.steps.append([kind, marked, outcome])

    def add_answer(self, answer):
        self.steps[-1][2].append(answer)

    def the_chosen(self, kind):
        mine = [s for s in self.steps if s[0] == kind]
        if not mine or mine[-1][2] is None:
            return NEVER
        return tuple(mine[-1][2])

    def chosen_this_way(self, kind):
        mine = [s for s in self.steps if s[0] == kind]
        start = max((i for i, s in enumerate(mine) if not s[1]), default=0)
        chain = [s for s in mine[start:] if s[2] is not None]
        if not mine[start:] or not chain:
            return NEVER
        return tuple(a for s in chain for a in s[2])


def values_of(read):
    return set() if read == NEVER else {v for answer in read for v in answer}


# --- one choose step, run on both ---------------------------------------------
FORMS = ["never", "value", "objects0", "objects1", "objects2", "walk0", "walk1", "walk2"]


def run(sequence):
    kept, meant = KeptList(), History()
    for step, (kind, marked, form) in enumerate(sequence):
        def offered():
            left_out_list = values_of(kept.all_kept_as(kind)) if marked else set()
            left_out_meaning = values_of(meant.chosen_this_way(kind)) if marked else set()
            if left_out_list != left_out_meaning:
                raise AssertionError(f"step {step}: options left out differ: list {left_out_list}, meaning {left_out_meaning}")
            return [v for v in range(UNIVERSE) if v not in left_out_list]

        if form == "never":
            kept.keep_as(kind, None, marked)
            meant.begin(kind, marked, None)
        elif form == "value":  # a player, a color: none left to choose is never made
            options = offered()
            answers = [frozenset({options[0]})] if options else None
            kept.keep_as(kind, answers, marked)
            meant.begin(kind, marked, None if answers is None else list(answers))
        elif form.startswith("objects"):  # none to choose among is an answer that chose nothing
            options = offered()
            answers = [frozenset(options[: int(form[-1])])]
            kept.keep_as(kind, answers, marked)
            meant.begin(kind, marked, list(answers))
        else:  # a walk: opened with no answers, then one for each player who can choose
            kept.keep_as(kind, [], marked)
            meant.begin(kind, marked, [])
            for _ in range(int(form[-1])):
                options = offered()
                if options:
                    kept.add_answer(kind, frozenset({options[0]}))
                    meant.add_answer(frozenset({options[0]}))

        problem = kept.invariant_problem()
        if problem:
            raise AssertionError(f"step {step}: {problem}")
        for k in (0, 1):
            if kept.last_kept_as(k) != meant.the_chosen(k):
                raise AssertionError(f"step {step}: 'the chosen' of kind {k}: list {kept.last_kept_as(k)}, meaning {meant.the_chosen(k)}")
            if kept.all_kept_as(k) != meant.chosen_this_way(k):
                raise AssertionError(f"step {step}: 'chosen this way' of kind {k}: list {kept.all_kept_as(k)}, meaning {meant.chosen_this_way(k)}")


def sweep(kinds, longest):
    alphabet = [(k, m, f) for k in kinds for m in (False, True) for f in FORMS]
    ran, failures = 0, []
    for length in range(1, longest + 1):
        for sequence in itertools.product(alphabet, repeat=length):
            ran += 1
            try:
                run(sequence)
            except AssertionError as error:
                if len(failures) < 3:
                    failures.append((sequence, str(error)))
                elif len(failures) == 3:
                    failures.append(None)
    return ran, [f for f in failures if f], len(failures) > 3


print("rules:", "as first written (control)" if OLD else "as amended")
for kinds, longest in (((0, 1), 4), ((0,), 5)):
    ran, failures, more = sweep(kinds, longest)
    print(f"  kinds {kinds}, up to {longest} steps: {ran:,} sequences, {'FAILED' if failures else 'no difference'}")
    for sequence, error in failures:
        print("    ", [(k, 'marked' if m else 'plain', f) for k, m, f in sequence])
        print("       ", error)
    if more:
        print("     ... and more")
