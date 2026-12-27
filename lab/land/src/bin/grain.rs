//! E32, the second way: five direct tests for planted faults, each on tiles of
//! 128 m at the full 1 m of the ground. `grain 401-460 [faults]`: one line for each
//! world and fault, with the mean of the four worst tiles of each test.
use lab_land::{faults::plant, land, list};
use bf_worldgen::HeightMap;

fn tile(h: &HeightMap, x0: usize, z0: usize) -> [f32; 5] {
    let n = h.size;
    let y = |x: usize, z: usize| h.data[z * n + x];
    let (mut level, mut teeth, mut rough) = (0.0f32, 0.0f32, Vec::with_capacity(16384));
    let mut lap = vec![0.0f32; 128 * 128];
    let mut jump = [vec![0.0f32; 128], vec![0.0f32; 128]];
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for z in z0..z0 + 128 {
        for x in x0..x0 + 128 {
            let c = y(x, z);
            let near = [y(x - 1, z), y(x + 1, z), y(x, z - 1), y(x, z + 1)];
            lo = lo.min(c);
            hi = hi.max(c);
            // Exactly level with two neighbors, on land that is not a plain.
            level += f32::from(u8::from(near[1] == c && near[3] == c));
            let most = near.iter().fold(f32::MIN, |a, b| a.max(*b));
            teeth += f32::from(u8::from(c > most + 0.7));
            let l = c - 0.25 * near.iter().sum::<f32>();
            lap[(z - z0) * 128 + x - x0] = l.clamp(-0.3, 0.3);
            rough.push(l.abs());
            jump[0][x - x0] += (y(x + 1, z) - c).signum();
            jump[1][z - z0] += (y(x, z + 1) - c).signum();
        }
    }
    rough.sort_unstable_by(f32::total_cmp);
    // A lattice repeats. The tile is folded at each period from 4 to 16: all samples
    // with the same place in the period go into one mean, so the ground itself
    // cancels out and a lattice stays. Astronomers find pulsars in this way.
    let mean = lap.iter().sum::<f32>() / 16384.0;
    let var = lap.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / 16384.0 + 1e-9;
    let peak = (4..=16)
        .map(|k| {
            let mut fold = vec![(0.0f32, 0.0f32); k * k];
            for (i, v) in lap.iter().enumerate() {
                let f = &mut fold[i / 128 % k * k + i % 128 % k];
                f.0 += v - mean;
                f.1 += 1.0;
            }
            // 1 for ground with no period, large for a lattice.
            fold.iter().map(|f| f.0 * f.0 / f.1).sum::<f32>() / (k * k) as f32 / var
        })
        .fold(0.0, f32::max);
    // A seam: one line of samples all jump the same way, and its neighbors not.
    let seam = jump
        .iter()
        .flat_map(|j| (1..127).map(|i| (j[i] - 0.5 * (j[i - 1] + j[i + 1])).abs() / 128.0))
        .fold(0.0, f32::max);
    let hilly = ((hi - lo) / 12.0).min(1.0);
    [
        level / 16384.0 * hilly,
        teeth / 16384.0,
        // Smooth is bad, so the sign turns.
        -(rough[8192] + 1e-4).ln() * hilly - 20.0 * (1.0 - hilly),
        seam,
        peak,
    ]
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    for seed in list(&a[0]) {
        let (zone, _) = land(seed);
        for fault in 0..if a.len() > 1 { 6 } else { 1 } {
            let mut h = zone.heights.clone();
            if fault > 0 {
                plant(&mut h, fault, seed);
            }
            let t = std::time::Instant::now();
            let mut all: [Vec<f32>; 5] = Default::default();
            for j in 3..13 {
                for i in 3..13 {
                    // Water is level by nature.
                    let wet = (0..16).any(|k| zone.water.body_at_sample(i * 128 + 16 + 32 * (k % 4), j * 128 + 16 + 32 * (k / 4)).is_some());
                    if wet {
                        continue;
                    }
                    for (v, t) in all.iter_mut().zip(tile(&h, i * 128, j * 128)) {
                        v.push(t);
                    }
                }
            }
            let ms = t.elapsed().as_secs_f32() * 1000.0;
            print!("{seed} {fault} {ms:.0}");
            for v in &mut all {
                v.sort_unstable_by(|a, b| b.total_cmp(a));
                print!(" {:.5}", v.iter().take(4).sum::<f32>() / v.len().clamp(1, 4) as f32);
            }
            println!();
        }
    }
}
