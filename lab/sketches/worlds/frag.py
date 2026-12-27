import numpy as np,time
# convex pieces as lists of faces (index loops); cut by plane
def cut(P,d,n):   # P: list of faces, each (k,3) array ; returns both halves
    out=([],[]);cap=[]
    for F in P:
        s=F@n-d
        for side,sg in ((0,1),(1,-1)):
            q=[];m=len(F)
            for i in range(m):
                a,b=F[i],F[(i+1)%m];sa,sb=sg*s[i],sg*s[(i+1)%m]
                if sa>=0:q.append(a)
                if (sa>0)!=(sb>0) and sa!=sb and sa*sb<0:
                    x=a+(b-a)*(sa/(sa-sb));q.append(x)
                    if side==0:cap.append(x)
            if len(q)>2:out[side].append(np.array(q))
    if len(cap)<3:return None
    c=np.array(cap);_,u=np.unique(np.round(c,7),axis=0,return_index=True);c=c[u];o=c.mean(0);a=c[0]-o;a/=np.linalg.norm(a);b=np.cross(n,a);an=np.arctan2((c-o)@b,(c-o)@a);c=c[an.argsort()]
    out[0].append(c);out[1].append(c[::-1]);return out
def box(s): 
    x,y,z=s;f=[[(0,0,0),(0,1,0),(1,1,0),(1,0,0)],[(0,0,1),(1,0,1),(1,1,1),(0,1,1)],[(0,0,0),(1,0,0),(1,0,1),(0,0,1)],[(0,1,0),(0,1,1),(1,1,1),(1,1,0)],[(0,0,0),(0,0,1),(0,1,1),(0,1,0)],[(1,0,0),(1,1,0),(1,1,1),(1,0,1)]]
    return [np.array(q,float)*s for q in f]
fv=lambda P:(len(P),len(np.unique(np.round(np.concatenate(P),6),axis=0)))
rng=np.random.default_rng(0)
def rnd(): v=rng.normal(size=3);return v/np.linalg.norm(v)
t=time.time()
# breaking: every piece in two, plane near its middle, across its longest side with some scatter
for bias in (0.,2.,6.):
    L=[box((1,1,1))]
    for g in range(9):
        N=[]
        for P in L:
            V=np.concatenate(P);c=V.mean(0);w=np.linalg.eigh(np.cov(V.T))[1][:,-1];n=rnd()+bias*w*rng.choice([-1,1])*.5;n/=np.linalg.norm(n);r=cut(P,(c+rng.normal(size=3)*V.std(0)*.3)@n,n);N+=[P] if r is None else list(r)
        L=N
    A=np.array([fv(P) for P in L]);S=[np.sort(np.sqrt(np.linalg.eigvalsh(np.cov(np.unique(np.round(np.concatenate(P),6),axis=0).T)))) for P in L]
    S=np.array(S);print(f'cut across the long side {bias}: {len(L)} pieces, mean faces {A[:,0].mean():.2f}, corners {A[:,1].mean():.2f}, middle/long {np.median(S[:,1]/S[:,2]):.2f} short/long {np.median(S[:,0]/S[:,2]):.2f}  {time.time()-t:.1f}s')
from PIL import Image,ImageDraw
im=Image.new('RGB',(1548,660),(228,222,210));d=ImageDraw.Draw(im);R=np.linalg.qr(np.array([[.8,.5,.2],[-.45,.55,.7],[.3,-.65,.7]]).T)[0].T
sel=[P for P in L if 1][:400];sel=[sel[i] for i in rng.choice(len(sel),21,False)]
for i,P in enumerate(sel):
    V=np.concatenate(P);c=V.mean(0);sc=95/np.linalg.norm(V-c,axis=1).max();ox,oy=110+(i%7)*221,112+(i//7)*218
    for F in P:
        Q=(F-c)@R.T;nn=np.cross(Q[1]-Q[0],Q[2]-Q[0]);nn/=np.linalg.norm(nn)+1e-12
        if (Q.mean(0)@nn)<0:nn=-nn
        if nn[2]<=0:continue
        l=.35+.65*max(0,nn@np.array([-.5,.6,.62]));d.polygon([(ox+x*sc,oy-y*sc) for x,y,_ in Q],fill=(int(170*l+20),int(150*l+18),int(128*l+16)))
im.resize((1032,440),1).save('frag.png')
