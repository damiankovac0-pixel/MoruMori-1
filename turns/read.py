#!/usr/bin/env python3
"""read.py FILE...: percent more time a node than "off" for each form (a gain is negative), 95%, from turns.py.
Weighed by seconds; the margin is the widest of three: seats, orders of the functions (a kind of build each) and runners as the unit."""
import json, math, sys
from collections import defaultdict
R = [json.loads(l) for f in sys.argv[1:] for l in open(f) if l.strip()]
R = [r for r in R if r["moves"] >= 5 and r["sums"]["off"][0] > 0]
if not R: sys.exit("no seats")
T95 = {1: 12.71, 2: 4.30, 3: 3.18, 4: 2.78, 5: 2.57, 6: 2.45, 7: 2.36, 8: 2.31, 9: 2.26, 10: 2.23, 11: 2.20, 12: 2.18, 15: 2.13, 20: 2.09, 30: 2.04}
t95 = lambda d: next((T95[k] for k in sorted(T95, reverse=True) if k <= d), 12.71) if d <= 30 else 1.96

def price(n, rows, base="off", sums="sums"):
    x = [(100 * math.log(r[sums][n][1] / r[sums][base][1]), r[sums]["off"][1], r) for r in rows]
    mean = sum(v * w for v, w, _ in x) / sum(w for _, w, _ in x); worst = (0.0, "one seat")
    for unit, key in (("seats", lambda r: (r["shard"], r["seat"])), ("orders", lambda r: r["layout"]), ("runners", lambda r: r["shard"])):
        g = defaultdict(lambda: [0.0, 0.0])
        for v, w, r in x: g[key(r)][0] += w * (v - mean); g[key(r)][1] += w
        k = len(g)
        if k > 2: worst = max(worst, (t95(k - 1) * math.sqrt(sum(a * a for a, _ in g.values()) * k / (k - 1)) / sum(b for _, b in g.values()), unit))
    return mean, worst[0] or math.nan, worst[1]

names = list(R[0]["sums"])
hours = sum(s[1] for r in R for s in r["sums"].values()) / 3600
print(f"{len(R)} seats, {len({r['layout'] for r in R})} builds, {len({r['shard'] for r in R})} runners, {hours:.1f} hours; "
      f"{sum(r['stretches'] for r in R)} stretches of 1,024 nodes, {100 * sum(r['cut'] for r in R) / sum(r['stretches'] for r in R):.1f}% left out; "
      f"off {sum(r['sums']['off'][0] for r in R) / sum(r['sums']['off'][1] for r in R) / 1000:.0f} thousand nodes a second")
pages = sorted(r["large"]["all"] for r in R); print(f"large pages a process: {pages[0]} to {pages[-1]} MB, middle {pages[len(pages) // 2]}")
sets = [("all", R)] + [(k, [r for r in R if r["kind"] == k]) for k in sorted({r["kind"] for r in R})]
sets += [(f"{c}, {k}", [r for r in R if r["cpu"] == c and r["kind"] == k]) for c in sorted({r["cpu"] for r in R}) for k in sorted({r["kind"] for r in R})]
print("\n| Builds | seats | " + " | ".join("off against itself" if n == "off=2" else n for n in names[1:]) + " |\n|---|---|" + "---|" * (len(names) - 1))
for what, rows in sets:
    if rows: print(f"| {what} | {len(rows)} | " + " | ".join("{:+.2f} +/- {:.2f}% ({})".format(*price(n, rows)) for n in names[1:]) + " |")
print("\nWith the stretches left out put back: " + ", ".join("{} {:+.2f}".format(n, price(n, R, sums="whole")[0]) for n in names[1:]))
