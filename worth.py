"""The same searches with large pages and without any (prctl PR_SET_THP_DISABLE, for the engine alone), in turns: nodes a second."""
import ctypes, statistics, subprocess, sys
libc = ctypes.CDLL(None)
def run(large, hash_):
    p = subprocess.Popen([sys.argv[1]], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1, preexec_fn=None if large else lambda: libc.prctl(41, 1, 0, 0, 0))
    p.stdin.write(f"setoption name Hash value {hash_}\nposition startpos moves e2e4 e7e5 g1f3 b8c6 f1b5 a7a6\ngo nodes 3000000\n"); nps = 0
    for l in p.stdout:
        w = l.split()
        if "nps" in w: nps = int(w[w.index("nps") + 1])
        if w and w[0] == "bestmove": break
    size = sum(int(l.split()[1]) for l in open(f"/proc/{p.pid}/smaps_rollup") if l.startswith("AnonHuge")) // 1024
    p.stdin.write("quit\n"); p.wait(); return nps, size
for hash_ in (16, 256):
    r = [(run(True, hash_), run(False, hash_)) for _ in range(6)]
    q = [100 * (a[0] / b[0] - 1) for a, b in r]
    print(f"Hash {hash_}: {statistics.mean(a[0] for a, _ in r):.0f} nodes a second with {r[0][0][1]} MB of large pages, {statistics.mean(b[0] for _, b in r):.0f} with {r[0][1][1]}: {statistics.mean(q):+.1f}% (each pair {' '.join(f'{x:+.1f}' for x in q)}); large MB at each start: {' '.join(str(a[1]) for a, _ in r)}", flush=True)
