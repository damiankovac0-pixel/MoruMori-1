#!/usr/bin/env python3
"""The step of every constant for a tune, by counting instead of by feel. No games.

  cargo build --release --features steps
  scripts/steps.py count target/release/MoruMori-1 -o part.gz [--part 0/8] [--jobs 4]
  scripts/steps.py read part*.gz [--target 0.02] [--out steps.txt] [--write src/params.rs]

What is counted. Two searches that have parted once differ everywhere: the same share of root
moves changes whether a constant moves by one step or by three. So the parting itself is looked
at (src/steps.rs). From a node in the middle of a long search the engine goes on with one
constant changed, until it first visits a node that the unchanged search did not visit there,
and the nodes below that place are counted. Added up over many places and divided by the nodes
that both had in common, this is the **share of the search that is decided differently**. It
grows with the step and does not know chaos.

`read` gives for each constant the step at which that share reaches the target, and flags
  dead     nothing changes at either end of its range (or it acts only between searches,
           or on the clock: those are not seen here)
  bound    the target is not reached inside the range
  coarse   the smallest change there is, 1, already does more than the target
  few      fewer than 12 partings seen: the step is a guess
`--write` puts the steps into the table of constants; the tuner reads them from the build.
"""
import argparse
import gzip
import math
import random
import re
import subprocess
import sys
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

GAMES = Path(__file__).resolve().parent / "speed_games.txt"
TIMES = (1 / 3, 1, 3, 9)
TARGET = 0.02


def constants(engine):
    out = subprocess.run([engine], input="uci\nquit\n", capture_output=True, text=True, timeout=120).stdout
    range_of = {m[1]: tuple(map(int, m.groups()[1:])) for m in re.finditer(
        r"option name (\S+) type spin default (-?\d+) min (-?\d+) max (-?\d+)", out)}
    return {m[1]: (*range_of[m[1]], float(m[2])) for m in re.finditer(r"info string spsa (\S+) step ([\d.]+)", out)}


def values(value, low, high, step):
    """The values to ask: some multiples of the step to both sides, one unit, and both ends."""
    got = {low, high, value + 1, value - 1}
    for k in TIMES:
        for sign in (1, -1):
            got.add(value + sign * max(1, round(k * step)))
    return sorted(v for v in got if low <= v <= high and v != value)


def places(n, seed):
    """Places by lot from whole games between our own builds, one of each game in turn."""
    lot = random.Random(seed)
    games = [line.strip().split(" moves ") for line in open(GAMES) if line.strip() and not line.startswith("#")]
    lot.shuffle(games)
    for i in range(n):
        fen, moves = games[i % len(games)]
        moves = moves.split()
        yield f"position {fen} | {' '.join(moves[:lot.randrange(4, max(5, len(moves) - 4))])}"


def count(a):
    table = {n: v for n, v in constants(a.engine).items()
             if (not a.only or n in a.only) and not any(n.startswith(p) for p in a.skip)}
    changes = [f"change {n} {v}" for n, row in table.items() for v in values(*row)]
    i, parts = map(int, a.part.split("/"))
    todo = [p for k, p in enumerate(places(a.positions, a.seed)) if k % parts == i]
    lots = [todo[j::a.jobs] for j in range(a.jobs) if todo[j::a.jobs]]
    print(f"{len(table)} constants, {len(changes)} changes, {len(todo)} positions in {len(lots)} processes", flush=True)

    def one(j):
        r = subprocess.run([a.engine, "steps", str(a.nodes), str(a.starts), str(a.window), str(1000 * i + j + 1)],
                           input="\n".join(changes + lots[j]) + "\n", capture_output=True, text=True)
        if r.returncode:
            sys.exit(f"the engine failed: {r.stderr[-600:]}")
        return [f"{j}.{line}" for line in r.stdout.splitlines()]
    with ThreadPoolExecutor(len(lots)) as pool, gzip.open(a.out, "wt") as f:
        for n, (value, low, high, step) in table.items():
            f.write(f"constant {n} {value} {low} {high} {step}\n")
        for lines in pool.map(one, range(len(lots))):
            f.write("\n".join(lines) + "\n")
            print(sum(".done " in x for x in lines), "positions done;", sum(".lost " in x for x in lines), "copies lost", flush=True)


def load(paths):
    """constants, {(name, value): {place: [nodes in common, partings, nodes below, root starts, partings there,
    their share of the search]}}"""
    table, seen = {}, defaultdict(lambda: defaultdict(lambda: [0, 0, 0, 0, 0, 0.0]))
    lost = 0
    for path in paths:
        for line in gzip.open(path, "rt"):
            w = line.split()
            if not w:
                continue
            if w[0] == "constant":
                table[w[1]] = (int(w[2]), int(w[3]), int(w[4]), float(w[5]))
                continue
            kind = w[0].split(".")[-1]
            lost += kind == "lost"
            if kind not in ("same", "part", "still", "root"):
                continue
            cell = seen[w[3], int(w[4])][path, w[0].split(".")[0], w[1]]
            if kind in ("still", "root"):
                cell[3] += 1
                if kind == "root":
                    cell[4] += 1
                    cell[5] += int(w[5]) * int(w[8]) / int(w[6])
                continue
            cell[0] += int(w[5]) or 1
            if kind == "part":
                ply, size, noted, below = map(int, w[6:10])
                if not ply and not noted:
                    continue  # a new look at the root: the root starts count those
                cell[1] += 1
                # A move more: its own nodes. A move less: those it had. Else both, halved.
                cell[2] += size if ply > noted else below if noted > ply else (size + below) / 2
    if lost:
        print(f"{lost} copies ended without a word", file=sys.stderr)
    return table, seen


