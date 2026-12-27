from gibbs_core import *
from scipy.spatial import cKDTree, Voronoi
rng=np.random.default_rng(3);L=512
def report(name,P):
    P=np.asarray(P,float);N=len(P);a=(L*L/N)**.5          # spacing
    # S(k) at the smallest 2..6 wave numbers of the box, i.e. waves 85-256 cells long
    ks=[(i,j) for i in range(-6,7) for j in range(0,7) if 4<=i*i+j*j<=36 and (j>0 or i>0)]
    S=[abs(np.exp(-2j*np.pi*(P@np.array(k))/L).sum())**2/N for k in ks]
    d=cKDTree(P,boxsize=L).query(P%L,2)[0][:,1]/a
    # spread of the count in windows of 8 spacings
    w=8*a;c=[((P>=o)&(P<o+w)).all(1).sum() for o in rng.random((400,2))*(L-w)]
    print(f'{name:34s} N {N:5d}  S(long waves) {np.mean(S):.3f}   nearest: min {d.min():.2f} mean {d.mean():.2f}   count in 64-point window +- {np.std(c)/np.mean(c)*100:.0f}%')
a=8;n=L//a;g=np.stack(np.meshgrid(np.arange(n),np.arange(n),indexing='ij'),-1).reshape(-1,2)*a*1.
report('random',rng.random((n*n,2))*L)
report('jittered grid, all kept',(g+rng.random(g.shape)*a)%L)
f=np.stack(np.meshgrid(np.arange(2*n),np.arange(2*n),indexing='ij'),-1).reshape(-1,2)*a/2.
q=f+rng.random(f.shape)*a/2;report('fine jittered grid, 1 in 4 kept',q[rng.random(len(q))<.25])
def bridson(r,k=30):
    cell=r/2**.5;m=int(L/cell);cell=L/m;G=-np.ones((m,m),int);P=[rng.random(2)*L];G[tuple((P[0]/cell).astype(int))]=0;act=[0]
    while act:
        i=rng.integers(len(act));p=P[act[i]]
        for _ in range(k):
            t=rng.random()*2*np.pi;s=r*(1+3*rng.random())**.5;c=(p+s*np.array([np.cos(t),np.sin(t)]))%L;x,y=(c/cell).astype(int)%m;ok=True
            for u in range(-2,3):
                for v in range(-2,3):
                    w=G[(x+u)%m,(y+v)%m]
                    if w>=0:
                        e=abs(P[w]-c);e=np.minimum(e,L-e)
                        if e@e<r*r:ok=False;break
                if not ok:break
            if ok:G[x,y]=len(P);act.append(len(P));P.append(c);break
        else:act.pop(i)
    return np.array(P)
B=bridson(6.6);report('Poisson disk (Bridson)',B)
report('local rule, 12 sweeps',np.argwhere(tile(0,0,L,40,12,0,30,2.0,6,5)))
