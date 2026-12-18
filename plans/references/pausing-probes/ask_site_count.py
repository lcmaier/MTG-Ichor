"""Count where the engine asks, who answers, and what stands between them.

Usage: python plans/references/pausing-probes/ask_site_count.py

Reads the tree it is run from and prints the counts
`plans/handoffs/pausing-as-steps-design.md` cites: the calls to an `ask_*`
function outside `decision/`, by file and by whether a top-level procedure of
the turn makes them; the `ask_*` functions and the `Question` arms; the
`DecisionProvider` implementors by folder; and the functions whose signature
takes a provider or an `ActionContext`, which carries one.
"""
import collections
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[3]
SRC = ROOT / "mtgsim" / "src"

# The top-level procedure a file's asks belong to. A file missing here is
# code beneath a step.
A_STEPS = {
    "engine/priority.rs": "the priority round, CR 117.3-4",
    "engine/put_on_stack.rs": "casting, activating and a trigger's announcement, CR 601.2b-d, 602.2b, 603.3c-d",
    "engine/cost_determination/total.rs": "the total cost, CR 601.2f",
    "engine/costs.rs": "paying, CR 601.2h",
    "engine/payment_order.rs": "paying, CR 601.2h",
    "engine/combat/steps.rs": "declaring attackers and blockers, CR 508.1, 509.1",
    "engine/combat/resolution.rs": "assigning combat damage, CR 510.1",
    "engine/combat/keywords.rs": "assigning combat damage, CR 510.1 and 702.19",
    "engine/triggers/placement.rs": "putting triggers on the stack, CR 603.3b",
    "engine/turns.rs": "cleanup's discard, CR 514.1",
    "engine/sba.rs": "the state-based check, CR 704.5j and 903.9a",
}

CALL = re.compile(r"\bask_[a-z_0-9]+\s*\(")
DEFINITION = re.compile(r"\bfn\s+(ask_[a-z_0-9]+)")


def rust_files(folder):
    return sorted(path for path in folder.rglob("*.rs"))


def code_lines(path):
    """The file's lines ahead of its test module, comments dropped."""
    lines = path.read_text(encoding="utf-8").splitlines()
    for place, line in enumerate(lines):
        stripped = line.strip()
        if stripped.startswith("#[cfg(test)]") and place + 1 < len(lines) and lines[place + 1].strip().startswith("mod "):
            return
        if stripped.startswith("//") or stripped.startswith("use "):
            continue
        yield line


def parameter_lists(text):
    """Each function's parameters, read to the parenthesis that closes them."""
    for found in re.finditer(r"\bfn\s+[a-z_0-9]+\s*(?:<[^>(]*>)?\s*\(", text):
        depth = 1
        place = found.end()
        while depth and place < len(text):
            depth += {"(": 1, ")": -1}.get(text[place], 0)
            place += 1
        yield text[found.end():place - 1]


def ask_sites():
    sites = collections.Counter()
    for path in rust_files(SRC):
        name = path.relative_to(SRC).as_posix()
        if name.startswith("decision/") or name.startswith("bin/") or "test_support" in name:
            continue
        # A helper the file defines for itself is not a question's function:
        # the call inside it to one of `decision/`'s is the site.
        text = "\n".join(code_lines(path))
        its_own = set(DEFINITION.findall(text))
        calls = sum(1 for call in CALL.findall(text) if call.rstrip("( ") not in its_own)
        if calls > 0:
            sites[name] = calls
    return sites


def count_matches(folder, pattern, skip_tests_in_src=False):
    found = 0
    expression = re.compile(pattern)
    for path in rust_files(folder):
        text = path.read_text(encoding="utf-8")
        if skip_tests_in_src:
            text = "\n".join(code_lines(path))
        found += len(expression.findall(text))
    return found


def question_arms():
    text = (SRC / "decision" / "question.rs").read_text(encoding="utf-8")
    body = text[text.index("pub enum Question {"):]
    depth = 0
    arms = 0
    for line in body.splitlines()[1:]:
        stripped = line.strip()
        if depth == 0 and stripped.startswith("}"):
            break
        if depth == 0 and re.match(r"[A-Z][A-Za-z0-9]*\s*(\{|\(|,|$)", stripped):
            arms += 1
        depth += stripped.count("{") + stripped.count("(") - stripped.count("}") - stripped.count(")")
    return arms


sites = ask_sites()
steps = {name: n for name, n in sites.items() if name in A_STEPS}
beneath = {name: n for name, n in sites.items() if name not in A_STEPS}
print(f"calls to an `ask_*` function outside `decision/`: {sum(sites.values())} in {len(sites)} files")
print(f"  by a top-level procedure: {sum(steps.values())}")
for name, n in sorted(steps.items(), key=lambda item: -item[1]):
    print(f"    {n:3d}  {name}  ({A_STEPS[name]})")
print(f"  beneath one: {sum(beneath.values())}")
for name, n in sorted(beneath.items(), key=lambda item: -item[1]):
    print(f"    {n:3d}  {name}")

ask_functions = count_matches(SRC / "decision" / "ask", r"\n\s*pub(?:\(crate\))?\s+fn\s+ask_[a-z_0-9]+", skip_tests_in_src=True)
print(f"`ask_*` functions in `decision/ask/`: {ask_functions}")
print(f"`Question` arms: {question_arms()}")

