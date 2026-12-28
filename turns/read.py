#!/usr/bin/env python3
"""read.py [--all] FILE...: percent more time a node than "off" for each form (a gain is negative), 95%, from turns.py, and what turns/LINE.md
says to it (--all: the runners that turns/run.txt asks for and that are missing, too). Weighed by seconds; the margin is the widest of three: seats, orders of the functions (a kind of build each) and
runners (a profile each) as the unit."""
import json, math, os, sys
from collections import defaultdict
together = "--all" in sys.argv
R = [json.loads(l) for f in sys.argv[1:] if f != "--all" for l in open(f) if l.strip()]
R = [r for r in R if r["moves"] >= 5 and r["sums"]["off"][0] > 0]
wanted = list(map(int, open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "run.txt")).read().split()[:2]))
if together:
    gone = [("x86" if s < wanted[0] else "ARM") + f" {s}" for s in range(sum(wanted)) if not any(r["shard"] == s for r in R)]
    print("Runners without seats: " + (", ".join(gone) or "none") + "\n")
if not R: sys.exit("no seats")
T95 = {1: 12.71, 2: 4.30, 3: 3.18, 4: 2.78, 5: 2.57, 6: 2.45, 7: 2.36, 8: 2.31, 9: 2.26, 10: 2.23, 11: 2.20, 12: 2.18, 15: 2.13, 20: 2.09, 30: 2.04}
t95 = lambda d: next((T95[k] for k in sorted(T95, reverse=True) if k <= d), 12.71) if d <= 30 else 1.96

def price(n, rows, base="off", sums="sums"):
    x = [(100 * math.log(r[sums][n][1] / r[sums][base][1]), r[sums]["off"][1], r) for r in rows]
    mean = sum(v * w for v, w, _ in x) / sum(w for _, w, _ in x); worst = (0.0, "one seat")
    for unit, key in (("seats", lambda r: (r["shard"], r["seat"])), ("orders", lambda r: (r["shard"], r["layout"])), ("runners", lambda r: r["shard"])):
        g = defaultdict(lambda: [0.0, 0.0])
        for v, w, r in x: g[key(r)][0] += w * (v - mean); g[key(r)][1] += w
        k = len(g)
        if k > 2: worst = max(worst, (t95(k - 1) * math.sqrt(sum(a * a for a, _ in g.values()) * k / (k - 1)) / sum(b for _, b in g.values()), unit))
    return mean, worst[0] or math.nan, worst[1]

names = list(R[0]["sums"])
hours = sum(s[1] for r in R for s in r["sums"].values()) / 3600
print(f"{len(R)} seats, {len({(r['shard'], r['layout']) for r in R})} builds a form, {len({r['shard'] for r in R})} runners, {hours:.1f} hours; "
      f"{sum(r['stretches'] for r in R)} stretches of 1,024 nodes, {100 * sum(r['cut'] for r in R) / sum(r['stretches'] for r in R):.1f}% left out; "
      f"off {sum(r['sums']['off'][0] for r in R) / sum(r['sums']['off'][1] for r in R) / 1000:.0f} thousand nodes a second")
print("large pages a process, MB: " + ", ".join(f"{n} {sum(r['large'][n] for r in R) / len(R):.0f}" for n in names))
x86 = [r for r in R if r["kind"] != "arm"]; cpus = sorted({r["cpu"] for r in R}); kinds = sorted({r["kind"] for r in R})
sets = [("all x86", x86)] + [(k, [r for r in R if r["kind"] == k]) for k in kinds] + [(c, [r for r in R if r["cpu"] == c]) for c in cpus]
sets += [(f"{c}, {k}", [r for r in R if r["cpu"] == c and r["kind"] == k]) for c in cpus for k in kinds if k != "arm"]
sets += [(f"runner {s}", [r for r in R if r["shard"] == s]) for s in sorted({r["shard"] for r in R})]
print("\n| Builds | seats | " + " | ".join("off against itself" if n == "again" else n for n in names[1:]) + " | whole against both |\n|---|---|" + "---|" * len(names))
for what, rows in sets:
    if rows: print(f"| {what} | {len(rows)} | " + " | ".join("{:+.2f} +/- {:.2f}% ({})".format(*price(n, rows)) for n in names[1:])
                   + " | {:+.2f} +/- {:.2f}% ({}) |".format(*price("whole", rows, base="both")))
print("\nWith the stretches left out put back: " + ", ".join("{} {:+.2f}".format(n, price(n, R, sums="uncut")[0]) for n in names[1:]))
if x86:
    off, wide, _ = price("again", x86); bar = 0.0 if abs(off) <= wide else abs(off) + wide
    print(f"\nThe control {'holds' if not bar else 'does NOT hold'} ({off:+.2f} +/- {wide:.2f}%): the whole range has to lie below {0 - bar:.2f}%.")
    mean, wide, _ = price("both", x86); slow = [c for c in cpus for m, w, _ in [price("both", [r for r in R if r["cpu"] == c])] if m - w > 0]
    print(f"both: {'yes' if mean + wide < -bar and not slow else 'no'} by turns/LINE.md ({mean:+.2f} +/- {wide:.2f}% against off; slower beyond the margin: {', '.join(slow) or 'none'})")
arm = [r for r in R if r["kind"] == "arm"]
for what, rows in (("x86", x86), ("ARM", arm)):
    if not rows: print(f"{what}: no seats, stays open"); continue
    mean, wide, _ = price("whole", rows, base="both")
    print(f"whole on {what}: {'too dear' if mean >= 0.5 and mean - wide > 0 else 'yes, if exact'} by turns/LINE.md ({mean:+.2f} +/- {wide:.2f}% against both)")
