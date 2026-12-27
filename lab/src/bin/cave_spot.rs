//! A close look at one place of a cave: which rock stands there, and two
//! cuts through it as pictures (white: air, gray: rock, dark: sky).
//!
//!     cargo run --release --bin cave_spot -- seed x y z [half size] [step] [picture]

use bf_worldgen::caves::EdgeKind;
use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::caves::look;
use lab::space::{Grid, Join};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |k: usize, or: f32| a.get(k).map_or(or, |v| v.parse().expect("a number"));
    let (seed, p) = (n(0, 1.0) as u32, [n(1, 0.0), n(2, 0.0), n(3, 0.0)]);
    let (half, step) = (n(4, 20.0), n(5, 0.25));
    let g = game_zone_of(&ZoneRecipe::seeded(seed, 0, 0, &Base::default()));
    let far = |q: [f32; 3]| ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) + (q[2] - p[2]).powi(2)).sqrt();
    println!("value of the field {:.2}, ground {:.1}", g.caves.cave_value(p), g.zone.heights.sample_world(p[0], p[2]));
    for (si, s) in g.caves.systems.iter().enumerate() {
        for (i, q) in s.nodes.iter().enumerate() {
            if far(q.pos) < q.radius_m + half {
                println!("system {si} {:?} node {i} {:?} at {:.0?}, radius {:.1}, floor {:.1}, own {}", s.kind, q.kind, q.pos, q.radius_m, q.floor_y, q.own);
            }
        }
        for (i, e) in s.edges.iter().enumerate() {
            let d = e.path.iter().map(|q| far(*q)).fold(f32::MAX, f32::min);
            if d < half && e.kind != EdgeKind::Inside {
                println!("  way {i} {:?} {} to {}, radius {:.1} to {:.1}, {d:.1} m away, from {:.0?} to {:.0?}", e.kind, e.a, e.b, e.radius_start_m, e.radius_end_m, e.path[0], e.path[e.path.len() - 1]);
            }
        }
        for r in &s.rocks {
            let d = r.path.iter().zip(&r.radii).map(|(q, r)| far(*q) - r).fold(f32::MAX, f32::min);
            if d < 4.0 {
                println!("  rock {:?} of node {}, {d:.1} m away, radii {:.1?}", r.kind, r.node, r.radii);
            }
        }
        for c in &s.extra.chains {
            let d = c.path.iter().zip(&c.radii).map(|(q, r)| far(*q) - r).fold(f32::MAX, f32::min);
            if d < 4.0 {
                println!("  chain of {:?}, {d:.1} m away", c.mat);
            }
        }
        for m in &s.extra.mounds {
            if far(m.at) < m.rx + 4.0 {
                println!("  mound at {:.0?}, {:.0} m wide, {:.0} m high", m.at, m.rx * 2.0, m.hy * 2.0);
            }
        }
        for m in &s.extra.sponges {
            println!("  sponge: {:.1} m to its rock", m.dist(p));
        }
        for m in &s.extra.gours {
            println!("  terraces: {:.1} m to their rock", m.dist(p));
        }
        for m in &s.stones {
            if m.shape.dist(p) < 3.0 {
                println!("  stone {:.1} m away", m.shape.dist(p));
            }
        }
    }
    let k = (2.0 * half / step) as usize + 1;
    let grid = Grid { n: [k; 3], origin: p.map(|v| v - half), step };
    let l = look(&g.caves, &g.zone.heights, &grid, 3.0);
    let mut j = Join::new(l.air.len());
    let stride = [1, k, k * k];
    for i in (0..l.air.len()).filter(|i| l.air[*i]) {
        let c = grid.cell(i);
        for a in 0..3 {
            if c[a] + 1 < k && l.air[i + stride[a]] {
                j.join(i, i + stride[a]);
            }
        }
    }
    let mut size = std::collections::BTreeMap::new();
    for i in (0..l.air.len()).filter(|i| l.air[*i]) {
        *size.entry(j.root(i)).or_insert(0usize) += 1;
    }
    let mut size: Vec<(usize, usize)> = size.into_iter().map(|(r, n)| (n, r)).collect();
    size.sort_unstable_by(|a, b| b.cmp(a));
    println!("pieces of air in the box: {}", size.len());
    for (n, r) in size.iter().take(6) {
        println!("  {:.1} m3, with {:.0?}", *n as f32 * step.powi(3), grid.at(*r));
    }
    if let Some(path) = a.get(6) {
        // East-west and north-south, side by side.
        let mut v = Vec::new();
        for y in (0..k).rev() {
            for (dx, dz) in [(1, 0), (0, 1)] {
                for u in 0..k {
                    let c = if dx == 1 { [u, y, k / 2] } else { [k / 2, y, u] };
                    let i = grid.index(c);
                    let _ = dz;
                    v.push(if l.air[i] { 1.0 } else if l.rock[i] { 0.45 } else { 0.1 });
                }
                v.extend([0.0; 4]);
            }
        }
        lab::gray(path, 2 * k + 8, &v, 0.0, 1.0);
    }
}
