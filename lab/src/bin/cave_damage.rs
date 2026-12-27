//! E11: caves damaged on purpose. Which check notices?
//!
//!     cargo run --release --bin cave_damage -- 1,2,3
//!
//! A plug closes one tunnel in its middle. A hole joins two tunnels that the
//! plan keeps apart. Three checks look at each: the count of pieces and
//! loops, the way from the mouths to every room, and the game's rule of
//! nine points round the middle of each tunnel.

use bf_worldgen::caves::{CaveSystem, Caves, EdgeKind};
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::caves::look;
use lab::space::{shape_of, Grid, Join};
use lab::Rng;

const STEP: f32 = 1.0;

fn main() {
    let mut sum = [[0usize; 4]; 2];
    for seed in lab::seeds(&[1]) {
        let r = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
        let zone = bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands);
        let caves = Caves::generate(&zone, &r.smoke, &r.caves);
        for (si, s) in caves.systems.iter().enumerate() {
            let tunnels: Vec<usize> = (0..s.edges.len())
                .filter(|e| s.edges[*e].kind == EdgeKind::Tunnel && s.edges[*e].length_m > 16.0)
                .collect();
            let (lo, hi) = lab::caves::bounds(s);
            let n: [usize; 3] = std::array::from_fn(|a| ((hi[a] - lo[a]) / STEP) as usize + 1);
            let g = Grid { n, origin: lo, step: STEP };
            // The largest halls take minutes; the small systems show the same.
            if tunnels.len() < 2 || g.cells() > 6_000_000 {
                continue;
            }
            let l = look(&caves, &zone.heights, &g, 2.0);
            let whole = shape_of(&g, &l.air);
            let rooms = reached(&g, &l.air, s);
            let mut rng = Rng(u64::from(seed) << 32 | si as u64);
            for turn in 0..4 {
                let pick = |rng: &mut Rng| tunnels[(rng.unit() * tunnels.len() as f64) as usize];
                let e = &s.edges[pick(&mut rng)];
                let (p, r) = middle(e);
                let mut air = l.air.clone();
                let kind = turn % 2;
                if kind == 0 {
                    // Not in a room: there it closes nothing.
                    if s.nodes.iter().any(|q| (0..3).map(|a| (q.pos[a] - p[a]).powi(2)).sum::<f32>().sqrt() < q.radius_m + 3.0 * r + 4.0) {
                        continue;
                    }
                    let big = 2.2 * r + 2.0;
                    paint(&g, &mut air, p, p, big, false);
                } else {
                    let f = &s.edges[pick(&mut rng)];
                    let (q, _) = middle(f);
                    let far = (0..3).map(|a| (q[a] - p[a]).powi(2)).sum::<f32>().sqrt();
                    if !(8.0..60.0).contains(&far) || [f.a, f.b].iter().any(|v| *v == e.a || *v == e.b) {
                        continue;
                    }
                    paint(&g, &mut air, p, q, 1.8, true);
                    // It has to be new air, not a hole along an old way.
                    let new = air.iter().zip(&l.air).filter(|(a, b)| **a && !**b).count();
                    if new < 40 {
                        continue;
                    }
                }
                let after = shape_of(&g, &air);
                let count = after.loops != whole.loops || after.pieces != whole.pieces;
                let reach = reached(&g, &air, s) != rooms;
                // The nine points of the game's rule round the middle.
                let nine = (0..9).all(|i| {
                    let (a, u) = ((i % 3 - 1) as f32 * r * 0.6, (i / 3 - 1) as f32 * r * 0.6);
                    let q = [p[0] + a, p[1] + u, p[2]];
                    g.near(q).is_none_or(|c| !air[g.index(c)])
                });
                let t = &mut sum[kind];
                t[0] += 1;
                t[1] += count as usize;
                t[2] += reach as usize;
                t[3] += nine as usize;
                println!("{seed} {si} {:?} {} | {whole:?} to {after:?} | rooms {reach} nine {nine}", s.kind, ["plug", "hole"][kind]);
            }
        }
    }
    for (t, name) in sum.iter().zip(["plugs", "holes"]) {
        println!("# {name}: {} | seen by the count {} | by the rooms reached {} | by the nine points {}", t[0], t[1], t[2], t[3]);
    }
}

/// The middle of a way and its radius there.
fn middle(e: &bf_worldgen::caves::CaveEdge) -> ([f32; 3], f32) {
    let k = e.path.len() / 2;
    if e.path.len() == 2 {
        return (std::array::from_fn(|a| (e.path[0][a] + e.path[1][a]) * 0.5), e.radii[0]);
    }
    (e.path[k], e.radii[k])
}

/// Sets the cells in reach of a line to air or to rock.
fn paint(g: &Grid, air: &mut [bool], a: [f32; 3], b: [f32; 3], r: f32, to: bool) {
    let ab: [f32; 3] = std::array::from_fn(|k| b[k] - a[k]);
    let l2 = ab.iter().map(|v| v * v).sum::<f32>().max(1e-6);
    for (i, v) in air.iter_mut().enumerate() {
        let p = g.at(i);
        let t = ((0..3).map(|k| (p[k] - a[k]) * ab[k]).sum::<f32>() / l2).clamp(0.0, 1.0);
        let d2 = (0..3).map(|k| (p[k] - a[k] - ab[k] * t).powi(2)).sum::<f32>();
        if d2 < r * r {
            *v = to;
        }
    }
}

/// Which nodes are in the same air as a mouth node, or as each other when the
/// mouths differ: the sorted groups.
fn reached(g: &Grid, air: &[bool], s: &CaveSystem) -> Vec<usize> {
    let mut j = Join::new(air.len());
    let stride = [1, g.n[0], g.n[0] * g.n[1]];
    for i in (0..air.len()).filter(|i| air[*i]) {
        let c = g.cell(i);
        for a in 0..3 {
            if c[a] + 1 < g.n[a] && air[i + stride[a]] {
                j.join(i, i + stride[a]);
            }
        }
    }
    let d2 = vec![0; air.len()];
    let roots: Vec<Option<usize>> = s
        .nodes
        .iter()
        .map(|n| lab::caves::best(g, air, &d2, n.pos, (n.radius_m * 0.6).min(4.0)).map(|c| j.root(c)))
        .collect();
    // The number of the first node of each group.
    roots.iter().map(|r| roots.iter().position(|q| q == r).unwrap_or(0)).collect()
}
