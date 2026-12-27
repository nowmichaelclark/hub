// Test of an implicit stream power solver on a 1024x1024 grid with 2 m cells.
use std::time::Instant; use std::collections::BinaryHeap; use std::cmp::Reverse;
fn h2(x:i32,y:i32,s:u32)->u32{let mut h=s^(x as u32).wrapping_mul(0x85EBCA6B)^(y as u32).wrapping_mul(0xC2B2AE35).rotate_left(13);h^=h>>16;h=h.wrapping_mul(0x7FEB352D);h^=h>>15;h=h.wrapping_mul(0x846CA68B);h^=h>>16;h}
fn gn(x:f32,y:f32,s:u32)->f32{let (xf,yf)=(x.floor(),y.floor());let(ix,iy)=(xf as i32,yf as i32);let(fx,fy)=(x-xf,y-yf);
 let g=|a:i32,b:i32|{let t=(h2(a,b,s)>>28) as f32*std::f32::consts::PI/8.0;(t.cos(),t.sin())};
 let d=|a:i32,b:i32|{let v=g(ix+a,iy+b);v.0*(fx-a as f32)+v.1*(fy-b as f32)};
 let f=|t:f32|t*t*t*(t*(t*6.0-15.0)+10.0);let(u,v)=(f(fx),f(fy));
 let a=d(0,0);let b=d(1,0);let c=d(0,1);let e=d(1,1);((a+(b-a)*u)*(1.0-v)+(c+(e-c)*u)*v)*1.4142}
const NB:[(isize,isize,f32);8]=[(1,0,1.0),(-1,0,1.0),(0,1,1.0),(0,-1,1.0),(1,1,1.4142135),(-1,1,1.4142135),(1,-1,1.4142135),(-1,-1,1.4142135)];
fn key(h:f32)->i32{let b=h.to_bits() as i32;b^(((b>>31) as u32)>>1) as i32}
// Priority-flood that gives a receiver to each cell (toward the outlet) and an order, downstream first.
fn flood(z:&[f32],n:usize,rec:&mut [u32],len:&mut [f32],order:&mut Vec<u32>){
 let mut closed=vec![false;n*n];let mut q=BinaryHeap::with_capacity(n*8);order.clear();
 for i in 0..n{for c in [i,(n-1)*n+i,i*n,i*n+n-1]{if !closed[c]{closed[c]=true;rec[c]=c as u32;len[c]=1.0;q.push(Reverse((key(z[c]),c as u32)));}}}
 let s=n as isize; let mut lvl=z.to_vec();
 while let Some(Reverse((_,c)))=q.pop(){order.push(c);let(x,y)=((c as usize%n) as isize,(c as usize/n) as isize);
  // steepest already-popped neighbour would be better; first use the flood parent, then improve below
  for(dx,dy,d) in NB{let(a,b)=(x+dx,y+dy);if a<0||b<0||a>=s||b>=s{continue}let i=(b*s+a) as usize;if closed[i]{continue}closed[i]=true;rec[i]=c;len[i]=d;if lvl[i]<lvl[c as usize]{lvl[i]=lvl[c as usize]+0.02*(h2(i as i32,3,78)>>8) as f32/16777216.0}q.push(Reverse((key(lvl[i]),i as u32)));}}
 // steepest descent where the ground itself falls
 for y in 1..s-1{for x in 1..s-1{let i=(y*s+x) as usize;let mut best=0.0;for(dx,dy,d) in NB{let k=((y+dy)*s+x+dx) as usize;let g=(z[i]-z[k])/d*(0.35+(h2(i as i32,k as i32,77)>>8) as f32/16777216.0);if g>best&&lvl[i]<=z[i]{best=g;rec[i]=k as u32;len[i]=d;}}}}
}

fn up(z:&[f32],n:usize,seed:u32,dx:f32,rough:f32)->Vec<f32>{let m=n*2;(0..m*m).map(|i|{let(x,y)=(i%m,i/m);
 // jittered bilinear lookup, as in the analytical method, so that coarse river steps do not show
 let j=|k:u32|((h2(x as i32,y as i32,seed+k)>>8) as f32/16777216.0-0.5)*0.5;
 let(fx,fy)=(((x as f32-0.5)*0.5+j(1)).clamp(0.0,(n-1) as f32),((y as f32-0.5)*0.5+j(2)).clamp(0.0,(n-1) as f32));
 let(ix,iy)=((fx as usize).min(n-2),(fy as usize).min(n-2));let(u,v)=(fx-ix as f32,fy-iy as f32);
 let g=|a:usize,b:usize|z[(iy+b)*n+ix+a];(g(0,0)*(1.0-u)+g(1,0)*u)*(1.0-v)+(g(0,1)*(1.0-u)+g(1,1)*u)*v+rough*dx*(j(3))}).collect()}
