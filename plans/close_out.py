#!/usr/bin/env python3
"""
close_out - the measuring half of the close-out (engineering-practices.md#the-close-out), one command.

    python plans/close_out.py --arm main=origin/main --arm engine=<sha> [--arm shipped=HEAD] \
                              [--require "Card A,Card B"] [--fixtures] [--cpu LABEL | --no-cpu]

Builds each arm in its own worktree and target dir, refusing two identical binaries (a stale
or shared build reads IDENTICAL having measured nothing); runs `fuzz_ab.py --rounds 0` on both
pools, audited, at two seats and four; reads callgrind instructions per decision, the first arm
against `--cpu`, and the functions whose share moved even when the total did not; runs
`--require` on the last arm; prints the `fuzz-record.md` block's tables; and
lists the copies the last arm made against the first (`similar_functions.py --against`).
With callgrind it also reads the growth gate on the budget's arm, and exits 1 past its limit
(engineering-practices.md#the-growth-gate).
"""

import argparse
import hashlib
import os
import re
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import fuzz_ab  # noqa: E402  (its rows, its stripping and its compare, so the two cannot drift)

#: §3's cost model and the dispatcher's work: rows a change may move without
#: the game moving. Every other row is gameplay.
COST = fuzz_ab.BOLD | {"Windows past gate", "Candidate visits"}
#: How far a ladder shape's instructions may grow over `growth_arm.sh`'s rungs, 4× apart, where
#: linear cost reads ×4 and a shape's expected cost is `fuzz-record.md#the-ladder`'s table. Derived
#: there: a quadratic term that passes stays under the linear cost to the ladder's top.
GROWTH_LIMIT = 4.35
#: Commander scale, TR-1b's callgrind board, cut to under a minute an arm.
CPU_GAMES = 20
CPU_BOARD = f"--games {CPU_GAMES} --seed 12345 --pool performance --players 4 --deck-size 100 --life 40"
WSL = ["wsl", "-d", "Ubuntu-24.04", "-e", "bash", "-lc"] if os.name == "nt" else ["bash", "-lc"]


def sh(cmd, **kw):
    r = subprocess.run(cmd, stdin=subprocess.DEVNULL, capture_output=True, text=True,
                       encoding="utf-8", errors="replace", **kw)
    if r.returncode:
        sys.exit(f"{' '.join(map(str, cmd[:4]))} exited {r.returncode}:\n{(r.stdout + r.stderr)[-2000:]}")
    return r.stdout


def unix(path):
    p = os.path.abspath(path).replace("\\", "/")
    return f"/mnt/{p[0].lower()}{p[2:]}" if os.name == "nt" else p


def build(label, rev, arms_dir):
    sha = sh(["git", "rev-parse", rev + "^{commit}"], cwd=HERE).strip()
    wt = os.path.join(arms_dir, label)
    if os.path.isdir(wt):
        sh(["git", "-C", wt, "checkout", "--quiet", "--force", "--detach", sha])
    else:
        sh(["git", "worktree", "add", "--quiet", "--detach", wt, sha], cwd=HERE)
    target = os.path.join(wt, "mtgsim", "target")
    sh(["cargo", "build", "--release", "--bin", "fuzz_games"], cwd=os.path.join(wt, "mtgsim"),
       env=dict(os.environ, CARGO_TARGET_DIR=target))
    exe = os.path.join(target, "release", "fuzz_games" + (".exe" if os.name == "nt" else ""))
    pool = re.search(r"^Card pool: .*$", sh([exe, "--games", "0"]), re.M)
    print(f"  {label:<10} {sha[:9]}  {pool.group(0) if pool else '(no pool line)'}")
    return label, exe, wt


