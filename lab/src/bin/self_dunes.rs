//! E13: dunes that form themselves, on the sandy ground of real worlds.
//! Needs patch 04.
//!
//!     cargo run --release --bin self_dunes -- find 1 200      (worlds with dunes)
//!     cargo run --release --bin self_dunes -- 26,31 [picture folder]

use bf_worldgen::caves::Caves;
use bf_worldgen::dunes::lay_dunes;
use bf_worldgen::recipe::{Base, ZoneRecipe};
use lab::{ms, quantile};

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
            let n = z.heights.size;
            let wind = bf_worldgen::dunes::wind(z.seed);
            let (mut slope, mut up, mut down, mut deep) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            for i in (0..n * (n - 1)).filter(|i| i % n < n - 1 && z.dunes.get(*i).is_some_and(|d| *d > 200)) {
                let h = &z.heights.data;
                let (dx, dz) = (h[i + 1] - h[i], h[i + n] - h[i]);
                let along = f64::from(dx * wind[0] + dz * wind[1]);
                slope.push(f64::from(dx.hypot(dz)));
                if along > 0.05 { up.push(along) } else if along < -0.05 { down.push(-along) }
                deep.push(f64::from(h[i] - zone.heights.data[i]));
            }
            for v in [&mut slope, &mut up, &mut down, &mut deep] {
                v.sort_by(f64::total_cmp);
                v.push(*v.last().unwrap_or(&0.0));
            }
            // What stands in the wind of a bear: steeper than 40 degrees.
            let steep = slope.iter().filter(|s| **s > 0.84).count() as f64 / slope.len() as f64;
            println!(
                "{seed} {}: {t:.0} ms, same bits {same} | sand on {:.1} ha | deep: half {:.1}, 99 % {:.1}, most {:.1} m | slope: half {:.2}, 99 % {:.2}, most {:.2}, over 40 degrees {:.3} % | up the wind side half {:.2}, behind half {:.2}, 9 in 10 {:.2}",
                if by_wind { "wind   " } else { "formula" }, slope.len() as f64 / 1e4,
                quantile(&deep, 0.5), quantile(&deep, 0.99), deep[deep.len() - 1],
                quantile(&slope, 0.5), quantile(&slope, 0.99), slope[slope.len() - 1], steep * 100.0,
                quantile(&up, 0.5), quantile(&down, 0.5), quantile(&down, 0.9)
            );
            if let (Some(dir), Some(s)) = (arg(2), z.sand_plain) {
                // The plain, 700 m wide.
                let w = 700usize;
                let from = |a: f32| (a as i64 + n as i64 / 2 - w as i64 / 2).clamp(0, (n - w) as i64) as usize;
                let (x0, z0) = (from(s.at[0]), from(s.at[1]));
                let v: Vec<f32> = (0..w * w).map(|i| z.heights.data[(z0 + i / w) * n + x0 + i % w]).collect();
                lab::relief(&format!("{dir}/plain-{seed}-{by_wind}.png"), w, &v, 1.0);
            }
        }
    }
}
