//! The laws of real rivers, measured on a ground (E4).

use bf_worldgen::evolve::{river_tree, step_m};

/// The laws of real rivers, measured on a ground.
#[derive(Clone, Copy, Debug, Default)]
pub struct Laws {
    /// Hack's exponent: main stream length against area. Rivers: 0.5 to 0.7.
    pub hack: f32,
    /// The exponent of the share of cells that drain more than an area. The
    /// Tanaro basin: 0.44.
    pub areas: f32,
    /// The slope against the area. Rivers: about -0.5.
    pub slope: f32,
    /// The part of the cells in closed hollows.
    pub hollow: f32,
    /// The water that the hollows hold, as a mean depth in meters.
    pub hollow_m: f32,
}

fn fit(points: &[(f64, f64)]) -> f32 {
    let n = points.len() as f64;
    let (sx, sy) = points.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
    let (mx, my) = (sx / n, sy / n);
    let (a, b) = points
        .iter()
        .fold((0.0, 0.0), |s, p| (s.0 + (p.0 - mx) * (p.1 - my), s.1 + (p.0 - mx).powi(2)));
    (a / b.max(1e-12)) as f32
}

/// Measures the laws between `lo` and `hi` square meters of area.
pub fn laws(z: &[f32], n: usize, cell: f32, lo: f32, hi: f32) -> Laws {
    let t = river_tree(z, n, cell);
    let mut long = vec![0.0f32; n * n];
    for &c in t.order.iter().rev() {
        let c = c as usize;
        let r = t.receiver[c] as usize;
        if r != c {
            long[r] = long[r].max(long[c] + step_m(c, r, n, cell));
        }
    }
    // Bins of the area, a third of a doubling wide.
    let bins = ((hi / lo).log2() * 3.0) as usize;
    let mut sum = vec![(0.0f64, 0.0f64, 0.0f64, 0usize); bins];
    let mut over = vec![0usize; bins];
    for c in 0..n * n {
        let a = t.area[c];
        let b = (a / lo).log2() * 3.0;
        for (k, o) in over.iter_mut().enumerate() {
            *o += usize::from(b >= k as f32);
        }
        let r = t.receiver[c] as usize;
        if b < 0.0 || b as usize >= bins || r == c || long[c] <= 0.0 {
            continue;
        }
        let s = &mut sum[b as usize];
        s.0 += f64::from(a).ln();
        s.1 += f64::from(long[c]).ln();
        s.2 += f64::from((z[c] - z[r]) / step_m(c, r, n, cell)).max(0.0);
        s.3 += 1;
    }
    let full: Vec<_> = sum.iter().filter(|s| s.3 >= 8).collect();
    let mean = |s: &(f64, f64, f64, usize), v: f64| v / s.3 as f64;
    let hack: Vec<_> = full.iter().map(|s| (mean(s, s.0), mean(s, s.1))).collect();
    let slope: Vec<_> = full.iter().map(|s| (mean(s, s.0), mean(s, s.2).max(1e-5).ln())).collect();
    let areas: Vec<_> = over
        .iter()
        .enumerate()
        .filter(|(_, o)| **o >= 8)
        .map(|(k, o)| (k as f64 / 3.0 * 2f64.ln(), (*o as f64).ln()))
        .collect();
    Laws {
        hack: fit(&hack),
        areas: -fit(&areas),
        slope: fit(&slope),
        hollow: t.flooded as f32 / (n * n) as f32,
        hollow_m: (t.flood_m3 / f64::from(cell * cell) / (n * n) as f64) as f32,
    }
}