def cpu(pair):
    """Instructions per decision for each arm, both under callgrind at once, the hasher's seed pinned."""
    runs = {label: subprocess.Popen(
        WSL + [f'MTGSIM_HASH_SEED=1 bash "{unix(HERE)}/profile/prof_arm.sh" "{unix(wt)}/mtgsim" close-out-{label} {CPU_BOARD}'],
        stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
        encoding="utf-8", errors="replace") for label, _, wt in pair}
    out = []
    for label, p in runs.items():
        log = p.communicate()[0]
        if "COUNTERS_IDENTICAL_NATIVE_VS_VALGRIND" not in log:
            sys.exit(f"cpu, {label}: the native and valgrind runs disagree, so there is no reading:\n{log}")
        ir = int(re.search(r"I\s+refs:\s+([\d,]+)", log).group(1).replace(",", ""))
        run = sh(WSL + [f"cat ~/close-out-{label}/run.txt"])
        out.append(ir / (int(re.search(r"^\s+Decisions:\s+(\d+)", run, re.M).group(1)) * CPU_GAMES))
    return out


#: A function whose inclusive instructions per decision move by this share of
#: the baseline's total is listed, whatever the total does; at most
#: `MOVERS_LISTED` of them, largest first.
MOVER_POINTS = 0.5
MOVERS_LISTED = 10


def movers(dirs):
    """The functions whose inclusive instructions per decision moved, baseline arm first.

    The budget reads the total, and a total can hold while two rows cancel: CL-1
    added ~9 points of vector regrowth and saved as much in lookups, and read
    -0.05% (`codebase-state.md` item 352). Inclusive, because a regrowth's cost
    is spread over dozens of allocator and copy rows too small to list alone and
    shows whole only on the function that grows; so a row includes its callees,
    and a row that moved more than the total is half of a cancellation. A row
    over 90% of its own arm's total is a frame every instruction runs under,
    and is left out. Keyed by file and function, the arm directory taken out of
    the path.
    """
    per_decision = []
    for d in dirs:
        text = sh(WSL + [f"cd ~/{d} && ([ movers.txt -nt cg.out ] || callgrind_annotate --inclusive=yes --auto=no cg.out"
                         f" 2>/dev/null | c++filt > movers.txt) && cat movers.txt && grep -E '^\\s+Decisions:' run.txt"])
        decisions = int(re.search(r"^\s+Decisions:\s+(\d+)", text, re.M).group(1)) * CPU_GAMES
        rows = {}
        for m in re.finditer(r"^\s*([\d,]+) \(\s*[\d.]+%\)\s+(\S.*?)(?: \[[^]]*\])?$", text, re.M):
            rows.setdefault(re.sub(r"/home/[^/]+/[^/]+/", "", m.group(2)), int(m.group(1).replace(",", "")) / decisions)
        frames = {key for key, value in rows.items() if value >= 0.9 * rows.get("PROGRAM TOTALS", 0)}
        per_decision.append((rows, frames))
    (base, base_frames), (arm, arm_frames) = per_decision
    total = base.get("PROGRAM TOTALS", 0) or 1
    moved = [(key, base.get(key, 0.0), arm.get(key, 0.0)) for key in (base.keys() | arm.keys()) - base_frames - arm_frames]
    moved = [m for m in moved if abs(m[2] - m[1]) >= MOVER_POINTS / 100 * total]
    moved.sort(key=lambda m: -abs(m[2] - m[1]))
    moved = moved[:MOVERS_LISTED]
    return [(key, b, a, (a - b) / total * 100) for key, b, a in moved]


