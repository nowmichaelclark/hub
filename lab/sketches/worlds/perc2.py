import sys,re
src=open('perc.py').read().split("n=int(sys.argv[1])")[0].replace("cache=True","").replace("(parallel=True,)","(parallel=False)")
exec(src)
n=int(sys.argv[1]);S=int(sys.argv[2]);which=sys.argv[3]
def grfk(n,seed,K0,shell):
    r=np.random.default_rng(seed);f=np.fft.rfftn(r.normal(size=(n,n,n)).astype(np.float32))
    k=np.fft.fftfreq(n)*n;kz=np.fft.rfftfreq(n)*n;K=np.sqrt(k[:,None,None]**2+k[None,:,None]**2+kz[None,None,:]**2)
    return np.fft.irfftn(f*(np.exp(-(K/K0)**2) if not shell else (abs(K-K0)<.5+K0*.02)),s=(n,n,n),axes=(0,1,2)).astype(np.float32)
if which=='g':
    for K0 in (8,16,32): v=[thr(grfk(n,s,K0,0)) for s in range(S)];print('gauss K0',K0,round(np.mean(v),3),round(np.std(v)/S**.5,3),flush=True)
if which=='s':
    for K0 in (8,16,32): v=[thr(grfk(n,s,K0,1)) for s in range(S)];print('shell K0',K0,round(np.mean(v),3),round(np.std(v)/S**.5,3),flush=True)
if which=='p':
    for per in (12,24,40): v=[thr(perlin(n,per,s,G)) for s in range(1,S+1)];print('perlin cells',per,round(np.mean(v),3),round(np.std(v)/S**.5,3),flush=True)
if which=='t':
    for per in (12,24,40):
        v=[thr(-(perlin(n,per,s,G)**2+perlin(n,per,s+99,G)**2)) for s in range(1,S+1)];w=[thr(np.abs(perlin(n,per,s,G))) for s in range(1,S+1)];u=[thr(-np.abs(perlin(n,per,s,G))) for s in range(1,S+1)]
        print('cells',per,'two-noise',round(np.mean(v),3),'high |n|',round(np.mean(w),3),'low |n|',round(np.mean(u),3),flush=True)
