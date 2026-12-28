//! E38: does the bare rock of the ground repeat in rows? `rows 1-80`: for each world
//! with beds of rock, the share of its tiles of 64 m that agree with themselves
//! 3 to 14 m further along a direction of the cracks, and how much.
use lab_land::list;
use bf_worldgen::geology::Rock;
use bf_worldgen::recipe::{Base, ZoneRecipe};

fn main() {
    for seed in list(&std::env::args().nth(1).unwrap()) {
        let r = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
        let Some(g) = r.highlands.geology.clone() else { continue };
        if !matches!(g.rock, Rock::Limestone | Rock::Sandstone | Rock::Quartzite | Rock::Gypsum | Rock::Ironstone) {
            continue;
        }
        let t = std::time::Instant::now();
        let z = bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands);
        let s = t.elapsed().as_secs_f32();
        let h = &z.heights;
        let n = h.size;
        // The small shapes: each sample less the mean of four around it.
        let mut lap = vec![0.0f32; n * n];
        for y in 3..n - 3 {
            for x in 3..n - 3 {
                let c = y * n + x;
                let q = h.data[c] - 0.25 * (h.data[c - 3] + h.data[c + 3] + h.data[c - 3 * n] + h.data[c + 3 * n]);
                lap[c] = q.clamp(-0.8, 0.8);
            }
        }
        let at = |x: f32, y: f32| {
            let (i, j) = (x as usize, y as usize);
            let (u, v) = (x - i as f32, y - j as f32);
            let c = j * n + i;
            (lap[c] * (1.0 - u) + lap[c + 1] * u) * (1.0 - v) + (lap[c + n] * (1.0 - u) + lap[c + n + 1] * u) * v
        };
        let mut all: Vec<(f32, [i32; 2])> = Vec::new();
        for tz in 0..18 {
            for tx in 0..18 {
                let (x0, z0) = (448 + tx * 64, 448 + tz * 64);
                let mut var = 0.0;
                let mut steep = 0;
                for y in z0..z0 + 64 {
                    for x in x0..x0 + 64 {
                        var += lap[y * n + x].powi(2);
                        steep += usize::from((h.data[y * n + x + 6] - h.data[y * n + x - 6]).abs() > 9.0);
                    }
                }
                // Not on cliffs, and only where the ground has small shapes.
                if var / 4096.0 < 0.01 || steep > 400 {
                    continue;
                }
                let mut best = 0.0f32;
                for d in g.joints {
                    let mut last = 1.0;
                    let mut fell = false;
                    for lag in 6..=28 {
                        let m = lag as f32 * 0.5;
                        let mut sum = 0.0;
                        for y in (z0..z0 + 64).step_by(2) {
                            for x in (x0..x0 + 64).step_by(2) {
                                sum += lap[y * n + x] * at(x as f32 + d[0] * m, y as f32 + d[1] * m);
                            }
                        }
                        let c = 4.0 * sum / var;
                        // The first hill of the curve is the shape itself: a
                        // row shows as a hill after a low.
                        fell |= c < 0.05;
                        if fell {
                            best = best.max(c);
                        }
                        last = c;
                    }
                    let _ = last;
                }
                all.push((best, [x0 as i32 - 992, z0 as i32 - 992]));
            }
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        let rows = all.iter().filter(|a| a.0 > 0.3).count();
        println!("{seed} {} tiles {} rows {rows} worst {:.2} at {:?} middle {:.2} land_s {s:.2}",
            g.rock.name(), all.len(), all.first().map_or(0.0, |a| a.0), all.first().map_or([0, 0], |a| a.1), all.get(all.len() / 2).map_or(0.0, |a| a.0));
    }
}