def growth(label):
    """Each ladder shape's instructions at the higher rung over the lower, and those past the limit.

    Read on the arm `cpu` built, so the only cost here is the reads themselves, seconds all told.
    """
    reads = {}
    for line in sh(WSL + [f'bash "{unix(HERE)}/profile/growth_arm.sh" close-out-{label}']).splitlines():
        marker, shape, rung, instructions = (line.split("|") + ["", "", ""])[:4]
        if marker == "GROWTH":
            if not instructions:
                sys.exit(f"growth, {shape} at {rung}: callgrind collected nothing, so there is no reading")
            reads.setdefault(shape, {})[int(rung)] = int(instructions.replace(",", ""))
    if not reads:
        sys.exit("growth: no shape was read; does this arm's fuzz_games have --ladder?")
    over = []
    for shape, rungs in sorted(reads.items()):
        low, high = sorted(rungs)
        ratio = rungs[high] / rungs[low]
        print(f"| growth, `{shape}`, {low:,} to {high:,} permanents, linear reads ×{high / low:.0f} | | ×{ratio:.2f} "
              f"{'**over ×' + str(GROWTH_LIMIT) + '**' if ratio > GROWTH_LIMIT else ''} |")
        if ratio > GROWTH_LIMIT:
            over.append(shape)
    return over


