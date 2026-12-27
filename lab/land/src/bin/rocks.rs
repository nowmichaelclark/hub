//! E30: the loose rocks of seeded worlds at the feet of the walls and elsewhere.
//! `rocks 301-340` prints one line for each world. It runs on the game with and
//! without the patch.
use lab_land::{land, list};
use bf_worldgen::scatter::{chunk_instances, exclusions, Class, Instance};
use std::time::Instant;

fn main() {
    for seed in list(&std::env::args().nth(1).unwrap()) {
        let (z, r) = land(seed);
        let h = &z.heights;
        let n = h.size;
        let slope = |x: usize, y: usize| {
            let a = h.data[y * n + x];
            (h.data[y * n + (x + 1).min(n - 1)] - a).hypot(h.data[(y + 1).min(n - 1) * n + x] - a)
        };
        // The walls: steep samples that stand 5 m over the ground within 12 m.
        // Then the feet: gentle ground within 15 m of a wall that is higher.
        const M: usize = 512;
        let mut wall = vec![f32::MIN; M * M];
        let mut mean = vec![0.0f32; M * M];
        let mut gentle = vec![0u8; M * M];
        for y in 0..n {
            for x in 0..n {
                let c = y / 4 * M + x / 4;
                let s = slope(x, y);
                mean[c] += h.data[y * n + x] / 16.0;
                gentle[c] += u8::from(s < 0.6);
                if s > 1.43 {
                    wall[c] = wall[c].max(h.data[y * n + x]);
                }
            }
        }
        let inside = |c: usize| {
            let (x, y) = ((c % M) as f32 * 4.0 - 1022.0, (c / M) as f32 * 4.0 - 1022.0);
            x.hypot(y) < 584.0 && z.water.body_at(x, y).is_none()
        };
        let mut zone = vec![0u8; M * M];
        let (mut foot, mut open) = (0usize, 0usize);
        for c in 0..M * M {
            if !inside(c) || gentle[c] < 12 {
                continue;
            }
            let (x, y) = ((c % M) as i32, (c / M) as i32);
            let mut near = 0;
            for b in -12i32..=12 {
                for a in -12i32..=12 {
                    let q = ((y + b) as usize) * M + (x + a) as usize;
                    if wall[q] > mean[c] + 5.0 {
                        near = near.max(if a * a + b * b <= 14 { 2 } else { 1 });
                    }
                }
            }
            zone[c] = [2, 0, 1][near];
            foot += usize::from(near == 2);
            open += usize::from(near == 0);
        }
        let p = &r.scatter;
        let ex = exclusions(&z, &[], p);
        let m = p.chunk_m(Class::Rock);
        let mut all: Vec<Instance> = Vec::new();
        let t = Instant::now();
        for cy in -6..6 {
            for cx in -6..6 {
                all.extend(chunk_instances(&z, p, &ex, Class::Rock, cx, cy));
            }
        }
        let chunk_ms = t.elapsed().as_secs_f32() * 1000.0 / 144.0;
        let t = Instant::now();
        let mut pebbles = 0;
        for cy in -8..8 {
            for cx in -8..8 {
                pebbles += chunk_instances(&z, p, &ex, Class::Pebble, cx, cy).len();
            }
        }
        let pebble_ms = t.elapsed().as_secs_f32() * 1000.0 / 256.0;
        let _ = m;
        let (mut at_foot, mut in_open) = (0usize, 0usize);
        // The ground under the rocks, in tiles of 16 m.
        let mut cover = vec![0.0f32; 128 * 128];
        for i in &all {
            let size = i.scale[0].max(i.scale[2]);
            let (x, y) = ((i.pos[0] + 1024.0) / 4.0, (i.pos[2] + 1024.0) / 4.0);
            let c = y as usize * M + x as usize;
            if size >= 0.5 {
                at_foot += usize::from(zone[c] == 1);
                in_open += usize::from(zone[c] == 2);
            }
            cover[y as usize / 4 * 128 + x as usize / 4] += 0.7 * i.scale[0] * i.scale[2];
        }
        let worst = cover.iter().fold(0.0f32, |a, b| a.max(*b)) / 256.0;
        // The triangles in sight from 200 places.
        let tris: Vec<f32> = (0..2u8)
            .map(|v| match &p.stones[usize::from(v)] {
                Some(s) => bf_worldgen::stones::stone_mesh(s).triangle_count() as f32,
                None => bf_worldgen::props::rock_mesh(v).triangle_count() as f32,
            })
            .collect();
        let mut sight = 0.0f32;
        for k in 0..200 {
            let u = |s: u32| bf_worldgen::noise::hash01(k, 5, s) * 2.0 - 1.0;
            let (x, y) = (u(1) * 420.0, u(2) * 420.0);
            let t: f32 = all
                .iter()
                .filter(|i| (i.pos[0] - x).hypot(i.pos[2] - y) < 320.0)
                .map(|i| tris[usize::from(i.variant)])
                .sum();
            sight = sight.max(t);
        }
        let per = |k: usize, area: usize| k as f32 / (area as f32 * 0.16).max(1.0);
        println!(
            "{seed} {:?} rock {} foot_ha {:.1} foot {:.2} open {:.2} all {} tris {:.0} cover {:.2} chunk_ms {:.2} pebbles {pebbles} pebble_ms {:.2}",
            p.stones.map(|s| s.map(|s| s.kind)),
            z.geology.as_ref().map_or("", |g| g.rock.name()),
            foot as f32 * 0.0016,
            10.0 * per(at_foot, foot) / 10.0,
            per(in_open, open),
            all.len(),
            sight,
            worst,
            chunk_ms,
            pebble_ms
        );
    }
}
