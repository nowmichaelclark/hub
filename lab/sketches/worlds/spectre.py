import numpy as np,time,math
# transforms as 2x3 matrices
I=np.array([[1,0,0],[0,1,0]],float)
def mul(A,B): return np.array([[A[0]@np.append(B[:,0],0),A[0]@np.append(B[:,1],0),A[0]@np.append(B[:,2],1)],[A[1]@np.append(B[:,0],0),A[1]@np.append(B[:,1],0),A[1]@np.append(B[:,2],1)]])
ap=lambda A,p:A[:,:2]@p+A[:,2]
def rot(a): c,s=math.cos(math.radians(a)),math.sin(math.radians(a));return np.array([[c,-s,0],[s,c,0]])
tr=lambda v:np.array([[1,0,v[0]],[0,1,v[1]]])
q=3**.5/2
S=np.array([(0,0),(1,0),(1.5,-q),(1.5+q,.5-q),(1.5+q,1.5-q),(2.5+q,1.5-q),(3+q,1.5),(3,2),(3-q,1.5),(2.5-q,1.5+q),(1.5-q,1.5+q),(.5-q,1.5+q),(-q,1.5),(0,1)])
quad=[S[3],S[5],S[7],S[11]]
L=['Gamma','Delta','Theta','Lambda','Xi','Pi','Sigma','Phi','Psi']
def base():
    d={k:(quad,[(I,'S')]) for k in L if k!='Gamma'}
    d['Gamma']=(quad,[(I,'S'),(mul(tr(S[8]),rot(30)),'S')]);return d
R=np.array([[-1,0,0],[0,1,0]],float)
T=[(60,3,1),(0,2,0),(60,3,1),(60,3,1),(0,2,0),(60,3,1),(-120,3,3)]
SR=dict(Gamma='Pi Delta - Theta Sigma Xi Phi Gamma',Delta='Xi Delta Xi Phi Sigma Pi Phi Gamma',Theta='Psi Delta Pi Phi Sigma Pi Phi Gamma',Lambda='Psi Delta Xi Phi Sigma Pi Phi Gamma',Xi='Psi Delta Pi Phi Sigma Psi Phi Gamma',Pi='Psi Delta Xi Phi Sigma Psi Phi Gamma',Sigma='Xi Delta Xi Phi Sigma Pi Lambda Gamma',Phi='Psi Delta Psi Phi Sigma Pi Phi Gamma',Psi='Psi Delta Psi Phi Sigma Psi Phi Gamma')
def sup(d):
    qd=d['Delta'][0];Ts=[I];tot=0;ro=I;tq=list(qd)
    for a,f,t in T:
        tot+=a
        if a: ro=rot(tot);tq=[ap(ro,p) for p in qd]
        Ts.append(mul(tr(ap(Ts[-1],qd[f])-tq[t]),ro))
    Ts=[mul(R,x) for x in Ts]
    sq=[ap(Ts[6],qd[2]),ap(Ts[5],qd[1]),ap(Ts[3],qd[2]),ap(Ts[0],qd[1])]
    return {k:(sq,[(Ts[i],n) for i,n in enumerate(SR[k].split()) if n!='-']) for k in L}
def tiles(n,root='Delta'):
    lv=[base()]
    for _ in range(n): lv.append(sup(lv[-1]))
    A=[(I,root)]
    for d in reversed(lv):
        A=[(mul(M,t),c) for M,k in A for t,c in d[k][1]]
    return np.array([a for a,_ in A])
if __name__=='__main__':
    from collections import Counter
    def area(P): x,y=P.T;return .5*abs((x*np.roll(y,-1)-y*np.roll(x,-1)).sum())
    for n in range(1,5):
        t=time.time();A=tiles(n);V=np.einsum('nij,kj->nki',A[:,:,:2],S)+A[:,None,:,2]
        # edge check: every inner unit edge shared by exactly two tiles
        E=Counter()
        for P in V:
            for i in range(14):
                a=tuple(np.round(P[i],3)+0.);b=tuple(np.round(P[(i+1)%14],3)+0.);E[min(a,b),max(a,b)]+=1
        c=Counter(E.values());ang=len(set(np.round(np.degrees(np.arctan2(A[:,1,0],A[:,0,0])))%360));fl=np.linalg.det(A[:,:,:2]).round().astype(int)
        print(n,len(A),'%.2fs'%(time.time()-t),'edges by number of tiles',dict(c),'orientations',ang,'handedness',set(fl),'area',area(S))
        np.save('spec.npy',V)
