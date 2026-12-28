//! E30: where the time of a cave piece goes.
//! `cargo run --release --bin cave_looks [seeds]`
use bf_worldgen::cave_mesh::*;
use bf_worldgen::caves::Caves;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use std::time::Instant;

fn main() {
    let seeds: Vec<u32> = std::env::args().nth(1).map_or(vec![1, 2, 3], |v| v.split(',').map(|s| s.parse().unwrap()).collect());
    println!("{:<10} {:>7} {:>8} {:>8} {:>8} {:>8} {:>8}  ms on one thread", "world", "pieces", "vertices", "field", "surface", "looks", "all");
    for seed in seeds {
        for plain in [true, false] {
            let base = Base::default();
            let r = if plain { ZoneRecipe::plain(seed, &base) } else { ZoneRecipe::seeded(seed, 0, 0, &base) };
            let zone = bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands);
            let caves = Caves::generate(&zone, &r.smoke, &r.caves);
            let world = CaveWorld::new(caves, zone.heights.clone(), zone.ground_colours());
            let params = CaveMeshParams::default();
            let input = ChunkInput {
                caves: &world.caves, ground: &world.ground, colours: &world.colours, rim: &world.rim,
                edge: &world.edge, params: &params, water: Some(&world.water),
            };
            let (mut t, mut n, mut v) = ([0.0f64; 4], 0, 0);
            for &k in world.wall_chunks.iter().step_by(17) {
                let a = Instant::now();
                let f = band_field(&input, k).0;
                let b = Instant::now();
                let raw = surface(&f, chunk_origin(k));
                let c = Instant::now();
                let m = apply_ground_rules(&input, k, &raw);
                let d = Instant::now();
                std::hint::black_box(build_chunk(&input, k));
                let e = Instant::now();
                for (s, x) in t.iter_mut().zip([b - a, c - b, d - c, e - d]) {
                    *s += x.as_secs_f64() * 1e3;
                }
                n += usize::from(!m.positions.is_empty());
                v += m.positions.len();
            }
            println!("{:<10} {n:>7} {v:>8} {:>8.0} {:>8.0} {:>8.0} {:>8.0}", format!("{} {seed}", if plain { "plain" } else { "seeded" }), t[0], t[1], t[2], t[3]);
        }
    }
}
