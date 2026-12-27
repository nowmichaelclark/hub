//! For E3: the time of `generate` alone, best of three, and its bits.
use bf_worldgen::recipe::{Base, ZoneRecipe};
fn main() {
    lab::machine();
    for seed in lab::seeds(&[1, 2, 3, 4, 5, 6]) {
        for plain in [true, false] {
            let r = if plain { ZoneRecipe::plain(seed, &Base::default()) } else { ZoneRecipe::seeded(seed, 0, 0, &Base::default()) };
            let mut best = f64::MAX;
            let mut hash = 0;
            for _ in 0..3 {
                let (t, z) = lab::ms(|| bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands));
                best = best.min(t);
                hash = lab::hash_f32(&z.heights.data);
            }
            println!("{} {seed}: {best:.0} ms, heights {hash:016x}", if plain { "plain" } else { "seeded" });
        }
    }
}
