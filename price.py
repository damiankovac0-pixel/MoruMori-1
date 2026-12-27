#!/usr/bin/env python3
"""price.py SCRIPTS SETS RATE MINUTES SHARD BOARDS LAYOUTS CLOCK_MS: what sets of switches cost in speed when they play.
Each board takes a seat of a recorded game and lets "off", "off" once more (the control) and every set think in turns before
each move, on the match's node clock (60+0.6, played as one of CLOCK_MS) and each with its own table, all boards at once.
Three things move a program's speed by one or more percent and are no price of a rule, so each is drawn anew:
- where its functions lie: all players of a seat are builds of one order (build.sh), the next seat takes the next order;
- what memory it was given: new processes for every seat, started in a drawn order, and the large pages of each are noted;
- the machine: the reader (read_price.py) takes its margin over seats, orders and runners, whichever is widest.
Prints one line of JSON a seat: nodes and seconds of each."""
import json, os, random, sys, threading, time
from types import SimpleNamespace
scripts, sets, rate, minutes, shard, boards, layouts, clock_ms = sys.argv[1:9]
sys.path.insert(0, scripts); import gha_match as M
M.CLOCK_MS = int(clock_ms)
shard, boards, layouts, end = int(shard), int(boards), int(layouts), time.monotonic() + 60 * float(minutes)
S = [l.split()[0] for l in open(sets) if l.strip() and l[0] != "#" and not l.startswith("all ")]
seats = [(fen, moves.split()[:240], side) for side in (0, 1) for fen, moves in (l.strip().split(" moves ") for l in open(M.GAMES) if l[0] != "#")]
random.Random(1).shuffle(seats)
cpu = next((l.split(":")[1].strip() for l in open("/proc/cpuinfo") if l.startswith("model name")), "?")
lock, at, failed = threading.Lock(), [0], []

def large(p):
    return next((int(l.split()[1]) // 1024 for l in open(f"/proc/{p}/smaps_rollup") if l.startswith("AnonHuge")), 0)

def board():
    players = {}
    try:
        while time.monotonic() < end - 20 and not failed:
            with lock: i = at[0]; at[0] += 1
            seed = shard * layouts + i % layouts; rng = random.Random(1000 * shard + i)
            fen, moves, side = seats[(97 * shard + i) % len(seats)]
            names = ["off", "off=2"] + S; rng.shuffle(names)
            players = {n: M.Player(f"plain/{n.split('=')[0]}.{seed}", int(rate), SimpleNamespace(hash=256, threads=1)) for n in names}
            sums = {n: [0.0, 0.0] for n in names}; pages = {}
            for p in players.values(): p.say("ucinewgame")
            for ply in range(side, len(moves), 2):
                if time.monotonic() > end: break
                rng.shuffle(names)
                position = f"position fen {fen} moves {' '.join(moves[:ply])}" if ply else f"position fen {fen}"
                for n in names:
                    nodes, took = players[n].think(position, M.go_line("60+0.6", ply)); sums[n][0] += nodes; sums[n][1] += took
                pages = pages or {n: large(p.p.pid) for n, p in players.items()}
            for p in players.values(): p.p.kill(); p.p.wait()
            with lock: print(json.dumps(dict(shard=shard, seat=i, layout=seed, cpu=cpu, large=pages, moves=(ply - side) // 2, sums=sums)), flush=True)
    except Exception as e:
        failed.append(e)
    finally:
        for p in players.values(): p.p.kill()

T = [threading.Thread(target=board) for _ in range(boards)]
for t in T: t.start()
for t in T: t.join()
if failed: sys.exit(f"price: {failed[0]!r}")
