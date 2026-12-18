#!/usr/bin/env python3
"""
check_card_paths - the words of the card walks name functions the engine has.

`plans/card_paths.py` draws the page of cards followed through the engine. Its
words are written by hand in `plans/card-paths/` and tied to functions by name,
so a rename leaves them pointing at nothing. Drawing the page finds that out,
but it needs `cargo` and `rust-analyzer` and is run once in a while. This reads
files only, through the page's own code.

    python plans/check_card_paths.py      # exit 1 on a name that is gone

**What must hold:**

- **A name is one function**: each entry of `named-functions.toml`, each step's
  `at`, each stage and way of `decision.toml`, and each function
  `card_paths.py` itself looks for.
- **A value shown is one a call has**: a parameter of the stage's function, or
  what it gives back.
- **The groups of the questions are the code's**: each file of `decision/ask/`
  that puts a question together, and no other.
- **A board's files belong together**: words and answers have a scenario, and
  an answer is to a question the engine has.
- **The walk written by hand is there**, and names what the words say it names.

What only a drawing finds, and stops at: a step's function that is not called
where the words say, and a recorder that no longer builds. `recorder.rs` uses
the engine's scenario, seats and decision log, and no check compiles it.
"""

import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import card_paths as page  # noqa: E402
from rust_source import code_only, parameter_names, return_type  # noqa: E402


def main() -> int:
    source, wrong = page.Source(), []

    def holds(check, *given):
        """What `check` gives, or None where it stops the page, which is then a finding."""
        try:
            return check(*given)
        except SystemExit as stopped:
            wrong.append(str(stopped).removeprefix("card_paths: "))

    def values(name: str, words: str) -> list | None:
        """What a call of the function can show: its parameters, and `gave`
        where it returns something. None where there is no such function."""
        at = holds(page.told_function, name, source, words)
        if at is None:
            return None
        f, code = source.at[at], code_only(source.text[at[0]])
        return parameter_names(f, code) + ["gave"] * bool(return_type(f, code))

    looked_for = {page.PLAYED, page.WRITES_A_RECORD, page.LOGS_AN_ANSWER, page.NOTES_AN_ANSWER, page.MARKS_THE_NOTES, page.TAKES_NOTES_BACK,
                  page.PRIORITY_ROUND, page.CHECKS, *page.DOES}
    for name in sorted(looked_for):
        holds(page.told_function, name, source, "card_paths.py")
    for folder in page.COLORED_FOLDERS:
        if not any(rel.startswith(folder + "/") for rel in source.functions):
            wrong.append(f"card_paths.py: there is no folder {folder}/ to color")
    for _, name, parameter in page.DOES.values():
        if parameter not in (values(name, "card_paths.py") or [parameter]):
            wrong.append(f"card_paths.py: {name} has no parameter `{parameter}`")

    named = tomllib.loads((page.WORDS / "named-functions.toml").read_text(encoding="utf-8"))
    for name in named:
        holds(page.told_function, name, source, "named-functions.toml")

    words, (_, mentions, _) = page.decision_words(), page.question_mentions(source)
    holds(page.check_groups, words, mentions)
    for way in words["ways"]:
        holds(page.told_function, way, source, "decision.toml")
    for stage in words["stage"]:
        has = values(stage["at"], "decision.toml")
        wrong += [f"decision.toml: a call of {stage['at']} has no `{shown}`" for shown in stage["shows"] if has is not None and shown not in has]
    if words["example"]["question"] not in mentions:
        wrong.append(f"decision.toml: no question is named {words['example']['question']}")
    if not (page.WORDS / f"{words['example']['board']}.scenario").exists():
        wrong.append(f"decision.toml: there is no board {words['example']['board']}")

    boards = sorted(page.WORDS.glob("*.scenario"))
    for path in sorted(page.WORDS.glob("*.answers")):
        for line in path.read_text(encoding="utf-8").splitlines():
            answer = page.ANSWER.fullmatch(line)
            if line and not line.startswith("#") and not answer:
                wrong.append(f"{path.name}: `{line}` is no answer")
            if answer and answer[2] not in mentions:
                wrong.append(f"{path.name}: no question is named {answer[2]}")
    for path in sorted([*page.WORDS.glob("*.toml"), *page.WORDS.glob("*.answers")]):
        if path.name not in ("named-functions.toml", "decision.toml") and path.with_suffix(".scenario") not in boards:
            wrong.append(f"{path.name}: there is no {path.stem}.scenario")
    walks = [board.with_suffix(".toml") for board in boards if board.with_suffix(".toml").exists()]
    for path in walks:
        told = tomllib.loads(path.read_text(encoding="utf-8"))
        for step in told["step"]:
            holds(page.told_function, step["at"], source, path.name)
        if "by_hand" in told:
            holds(page.section_by_hand, told, path.name, source)

    if not walks or not named or not any(mentions.values()):
        wrong.append("no walk, no function in words or no question was found; the layout this gate reads has changed")
    if wrong:
        print("The card walks name what is not there. Give each the function's name of today, or take it out:")
        print("\n".join(f"  {each}" for each in dict.fromkeys(wrong)))
        return 1
    print(f"card walks: {len(walks)} walks, {len(named)} functions in words and {len(mentions)} questions, every name a function of the engine")
    return 0


if __name__ == "__main__":
    sys.exit(main())
