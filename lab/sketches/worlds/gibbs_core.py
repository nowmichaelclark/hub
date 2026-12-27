# Blue noise from a local rule: the lattice sampler of Yi (2026), tested for order independence between tiles.
import numpy as np, time
from numba import njit
@njit
def h(x,y,s):
    h=np.uint32(s)^np.uint32(np.uint32(x)*np.uint32(0x85EBCA6B))^np.uint32(np.uint32(y)*np.uint32(0xC2B2AE35))
    h=np.uint32(h^(h>>np.uint32(16)));h=np.uint32(h*np.uint32(0x7FEB352D));h=np.uint32(h^(h>>np.uint32(15)));h=np.uint32(h*np.uint32(0x846CA68B));return np.uint32(h^(h>>np.uint32(16)))/4294967296.
@njit
def tile(x0,y0,n,halo,D,al,be,sig,R,seed):
    m=n+2*halo;v=np.zeros((m,m),np.uint8);rk=np.empty(m*m)
    for i in range(m):
        for j in range(m): rk[i*m+j]=h(x0-halo+i,y0-halo+j,seed)
    order=np.argsort(rk)
    K=np.empty((2*R+1,2*R+1))
    for a in range(-R,R+1):
        for b in range(-R,R+1): K[a+R,b+R]=np.exp(-(a*a+b*b)/sig**2)
    K[R,R]=0
    # start: independent coins with a guess of the density
    for i in range(m):
        for j in range(m): v[i,j]=h(x0-halo+i,y0-halo+j,seed+1)<0.02
    for d in range(D):
        for q in order:
            i=q//m;j=q%m;S=0.
            for a in range(max(-R,-i),min(R,m-1-i)+1):
                for b in range(max(-R,-j),min(R,m-1-j)+1):
                    if v[i+a,j+b]:S+=K[a+R,b+R]
            p=1/(1+np.exp(-(al-be*S)));v[i,j]=h(x0-halo+i,y0-halo+j,seed+100+d)<p
    return v[halo:halo+n,halo:halo+n]