def shares(row, seen, name):
    """[(distance, share, partings, partings a node)] over both sides, nearest first."""
    by = defaultdict(list)
    value, low, high, step = row
    for v in values(*row):
        by[abs(v - value)].append(v)
    out = []
    for far, vs in sorted(by.items()):
        cells = [c for v in vs for c in seen.get((name, v), {}).values()]
        nodes, parts, below, roots, turned, there = (sum(c[i] for c in cells) for i in range(6))
        if nodes:
            out.append((far, below / nodes + there / max(roots, 1), parts + turned, parts / nodes))
    return out


def rising(points):
    """The share must not fall with the distance: neighbours that do are put together."""
    out = []
    for far, share, parts, _ in points:
        out.append([math.log(far), share, 1])
        while len(out) > 1 and out[-2][1] > out[-1][1]:
            x, y = out.pop(), out.pop()
            n = x[2] + y[2]
            out.append([(x[0] * x[2] + y[0] * y[2]) / n, (x[1] * x[2] + y[1] * y[2]) / n, n])
    return [(x, math.log(s)) for x, s, _ in out if s > 0]


def step_for(points, target):
    """Where a line through the points, both axes in logarithms, reaches the target."""
    c = rising(points)
    if not c:
        return None
    y = math.log(target)
    if len(c) == 1:
        return math.exp(c[0][0] + y - c[0][1])
    k = next((i for i in range(1, len(c)) if c[i][1] >= y), len(c) - 1)
    (x0, y0), (x1, y1) = c[k - 1], c[k]
    slope = min(max((y1 - y0) / (x1 - x0), 0.4), 2)
    return math.exp(x0 + (y - y0) / slope) if y < y1 else math.exp(x1 + (y - y1) / slope)


def judge(row, points, target):
    value, low, high, step = row
    new, flags = step_for(points, target), []
    parts = sum(p[2] for p in points)
    reach = max(high - value, value - low)
    if not parts:
        return None, ["dead"]
    if new > reach:
        new, flags = reach, ["bound"]
    if points[0][0] == 1 and points[0][1] > target and points[0][2] >= 12:
        flags.append("coarse")
    if parts < 12:
        flags.append("few")
    return new, flags


def read(a):
    table, seen = load(a.parts)
    lines, steps = [], {}
    for name, row in table.items():
        points = shares(row, seen, name)
        new, flags = judge(row, points, a.target)
        near = min(points, key=lambda p: abs(math.log(p[0] / max(row[3], 1)))) if points else (0, 0, 0, 0)
        steps[name] = (new, flags)
        lines.append(f"{name:16s} {row[0]:6d} {row[1]:6d} {row[2]:6d} {row[3]:8g} "
                     + (f"{new:8.3g} {new / row[3]:6.2f}" if new else "       -      -")
                     + f"  {100 * near[1]:7.3f}% {sum(p[2] for p in points):6d}  {' '.join(flags)}")
    head = "constant          value    min    max     step      new    x   at the step  partings  flags"
    text = "\n".join([head, *lines])
    print(text)
    off = [n for n, (_, flags) in steps.items() if "dead" in flags]
    print(f"\ntarget {a.target:g} of the search; to leave out of a tune (nothing changes): {' '.join(off) or 'none'}")
    if a.out:
        Path(a.out).write_text(text + "\nexclude " + " ".join(off) + "\n")
    if a.write:
        path = Path(a.write)
        source, done = path.read_text(), 0
        for name, (new, _) in steps.items():
            if new:
                source, k = re.subn(rf"(\n    {name} = -?\d+, -?\d+, -?\d+, )[\d.]+;",
                                    lambda m: f"{m[1]}{max(float(f'{new / a.scale:.2g}'), 0.1)};", source)
                done += k
        path.write_text(source)
        print(f"{done} steps written to {path}, each 1/{a.scale:g} of the table's (the tuner multiplies by its --steps)")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="what", required=True)
    c = sub.add_parser("count", help="count partings with a build of --features steps")
    c.add_argument("engine")
    c.add_argument("-o", "--out", default="steps.gz")
    c.add_argument("--part", default="0/1", help="this part of the positions, I/N")
    c.add_argument("--jobs", type=int, default=1, help="processes")
    c.add_argument("--positions", type=int, default=128, help="of all parts together")
    c.add_argument("--nodes", type=int, default=1_000_000, help="nodes of each search")
    c.add_argument("--starts", type=int, default=4, help="places in each search to start copies from")
    c.add_argument("--window", type=int, default=20_000, help="nodes a copy is followed for")
    c.add_argument("--seed", type=int, default=1)
    c.add_argument("--only", nargs="*", help="just these constants")
    c.add_argument("--skip", nargs="*", default=["tm_"], help="not those that begin so (default: the clock's)")
    c.set_defaults(run=count)
    r = sub.add_parser("read", help="steps and flags from the counts")
    r.add_argument("parts", nargs="+")
    r.add_argument("--target", type=float, default=TARGET, help="share of the search to be decided differently")
    r.add_argument("--out", help="write the table here")
    r.add_argument("--write", help="put the steps into this table of constants")
    r.add_argument("--scale", type=float, default=3, help="the tune's --steps (default 3)")
    r.set_defaults(run=read)
    a = ap.parse_args()
    a.run(a)


if __name__ == "__main__":
    main()
