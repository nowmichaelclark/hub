//! Makes one zone again and again, for times and for a sampling profiler.
//! `make SEED plain|seeded|rivers RUNS`
use bf_worldgen::recipe::{Base, ZoneRecipe};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let base = Base::default();
    let seed = a[1].parse().unwrap();
    let mut r = if a[2] == "seeded" { ZoneRecipe::seeded(seed, 0, 0, &base) } else { ZoneRecipe::plain(seed, &base) };
    if a[2] == "rivers" {
        bf_worldgen::evolve::turn_on(&mut r.highlands);
    }
    for _ in 0..a[3].parse::<u32>().unwrap() {
        let t = std::time::Instant::now();
        std::hint::black_box(bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands));
        println!("{:.0} ms", t.elapsed().as_secs_f64() * 1e3);
    }
}
