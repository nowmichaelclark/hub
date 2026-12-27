import numpy as np,sys
# geomorphons (Jasiewicz & Stepinski): 8 directions, line of sight to L cells, flat threshold t degrees
D=[(0,1),(1,1),(1,0),(1,-1),(0,-1),(-1,-1),(-1,0),(-1,1)]
TAB=["FL FL FL FS FS VL VL VL PT".split(),"FL FL FS FS FS VL VL VL".split(),"FL SH SL SL HL HL VL".split(),"SH SH SL SL SL HL".split(),"SH SH SP SL SL".split(),"RI RI SP SP".split(),"RI RI RI".split(),"RI RI".split(),["PK"]]
def geo(h,c,L,t=1.):
    n,m=h.shape;p=np.zeros((n,m),int);q=np.zeros((n,m),int);H=np.pad(h.astype(float),L,mode='edge')
    for dy,dx in D:
        s=c*np.hypot(dy,dx);up=np.full((n,m),-np.inf);dn=np.full((n,m),np.inf)
        for k in range(1,L+1):
            a=(H[L+dy*k:L+dy*k+n,L+dx*k:L+dx*k+m]-h)/(s*k);up=np.maximum(up,a);dn=np.minimum(dn,a)
        ze=np.degrees(np.arctan(up));na=np.degrees(np.arctan(-dn))   # horizon above, horizon below
        r=ze-na;p+=(r>t);q+=(r<-t)
    K=sorted({x for r in TAB for x in r});out=np.empty((n,m),'<U2')
    for i in range(9):
        for j in range(9-i): out[(q==i)&(p==j)]=TAB[i][j]
    return out[L:-L,L:-L]
W=dict(PT=3.55,PK=1.75,FL=25.12,VL=9.61,RI=7.59,HL=6.71,SP=9.02,SH=7.31,SL=28.95,FS=7.63)
def report(name,h,c,L,t=1.):
    g=geo(h,c,L,t);f={k:float((g==k).mean()) for k in W};print(f'{name:26s}',' '.join(f'{k} {100*v:4.1f}' for k,v in f.items()));return f
def fbm(n,b,seed=1):
    r=np.random.default_rng(seed);k=np.hypot(*np.meshgrid(np.fft.fftfreq(n),np.fft.fftfreq(n)));k[0,0]=1;F=np.fft.fft2(r.standard_normal((n,n)))*k**(-b/2-1)*(k>=2/n);h=np.fft.ifft2(F).real;return h/h.std()
if __name__=='__main__':
    d=np.load('/usr/local/lib/python3.13/dist-packages/matplotlib/mpl-data/sample_data/jacksboro_fault_dem.npz')['elevation'].astype(float)
    e=np.fromfile('path/er.f32','<f4').reshape(512,512)
    for L in (5,10):
        print('search',L);report('real, Appalachians 90 m',d,85,L);report('eroded',e,4,L)
        f=fbm(512,1.0)
        report('noise, same height spread',f*60,8,L);r=(1-2*abs(fbm(512,1.6)))**1;report('ridged noise',r*60,8,L)
