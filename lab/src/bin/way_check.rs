//! The game's own check of the cave ways over many worlds, and nothing else.
//! With patches up to 03 it is the check of today. Patch 10 adds the rule
//! `cave_room_shut` and the cures.
//!
//!     cargo run --release --bin way_check -- 1,2,3 [plain]

use bf_worldgen::audit::{audit_part, RULES};
use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};

fn main() {
    let plain = std::env::args().any(|a| a == "plain");
    for seed in lab::seeds(&[1]) {
        let base = Base::default();
        let g = game_zone_of(&if plain { ZoneRecipe::plain(seed, &base) } else { ZoneRecipe::seeded(seed, 0, 0, &base) });
        let (t, a) = lab::ms(|| audit_part(seed, &g, 0.0, Some("ways")));
        let said = a.facts.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join("; ");
        print!("{seed}: {} systems, {:016x}, {said}, {t:.0} ms", g.caves.systems.len(), g.caves.checksum());
        for id in ["cave_way_closed", "cave_room_shut"] {
            // The second rule comes with patch 10.
            let Some((_, f)) = RULES.iter().zip(&a.findings).find(|(r, _)| r.id == id) else {
                continue;
            };
            for p in &f.list {
                print!(" | {id} {:.1} m: {} at {:.0}, {:.0}", p.0, p.1.note, p.1.x, p.1.z);
            }
        }
        println!();
    }
}
