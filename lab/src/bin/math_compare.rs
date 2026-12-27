//! E2: compares two files of `math_library`.
const NAMES: [&str; 14] = [
    "hypot", "hypot with f64", "sqrt(x*x + z*z)", "powf", "exp", "ln", "atan2", "asin", "cbrt", "sin", "cos",
    "powf, own code", "exp, own code", "ln, own code",
];
fn main() {
    let read = |i| std::fs::read(std::env::args().nth(i).expect("two files")).expect("a file");
    let (a, b) = (read(1), read(2));
    let bits = |v: &[u8], i: usize| u32::from_le_bytes(v[i * 4..i * 4 + 4].try_into().unwrap());
    let n = a.len() / 4 / NAMES.len();
    for (k, name) in NAMES.iter().enumerate() {
        let (mut differ, mut most) = (0, 0u32);
        for i in 0..n {
            let j = i * NAMES.len() + k;
            let d = bits(&a, j).abs_diff(bits(&b, j));
            differ += usize::from(d > 0);
            most = most.max(d);
        }
        println!("{name:<18} {:.4}% of {n} inputs differ, at most {most} in the last place", differ as f64 / n as f64 * 100.0);
    }
    for (k, q) in [(0, 1), (3, 11), (4, 12), (5, 13)] {
        let differ = (0..n).filter(|i| bits(&a, i * NAMES.len() + k) != bits(&a, i * NAMES.len() + q)).count();
        println!("in the first file, {} and {} differ for {differ} inputs", NAMES[k], NAMES[q]);
    }
}
