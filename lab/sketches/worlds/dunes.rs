use std::time::Instant;use std::io::Write;
// Werner 1995: slabs of height 1/3 cell, hop 5, ps .6 pns .4, shadow 15 deg, repose 30 deg (<=1 slab... tan30*3=1.73 slabs per cell), wraps
struct W{n:usize,h:Vec<i32>}
impl W{
 fn shadow(&self,x:usize,y:usize)->bool{let n=self.n;let z=self.h[y*n+x];let r=&self.h[y*n..y*n+n];for d in 1..60usize{let q=r[(x+n-d)%n];/* rise 0.268*3=0.804 slabs per cell */ if (q-z) as f32>0.804*d as f32{return true}}false}
 fn nb(&self,x:usize,y:usize,k:usize)->usize{let n=self.n;match k{0=>y*n+(x+1)%n,1=>((y+1)%n)*n+x,2=>y*n+(x+n-1)%n,_=>((y+n-1)%n)*n+x}}
 fn add(&mut self,mut x:usize,mut y:usize,k0:usize){let n=self.n;loop{let i=y*n+x;let mut b=i;let mut bh=self.h[i]-1;for k in 0..4{let j=self.nb(x,y,(k+k0)&3);if self.h[j]<bh{bh=self.h[j];b=j}}if b==i||self.h[i]+1-self.h[b]<=2{self.h[i]+=1;return}x=b%n;y=b/n;}}
 fn sub(&mut self,mut x:usize,mut y:usize,k0:usize){let n=self.n;loop{let i=y*n+x;let mut b=i;let mut bh=self.h[i]+1;for k in 0..4{let j=self.nb(x,y,(k+k0)&3);if self.h[j]>bh{bh=self.h[j];b=j}}if b==i||self.h[b]-(self.h[i]-1)<=2{self.h[i]-=1;return}x=b%n;y=b/n;}}}
fn main(){let a:Vec<String>=std::env::args().collect();let n:usize=a[1].parse().unwrap();let t_end:usize=a[2].parse().unwrap();let sand:f32=a[3].parse().unwrap();let two:usize=a[5].parse().unwrap();
 let mut s0=9871u64;let mut r=||{s0^=s0<<13;s0^=s0>>7;s0^=s0<<17;s0};let mut w=W{n,h:vec![0;n*n]};for _ in 0..(sand*(n*n)as f32)as usize{let i=(r()>>20)as usize%(n*n);w.h[i]+=1;}
 let t=Instant::now();
 for e in 0..t_end{let dy:i32=if two>0{if (e/two)%2==0{2}else{-2}}else{0};let hx=if two>0{6-4}else{5};let(hx,dy)=if two>0{(hx,dy*3)}else{(hx,0)};
  for _ in 0..n*n{let v=r();let i=(v>>20)as usize%(n*n);if w.h[i]==0{continue}let(mut x,mut y)=(i%n,i/n);if two==0&&w.shadow(x,y){continue}
   w.sub(x,y,(v&3)as usize);
   loop{x=(x+hx)%n;y=((y as i32+dy+n as i32)as usize)%n;let j=y*n+x;let p=if w.h[j]>0{0.6}else{0.4};if (two==0&&w.shadow(x,y))||(r()>>40)as f32/16777216.0<p{w.add(x,y,(v>>2&3)as usize);break}}}}
 let mx=*w.h.iter().max().unwrap();println!("n {} t {} {:.2}s highest {} slabs, bare {:.0}%",n,t_end,t.elapsed().as_secs_f32(),mx,w.h.iter().filter(|&&v|v==0).count()as f32/(n*n)as f32*100.0);
 let mut o=std::fs::File::create(&a[4]).unwrap();for v in w.h{o.write_all(&(v as f32*2.0/3.0).to_le_bytes()).unwrap();}}
