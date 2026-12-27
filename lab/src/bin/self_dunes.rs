//! E13: dunes that form themselves, on the sandy ground of real worlds.
//! Needs patch 13.
//!
//!     cargo run --release --bin self_dunes -- find 1 200      (worlds with dunes)
//!     cargo run --release --bin self_dunes -- 26,31 [picture folder]

use bf_worldgen::caves::Caves;
use bf_worldgen::dunes::lay_dunes;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::dunes::{describe, picture};
use lab::ms;

fn main() {
    let arg = |k: usize| std::env::args().nth(k);
    if arg(1).as_deref() == Some("find") {
        let n = |k: usize| arg(k).expect("two seeds").parse::<u32>().expect("a seed");
        for seed in n(2)..=n(3) {
            let r = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
            if r.highlands.dunes.height_m > 0.0 {
                print!("{seed},");
            }
        }
        println!();
        return;
    }
    for seed in lab::seeds(&[1]) {
        let r = ZoneRecipe::seeded(seed, 0, 0, &Base::default());
        let (tz, zone) = ms(|| bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands));
        let caves = Caves::generate(&zone, &r.smoke, &r.caves);
        println!("# seed {seed}: ground {tz:.0} ms, dunes of {:.1} m", r.highlands.dunes.height_m);
        for by_wind in [false, true] {
            let mut p = r.highlands.dunes.clone();
            p.by_wind = by_wind;
            let mut z = zone.clone();
            let (t, ()) = ms(|| lay_dunes(&mut z, Some(&caves), &p));
            let mut again = zone.clone();
            lay_dunes(&mut again, Some(&caves), &p);
            let same = lab::hash_f32(&z.heights.data) == lab::hash_f32(&again.heights.data);
            println!("{seed} {}: {t:.0} ms, same bits {same} | {}", if by_wind { "wind   " } else { "formula" }, describe(&z, &zone));
            if let Some(dir) = arg(2) {
                picture(&z, &format!("{dir}/plain-{seed}-{by_wind}.png"));
            }
        }
    }
}
