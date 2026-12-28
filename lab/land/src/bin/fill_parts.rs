//! E36: where the time of a chunk of loose rocks goes: with the fallen rock and
//! without. `fill_parts 301-303`
use lab_land::{land, list};
use bf_worldgen::scatter::{chunk_instances, exclusions, Class};
use std::time::Instant;

fn main() {
    for seed in list(&std::env::args().nth(1).unwrap()) {
        let (mut z, r) = land(seed);
        let p = &r.scatter;
        let ex = exclusions(&z, &[], p);
        let time = |z: &bf_worldgen::Zone, class: Class| -> (f32, usize) {
            let k = (600.0 / p.chunk_m(class)).ceil() as i32;
            let mut n = 0;
            let ms = (0..7)
                .map(|_| {
                    let t = Instant::now();
                    n = (0..4 * k * k)
                        .map(|c| chunk_instances(z, p, &ex, class, c % (2 * k) - k, c / (2 * k) - k).len())
                        .sum();
                    t.elapsed().as_secs_f32() * 1.0e3 / (4 * k * k) as f32
                })
                .fold(f32::MAX, f32::min);
            (ms, n / (4 * k * k) as usize)
        };
        let all = [time(&z, Class::Rock), time(&z, Class::Pebble)];
        z.fallen = Default::default();
        let old = [time(&z, Class::Rock), time(&z, Class::Pebble)];
        println!("{seed} slots {} exclusions {} | rock {:.3} ms for {} (without {:.3} for {}) | pebble {:.3} for {} (without {:.3} for {})",
            z.slots.len(), ex.len(), all[0].0, all[0].1, old[0].0, old[0].1, all[1].0, all[1].1, old[1].0, old[1].1);
    }
}
