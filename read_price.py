#!/usr/bin/env python3
"""read_price.py FILE...: the price in time of each set, in percent more time a node than "off" (a gain is negative), 95%.
The mean is over seats, each weighed by its seconds. The margin is the widest of three: seats, orders of the functions and runners as the unit."""
import json, math, sys
from collections import defaultdict
R = [json.loads(l) for f in sys.argv[1:] for l in open(f) if l.strip()]
R = [r for r in R if r["moves"] >= 5]
if not R: sys.exit("no seats")
T95 = {1: 12.71, 2: 4.30, 3: 3.18, 4: 2.78, 5: 2.57, 6: 2.45, 7: 2.36, 8: 2.31, 9: 2.26, 10: 2.23, 11: 2.20, 12: 2.18, 15: 2.13, 20: 2.09, 30: 2.04}
t95 = lambda d: next((T95[k] for k in sorted(T95, reverse=True) if k <= d), 12.71) if d <= 30 else 1.96
pace = lambda r, n: r["sums"][n][1] / r["sums"][n][0]

def price(n, rows):
    """Mean, margin and by which unit."""
    x = [(100 * math.log(pace(r, n) / pace(r, "off")), r["sums"]["off"][1], r) for r in rows]
    mean = sum(v * w for v, w, _ in x) / sum(w for _, w, _ in x); worst = (0.0, "one seat")
    for unit, key in (("seats", lambda r: (r["shard"], r["seat"])), ("orders", lambda r: r["layout"]), ("runners", lambda r: r["shard"])):
        g = defaultdict(lambda: [0.0, 0.0])
        for v, w, r in x: g[key(r)][0] += w * (v - mean); g[key(r)][1] += w
        k = len(g)
        if k > 2: worst = max(worst, (t95(k - 1) * math.sqrt(sum(a * a for a, _ in g.values()) * k / (k - 1)) / sum(b for _, b in g.values()), unit))
    return mean, worst[0], worst[1]

names = sorted(n for n in R[0]["sums"] if n not in ("off", "off=2"))
print(f"{len(R)} seats, {len({r['layout'] for r in R})} orders of the functions, {len({r['shard'] for r in R})} runners, "
      f"{sum(sum(v[1] for v in r['sums'].values()) for r in R) / 3600:.1f} hours of thinking; off {sum(r['sums']['off'][0] for r in R) / sum(r['sums']['off'][1] for r in R) / 1000:.0f} thousand nodes a second")
pages = sorted(v for r in R for v in r["large"].values())
print(f"large pages a process: {pages[0]} to {pages[-1]} MB, middle {pages[len(pages) // 2]}" + ("  (UNEQUAL: part of the noise)" if pages[0] < 0.8 * pages[-1] else ""))
print("\n| Set | time a node | margin by | Elo at 0.93 a percent |\n|---|---|---|---|")
for n in ["off=2"] + names:
    m, e, u = price(n, R); print(f"| {'off against itself (control)' if n == 'off=2' else n} | {m:+.2f} +/- {e:.2f}% | {u} | {-0.93 * m:+.2f} +/- {0.93 * e:.2f} |")
    if n == "off=2" and abs(m) > e: print("\nTHE CONTROL IS NOT ZERO: do not use this table before that is explained.\n")
kinds = defaultdict(list)
for r in R: kinds[r["cpu"]].append(r)
if len(kinds) > 1:
    print("\nBy processor:")
    for c, rows in kinds.items(): print(f"- {c}, {len(rows)} seats: " + ", ".join("{} {:+.2f} +/- {:.2f}%".format(n, *price(n, rows)[:2]) for n in ["off=2"] + names))