def table(arms, out):
    base = arms[0][0]

    def gameplay(text, stripped_base):
        """The run outside `=== Timing ===`, less rows the baseline never prints and the cost rows."""
        kept = fuzz_ab.comparable(fuzz_ab.strip_timing(text), stripped_base).split("\n")
        return [l for l in kept if not ((m := fuzz_ab.ROW_LABEL.match(l)) and m.group(1) in COST)]
    def read(seats, label, pool):
        with open(os.path.join(out, f"{seats}p", f"counters_{label}_{pool}.txt"), encoding="utf-8", errors="replace") as f:
            return f.read()
    def cells(seats, label, fn):
        return " / ".join(fn(read(seats, base, p), read(seats, label, p)) for p in fuzz_ab.POOLS)
    def verdict(b_text, a_text):
        b, a, stripped = fuzz_ab.counters(b_text), fuzz_ab.counters(a_text), fuzz_ab.strip_timing(b_text)
        if gameplay(a_text, stripped) == gameplay(b_text, stripped):
            return "**IDENTICAL**"
        return "differ: " + (", ".join(r for r, _ in fuzz_ab.ROWS if r not in COST and "?" != b[r] != a[r]) or "a line outside the rows")
    def audit(_, a_text):
        m = re.search(r"^Audit:\s+(\d+) dispatches", a_text, re.M)
        return f"{int(m.group(1)):,}" if m else "not audited"

    print("\n| | 2 seats | 4 seats |\n|---|---|---|")
    for label, _, _ in arms[1:]:
        print(f"| gameplay rows, {label} vs {base}, performance / stress | {cells(2, label, verdict)} | {cells(4, label, verdict)} |")
        for row in (r for r, _ in fuzz_ab.ROWS if r in COST):
            move = lambda b, a: f"{fuzz_ab.fmt(row, fuzz_ab.counters(b)[row])} → {fuzz_ab.fmt(row, fuzz_ab.counters(a)[row])}"
            two, four = cells(2, label, move), cells(4, label, move)
            if any(x.split(" → ")[0] != x.split(" → ")[1] for x in (two + " / " + four).split(" / ")):
                print(f"| `{row}`, {base} → {label}, performance / stress | {two} | {four} |")
        print(f"| audit, {label}, performance / stress, dispatches agreed | {cells(2, label, audit)} | {cells(4, label, audit)} |")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--arm", action="append", required=True, metavar="LABEL=REV", help="repeatable; the first is the baseline")
    ap.add_argument("--require", help="the reachability read's cards, as fuzz_games takes them")
    ap.add_argument("--fixtures", action="store_true", help="also the 50-game §3 rows, which a pool change re-records")
    ap.add_argument("--cpu", metavar="LABEL", help="the arm the budget reads (default: the second)")
    ap.add_argument("--no-cpu", action="store_true", help="skip callgrind")
    # A short path: cargo's target tree overruns Windows' path limit under the scratchpad.
    ap.add_argument("--arms-dir", default="C:/w/arms" if os.name == "nt" else "/tmp/arms")
    ap.add_argument("--out", help="the raw outputs (default: a temp dir)")
    args = ap.parse_args()
    t0 = time.time()
    over = []
    specs = [s.partition("=") for s in args.arm]
    if len(specs) < 2 or any(not rev for _, _, rev in specs):
        sys.exit("--arm LABEL=REV, at least two")
    # A label names a worktree and a WSL home directory, and reaches callgrind's
    # shell unquoted: "round 2" split there, after every table had run.
    if bad := [label for label, _, _ in specs if not re.fullmatch(r"[\w.-]+", label)]:
        sys.exit(f"an arm's label is letters, digits, '_', '-' or '.', which {bad} is not")
    out = args.out or tempfile.mkdtemp(prefix="close_out_")
    print(f"outputs: {out}\nbuilding {len(specs)} arms under {args.arms_dir}")
    arms = [build(label, rev, args.arms_dir) for label, _, rev in specs]
    digests = [hashlib.sha256(open(exe, "rb").read()).hexdigest() for _, exe, _ in arms]
    if len(set(digests)) < len(digests):
        sys.exit("two arms built the same binary: check the revs, and that no target dir is shared")
    for seats in (2, 4):
        cmd = [sys.executable, os.path.join(HERE, "fuzz_ab.py"), "--rounds", "0", "--out", os.path.join(out, f"{seats}p")]
        cmd += [f"--arm={label}={exe}" for label, exe, _ in arms]
        cmd += ["--players", "4", "--no-fixtures"] if seats == 4 else ([] if args.fixtures else ["--no-fixtures"])
        text = sh(cmd)
        if args.fixtures and seats == 2:
            print(text[text.find(f"=== §3 fixture rows, {arms[-1][0]}"):].split("\n\n")[0])
    table(arms, out)
    if not args.no_cpu:
        target = args.cpu or arms[1][0]
        b, a = cpu([arms[0]] + [arm for arm in arms if arm[0] == target])
        print(f"| instructions / decision, {target} vs {arms[0][0]}, callgrind, `{CPU_BOARD}` | | "
              f"{b / 1e6:.4f} M → {a / 1e6:.4f} M, **{(a / b - 1) * 100:+.2f}%** |")
        for key, before, after, points in movers([f"close-out-{arms[0][0]}", f"close-out-{target}"]):
            function = key.split(".rs:", 1)[-1][:90]
            # A row only one build has is code inlined differently, or a function new or gone.
            one_arm = ", one arm only" if not before or not after else ""
            print(f"| moved ≥ {MOVER_POINTS} points, inclusive: `{function}` | | "
                  f"{before / 1e3:,.1f} K → {after / 1e3:,.1f} K, {points:+.1f} points{one_arm} |")
        over = growth(target)
    for seats in (2, 4) if args.require else ():
        flags = [arms[-1][1], "--games", "200", "--seed", "12345", "--require", args.require] + (["--players", "4"] if seats == 4 else [])
        first = subprocess.run(flags, capture_output=True, text=True, encoding="utf-8", errors="replace")
        # fuzz_games refuses a registered card the pool does not hold, and says which pool does.
        text = sh(flags + ["--pool", "stress"]) if "Use --pool stress" in first.stdout + first.stderr else first.stdout
        print(f"\nreachability, {arms[-1][0]}, {seats} seats, 200 games:\n" + text[text.find("=== Reachability"):].split("\n\n")[0].rstrip())
    # spine-phase-audit.md, pass 3: the copies the last arm made, each to be
    # merged or kept with its reason.
    print(f"\ncopies, {arms[-1][0]} against {arms[0][0]}:")
    print(sh([sys.executable, os.path.join(HERE, "similar_functions.py"), "--at", specs[-1][2], "--against", specs[0][2]]))
    print(f"\n{time.time() - t0:.0f}s wall")
    if over:
        sys.exit(f"growth gate: {', '.join(over)} grew past the limit (engineering-practices.md#the-growth-gate)")


if __name__ == "__main__":
    main()
