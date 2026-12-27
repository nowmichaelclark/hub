//! What the dunes of a world are like, for the experiments.

use crate::quantile;
use bf_worldgen::highlands::Zone;

/// The sand of a zone in numbers: how deep it lies, and how steep the ground
/// is where it lies. `before` is the zone without its dunes.
pub fn describe(z: &Zone, before: &Zone) -> String {
    let n = z.heights.size;
    let wind = bf_worldgen::dunes::wind(z.seed);
    let (mut slope, mut up, mut down, mut deep) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for i in (0..n * (n - 1)).filter(|i| i % n < n - 1 && z.dunes.get(*i).is_some_and(|d| *d > 200)) {
        let h = &z.heights.data;
        let (dx, dz) = (h[i + 1] - h[i], h[i + n] - h[i]);
        let along = f64::from(dx * wind[0] + dz * wind[1]);
        slope.push(f64::from(dx.hypot(dz)));
        if along > 0.05 {
            up.push(along)
        } else if along < -0.05 {
            down.push(-along)
        }
        deep.push(f64::from(h[i] - before.heights.data[i]));
    }
    for v in [&mut slope, &mut up, &mut down, &mut deep] {
        v.sort_by(f64::total_cmp);
        v.push(*v.last().unwrap_or(&0.0));
    }
    // Steeper than 40 degrees: no loose sand lies so.
    let steep = slope.iter().filter(|s| **s > 0.84).count() as f64 / slope.len() as f64;
    format!(
        "sand on {:.1} ha | deep: half {:.1}, 99 % {:.1}, most {:.1} m | slope: half {:.2}, 99 % {:.2}, most {:.2}, over 40 degrees {:.3} % | up the wind side half {:.2}, behind half {:.2}, 9 in 10 {:.2}",
        slope.len() as f64 / 1e4, quantile(&deep, 0.5), quantile(&deep, 0.99), deep[deep.len() - 1],
        quantile(&slope, 0.5), quantile(&slope, 0.99), slope[slope.len() - 1], steep * 100.0,
        quantile(&up, 0.5), quantile(&down, 0.5), quantile(&down, 0.9)
    )
}

/// The plain of a zone from above, 700 m wide, lit from one side.
pub fn picture(z: &Zone, path: &str) {
    let Some(s) = z.sand_plain else { return };
    let (n, w) = (z.heights.size, 700usize);
    let from = |a: f32| (a as i64 + n as i64 / 2 - w as i64 / 2).clamp(0, (n - w) as i64) as usize;
    let (x0, z0) = (from(s.at[0]), from(s.at[1]));
    let v: Vec<f32> = (0..w * w).map(|i| z.heights.data[(z0 + i / w) * n + x0 + i % w]).collect();
    crate::relief(path, w, &v, 1.0);
}
