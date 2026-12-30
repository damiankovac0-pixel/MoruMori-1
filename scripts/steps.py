#!/usr/bin/env python3
"""A guard for a tune: which constants do nothing, sleep, are too coarse or leave their range? No games.

  cargo build --release --features steps
  scripts/steps.py count target/release/MoruMori-1 -o part.gz [--part 0/8] [--jobs 4]
  scripts/steps.py read part*.gz [--scale 3] [--out steps.txt]

What is counted. Two searches that have parted once differ everywhere: the same share of root
moves changes whether a constant moves by one step or by three. So the parting itself is looked
at (src/steps.rs). From a node in the middle of a long search the engine goes on with one
constant changed, until it first visits a node that the unchanged search did not visit there,
and the nodes below that place are counted. Added up over many places and divided by the nodes
that both had in common, this is the **share of the search that is decided differently**.

`read` gives that share for each constant at the step the tune will use (the declared step
times --scale), and flags
  dead     nothing changes at either end of its range (or it acts only between searches,
           or on the clock: those are not seen here). Leave it out.
  asleep   nothing changes at the tune's step, only further away. A larger step, or leave it out.
  coarse   the tune's step is less than two units, or one unit already decides --much of the
           search differently: the tuner cannot go in between. A finer unit in the code.
  edge     the tune's step leads out of the range on one side: that side plays the bound.
  few      fewer than 12 partings seen: the share is a guess

It does not say how large a step should be. Tried on v0.3.4 against the steps of the long tune,
the steps at which all constants decide the same share were off by a factor of 48 (one standard
deviation), and in no order that agreed with them: how much of the search a constant decides is
not how much Elo hangs on it.
"""
import argparse
import gzip
import math
import random
import re
import subprocess
import sys
import threading
import time
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

GAMES = Path(__file__).resolve().parent / "speed_games.txt"
TIMES = (1 / 3, 1, 3, 9)
MUCH = 0.05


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
        p = subprocess.Popen([a.engine, "steps", str(a.nodes), str(a.starts), str(a.window), str(1000 * i + j + 1)],
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        p.stdin.write("\n".join(changes + lots[j]) + "\n")
        p.stdin.close()
        lines, tail = [], 0
        for line in p.stdout:
            lines.append(f"{j}.{line}")
            if line.startswith("done "):  # a whole position: what is written stays if the rest is cut off
                with lock:
                    f.writelines(lines)
                    f.flush()
                    print(f"{time.time() - begun:.0f} s: position {line.split()[1]} of process {j},", sum(".lost " in x for x in lines), "copies lost", flush=True)
                lines, tail = [], tail + 1
        if p.wait() or tail < len(lots[j]):
            raise SystemExit(f"the engine failed after {tail} of {len(lots[j])} positions, see above")
    begun, lock = time.time(), threading.Lock()
    with ThreadPoolExecutor(len(lots)) as pool, gzip.open(a.out, "wt") as f:
        for n, (value, low, high, step) in table.items():
            f.write(f"constant {n} {value} {low} {high} {step}\n")
        list(pool.map(one, range(len(lots))))


def lines_of(path):
    """The lines of a part, also of one whose count was cut off: whole positions are in it."""
    try:
        with gzip.open(path, "rt") as f:
            yield from f
    except EOFError:
        print(f"{path}: cut off, read as far as it goes", file=sys.stderr)


def load(paths):
    """constants, {(name, value): {place: [nodes in common, partings, nodes below, root starts, partings there,
    their share of the search]}}"""
    table, seen = {}, defaultdict(lambda: defaultdict(lambda: [0, 0, 0, 0, 0, 0.0]))
    lost = 0
    for path in paths:
        for line in lines_of(path):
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


def judge(row, points, scale, much):
    """The share at the tune's step (from the nearest distance asked), and the flags."""
    value, low, high, step = row
    used, flags = max(1, round(scale * step)), []
    parts = sum(p[2] for p in points)
    if not parts:
        return used, 0.0, ["dead"]
    near = min(points, key=lambda p: abs(math.log(p[0] / used)))
    if not sum(p[2] for p in points if p[0] <= max(used, near[0])):
        flags.append("asleep")
    if scale * step < 2 or points[0][0] == 1 and points[0][1] > much and points[0][2] >= 12:
        flags.append("coarse")
    if value + used > high or value - used < low:
        flags.append("edge")
    if parts < 12:
        flags.append("few")
    return used, near[1], flags


def read(a):
    table, seen = load(a.parts)
    lines, found = [], defaultdict(list)
    for name, row in table.items():
        points = shares(row, seen, name)
        used, share, flags = judge(row, points, a.scale, a.much)
        for f in flags:
            found[f].append(name)
        lines.append(f"{name:16s} {row[0]:6d} {row[1]:6d} {row[2]:6d} {row[3]:8g} {used:6d} {100 * share:9.4f}% "
                     f"{sum(p[2] for p in points):8d}  {' '.join(flags)}")
    text = "\n".join(["constant          value    min    max     step   used      share partings  flags", *lines, "",
                      *(f"{f}: {' '.join(found[f]) or 'none'}" for f in ("dead", "asleep", "coarse", "edge", "few"))])
    print(text)
    if a.out:
        Path(a.out).write_text(text + "\n")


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
    r = sub.add_parser("read", help="shares and flags from the counts")
    r.add_argument("parts", nargs="+")
    r.add_argument("--scale", type=float, default=3, help="the tune's --steps: it moves by this times the declared step")
    r.add_argument("--much", type=float, default=MUCH, help="coarse, if one unit decides more than this share differently")
    r.add_argument("--out", help="write the table here")
    r.set_defaults(run=read)
    a = ap.parse_args()
    a.run(a)


if __name__ == "__main__":
    main()
