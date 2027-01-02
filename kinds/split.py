#!/usr/bin/env python3
"""split.py A B FILE...: why a node of B costs more than one of A. Each line of the files is a seat: {"cpu","mode","forms":{name:row}}, a row as
`kinds` prints it. Margins: 95% by drawing the seats anew."""
import json, os, random, sys
SEC = ["the node itself", "network", "picker", "exchanges", "lookup", "play", "lessons", "corrections", "looks into the table", "stores"]
UNIT = ["evaluations", ".. early", "plies stepped", "views built anew", "piece rows", "threat rows", "looks", "noisy lists", "noisy moves", "quiet lists", "quiet moves", "questions", "exchanges walked", "captures in them",
        "moves played", "moves handed out", "lookups", "corrections", "stores", "recaptures", "histories read", "looks in vain", "nodes below", "dangers beside"]
OF = {1: 0, 2: 10, 3: 11, 4: 16, 5: 14, 7: 17, 8: 6, 9: 18}  # the unit a section is counted by
def kind(c):
    label, test, check, quiet, asked = c & 15, c >> 7 & 1, c >> 8 & 1, c >> 9 & 1, c >> 10 & 1
    a = ", network asked" if asked else ""
    if quiet:
        if check: return "q: in check" if label > 1 else "q: table or draw"
        return {0: "q: table or draw", 1: "q: table or draw", 2: "q: stands pat" + a, 5: "q: a capture cuts" + a, 6: "q: nothing to try" + a, 7: "q: no capture helps" + a}.get(label, "q: other")
    if test: return "test of the hash move"
    return {0: "table or draw", 1: "table or draw", 2: "reverse futility" + a, 3: "null move cuts", 4: "ProbCut cuts", 5: "the others beat beta", 6: "no move tried", 7: "first move cuts", 8: "later move cuts", 9: "no move cuts"}[label] + (f", depth {['1','2','3','4-5','6-8','9+'][c >> 4 & 7]}" if label >= 7 else "")
def add(rows):
    K = {}; S = [0.0] * 10; U = [0.0] * 24; n = 0
    for r in rows:
        e, up = r["own"]
        for c, (m, s, u) in r["classes"].items():
            s = list(s)
            if r["mode"]: s[0] = max(0, s[0] - m * e - u[22] * up)
            k = K.setdefault(kind(int(c)), [0, 0.0]); k[0] += m; k[1] += sum(s); n += m
            for i, x in enumerate(s): S[i] += x
            for i, x in enumerate(u): U[i] += x
    return n, {k: (m / n, t / m) for k, (m, t) in K.items()}, [x / n for x in S], [x / n for x in U]
def split(a, b):
    """Of the change of the mean: by the shares of the kinds, and by what one of a kind costs."""
    A, B = a[1], b[1]; mean = sum(p * c for p, c in A.values()); mix, within = {}, {}
    for k in set(A) | set(B):
        (p, c), (q, d) = A.get(k, (0, None)), B.get(k, (0, None)); c = d if c is None else c; d = c if d is None else d
        mix[k] = (q - p) * ((c + d) / 2 - mean) / mean; within[k] = (p + q) / 2 * (d - c) / mean
    return mix, within, mean, sum(q * d for q, d in B.values())
def main():
    A, B = sys.argv[1:3]; seats = [json.loads(l) for f in sys.argv[3:] for l in open(f) if l.strip()]
    seats = [s for s in seats if A in s["forms"] and B in s["forms"] and os.environ.get("MODE", str(s["mode"])) == str(s["mode"])]; lot = random.Random(1)
    def read(S): a, b = (add([s["forms"][x] for s in S]) for x in (A, B)); return a, b, split(a, b)
    a, b, (mix, within, x, y) = read(seats); N = len(seats)
    boots = [read([lot.choice(seats) for _ in range(N)]) for _ in range(200)]
    def pm(f): v = sorted(f(t) for t in boots); return (v[int(.975 * len(v))] - v[int(.025 * len(v))]) / 2
    nodes = sum(r["nodes"] for s in seats for r in (s["forms"][A],)); depth = [sum(s["forms"][f]["depths"] for s in seats) / sum(s["forms"][f]["moves"] for s in seats) for f in (A, B)]
    print(f"{A} -> {B}: {N} seats, {nodes / 1e6:.0f} million nodes each, mean depth {depth[0]:.2f} -> {depth[1]:.2f}, torn stretches {sum(r.get('hurt', 0) for s in seats for r in s['forms'].values())}")
    print(f"a node {x:.0f} -> {y:.0f}: {100 * (y / x - 1):+.2f} +/- {100 * pm(lambda t: t[2][3] / t[2][2] - 1):.2f}%; other kinds of nodes {100 * sum(mix.values()):+.2f} +/- {100 * pm(lambda t: sum(t[2][0].values())):.2f}, the same kind dearer {100 * sum(within.values()):+.2f} +/- {100 * pm(lambda t: sum(t[2][1].values())):.2f}")
    print("\n| Kind of node | share, % | | cost of one | | by its share | by its cost |\n|---|---|---|---|---|---|---|")
    for k in sorted(set(a[1]) | set(b[1]), key=lambda k: -abs(mix[k]) - abs(within[k])):
        p, c = a[1].get(k, (0, 0)); q, d = b[1].get(k, (0, 0)); print(f"| {k} | {100 * p:.2f} | {100 * q:.2f} | {c:.0f} | {d:.0f} | {100 * mix[k]:+.2f} +/- {100 * pm(lambda t: t[2][0].get(k, 0)):.2f} | {100 * within[k]:+.2f} |")
    print("\n| Work | a node | | of the whole, % | one unit costs | | units a node | | change of the units |\n|---|---|---|---|---|---|---|---|---|")
    for i in range(10):
        u = OF.get(i); one = lambda t: f"{t[2][i] / t[3][u]:.0f}" if u is not None and t[3][u] else ""; cnt = lambda t: f"{t[3][u]:.3f}" if u is not None else ""
        print(f"| {SEC[i]} | {a[2][i]:.0f} | {b[2][i]:.0f} | {100 * (b[2][i] - a[2][i]) / x if x else 0:+.2f} +/- {100 * pm(lambda t: (t[1][2][i] - t[0][2][i]) / t[2][2]) if x else 0:.2f} | {one(a)} | {one(b)} | {cnt(a)} | {cnt(b)} | {f'{100 * (b[3][u] / a[3][u] - 1):+.1f}%' if u is not None and a[3][u] else ''} |")
    print("\n| Units a node | | | change |\n|---|---|---|---|")
    for i, name in enumerate(UNIT):
        if a[3][i]: print(f"| {name} | {a[3][i]:.4f} | {b[3][i]:.4f} | {100 * (b[3][i] / a[3][i] - 1):+.1f} +/- {100 * pm(lambda t: t[1][3][i] / t[0][3][i] - 1):.1f}% |")
if __name__ == "__main__": main()
