//! E32: counts landforms in tiles of 128 m. For each world and each planted fault
//! it writes numbers for Python (`forms.py`).
//! `forms OUT.f32 301-340 [faults]`. One tile is a row of 32 numbers: the shares of
//! the ten forms at a look-out of 8 m, the same at 32 m, then the numbers of
//! `measure.rs` for the bare ground (7), then seed, kind of land, fault, tile, and
//! whether the fault touches the tile.
use lab_land::{faults::plant, land, list};
use bf_worldgen::measure::Measures;
use bf_worldgen::HeightMap;
use std::io::Write;

/// The ten forms of Jasiewicz and Stepinski (2013), from the number of the eight
/// directions in which the ground goes up and down.
/// 0 flat, 1 peak, 2 ridge, 3 shoulder, 4 spur, 5 slope, 6 hollow, 7 foot,
/// 8 valley, 9 pit.
const FORM: [[u8; 9]; 9] = [
    [0, 0, 0, 7, 7, 8, 8, 8, 9],
    [0, 0, 7, 7, 7, 8, 8, 8, 8],
    [0, 3, 5, 5, 6, 6, 8, 8, 8],
    [3, 3, 5, 5, 5, 6, 6, 6, 6],
    [3, 3, 4, 5, 5, 5, 5, 5, 5],
    [2, 2, 4, 4, 4, 4, 4, 4, 4],
    [2, 2, 2, 2, 2, 2, 2, 2, 2],
    [2, 2, 2, 2, 2, 2, 2, 2, 2],
    [1, 1, 1, 1, 1, 1, 1, 1, 1],
];
const TILE: usize = 64;

/// The form of each cell of a grid of 2 m.
pub fn forms(y: &[f32], n: usize, far: i32) -> Vec<u8> {
    let flat = 0.035f32;
    let mut out = vec![0u8; n * n];
    for j in 0..n {
        for i in 0..n {
            let here = y[j * n + i];
            let (mut ups, mut downs) = (0, 0);
            for (a, b) in [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)] {
                let (mut hi, mut lo) = (-9.0f32, 9.0f32);
                let long = if a != 0 && b != 0 { 2.8284 } else { 2.0 };
                for k in 1..=far {
                    let (p, q) = (i as i32 + a * k, j as i32 + b * k);
                    if p < 0 || q < 0 || p >= n as i32 || q >= n as i32 {
                        break;
                    }
                    let s = (y[q as usize * n + p as usize] - here) / (k as f32 * long);
                    hi = hi.max(s);
                    lo = lo.min(s);
                }
                // What stands higher over the level: the ground above or below.
                let turn = hi + lo;
                ups += usize::from(turn > flat);
                downs += usize::from(turn < -flat);
            }
            out[j * n + i] = FORM[downs.min(8)][ups.min(8)];
        }
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut out = std::io::BufWriter::new(std::fs::File::create(&a[0]).unwrap());
    let faults = if a.len() > 2 { 6 } else { 1 };
    let mut ms = Vec::new();
    for seed in list(&a[1]) {
        let (zone, _) = land(seed);
        let kind = zone.land.map_or(-1.0, |l| bf_worldgen::landform::Kind::ALL.iter().position(|k| *k == l.kind).unwrap() as f32);
        for fault in 0..faults {
            let mut h = zone.heights.clone();
            let (at, r) = if fault > 0 { plant(&mut h, fault, seed) } else { ([0.0; 2], -1.0) };
            let n = h.size / 2;
            let t = std::time::Instant::now();
            let y: Vec<f32> = (0..n * n).map(|c| h.data[c / n * 2 * h.size + c % n * 2]).collect();
            let near = forms(&y, n, 4);
            let far = forms(&y, n, 16);
            ms.push(t.elapsed().as_secs_f32() * 1000.0);
            for t in 0..(n / TILE) * (n / TILE) {
                let (tx, tz) = (t % (n / TILE), t / (n / TILE));
                let mid = [tx, tz].map(|v| (v as f32 + 0.5) * 128.0 - 1024.0);
                if mid[0].hypot(mid[1]) > 620.0 {
                    continue;
                }
                let mut row = [0.0f32; 32];
                for j in tz * TILE..(tz + 1) * TILE {
                    for i in tx * TILE..(tx + 1) * TILE {
                        row[usize::from(near[j * n + i])] += 1.0 / 4096.0;
                        row[10 + usize::from(far[j * n + i])] += 1.0 / 4096.0;
                    }
                }
                let part = HeightMap::from_fn(128, 1.0, |x, z| h.data[(tz * 128 + z) * h.size + tx * 128 + x]);
                let m = Measures::of_land(&part);
                row[20..27].copy_from_slice(&m.list()[..7]);
                let touch = (mid[0] - at[0]).hypot(mid[1] - at[1]) < r - 30.0;
                row[27..32].copy_from_slice(&[seed as f32, kind, fault as f32, t as f32, f32::from(u8::from(touch))]);
                for v in row {
                    out.write_all(&v.to_le_bytes()).unwrap();
                }
            }
        }
    }
    ms.sort_by(f32::total_cmp);
    println!("the count of a world: {:.0} ms", ms[ms.len() / 2]);
}
