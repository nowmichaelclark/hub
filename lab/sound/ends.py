"""S6, the end of the tune as it is heard: python3 ends.py

Needs numpy and ./setup.sh. Flags: 17 the winner of S2, 128 the last note that
sounds goes home, 145 both."""
import random
from notes import *
def last(d): return max((e for e in d['melody'] if e['vel']>0),key=lambda e:e['step'],default=None)
if __name__=='__main__':
    r=random.Random(7); seeds=[r.randrange(2**32) for _ in range(3000)]; D={}
    with ProcessPoolExecutor() as x:
        for k in(0,17,128,145): D[k]=dict(x.map(loop,[(s,k) for s in seeds],chunksize=20))
    S=[s for s in seeds if D[0][s]['melody'] and len({e['phrase'] for e in D[0][s]['melody']})>1 and last(D[0][s])]
    print(len(S),'tunes')
    for k,n in((0,'today'),(17,'S2, the written end'),(128,'the heard end'),(145,'both')):
        L=[(D[k][s],last(D[k][s])) for s in S]; h=[home(d,e) for d,e in L]
        ch=[s for s in S if D[k][s]['melody']!=D[0][s]['melody']]
        mv=[abs(last(D[k][s])['midi']-last(D[0][s])['midi']) for s in ch if last(D[k][s])['step']==last(D[0][s])['step']]
        oth=sum(D[k][s][l]!=D[0][s][l] for s in S for l in('drums','bass','chords','choices'))
        def into(d):
            m=sorted([e for e in d['melody'] if e['vel']>0],key=lambda e:e['step']); return abs(m[-1]['midi']-m[-2]['midi']) if len(m)>1 else 0
        print(f"{n}: heard at home {np.mean(h):.3f}; ends that rub {np.mean([clash(d,e) for d,e in L]):.3f}; tunes changed {len(ch)}, moved at most {max(mv,default=0):.0f}, middle {np.median(mv) if mv else 0:.0f}; last step of an octave or more {np.mean([into(d)>=12 for d,_ in L]):.3f}; other layers changed {oth}")