fn arg(i:usize,d:f32)->f32{std::env::args().nth(i).and_then(|v|v.parse().ok()).unwrap_or(d)}
fn main(){let start=Instant::now();
 // args: uplift/K ratio, hillslope factor, critical slope, steps per level, out
 let (uk,hill,sc,per)=(arg(1,2.5),arg(2,20.0),arg(3,0.7),arg(4,12.0) as usize);
 let (m,h)=(0.45f32,0.6f32);let world=2048.0f32;let mut n=64usize;let mut dx=world/n as f32;
 let up_map=|x:f32,y:f32|{let v=gn(x/900.0,y/900.0,99)*0.5+0.5;0.15+1.2*v};
 let mut z:Vec<f32>=(0..n*n).map(|i|{let(x,y)=((i%n) as f32*dx/700.0,(i/n) as f32*dx/700.0);let mut a=0.5;let mut f=1.0;let mut v=0.0;for o in 0..4{v+=gn(x*f,y*f,7+o)*a;a*=0.5;f*=2.0}60.0*(v+1.0)}).collect();
 let mut order=vec![];let mut rec;let mut len;let mut area;
 loop{rec=vec![0u32;n*n];len=vec![1f32;n*n];area=vec![0f32;n*n];let t=Instant::now();
  let steps=if n<=256{per*3}else{per}; let mut last=0f64;
  for _ in 0..steps{flood(&z,n,&mut rec,&mut len,&mut order);
   area.fill(dx*dx);for &c in order.iter().rev(){let r=rec[c as usize];if r!=c{area[r as usize]+=area[c as usize]}}
   let kdt=4.0f32;last=0.0;
   for &c in order.iter(){let c=c as usize;let r=rec[c] as usize;if r==c{z[c]=0.0;continue}
    let l=len[c]*dx;let a=area[c].powf(m)+hill*area[c].powf(-h);let k=kdt*a/l;let u=uk*kdt*up_map((c%n) as f32*dx,(c/n) as f32*dx);
    let mut nz=(z[c]+u+k*z[r])/(1.0+k);nz=nz.min(z[r]+sc*l).max(z[r]+1e-3*l);last+=(nz-z[c]).abs() as f64;z[c]=nz}}
  println!("n {n:5} dx {dx:4.0} steps {steps} mean change of last step {:.2} m  {:.0} ms",last/(n*n) as f64,t.elapsed().as_secs_f64()*1e3);
   if std::env::var("NMAX").map(|v|v.parse::<usize>().unwrap()==n).unwrap_or(false){break}
 if n==1024{break} z=up(&z,n,5,dx,0.25);n*=2;dx*=0.5;}
 println!("total {:.2} s, one thread; highest point {:.0} m",start.elapsed().as_secs_f64(),z.iter().cloned().fold(0.0,f32::max));
 if let Ok(p)=std::env::var("RAWOUT"){std::fs::write(p,z.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();}
 flood(&z,n,&mut rec,&mut len,&mut order);
 // pits, slope-area regression, Hack, area exceedance
 let pits=|z:&[f32]|{let s=n as isize;let mut p=0;for y in 1..s-1{for x in 1..s-1{let i=(y*s+x) as usize;if NB.iter().all(|d|z[((y+d.1)*s+x+d.0) as usize]>=z[i]){p+=1}}}p};
 println!("pits {}",pits(&z));
 area.fill(1.0);let mut l=vec![0f32;n*n];for &c in order.iter().rev(){let c=c as usize;let r=rec[c] as usize;if r!=c{area[r]+=area[c];l[r]=l[r].max(l[c]+len[c])}}
 let reg=|pts:&Vec<(f64,f64)>|{let k=pts.len() as f64;let mx=pts.iter().map(|p|p.0).sum::<f64>()/k;let my=pts.iter().map(|p|p.1).sum::<f64>()/k;pts.iter().map(|p|(p.0-mx)*(p.1-my)).sum::<f64>()/pts.iter().map(|p|(p.0-mx).powi(2)).sum::<f64>()};
 let sa:Vec<_>=(0..n*n).filter(|&c|area[c]>50.0&&rec[c] as usize!=c&&z[c]-z[rec[c] as usize]>1e-4).map(|c|((area[c] as f64).ln(),(((z[c]-z[rec[c] as usize])/(len[c]*dx)) as f64).ln())).collect();
 let hk:Vec<_>=(0..n*n).filter(|&c|area[c]>50.0).map(|c|((area[c] as f64).ln(),(l[c] as f64).ln())).collect();
 let ex:Vec<_>=(4..12).map(|e|{let a=2f32.powi(e);(((a as f64).ln()),((area.iter().filter(|&&v|v>=a).count() as f64)/(n*n) as f64).ln())}).collect();
 println!("slope-area exponent {:.2}  Hack h {:.2}  area exceedance exponent {:.2}",reg(&sa),reg(&hk),reg(&ex));
 let mut buf=format!("P5\n{n} {n}\n255\n").into_bytes();for y in 0..n{for x in 0..n{let g=|a:usize,b:usize|z[b.min(n-1)*n+a.min(n-1)];let sx=(g(x+1,y)-g(x.saturating_sub(1),y))/(2.0*dx);let sy=(g(x,y+1)-g(x,y.saturating_sub(1)))/(2.0*dx);let q=(1.0+sx*sx+sy*sy).sqrt();let s=((0.6*-sx+0.6*-sy+0.55)/q).clamp(0.0,1.0);buf.push((s*255.0) as u8)}}
 std::fs::write(std::env::args().nth(5).unwrap_or("out.pgm".into()),buf).unwrap();
}
