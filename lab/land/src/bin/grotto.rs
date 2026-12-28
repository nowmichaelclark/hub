//! E39: the caves of a world with their dripstone.
//! `grotto 301-340`: one line for each world: forms, triangles, time, clearances.
//! `grotto OUT.png seed [system] [views]`: pictures from the ways of a cave, at the
//! height of the camera, with a lamp there. The views are the ones of the game's
//! `cave_eyes`: the longest free lines. They are the same with and without the patch.
use bf_worldgen::cave_mesh::{build_chunk, CaveMeshParams, CaveWorld, ChunkInput, CHUNK_M};
use bf_worldgen::caves::{Caves, NodeKind};
use bf_worldgen::heightmap::HeightMap;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab_land::eye::{self, add, cross, dot, mul, norm, sub, V3};
use std::time::Instant;

/// Places on the floors of a cave with a long free line: (eye, direction).
pub fn views(caves: &Caves, h: &HeightMap, s: usize, most: usize) -> Vec<(V3, V3)> {
    let sys = &caves.systems[s];
    let mut spots: Vec<(f32, V3, V3)> = Vec::new();
    let points = sys.edges.iter().flat_map(|e| e.path.iter().step_by(3).copied())
        .chain(sys.nodes.iter().filter(|n| n.kind == NodeKind::Chamber).map(|n| n.pos));
    for p in points {
        let Some(floor) = caves.floor_below(h, p, 60.0) else { continue };
        let eye = [p[0], floor + 1.1, p[2]];
        if eye[1] > h.sample_world(p[0], p[2]) - 6.0 {
            continue;
        }
        for k in 0..12 {
            let a = k as f32 * std::f32::consts::PI / 6.0;
            let d = norm([a.cos(), 0.14, a.sin()]);
            let free = caves.ray_hit(h, eye, d, 60.0).unwrap_or(9.0);
            let side = [-d[2], 0.0, d[0]];
            let wide = caves.ray_hit(h, eye, side, 4.0).unwrap_or(4.0)
                .min(caves.ray_hit(h, eye, side.map(|v| -v), 4.0).unwrap_or(4.0));
            spots.push((free.min(45.0) + 6.0 * wide, eye, d));
        }
    }
    spots.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut kept: Vec<(V3, V3)> = Vec::new();
    for gap in [40.0f32, 14.0, 3.0] {
        for (_, eye, d) in &spots {
            if kept.len() < most && kept.iter().all(|q| dot(sub(q.0, *eye), sub(q.0, *eye)).sqrt() > gap) {
                kept.push((*eye, *d));
            }
        }
    }
    kept
}

