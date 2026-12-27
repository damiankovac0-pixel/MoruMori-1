"""wprice.py OUT SHARD MINUTES ORDERS: what each build costs a node on Windows, with ordinary pages (S) and, in every second seat, with large ones too (L).
A seat = 26 moves in a row of a recorded game. Every build sits there with a process and a table of its own; before every move all think in a
drawn order, NODES each, alone on their processor; two lanes at once, each on a core of its own. The first two moves are not counted. The cost is
the process's own cycles (QueryProcessCycleTime), read before and after the search. S comes from a worker that gave up its right to lock pages; L
from one that has it (right.ps1). Where the machine gives no large pages, the seats are S alone.
(Not on Windows, for a trial of the program itself: processor time instead of cycles, and no large pages.)"""
import ctypes as C, json, os, random, shutil, subprocess, sys, threading, time
from pathlib import Path
HERE, WIN = Path(__file__).resolve().parent, os.name == "nt"
HASH, NODES, MOVES = 256, int(os.environ.get("NODES", 500000)), int(os.environ.get("MOVES", 26))
if WIN: K = C.WinDLL("kernel32", use_last_error=True); K.GetCurrentProcess.restype = C.c_void_p

def drop_right():
    from ctypes import wintypes as W
    A = C.WinDLL("advapi32", use_last_error=True)
    A.OpenProcessToken.argtypes = [C.c_void_p, W.DWORD, C.POINTER(C.c_void_p)]; A.LookupPrivilegeValueW.argtypes = [W.LPCWSTR, W.LPCWSTR, C.c_void_p]
    A.AdjustTokenPrivileges.argtypes = [C.c_void_p, W.BOOL, C.c_void_p, W.DWORD, C.c_void_p, C.c_void_p]
    token, wanted = C.c_void_p(), (W.DWORD * 4)(1, 0, 0, 4)    # SE_PRIVILEGE_REMOVED, for this process and its children
    assert A.OpenProcessToken(K.GetCurrentProcess(), 0x28, C.byref(token)); assert A.LookupPrivilegeValueW(None, "SeLockMemoryPrivilege", C.byref(wanted, 4))
    assert A.AdjustTokenPrivileges(token, False, wanted, 0, None, None)

def chip():
    if not WIN: return "trial"
    import winreg
    with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0") as k: return winreg.QueryValueEx(k, "ProcessorNameString")[0].strip()

