use std::collections::BinaryHeap;use std::cmp::Reverse;use std::time::Instant;use std::io::{Read,Write};
fn cw(i:f32)->f32{let i=i.clamp(-0.45,0.45);((((280.5*i-58.7)*i-76.8)*i+51.9)*i+19.6)*i+2.5}
fn gcd(a:i32,b:i32)->i32{if b==0{a.abs()}else{gcd(b,a%b)}}
struct G{n:usize,l:f32,h:Vec<f32>,wear:Vec<f32>}
impl G{
 fn at(&self,x:f32,y:f32)->f32{let n=self.n;let(i,j)=(x as usize,y as usize);let(i2,j2)=((i+1).min(n-1),(j+1).min(n-1));let(f,g)=(x-i as f32,y-j as f32);(self.h[j*n+i]*(1.0-f)+self.h[j*n+i2]*f)*(1.0-g)+(self.h[j2*n+i]*(1.0-f)+self.h[j2*n+i2]*f)*g}
 // effort along one straight piece, sampled at every cell it passes
 fn seg(&self,x:i32,y:i32,i:i32,j:i32,len:f32,use_wear:bool)->f32{let k=i.abs().max(j.abs());let mut z=self.h[y as usize*self.n+x as usize];let mut c=0.0;let d=len/k as f32;for s in 1..=k{let t=s as f32/k as f32;let(px,py)=(x as f32+i as f32*t,y as f32+j as f32*t);let z2=self.at(px,py);let sl=(z2-z)/d;if sl.abs()>0.45{return f32::INFINITY}let mut q=d*(1.0+sl*sl).sqrt()*cw(sl);if use_wear{let w=self.wear[(py+0.5)as usize*self.n+(px+0.5)as usize];q*=1.0-0.45*w}c+=q;z=z2;}c}
 fn path(&self,s:usize,g:usize,k:i32,w:bool)->(f32,Vec<usize>){let n=self.n;let mut m=vec![];for j in -k..=k{for i in -k..=k{if(i!=0||j!=0)&&gcd(i,j)==1{m.push((i,j,((i*i+j*j)as f32).sqrt()*self.l));}}}
  let(gx,gy)=((g%n)as f32,(g/n)as f32);let cm=if w{0.93*0.55}else{0.93};let hh=|i:usize|{let(x,y)=((i%n)as f32-gx,(i/n)as f32-gy);(x*x+y*y).sqrt()*self.l*cm};
  let mut d=vec![f32::INFINITY;n*n];let mut p=vec![u32::MAX;n*n];let mut done=vec![false;n*n];let mut q=BinaryHeap::new();d[s]=0.0;q.push(Reverse((0u32,s as u32)));
  while let Some(Reverse((_,u)))=q.pop(){let u=u as usize;if done[u]{continue}done[u]=true;if u==g{break}let(x,y)=((u%n)as i32,(u/n)as i32);for &(i,j,len)in &m{let(x2,y2)=(x+i,y+j);if x2<14||y2<14||x2>=n as i32-14||y2>=n as i32-14{continue}let v=y2 as usize*n+x2 as usize;if done[v]{continue}let c=d[u]+self.seg(x,y,i,j,len,w);if c<d[v]{d[v]=c;p[v]=u as u32;q.push(Reverse(((c+hh(v)).to_bits(),v as u32)));}}}
  if d[g].is_infinite(){return(d[g],vec![])}let mut r=vec![g];while p[*r.last().unwrap()]!=u32::MAX{r.push(p[*r.last().unwrap()]as usize)}(d[g],r)}}
fn main(){let a:Vec<String>=std::env::args().collect();let n=512;let mut b=vec![];std::fs::File::open(&a[1]).unwrap().read_to_end(&mut b).unwrap();let h:Vec<f32>=b.chunks(4).map(|c|f32::from_le_bytes([c[0],c[1],c[2],c[3]])).collect();let mut g=G{n,l:4.0,h,wear:vec![0.0;n*n]};
 let pk=350*n+167;for (s,e,name)in[(256*n+20,pk,"to the top"),(40*n+30,470*n+480,"across")]{for k in[1,2,3,5]{let t=Instant::now();let(c,r)=g.path(s,e,k,false);let mut len=0.0;let mut up=0.0;for w in r.windows(2){let(x,y)=((w[0]%n)as f32-(w[1]%n)as f32,(w[0]/n)as f32-(w[1]/n)as f32);len+=(x*x+y*y).sqrt()*4.0;up+=(g.h[w[0]]-g.h[w[1]]).max(0.0);}println!("{name} mask {k}: effort {c:.0} length {len:.0} climb {up:.0} {:.3}s",t.elapsed().as_secs_f32());
   if k==3{let mut o=std::fs::File::create(format!("one_{}.txt",name.replace(' ',"_"))).unwrap();for i in r{writeln!(o,"{} {}",i%n,i/n).unwrap();}}}}
 // trails: 9 places, all pairs, three rounds; wear lowers the effort, unused trails fade
 let pl:Vec<usize>=[(30,40),(250,30),(480,60),(40,256),(270,250),(470,300),(60,470),(260,480),(480,470)].iter().map(|&(x,y)|y*n+x).collect();
 let t=Instant::now();for r in 0..4{let gg=&g;let ps:Vec<Vec<usize>>=std::thread::scope(|sc|{let mut hs=vec![];for i in 0..pl.len(){let pl=&pl;hs.push(sc.spawn(move||{let mut v=vec![];for j in i+1..pl.len(){v.push(gg.path(pl[i],pl[j],2,r>0).1)}v}));}hs.into_iter().flat_map(|h|h.join().unwrap()).collect()});
  let mut u=vec![0f32;n*n];for p in &ps{for w in p.windows(2){let(x0,y0,x1,y1)=((w[0]%n)as f32,(w[0]/n)as f32,(w[1]%n)as f32,(w[1]/n)as f32);let k=(x1-x0).abs().max((y1-y0).abs());let mut s=0.0;while s<k{let(x,y)=(x0+(x1-x0)*s/k,y0+(y1-y0)*s/k);u[(y+0.5)as usize*n+(x+0.5)as usize]+=1.0;s+=1.0}}}
  let cells=u.iter().filter(|&&v|v>0.0).count();let mut w2=vec![0f32;n*n];for i in 0..n*n{if u[i]>0.0{let(x,y)=((i%n)as i32,(i/n)as i32);for dy in -1..=1{for dx in -1..=1{let(x,y)=(x+dx,y+dy);if x>=0&&y>=0&&x<n as i32&&y<n as i32{let k=y as usize*n+x as usize;w2[k]=w2[k].max((u[i]/(u[i]+1.5))*if dx==0&&dy==0{1.0}else{0.6});}}}}}
  for i in 0..n*n{g.wear[i]=0.35*g.wear[i]+0.65*w2[i];}
  println!("round {r}: {} trails, {cells} cells of trail in all, {:.2}s",ps.len(),t.elapsed().as_secs_f32());let mut o=std::fs::File::create(format!("wear{r}.f32")).unwrap();for v in &u{o.write_all(&v.to_le_bytes()).unwrap();}}}
