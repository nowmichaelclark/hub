use std::time::Instant;use std::io::Write;
// plants as circles on a wrapped square; big ones shade small ones (asymmetric competition)
#[derive(Clone,Copy)]struct P{x:f32,y:f32,r:f32,s:u8,v:f32}
fn main(){let l=128f32;let years=200;let mut st=88172645463325252u64;let mut r=||{st^=st<<13;st^=st>>7;st^=st<<17;(st>>40)as f32/16777216.0};
 // species: max radius, growth per year, share of cover that kills, seeds per m2 of crown a year, throw distance
 let sp=[(3.2f32,0.12f32,0.55f32,0.01f32,9.0f32),(1.1,0.09,0.7,0.03,4.0),(0.45,0.08,0.8,0.12,2.0)];
 let mut a:Vec<P>=vec![];for s in 0..3u8{for _ in 0..[60,150,400][s as usize]{a.push(P{x:r()*l,y:r()*l,r:0.1,s,v:1.0})}}
 let t=Instant::now();let nc=32usize;let cs=l/nc as f32;
 for y in 0..years{
  let mut g=vec![vec![];nc*nc];for(i,p)in a.iter().enumerate(){g[(p.y/cs)as usize%nc*nc+(p.x/cs)as usize%nc].push(i as u32)}
  let old=a.clone();
  for p in a.iter_mut(){let(cx,cy)=((p.x/cs)as i32,(p.y/cs)as i32);let mut free=1.0f32;for dy in -2..=2{for dx in -2..=2{let c=(cy+dy).rem_euclid(nc as i32)as usize*nc+(cx+dx).rem_euclid(nc as i32)as usize;for &j in &g[c]{let q=&old[j as usize];if q.r<=p.r{continue}let ax=(q.x-p.x).abs();let ay=(q.y-p.y).abs();let ax=ax.min(l-ax);let ay=ay.min(l-ay);let d=(ax*ax+ay*ay).sqrt();
     // share of p covered by q, linear between touching and inside
     let c=((q.r+p.r-d)/(2.0*p.r)).clamp(0.0,1.0);free*=1.0-c*0.95;}}}
    let k=sp[p.s as usize];p.v=0.7*p.v+0.3*free;p.r+=k.1*p.v*(1.0-p.r/k.0)*(p.r*6.0).min(1.0);}
  let mut b=Vec::with_capacity(a.len());for p in &a{let k=sp[p.s as usize];let die=if p.v<1.0-k.2{0.5}else{0.006};if r()>=die{b.push(*p)}}
  let m=b.len();for i in 0..m{let p=b[i];let k=sp[p.s as usize];if p.r<0.35*k.0{continue}let mut e=k.3*3.14*p.r*p.r;while e>0.0{if r()<e{let an=r()*6.283;let d=k.4*r().sqrt();let(x,y)=((p.x+an.cos()*d).rem_euclid(l),(p.y+an.sin()*d).rem_euclid(l));let(cx,cy)=((x/cs)as i32,(y/cs)as i32);let mut ok=true;for dy in -1..=1{for dx in -1..=1{let c=(cy+dy).rem_euclid(nc as i32)as usize*nc+(cx+dx).rem_euclid(nc as i32)as usize;for &j in &g[c]{let q=&old[j as usize];let ax=(q.x-x).abs();let ay=(q.y-y).abs();let ax=ax.min(l-ax);let ay=ay.min(l-ay);if ax*ax+ay*ay<q.r*q.r*0.8{ok=false}}}}if ok{b.push(P{x,y,r:0.1,s:p.s,v:1.0});}}e-=1.0}}
  a=b;if y%40==39{let c=|s:u8|a.iter().filter(|p|p.s==s).count();let cov:f32=a.iter().map(|p|3.14*p.r*p.r).sum::<f32>()/(l*l);println!("year {} plants {} (tree {}, bush {}, herb {}) crowns/area {:.2} {:.2}s",y+1,a.len(),c(0),c(1),c(2),cov,t.elapsed().as_secs_f32());}}
 let mut o=std::fs::File::create("p.txt").unwrap();for p in a{writeln!(o,"{} {} {} {}",p.x,p.y,p.r,p.s).unwrap();}}