class Engine:
    def __init__(self, name, order):
        self.name, self.large = name, 0    # A fresh copy of the file: where the system lays a file in memory is luck that stays with it.
        self.own = Path(f"run-{os.getpid()}-{random.randrange(10**9)}.exe").resolve(); shutil.copyfile(HERE / f"exe/{name}.{order}.exe", self.own); os.chmod(self.own, 0o755)
        self.p = subprocess.Popen([str(self.own)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1, **({"creationflags": 0x80} if WIN else {}))
        self.say(f"setoption name Hash value {HASH}\nucinewgame\nisready"); self.until("readyok")
    def say(self, text): self.p.stdin.write(text + "\n"); self.p.stdin.flush()
    def until(self, word):
        last = ""
        for l in self.p.stdout:
            if "MB in large pages" in l: self.large = int(l.split()[2])
            if l.startswith("info") and " nodes " in l: last = l
            if l.startswith(word): return last, l
        raise SystemExit(f"{self.name} ended before it said {word}")
    def cycles(self):
        if not WIN: f = open(f"/proc/{self.p.pid}/schedstat").read().split(); return int(f[0])
        c = C.c_uint64(); assert K.QueryProcessCycleTime(C.c_void_p(int(self.p._handle)), C.byref(c)), C.get_last_error(); return c.value
    def think(self, position):
        self.say(position + "\nisready"); self.until("readyok"); a, t = self.cycles(), time.perf_counter()
        self.say(f"go nodes {NODES}"); info, best = self.until("bestmove"); t = time.perf_counter() - t; self.say("isready"); self.until("readyok"); b = self.cycles()
        w = info.split(); return [round((b - a) / NODES, 2), round(1e9 * t / NODES, 2), f"{w[w.index('nodes') + 1]} {w[w.index('score') + 2]} {best.split()[1]}"]
    def close(self):
        self.p.kill(); self.p.wait()
        for _ in range(50):
            try: self.own.unlink(); break
            except PermissionError: time.sleep(.1)

def worker(kind, mask):
    """Engines on one processor and with one kind of pages, by a line of JSON a time: [name, order] starts one, [name, position] lets it think, [] ends all."""
    if WIN:
        if kind == "S": drop_right()
        assert K.SetProcessAffinityMask(C.c_void_p(K.GetCurrentProcess()), C.c_size_t(int(mask))), C.get_last_error()
    E = {}
    for l in sys.stdin:
        q = json.loads(l)
        if not q: [e.close() for e in E.values()]; E = {}; r = 0
        elif isinstance(q[1], int): e = E[q[0]] = Engine(*q); r = e.large
        else: r = E[q[0]].think(q[1])
        print(json.dumps(r), flush=True)

def lane(number, end, shard, orders, names, log, lock):
    W = {k: subprocess.Popen([sys.executable, __file__, "worker", k, str((2, 8)[number])], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) for k in "SL"}
    def ask(k, *q):
        W[k].stdin.write(json.dumps(q) + "\n"); W[k].stdin.flush(); a = W[k].stdout.readline()
        if not a: raise SystemExit(f"worker {k} ended at {q[:1]}")
        return json.loads(a)
    games = [l.strip().split(" moves ") for l in open(HERE / "speed_games.txt") if l[0] != "#"]; seat = 0; rng = random.Random(100 * shard + number); refused = 0
    while time.time() < end - 40:
        seat += 1; order = rng.randrange(orders); both = seat % 2 == 1 and refused < 3; o = [(n, k) for n in names for k in ("SL" if both else "S")]; rng.shuffle(o)
        large = {f"{n}/{k}": ask(k, n, order) for n, k in o}
        if both and min(v for n, v in large.items() if n[-1] == "L") < 300:
            refused += 1; [ask(k) for k in "SL"]; print(f"lane {number}: no large pages ({large})", flush=True); continue
        fen, moves = rng.choice(games); moves = moves.split(); first = rng.randrange(max(1, len(moves) - 2 * MOVES)); rows = []
        for i, ply in enumerate(range(first, min(first + 2 * MOVES, len(moves)), 2)):
            if time.time() > end: break
            rng.shuffle(o); at = f"position fen {fen}" + (f" moves {' '.join(moves[:ply])}" if ply else ""); r = {f"{n}/{k}": ask(k, n, at) for n, k in o}
            if i > 1: rows.append(r)
        [ask(k) for k in "SL"]
        with lock:
            log.write(json.dumps(dict(shard=shard, lane=number, seat=seat, order=order, cpu=chip(), large=large, rows=rows)) + "\n"); log.flush()
            print(f"lane {number} seat {seat}: {len(rows)} moves, " + ", ".join(f"{n} {sum(r[n][0] for r in rows) / max(1, len(rows)):.0f}" for n in sorted(large)), flush=True)
    for p in W.values(): p.stdin.close(); p.wait()

if __name__ == "__main__":
    if sys.argv[1] == "worker": worker(*sys.argv[2:])
    else:
        out, shard, minutes, orders = sys.argv[1], int(sys.argv[2]), float(sys.argv[3]), int(sys.argv[4]); end, lock, failed = time.time() + 60 * minutes, threading.Lock(), []
        names = [l.split()[0] for l in open(HERE / "sets.txt") if l[0] != "#"]; print(chip(), names, flush=True)
        def go(i):
            try: lane(i, end, shard, orders, names, log, lock)
            except BaseException as e: failed.append(repr(e))
        with open(out, "w") as log:
            T = [threading.Thread(target=go, args=(i,)) for i in (0, 1)]; [t.start() for t in T]; [t.join() for t in T]
        sys.exit("; ".join(failed) or 0)
