//! E2: the fingerprints of some worlds, to compare between builds.
//! `lab/one-seed.sh` makes the builds and compares them.
//!
//! It prints one line for each part of each world. A plain zone is what the
//! game's own test checks. A seeded zone also uses `recipe.rs`.

use bf_worldgen::fingerprint::{game_zone_of, zone_fingerprint, PART_NAMES};
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::hash_f32;

/// With a second argument (a folder), the heights and the obstacles of each
/// world go to files there, for `world_compare`.
fn keep(name: &str, v: &[f32]) {
    if let Some(dir) = std::env::args().nth(2) {
        let bytes: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
        std::fs::create_dir_all(&dir).expect("a folder");
        std::fs::write(format!("{dir}/{name}"), bytes).expect("a file");
    }
}

fn main() {
    let n: u32 = std::env::args().nth(1).map_or(4, |a| a.parse().expect("a number"));
    for seed in [1, 7, 42].into_iter().take(n as usize) {
        for (name, part) in PART_NAMES.iter().zip(zone_fingerprint(seed).parts()) {
            println!("plain {seed} {name} {part:016x}");
        }
    }
    for seed in 1..=n {
        let recipe = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
        let z = game_zone_of(&recipe);
        let caves: Vec<f32> = z
            .caves
            .systems
            .iter()
            .flat_map(|s| &s.nodes)
            .flat_map(|n| [n.pos[0], n.pos[1], n.pos[2], n.radius_m])
            .collect();
        let water: Vec<f32> = z.zone.water.bodies.iter().flat_map(|b| [b.level, b.area_m2]).collect();
        let props: Vec<f32> = z.obstacles.iter().flat_map(|o| o.pos).collect();
        keep(&format!("{seed}-heights"), &z.zone.heights.data);
        keep(&format!("{seed}-obstacles"), &props);
        println!("seeded {seed} start-heights {:016x}", z.heights_before_obstacles);
        println!("seeded {seed} heights {:016x}", hash_f32(&z.zone.heights.data));
        println!("seeded {seed} water {:016x} ({})", hash_f32(&water), z.zone.water.bodies.len());
        println!("seeded {seed} caves {:016x} ({} rooms)", hash_f32(&caves), caves.len() / 4);
        println!("seeded {seed} obstacles {:016x} ({})", hash_f32(&props), z.obstacles.len());
    }
}
