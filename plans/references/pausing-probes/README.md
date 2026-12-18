# The pausing probes

> **Status:** run 2026-11-26 against the tree at #333, on a cloud machine
> (four cores, Linux), with stable Rust 1.97 and `rustc 1.102.0-nightly`
> (built 2026-11-25). **Authority:** none. These are the instruments behind
> `plans/references/pausing-at-a-decision-primer.md`, which records what
> each read and what it does not show. The design is
> `setup-architecture.md#7e-pausing-at-a-decision`.

Throwaway probes, kept so the numbers in the primer can be taken again.
Each runs against a scratch clone, never the working tree, and none is built
by the crate.

## The unmodified engine, paused three ways

`pause_probe.rs` plays the same seeded games with the engine calling the
agent directly, on a stackful coroutine (the `corosensei` crate), and on a
thread blocked on a channel. It checks the three play identical games, and
prints each way's cost a question, how much of the coroutine's stack the
engine touched, and what making a coroutine costs.

```bash
git clone . /tmp/pause && cd /tmp/pause/mtgsim
sed -i 's/^\[dependencies\]/[dependencies]\ncorosensei = "0.3"/' Cargo.toml
cp ../plans/references/pausing-probes/pause_probe.rs src/bin/
cargo build --release --bin pause_probe
# games, seats, deck size, life, stack in KB, and optionally "stress"
MTGSIM_HASH_SEED=1 ./target/release/pause_probe 20 4 100 40 8192
```

## Where the questions are asked

`anchor_probe_patch.py` patches a scratch clone's `fuzz_games` to record,
for each question that reaches the agent, where the engine was and how much
engine time had passed. `anchor_probe_report.py` reads those records and
prints what stepping a game by replay would cost under three sets of
anchors. Its first row repeats the design's own measurement.

```bash
python -I plans/references/pausing-probes/anchor_probe_patch.py /tmp/clone
(cd /tmp/clone/mtgsim && cargo build --release --bin fuzz_games)
# three boards, three runs each, written as probe_<board>_<run>.tsv
MTGSIM_HASH_SEED=1 /tmp/clone/mtgsim/target/release/fuzz_games --games 20 \
    --seed 12345 --threads 1 --players 2 2> /tmp/out/probe_2p_1.tsv
python -I plans/references/pausing-probes/anchor_probe_report.py /tmp/out
```

The report expects the boards named `2p`, `4p` (`--players 4`) and `cmd`
(`--players 4 --deck-size 100 --life 40`).

## The event pipeline in procedure form

`async_pipeline.py` converts a scratch clone's event pipeline to `async`
functions with blocking wrappers at its entry points. The converted tree
plays byte-identical `fuzz_games` output and passes the whole suite; its
cost is read with callgrind against an unconverted clone.

```bash
python -I plans/references/pausing-probes/async_pipeline.py /tmp/clone
(cd /tmp/clone/mtgsim && cargo build --release --bin fuzz_games && cargo test)
MTGSIM_HASH_SEED=1 valgrind --tool=callgrind /tmp/clone/mtgsim/target/release/fuzz_games \
    --games 20 --seed 12345 --threads 1 --players 4 --deck-size 100 --life 40
```

Its second stage matches the text of the tree at #333 and fails on any
other; it is a record of one measurement more than a tool.

## Procedures as coroutines, in small

Single files, each built with `rustc` alone.

| File | Toolchain | What it shows |
|---|---|---|
| `cloneable_coroutines_nightly.rs` | nightly | procedures nested four deep, paused at a question, cloned, and run on to two different ends |
| `same_procedures_async_stable.rs` | stable | the same procedure bodies over `async`, paused with no thread |
| `game_as_resume_argument_nightly.rs` | nightly | handing the game in as `&mut` with each answer does not compile |
| `borrow_across_a_question_nightly.rs` | nightly | a borrow of the game held across a question does not compile (`--cfg case_a`), nor does cloning a procedure that holds the game's handle across one (`--cfg case_b`) |
| `calls_that_do_not_ask_nightly.rs` | nightly | what a call costs when it could have asked and did not |

```bash
rustc +nightly -O cloneable_coroutines_nightly.rs && ./cloneable_coroutines_nightly
rustc +stable --edition 2024 -O same_procedures_async_stable.rs && ./same_procedures_async_stable
```

## Taken again for the steps design, 2026-12-17

Run on the owner's machine (Windows 11, eight physical cores) against
`origin/main` at #348, for `plans/handoffs/pausing-as-steps-design.md`,
which records what each read.

`step_probe_patch.py` is `anchor_probe_patch.py` for the tree after
`decision/`'s sweep, and it also marks where each stack object begins to
resolve and where the resolver begins each instruction of its effect.
`step_probe_report.py` reads its records: where a game's questions are asked,
and what running again to a question beneath a procedure costs with a copy
held at each procedure's question, with one more held as each resolution
begins, and with one more as each instruction begins. Its first row is the
2026-11-01 design's anchors, the control. Its last block is a copy played one
question on from each question: a clone, the run again, and the run to the
next question, which is what floor 2's 100 µs budget is read against.

```bash
git clone . C:/w/pausing-probe
python -I plans/references/pausing-probes/step_probe_patch.py C:/w/pausing-probe
(cd C:/w/pausing-probe/mtgsim && cargo build --release --bin fuzz_games)
# both pools, three boards, three runs each and one with STEP_PROBE_CLONE=1,
# written as probe_<pool>_<board>_<run>.tsv and probe_<pool>_<board>_clone.tsv
MTGSIM_HASH_SEED=1 C:/w/pausing-probe/mtgsim/target/release/fuzz_games --games 200 \
    --seed 12345 --threads 1 --players 4 --deck-size 100 --life 40 --pool stress \
    2> out/probe_stress_cmd_1.tsv
python -I plans/references/pausing-probes/step_probe_report.py out
```

`unwind_cost.rs` is one file, the `main.rs` of an empty crate built in
release: what stopping a run by `resume_unwind` costs through 10, 30 and 60
frames, beside the same frames returning an `Err`.

`ask_site_count.py` reads the working tree and prints the design note's
counts: the calls to an `ask_*` function by file, the questions, the
providers, the functions that take one, the definitions of and calls to the
provider's four methods, and the suite's calls straight into a procedure.

```bash
python plans/references/pausing-probes/ask_site_count.py
```