IMPLEMENTOR = r"impl(?:<[^>]*>)?\s+DecisionProvider\s+for\b"
folders = {
    "mtgsim/src": ROOT / "mtgsim" / "src",
    "mtgsim/tests": ROOT / "mtgsim" / "tests",
    "devgui/src": ROOT / "devgui" / "src",
    "devgui/tests": ROOT / "devgui" / "tests",
}
implementors = {name: count_matches(folder, IMPLEMENTOR) for name, folder in folders.items() if folder.exists()}
print(f"`DecisionProvider` implementors: {sum(implementors.values())}  " + ", ".join(f"{name} {n}" for name, n in implementors.items()))

# A provider that hands a question on to another one calls the other's method
# with its own arguments; `pick_number` is the method no wrapper answers itself.
hands_on = sum(count_matches(folder, r"\.pick_number\(game\b") for folder in folders.values() if folder.exists())
hands_on -= count_matches(SRC / "decision" / "ask", r"\.pick_number\(game\b")
print(f"  of them, providers that hand `pick_number` on to another provider: {hands_on}")

takes_a_provider = collections.Counter()
for path in rust_files(SRC):
    name = path.relative_to(SRC).as_posix()
    if name.startswith("decision/") or name.startswith("bin/") or "test_support" in name:
        continue
    text = "\n".join(code_lines(path))
    for parameters in parameter_lists(text):
        if "DecisionProvider" in parameters or "ActionContext" in parameters:
            takes_a_provider[name] += 1
print(f"functions outside `decision/` whose signature takes a provider or an `ActionContext`: {sum(takes_a_provider.values())} in {len(takes_a_provider)} files")
for name, n in takes_a_provider.most_common(8):
    print(f"    {n:3d}  {name}")


# The bodies the design writes as steps, as they stand: each function from
# its `fn` line to the brace that closes it.
PROCEDURE_BODIES = {
    "the priority round and CR 117.5's loop": [("engine/priority.rs", "run_priority_round"), ("engine/priority.rs", "perform_sba_and_triggers"), ("engine/priority.rs", "run_priority_loop")],
    "the turn's walk and cleanup's discard": [("state/game.rs", "run_turn_steps"), ("state/game.rs", "process_turn_based_actions"), ("engine/turns.rs", "discard_to_maximum_hand_size")],
    "putting triggers on the stack": [("engine/triggers/placement.rs", "place_pending_triggers"), ("engine/triggers/placement.rs", "place_one")],
    "casting and activating": [("engine/put_on_stack.rs", name) for name in ("cast_spell", "activate_ability", "announce_targeted_records")],
    "announcing modes and targets, shared with a trigger": [("engine/put_on_stack.rs", name) for name in (
        "announce_targets", "announce_modes_and_targets", "choose_modes", "announce_chosen_modes")],
    "the mana ability window and the payment's choices": [("engine/put_on_stack.rs", "run_mana_ability_window"), ("engine/costs.rs", "plan_payment"), ("engine/payment_order.rs", "ask_payment_order")],
    "combat's declarations and damage assignment": [("engine/combat/steps.rs", "process_declare_attackers"), ("engine/combat/steps.rs", "process_declare_blockers"),
                                                    ("engine/combat/resolution.rs", "assign_combat_damage"), ("engine/combat/keywords.rs", "assign_trample_damage")],
}


def body_lines(path, name):
    lines = list(code_lines_with_comments(path))
    for place, line in enumerate(lines):
        if re.search(rf"\bfn {name}\s*[(<]", line):
            depth = 0
            opened = False
            for end in range(place, len(lines)):
                depth += lines[end].count("{") - lines[end].count("}")
                opened = opened or "{" in lines[end]
                if opened and depth == 0:
                    return end - place + 1
    raise SystemExit(f"{path}: no function `{name}`; the design note's sizing names it")


def code_lines_with_comments(path):
    lines = path.read_text(encoding="utf-8").splitlines()
    for place, line in enumerate(lines):
        if line.strip().startswith("#[cfg(test)]") and place + 1 < len(lines) and lines[place + 1].strip().startswith("mod "):
            return
        yield line


print("the bodies written as steps, in lines as they stand:")
everything = 0
for group, functions in PROCEDURE_BODIES.items():
    lines = sum(body_lines(SRC / file, name) for file, name in functions)
    everything += lines
    print(f"    {lines:4d}  {group}")
print(f"    {everything:4d}  in all")

# What a change to the provider's methods sweeps: each definition of one of the
# four, and each call that names one on a value, tests included.
METHODS = "pick_n|pick_number|allocate|choose_ordering"
print("the provider's four methods:")
for label, folder in (("mtgsim/src", SRC), ("mtgsim/tests", ROOT / "mtgsim" / "tests"), ("devgui/src", ROOT / "devgui" / "src"),
                      ("devgui/tests", ROOT / "devgui" / "tests")):
    texts = [path.read_text(encoding="utf-8") for path in rust_files(folder)]
    definitions = sum(len(re.findall(rf"\bfn\s+(?:{METHODS})\s*[(<]", text)) for text in texts)
    calls = sum(len(re.findall(rf"\.(?:{METHODS})\s*\(", text)) for text in texts)
    print(f"    {label}: {definitions} definitions, {calls} calls")

# The suite's own calls into a procedure, which keep their function after the
# procedures are steps or become a sweep.
print("calls in `mtgsim/tests` straight into a procedure:")
tests = [path.read_text(encoding="utf-8") for path in rust_files(ROOT / "mtgsim" / "tests")]
for name in ("cast_spell", "activate_ability", "run_priority_round", "run_turn"):
    print(f"    {sum(len(re.findall(rf'\b{name}\s*\(', text)) for text in tests):4d}  {name}")
