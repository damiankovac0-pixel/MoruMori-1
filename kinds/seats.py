#!/usr/bin/env python3
"""seats.py DIR GAMES NODES MODE HASH MINUTES BOARDS [FIRST] [STEP]: for each side of a recorded game the programs of DIR think in turns before every move, one at a
time, who comes first by lot. One line of JSON a seat. All programs count in the thread that searches; on Linux a seat keeps to one processor."""
import json, os, random, re, shutil, subprocess, sys, threading, time
DIR, GAMES, NODES, MODES, HASH = sys.argv[1:6]; minutes, boards = float(sys.argv[6]), int(sys.argv[7]); first = int(sys.argv[8]) if len(sys.argv) > 8 else 0; step = int(sys.argv[9]) if len(sys.argv) > 9 else 89
ORDERS = sorted(d for d in os.listdir(DIR) if os.path.isdir(f"{DIR}/{d}")) or ["."]; FORMS = sorted(f for f in os.listdir(f"{DIR}/{ORDERS[0]}") if not f.startswith(".")); end = time.monotonic() + 60 * minutes
cpus = sorted(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else [None]
try: cpu = re.search(r"^Model name:\s*(.+)$", subprocess.run(["lscpu"], capture_output=True, text=True).stdout, re.M)[1]
except (OSError, TypeError): cpu = "?"
lock, at, failed = threading.Lock(), [0], []
def seat(i, where):
    lot = random.Random(i); game = first + step * i; mode = MODES[i % len(MODES)]; order = ORDERS[i // len(MODES) % len(ORDERS)]
    pin = ["taskset", "-c", str(where)] if where is not None and shutil.which("taskset") else []
    P = {f: subprocess.Popen([*pin, f"{DIR}/{order}/{f}", "kinds", GAMES, str(game), NODES, mode, HASH, "lines"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1) for f in FORMS}
    try:
        (side, plies), = {tuple(map(int, p.stdout.readline().split())) for p in P.values()}
        for ply in range(side, plies, 2):
            if time.monotonic() > end: break
            for f in lot.sample(FORMS, len(FORMS)): P[f].stdin.write(f"{ply}\n"); P[f].stdin.flush(); P[f].stdout.readline()
        rows = {}
        for f, p in P.items(): p.stdin.close(); rows[f] = json.loads(p.stdout.readline())
        return dict(seat=i, order=order, game=game, cpu=cpu, mode=int(mode), forms=rows)
    finally:
        for p in P.values(): p.kill(); p.wait()
def board(where):
    while time.monotonic() < end - 20 and not failed:
        with lock: i = at[0]; at[0] += 1
        try: row = json.dumps(seat(i, where))
        except Exception as e: failed.append(f"seat {i}: {e!r}"); return
        with lock: print(row, flush=True)
T = [threading.Thread(target=board, args=(cpus[k % len(cpus)],)) for k in range(boards)]
for t in T: t.start()
for t in T: t.join()
if failed: sys.exit(f"seats: {failed[0]}")
