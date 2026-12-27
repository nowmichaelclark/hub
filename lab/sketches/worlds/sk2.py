import re
s=open('sk.py').read();exec(s[:s.index("report('random'")])
F=np.stack(np.meshgrid(np.arange(128),np.arange(128),indexing='ij'),-1).reshape(-1,2);c=4.
def vac(n=64,sig=1.9,seed=0):     # void and cluster rank mask, periodic
    r=np.random.default_rng(seed);x=np.minimum(np.arange(n),n-np.arange(n));K=np.exp(-(x[:,None]**2+x[None]**2)/(2*sig**2));N=n*n
    Kf=np.fft.rfft2(K);b=np.zeros((n,n));b[tuple(np.unravel_index(r.choice(N,N//10,False),(n,n)))]=1
    sh=lambda i,j:np.roll(np.roll(K,i,0),j,1);E=np.fft.irfft2(np.fft.rfft2(b)*Kf,(n,n))
    while True:
        t=np.unravel_index(np.where(b>0,E,-1).argmax(),(n,n));b[t]=0;E=E-sh(*t);v=np.unravel_index(np.where(b>0,1e9,E).argmin(),(n,n));b[v]=1;E=E+sh(*v)
        if v==t:break
    rank=np.empty((n,n));b0,E0=b.copy(),E.copy();k=int(b.sum())
    for q in range(k-1,-1,-1): t=np.unravel_index(np.where(b>0,E,-1).argmax(),(n,n));b[t]=0;E=E-sh(*t);rank[t]=q
    b,E=b0,E0
    for q in range(k,N): v=np.unravel_index(np.where(b>0,1e9,E).argmin(),(n,n));b[v]=1;E=E+sh(*v);rank[v]=q
    return rank/N
t=time.time();M=vac();print('mask 64x64 made in %.1f s'%(time.time()-t));np.save('mask.npy',M)
off=rng.integers(0,64,2)
rolls={'hash':rng.random(len(F)),'R2 sequence':(F@np.array([.7548776662,.5698402910]))%1,'blue noise mask':M[(F[:,0]+off[0])%64,(F[:,1]+off[1])%64]}
for p in (.05,.25,.5):
    for k,u in rolls.items():
        P=(F[u<p]+rng.random((int((u<p).sum()),2)))*c;report(f'keep {p}: {k}',P)
# density that varies: does the share kept stay right in small windows
