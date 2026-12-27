//! Writes the middle of some zones of Broken Friends to `lab/work/ground/`:
//! for each metre the height, the grip, and 1 for water, as f32.
//! `cargo run --release -- 1 2 3` (the seeds), after `lab/setup.sh 00`.
use bf_worldgen::recipe::{Base, ZoneRecipe};
use std::io::Write;

const SIZE: usize = 2048;
/// The part of the zone that is written, in the middle.
const PART: usize = 1024;

fn main() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../work/ground");
    std::fs::create_dir_all(dir).unwrap();
    for seed in std::env::args().skip(1).map(|s| s.parse::<u32>().expect("a seed")) {
        let recipe = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
        let zone = bf_worldgen::highlands::generate(recipe.zone_seed(), SIZE, 1.0, &recipe.highlands);
        let mut out = Vec::with_capacity(PART * PART * 12);
        let from = (SIZE - PART) / 2;
        for z in from..from + PART {
            for x in from..from + PART {
                let (wx, wz) = (x as f32 - SIZE as f32 / 2.0, z as f32 - SIZE as f32 / 2.0);
                // The grip values of the game's terrain node (`terrain.rs`).
                let grip = zone.ground_at(wx, wz).grip(1.0, 0.45, 0.8, 0.1);
                let wet = zone.water.body_at(wx, wz).is_some();
                for v in [zone.heights.get(x as isize, z as isize), grip, if wet { 1.0 } else { 0.0 }] {
                    out.extend(v.to_le_bytes());
                }
            }
        }
        std::fs::File::create(format!("{dir}/{seed}.bin")).unwrap().write_all(&out).unwrap();
        println!("seed {seed}: {:?}", recipe.highlands.land.map(|l| l.kind));
    }
}
