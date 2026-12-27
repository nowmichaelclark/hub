"""M1, leaves: python3 leaves.py            the numbers
             python3 leaves.py PATH_OF_BENT_FABLES OUT    a clip and a sheet

Needs numpy, Pillow, ffmpeg and `cargo build --release` in leaves/."""
import glob,json,os,random,subprocess,sys
from pathlib import Path
import numpy as np
B=Path(__file__).parent/"leaves/target/release/leaves"
def keys(kind,seed,n,sec,fps,far=12):
    K={}
    for l in subprocess.run([B,kind,str(seed),str(n),str(sec),str(fps),str(far)],capture_output=True,text=True).stdout.split("\n"):
        if l:
            i,*v=l.split();K.setdefault(int(i),[]).append([float(x) for x in v])
    return K
def pose(k,t):
    k=np.array(k);i=np.searchsorted(k[:,0],t,side="right")-1
    if i<0:return None
    if i>=len(k)-1 or k[i+1,4]:return k[i,1:4] if t-k[i,0]<.01 else None
    u=(t-k[i,0])/(k[i+1,0]-k[i,0]);return k[i,1:4]*(1-u)+k[i+1,1:4]*u
from PIL import Image,ImageDraw
A=sys.argv[1]+"/assets/" if len(sys.argv)>1 else "";N=["leaves-maple/props/m1","leaves-scarlet-oak/props/o1","leaves-sweetgum/props/g1","leaves-birch/props/b2","leaves-tulip-poplar/props/t1","leaves-maple/props/m2"]
def pic(n):
    r=json.load(open(A+n+".rig.json"));d=os.path.dirname(A+n);p=r["parts"][0];im=Image.open(os.path.join(d,p.get("image") or p.get("png") or p.get("file"))).convert("RGBA");return im.crop(im.getbbox())
S=.25;L=[]
for n in N if A else []:
    im=pic(n);h=int(170*S);L.append(im.resize((max(1,int(im.width*h/im.height)),h),Image.LANCZOS))
W,H=int(2880*S),int(2160*S)
def put(c,im,p,al=1):
    r=im.rotate(p[2] if 0 else -p[2],expand=True,resample=Image.BICUBIC)
    if al<1:
        a=np.array(r);a[...,3]=(a[...,3]*al).astype("u1");r=Image.fromarray(a)
    c.alpha_composite(r,(max(-9999,int(p[0]*S-r.width/2)),0)) if 0 else c.paste(r,(int(p[0]*S-r.width/2),int(p[1]*S-r.height/2)),r)
def frame(K,t):
    c=Image.new("RGBA",(W,H),(255,255,255,255))
    for i,k in K.items():
        p=pose(k,t)
        if p is not None:put(c,L[i%6],p)
    return c
def numbers():
    for far in(12,20,30):
        out={}
        for kind in("now","fall"):
            nk=0;falls=0;r=[];sd=[];turn=[];ratio=[];dur=0;turn15=[]
            for seed in range(12):
                K=keys(kind,seed,16,20,30,far)
                for k in K.values():
                    nk+=len(k);falls+=sum(x[4] for x in k);P=[pose(k,t) for t in np.arange(0,20,1/30)]
                    seg=[]
                    for p in P+[None]:
                        if p is None or(seg and abs(p-seg[-1])[1]>400):
                            if len(seg)>45:
                                q=np.array(seg);v=np.diff(q[:,:2],axis=0)*30;s=np.linalg.norm(v,axis=1);r.append((v[:,1]<0).mean());sd.append(v[:,1].std()/v[:,1].mean());ratio.append(np.percentile(s,95)/max(1,np.percentile(s,5)));turn.append(abs(np.diff(q[:,2])).max());turn15.append(abs(q[2:,2]-q[:-2,2]).max());dur+=len(q)/30
                            seg=[]
                        if p is not None:seg.append(p)
            print(far,kind,"keys a leaf a second",round(nk/dur,2),"rising",np.mean(r).round(3),"sd of fall speed/mean",np.mean(sd).round(2),"speed 95th/5th pct, median",np.median(ratio).round(1),"largest turn a drawing at 30/s and 15/s, 95th pct",np.percentile(turn,95).round(0),np.percentile(turn15,95).round(0))
def draw():
    OUT=sys.argv[2]+"/";s=3;Kn=keys("now",s,16,12,30);Kf=keys("fall",s,16,12,30,20)
    left=random.SystemRandom().random()<.5 # is the present rule on the left?
    X,Y=(Kn,Kf) if left else (Kf,Kn)
    ff=subprocess.Popen(["ffmpeg","-y","-v","error","-f","rawvideo","-pix_fmt","rgb24","-s",f"{2*W+20}x{H}","-r","30","-i","-","-c:v","libx264","-pix_fmt","yuv420p","-crf","20","-movflags","+faststart",OUT+"Leaves side by side.mp4"],stdin=subprocess.PIPE)
    for f in range(330):
        c=Image.new("RGB",(2*W+20,H),(120,120,120))
        c.paste(frame(X,f/30).convert("RGB"),(0,0));c.paste(frame(Y,f/30).convert("RGB"),(W+20,0));ff.stdin.write(c.tobytes())
    ff.stdin.close();ff.wait()
    # one leaf at a time, every sixth drawing
    c=Image.new("RGBA",(2*W+20,H),(255,255,255,255))
    for side,(kind,K) in enumerate((("now",keys("now",s,16,12,30)),("fall",keys("fall",s,16,12,30,20)))):
        x0=side*(W+20);j=0
        for i in range(16):
            k=np.array(K[i]);st=[a for a in range(len(k)) if k[a,4] and k[a,0]>=0 and k[a,2]<-100]
            if not st or j>=3:continue
            a=st[0];q=[];t=k[a,0]
            while (p:=pose(K[i],t)) is not None and t<k[a,0]+6 and len(q)<60:
                if q and p[1]<q[-1][1]-400:break
                q.append(p);t+=.1
            q=np.array(q);tile=Image.new("RGBA",(W//3,H),(255,255,255,255));mid=q[:,0].mean()
            for p in q:put(tile,L[i%6],(p[0]-mid+W/3/S/2,p[1],p[2]))
            c.paste(tile,(x0+j*W//3,0));j+=1
    ImageDraw.Draw(c).line([(W+10,0),(W+10,H)],fill=(120,120,120),width=4);c.convert("RGB").save(OUT+"Leaves, one at a time.png");print("now on the left" if left else "now on the right")
if __name__=="__main__":draw() if A else numbers()
