//! E20, check 2: pictures of traps. The air of the cave from the side and from
//! above: gray air, red places with no way back, green places with one, and
//! blue where the air meets the open sky.
//! `cargo run --release --bin way_look 3 /tmp/out [most]`, or with a place in a
//! cave (`way_look 3 /tmp/out 0 499,-10,-170`), to see one before
//! and after a change. `plain` as the last word takes the plain zone.

use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::ways::{Kind, World};
use std::collections::HashMap;

fn main() {
    let seed: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let dir = std::env::args().nth(2).unwrap();
    let most: usize = std::env::args().nth(3).map_or(6, |s| s.parse().unwrap());
    let plain = std::env::args().any(|a| a == "plain");
    let w = World::new(&if plain { ZoneRecipe::plain(seed, &Base::default()) } else { ZoneRecipe::seeded(seed, 0, 0, &Base::default()) });
    let (ahead, back, traps) = w.traps();
    let caves = &w.cave.caves;
    let mut from: Vec<([i32; 3], String)> = traps
        .iter()
        .filter(|t| t.rest_m2 >= 4.0)
        .take(most)
        .map(|t| {
            let s = *t.nodes.iter().find(|&&i| w.kind[i as usize] == Kind::Rest).unwrap() as usize;
            let first = [0, 1, 2].map(|k| (w.pos[s][k] + if k == 1 { 1.0 } else { 0.0 }).round() as i32);
            (first, format!("trap {:.0} m2 {:?} {:.2} breaths, floor {:.0}", t.rest_m2, t.why, t.breaths, t.lo[1]))
        })
        .collect();
    if let Some(p) = std::env::args().nth(4).filter(|a| a != "plain") {
        let p: Vec<i32> = p.split(',').map(|v| v.parse().unwrap()).collect();
        // The first air at or over the place.
        let y = (p[1]..p[1] + 60).find(|&y| caves.air_value(&w.cave.ground, [p[0] as f32, y as f32, p[2] as f32]) > 0.5).unwrap_or(p[1]);
        from.push(([p[0], y, p[2]], "a place".into()));
    }
    for (ti, (first, words)) in from.into_iter().enumerate() {
        // All air that joins the trap, in steps of 1 m, up to the open sky.
        let mut seen: HashMap<[i32; 3], bool> = HashMap::new();
        let mut todo = vec![first];
        seen.insert(first, false);
        let mut sky: Vec<[i32; 3]> = Vec::new();
        while let Some(c) = todo.pop() {
            if seen.len() > 3_000_000 {
                break;
            }
            for d in [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]] {
                let q = [c[0] + d[0], c[1] + d[1], c[2] + d[2]];
                if seen.contains_key(&q) || (0..3).any(|k| (q[k] - first[k]).abs() > 260) {
                    continue;
                }
                let p = q.map(|v| v as f32);
                if caves.air_value(&w.cave.ground, p) < 0.2 {
                    continue;
                }
                let open = p[1] > w.cave.ground.sample_world(p[0], p[2]);
                seen.insert(q, open);
                if open { sky.push(q) } else { todo.push(q) }
            }
        }
        // The openings: groups of sky cells.
        let mut mouths: Vec<([i32; 3], usize)> = Vec::new();
        for q in &sky {
            match mouths.iter_mut().find(|m| (m.0[0] - q[0]).abs() + (m.0[2] - q[2]).abs() < 25) {
                Some(m) => m.1 += 1,
                None => mouths.push((*q, 1)),
            }
        }
        let lo: [i32; 3] = std::array::from_fn(|k| seen.keys().map(|q| q[k]).min().unwrap() - 2);
        let hi: [i32; 3] = std::array::from_fn(|k| seen.keys().map(|q| q[k]).max().unwrap() + 2);
        let (wx, wy, wz) = ((hi[0] - lo[0] + 1) as usize, (hi[1] - lo[1] + 1) as usize, (hi[2] - lo[2] + 1) as usize);
        let k = (900 / wx.max(1)).clamp(1, 8);
        let (iw, ih) = (wx * k, (wy + 4 + wz) * k);
        let mut px = vec![20u8; iw * ih * 3];
        let mut dot = |x: usize, y: usize, c: [u8; 3], n: usize| {
            for b in 0..n { for a in 0..n {
                let (x, y) = (x * k + a, y * k + b);
                if x < iw && y < ih { px[(y * iw + x) * 3..][..3].copy_from_slice(&c); }
            } }
        };
        let mut side: HashMap<(usize, usize), (u32, bool)> = HashMap::new();
        let mut top: HashMap<(usize, usize), (u32, bool)> = HashMap::new();
        for (q, &open) in &seen {
            let (x, y, z) = ((q[0] - lo[0]) as usize, (hi[1] - q[1]) as usize, (q[2] - lo[2]) as usize);
            for e in [side.entry((x, y)).or_default(), top.entry((x, wy + 4 + z)).or_default()] {
                e.0 += 1;
                e.1 |= open;
            }
        }
        for (&(x, y), &(n, open)) in side.iter().chain(&top) {
            let g = (60 + n.min(30) * 4) as u8;
            dot(x, y, if open { [60, 120, 255] } else { [g, g, g] }, k);
        }
        for i in w.ground..w.pos.len() {
            if w.kind[i] != Kind::Rest || !ahead[i].is_finite() { continue; }
            let p = w.pos[i];
            let q = p.map(|v| v.round() as i32);
            if (0..3).any(|a| q[a] < lo[a] || q[a] > hi[a]) || !seen.contains_key(&[q[0], q[1] + 1, q[2]]) { continue; }
            let c = if back[i].is_finite() { [60, 220, 80] } else { [230, 50, 40] };
            dot((q[0] - lo[0]) as usize, (hi[1] - q[1]) as usize, c, k);
            dot((q[0] - lo[0]) as usize, wy + 4 + (q[2] - lo[2]) as usize, c, (k / 2).max(1));
        }
        let path = format!("{dir}/s{seed}-t{ti}.png");
        image::save_buffer(&path, &px, iw as u32, ih as u32, image::ColorType::Rgb8).unwrap();
        println!("{path}: {words}; air {} m3, openings {:?}; {} m wide, {} m high", seen.len(), mouths, wx, wy);
    }
}
