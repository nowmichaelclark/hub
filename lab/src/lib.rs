//! Small helpers for the experiments: timing, spread, a hash and pictures.

pub mod looks;
pub mod ways;
pub mod ways_quick;
pub mod camera;
pub mod caves;
pub mod dunes;
pub mod rivers;
pub mod space;

use std::time::Instant;

/// The time of `f` in milliseconds, and its result.
pub fn ms<T>(f: impl FnOnce() -> T) -> (f64, T) {
    let t = Instant::now();
    let out = std::hint::black_box(f());
    (t.elapsed().as_secs_f64() * 1e3, out)
}

/// The smallest, the middle and the largest of some numbers.
pub fn spread(v: &[f64]) -> (f64, f64, f64) {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    (v[0], quantile(&v, 0.5), v[v.len() - 1])
}

/// The value at the part `q` (0 to 1) of a sorted list.
pub fn quantile(sorted: &[f64], q: f64) -> f64 {
    let at = q * (sorted.len() - 1) as f64;
    let (i, t) = (at.floor() as usize, at.fract());
    sorted[i] * (1.0 - t) + sorted[(i + 1).min(sorted.len() - 1)] * t
}

/// FNV-1a over the bits of the values: equal bits give equal numbers.
pub fn hash_f32(v: &[f32]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for x in v {
        for b in x.to_bits().to_le_bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

/// One 64-bit random number for a counter (SplitMix64).
pub fn mix(n: u64) -> u64 {
    let mut z = n.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(0x1234_5678_9ABC_DEF1);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A small random generator that is the same on all computers.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(1);
        mix(self.0)
    }
    /// From 0 to 1, without 1.
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The seeds of the command line (`1,2,3`), or some that the lab gives.
pub fn seeds(or: &[u32]) -> Vec<u32> {
    match std::env::args().nth(1) {
        Some(a) => a.split(',').map(|s| s.parse().expect("a seed")).collect(),
        None => or.to_vec(),
    }
}

/// The processor, the compiler settings and the threads, for the results.
pub fn machine() {
    let info = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let name = info.lines().find(|l| l.starts_with("model name")).unwrap_or("?");
    println!(
        "machine: {} | {} threads | {} {}",
        name.split(':').next_back().unwrap_or("?").trim(),
        rayon::current_num_threads(),
        std::env::consts::ARCH,
        std::env::consts::OS,
    );
}

/// Writes a gray picture. `v` goes from `lo` (black) to `hi` (white).
pub fn gray(path: &str, w: usize, v: &[f32], lo: f32, hi: f32) {
    let px: Vec<u8> = v
        .iter()
        .map(|x| ((x - lo) / (hi - lo) * 255.0).clamp(0.0, 255.0) as u8)
        .collect();
    let h = v.len() / w;
    image::save_buffer(path, &px, w as u32, h as u32, image::ColorType::L8).expect("a picture");
}

/// Writes a picture of heights with the light from the north-west.
pub fn relief(path: &str, w: usize, v: &[f32], cell: f32) {
    let h = v.len() / w;
    let at = |x: usize, z: usize| v[z.min(h - 1) * w + x.min(w - 1)];
    let px: Vec<f32> = (0..w * h)
        .map(|i| {
            let (x, z) = (i % w, i / w);
            let gx = (at(x + 1, z) - at(x.saturating_sub(1), z)) / (2.0 * cell);
            let gz = (at(x, z + 1) - at(x, z.saturating_sub(1))) / (2.0 * cell);
            let l = (gx * gx + gz * gz + 1.0).sqrt();
            (0.6 * gx + 0.6 * gz + 0.53) / l
        })
        .collect();
    gray(path, w, &px, -0.2, 1.0);
}
