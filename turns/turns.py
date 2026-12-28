#!/usr/bin/env python3
"""turns.py GAMES SHARD NODES MINUTES BOARDS: every board plays seats of recorded games with `turns` (src/turns.rs), each in a new
process, each in the next build of plain/ (both kinds, all orders). One line of JSON a seat."""
import glob, json, os, subprocess, sys, threading, time
games, shard, nodes, minutes, boards = sys.argv[1], int(sys.argv[2]), sys.argv[3], float(sys.argv[4]), int(sys.argv[5])
end = time.monotonic() + 60 * minutes
builds = sorted((os.path.basename(p) for p in glob.glob("plain/*.*")), key=lambda b: (int(b.split(".")[1]), b))
cpu = next((l.split(":")[1].strip() for l in open("/proc/cpuinfo") if l.startswith("model name")), "?") if os.path.exists("/proc/cpuinfo") else "?"
lock, at, failed = threading.Lock(), [0], []

def board():
    while time.monotonic() < end - 60 and not failed:
        with lock: i = at[0]; at[0] += 1
        b = builds[i % len(builds)]; kind, seed = b.split(".")
        p = subprocess.run([f"plain/{b}", "turns", games, str(89 * shard + i), nodes, str(int(end - time.monotonic()))], capture_output=True, text=True)
        if p.returncode: failed.append(f"{b}: {p.stderr[-600:]}"); return
        with lock: print(json.dumps(dict(shard=shard, seat=i, layout=f"{kind}.{seed}", kind=kind, cpu=cpu, **json.loads(p.stdout))), flush=True)

T = [threading.Thread(target=board) for _ in range(boards)]
for t in T: t.start()
for t in T: t.join()
if failed: sys.exit(f"turns: {failed[0]}")
