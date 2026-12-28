//! The bare ground from above, lit from the side: `shade OUT.png seed x z [metres] [plain]`.
use lab_land::{eye, land};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize| a[i].parse::<f32>().unwrap();
    let z = if a.iter().any(|w| w == "plain") {
        let r = bf_worldgen::recipe::ZoneRecipe::plain(n(1) as u32, &Default::default());
        bf_worldgen::highlands::generate(r.zone_seed(), 2048, 1.0, &r.highlands)
    } else {
        land(n(1) as u32).0
    };
    let wide = a.get(4).map_or(160.0, |v| v.parse().unwrap());
    const W: usize = 640;
    let m = wide / W as f32;
    let mut px = vec![[0u8; 3]; W * W];
    let h = |x: f32, y: f32| z.heights.sample_world(x, y);
    for j in 0..W {
        for i in 0..W {
            let (x, y) = (n(2) + (i as f32 - 320.0) * m, n(3) + (j as f32 - 320.0) * m);
            let (dx, dz) = (h(x + 0.7, y) - h(x - 0.7, y), h(x, y + 0.7) - h(x, y - 0.7));
            let (dx, dz) = (dx / 1.4, dz / 1.4);
            let l = (0.75 - 0.6 * dx - 0.35 * dz) / (1.0 + dx * dx + dz * dz).sqrt();
            let l = 40.0 + 200.0 * l.clamp(0.0, 1.0);
            px[j * W + i] = if z.water.body_at(x, y).is_some() { [l * 0.5, l * 0.7, l] } else { [l, l * 0.97, l * 0.9] }
                .map(|v: f32| v as u8);
        }
    }
    eye::save(&a[0], W, px.as_flattened());
}
