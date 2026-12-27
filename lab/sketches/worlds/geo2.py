from geo import *
import time
def sh(h,c,L=5):
    g=geo(h,c,L);return np.array([(g==k).mean() for k in W])
d=np.load('/usr/local/lib/python3.13/dist-packages/matplotlib/mpl-data/sample_data/jacksboro_fault_dem.npz')['elevation'].astype(float)
R=sh(d,85);tv=lambda a:50*abs(a-R).sum()
Q=[sh(d[i:i+172,j:j+200],85) for i in (0,172) for j in (0,200)]
print('quarters of the real map vs whole: ',['%.0f'%tv(q) for q in Q])
for k in range(1,5):
    e=np.fromfile(f'path/e{k}.f32','<f4').reshape(512,512);print('eroded',k,'%.0f'%tv(sh(e,4)),'relief %.0f'%np.ptp(e))
for b in (1.,1.6,2.,2.4,3.): print('noise, spectrum slope',b,['%.0f'%tv(sh(fbm(512,b,s)*80,4)) for s in range(3)])
t=time.time();sh(e,4);print('%.2f s for 512x512'%(time.time()-t));np.set_printoptions(precision=3,suppress=True);print(list(W));print(R)
