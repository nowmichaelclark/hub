from geo import *
import time
from concurrent.futures import ProcessPoolExecutor
d=np.load('/usr/local/lib/python3.13/dist-packages/matplotlib/mpl-data/sample_data/jacksboro_fault_dem.npz')['elevation'].astype(float)
def sh(h,c):
    g=geo(h,c,5);return np.array([(g==k).mean() for k in W])
def spread(h,c): gy,gx=np.gradient(h,c);s=np.hypot(gx,gy);return np.percentile(s,[25,50,75,95])
T=np.r_[sh(d,85)*10,spread(d,85)*5]
def make(p,seed,n=256):
    b,mix,warp,amp=p;f=fbm(n,b,seed)
    if warp>0:
        a,c=fbm(n,2.6,seed+50)*warp,fbm(n,2.6,seed+51)*warp;y,x=np.mgrid[:n,:n];f=f[(y+a).astype(int)%n,(x+c).astype(int)%n]
    r=1-2*abs(fbm(n,b,seed+9));return ((1-mix)*f+mix*r*1.2)*amp
def loss(a):
    p,s=a;h=make(p,s);return abs(np.r_[sh(h,85)*10,spread(h,85)*5]-T).sum()
if __name__=='__main__':
    rng=np.random.default_rng(0);lo,hi=np.array([.6,0,0,30]),np.array([3,1,20,300]);mu,sd=(lo+hi)/2,(hi-lo)/3;t=time.time();N=0
    with ProcessPoolExecutor(4) as ex:
        for it in range(8):
            P=np.clip(rng.normal(mu,sd,(48,4)),lo,hi);L=np.array(list(ex.map(loss,[(p,it*100+i) for i,p in enumerate(P)],chunksize=6)));N+=48
            e=P[L.argsort()[:10]];mu,sd=e.mean(0),e.std(0)+.02*(hi-lo)*(.7**it);print(it,'best %.2f median %.2f'%(L.min(),np.median(L)),'mean',np.round(mu,2),'+-',np.round(e.std(0),2))
    print(N,'worlds in %.1f s'%(time.time()-t));h=make(mu,777);print('shares off by %.0f percent'%(50*abs(sh(h,85)-T[:10]/10).sum()),'slopes',np.round(spread(h,85),2),'wanted',np.round(T[10:]/5,2))
    q=[abs(np.r_[sh(d[i:i+172,j:j+200],85)*10,spread(d[i:i+172,j:j+200],85)*5]-T).sum() for i in(0,172) for j in(0,200)];print('quarters of the real map have loss',np.round(q,2))
