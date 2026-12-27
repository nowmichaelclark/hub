//! E5: the stones of real zones, picked by random numbers and by even ranks.
//! `cargo run --release --bin even_scatter [seeds] [folder]`
use bf_worldgen::highlands::{generate, HighlandsParams};
use bf_worldgen::scatter::{chunk_instances, exclusions, Class, ScatterParams};
use lab::{ms, quantile};

fn main() {
    lab::machine();
    let dir = std::env::args().nth(2);
    // The table is made once.
    bf_worldgen::ranks::rank01(0, 0, 0);
    for seed in lab::seeds(&[1, 7, 42]) {
        let zone = generate(seed, 2048, 1.0, &HighlandsParams::default());
        for class in [Class::Rock, Class::Pebble, Class::Shrub] {
            for even in [false, true] {
                let p = ScatterParams { even_ranks: even, ..Default::default() };
                let ex = exclusions(&zone, &[], &p);
                let chunk = p.chunk_m(class);
                // 600 m around the middle.
                let k = (300.0 / chunk) as i32;
                let mut best = f64::MAX;
                let mut all = Vec::new();
                for _ in 0..3 {
                    let (t, v) = ms(|| {
                        (-k..k).flat_map(|z| (-k..k).map(move |x| (x, z)))
                            .flat_map(|(x, z)| chunk_instances(&zone, &p, &ex, class, x, z))
                            .map(|i| [i.pos[0], i.pos[2]])
                            .collect::<Vec<_>>()
                    });
                    best = best.min(t);
                    all = v;
                }
                let cell = p.class(class).cell_m;
                // How many of the eight cells around a stone have one too: many
                // when stones lie in clumps.
                let key = |q: &[f32; 2]| ((q[0] / cell).floor() as i32, (q[1] / cell).floor() as i32);
                let has: std::collections::HashSet<_> = all.iter().map(key).collect();
                let mut near: Vec<f64> = all.iter().map(|q| {
                    let (x, z) = key(q);
                    (0..9).filter(|i| *i != 4 && has.contains(&(x + i % 3 - 1, z + i / 3 - 1))).count() as f64
                }).collect();
                near.sort_by(f64::total_cmp);
                let mean = near.iter().sum::<f64>() / near.len() as f64;
                let var = near.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / near.len() as f64;
                println!(
                    "seed {seed} {:<6} {}: {:>6} stand, {best:>6.1} ms | neighbors {mean:.2}, spread {:.2}, the most crowded 5%: {:.0}",
                    class.name(), if even { "ranks " } else { "random" }, all.len(), var.sqrt(), quantile(&near, 0.95)
                );
                if let Some(d) = &dir {
                    let w = 640;
                    let wide = if class == Class::Pebble { 100.0 } else { 600.0 };
                    let mut px = vec![1.0f32; w * w];
                    for q in &all {
                        for j in 0..9 {
                            let x = (q[0] / wide + 0.5) * w as f32 + (j % 3) as f32;
                            let y = (q[1] / wide + 0.5) * w as f32 + (j / 3) as f32;
                            if x >= 0.0 && y >= 0.0 && x < w as f32 && y < w as f32 {
                                px[y as usize * w + x as usize] = 0.0;
                            }
                        }
                    }
                    lab::gray(&format!("{d}/{seed}-{}-{}.png", class.name(), if even { "ranks" } else { "random" }), w, &px, 0.0, 1.0);
                }
            }
        }
    }
}
