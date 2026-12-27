//! S7: exact drawing from a chain with a memory of varying length, under rules.
//! Only sums, products and comparisons of f64 in a fixed order, so every
//! system gives the same bits. `python3 ../chain.py learn` wrote chain.json.
pub const MOVES: usize = 19;

pub struct Table { p: Vec<[f64; MOVES]>, next: Vec<[usize; MOVES]>, root: usize }

impl Table {
    /// The table of chain.json: lines of `[[context],[19 counts]]`.
    pub fn read(text: &str, memory: usize) -> Table {
        let mut rows: Vec<(Vec<i32>, Vec<f64>)> = Vec::new();
        for l in text.lines() {
            let l = l.trim_matches(|c| c == '[' || c == ']' || c == ',');
            let (c, n) = l.split_once("],[").map_or(("", l.trim_start_matches("],[")), |x| x);
            let c: Vec<i32> = c.split(',').filter_map(|x| x.trim_matches('[').parse().ok()).collect();
            if c.len() <= memory { rows.push((c, n.split(',').map(|x| x.trim_matches(']').parse().unwrap()).collect())); }
        }
        let find = |c: &[i32]| rows.iter().position(|r| r.0 == c);
        let mut t = Table { p: Vec::new(), next: Vec::new(), root: find(&[]).unwrap() };
        for (c, n) in &rows {
            let sum: f64 = n.iter().sum();
            t.p.push(std::array::from_fn(|m| n[m] / sum));
            t.next.push(std::array::from_fn(|m| {
                let mut w = c.clone(); w.push(m as i32 - 9);
                loop { if let Some(i) = find(&w) { break i; } w.remove(0); }
            }));
        }
        t
    }
    pub fn len(&self) -> usize { self.p.len() }
    pub fn is_empty(&self) -> bool { self.p.is_empty() }

    /// Draws a path of places; `ok[t * w + p]` weighs place `p` at note `t`.
    /// `b` is room to work in.
    pub fn draw(&self, ok: &[f64], w: usize, b: &mut Vec<f64>, rng: &mut impl FnMut() -> f64, out: &mut Vec<usize>) -> bool {
        let (n, c) = (ok.len() / w, self.p.len()); let layer = w * c;
        b.clear(); b.resize(n * layer, 0.0); b[(n - 1) * layer..].fill(1.0);
        for t in (0..n - 1).rev() {
            let (a, z) = b.split_at_mut((t + 1) * layer); let (a, z) = (&mut a[t * layer..], &z[..layer]); let ok = &ok[(t + 1) * w..]; let mut top = 0.0;
            for p in 0..w { for s in 0..c {
                let mut v = 0.0;
                for q in p.saturating_sub(9)..w.min(p + 10) { if ok[q] > 0.0 { let m = q + 9 - p; v += self.p[s][m] * ok[q] * z[q * c + self.next[s][m]]; } }
                a[p * c + s] = v; if v > top { top = v; }
            } }
            if top > 0.0 { for v in a { *v /= top; } }
        }
        out.clear(); let mut s = self.root; let mut row = vec![0.0; w];
        for t in 0..n {
            let from = out.last().copied();
            for (q, r) in row.iter_mut().enumerate() {
                let g = ok[t * w + q];
                *r = match from { None => g * b[q * c + s], Some(p) if q + 9 >= p && q <= p + 9 => { let m = q + 9 - p; self.p[s][m] * g * b[t * layer + q * c + self.next[s][m]] } _ => 0.0 };
            }
            let sum: f64 = row.iter().sum(); if !(sum > 0.0) { return false; }
            let u = rng() * sum; let mut a = 0.0; let mut pick = 0;
            for (q, &r) in row.iter().enumerate() { if r > 0.0 { pick = q; a += r; if u < a { break; } } }
            if let Some(p) = from { s = self.next[s][pick + 9 - p]; }
            out.push(pick);
        }
        true
    }
}

pub fn mulberry(mut a: u32) -> impl FnMut() -> f64 {
    move || { a = a.wrapping_add(0x6D2B_79F5); let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a); t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t; f64::from(t ^ (t >> 14)) / 4_294_967_296.0 }
}

/// Rules as a tune has them: notes, places, and about one note in six on a
/// beat where a quarter of the places are forbidden; the end is home.
pub fn rules(n: usize, w: usize, rng: &mut impl FnMut() -> f64) -> Vec<f64> {
    (0..n * w).map(|i| if i / w + 1 == n { f64::from(u8::from(i % w % 7 == 2)) } else if i / w % 2 == 0 && rng() < 0.25 { 0.0 } else { 1.0 }).collect()
}

/// A number made of 2,000 drawn tunes and of the bits of the tables behind them.
#[unsafe(no_mangle)]
pub extern "C" fn bits(memory: u32) -> u32 {
    let t = Table::read(include_str!("../../chain.json"), memory as usize); let (mut b, mut out, mut h) = (Vec::new(), Vec::new(), 0x811c_9dc5u32);
    let mut rng = mulberry(memory + 1);
    for k in 0..2000 { let ok = rules(6 + k % 30, 9 + k % 7, &mut rng); t.draw(&ok, 9 + k % 7, &mut b, &mut rng, &mut out);
        for &x in &out { h = (h ^ x as u32).wrapping_mul(0x0100_0193); } for v in b.iter().step_by(97) { let v = v.to_bits(); h = (h ^ (v as u32) ^ (v >> 32) as u32).wrapping_mul(0x0100_0193); } }
    h
}
