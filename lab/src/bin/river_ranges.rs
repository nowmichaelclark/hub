//! E4: ranges that rivers made, in the game's generator.
//! `cargo run --release --bin river_ranges [seeds] [folder for pictures]`
use bf_worldgen::erosion_filter::ErosionParams;
use bf_worldgen::evolve::{evolve, EvolveParams};
use bf_worldgen::erosion_filter::erosion_filter;
use bf_worldgen::highlands::{base_height, generate, HighlandsParams};
use bf_worldgen::noise::fbm;
use bf_worldgen::HeightMap;
use bf_worldgen::water::WaterKind;
use lab::rivers::laws;
use lab::{ms, relief, seeds};

/// The ground before the drainage step, as `generate` makes it (without
/// `remove_spikes`, which moves little).
fn before_water(seed: u32, p: &HighlandsParams) -> Vec<f32> {
    let n = 2048;
    let w = |i: usize| i as f32 - 1024.0;
    let made = p.evolve.map(|e| evolve(seed, &e));
    let base = HeightMap::from_fn(n, 1.0, |x, z| match &made {
        None => base_height(w(x), w(z), seed, p),
        Some(r) => {
            let l = p.floor_wavelength_m;
            let floor = fbm(w(x) / l, w(z) / l, seed ^ 0xAAAA_AAAA, 3, 2.0, 0.5).value;
            r.at(w(x), w(z)) * p.relief_m + (floor * 0.5 + 0.5) * p.floor_height_m
        }
    });
    let (lo, hi) = base.min_max();
    let r = p.slope_radius_m as isize;
    let k = p.erosion_length_m;
    HeightMap::from_fn(n, 1.0, |x, z| {
        let (xi, zi) = (x as isize, z as isize);
        let run = 2.0 * r as f32;
        let slope = (
            (base.get(xi + r, zi) - base.get(xi - r, zi)) / run,
            (base.get(xi, zi + r) - base.get(xi, zi - r)) / run,
        );
        let h = base.get(xi, zi);
        let fade = (h - (lo + hi) * 0.5) / ((hi - lo) * 0.5);
        let e = erosion_filter((w(x) / k, w(z) / k), slope, fade, &p.erosion, seed ^ 0x5555_5555);
        let d = p.detail_wavelength_m;
        h + e.height * k + fbm(w(x) / d, w(z) / d, seed ^ 0x6666_6666, 3, 2.0, 0.5).value * p.detail_height_m
    })
    .data
}

fn main() {
    lab::machine();
    let dir = std::env::args().nth(2);
    for seed in seeds(&[1, 7]) {
        println!("seed {seed}");
        let d = EvolveParams::default();
        let today = HighlandsParams::default();
        let fine = |scale: f32, strength: f32| ErosionParams { scale, strength, ..today.erosion };
        for (name, e, relief_m, erosion) in [
            ("today", None, 430.0, today.erosion),
            ("rivers", Some(EvolveParams { creep_m: 25.0, ..d }), 340.0, fine(0.05, 0.12)),
            ("rivers, no lakes", Some(EvolveParams { creep_m: 25.0, lakes: 0, ..d }), 340.0, fine(0.05, 0.12)),
            ("rivers, fine valleys", Some(EvolveParams { creep_m: 12.0, ..d }), 340.0, fine(0.05, 0.12)),
            ("rivers, young land", Some(EvolveParams { age: 0.4, creep_m: 25.0, ..d }), 340.0, fine(0.05, 0.12)),
            ("rivers, no gullies", Some(EvolveParams { creep_m: 25.0, ..d }), 340.0, fine(0.05, 0.0)),
            ("rivers, no flat floors", Some(EvolveParams { creep_m: 25.0, floor_part: 0.0, ..d }), 340.0, fine(0.05, 0.12)),
        ] {
            let p = HighlandsParams { evolve: e, relief_m, erosion, ..today.clone() };
            let t = e.map_or(0.0, |e| ms(|| evolve(seed, &e)).0);
            let (t_all, zone) = ms(|| generate(seed, 2048, 1.0, &p));
            let h = &zone.heights.data;
            // The laws on every fourth sample.
            let n = 512;
            let some: Vec<f32> = (0..n * n).map(|i| h[i / n * 4 * 2048 + i % n * 4]).collect();
            let l = laws(&some, n, 4.0, 2.0e3, 5.0e5);
            let raw = before_water(seed, &p);
            let part_raw: Vec<f32> = (0..n * n).map(|i| raw[i / n * 4 * 2048 + i % n * 4]).collect();
            let lr = laws(&part_raw, n, 4.0, 2.0e3, 5.0e5);
            let moved = raw.iter().zip(h).map(|(a, b)| f64::from((a - b).abs())).sum::<f64>() / raw.len() as f64;
            let mut steep = [0usize; 3];
            for z in 1..2047 {
                for x in 1..2047 {
                    let gx = (h[z * 2048 + x + 1] - h[z * 2048 + x - 1]) * 0.5;
                    let gz = (h[(z + 1) * 2048 + x] - h[(z - 1) * 2048 + x]) * 0.5;
                    let s = (gx * gx + gz * gz).sqrt();
                    steep[0] += usize::from(s < 0.27);
                    steep[1] += usize::from(s < 0.7);
                    steep[2] += usize::from(s > 1.2);
                }
            }
            let part = |k: usize| steep[k] as f32 / (2046.0 * 2046.0) * 100.0;
            println!(
                "  {name:<26} model {t:>4.0} ms, zone {t_all:>5.0} ms | before the water: hollows {:.1}%, {:.2} m deep on average; moved {moved:.2} m | Hack {:.2}, areas {:.2}, slope {:.2} | hollows {:.1}%, {:.2} m | under 15 degrees {:.0}%, under 35 {:.0}%, over 50 {:.0}% | {} waters, {} falls",
                lr.hollow * 100.0, lr.hollow_m, l.hack, l.areas, l.slope, l.hollow * 100.0, l.hollow_m, part(0), part(1), part(2),
                zone.water.bodies.len(), zone.water.falls.len()
            );
            let mut lakes: Vec<f32> = zone.water.bodies.iter().filter(|b| b.kind != WaterKind::River).map(|b| b.area_m2).collect();
            lakes.sort_by(|a, b| b.total_cmp(a));
            println!("{:>28} lakes and ponds {}, the largest {:.0?} m2", "", lakes.len(), &lakes[..lakes.len().min(6)]);
            if let Some(d) = &dir {
                let half: Vec<f32> = (0..1024 * 1024).map(|i| h[i / 1024 * 2 * 2048 + i % 1024 * 2]).collect();
                relief(&format!("{d}/{seed}-{}.png", name.replace([' ', ','], "_")), 1024, &half, 2.0);
            }
        }
    }
}
