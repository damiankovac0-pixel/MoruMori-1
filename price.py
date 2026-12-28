#!/usr/bin/env python3
"""price.py SCRIPTS SETS RATE MINUTES SHARD BOARDS LAYOUTS CLOCK_MS: what the shapes of a network cost in speed when they play.
Each board takes a seat of a recorded game and lets "off" and some of the others think in turns before each move, on the
match's node clock (60+0.6, played as one of CLOCK_MS), each with its own table, all boards at once. The others are the sets and
"off" once more (the control); they come up equally often, as many at a time as the memory holds, at most six.
Three things move a program's speed by one or more percent and are no price of a rule, so each is drawn anew:
- where its functions lie: all players of a seat are builds of one order (build.sh), the next seat takes the next order;
- what memory it was given: new processes for every seat, started in a drawn order, and the large pages of each are noted;
- the machine: the reader (read_price.py) takes its margin over seats, orders and runners, whichever is widest.
A shape and the same network in today's shape sit in the same seat and walk the same tree.
Prints one line of JSON a seat: nodes and seconds of each, all moves and those before which 22 men or more are on the board."""
import json, os, random, sys, threading, time
from types import SimpleNamespace
scripts, sets, rate, minutes, shard, boards, layouts, clock_ms = sys.argv[1:9]
sys.path.insert(0, scripts); import gha_match as M
M.CLOCK_MS = int(clock_ms)
shard, boards, layouts, end = int(shard), int(boards), int(layouts), time.monotonic() + 60 * float(minutes)
lines = [l.split() for l in open(sets) if l.strip() and l[0] != "#"]
S = [w[0] for w in lines if w[0] not in ("off", "pair")]
pairs = [tuple(w[1:]) for w in lines if w[0] == "pair"]    # always in the same seat, for the difference of their prices
assert all(len(p) == 2 and set(p) <= set(S) for p in pairs), pairs
seats = [(fen, moves.split()[:240], side) for side in (0, 1) for fen, moves in (l.strip().split(" moves ") for l in open(M.GAMES) if l[0] != "#")]
random.Random(1).shuffle(seats)
cpu = next((l.split(":")[1].strip() for l in open("/proc/cpuinfo") if l.startswith("model name")), "?")
flags = next((l.split(":")[1].split() for l in open("/proc/cpuinfo") if l.startswith("flags")), [])
kernels = "AVX-512" if "avx512f" in flags and "avx512bw" in flags else "AVX2" if "avx2" in flags else "other"
lock, at, failed = threading.Lock(), [0], []
others = ["off=2"] + S
total = int(next(l.split()[1] for l in open("/proc/meminfo") if l.startswith("MemTotal"))) // 1024
each = max(1, min(6, len(others), total * 3 // 4 // boards // 390 - 1))    # a player takes 380 MB
units = pairs + [(n,) for n in others if not any(n in p for p in pairs)]
assert each >= max(map(len, units))
queue = [u for r in range(400) for u in random.Random(1000 * shard + r).sample(units, len(units))]
print(f"{len(others)} players beside off, {each} in a seat, {boards} boards, {total} MB", file=sys.stderr)

def large(p):
    return next((int(l.split()[1]) // 1024 for l in open(f"/proc/{p}/smaps_rollup") if l.startswith("AnonHuge")), 0)

def men(fen, moves):
    """How many men stand on the board before each move."""
    at, n = {}, []
    for r, row in enumerate(fen.split()[0].split("/")):
        f = 0
        for c in row:
            if c.isdigit(): f += int(c)
            else: at["abcdefgh"[f] + str(8 - r)] = c; f += 1
    for m in moves:
        n.append(len(at)); a, b = m[:2], m[2:4]; piece, there = at.pop(a), at.get(b)
        if piece in "Kk" and (there == ("R" if piece == "K" else "r") or abs(ord(a[0]) - ord(b[0])) > 1):    # castling, in either way of writing
            short = b[0] > a[0]; rook = b if there else next(q for q in (("hgf" if short else "abcd")) if at.get(q + a[1]) == ("R" if piece == "K" else "r")) + a[1]
            rook = at.pop(rook); at[("g" if short else "c") + a[1]] = piece; at[("f" if short else "d") + a[1]] = rook; continue
        if piece in "Pp" and a[0] != b[0] and not there: del at[b[0] + a[1]]    # en passant
        at[b] = (m[4].upper() if piece == "P" else m[4]) if len(m) > 4 else piece
    return n

def board():
    players = {}
    try:
        while time.monotonic() < end - 20 and not failed:
            with lock:
                i = at[0]; at[0] += 1; mine = []
                while len(mine) < each:
                    u = next((u for u in queue if len(mine) + len(u) <= each and not set(u) & set(mine)), None)
                    if not u: break
                    queue.remove(u); mine += u
            seed = shard * layouts + i % layouts; rng = random.Random(1000 * shard + i)
            fen, moves, side = seats[(97 * shard + i) % len(seats)]
            names = ["off"] + mine; rng.shuffle(names)
            players = {n: M.Player(f"plain/{n.split('=')[0]}.{seed}", int(rate), SimpleNamespace(hash=256, threads=1)) for n in names}
            sums = {n: [0.0, 0.0] for n in names}; full = {n: [0.0, 0.0] for n in names}; pages = {}; count = men(fen, moves)
            for p in players.values(): p.say("ucinewgame")
            for ply in range(side, len(moves), 2):
                if time.monotonic() > end: break
                rng.shuffle(names)
                position = f"position fen {fen} moves {' '.join(moves[:ply])}" if ply else f"position fen {fen}"
                for n in names:
                    nodes, took = players[n].think(position, M.go_line("60+0.6", ply)); sums[n][0] += nodes; sums[n][1] += took
                    if count[ply] >= 22: full[n][0] += nodes; full[n][1] += took
                pages = pages or {n: large(p.p.pid) for n, p in players.items()}
            for p in players.values(): p.p.kill(); p.p.wait()
            with lock: print(json.dumps(dict(shard=shard, seat=i, layout=seed, cpu=cpu, kernels=kernels, large=pages, moves=(ply - side) // 2, sums=sums, full=full)), flush=True)
    except Exception as e:
        failed.append(e)
    finally:
        for p in players.values(): p.p.kill()

T = [threading.Thread(target=board) for _ in range(boards)]
for t in T: t.start()
for t in T: t.join()
if failed: sys.exit(f"price: {failed[0]!r}")
