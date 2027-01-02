#!/usr/bin/env python3
"""Counts on a search of mixed parts. mix.py ENGINE JOB, where JOB is
same   digests of whole games and long searches, to be compared between commits
mix    games under random mixtures in a build that checks itself
cost   nodes of the bench to a fixed depth under random mixtures
facts  how the facts that the parts hand to each other are spread
"""
import concurrent.futures, hashlib, itertools, math, os, random, re, subprocess, sys, threading, time

ENGINE, JOB = sys.argv[1], sys.argv[2]
HERE = os.path.dirname(os.path.abspath(__file__))
BOOK = [l.strip() for l in open(os.path.join(HERE, '../books/MoruMori-v5.epd')) if l.strip()]
PARTS = 'x_null x_reverse x_probcut x_node x_test x_count x_hope x_loss x_effort x_look x_hist x_corr x_quiesce x_root'.split()
CORES = os.cpu_count() or 4
START = time.time()


def say(*a):
    print('MIX', *a, flush=True)


class Engine:
    def __init__(self, options, env=None, patience=120):
        self.p = subprocess.Popen([ENGINE], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, bufsize=1,
                                  env={**os.environ, **(env or {})})
        self.patience, self.late, self.tail = patience, False, []
        threading.Thread(target=self.errors, daemon=True).start()
        for name, value in options.items():
            self.write(f'setoption name {name} value {value}')

    def errors(self):
        for l in self.p.stderr:
            self.tail = (self.tail + [l.strip()])[-6:]

    def write(self, line):
        self.p.stdin.write(line + '\n')

    def go(self, board, moves, what):
        """The lines of an answer, or None where the program ended or never came back."""
        self.write('position fen ' + board + (' moves ' + ' '.join(moves) if moves else ''))
        self.write('go ' + what)
        watch = threading.Timer(self.patience, self.kill)
        watch.start()
        lines = []
        try:
            for l in self.p.stdout:
                lines.append(l.strip())
                if l.startswith('bestmove'):
                    return lines
            return None
        finally:
            watch.cancel()

    def kill(self):
        self.late = True
        self.p.kill()

    def end(self):
        try:
            self.write('quit')
            return self.p.wait(20)
        except Exception:
            self.p.kill()
            return 'no end'


def many(f, work):
    with concurrent.futures.ThreadPoolExecutor(CORES) as pool:
        return list(pool.map(f, work))


def opening(r):
    words = r.choice(BOOK).split()
    return ' '.join(words[:4] + ['0', '1'])


def bits(on):
    return ''.join('1' if p in on else '0' for p in PARTS)


def facts(lines):
    last = [l for l in lines if l.startswith('info depth') and ' seldepth ' in l]
    if not last:
        return 0, 0, 0, None
    w = last[-1].split()
    get = lambda k: int(w[w.index(k) + 1])
    return get('depth'), get('seldepth'), get('nodes'), (w[w.index('score') + 1], int(w[w.index('score') + 2]))


def bare(lines):
    """What a search said, without its times."""
    return '\n'.join(re.sub(r' (nps|time) \d+', '', l) for l in lines if not l.startswith('info string'))


# ----- same -----
def same():
    def digest(job):
        name, on, env, what, more, seed, plies = job
        r = random.Random(seed)
        h = hashlib.sha256()
        e = Engine({'Hash': 16, **({p: 1 for p in PARTS} if on else {}), **more}, env)
        board, moves, n = opening(r), [], 0
        for _ in range(plies):
            lines = e.go(board, moves, what)
            if lines is None:
                h.update(b'GONE')
                break
            h.update(bare(lines).encode())
            n += facts(lines)[2]
            best = lines[-1].split()[1]
            if best in ('0000', '(none)'):
                break
            moves.append(best)
        e.end()
        return name, h.hexdigest(), n, len(moves)
    kinds = {
        'nodes': ({}, 'nodes 20000', {}, 60, 200),
        'helper': ({'RC_AID': '1'}, 'nodes 20000', {}, 40, 200),
        'clock': ({}, 'wtime 3000 btime 3000 winc 30 binc 30', {'NodeTime': 600}, 32, 240),
        'ends': ({}, 'wtime 1500 btime 1500 movestogo 20', {'NodeTime': 400}, 16, 240),
        'lines': ({}, 'depth 9', {'MultiPV': 3}, 16, 60),
        'long': ({}, 'nodes 2500000', {'Hash': 64}, 32, 1),
    }
    crossing = PARTS[0] in open(os.path.join(HERE, '../src/params.rs')).read()
    work = []
    for on in ((0, 1) if crossing else (0,)):
        for name, (env, what, more, games, plies) in kinds.items():
            work += [(f'{name} {"all one" if on else "all null"}', on, env, what, more, seed, plies) for seed in range(games)]
    found = many(digest, work)
    for name, group in itertools.groupby(found, key=lambda x: x[0]):
        group = list(group)
        whole = hashlib.sha256(''.join(g[1] for g in group).encode()).hexdigest()[:16]
        say('same', name, whole, 'runs', len(group), 'nodes', sum(g[2] for g in group), 'moves', sum(g[3] for g in group))


