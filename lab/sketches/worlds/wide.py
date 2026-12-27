import numpy as np,time
from scipy.ndimage import distance_transform_edt,label
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import minimum_spanning_tree,breadth_first_order
import sys;rng=np.random.default_rng(int(sys.argv[1]));n=96
def field(k=40,sc=9.):
    w=rng.normal(size=(k,3));w/=np.linalg.norm(w,axis=1)[:,None];w*=2*np.pi/sc/1.6;p=rng.random(k)*2*np.pi;g=np.arange(n,dtype=np.float32);f=np.zeros((n,n,n),np.float32)
    for i in range(k):
        a=[np.exp(1j*w[i,j]*g).astype(np.complex64) for j in range(3)];f+=(np.exp(1j*p[i])*a[0][:,None,None]*a[1][None,:,None]*a[2][None,None,:]).real
    return f*(2/k)**.5
f=field(sc=24.);op=f>.55;op[:,:,0]=op[:,:,-1]=0
t=time.time();c=distance_transform_edt(op).astype(np.float32);t1=time.time()-t
# widest way between two places = path in the maximum spanning tree of edge weight min(clearance)
a=(6,)*3;I=np.arange(n**3).reshape(n,n,n);L,m=label(op);big=np.bincount(L.ravel())[1:].argmax()+1;cells=np.argwhere(L==big);cl=c[tuple(cells.T)];A=cells[:,0]<14;B=cells[:,0]>n-15;s=tuple(cells[A][cl[A].argmax()]);g=tuple(cells[B][cl[B].argmax()]);print('open',op.mean().round(2),'from',s,'to',g,'clearance at ends',c[s],c[g])
t=time.time();E=[]
for ax in range(3):
    u=np.take(I,range(n-1),ax).ravel();v=np.take(I,range(1,n),ax).ravel();w=np.minimum(c.ravel()[u],c.ravel()[v]);k=w>0;E.append((u[k],v[k],w[k]))
u,v,w=(np.concatenate(x) for x in zip(*E));T=minimum_spanning_tree(coo_matrix((1000-w,(u,v)),shape=(n**3,)*2).tocsr())
o,p=breadth_first_order(T,I[s],directed=False);q=I[g];P=[q]
while q!=I[s]:q=p[q];P.append(q)
C=c.ravel()[P];mid=C[(np.arange(len(C))>6)&(np.arange(len(C))<len(C)-6)];print('edt %.2fs tree %.2fs'%(t1,time.time()-t),'way',len(P),'cells, narrowest clearance %.2f cells at step %d'%(mid.min(),6+1+mid.argmin()))
# check: threshold components
lo=mid.min()
for r in (lo,lo+1e-2): L2,_=label(c>=r);print('clearance >= %.3f joined:'%r,L2[s]==L2[g] and L2[s]>0)
