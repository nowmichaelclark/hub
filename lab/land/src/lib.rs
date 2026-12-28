//! What the tests on the land share: a zone as the game makes it, and an eye
//! that draws it with no game.

pub mod eye;
pub mod faults;
pub mod net;

use bf_worldgen::fingerprint::{game_zone_of, GameZone};
use bf_worldgen::recipe::{Base, ZoneRecipe};

/// The seeded world of a seed, with its caves, its water and its obstacles.
pub fn world(seed: u32) -> GameZone {
    game_zone_of(&ZoneRecipe::seeded(seed, 0, 0, &Base::default()))
}

/// The land alone, before the caves. Much faster.
pub fn land(seed: u32) -> (bf_worldgen::Zone, ZoneRecipe) {
    let r = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
    let z = bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands);
    (z, r)
}

/// `1,2,5-8` as numbers.
pub fn list(s: &str) -> Vec<u32> {
    s.split(',')
        .flat_map(|p| match p.split_once('-') {
            Some((a, b)) => a.parse().unwrap()..=b.parse().unwrap(),
            None => p.parse().unwrap()..=p.parse().unwrap(),
        })
        .collect()
}