/// Draws the triangles near the eye with a lamp there.
fn draw(world: &CaveWorld, eye: V3, dir: V3, w: usize, hh: usize) -> Vec<[u8; 3]> {
    let params = CaveMeshParams::default();
    let input = ChunkInput { caves: &world.caves, ground: &world.ground, colours: &world.colours,
        rim: &world.rim, edge: &world.edge, params: &params, water: Some(&world.water) };
    let meshes: Vec<_> = world.wall_chunks.iter()
        .filter(|k| {
            let c = k.map(|v| (v as f32 + 0.5) * CHUNK_M);
            let d = sub(c, eye);
            dot(d, d).sqrt() < 75.0
        })
        .map(|k| build_chunk(&input, *k)).collect();
    let right = norm(cross(dir, [0.0, 1.0, 0.0]));
    let up = cross(right, dir);
    let f = 0.5 * hh as f32 / (37.5f32).to_radians().tan();
    let mut depth = vec![f32::MAX; w * hh];
    let mut px = vec![[6u8, 6, 8]; w * hh];
    for m in &meshes {
        for t in m.indices.chunks_exact(3) {
            let v = [0, 1, 2].map(|i| {
                let d = sub(m.positions[t[i] as usize], eye);
                [dot(d, right), dot(d, up), dot(d, dir)]
            });
            if v.iter().any(|q| q[2] < 0.15) {
                continue;
            }
            let s = v.map(|q| [w as f32 * 0.5 + q[0] / q[2] * f, hh as f32 * 0.5 - q[1] / q[2] * f, 1.0 / q[2]]);
            let area = (s[1][0] - s[0][0]) * (s[2][1] - s[0][1]) - (s[2][0] - s[0][0]) * (s[1][1] - s[0][1]);
            // Only the front faces: Godot's are clockwise.
            if area <= 0.0 {
                continue;
            }
            let lo = |k: usize| s.iter().map(|q| q[k]).fold(f32::MAX, f32::min).max(0.0) as usize;
            let hi = |k: usize, m: usize| (s.iter().map(|q| q[k]).fold(f32::MIN, f32::max).max(-1.0) + 1.0).min(m as f32) as usize;
            for y in lo(1)..hi(1, hh) {
                for x in lo(0)..hi(0, w) {
                    let (a, b) = (x as f32 + 0.5, y as f32 + 0.5);
                    let e = |i: usize, j: usize| (s[j][0] - s[i][0]) * (b - s[i][1]) - (s[j][1] - s[i][1]) * (a - s[i][0]);
                    let k = [e(1, 2) / area, e(2, 0) / area, e(0, 1) / area];
                    if k.iter().any(|v| *v < 0.0) {
                        continue;
                    }
                    let iz = k[0] * s[0][2] + k[1] * s[1][2] + k[2] * s[2][2];
                    let z = 1.0 / iz;
                    if z >= depth[y * w + x] {
                        continue;
                    }
                    depth[y * w + x] = z;
                    let mix = |g: &dyn Fn(usize) -> f32| (0..3).map(|i| k[i] * s[i][2] * g(t[i] as usize)).sum::<f32>() * z;
                    let n = norm([0, 1, 2].map(|c| mix(&|i| m.normals[i][c])));
                    let p = [0, 1, 2].map(|c| mix(&|i| m.positions[i][c]));
                    let col = [0, 1, 2].map(|c| mix(&|i| m.colours[i][c]));
                    let sky = mix(&|i| m.colours[i][3]);
                    let lamp = add(eye, add(mul(up, 0.6), mul(right, 0.7)));
                    let l = sub(lamp, p);
                    let far = dot(l, l).sqrt();
                    let lit = (dot(n, l) / far).max(0.0) * 2.4 / (1.0 + (far / 14.0).powi(2)) + 0.12 + 0.1 * n[1].max(0.0) + sky * 0.9;
                    px[y * w + x] = col.map(|c| ((c * lit).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
                }
            }
        }
    }
    px
}

fn world(seed: u32) -> (CaveWorld, ZoneRecipe, bf_worldgen::Zone, f32) {
    let r = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
    let z = bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands);
    let mut best = f32::MAX;
    let mut caves = None;
    for _ in 0..2 {
        let t = Instant::now();
        caves = Some(Caves::generate(&z, &r.smoke, &r.caves));
        best = best.min(t.elapsed().as_secs_f32() * 1000.0);
    }
    (CaveWorld::new(caves.unwrap(), z.heights.clone(), z.ground_colours_in(&r.looks.ground)), r, z, best)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0].ends_with(".png") {
        let (w, _, z, _) = world(a[1].parse().unwrap());
        let wide = std::env::var("LOOK_W").map_or(640, |v| v.parse().unwrap());
        let mut rows = Vec::new();
        // `at x,y,z,dx,dy,dz;...`: these views. `best N`: the ones with most dripstone.
        if a.get(2).is_some_and(|k| k == "at" || k == "best") {
            let list: Vec<(V3, V3)> = if a[2] == "best" {
                best(&w, a[3].parse().unwrap())
            } else {
                a[3].split(';').map(|v| {
                    let n: Vec<f32> = v.split(',').map(|n| n.parse().unwrap()).collect();
                    ([n[0], n[1], n[2]], norm([n[3], n[4], n[5]]))
                }).collect()
            };
            for (eye, d) in list {
                println!("{:.1},{:.1},{:.1},{:.2},{:.2},{:.2}", eye[0], eye[1], eye[2], d[0], d[1], d[2]);
                rows.extend(draw(&w, eye, d, wide, wide * 9 / 16));
            }
            eye::save(&a[0], wide, rows.as_flattened());
            return;
        }
        let picked: Vec<usize> = match a.get(2) {
            Some(s) => vec![s.parse().unwrap()],
            None => (0..w.caves.systems.len().min(6)).collect(),
        };
        for s in picked {
            for (k, (eye, d)) in views(&w.caves, &w.ground, s, a.get(3).map_or(2, |v| v.parse().unwrap())).into_iter().enumerate() {
                println!("system {s} {} view {k} at {eye:.0?} rock {}", w.caves.systems[s].kind.name(),
                    z.geology.as_ref().map_or("", |g| g.rock_at(eye[0], eye[2]).name()));
                rows.extend(draw(&w, eye, d, wide, wide * 9 / 16));
            }
        }
        eye::save(&a[0], wide, rows.as_flattened());
        return;
    }
    // `grotto 301-340 time`: only the time to make the caves.
    if a.get(1).is_some_and(|w| w == "time") {
        for seed in lab_land::list(&a[0]) {
            let r = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
            let z = bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands);
            let ms = (0..7).map(|_| {
                let t = Instant::now();
                std::hint::black_box(Caves::generate(&z, &r.smoke, &r.caves));
                t.elapsed().as_secs_f32() * 1000.0
            }).fold(f32::MAX, f32::min);
            println!("{seed} {} caves_ms {ms:.1}", z.geology.as_ref().map_or("", |g| g.rock.name()));
        }
        return;
    }
    for seed in lab_land::list(&a[0]) {
        let (w, _, z, caves_ms) = world(seed);
        // `grotto 301-340 quick`: only the forms, without the meshes.
        if a.get(1).is_some_and(|w| w == "quick") {
            println!("{seed}{}", extra(&w));
            continue;
        }
        let params = CaveMeshParams::default();
        let input = ChunkInput { caves: &w.caves, ground: &w.ground, colours: &w.colours,
            rim: &w.rim, edge: &w.edge, params: &params, water: Some(&w.water) };
        let t = Instant::now();
        let chunks: Vec<(V3, usize)> = w.wall_chunks.iter()
            .map(|k| (k.map(|v| (v as f32 + 0.5) * CHUNK_M), build_chunk(&input, *k).triangles())).collect();
        let chunk_ms = t.elapsed().as_secs_f32() * 1000.0 / chunks.len().max(1) as f32;
        let near = chunks.iter().map(|c| chunks.iter()
            .filter(|q| dot(sub(q.0, c.0), sub(q.0, c.0)).sqrt() < 96.0).map(|q| q.1).sum::<usize>()).max().unwrap_or(0);
        println!("{seed} {} {} systems {} caves_ms {caves_ms:.0} chunks {} chunk_ms {chunk_ms:.2} tris_near {near}{}",
            z.geology.as_ref().map_or("", |g| g.rock.name()), z.geology.as_ref().map_or("", |g| g.other.name()),
            w.caves.systems.len(), chunks.len(), extra(&w));
    }
}

include!(concat!(env!("CARGO_MANIFEST_DIR"), "/grotto_extra.rs"));
