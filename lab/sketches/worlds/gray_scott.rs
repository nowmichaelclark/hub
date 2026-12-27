use std::time::Instant;use std::io::Write;
fn main(){let a:Vec<String>=std::env::args().collect();let (f,k):(f32,f32)=(a[1].parse().unwrap(),a[2].parse().unwrap());let n:usize=a[3].parse().unwrap();let steps:usize=a[4].parse().unwrap();
 let (du,dv)=(0.16f32,0.08f32);let mut u=vec![1f32;n*n];let mut v=vec![0f32;n*n];let mut s=12345u32;let mut r=||{s^=s<<13;s^=s>>17;s^=s<<5;s as f32/4294967296.0};
 for _ in 0..n*n/600{let(x,y)=((r()*n as f32)as usize,(r()*n as f32)as usize);for j in 0..5{for i in 0..5{let p=((y+j)%n)*n+(x+i)%n;u[p]=0.5;v[p]=0.25+0.1*r();}}}
 let t=Instant::now();let mut u2=u.clone();let mut v2=v.clone();
 for st in 0..steps{ let mut mx=0f32;
  for y in 0..n{let ym=((y+n-1)%n)*n;let yp=((y+1)%n)*n;let y0=y*n;
   let (ua,ub,uc)=(&u[ym..ym+n],&u[y0..y0+n],&u[yp..yp+n]);let (va,vb,vc)=(&v[ym..ym+n],&v[y0..y0+n],&v[yp..yp+n]);let uo=&mut u2[y0..y0+n];let vo=&mut v2[y0..y0+n];
   let g=|x:usize,l:usize,q:usize|{let lu=ua[x]+uc[x]+ub[l]+ub[q]-4.0*ub[x];let lv=va[x]+vc[x]+vb[l]+vb[q]-4.0*vb[x];let w=ub[x]*vb[x]*vb[x];(ub[x]+du*lu-w+f*(1.0-ub[x]),vb[x]+dv*lv+w-(f+k)*vb[x])};
   (uo[0],vo[0])=g(0,n-1,1);(uo[n-1],vo[n-1])=g(n-1,n-2,0);
   let m=n-2;let(a1,b0,b1,b2,c1)=(&ua[1..1+m],&ub[..m],&ub[1..1+m],&ub[2..2+m],&uc[1..1+m]);let(d1,e0,e1,e2,f1)=(&va[1..1+m],&vb[..m],&vb[1..1+m],&vb[2..2+m],&vc[1..1+m]);let(p,q)=(&mut uo[1..1+m],&mut vo[1..1+m]);
   for x in 0..m{let w=b1[x]*e1[x]*e1[x];p[x]=b1[x]+du*(a1[x]+c1[x]+b0[x]+b2[x]-4.0*b1[x])-w+f*(1.0-b1[x]);q[x]=e1[x]+dv*(d1[x]+f1[x]+e0[x]+e2[x]-4.0*e1[x])+w-(f+k)*e1[x];}}
  std::mem::swap(&mut u,&mut u2);std::mem::swap(&mut v,&mut v2);
  if (st+1)%2000==0{for i in 0..n*n{mx=mx.max((v[i]-v2[i]).abs());}eprintln!("step {} change {:.6} t {:.2}s",st+1,mx,t.elapsed().as_secs_f32());}}
 let mut o=std::fs::File::create(&a[5]).unwrap();write!(o,"P5\n{} {}\n255\n",n,n).unwrap();o.write_all(&v.iter().map(|&x|(x*2.6*255.0).min(255.0)as u8).collect::<Vec<_>>()).unwrap();}
