import numpy as np
P=2*np.pi;f=lambda p:np.sin(p[...,0])*np.cos(p[...,1])+np.sin(p[...,1])*np.cos(p[...,2])+np.sin(p[...,2])*np.cos(p[...,0])
g=np.arange(24)*P/24;G=np.stack(np.meshgrid(g,g,g,indexing='ij'),-1).reshape(-1,3);N=G[abs(f(G)-1.5)<1e-9];print('places with the highest value 1.5 in one period:',len(N));print((N/(P/8)).round(2))
S=np.array([[i,j,k] for i in(-1,0,1) for j in(-1,0,1) for k in(-1,0,1)])*P;A=(N[None]+S[:,None]).reshape(-1,3)
for n in N[:2]:
    d=np.linalg.norm(A-n,axis=1);o=d.argsort()[1:9];print('nearest',(d[o]/P).round(4))
    for q in A[o]:
        t=np.linspace(0,1,201)[:,None];v=f(n+(q-n)*t);print((q-n)/(P/8).__float__(),'lowest value on the line %.3f'%v.min())
h=lambda p:np.cos(p).sum(-1);t=np.linspace(0,1,201)[:,None];print('Schwarz P: rooms at the corners of a cubic grid, lowest value on the line',h(np.array([[P,0,0]])*t).min())
print('--- clearance of the straight ways, in cells of the pattern')
rng=np.random.default_rng(0);U=rng.normal(size=(1500,3));U/=np.linalg.norm(U,axis=1)[:,None]
def clear(F,p,L):   # distance to the wall F=L from p
    r=np.linspace(0,.5,1001)[1:]*P;b=np.inf
    for a in range(0,1500,250):
        v=F(p+U[a:a+250,None]*r[None,:,None]);w=v<=L;k=np.where(w.any(1),w.argmax(1),10**6);b=min(b,k.min())
    return (b+1)*.5/1000
n=np.array([1,1,1.])*P/8;d=np.array([-2,2,0.])*P/8
for L in (0.,-.3,.3,.8): print('gyroid wall at',L,[round(clear(f,n+d*t,L),3) for t in (0,.25,.5)],'open share of space %.2f'%(f(rng.random((200000,3))*P)>L).mean())
for L in (0.,-.3,.3,.8): print('Schwarz P wall at',L,[round(clear(h,np.array([P*t,0,0]),L),3) for t in (0,.25,.5)],'open share %.2f'%(h(rng.random((200000,3))*P)>L).mean())
