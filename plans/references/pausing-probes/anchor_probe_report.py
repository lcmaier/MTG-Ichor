import sys, collections, statistics
def load(path):
    games = collections.defaultdict(lambda: {"recs": [], "tail": 0})
    for line in open(path, encoding="utf-8", errors="replace"):
        f = line.rstrip("\n").split("\t")
        if f[0] == "P" and len(f) == 5:
            games[int(f[1])]["recs"].append((int(f[2]), f[3], int(f[4])))
        elif f[0] == "E" and len(f) == 3:
            games[int(f[1])]["tail"] = int(f[2])
    return games
def analyze(games, anchor):
    tot = replay = 0; n = nonanch = answers = 0
    for g in games.values():
        since = 0; k = 0
        for tier, kind, ns in g["recs"]:
            tot += ns; since += ns; n += 1
            if anchor(tier, kind):
                since = 0; k = 0
            else:
                replay += since; nonanch += 1; k += 1; answers += k
        tot += g["tail"]
    return tot, replay, n, nonanch, answers
sets = {
  "S0 priority prompts only (the design's anchors)": lambda t, k: k == "ChoosePriorityAction",
  "S1 + every top-level procedure's question": lambda t, k: t == 0,
  "S2 + questions asked as an effect resolves": lambda t, k: t <= 1,
}
for board in ["2p", "4p", "cmd"]:
    print(f"== {board}")
    rows = collections.defaultdict(list); meta = []
    for run in (1, 2, 3):
        games = load(f"{sys.argv[1]}/probe_{board}_{run}.tsv")
        for name, fn in sets.items():
            tot, replay, n, non, ans = analyze(games, fn)
            rows[name].append((100 * replay / tot, non / len(games), ans / max(non, 1), tot / len(games) / 1e6, n / len(games)))
        if run == 1:
            tiers = collections.Counter(); kinds = collections.defaultdict(collections.Counter)
            for g in games.values():
                for tier, kind, ns in g["recs"]:
                    tiers[tier] += 1; kinds[tier][kind] += 1
            ng = len(games)
            print(f"  games {ng}; prompts/game {sum(tiers.values())/ng:.0f}: top-level {tiers[0]/ng:.1f}, in a resolution {tiers[1]/ng:.1f}, inside an event {tiers[2]/ng:.1f}")
            for t, label in ((0, "top-level"), (1, "resolution"), (2, "event")):
                print(f"    {label}: " + ", ".join(f"{k} {v/ng:.1f}" for k, v in kinds[t].most_common(9)))
    for name in sets:
        r = rows[name]
        ov = [x[0] for x in r]
        print(f"  {name}: replay +{statistics.median(ov):.1f}% of engine time (runs {min(ov):.1f}-{max(ov):.1f}); prompts replayed/game {r[0][1]:.1f}; answers replayed at each {r[0][2]:.1f}; engine {statistics.median([x[3] for x in r]):.1f} ms/game")
