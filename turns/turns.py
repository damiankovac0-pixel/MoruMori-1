#!/usr/bin/env python3
"""turns.py GAMES SHARD NODES MINUTES BOARDS: on every board the programs of all forms (turns/build.sh), of one kind and order, think
in turns before each move of one side of a recorded game (src/turns.rs), one at a time on one processor, who comes first by lot.
All walk the same tree, so every stretch of 1,024 nodes is timed once for each. One line of JSON a seat."""
import glob, json, os, random, re, shutil, subprocess, sys, threading, time
FORMS = ["off1", "off2", "off3", "back1", "back2", "back3"]
games, shard, nodes, minutes, boards = sys.argv[1], int(sys.argv[2]), sys.argv[3], float(sys.argv[4]), int(sys.argv[5])
end = time.monotonic() + 60 * minutes
builds = sorted({tuple(os.path.basename(p).split(".")[1:]) for p in glob.glob("plain/off1.*")}, key=lambda b: (int(b[1]), b[0]))
cpus = sorted(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else [None]
try: cpu = re.search(r"^Model name:\s*(.+)$", subprocess.run(["lscpu"], capture_output=True, text=True).stdout, re.M)[1]
except (OSError, TypeError): cpu = "?"
lock, at, failed = threading.Lock(), [0], []

def seat(i, where):
    kind, seed = builds[i % len(builds)]; lot = random.Random(89 * shard + i)
    pin = ["taskset", "-c", str(where)] if where is not None and shutil.which("taskset") else []
    P = {f: subprocess.Popen([*pin, f"plain/{f}.{kind}.{seed}", "turns", games, str(89 * shard + i), nodes], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1) for f in FORMS}
    try:
        (side, plies), = {tuple(map(int, p.stdout.readline().split())) for p in P.values()}
        sums, uncut = {f: [0, 0.0] for f in FORMS}, {f: [0, 0.0] for f in FORMS}; moves = total = cut = 0
        for ply in range(side, plies, 2):
            if time.monotonic() > end: break
            said, took = {}, {}
            for f in lot.sample(FORMS, len(FORMS)):
                P[f].stdin.write(f"{ply}\n"); said[f], ns = P[f].stdout.readline().split("|"); took[f] = list(map(int, ns.split()))
            if len(set(said.values())) > 1: raise ValueError(f"the forms do not search the same tree: {said}")
            for of in zip(*(took[f] for f in FORMS)):
                total += 1; hurt = max(of) > 2 * min(of); cut += hurt  # one of them was put aside: counts for none
                for f, t in zip(FORMS, of):
                    uncut[f][0] += 1024; uncut[f][1] += t / 1e9
                    if not hurt: sums[f][0] += 1024; sums[f][1] += t / 1e9
            moves += 1
        large = {}
        for f, p in P.items(): p.stdin.close(); large[f] = int(p.stdout.readline())
        return dict(shard=shard, seat=i, layout=f"{kind}.{seed}", kind=kind, cpu=cpu, moves=moves, stretches=total, cut=cut, large=large, sums=sums, uncut=uncut)
    finally:
        for p in P.values(): p.kill(); p.wait()

def board(where):
    while time.monotonic() < end - 60 and not failed:
        with lock: i = at[0]; at[0] += 1
        try: row = json.dumps(seat(i, where))
        except Exception as e: failed.append(f"seat {i}: {e!r}"); return
        with lock: print(row, flush=True)

T = [threading.Thread(target=board, args=(cpus[k % len(cpus)],)) for k in range(boards)]
for t in T: t.start()
for t in T: t.join()
if failed: sys.exit(f"turns: {failed[0]}")
