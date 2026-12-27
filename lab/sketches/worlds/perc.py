import numpy as np, sys, time
from scipy import ndimage as nd
from numba import njit, prange
@njit()
def h3(x,y,z,s):
    h=np.uint32(s)^np.uint32(np.uint32(x)*np.uint32(0x85EBCA6B))^np.uint32(np.uint32(y)*np.uint32(0xC2B2AE35))^np.uint32(np.uint32(z)*np.uint32(0x27D4EB2F))
    h=np.uint32(h^(h>>np.uint32(16)));h=np.uint32(h*np.uint32(0x7FEB352D));h=np.uint32(h^(h>>np.uint32(15)));h=np.uint32(h*np.uint32(0x846CA68B));return np.uint32(h^(h>>np.uint32(16)))
G=np.array([(1,1,0),(-1,1,0),(1,-1,0),(-1,-1,0),(1,0,1),(-1,0,1),(1,0,-1),(-1,0,-1),(0,1,1),(0,-1,1),(0,1,-1),(0,-1,-1)],dtype=np.float32)
@njit(parallel=True,cache=True)
def perlin(n,per,seed,G):   # periodic: per cells across
    o=np.empty((n,n,n),np.float32);st=per/n
    for i in prange(n):
        for j in range(n):
            for k in range(n):
                p=((i+.5)*st+.137*0,(j+.5)*st,(k+.5)*st)
                a,b,c=int(p[0]),int(p[1]),int(p[2]);x,y,z=p[0]-a,p[1]-b,p[2]-c
                u=x*x*x*(x*(x*6-15)+10);v=y*y*y*(y*(y*6-15)+10);w=z*z*z*(z*(z*6-15)+10);t=0.
                for d in range(8):
                    di,dj,dk=d&1,(d>>1)&1,d>>2
                    g=G[h3((a+di)%per,(b+dj)%per,(c+dk)%per,seed)%np.uint32(12)]
                    t+=(g[0]*(x-di)+g[1]*(y-dj)+g[2]*(z-dk))*(u if di else 1-u)*(v if dj else 1-v)*(w if dk else 1-w)
                o[i,j,k]=t
    return o
def grf(n,seed,kind):
    r=np.random.default_rng(seed);f=np.fft.rfftn(r.normal(size=(n,n,n)).astype(np.float32))
    k=np.fft.fftfreq(n)*n;kz=np.fft.rfftfreq(n)*n;K=np.sqrt(k[:,None,None]**2+k[None,:,None]**2+kz[None,None,:]**2)
    if kind=='gauss': A=np.exp(-(K/10.)**2)
    elif kind=='shell': A=((K>9.5)&(K<10.5)).astype(float)
    elif kind=='fbm': A=np.where((K>=4)&(K<=64),np.maximum(K,1)**(-1.5-0.8),0)
    return np.fft.irfftn(f*A,s=(n,n,n)).astype(np.float32)
def spans(m):   # does a 6-connected cluster join opposite faces, all three axes averaged
    l,c=nd.label(m);s=0
    for ax in range(3):
        a=np.unique(np.take(l,0,ax));b=np.unique(np.take(l,-1,ax));s+=len(np.intersect1d(a[a>0],b[b>0]))>0
    return s/3
def thr(f):
    q=np.sort(f.ravel());lo,hi=0.02,0.5
    for _ in range(9):
        mid=(lo+hi)/2
        if spans(f>q[int((1-mid)*(q.size-1))])>0.5: hi=mid
        else: lo=mid
    return (lo+hi)/2
n=int(sys.argv[1]);S=int(sys.argv[2])
def fbm(s,oct,gain,per0):
    return sum(gain**o*perlin(n,per0*2**o,s*31+o,G) for o in range(oct))
g=np.stack(np.meshgrid(*[np.arange(n)*2*np.pi*5/n]*3,indexing='ij')).astype(np.float32)
tests={'smooth Gaussian field':lambda s:grf(n,s,'gauss'),'one wavelength (spinodoid)':lambda s:grf(n,s,'shell'),'power law field':lambda s:grf(n,s,'fbm'),
'Perlin, 1 layer':lambda s:perlin(n,12,s,G),'Perlin fbm, 4 layers':lambda s:fbm(s,4,.5,6),'ridged 1-|Perlin|':lambda s:-np.abs(perlin(n,12,s,G)),
'|Perlin| high side':lambda s:np.abs(perlin(n,12,s,G)),
'two-noise tunnels -(a2+b2)':lambda s:-(perlin(n,10,s,G)**2+perlin(n,10,s+99,G)**2)}
for name,fn in tests.items():
    t=time.time();v=[thr(fn(s)) for s in range(1,S+1)];print(f"{name:30s} critical share {np.mean(v):.3f} +- {np.std(v)/np.sqrt(S):.3f}  ({time.time()-t:.0f}s)",flush=True)
v=np.sin(g[0])*np.cos(g[1])+np.sin(g[1])*np.cos(g[2])+np.sin(g[2])*np.cos(g[0]);print('gyroid',round(thr(v),3))
