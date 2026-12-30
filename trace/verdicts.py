#!/usr/bin/env python3
"""The judge's word on the roots, once for all drafts: verdicts.py ENGINE STRETCHES FROM TO PHASES NODES HASH OUT
Each root from empty tables. A line: fen, best move, score, depth. What OUT already has is not asked again."""
import subprocess, sys, re, os
eng, boards, a, b, phases, nodes, hash_mb, out = sys.argv[1:9]
have = {l.split('\t')[0] for l in open(out)} if os.path.exists(out) else set()
p = subprocess.Popen([eng], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
w = lambda s: p.stdin.write(s + '\n')
w('uci'); w(f'setoption name Hash value {hash_mb}'); w('setoption name Threads value 1')
f = open(out, 'a')
for line in open(boards).read().splitlines()[int(a):int(b)]:
    fens = line.split('\t')[1:]
    for k in map(int, phases.split(',')):
        if k >= len(fens) or fens[k] in have: continue
        w('ucinewgame'); w('position fen ' + fens[k]); w('go nodes ' + nodes)
        score = depth = None
        while True:
            l = p.stdout.readline()
            if not l: sys.exit('the judge is gone')
            m = re.search(r' depth (\d+) .*score (cp|mate) (-?\d+)( \w*bound)?', l)
            if m and not m[4]:
                v = int(m[3]); depth = int(m[1])
                score = v if m[2] == 'cp' else (32000 - 2 * abs(v)) * (1 if v > 0 else -1)
            if l.startswith('bestmove'): break
        print(fens[k], l.split()[1], score, depth, sep='\t', file=f, flush=True)
w('quit')
