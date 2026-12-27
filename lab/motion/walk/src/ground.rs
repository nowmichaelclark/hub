//! The ground that `lab/motion/ground` wrote: triangles of 1 m, as the bear
//! walks on them.
use std::path::Path;

pub const PART: usize = 1024;
pub type V3 = [f32; 3];

pub struct Ground { h: Vec<f32>, grip: Vec<f32>, wet: Vec<bool>, pub tilt: Option<f32> }
impl Ground {
    pub fn load(seed: u32) -> Ground {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../work/ground/{seed}.bin"));
        let b = std::fs::read(&p).unwrap_or_else(|_| panic!("no {}: run lab/motion/ground first", p.display()));
        let f = |i: usize| f32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
        let n = PART * PART;
        Ground { h: (0..n).map(|i| f(i * 3)).collect(), grip: (0..n).map(|i| f(i * 3 + 1)).collect(), wet: (0..n).map(|i| f(i * 3 + 2) > 0.5).collect(), tilt: None }
    }
    /// An endless plane that rises along +x at this angle.
    pub fn plane(degrees: f32) -> Ground { Ground { h: vec![], grip: vec![], wet: vec![], tilt: Some(degrees.to_radians().tan()) } }
    /// The height and the slopes along x and z.
    pub fn at(&self, x: f32, z: f32) -> (f32, f32, f32) {
        if let Some(t) = self.tilt { return (x * t, t, 0.0); }
        let m = (PART - 2) as f32;
        let (x, z) = (x.clamp(0.0, m), z.clamp(0.0, m));
        let (i, k) = (x as usize, z as usize);
        let (u, v) = (x - i as f32, z - k as f32);
        let g = |i: usize, k: usize| self.h[k * PART + i];
        let (a, b, c, d) = (g(i, k), g(i + 1, k), g(i, k + 1), g(i + 1, k + 1));
        if u + v < 1.0 { (a + (b - a) * u + (c - a) * v, b - a, c - a) } else { (d + (c - d) * (1.0 - u) + (b - d) * (1.0 - v), d - c, d - b) }
    }
    /// The height and the slopes as a body of this radius feels them.
    pub fn soft(&self, x: f32, z: f32, r: f32) -> (f32, f32, f32) {
        let mut s = (self.at(x, z).0, 0.0, 0.0);
        for (dx, dz) in [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)] {
            let a = self.at(x + dx, z + dz);
            s.1 += a.1 / 4.0;
            s.2 += a.2 / 4.0;
        }
        s
    }
    fn cell(x: f32, z: f32) -> usize { (z.round().clamp(0.0, 1023.0) as usize) * PART + x.round().clamp(0.0, 1023.0) as usize }
    pub fn grip(&self, x: f32, z: f32) -> f32 { if self.tilt.is_some() { 0.8 } else { self.grip[Self::cell(x, z)] } }
    pub fn wet(&self, x: f32, z: f32) -> bool { self.tilt.is_none() && self.wet[Self::cell(x, z)] }
}

/// A small random generator that is the same on all computers (SplitMix64).
pub struct Rng(pub u64);
impl Rng {
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }
}
pub fn quantile(v: &mut [f32], q: f32) -> f32 {
    v.sort_by(f32::total_cmp);
    if v.is_empty() { f32::NAN } else { v[((v.len() - 1) as f32 * q).round() as usize] }
}
