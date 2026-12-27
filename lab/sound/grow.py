"""S5, a tune that grows over a long piece: python3 grow.py [BARS...]

Needs numpy and ./setup.sh. Compares 500 pieces of each length as they are and
with flag 64, where theme A climbs a ladder of small edits and comes home."""
import json, subprocess, sys, random, collections
from pathlib import Path
import numpy as np
G = Path(__file__).parent.parent / "work/balladfalls/core/target/release/examples/labgrow"
r=random.Random(11); seeds=[r.randrange(2**32) for _ in range(500)]
def run(bars,flag,extra=''):
    o=subprocess.run([G,f'bars={bars},journey=arc{extra}',*map(str,seeds)],capture_output=True,text=True,env={'LAB':str(flag)}).stdout
    return [json.loads(l) for l in o.splitlines()]
def same(a,b):
    # notes at the same step on the same pitch, after the best whole octave
    if not a or not b: return 0.
    B=collections.Counter((e[0],round(e[2])) for e in b)
    return max(2*sum((collections.Counter((e[0],round(e[2])+o) for e in a)&B).values()) for o in(-24,-12,0,12,24))/(len(a)+len(b))
def longest(d):
    best=cur=tot=own=0; last=None
    for n,p,st,role,th,var,rung,pl in d['units']:
        s=st*60/d['bpm']/4; tot+=s
        k=tuple(x for x in pl if x>=0)
        k=frozenset(k)
        cur=cur+s if k==last else s; last=k
        if k==frozenset([0]): own+=s
        best=max(best,cur)
    return best,own/tot,tot,len({x for u in d['units'] for x in u[7] if x>=0})
def slot(d,step):
    q=step%d['cycle']; return [s for s in d['slots'] if q>=s[0]][-1][1] if d['slots'] else []
def fit(d,notes):
    beat=d['spb']/4 if d['spb']%4==0 and d['spb']!=12 else d['spb']/2
    x=[any((round(e[2])-n)%12==0 for n in slot(d,e[0])) for e in notes if e[0]%beat==0 and d['slots']]
    rub=[any((round(e[2])-n)%12 in(1,11) for n in slot(d,e[0])) and not any((round(e[2])-n)%12==0 for n in slot(d,e[0])) for e in notes if e[0]%beat==0 and d['slots']]
    return x,rub
if __name__ == '__main__':
  for bars in map(int,sys.argv[1:] or ['64','256','1024']):
      A=[d for d in run(bars,0) if d['own']]; B=[d for d in run(bars,64) if d['own']]
      print(f'== {bars} bars, {len(A)} pieces with a tune; the middle one lasts {np.median([longest(d)[2] for d in A])/60:.1f} min')
      for nm,X in(('today',A),('grown',B)):
          L=[longest(d) for d in X]
          print(f' {nm}: longest time on the same bars {np.median([l[0] for l in L]):.0f} s (tenth to ninetieth {np.percentile([l[0] for l in L],10):.0f} to {np.percentile([l[0] for l in L],90):.0f}); tune as written for {np.median([l[1] for l in L]):.2f} of the time; {np.median([l[3] for l in L]):.0f} different tunes')
      ratio=[longest(b)[0]/longest(a)[0] for a,b in zip(A,B)]; print(f'  ratio in the middle piece {np.median(ratio):.2f}; at most a half in {np.mean(np.array(ratio)<=.5):.2f}')
      S=collections.defaultdict(list); F=collections.defaultdict(list); R=collections.defaultdict(list); step=[]; leaps=collections.defaultdict(list); wide=collections.defaultdict(list)
      for d in B:
          f,b=fit(d,d['own']); F['own']+=f; R['own']+=b
          for t in d['tunes']:
              nm='theme B' if t['kind']==1 else 'answered' if t['kind']==2 else f"rung {t['kind']-2}"
              if not t['notes']: continue
              S[nm].append(same(t['notes'],d['own'])); f,b=fit(d,t['notes']); F[nm]+=f; R[nm]+=b
              iv=[abs(y[2]-x[2]) for x,y in zip(t['notes'],t['notes'][1:])]; leaps[nm]+=[i>12 for i in iv]; wide[nm].append(max(e[2] for e in t['notes'])-min(e[2] for e in t['notes']))
          for t in [d['own']]:
              iv=[abs(y[2]-x[2]) for x,y in zip(t,t[1:])]; leaps['own']+=[i>12 for i in iv]; wide['own'].append(max(e[2] for e in t)-min(e[2] for e in t))
      other=np.percentile(S['theme B'],95) if S['theme B'] else float('nan')
      print(f'  likeness of another tune to the own: middle {np.median(S["theme B"]):.2f}, 95 percent under {other:.2f}' if S['theme B'] else '  no theme B')
      for k in sorted(F): print(f'  {k:9s} n {len(S[k]) or len(B):4d} likeness {np.median(S[k]) if S[k] else 1:.2f}, tenth {np.percentile(S[k],10) if S[k] else 1:.2f}, nearer than 95% of others {np.mean(np.array(S[k])>other) if S[k] else 1:.2f}; beats on a chord note {np.mean(F[k]):.3f}, rubbing {np.mean(R[k]):.3f}; leaps past an octave {np.mean(leaps[k]):.3f}; span {np.median(wide[k]):.0f}')