# ----- mix -----
def mix(seconds):
    def game(seed):
        if time.time() - START > seconds:
            return None
        r = random.Random(seed)
        on = {p for p in PARTS if r.random() < 0.5}
        threads = r.choice((1, 1, 3, 4))
        e = Engine({'Hash': r.choice((1, 16)), 'Threads': threads, **{p: 1 for p in on}}, patience=90)
        kind = r.choice(('nodes 8000', 'nodes 30000', 'depth 9', 'clock'))
        what = kind if kind != 'clock' else 'wtime 20000 btime 20000 winc 200 binc 200'
        if kind == 'clock':
            e.write('setoption name NodeTime value 40')
        board, moves = opening(r), []
        bad, far, worst, claims = [], 0, '', []
        searches = 0
        for _ in range(260):
            began = time.time()
            lines = e.go(board, moves, what)
            if lines is None:
                bad.append(('LATE' if e.late else 'GONE', bits(on), kind, threads, board, ' '.join(moves), ' | '.join(e.tail)))
                break
            searches += 1
            if any('llegal' in l for l in lines):
                bad.append(('ILLEGAL', bits(on), kind, threads, board, ' '.join(moves), lines[0]))
                break
            depth, deep, nodes, score = facts(lines)
            if depth >= 6 and deep / depth > far:
                far, worst = deep / depth, f'{deep}/{depth} {nodes} {board} {len(moves)}'
            best = lines[-1].split()[1]
            if score and score[0] == 'mate' and 0 < score[1] <= 5 and len(claims) < 3:
                claims.append((score[1], board, list(moves)))
            if best in ('0000', '(none)'):
                break
            moves.append(best)
        if e.end() != 0 and not bad:
            bad.append(('END', bits(on), kind, threads, board, ' '.join(moves), ' | '.join(e.tail)))
        # A mate told is looked for by today's search.
        proved = 0
        if claims:
            judge = Engine({'Hash': 32}, patience=90)
            for n, board, before in claims:
                judge.write('ucinewgame')
                lines = judge.go(board, before, f'mate {n} nodes 1500000')
                score = facts(lines)[3] if lines else None
                if score and score[0] == 'mate' and 0 < score[1] <= n:
                    proved += 1
                else:
                    bad.append(('MATE?', bits(on), kind, threads, board, ' '.join(before), f'mate {n}, the judge: {score}'))
            judge.end()
        return bits(on), searches, bad, far, worst, len(claims), proved
    found = [f for f in many(game, range(1, 4000)) if f]
    say('mix games', len(found), 'searches', sum(f[1] for f in found), 'mates told', sum(f[5] for f in found), 'proved', sum(f[6] for f in found))
    for f in found:
        for b in f[2]:
            say('mix BAD', *b)
    found.sort(key=lambda f: -f[3])
    for f in found[:12]:
        say('mix deepest', f[0], f'{f[3]:.2f}', f[4])
    for i, p in enumerate(PARTS):
        sides = [[f[3] for f in found if f[0][i] == b] for b in '01']
        say('mix depth of the deepest line over the iteration', p, *(f'{b}: mean {sum(s) / max(1, len(s)):.3f} most {max(s, default=0):.2f} of {len(s)}' for b, s in zip('01', sides)))


# ----- cost and facts -----
def bench(on, depth):
    text = ''.join(f'setoption name {p} value 1\n' for p in PARTS if p in on) + f'bench {depth}\nquit\n'
    try:
        r = subprocess.run([ENGINE], input=text, capture_output=True, text=True, timeout=200)
    except subprocess.TimeoutExpired:
        return None
    rows = re.findall(r'^\s*(\d+) nodes\s+-?\d+ cp', r.stdout, re.M)
    return ([int(x) for x in rows], [l for l in r.stdout.splitlines() if ' rc ' in l]) if len(rows) == 24 and r.returncode == 0 else None


def cost(seconds, depth):
    r = random.Random(1)
    work = [frozenset(), frozenset(PARTS)] + [frozenset([p]) for p in PARTS] + [frozenset(PARTS) - {p} for p in PARTS]
    work += [frozenset(p for p in PARTS if r.random() < 0.5) for _ in range(1500)]

    def row(on):
        return None if time.time() - START > seconds else (on, bench(on, depth))
    for got in many(row, work):
        if got:
            say('cost', bits(got[0]), *(got[1][0] if got[1] else ['BAD']))


def facts_job(depth):
    work = [frozenset(), frozenset(PARTS)] + [frozenset([p]) for p in PARTS] + [frozenset(PARTS) - {p} for p in PARTS]
    for on, got in zip(work, many(lambda on: bench(on, depth), work)):
        for l in got[1] if got else ['BAD']:
            say('facts', bits(on), l)


if JOB == 'same':
    same()
elif JOB == 'mix':
    mix(1080)
elif JOB == 'cost':
    cost(1080, 13)
    facts_job(13)
say('done', JOB, int(time.time() - START), 's')
