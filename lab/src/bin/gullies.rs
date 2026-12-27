//! E3: the erosion filter, faster. `cargo run --release --bin gullies [seeds]`
//!
//! The same ground (steps 1 to 4 of `generate`, without the fine noise) from
//! the game's filter, and from the ways of `erosion_filter/lanes.rs`.

use bf_worldgen::erosion_filter::erosion_filter;
use bf_worldgen::erosion_filter::lanes::{erosion_heights, N};
use bf_worldgen::highlands::{base_height, HighlandsParams};
use bf_worldgen::HeightMap;
use lab::{hash_f32, ms, seeds, spread};
use rayon::prelude::*;

const SIZE: usize = 2048;

fn main() {
    lab::machine();
    let p = HighlandsParams::default();
    let mut ratio: [Vec<f64>; 4] = Default::default();
    for seed in seeds(&[1, 7, 42]) {
        let world = |i: usize| i as f32 - 1024.0;
        let (t_base, base) =
            ms(|| HeightMap::from_fn(SIZE, 1.0, |x, z| base_height(world(x), world(z), seed, &p)));
        let (lo, hi) = base.min_max();
        let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        let r = 16isize;
        let input = |x: usize, z: usize| {
            let (x, z) = (x as isize, z as isize);
            let sx = (base.get(x + r, z) - base.get(x - r, z)) / 32.0;
            let sz = (base.get(x, z + r) - base.get(x, z - r)) / 32.0;
            (sx, sz, (base.get(x, z) - mid) / half)
        };
        let l = p.erosion_length_m;
        let s = seed ^ 0x5555_5555;
        let old = || {
            HeightMap::from_fn(SIZE, 1.0, |x, z| {
                let (sx, sz, f) = input(x, z);
                erosion_filter((world(x) / l, world(z) / l), (sx, sz), f, &p.erosion, s).height * l
            })
            .data
        };
        let lanes = |exact: bool, wide: bool| {
            let mut out = vec![0.0f32; SIZE * SIZE];
            out.par_chunks_mut(SIZE).enumerate().for_each(|(z, row)| {
                for (g, part) in row.chunks_exact_mut(N).enumerate() {
                    let (mut px, mut sx, mut sz, mut f) = ([0.0; N], [0.0; N], [0.0; N], [0.0; N]);
                    for i in 0..N {
                        let x = g * N + i;
                        px[i] = world(x) / l;
                        (sx[i], sz[i], f[i]) = input(x, z);
                    }
                    let q = (&px, world(z) / l, (&sx, &sz), &f);
                    let h = if exact {
                        erosion_heights::<true>(q.0, q.1, q.2, q.3, &p.erosion, s, wide)
                    } else {
                        erosion_heights::<false>(q.0, q.1, q.2, q.3, &p.erosion, s, wide)
                    };
                    for i in 0..N {
                        part[i] = h[i] * l;
                    }
                }
            });
            out
        };
        // Best of three each, in turns.
        let mut best = [f64::MAX; 5];
        let mut maps: Vec<Vec<f32>> = vec![Vec::new(); 5];
        for _ in 0..3 {
            for (k, best) in best.iter_mut().enumerate() {
                let (t, m) = match k {
                    0 => ms(old),
                    1 => ms(|| lanes(true, false)),
                    2 => ms(|| lanes(true, true)),
                    3 => ms(|| lanes(false, false)),
                    _ => ms(|| lanes(false, true)),
                };
                *best = best.min(t);
                maps[k] = m;
            }
        }
        println!("seed {seed}: base ground {t_base:.0} ms, filter today {:.0} ms", best[0]);
        for (k, name) in ["8 at once", "8 at once, AVX2", "8 at once, 32 bits", "8 at once, 32 bits, AVX2"].iter().enumerate() {
            let k = k + 1;
            let off = maps[0].iter().zip(&maps[k]).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
            let same = hash_f32(&maps[0]) == hash_f32(&maps[k]);
            println!(
                "  {name:<26} {:>5.0} ms, {:.2} times as fast, {}, the most off {off:.6} m",
                best[k], best[0] / best[k], if same { "same bits" } else { "other bits" }
            );
            ratio[k - 1].push(best[0] / best[k]);
        }
    }
    for r in &ratio {
        println!("slowest, middle and fastest gain: {:.2?}", spread(r));
    }
}
