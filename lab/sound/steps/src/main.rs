//! steps bits N | steps cost | steps raw GROUND SPEED WEIGHT SEED COUNT (f32 to standard output)
use std::io::Write;
use std::time::Instant;
use steps::{BLOCK, GROUNDS, Step, step_bits};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize| a[i].parse::<f32>().unwrap();
    match a[0].as_str() {
        "bits" => for k in 0..n(1) as u32 { println!("{:08x}", step_bits(k % 6, 0.5 + (k % 37) as f32 * 0.2, 1.0, k)); },
        "cost" => for (i, g) in GROUNDS.iter().enumerate() {
            for speed in [0.7f32, 1.4, 5.0] {
                let (mut worst, mut all, mut long) = (0.0f64, 0.0, 0.0f64);
                for seed in 0..200 {
                    let mut least = f64::INFINITY;
                    for _ in 0..7 {
                        let t = Instant::now();
                        let mut s = Step::new(i, speed, 1.0, seed);
                        let mut out = [0.0f32; BLOCK];
                        let mut m = 1;
                        while s.add(&mut out) { m += 1; out = std::hint::black_box([0.0; BLOCK]); }
                        std::hint::black_box(out);
                        least = least.min(t.elapsed().as_secs_f64() * 1e3);
                        long = long.max((m * BLOCK) as f64 / 48.0);
                    }
                    worst = worst.max(least); all += least / 200.0;
                }
                println!("{:7} {speed:.1} m/s: {all:.4} ms a step, {worst:.4} at most; at most {long:.0} ms long", g.name);
            }
        },
        _ => {
            let mut w = std::io::stdout().lock();
            for k in 0..n(5) as u32 {
                let mut s = Step::new(n(1) as usize, n(2), n(3), n(4) as u32 + k);
                let mut v: Vec<f32> = Vec::new();
                loop { let mut out = [0.0f32; BLOCK]; let on = s.add(&mut out); v.extend(out); if !on { break; } }
                w.write_all(&(v.len() as u32).to_le_bytes()).unwrap();
                for x in v { w.write_all(&x.to_le_bytes()).unwrap(); }
            }
        }
    }
}
