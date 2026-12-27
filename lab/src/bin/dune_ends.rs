//! The dunes of the game in numbers and from above. Run it with patches up to
//! 11 (`lab/setup.sh 11`) for the dunes of today, and with 12 for the cure of
//! their ends.
//!
//!     cargo run --release --bin dune_ends -- 30,85 [picture folder] [name]

use bf_worldgen::caves::Caves;
use bf_worldgen::dunes::lay_dunes;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::dunes::{describe, picture};
use lab::ms;

fn main() {
    let arg = |k: usize| std::env::args().nth(k);
    for seed in lab::seeds(&[30, 85, 141, 200, 259, 298]) {
        let r = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
        if r.highlands.dunes.height_m <= 0.0 {
            continue;
        }
        let zone = bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands);
        let caves = Caves::generate(&zone, &r.smoke, &r.caves);
        for ends in ENDS {
            let mut z = zone.clone();
            #[allow(unused_mut)]
            let mut p = r.highlands.dunes.clone();
            set(&mut p, *ends);
            let (t, ()) = ms(|| lay_dunes(&mut z, Some(&caves), &p));
            println!("{seed} ends {ends}: {:.1} m, {t:.0} ms | {}", p.height_m, describe(&z, &zone));
            if let Some(dir) = arg(2) {
                picture(&z, &format!("{dir}/{}-{seed}-{ends}.png", arg(3).unwrap_or("dunes".into())));
            }
        }
    }
}

const ENDS: &[u8] = &[0, 1, 2];
fn set(p: &mut bf_worldgen::dunes::DuneParams, ends: u8) {
    p.ends = ends;
}
