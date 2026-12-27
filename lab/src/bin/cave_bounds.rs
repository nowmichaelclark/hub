//! For E1: do the shapes of the caves keep the promises that the bound
//! checks rely on? `cargo run --release --bin cave_bounds [seeds]`

use bf_worldgen::caves::{check_bounds, BoundCheck, Caves};
use bf_worldgen::recipe::{Base, ZoneRecipe};
use rayon::prelude::*;
use std::collections::BTreeMap;

fn main() {
    let all: Vec<_> = lab::seeds(&(1..=16).collect::<Vec<_>>())
        .into_par_iter()
        .map(|seed| {
            let recipe = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
            let zone = bf_worldgen::highlands::generate(recipe.zone_seed(), 2048, 1.0, &recipe.highlands);
            let caves = Caves::generate(&zone, &recipe.smoke, &recipe.caves);
            let mut rng = lab::Rng(u64::from(seed) << 32);
            check_bounds(&caves, 400, || rng.unit() as f32)
        })
        .collect();
    let mut sum = BTreeMap::<String, BoundCheck>::new();
    for (k, c) in all.into_iter().flatten() {
        let s = sum.entry(k).or_default();
        s.shapes += c.shapes;
        s.steep += c.steep;
        s.outside += c.outside;
        s.bumpy += c.bumpy;
        if c.worst > s.worst {
            s.worst = c.worst;
            s.worst_shape = c.worst_shape;
        }
    }
    for (k, c) in &sum {
        println!(
            "{k:<16} {:>6} shapes: {:>4} change faster than promised (up to {:.2} times), {} count outside their box, {} have larger bumps",
            c.shapes, c.steep, c.worst, c.outside, c.bumpy
        );
        if c.steep > 0 {
            println!("    worst: {}", c.worst_shape);
        }
    }
}
