//! E32: faults that a generator could make, planted on purpose.

use bf_worldgen::HeightMap;

/// Plants a fault in a disc of 200 m: about a tenth of the ground of the bear.
pub fn plant(h: &mut HeightMap, fault: usize, seed: u32) -> ([f32; 2], f32) {
    let u = |k| bf_worldgen::noise::hash01(k, fault as i32, seed) * 2.0 - 1.0;
    let (at, r) = ([u(1) * 380.0, u(2) * 380.0], 200.0);
    let half = h.size as f32 * 0.5;
    let clean = h.data.clone();
    let n = h.size;
    for z in 12..n - 12 {
        for x in 12..n - 12 {
            let d = (x as f32 - half - at[0]).hypot(z as f32 - half - at[1]);
            if d > r {
                continue;
            }
            let c = z * n + x;
            let soft = ((r - d) / 20.0).min(1.0);
            let own = clean[c];
            let new = match fault {
                // Rounded to steps of 2 m.
                1 => (own / 2.0).round() * 2.0,
                // Teeth of one sample.
                2 => own + if bf_worldgen::noise::hash01(x as i32, z as i32, seed) < 0.03 { 1.5 } else { 0.0 },
                // Smooth ground: the mean of 17 by 17 samples.
                3 => {
                    let mut s = 0.0;
                    for b in (0..17).step_by(2) {
                        for a in (0..17).step_by(2) {
                            s += clean[(z + b - 8) * n + x + a - 8];
                        }
                    }
                    s / 81.0
                }
                // A seam: one side stands 2 m higher.
                4 => own + if (x as f32 - half) > at[0] + 0.3 * (z as f32 - half - at[1]) { 2.0 } else { 0.0 },
                // The lattice of a grid of 8 m.
                _ => own + 0.5 * (1.0 - ((x % 8) as f32 / 4.0 - 1.0).abs()) * (1.0 - ((z % 8) as f32 / 4.0 - 1.0).abs()),
            };
            h.data[c] = own + (new - own) * soft;
        }
    }
    (at, r)
}
