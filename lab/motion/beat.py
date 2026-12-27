"""M2, landings on the beat: python3 beat.py PATH_OF_BENT_FABLES

The rule of src/beat.rs (commit 50ce9c1) in Python, and two changes to it, over
all scenes of the repo. Needs numpy."""
import json,glob,sys,re,numpy as np,collections
from concurrent.futures import ProcessPoolExecutor as E
FPS=30;MID=(1440.,1080.);GAP=8;LEAST=12.;CAP=600.;BEND=(.7,1.45);FIRST=.05+.035
class Track:
    def __init__(s):s.k=[]
    def fin(s):s.k.sort(key=lambda k:k[0]);s.t=np.array([k[0] for k in s.k]);return s
    def at(s,T,start):
        out=np.zeros((len(T),2));n=np.searchsorted(s.t,T,side="right") if s.k else np.zeros(len(T),int)
        for i,(t,j) in enumerate(zip(T,n)):
            t0,v0=(0.,start) if j==0 else (s.k[j-1][0],s.k[j-1][2])
            if j>=len(s.k) or s.k[j][0]-t0<=0 or s.k[j][1]=="step":out[i]=v0;continue
            t1,e,v1=s.k[j];p=min(1,max(0,(t-t0)/(t1-t0)));p=p*p*(3-2*p) if e=="inout" else p
            out[i]=(v0[0]+(v1[0]-v0[0])*p,v0[1]+(v1[1]-v0[1])*p)
        return out
two=lambda v:(v,v) if isinstance(v,(int,float)) else tuple(v)
def looks(d):
    n=int(d["length"]*FPS);T=np.arange(n)/FPS;C=Track();Z=Track()
    for k in d.get("camera") or []:
        if k.get("at") is not None:C.k.append((k["t"],k.get("ease","step"),k["at"]))
        if k.get("zoom") is not None:Z.k.append((k["t"],k.get("ease","step"),(k["zoom"],0)))
    cam=C.fin().at(T,MID);zo=Z.fin().at(T,(1.,0.))[:,0];by=collections.defaultdict(list)
    for k in d["keys"]:
        if k.get("part") is None:by[k["who"]].append(k)
    for m in d["cast"]:
        nm=m["name"]
        if re.fullmatch(r"(rain|snow|leaves|feathers|smoke|dust|splash)-\d+-\d+",nm):continue
        if not by[nm] and not(C.k or Z.k):continue
        M,R,S=Track(),Track(),Track()
        for k in by[nm]:
            e=k.get("ease","step")
            if k.get("move") is not None:M.k.append((k["t"],e,k["move"]))
            if k.get("turn") is not None:R.k.append((k["t"],e,(k["turn"],0)))
            if k.get("scale") is not None:S.k.append((k["t"],e,two(k["scale"])))
        mv,tu,sc=M.fin().at(T,(0,0)),R.fin().at(T,(0,0))[:,0],S.fin().at(T,(1,1));dep=m.get("depth",1.);z=zo**dep;s=two(m.get("scale") or 1.)
        P=np.empty((n,5))
        for a in(0,1):
            P[:,a]=z*(m["at"][a]+mv[:,a]-MID[a]-(cam[:,a]-MID[a])*dep)+MID[a];P[:,2+a]=400*z*sc[:,a]*np.sign(s[a])
        P[:,4]=5*tu;yield P
def hits(d,weigh,most=12):
    n=int(d["length"]*FPS);best=np.zeros(n);kind=np.zeros(n,int);raw=np.zeros(n)
    for P in looks(d):
        if n<3:break
        see=(P[:,0]>-600)&(P[:,0]<3480)&(P[:,1]>-600)&(P[:,1]<2760);ok=np.zeros(n,bool);ok[1:-1]=see[:-2]&see[1:-1]&see[2:]
        ch=np.zeros(n);ch[1:-1]=np.sqrt(((P[2:]-2*P[1:-1]+P[:-2])**2).sum(1));sp=np.sqrt((np.diff(P,axis=0)**2).sum(1))
        ch[~ok]=0;up=ch>best
        for i in np.nonzero(up)[0]:
            a,b=sp[i-1],sp[i] # before and after
            kind[i]=1 if b<.6*a else 2 if a<.6*b else 3 # slows, speeds up, turns
        best=np.maximum(best,ch)
    w=np.array([1,1,1/3,.6]) if weigh else np.ones(4)
    val=np.minimum(best,CAP if weigh else 1e9)*w[kind];top=min(val.max() if n else 0,CAP);o=sorted(range(n),key=lambda i:(-np.round(val[i]),-i));out=[]
    for i in o:
        if val[i]<max(.3*top,LEAST) or len(out)==most:break
        if all(abs(q-i)>=GAP for q in out):out.append(i)
    return [(i/FPS,kind[i],min(best[i],CAP)) for i in sorted(out)]
