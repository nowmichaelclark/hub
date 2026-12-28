//! E37: stairs in the ground that nobody planted. A stair is a line of samples on
//! which level treads and risers take turns: at least three treads of the same
//! height difference in 30 m.
//! `stairs 1-200 [plain] [faults]`: the share of the ground in stairs, its largest place,
//! the height of a riser there, and how much of it the bear can stand near.
use lab_land::{faults::plant, land, list};
use bf_worldgen::HeightMap;

/// For each sample: is it part of a stair along x or z?
pub fn stairs(h: &HeightMap) -> (Vec<u8>, Vec<f32>) {
    let n = h.size;
    let mut on = vec![0u8; n * n];
    let mut rise = vec![0.0f32; n * n];
    for way in 0..2 {
        let at = |line: usize, k: usize| if way == 0 { line * n + k } else { k * n + line };
        for line in 0..n {
            // The treads of this line: runs of 2 or more steps that are level,
            // each with its first and last sample.
            let y = |k: usize| h.data[at(line, k)];
            let mut treads: Vec<(usize, usize)> = Vec::new();
            let mut k = 0;
            while k + 1 < n {
                let from = k;
                while k + 1 < n && (y(k + 1) - y(k)).abs() < 0.012 {
                    k += 1;
                }
                if k - from >= 2 {
                    treads.push((from, k));
                }
                k += 1;
            }
            // Three risers in a row that go the same way over at most 3 samples each.
            for w in treads.windows(4) {
                let r: Vec<f32> = w.windows(2).map(|p| y(p[1].0) - y(p[0].1)).collect();
                let short = w.windows(2).all(|p| p[1].0 - p[0].1 <= 3);
                let same = r.iter().all(|v| v.abs() > 0.15 && v.signum() == r[0].signum());
                if short && same && w[3].1 - w[0].0 < 90 {
                    for k in w[0].0..=w[3].1 {
                        on[at(line, k)] = 1;
                        rise[at(line, k)] = r[1].abs();
                    }
                }
            }
        }
    }
    (on, rise)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let has = |w: &str| a.iter().any(|x| x == w);
    for seed in list(&a[0]) {
        let zone = if has("plain") {
            let r = bf_worldgen::recipe::ZoneRecipe::plain(seed, &Default::default());
            bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands)
        } else {
            land(seed).0
        };
        let kinds = if has("faults") { 0..2 } else { 0..1 };
        for fault in kinds {
            let mut h = zone.heights.clone();
            if fault > 0 {
                plant(&mut h, 1, seed);
            }
            let t = std::time::Instant::now();
            let (on, rise) = stairs(&h);
            let ms = t.elapsed().as_secs_f32() * 1000.0;
            // The fullest square of 32 m.
            let m = h.size / 32;
            let mut full = vec![0u32; m * m];
            let mut all = 0;
            for (i, v) in on.iter().enumerate() {
                let (x, z) = (i % h.size, i / h.size);
                let far = (x as f32 - 1024.0).hypot(z as f32 - 1024.0) > 600.0;
                if *v > 0 && !far {
                    full[z / 32 * m + x / 32] += 1;
                    all += 1;
                }
            }
            let mut order: Vec<usize> = (0..m * m).collect();
            order.sort_by_key(|i| std::cmp::Reverse(full[*i]));
            let squares = full.iter().filter(|c| **c > 340).count();
            print!(
                "{seed} fault {fault} {} ha {:.2} squares {squares} ms {ms:.0} |",
                zone.land.as_ref().map_or("plain", |l| l.kind.name()).replace(' ', "_"),
                all as f32 / 10_000.0
            );
            for o in &order[..3] {
                let (x, z) = (o % m * 32, o / m * 32);
                let mut r: Vec<f32> = (0..1024)
                    .map(|k| rise[(z + k / 32) * h.size + x + k % 32])
                    .filter(|r| *r > 0.0)
                    .collect();
                r.sort_by(f32::total_cmp);
                print!(" ({} {}) {:.2} rise {:.2}", x as i32 - 1008, z as i32 - 1008, full[*o] as f32 / 1024.0, r.get(r.len() / 2).unwrap_or(&0.0));
            }
            println!();
        }
    }
}
