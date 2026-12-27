//! E7: one line of hashes for each zone: heights, riverbeds and all water.
//! Run it before and after a change and compare the files.
//! `cargo run --release --bin zone_bits [seeds]`
use bf_worldgen::recipe::{Base, ZoneRecipe};
use std::hash::{Hash, Hasher};

fn main() {
    for seed in lab::seeds(&(1..=20).collect::<Vec<_>>()) {
        for plain in [true, false] {
            let base = Base::default();
            let r = if plain { ZoneRecipe::plain(seed, &base) } else { ZoneRecipe::seeded(seed, 0, 0, &base) };
            let z = bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands);
            let mut h = std::collections::hash_map::DefaultHasher::new();
            z.riverbed.hash(&mut h);
            z.lakebed.hash(&mut h);
            z.water.owner.hash(&mut h);
            format!("{:?} {:?}", z.water, z.carves).hash(&mut h);
            println!("{} {seed}: heights {:016x} rest {:016x}", if plain { "plain " } else { "seeded" }, lab::hash_f32(&z.heights.data), h.finish());
        }
    }
}
