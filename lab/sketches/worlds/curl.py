import numpy as np,time
rng=np.random.default_rng(1)
# two smooth fields as sums of waves; c=grad f x grad g ; error of streamline with/without reprojection
def mk(n=24,s=1.):
    w=rng.normal(size=(n,3))*s;p=rng.random(n)*2*np.pi;a=(2/n)**.5
    return (lambda x:a*np.cos(x@w.T+p).sum(-1)),(lambda x:-a*np.sin(x@w.T+p)@w)
f,df=mk();g,dg=mk()
v=lambda x:np.cross(df(x),dg(x))
X=rng.random((2000,3))*10
def adv(m,h,mode,rep):
    x=X.copy();F=f(x);G=g(x)
    for _ in range(m):
        if mode=='euler':x=x+h*v(x)
        else:
            a=v(x);b=v(x+h/2*a);c=v(x+h/2*b);d=v(x+h*c);x=x+h/6*(a+2*b+2*c+d)
        for _ in range(rep):
            A=df(x);B=dg(x);e=np.stack([f(x)-F,g(x)-G],-1)
            # smallest step that fixes both (Gauss-Newton in the span of the gradients)
            aa,ab,bb=(A*A).sum(-1),(A*B).sum(-1),(B*B).sum(-1);D=aa*bb-ab*ab+1e-6
            x=x-((bb*e[:,0]-ab*e[:,1])/D)[:,None]*A-((aa*e[:,1]-ab*e[:,0])/D)[:,None]*B
    return np.sqrt(((f(x)-F)**2+(g(x)-G)**2).mean()),x
for m,h,mo,r in ((512,.02,'euler',0),(512,.02,'euler',1),(64,.16,'rk4',0),(64,.16,'rk4',1)):
    t=time.time();e,x=adv(m,h,mo,r);print(mo,m,'reproject',r,'drift of the two fields (their spread is 1): %.4f'%e,'%.1fs'%(time.time()-t))
