s=open('sk.py').read();exec(s[:s.index("report('random'")])
M=np.load('mask.npy');F=np.stack(np.meshgrid(np.arange(128),np.arange(128),indexing='ij'),-1).reshape(-1,2);c=4.
u=M[F[:,0]%64,F[:,1]%64];h=rng.random(len(F))
def pts(sel): return (F[sel]+rng.random((int(sel.sum()),2)))*c
for a,b in ((0,.1),(.1,.2),(.2,.3),(.45,.55),(.7,.8)):
    for k,v in (('hash',h),('mask',u)): report(f'band {a}-{b} {k}',pts((v>=a)&(v<b)))
# density that changes: smooth chance 0..0.5, count error in 8x8-cell windows vs expected
x,y=F[:,0]/128*2*np.pi,F[:,1]/128*2*np.pi
p=.25+.12*np.sin(2*x+.5)*np.cos(3*y)+.12*np.sin(5*x+2*y)
W=16
def werr(v):
    k=(v<p).reshape(128,128).astype(float);e=p.reshape(128,128)
    f=lambda A:A.reshape(128//W,W,128//W,W).sum((1,3))
    return np.sqrt(((f(k)-f(e))**2).mean())/f(e).mean(), abs(k.sum()/e.sum()-1)
print('varying chance, rms count error per 16x16 window and total: hash %.3f %.3f'%werr(h),'mask %.3f %.3f'%werr(u))
# 8 tiles with random offset per tile (hides repetition): seams
