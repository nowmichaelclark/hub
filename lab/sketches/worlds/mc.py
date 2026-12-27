# How much of a thin tunnel survives meshing: a tilted capsule tunnel of radius R in a grid of side 1, true distance samples.
import numpy as np
from scipy import ndimage as nd
rng=np.random.default_rng(1)
def frac(R,off,N=60,n=24):
    ok=0
    for _ in range(N):
        d=rng.normal(size=3);d/=np.linalg.norm(d);c=n/2+rng.random(3)
        g=np.stack(np.meshgrid(*[np.arange(n)]*3,indexing='ij'),-1)-c
        t=g@d;f=np.sqrt(np.maximum((g**2).sum(-1)-t*t,0))-R   # distance to an endless tunnel
        l,k=nd.label(f<off)
        # open if one air component of samples reaches both ends (|t|>8)
        a=np.unique(l[(f<off)&(t<-8)]);b=np.unique(l[(f<off)&(t>8)]);ok+=len(np.intersect1d(a[a>0],b[b>0]))>0
    return ok/N
print('radius  level 0  level 0.43  level 0.87')
for R in (.2,.3,.4,.5,.6,.7,.8,.9,1.0): print(R,*[round(frac(R,o),2) for o in (0,.433,.866)])
