//! E2: which functions of the math library give other bits?
//! Prints one bit pattern for each of many inputs, as a hash for each block
//! of inputs, or writes all of them to a file to compare two builds.

use bf_worldgen::detmath::SameBits;
use lab::Rng;
use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("a file to write");
    let mut f = std::io::BufWriter::new(std::fs::File::create(path).expect("a file"));
    let mut rng = Rng(7);
    let n = 2_000_000;
    let mut put = |v: f32| f.write_all(&v.to_bits().to_le_bytes()).expect("space");
    for _ in 0..n {
        // The sizes that the generator uses: lengths in meters.
        let (a, b) = ((rng.unit() * 2000.0 - 1000.0) as f32, (rng.unit() * 2000.0 - 1000.0) as f32);
        let u = rng.unit() as f32;
        put(a.hypot(b));
        put(((f64::from(a) * f64::from(a) + f64::from(b) * f64::from(b)).sqrt()) as f32);
        put((a * a + b * b).sqrt());
        put((u * 4.0).powf(0.25 + 2.0 * (b.abs() / 1000.0)));
        put((a / 100.0).exp());
        put(u.max(1e-6).ln());
        put(a.atan2(b));
        put((a / 1000.0).asin());
        put(a.cbrt());
        put(a.sin());
        put(a.cos());
        put((u * 4.0).same_powf(0.25 + 2.0 * (b.abs() / 1000.0)));
        put((a / 100.0).same_exp());
        put(u.max(1e-6).same_ln());
    }
}
