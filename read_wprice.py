"""read_wprice.py FILE...: the price of each set in percent more cycles a node than "off" (a gain is negative), 95%, with ordinary pages (S), with
large ones (L), and the difference of the two from the seats that had both (there the trees are the same, so it is the sure one).
The margin is the widest of three: seats, orders of the functions, machines as the unit."""
import json, math, sys
from collections import defaultdict
R = [json.loads(l) for f in sys.argv[1:] for l in open(f) if l.strip()]; R = [r for r in R if len(r["rows"]) >= 8]
if not R: sys.exit("no seats")
T95 = {1: 12.71, 2: 4.30, 3: 3.18, 4: 2.78, 5: 2.57, 6: 2.45, 7: 2.36, 8: 2.31, 9: 2.26, 10: 2.23, 12: 2.18, 15: 2.13, 20: 2.09, 30: 2.04}
t95 = lambda d: T95[max(k for k in T95 if k <= d)] if d <= 30 else 1.96
odd = 0
for r in R:
    r["c"] = {n: sum(x[n][0] for x in r["rows"]) / len(r["rows"]) for n in r["large"]}; r["t"] = {n: sum(x[n][1] for x in r["rows"]) / len(r["rows"]) for n in r["large"]}
    odd += sum(x[n][2] != x[n[:-1] + "S"][2] for x in r["rows"] for n in x if n[-1] == "L")
def show(value, rows):
    x = [(value(r), r) for r in rows]; x = [(v, r) for v, r in x if v is not None]
    if len(x) < 3: return "too few seats"
    mean = sum(v for v, _ in x) / len(x); worst = (0, "")
    for unit, key in (("seats", lambda r: (r["shard"], r["lane"], r["seat"])), ("orders", lambda r: r["order"]), ("machines", lambda r: r["shard"])):
        g = defaultdict(float)
        for v, r in x: g[key(r)] += v - mean
        k = len(g)
        if k > 2: worst = max(worst, (t95(k - 1) * math.sqrt(sum(a * a for a in g.values()) * k / (k - 1)) / len(x), unit))
    return f"{mean:+.2f} +/- {worst[0]:.2f}% ({len(x)} seats, by {worst[1]})"
def ratio(a, b, k="c"): return lambda r: 100 * math.log(r[k][a] / r[k][b]) if a in r[k] and b in r[k] else None
def more(n):
    f, g = ratio(f"{n}/S", f"{n}/L"), ratio("off/S", "off/L"); return lambda r: None if f(r) is None else f(r) - g(r)
names = sorted({n[:-2] for r in R for n in r["large"]} - {"off"})
print(f"{len(R)} seats on {len({r['shard'] for r in R})} machines, {sum(len(r['rows']) * len(r['large']) for r in R)} searches; answers that differ between the page sizes of one build: {odd} (must be 0)")
print("\n| Set | ordinary pages | large pages | ordinary less large |\n|---|---|---|---|")
for n in names: print(f"| {n} | {show(ratio(n + '/S', 'off/S'), R)} | {show(ratio(n + '/L', 'off/L'), R)} | {show(more(n), R)} |")
print(f"\nOrdinary pages instead of large ones cost off {show(ratio('off/S', 'off/L'), R)}")
print("\nThe same by the clock on the wall: " + "; ".join(f"{n} {show(ratio(n + '/S', 'off/S', 't'), R)}" for n in names))
K = defaultdict(list)
for r in R: K[r["cpu"]].append(r)
print("\nBy processor, ordinary pages:")
for c, rows in sorted(K.items()): print(f"- {c}: " + "; ".join(f"{n} {show(ratio(n + '/S', 'off/S'), rows)}" for n in names) + f"; without large pages off {show(ratio('off/S', 'off/L'), rows)}")
