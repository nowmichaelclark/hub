import numpy as np,time,sys
from PIL import Image
from scipy.fft import rfft2,irfft2,fftfreq,rfftfreq
def run(a,v,m=.45,d=500.,N=128,L=300.,T=400,dt=.05,seed=0,ramp=None):
    r=np.random.default_rng(seed);h=L/N;kx=2*np.pi*rfftfreq(N,h);ky=2*np.pi*fftfreq(N,h)[:,None];k2=kx**2+ky**2
    s=(a+np.sqrt(max(a*a-4*m*m,0)))/2/m;n=s*(1+.3*(r.random((N,N))-.5)) if s else r.random((N,N)); w=np.full((N,N),m/s)
    A=1/(1+dt*(1+d*k2-1j*v*kx));B=1/(1+dt*(m+k2))      # spreading, runoff and losses taken implicitly
    for _ in range(int(T/dt)):
        g=w*n*n;w,n=irfft2(A*rfft2(w+dt*(a-g)),(N,N)),irfft2(B*rfft2(n+dt*g),(N,N))
    return n
t=time.time();out=[]
for a,v in ((2.6,0),(1.8,0),(1.0,0),(1.4,180)):
    n=run(a,v);k=abs(np.fft.fft2(n-n.mean()))**2;f=np.hypot(*np.meshgrid(np.fft.fftfreq(128),np.fft.fftfreq(128)));R=np.bincount((f*128).round().astype(int).ravel(),k.ravel());q=R[1:60].argmax()+1
    print('rain',a,'runoff',v,'cover min/max %.2f %.2f'%(n.min(),n.max()),'spacing %.0f'%(300/q),'%.1fs'%(time.time()-t));out.append(Image.fromarray(np.uint8(255*(1-np.clip(n/max(n.max(),1e-3),0,1)))).resize((256,256),3))
o=Image.new('L',(4*260,256),255)
for i,x in enumerate(out):o.paste(x,(i*260,0))
o.save('veg.png')
