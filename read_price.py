#!/usr/bin/env python3
"""read_price.py FILE...: what the shapes of sets.txt gain in speed, in percent more nodes a second (a gain is positive), 95%.
First each against the same network in today's shape, move by move the same tree: the price of the shape alone. Then against today's
network, another tree. The mean is over seats, each weighed by its seconds. The margin is the widest of three: seats, orders of the
functions and runners as the unit.
The line, written before the first run: 896/128 (a) under +5% over all runners, first table: that shape is dead. If b or c alone
brings four fifths of a's gain or more, that is said, for it loses about half as much. The kinds of processors are read apart, but
the line is the mean of all runners."""
import json, math, sys
from collections import defaultdict
R = [json.loads(l) for f in sys.argv[1:] for l in open(f) if l.strip()]
R = [r for r in R if r["moves"] >= 5]
if not R: sys.exit("no seats")
for r in R: r["few"] = {n: [v[0] - r["full"][n][0], v[1] - r["full"][n][1]] for n, v in r["sums"].items()}
T95 = {1: 12.71, 2: 4.30, 3: 3.18, 4: 2.78, 5: 2.57, 6: 2.45, 7: 2.36, 8: 2.31, 9: 2.26, 10: 2.23, 11: 2.20, 12: 2.18, 15: 2.13, 20: 2.09, 30: 2.04}
t95 = lambda d: next((T95[k] for k in sorted(T95, reverse=True) if k <= d), 12.71) if d <= 30 else 1.96
NAMES = {"a": "896 wide, threat rows 128", "b": "896 wide, threat rows 192", "c": "1,024 wide, threat rows 128", "d": "768 wide, threat rows 192"}


def gain(n, base, rows, part="sums"):
    """Mean gain in speed of n over base and its margin, in percent."""
    x = []
    for r in rows:
        p = r[part]
        if n in p and base in p and min(p[n][0], p[base][0], p[n][1], p[base][1]) > 0:
            x.append((100 * math.log(p[base][1] / p[base][0] * p[n][0] / p[n][1]), p["off"][1] or p[base][1], r))
    if not x: return math.nan, math.nan, 0
    mean = sum(v * w for v, w, _ in x) / sum(w for _, w, _ in x); worst = 0.0
    for key in (lambda r: (r["shard"], r["seat"])), (lambda r: r["layout"]), (lambda r: r["shard"]):
        g = defaultdict(lambda: [0.0, 0.0])
        for v, w, r in x: g[key(r)][0] += w * (v - mean); g[key(r)][1] += w
        k = len(g)
        if k > 2: worst = max(worst, t95(k - 1) * math.sqrt(sum(a * a for a, _ in g.values()) * k / (k - 1)) / sum(b for _, b in g.values()))
    return 100 * math.expm1(mean / 100), worst or math.nan, len(x)


say = lambda n, base, rows, part="sums": "{:+.2f} +/- {:.2f}% ({})".format(*gain(n, base, rows, part))
print(f"{len(R)} seats, {len({r['layout'] for r in R})} orders of the functions, {len({r['shard'] for r in R})} runners, "
      f"{sum(sum(v[1] for v in r['sums'].values()) for r in R) / 3600:.1f} hours of thinking; today's network {sum(r['sums']['off'][0] for r in R) / sum(r['sums']['off'][1] for r in R) / 1000:.0f} thousand nodes a second")
pages = sorted(v for r in R for v in r["large"].values())
print(f"large pages a process: {pages[0]} to {pages[-1]} MB, middle {pages[len(pages) // 2]}" + ("  (UNEQUAL: part of the noise)" if pages[0] < 0.8 * pages[-1] else ""))
print(f"control, today's network against itself: {say('off=2', 'off', R)}")
# With the same tree the nodes of both have to be the same but for the last, unfinished look of a move.
for n in NAMES:
    a, b = (sum(r["sums"][m][0] for r in R if n in r["sums"] and n + "w" in r["sums"]) for m in (n, n + "w"))
    if b and abs(a / b - 1) > 0.02: print(f"**{n} and {n}w walked {a:.0f} and {b:.0f} nodes: not the same tree?**")
kernels = sorted({r["kernels"] for r in R}); kinds = sorted({r["cpu"] for r in R})
print("\n**The shape alone: the same network, narrow against today's shape (seats)**\n\n| Shape | all | 22 men and more | to 21 | " + " | ".join(kernels) + " |\n|---|---|---|---|" + "---|" * len(kernels))
for n, what in NAMES.items():
    print(f"| {n}: {what} | " + " | ".join([say(n, n + "w", R), say(n, n + "w", R, "full"), say(n, n + "w", R, "few")] + [say(n, n + "w", [r for r in R if r["kernels"] == k]) for k in kernels]) + " |")
print("\n**Against today's network: the shape and another tree together**\n\n| Shape | narrow | the same answers in today's shape: the tree alone |\n|---|---|---|")
for n, what in NAMES.items(): print(f"| {n}: {what} | {say(n, 'off', R)} | {say(n + 'w', 'off', R)} |")
print("\n**By processor, the shape alone**\n\n| Processor | " + " | ".join(NAMES) + " | control |\n|---|" + "---|" * (len(NAMES) + 1))
for c in kinds:
    rows = [r for r in R if r["cpu"] == c]
    print(f"| {c}, {rows[0]['kernels']}, {len({r['shard'] for r in rows})} runners | " + " | ".join(say(n, n + "w", rows) for n in NAMES) + f" | {say('off=2', 'off', rows)} |")
m, e, _ = gain("a", "aw", R)
print(f"\nThe line: a at {m:+.2f} +/- {e:.2f}%: " + ("**under +5%, 896/128 is dead.**" if m < 5 else "**+5% or more, it goes on to the test of what it loses.**"))
for n in "bc":
    g = gain(n, n + "w", R)[0]
    if m > 0 and g >= 0.8 * m: print(f"{n} alone brings {100 * g / m:.0f}% of it: {NAMES[n]}.")
