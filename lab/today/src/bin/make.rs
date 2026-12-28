//! Makes one seeded zone again and again, for a sampling profiler.
//! `make SEED plain|seeded RUNS`
use bf_worldgen::recipe::{Base, ZoneRecipe};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let base = Base::default();
    let seed = a[1].parse().unwrap();
    let r = if a[2] == "plain" { ZoneRecipe::plain(seed, &base) } else { ZoneRecipe::seeded(seed, 0, 0, &base) };
    for _ in 0..a[3].parse::<u32>().unwrap() {
        let t = std::time::Instant::now();
        std::hint::black_box(bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands));
        println!("{:.0} ms", t.elapsed().as_secs_f64() * 1e3);
    }
}
