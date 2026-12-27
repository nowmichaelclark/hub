//! For E1: what the slowest chunks hold.
use bf_worldgen::cave_mesh::*;
use bf_worldgen::caves::{Band, Caves, Fill};
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::ms;
fn main() {
    let seed = lab::seeds(&[1])[0];
    let recipe = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
    let zone = bf_worldgen::highlands::generate(recipe.zone_seed(), 2048, 1.0, &recipe.highlands);
    let caves = Caves::generate(&zone, &recipe.smoke, &recipe.caves);
    let w = CaveWorld::new(caves, zone.heights.clone(), zone.ground_colours());
    let params = CaveMeshParams::default();
    let input = ChunkInput { caves: &w.caves, ground: &w.ground, colours: &w.colours, rim: &w.rim, edge: &w.edge, params: &params, water: Some(&w.water) };
    let mut all: Vec<_> = w.wall_chunks.iter().map(|&k| { let (t, (_, c)) = ms(|| band_field(&input, k)); (t, k, c) }).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let total: f64 = all.iter().map(|a| a.0).sum();
    println!("slowest 5% take {:.0}% of the time", all[..all.len() / 20].iter().map(|a| a.0).sum::<f64>() / total * 100.0);
    for (t, k, c) in all.iter().take(6).chain(all.iter().skip(all.len() / 4).take(2)) {
        let start = chunk_origin(*k).map(|o| o - SADDLE_RINGS as f32);
        let (a, b) = ms(|| Band::new(&w.caves, &w.ground, start, 1.0, 40, Fill::Mesh));
        println!("{t:.1} ms (settle {a:.1}) {k:?} {c:?} {}", b.look());
    }
}
