//! The caves of the game on a grid, for the experiments.

use crate::ms;
use crate::space::{clearance2, Grid};
use bf_worldgen::caves::{CaveSystem, Caves, EdgeKind};
use bf_worldgen::heightmap::HeightMap;

/// The cells of a box: air in the ground, rock, and the clearance (squared,
/// in cells). The open sky is neither air nor rock.
pub struct Look {
    pub air: Vec<bool>,
    pub rock: Vec<bool>,
    pub d2: Vec<i32>,
    /// The time of the game's field in it.
    pub fill_ms: f64,
}

/// The air and the clearance of a box, from the game's field.
pub fn look(caves: &Caves, h: &HeightMap, g: &Grid, reach_m: f32) -> Look {
    let (n, step, lo) = (g.n, g.step, g.origin);
    let mut v = Vec::new();
    let (t, ()) = ms(|| caves.fill_cave(lo, step, n, &mut v));
    let tops: Vec<f32> = (0..n[2])
        .flat_map(|z| (0..n[0]).map(move |x| (x, z)))
        .map(|(x, z)| h.sample_world(lo[0] + x as f32 * step, lo[2] + z as f32 * step))
        .collect();
    let mut air = vec![false; v.len()];
    let mut rock = vec![false; v.len()];
    for (i, w) in v.iter().enumerate() {
        let c = g.cell(i);
        let under = lo[1] + c[1] as f32 * step < tops[c[0] + c[2] * n[0]];
        air[i] = under && *w < 0.0;
        rock[i] = under && *w >= 0.0;
    }
    let d2 = clearance2(g, &rock, (reach_m / step).ceil() as i32);
    Look { air, rock, d2, fill_ms: t }
}

/// The cell of air with the most room near a point.
pub fn best(g: &Grid, air: &[bool], d2: &[i32], p: [f32; 3], r: f32) -> Option<usize> {
    let c = g.near(p)?;
    let k = (r / g.step).ceil() as i64;
    let mut best: Option<usize> = None;
    for z in -k..=k {
        for y in -k..=k {
            for x in -k..=k {
                let q = [c[0] as i64 + x, c[1] as i64 + y, c[2] as i64 + z];
                if (0..3).any(|a| q[a] < 0 || q[a] >= g.n[a] as i64) {
                    continue;
                }
                let i = g.index(q.map(|v| v as usize));
                if air[i] && best.is_none_or(|b| d2[i] > d2[b]) {
                    best = Some(i);
                }
            }
        }
    }
    best
}

/// The game's check of the ways (`audit/ways.rs`) for one system: how many
/// tunnels have a part with no air near the middle, and the longest part.
pub fn closed_tunnels(caves: &Caves, system: usize, h: &HeightMap) -> (usize, f32) {
    let (mut shut, mut longest) = (0, 0);
    for e in caves.systems[system].edges.iter().filter(|e| e.kind == EdgeKind::Tunnel) {
        let (mut most, mut run) = (0, 0);
        for (w, r) in e.path.windows(2).zip(e.radii.windows(2)) {
            let d: [f32; 3] = std::array::from_fn(|a| w[1][a] - w[0][a]);
            let flat = d[0].hypot(d[2]).max(1e-3);
            let side = [-d[2] / flat, d[0] / flat];
            let n = (flat.hypot(d[1]) / 0.5).ceil().max(1.0) as i32;
            for k in 0..n {
                let t = k as f32 / n as f32;
                let p: [f32; 3] = std::array::from_fn(|i| w[0][i] + d[i] * t);
                let ring = (r[0] + (r[1] - r[0]) * t) * 0.6;
                let open = (0..9).any(|i| {
                    let (a, u) = ((i % 3 - 1) as f32 * ring, (i / 3 - 1) as f32 * ring);
                    let q = [p[0] + side[0] * a, p[1] + u, p[2] + side[1] * a];
                    q[1] >= h.sample_world(q[0], q[2]) || caves.cave_value(q) < 0.0
                });
                run = if open { 0 } else { run + 1 };
                most = most.max(run);
            }
        }
        shut += (most > 0) as usize;
        longest = longest.max(most);
    }
    (shut, longest as f32 * 0.5)
}

/// The bounds of all air of a system, with a margin of rock.
pub fn bounds(s: &CaveSystem) -> ([f32; 3], [f32; 3]) {
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    let mut put = |p: [f32; 3], r: f32| {
        for a in 0..3 {
            lo[a] = lo[a].min(p[a] - r - 9.0);
            hi[a] = hi[a].max(p[a] + r + 9.0);
        }
    };
    for n in &s.nodes {
        put(n.pos, n.radius_m.max(n.half_height_m));
    }
    for e in &s.edges {
        for (p, r) in e.path.iter().zip(&e.radii) {
            put(*p, *r);
        }
    }
    for f in &s.air {
        let (a, b) = f.duct.bounds();
        put(a, 0.0);
        put(b, 0.0);
    }
    lo[1] = lo[1].min(s.lowest_y - 6.0);
    (lo, hi)
}
