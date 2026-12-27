//! What the chain costs, against a loop that takes about 314 us to make here.
use chain::{Table, bits, mulberry, rules};
use std::time::Instant;
fn main() {
    let text = include_str!("../../chain.json"); let mut rng = mulberry(1); let (mut b, mut out) = (Vec::new(), Vec::new());
    for memory in [3, 2, 1, 0] {
        let t = Table::read(text, memory);
        for (what, n, w) in [("way A, a tune of 24 notes", 24, 12), ("way B, five notes", 5, 12)] {
            let R: Vec<_> = (0..64).map(|_| rules(n, w, &mut rng)).collect(); let mut best = f64::INFINITY;
            for _ in 0..40 { let at = Instant::now(); for ok in &R { std::hint::black_box(t.draw(ok, w, &mut b, &mut rng, &mut out)); } best = best.min(at.elapsed().as_secs_f64() / 64.0); }
            println!("memory {memory} ({} contexts), {what}: {:.1} us", t.len(), best * 1e6);
        }
        println!("  bits {:08x}", bits(memory as u32));
    }
}
