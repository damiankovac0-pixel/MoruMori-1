#!/usr/bin/env python3
"""How often is a decision wrong? The judge looks at those the tracer drew by lot.
wrong.py judge ENGINE NODES FILE OUT        ask the judge about the lines L of FILE
wrong.py read NAME=FILE[,FILE...] [NAME=..]   the table by reason and plies left"""
import sys, re, glob, random, subprocess
from collections import defaultdict
HIGH = 'HashHigh Reverse Null ProbCut Multi High1 High2 QsPat'.split(); LOW = 'HashLow Razor Low1'.split()
if sys.argv[1] == 'judge':
    eng, nodes, src, out = sys.argv[2:6]
    p = subprocess.Popen([eng], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
    w = lambda s: p.stdin.write(s + '\n'); w('setoption name Hash value 16'); f = open(out, 'w')
    for l in open(src):
        t = l.rstrip('\n').split('\t')
        if t[0] != 'L' or t[1] in ('QsHash', 'Rest'): continue
        _, why, deep, count, left, given, bar, mv, fen = t
        w('ucinewgame'); w('position fen ' + fen); w(f'go nodes {nodes}' + ('' if mv == '-' else ' searchmoves ' + mv)); v = None
        while True:
            x = p.stdout.readline()
            if not x: sys.exit('the judge is gone')
            m = re.search(r'score (cp|mate) (-?\d+)( \w*bound)?', x)
            if m and not m[3]: v = int(m[2]) if m[1] == 'cp' else (32000 if int(m[2]) > 0 else -32000)
            if x.startswith('bestmove'): break
        if v is None: continue
        over = int(bar) - v if why in HIGH else v - int(bar)
        print('X', why, deep, count, over, left, given, bar, mv, fen, sep='\t', file=f, flush=True)
    w('quit'); sys.exit()
random.seed(1)
BANDS = [('qs', 0, 0), ('1-2', 1, 2), ('3-5', 3, 5), ('6-9', 6, 9), ('10-14', 10, 14), ('15+', 15, 99)]
runs = []
for a in sys.argv[2:]:
    name, files = a.split('='); cells = defaultdict(list)
    for g in files.split(','):
        for k, fn in enumerate(sorted(glob.glob(g))):
            rows = [l.rstrip('\n').split('\t') for l in open(fn)]; n = defaultdict(int)
            for t in rows: n[t[1], t[2]] += 1
            for t in rows:
                b = next(b for b, lo, hi in BANDS if lo <= int(t[2]) <= hi)
                cells[t[1], b].append((int(t[3]) / n[t[1], t[2]], int(t[4])))
    runs.append((name, cells))
def share(x, f):
    s = sum(w for w, _ in x); return sum(w * f(v) for w, v in x) / s
for title, f, form in (('wrong, % (+/- 95%, number asked)', lambda v: 100 * (v > 0), '{:5.1f}'), ('wrong by 30 cp and more, %', lambda v: 100 * (v >= 30), '{:5.1f}'), ('mean loss, cp (0 where right, 200 at most)', lambda v: min(200, max(0, v)), '{:5.1f}')):
    print(title); print(f"{'':12}|" + '|'.join(b.center(18 * len(runs)) for b, _, _ in BANDS))
    for why in dict.fromkeys(k for _, c in runs for k, _ in c):
        line = []
        for b, _, _ in BANDS:
            for _, c in runs:
                x = c.get((why, b), [])
                if len(x) < 8: line.append(' ' * 17 + '.'); continue
                v = share(x, f); n = sum(w for w, _ in x) ** 2 / sum(w * w for w, _ in x)
                e = 1.96 * (share(x, lambda y: (f(y) - v) ** 2) / n) ** .5
                line.append((form + '+-{:4.1f} ({:4d})').format(v, e, len(x)))
        print(f'{why:12}|' + '|'.join(' '.join(line[i:i + len(runs)]) for i in range(0, len(line), len(runs))))
