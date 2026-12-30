#!/usr/bin/env python3
"""read.py [--all] FILE...: percent more time a node with the change (`back`) than without (`off`), each the mean of three programs with
a profile each; a gain is negative; 95%; from turns.py, and what turns/LINE.md says to it (--all: the runners that turns/run.txt asks
for and that are missing, too). Weighed by seconds; the margin is the widest of three: seats, orders of the functions (a kind of build
each) and runners as the unit."""
import json, math, os, sys
from collections import defaultdict
OFF, BACK = ("off1", "off2", "off3"), ("back1", "back2", "back3")
R = [json.loads(l) for f in sys.argv[1:] if f != "--all" for l in open(f) if l.strip()]
R = [r for r in R if r["moves"] >= 5 and r["sums"]["off1"][0] > 0]
if "--all" in sys.argv:
    x, a = map(int, open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "run.txt")).read().split()[:2])
    print("Runners without seats: " + (", ".join(("x86" if s < x else "ARM") + f" {s}" for s in range(x + a) if not any(r["shard"] == s for r in R)) or "none") + "\n")
if not R: sys.exit("no seats")
T95 = {1: 12.71, 2: 4.30, 3: 3.18, 4: 2.78, 5: 2.57, 6: 2.45, 7: 2.36, 8: 2.31, 9: 2.26, 10: 2.23, 11: 2.20, 12: 2.18, 15: 2.13, 20: 2.09, 30: 2.04}
t95 = lambda d: next((T95[k] for k in sorted(T95, reverse=True) if k <= d), 12.71) if d <= 30 else 1.96

def price(new, old, rows, sums="sums"):
    log = lambda r, names: sum(math.log(r[sums][n][1]) for n in names) / len(names)
    x = [(100 * (log(r, new) - log(r, old)), sum(r[sums][n][1] for n in OFF), r) for r in rows]
    mean = sum(v * w for v, w, _ in x) / sum(w for _, w, _ in x); worst = (0.0, "one seat")
    for unit, key in (("seats", lambda r: (r["shard"], r["seat"])), ("orders", lambda r: (r["shard"], r["layout"])), ("runners", lambda r: r["shard"])):
        g = defaultdict(lambda: [0.0, 0.0])
        for v, w, r in x: g[key(r)][0] += w * (v - mean); g[key(r)][1] += w
        k = len(g)
        if k > 2: worst = max(worst, (t95(k - 1) * math.sqrt(sum(a * a for a, _ in g.values()) * k / (k - 1)) / sum(b for _, b in g.values()), unit))
    return mean, worst[0] or math.nan, worst[1]

control, gain = lambda rows, **k: price(OFF[:1], OFF[1:], rows, **k), lambda rows, **k: price(BACK, OFF, rows, **k)
names = OFF + BACK; hours = sum(s[1] for r in R for s in r["sums"].values()) / 3600
print(f"{len(R)} seats, {len({(r['shard'], r['layout']) for r in R})} orders a program, {len({r['shard'] for r in R})} runners, {hours:.1f} hours; "
      f"{sum(r['stretches'] for r in R)} stretches of 1,024 nodes, {100 * sum(r['cut'] for r in R) / sum(r['stretches'] for r in R):.1f}% left out; "
      f"off {sum(r['sums']['off1'][0] for r in R) / sum(r['sums']['off1'][1] for r in R) / 1000:.0f} thousand nodes a second")
print("large pages a process, MB: " + ", ".join(f"{n} {sum(r['large'][n] for r in R) / len(R):.0f}" for n in names))
x86 = [r for r in R if r["kind"] != "arm"]; cpus = sorted({r["cpu"] for r in R}); kinds = sorted({r["kind"] for r in R})
sets = [("all x86", x86)] + [(k, [r for r in R if r["kind"] == k]) for k in kinds] + [(c, [r for r in R if r["cpu"] == c]) for c in cpus]
sets += [(f"{c}, {k}", [r for r in R if r["cpu"] == c and r["kind"] == k]) for c in cpus for k in kinds if k != "arm"]
sets += [(f"runner {s}", [r for r in R if r["shard"] == s]) for s in sorted({r["shard"] for r in R})]
print("\n| Builds | seats | off1 against off2 and off3 | back against off |\n|---|---|---|---|")
for what, rows in sets:
    if rows: print(f"| {what} | {len(rows)} | " + " | ".join("{:+.2f} +/- {:.2f}% ({})".format(*f(rows)) for f in (control, gain)) + " |")
print(f"\nWith the stretches left out put back: control {control(R, sums='uncut')[0]:+.2f}, back {gain(R, sums='uncut')[0]:+.2f}")
slow = [c for c in cpus for m, w, _ in [gain([r for r in R if r["cpu"] == c])] if m - w > 0]
if x86:
    off, wide, _ = control(x86); bar = 0.0 if abs(off) <= wide else abs(off) + wide
    print(f"\nThe control {'holds' if not bar else 'does NOT hold'} ({off:+.2f} +/- {wide:.2f}%): the whole range has to lie below {0 - bar:.2f}%.")
    mean, wide, _ = gain(x86)
    print(f"back: {'yes' if mean <= -0.3 and mean + wide < -bar else 'no'} by turns/LINE.md ({mean:+.2f} +/- {wide:.2f}% against off)")
print(f"slower with the whole range: {', '.join(slow) or 'none'}" + ("" if any(r["kind"] == "arm" for r in R) else "; ARM: no seats, stays open"))
