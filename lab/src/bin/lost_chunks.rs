//! For E1: does the game leave out a chunk that has a wall in it? The bound
//! check settles a chunk without samples. Here each chunk that it settles
//! is sampled too. `cargo run --release --bin lost_chunks [seeds]`

use bf_worldgen::cave_mesh::{chunk_origin, SAMPLES};
use bf_worldgen::caves::{Block, Caves};
use bf_worldgen::recipe::{Base, ZoneRecipe};
use rayon::prelude::*;
use std::collections::BTreeSet;

fn main() {
    let (mut wrong, mut looked) = (0, 0);
    for seed in lab::seeds(&(1..=16).collect::<Vec<_>>()) {
        let recipe = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
        let zone = bf_worldgen::highlands::generate(recipe.zone_seed(), 2048, 1.0, &recipe.highlands);
        let caves = Caves::generate(&zone, &recipe.smoke, &recipe.caves);
        let walls: BTreeSet<_> = caves.wall_blocks(32.0).into_iter().collect();
        let near: BTreeSet<[i32; 3]> = walls
            .iter()
            .flat_map(|k| (0..27).map(move |i| [k[0] + i % 3 - 1, k[1] + i / 3 % 3 - 1, k[2] + i / 9 - 1]))
            .filter(|k| !walls.contains(k))
            .collect();
        let bad: Vec<_> = near
            .par_iter()
            .filter_map(|&k| {
                let block = caves.classify_block(k.map(|v| v as f32 * 32.0), 32.0);
                let mut out = Vec::new();
                let n = SAMPLES as usize - 1;
                let o = chunk_origin(k).map(|v| v + 1.0);
                caves.fill_cave(o, 1.0, [n; 3], &mut out);
                let air = out.iter().filter(|v| **v < 0.0).count();
                let fault = match block {
                    Block::NoCave => air > 0,
                    Block::CaveAir => air < out.len(),
                    Block::Mixed => false,
                };
                fault.then_some((k, block, air))
            })
            .collect();
        looked += near.len();
        wrong += bad.len();
        if !bad.is_empty() {
            println!("seed {seed}: {bad:?}");
        }
    }
    println!("{wrong} of {looked} chunks beside the walls were settled wrong");
}
