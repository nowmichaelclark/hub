//! E1: cave walls with noise only where the wall is.
//! `cargo run --release --bin cave_band [seeds]`
//!
//! For each chunk: the field as the game makes it, and the field of
//! `caves/field/band.rs`. Both go through the same Surface Nets, and the
//! meshes must have the same bits.

use bf_worldgen::cave_mesh::{band_field, chunk_origin, split_saddles, surface};
use bf_worldgen::cave_mesh::{CaveMeshParams, CaveWorld, ChunkInput, SADDLE_RINGS, SAMPLES, VOXEL_M};
use bf_worldgen::caves::Caves;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::{hash_f32, ms, quantile, seeds};

fn main() {
    lab::machine();
    let mut ratios = Vec::new();
    let mut bad = 0;
    let list: Vec<(u32, bool)> = match std::env::args().nth(1) {
        Some(_) => seeds(&[]).into_iter().map(|s| (s, false)).collect(),
        None => (1..=10).map(|s| (s, false)).chain([(1, true), (7, true), (42, true)]).collect(),
    };
    for (seed, plain) in list {
        let recipe = if plain {
            ZoneRecipe::plain(seed, &Base::default())
        } else {
            ZoneRecipe::seeded(seed, 0, 0, &Base::default())
        };
        let zone = bf_worldgen::highlands::generate(recipe.zone_seed(), 2048, 1.0, &recipe.highlands);
        let caves = Caves::generate(&zone, &recipe.smoke, &recipe.caves);
        let world = CaveWorld::new(caves, zone.heights.clone(), zone.ground_colours());
        let params = CaveMeshParams::default();
        let input = ChunkInput {
            caves: &world.caves,
            ground: &world.ground,
            colours: &world.colours,
            rim: &world.rim,
            edge: &world.edge,
            params: &params,
            water: Some(&world.water),
        };
        let m = SAMPLES as usize + 2 * SADDLE_RINGS;
        let (mut old, mut new) = (Vec::new(), Vec::new());
        let (mut counts, mut differ) = ([0usize; 4], 0);
        for (i, &k) in world.wall_chunks.iter().enumerate() {
            // Every other time the new way goes first.
            let run_old = || {
                let mut big = Vec::new();
                let start = chunk_origin(k).map(|o| o - SADDLE_RINGS as f32 * VOXEL_M);
                world.caves.fill_air(&world.ground, start, VOXEL_M, [m, m, m], &mut big);
                split_saddles(&big, m)
            };
            let ((t0, a), (t1, (b, c))) = if i % 2 == 0 {
                let a = ms(run_old);
                (a, ms(|| band_field(&input, k)))
            } else {
                let b = ms(|| band_field(&input, k));
                (ms(run_old), b)
            };
            old.push(t0);
            new.push(t1);
            for j in 0..4 {
                counts[j] += c[j];
            }
            let mesh = |f: &[f32]| {
                let s = surface(f, chunk_origin(k));
                let all: Vec<f32> = s.positions.iter().chain(&s.normals).flatten().copied().collect();
                (hash_f32(&all), s.indices)
            };
            differ += usize::from(mesh(&a) != mesh(&b));
        }
        bad += differ + counts[3];
        let sum = |v: &[f64]| v.iter().sum::<f64>();
        let r = sum(&old) / sum(&new);
        let samples = (old.len() * m * m * m) as f64 / 100.0;
        old.sort_by(f64::total_cmp);
        new.sort_by(f64::total_cmp);
        println!(
            "{} {seed}: {} chunks, old {:.0} ms, new {:.0} ms, {r:.2} times as fast | one chunk: middle {:.2} -> {:.2} ms, slowest {:.0} -> {:.0} | settled in blocks {:.0}%, alone {:.0}%, exact {:.0}% | wrong signs {}, different meshes {differ}",
            if plain { "plain" } else { "seed" },
            old.len(), sum(&old), sum(&new),
            quantile(&old, 0.5), quantile(&new, 0.5), old[old.len() - 1], new[new.len() - 1],
            counts[0] as f64 / samples, counts[1] as f64 / samples, counts[2] as f64 / samples, counts[3],
        );
        ratios.push(r);
    }
    let (a, b, c) = lab::spread(&ratios);
    println!("all: {a:.2} to {c:.2} times as fast, middle {b:.2}; {bad} faults");
}
