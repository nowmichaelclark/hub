from gibbs_core import *
from scipy.spatial import cKDTree
import sys
for al,be,sig in ((-3,5,3.),(-3,20,3.),(-2,8,3.),(-1,8,3.),(0,8,2.),(-2,30,2.),(-1,15,2.),(0,30,2.),(1,30,2.),(-1,30,3.)):
    R=int(np.ceil(sig*2.6));D=12;halo=40
    a=tile(0,0,96,halo,D,al,be,sig,R,5);b=tile(0,0,96,halo+30,D,al,be,sig,R,5)
    P=np.argwhere(b);d=cKDTree(P).query(P,2)[0][:,1];rho=b.mean()
    print(f'alpha {al} beta {be} sigma {sig}: density {rho:.3f} spacing {rho**-.5:.1f} wrong points {(a!=b).sum()}/{b.sum()}  nn min/mean over spacing {d.min()*rho**.5:.2f} {d.mean()*rho**.5:.2f}',flush=True)