def half(b,t):h=30/b;return FIRST+max(0,round((t-FIRST)/h))*h
def fits(p,q):return q[0]>p[0] and q[1]>p[1] and BEND[0]<=(q[1]-p[1])/(q[0]-p[0])<=BEND[1]
def bend(H,b,L):
    out=[(0.,0.)]
    for t,*_ in H:
        p=(t,half(b,t))
        if t>out[-1][0]+.05 and fits(out[-1],p) and fits(p,(L,L)):out.append(p)
    return out+[(L,L)]
def best_bend(H,b,L):
    """The set of hits with the most weight that the clock allows, by dynamic programming over at most 12 hits."""
    N=[(0.,0.,0.)]+[(t,half(b,t),(1,1,1/3,.6)[k]) for t,k,_ in H]+[(L,L,0.)];V=[0.]+[-1.]*(len(N)-1);B=[0]*len(N)
    for j in range(1,len(N)):
        for i in range(j):
            if V[i]>=0 and N[j][0]>N[i][0]+.05 and fits(N[i],N[j]) and V[i]+N[j][2]>V[j]+1e-9:V[j]=V[i]+N[j][2];B[j]=i
    if V[-1]<0:return [(0.,0.),(L,L)]
    j=len(N)-1;o=[N[j][:2]]
    while j:j=B[j];o.append(N[j][:2])
    return o[::-1]
def bent(P,t):return float(np.interp(t,[p[0] for p in P],[p[1] for p in P]))
def one(p):
    try:d=json.load(open(p))
    except Exception:return None
    if not isinstance(d,dict) or "cast" not in d or "keys" not in d:return None
    L=d["length"]-1/d.get("drawn_fps",30);A=hits(d,False);W=hits(d,True);ALL=hits(d,False,10**6)
    mus=d.get("music");m=re.search(r"bpm=(\d+)\b",mus.get("request","")) if mus else None;out=[]
    for b in([float(m[1])] if m else [])+[72.,90.,108.,126.]:
        R={"unbent":[(0.,0.),(L,L)],"now":bend(A,b,L),"weights, same search":bend(W,b,L),"now's hits, best set":best_bend([(t,1,s) for t,k,s in A],b,L),"weights, best set":best_bend(W,b,L)}
        for n,P in R.items():
            S=[bent(P,t)-t for t in np.linspace(0,L,50)];q=[(k,abs(bent(P,t)-half(b,bent(P,t)))<=.05) for t,k,_ in ALL]
            out.append((bool(m) and b==float(m[1]),b,n,sum(k==1 for k,_ in q),sum(o for k,o in q if k==1),sum(k==2 for k,_ in q),sum(o for k,o in q if k==2),np.mean(np.abs(S)),len(P)-2))
    return out
if __name__=="__main__":
    F=sorted(glob.glob(sys.argv[1]+"/scenes/**/*.json",recursive=True))
    with E(4) as x:R=[r for r in x.map(one,F,chunksize=4) if r]
    print(len(R),"scenes")
    for own in(True,False):
        print("at the scene's own tempo" if own else "at 72, 90, 108 and 126 beats a minute")
        for n in("unbent","now","weights, same search","now's hits, best set","weights, best set"):
            v=[q for r in R for q in r if q[2]==n and q[0]==own];s=np.array([[q[i] for i in(3,4,5,6)] for q in v]).sum(0)
            print(f"  {n:24s} landings on a half beat {s[1]/s[0]:.3f} of {s[0]}, starts {s[3]/s[2]:.3f} of {s[2]}, hits put on {np.mean([q[8] for q in v]):.2f}, mean shift {1000*np.mean([q[7] for q in v]):.0f} ms")
