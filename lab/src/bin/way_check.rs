//! The game's own check of the cave ways over many worlds, and nothing else.
//!
//!     cargo run --release --bin way_check -- 1,2,3

use bf_worldgen::audit::{audit_part, RULES};
use bf_worldgen::fingerprint::game_zone_of;
use bf_worldgen::recipe::{Base, ZoneRecipe};

fn main() {
    for seed in lab::seeds(&[1]) {
        let g = game_zone_of(&ZoneRecipe::seeded(seed, 0, 0, &Base::default()));
        let a = audit_part(seed, &g, 0.0, Some("ways"));
        let f = RULES.iter().zip(&a.findings).find(|(r, _)| r.id == "cave_way_closed").map(|(_, f)| f).expect("the rule");
        let said = a.facts.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join("; ");
        print!("{seed}: {said}, over the limit {}, longest {:.1} m", f.over, f.worst);
        for p in f.list.iter().take(6) {
            print!(" | {:.1} m {} at {:.0}, {:.0}", p.0, p.1.note, p.1.x, p.1.z);
        }
        println!();
    }
}
