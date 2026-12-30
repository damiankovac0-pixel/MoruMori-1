#!/usr/bin/env python3
"""Is a rule too bold or too careful? The price of its nearest decisions beside the price of a ply.
margin.py judge ENGINE NODES FILE OUT       ask the judge wherever the two ways of a line M disagree
margin.py read [-c CAP] NAME=FILE[,FILE..] [NAME=..]   the tables
Loss: how far the judge's score lies on the other side of the bar, for the way that is wrong (CAP at most, 50). Both ways
were searched in the same place of the same search, so what they agree on costs nothing and needs no judge.
First table: centipawns lost for 1,000 nodes saved, all rules together, by the depth of the node: the price that this search
pays. What a fault at that depth means for the root is unknown, but the same for all rules there.
Second table, RATIO: what a rule's nearest decisions lose over what the search pays for as many nodes by that law,
plies by plies, nodes added up. SHARE: the nodes that one window of the rule (12 cp, one move, 1,000 of history, 40 of exchange)
decides over, in % of all; ELO: what the bound moved by a window to the bolder side should bring, share * (1 - ratio) * 0.94. Above 1: too bold, the constant should go to the careful side; below 1: too careful."""
import sys, re, glob, math, random, subprocess
from collections import defaultdict
if sys.argv[1] == 'judge':
    eng, nodes, src, out = sys.argv[2:6]
    p = subprocess.Popen([eng], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
    w = lambda s: p.stdin.write(s + '\n'); w('setoption name Hash value 16'); f = open(out, 'w')
    for l in open(src):
        t = l.rstrip('\n').split('\t')
        if t[0] != 'M': continue
        _, weight, why, left, spare, bar, mv, fen, a, an, b, bn = t; loss = 0
        if a != b:
            w('ucinewgame'); w('position fen ' + fen); w(f'go nodes {nodes}' + ('' if mv == '-' else ' searchmoves ' + mv)); v = None
            while True:
                x = p.stdout.readline()
                if not x: sys.exit('the judge is gone')
                m = re.search(r'score (cp|mate) (-?\d+)( \w*bound)?', x)
                if m and not m[3]: v = int(m[2]) if m[1] == 'cp' else (32000 if int(m[2]) > 0 else -32000)
                if x.startswith('bestmove'): break
            if v is None: continue
            # The first way says "above the bar" (a) or not: what it loses against the other.
            loss = max(-200, min(200, (int(bar) - v) * (1 if a == '1' else -1)))
        print('D', weight, why, left, spare, loss, int(bn) - int(an), int(a != b), mv, fen, sep='\t', file=f, flush=True)
    w('quit'); sys.exit()
random.seed(1); args = sys.argv[2:]; CAP = 50
if args[0] == '-c': CAP = int(args[1]); args = args[2:]
BANDS = [(1, 1), (2, 2), (3, 3), (4, 5), (6, 7), (8, 9), (10, 12), (13, 16)]
def add(blocks):
    s = defaultdict(lambda: [0.0, 0.0])
    for x in blocks:
        for k, (l, n) in x.items(): c = s[k]; c[0] += l; c[1] += n
    return s
def law(all_, var):
    """The price falls with the plies left by the same factor each ply, as the nodes of a search grow: A * exp(-k * plies)."""
    best = (0, 0, 0)
    for k in range(10, 121, 2):
        x = [n * math.exp(-k / 100 * mid) for (_, n), mid in zip(all_, MID)]; q = sum(v * v / u for v, u in zip(x, var))
        A = sum(l * v / u for (l, _), v, u in zip(all_, x, var)) / q; gain = A * abs(A) * q
        if gain > best[0]: best = (gain, A, k / 100)
    return best[1:]
def figures(s, var):
    all_ = [[sum(v[i] for (w, side, b), v in s.items() if b == j and side in ('in', 'out')) for i in (0, 1)] for j in range(len(BANDS))]
    A, k = law(all_, var); price = [A * math.exp(-k * mid) for mid in MID]; out = {('price', j): 1000 * l / max(1, n) for j, (l, n) in enumerate(all_)}
    out.update({('law', j): 1000 * p for j, p in enumerate(price)}); out['law'] = k
    if A <= 0: return out
    for why, side in {k[:2] for k in s}:
        for name in (side, 'both') if side == 'in' or (why, 'in') not in {k[:2] for k in s} else (side,):
            got = [(s[why, x, j], j) for j in range(len(BANDS)) for x in (('in', 'out') if name == 'both' else (side,)) if (why, x, j) in s]
            n = sum(v[1] for v, j in got); out['n', why, name] = n; out[why, name] = sum(v[0] / price[j] for v, j in got) / n if n > 0 else float('nan')
    return out
WIDTH = {'Reverse': 12, 'Null': 12, 'Futility': 12, 'Small': 12, 'Count': 1, 'History': 1000, 'Exchange': 40, 'BadCapture': 40, 'Late': 1, 'NullPly': 1, 'ProbPly': 1}
MID = [(lo + min(hi, 14)) / 2 for lo, hi in BANDS]
for a in args:
    name, files = a.split('='); blocks = []; searched = 0; tally = defaultdict(lambda: [0, 0, 0])
    for g in files.split(','):
        for fn in sorted(glob.glob(g)):
            # Only the first half of each search is asked.
            searched += sum(int(l.split('\t')[1]) for l in open(fn[:-1] + 'txt') if l[:2] == 'N\t') / 2
            for i, l in enumerate(open(fn)):
                _, w, why, left, spare, loss, n, d, mv, fen = l.rstrip('\n').split('\t')
                # Rows that stand together are of the same few searches: they are drawn again as a whole.
                if i % 1000 == 0: x = defaultdict(lambda: [0.0, 0.0]); blocks.append(x)
                deep = max(1, (int(left.split(':')[0]) + 512) // 1024); b = next((j for j, (lo, hi) in enumerate(BANDS) if lo <= deep <= hi), None)
                if b is None: continue
                step = int(spare) // WIDTH[why]; side = {0: 'in', -1: 'out'}.get(step, step); loss = max(-CAP, min(CAP, int(loss))); w = float(w)
                c = x[why, side, b]; c[0] += w * loss; c[1] += w * int(n); t = tally[why, side]; t[0] += 1; t[1] += int(d); t[2] += loss > 0
    var = [1.0] * len(BANDS)
    for j in range(len(BANDS)):
        l = [sum(v[0] for (w, side, b), v in x.items() if b == j and side in ('in', 'out')) for x in blocks]; m = sum(l) / len(l); var[j] = max(1e-9, sum((y - m) ** 2 for y in l))
    point = figures(add(blocks), var); draws = [figures(add(random.choices(blocks, k=len(blocks))), var) for _ in range(300)]
    def show(k):
        o = sorted(x for x in (d.get(k, float('nan')) for d in draws) if not math.isnan(x))
        return '{:8.2f} [{:7.2f},{:7.2f}]'.format(point[k], o[int(.025 * len(o))], o[int(.975 * len(o))]) if o and k in point else '.'.rjust(26)
    def elo(why):
        sides = 2 if ('n', why, 'both') in point and (why, 'in') in point and (why, 'out') in point else 1; k = 'n', why, 'both'
        if k not in point: return ''
        f = lambda d: 94 * d[k] / sides / searched * (1 - d[why, 'both'])
        o = sorted(f(d) for d in draws if k in d and not math.isnan(d[why, 'both']))
        return '                {:6.2f} {:7.2f} [{:6.2f},{:6.2f}]'.format(100 * point[k] / sides / searched, f(point), o[int(.025 * len(o))], o[int(.975 * len(o))]) if o else ''
    print(f'== {name}: {sum(t[0] for t in tally.values())} decisions, {sum(t[1] for t in tally.values())} where the two ways disagree, losses capped at {CAP}')
    print('plies of the node: price, centipawns for 1,000 nodes; and by the law through all of them (a ply more: 1/%.2f)' % math.exp(point['law']))
    for j, (lo, hi) in enumerate(BANDS): print(f'  {lo:2}-{hi:2}: {show(("price", j))}  {point["law", j]:8.2f}')
    print(f"{'RATIO':11}{'gives up'.center(26)}{'does not, by little'.center(26)}{'both'.center(26)}  disagree, giving up wrong in %   SHARE      ELO")
    for why in sorted({k[0] for k in tally}):
        n, bad = sum(tally[why, s][1] for s in ('in', 'out')), sum(tally[why, s][2] for s in ('in', 'out'))
        print(f"{why:11}{show((why, 'in'))}{show((why, 'out'))}{show((why, 'both'))}  {n:6} {100 * bad / max(1, n):6.1f}" + elo(why))
    far = sorted({k[1] for k in tally if not isinstance(k[1], str)})
    if far:
        print('RATIO by the distance from the bound, in windows of the rule (12 cp, one move, 1,000 of history, 40 of exchange); from 0 on the rule fires')
        steps = [x for x in far if x < 0] + ['out', 'in'] + [x for x in far if x > 0]
        print(' ' * 11 + ''.join(str({'out': -1, 'in': 0}.get(x, x)).center(26) for x in steps))
        for why in sorted({k[0] for k in tally} - {'Late', 'NullPly', 'ProbPly'}): print(f'{why:11}' + ''.join(show((why, x)) for x in steps))
