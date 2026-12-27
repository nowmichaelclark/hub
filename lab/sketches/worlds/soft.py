import numpy as np
from PIL import Image,ImageDraw
def bez(p,q,a,b,n=24):
    t=np.linspace(0,1,n)[:,None];return (1-t)**3*p+3*(1-t)**2*t*(p+a)+3*(1-t)*t*t*(q+b)+t**3*q
def cells(kind,R):
    out=[];h=.75
    for j in range(-1,R):
        for i in range(-1,R*2):
            if kind=='sq':
                p=[np.array(v,float) for v in ((i,j),(i+1,j),(i+1,j+1),(i,j+1))];up=np.array([0,h])
                # right-going edges leave upward, left-going edges leave downward
                lo=bez(p[0],p[1],up,-up);hi=bez(p[3],p[2],up,-up);out.append(np.r_[lo,hi[::-1]])
            else:
                s=3**.5/2;c=np.array([i*2*s+(j%2)*s,j*1.5]);v=[c+np.array([np.cos(a),np.sin(a)]) for a in np.radians([-150,-90,-30,30,90,150])];k=np.array([0,.6])
                # vertical edges straight; the two slanted edges of each node leave along the vertical, away from it
                e=[bez(v[0],v[1],-k*0+np.array([0,-.6]),np.array([0,.6])),bez(v[1],v[2],np.array([0,.6]),np.array([0,-.6])),np.array([v[2],v[3]]),bez(v[3],v[4],np.array([0,.6]),np.array([0,-.6])),bez(v[4],v[5],np.array([0,-.6]),np.array([0,.6])),np.array([v[5],v[0]])]
                out.append(np.concatenate(e))
    return out
o=Image.new('RGB',(2064,1024),(255,255,255));rng=np.random.default_rng(2)
for m,(k,S) in enumerate((('sq',190),('hex',120))):
    im=Image.new('RGB',(1024,1024),(70,50,45));d=ImageDraw.Draw(im)
    for P in cells(k,8):
        b=rng.integers(-18,18);d.polygon([tuple(v) for v in P*S+[40,40]],fill=(205+b,150+b,120+b),outline=(80,50,40),width=5)
    o.paste(im,(m*1040,0))
o.resize((1032,512),1).save('soft.png')
