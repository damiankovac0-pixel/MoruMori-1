#!/usr/bin/env python3
"""Which decisions threw a right root move away: faults.py NAME=FILE[,FILE...] [NAME=..] [-x WHY]   (-x: examples)"""
import sys, glob, random
from collections import defaultdict
random.seed(1)
args = sys.argv[1:]; show = args[args.index('-x') + 1] if '-x' in args else None
for a in (x for x in args if '=' in x):
    name, files = a.split('='); P, W, F = [], [], []
    for g in files.split(','):
        for fn in sorted(glob.glob(g)):
            for l in open(fn):
                t = l.rstrip('\n').split('\t')
                {'P': P, 'W': W, 'F': F}.get(t[0], []).append(t)
    ids = sorted({t[1] for t in P}); by = defaultdict(list)
    for t in P: by[t[1]].append(max(0, min(300, int(t[8]))))
    def mean(rows, n=2000):
        s = [(sum(rows[i]), len(rows[i])) for i in ids]; val = sum(x for x, _ in s) / sum(y for _, y in s)
        o = sorted(sum(x for x, _ in c) / sum(y for _, y in c) for c in (random.choices(s, k=len(s)) for _ in range(n)))
        return f'{val:.2f} [{o[n // 40]:.2f}, {o[-n // 40]:.2f}]'
    print(f'== {name}: {len(P)} roots of {len(ids)} games')
    print(f'   lost to the judge, cp a root: {mean(by)}; roots that lose 8 cp and more, %: {mean({i: [100 * (x >= 8) for x in v] for i, v in by.items()})}')
    cured = sum(int(t[4]) > 0 for t in W); sham = sum(int(t[5]) > 0 for t in W)
    print(f'   followed {len(W)}; cured by all decisions on the line {cured}, by as many of the same kind elsewhere {sham}')
    ends = defaultdict(int)
    for t in W:
        for e in t[7].split(' | ')[-1].split('> '): ends[e.split(' <')[0]] += 1
    print('   last ends:', ', '.join(f'{k} {v}' for k, v in sorted(ends.items(), key=lambda x: -x[1])[:16]))
    print(f"   {'reason':12} {'band':6} {'on a line':>9} {'cures alone':>12} {'elsewhere':>10} {'net':>5} {'+/-':>5} {'needed':>7} {'cp':>7}")
    cells = defaultdict(list)
    for t in F:
        # F id phase gap alone sham needed kind why ply left extra move fen trail
        left = int(t[10]) / 1024; b = next(b for b, hi in (('0', .5), ('1-2', 2.5), ('3-5', 5.5), ('6-9', 9.5), ('10-14', 14.5), ('15+', 99)) if left < hi)
        cells[t[8], 'all'].append(t); cells[t[8], b].append(t)
    order = sorted({k for k, _ in cells}, key=lambda k: -sum((int(t[4]) - (t[5] == '1')) for t in cells[k, 'all']))
    for why in order:
        for b in ('all', '0', '1-2', '3-5', '6-9', '10-14', '15+'):
            x = [t for t in cells.get((why, b), []) if t[5] != '-']
            if not x or b != 'all' and len(x) < 8: continue
            d = [int(t[4]) - int(t[5]) for t in x]; se = 1.96 * sum(v * v for v in d) ** .5
            cp = sum(min(300, int(t[3])) * (int(t[4]) - int(t[5])) for t in x) / max(1, len(P))
            print(f"   {why if b == 'all' else '':12} {b:6} {len(x):9d} {sum(int(t[4]) for t in x):12d} {sum(int(t[5]) for t in x):10d} {sum(d):5d} {se:5.1f} {sum(t[6] == '1' for t in x):7d} {cp:7.3f}")
    if show:
        x = sorted((t for t in F if t[8] == show and t[4] == '1' and t[5] == '0'), key=lambda t: (t[6] != '1', -int(t[3])))
        for t in x[:8]: print(f'   {show}: game {t[1]} move {t[2]}, {t[3]} cp, needed {t[6]}, {t[7]}, ply {t[9]}, left {int(t[10]) / 1024:.1f}, {t[11]} {t[12]} in {t[13]}\n       line{t[14]}')
