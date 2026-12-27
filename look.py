"""Large pages an engine got, area by area: look.py ENGINE HASH THREADS SECONDS [N at once]. An area = a mapping of 1 MB or more."""
import subprocess,sys,time,os
engine,hash_,threads,wait=sys.argv[1],*map(int,sys.argv[2:5]); n=int(sys.argv[5]) if len(sys.argv)>5 else 1
def areas(p):
    r=[]; cur=None
    for l in open(f'/proc/{p}/smaps'):
        f=l.split()
        if '-' in f[0] and not f[0].endswith(':'): cur=[f[0],0,0,0,f[5] if len(f)>5 else '',f[1]]; r.append(cur)
        elif f[0]=='Size:': cur[1]=int(f[1])
        elif f[0]=='Rss:': cur[2]=int(f[1])
        elif f[0]=='AnonHugePages:': cur[3]=int(f[1])
    return [a for a in r if a[2]>=1024]
def show(p): A=areas(p); return ' '.join(f"{a[2]/1024:.0f}/{a[3]/1024:.0f}{'('+os.path.basename(a[4])+' '+a[5]+')' if a[4] else ''}" for a in A)+f" | sum {sum(a[2] for a in A)/1024:.0f}/{sum(a[3] for a in A)/1024:.0f}"
E=[]
for i in range(n):
    t=time.time(); q=subprocess.Popen([engine],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True,bufsize=1)
    def ready(q=q):
        q.stdin.write('isready\n')
        for l in q.stdout:
            if l.startswith('readyok'): return
    q.stdin.write('uci\n'); ready(); t0=time.time()-t; t=time.time(); q.stdin.write(f'setoption name Threads value {threads}\nsetoption name Hash value {hash_}\n'); ready(); t1=time.time()-t; E.append((q,t0,t1,ready))
for q,t0,t1,ready in E: q.stdin.write('ucinewgame\n'); ready(); print(f'start {t0:.2f} s, Hash {hash_} {t1:.2f} s; rss/large MB by area: {show(q.pid)}',flush=True)
if wait:
    for q,*_ in E: q.stdin.write('go infinite\n')
    time.sleep(wait)
    for q,*_ in E: print(f'  after {wait} s of search: {show(q.pid)}',flush=True); q.stdin.write('stop\n')
for q,*_ in E: q.stdin.write('quit\n'); q.wait()
