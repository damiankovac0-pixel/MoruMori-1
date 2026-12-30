#!/usr/bin/env python3
"""The shape of one or two searches from the lines of the tracer: shape.py NAME=FILE[,FILE...] [NAME=FILES]"""
import sys, glob
from collections import defaultdict
BANDS = [('qs', 0, 0), ('1-2', 1, 2), ('3-5', 3, 5), ('6-9', 6, 9), ('10-14', 10, 14), ('15+', 15, 99)]
PLACES = [('1', 1, 1), ('2', 2, 2), ('3', 3, 3), ('4-6', 4, 6), ('7-12', 7, 12), ('13-20', 13, 20), ('21+', 21, 99)]
band = lambda d: next(b for b, lo, hi in BANDS if lo <= d <= hi)
place = lambda d: next(b for b, lo, hi in PLACES if lo <= d <= hi)
NODE = 'HashHigh Reverse Null ProbCut Multi High1 High2 HashLow Razor Low1 QsHash QsPat'.split()
MOVE = 'Count Futility History Exchange Hanging Small BadCapture Move1 Move2 Move3 QsSmall QsCount QsExchange Qs1 Rest'.split()
TEST = 'TestAlone TestLevel TestMany'.split()
NOTE = 'NullFailed ProbFailed Note1 Note2 Note3'.split()
def read(files):
    r = {k: defaultdict(float) for k in 'enter test_in short exits spent looks places'.split()}; r['n'] = 0
    for name in files:
        for f in glob.glob(name):
            for l in open(f):
                t = l.rstrip('\n').split('\t')
                if t[0] == 'N': r['n'] += int(t[1])
                elif t[0] == 'SE':
                    b = band(int(t[1])); r['enter'][b] += int(t[2]) + int(t[3]); r['test_in'][b] += int(t[3]); r['short'][b] += int(t[4])
                elif t[0] == 'SX': b = band(int(t[1])); r['exits'][b, t[2]] += int(t[3]); r['spent'][b, t[2]] += int(t[4])
                elif t[0] in ('SL', 'SP'):
                    k = t[2] if t[0] == 'SL' else place(int(t[2]))
                    for i, x in enumerate(t[3:9]): r['looks' if t[0] == 'SL' else 'places'][band(int(t[1])), k, i] += int(x)
    return r
runs = [(a.split('=')[0], read(a.split('=')[1].split(','))) for a in sys.argv[1:]]
def row(title, f, form='{:7.1f}'):
    cells = []
    for b, _, _ in BANDS:
        c = []
        for _, r in runs:
            try: v = f(r, b)
            except ZeroDivisionError: v = None
            c.append('      .' if v is None else form.format(v))
        cells.append(' '.join(c))
    if any(x.strip(' .') for x in cells): print(f'{title:26}|' + '|'.join(cells))
print('columns in each field:', ', '.join(n for n, _ in runs), '| nodes', ', '.join(f"{r['n']:.0f}" for _, r in runs))
print(f"{'plies left':26}|" + '|'.join(b.center(8 * len(runs) - 1) for b, _, _ in BANDS))
row('nodes of 1,000', lambda r, b: 1000 * r['enter'][b] / r['n'])
row('  of them inside tests %', lambda r, b: 100 * r['test_in'][b] / r['enter'][b])
print('given up, % of the nodes entered there')
for w in NODE: row('  ' + w, lambda r, b: 100 * r['exits'][b, w] / r['enter'][b] if r['exits'][b, w] else None)
row('  node made shorter', lambda r, b: 100 * r['short'][b] / r['enter'][b] if r['short'][b] else None)
print('moves left out, for each 100 nodes entered there (Rest: ends of the list)')
for w in MOVE: row('  ' + w, lambda r, b: 100 * r['exits'][b, w] / r['enter'][b] if r['exits'][b, w] else None)
print('the test of the hash move')
tests = lambda r, b: sum(r['exits'][b, w] for w in TEST)
row('  for 100 nodes', lambda r, b: 100 * tests(r, b) / r['enter'][b] if tests(r, b) else None)
for w in TEST: row('  ' + w + ' %', lambda r, b: 100 * r['exits'][b, w] / tests(r, b))
row('  nodes in it, of 1,000', lambda r, b: 1000 * sum(r['spent'][b, w] for w in TEST) / r['n'] if tests(r, b) else None)
for w in NOTE: row('  nodes in ' + w, lambda r, b: 1000 * r['spent'][b, w] / r['n'] if r['spent'][b, w] else None)
for k in ('First', 'Late', 'Again', 'Open'):
    print(f'looks: {k}')
    row('  for 100 nodes', lambda r, b: 100 * r['looks'][b, k, 0] / r['enter'][b] if r['looks'][b, k, 0] else None)
    row('  depth lost, plies', lambda r, b: (r['looks'][b, k, 1] - r['looks'][b, k, 2]) / r['looks'][b, k, 0] / 1024, '{:7.2f}')
    row('  passed %', lambda r, b: 100 * r['looks'][b, k, 3] / r['looks'][b, k, 0])
    row('  nodes (nested) of 1,000', lambda r, b: 1000 * r['looks'][b, k, 4] / r['n'] if r['looks'][b, k, 0] else None)
    row('  in those that fail', lambda r, b: 1000 * r['looks'][b, k, 5] / r['n'] if r['looks'][b, k, 0] else None)
print('depth lost by place of the move, plies (first looks)')
for p, _, _ in PLACES: row('  place ' + p, lambda r, b: (r['places'][b, p, 1] - r['places'][b, p, 2]) / r['places'][b, p, 0] / 1024, '{:7.2f}')
print('passed by place, %')
for p, _, _ in PLACES: row('  place ' + p, lambda r, b: 100 * r['places'][b, p, 3] / r['places'][b, p, 0])
