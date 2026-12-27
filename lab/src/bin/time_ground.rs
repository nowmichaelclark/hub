//! For E3 and E7: the time of `generate` alone, the middle of some runs, and
//! its bits. `cargo run --release --bin time_ground [seeds] [runs]`
use bf_worldgen::recipe::{Base, ZoneRecipe};
fn main() {
    lab::machine();
    let runs: usize = std::env::args().nth(2).map_or(3, |v| v.parse().unwrap());
    for seed in lab::seeds(&[1, 2, 3, 4, 5, 6]) {
        for plain in [true, false] {
            let r = if plain { ZoneRecipe::plain(seed, &Base::default()) } else { ZoneRecipe::seeded(seed, 0, 0, &Base::default()) };
            let mut hash = 0;
            let mut t: Vec<f64> = (0..runs)
                .map(|_| {
                    let (t, z) = lab::ms(|| bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands));
                    hash = lab::hash_f32(&z.heights.data);
                    t
                })
                .collect();
            t.sort_by(f64::total_cmp);
            println!("{} {seed}: {:.0} ms ({:.0} to {:.0}), heights {hash:016x}", if plain { "plain" } else { "seeded" }, t[runs / 2], t[0], t[runs - 1]);
        }
    }
}
