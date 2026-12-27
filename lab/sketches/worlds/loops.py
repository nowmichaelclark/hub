# Count the loops (tunnels) of a voxel cave from the Euler characteristic and two labelings; check against GUDHI.
import numpy as np, time
from scipy import ndimage as nd
def loops(air):
    a=np.pad(air,1)                       # rock all round
    # air voxels as closed cubes would join at corners; use the dual: air voxel=vertex, 6-neighbours=edge, full 2x2=face, 2x2x2=cube
    v=a.sum();e=sum((a.take(range(a.shape[k]-1),k)&a.take(range(1,a.shape[k]),k)).sum() for k in range(3))
    f=0
    for i,j in ((0,1),(0,2),(1,2)):
        b=a.take(range(a.shape[i]-1),i)&a.take(range(1,a.shape[i]),i);f+=(b.take(range(b.shape[j]-1),j)&b.take(range(1,b.shape[j]),j)).sum()
    c=a
    for k in range(3): c=c.take(range(c.shape[k]-1),k)&c.take(range(1,c.shape[k]),k)
    chi=int(v)-int(e)+int(f)-int(c.sum())
    b0=nd.label(a)[1]                                         # air joined by faces
    b2=nd.label(~a,structure=np.ones((3,3,3)))[1]-1           # rock islands, joined also by corners
    return b0,b0+b2-chi,b2
def capsule(g,p,q,r):
    d=np.subtract(q,p).astype(float);t=np.clip(((g-p)@d)/(d@d),0,1);return ((g-p-t[...,None]*d)**2).sum(-1)<r*r
n=48;g=np.stack(np.meshgrid(*[np.arange(n)]*3,indexing='ij'),-1)
A,B,C,D=(8,8,24),(40,8,24),(40,40,24),(8,40,24);air=np.zeros((n,)*3,bool)
for p,q in ((A,B),(B,C),(C,D),(D,A),(A,C)): air|=capsule(g,p,q,2.5)
print('square with a diagonal: pieces, loops, islands =',loops(air))
import gudhi
rng=np.random.default_rng(0)
f=nd.gaussian_filter(rng.normal(size=(40,)*3),1.6,mode='wrap');air=f<np.quantile(f,.35)
def g_betti(air):
    x=np.where(air,0.,1.);c=gudhi.CubicalComplex(vertices=x);c.compute_persistence();return c.persistent_betti_numbers(.5,.5)
print('random cave:',loops(air),'gudhi',g_betti(np.pad(air,1)))
f=nd.gaussian_filter(rng.normal(size=(192,)*3).astype(np.float32),2);air=f<np.quantile(f,.3);t=time.time();print('192^3:',loops(air),'%.2f s'%(time.time()-t))
