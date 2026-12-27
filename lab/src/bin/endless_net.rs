//! E6: a net on the ground that never repeats, from one read of a texture.
//! `cargo run --release --bin endless_net [folder for pictures]`
//!
//! The baseline is the salt crust of the game (`salt_cells.rs`): one tile of
//! 16 m, side by side. Corner tiles: each corner of a grid has a kind, from a
//! hash. The points of the net are fixed by the kinds of the corners near
//! them, so every tile fits to its neighbours. The atlas is itself a piece of
//! such a net that has each arrangement of four corners once and fits to
//! itself (a De Bruijn torus), so plain filtering and mip levels work.

use bf_worldgen::noise::{hash01, hash2};
use bf_worldgen::salt_cells;
use lab::gray;
use rayon::prelude::*;
use std::f32::consts::TAU;

const HIGH_M: f32 = 0.07;
const RIDGE_M: f32 = 0.14;

/// A net with the look of the salt crust, on corners of `kinds` kinds.
struct Net {
    /// The side of a tile in metres, and the cells along it.
    side: f32,
    cells: [i32; 2],
    kinds: u32,
    /// The waves that bend and thicken the lines, as whole numbers for each
    /// tile: they are the same in all tiles. False: each point of the net has
    /// its own thickness in their place.
    waves: bool,
}

/// The hash value of a point of the net: it depends on the corners near it.
/// `strip` cells on each side of a line belong to that line.
fn point_key(net: &Net, c: i32, r: i32, corner: &dyn Fn(i32, i32) -> u32) -> i32 {
    let strip = 2;
    let one = |v: i32, n: i32| {
        let (t, at) = (v.div_euclid(n), v.rem_euclid(n));
        if at < strip {
            (t, true, at)
        } else if at >= n - strip {
            (t + 1, true, at - n)
        } else {
            (t, false, at)
        }
    };
    let (tx, line_x, ax) = one(c, net.cells[0]);
    let (tz, line_z, az) = one(r, net.cells[1]);
    let near = match (line_x, line_z) {
        (true, true) => 1000 + corner(tx, tz),
        (true, false) => 2000 + corner(tx, tz) * 16 + corner(tx, tz + 1),
        (false, true) => 3000 + corner(tx, tz) * 16 + corner(tx + 1, tz),
        (false, false) => {
            4000 + ((corner(tx, tz) * 4 + corner(tx + 1, tz)) * 4 + corner(tx, tz + 1)) * 4 + corner(tx + 1, tz + 1)
        }
    };
    (near as i32) << 12 | (ax + 32) << 6 | (az + 32)
}

impl Net {
    fn high(&self, x: f32, z: f32, corner: &dyn Fn(i32, i32) -> u32) -> f32 {
        self.high_of(x, z, &|c, r| point_key(self, c, r, corner))
    }

    fn high_free(&self, x: f32, z: f32) -> f32 {
        self.high_of(x, z, &|c, r| hash2(c, r, 0xF0) as i32)
    }

    fn high_of(&self, x: f32, z: f32, key_of: &dyn Fn(i32, i32) -> i32) -> f32 {
        let wave = |a: f32, b: f32, at: f32| (TAU * (a * x + b * z) / self.side + at).sin();
        let k = if self.side < 12.0 { 0.5 } else { 1.0 };
        let r = |v: f32| (v * k).round();
        let w = |a: f32, b: f32, at: f32| wave(r(a), r(b), at);
        let mut wide = 0.95 + 0.3 * w(3.0, 5.0, 0.4) + 0.3 * w(-7.0, 4.0, 1.9);
        let (dx, dz) = (
            0.07 * w(5.0, 17.0, 0.0) + 0.05 * w(-23.0, 11.0, 2.0),
            0.07 * w(19.0, -6.0, 1.0) + 0.05 * w(9.0, 25.0, 3.0),
        );
        let (x, z) = (x + dx, z + dz);
        let step = [self.side / self.cells[0] as f32, self.side / self.cells[1] as f32];
        let row = (z / step[1]).floor() as i32;
        let mut near = [(f32::MAX, 0); 2];
        for r in row - 2..=row + 2 {
            let shift = 0.5 * r.rem_euclid(2) as f32;
            let col = (x / step[0] - shift).floor() as i32;
            for c in col - 1..=col + 2 {
                let key = key_of(c, r);
                let at = |salt: u32| 0.42 * (hash01(key, 7, salt) - 0.5);
                let dx = (c as f32 + shift + 0.5 + at(0x5A17)) * step[0] - x;
                let dz = (r as f32 + 0.5 + at(0x5A18)) * step[1] - z;
                let d = (dx * dx + dz * dz).sqrt();
                if d < near[0].0 {
                    near = [(d, key), near[0]];
                } else if d < near[1].0 {
                    near[1] = (d, key);
                }
            }
        }
        if !self.waves {
            let own = |i: usize| hash01(near[i].1, 7, 0x5A19);
            wide = 0.35 + 0.6 * (own(0) + own(1));
        }
        let edge = 0.5 * (near[1].0 - near[0].0);
        let t = (1.0 - edge / (RIDGE_M * wide)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t) * wide.min(1.0)
    }
}

/// A picture that fits to itself, with its mip levels: tone and two slopes.
struct Map {
    side: f32,
    levels: Vec<(usize, Vec<[f32; 3]>)>,
}

impl Map {
    fn new(side: f32, n: usize, px: Vec<[f32; 3]>) -> Self {
        let mut levels = vec![(n, px)];
        while levels.last().unwrap().0 > 1 {
            let (n, p) = levels.last().unwrap();
            let h = n / 2;
            let q = (0..h * h)
                .map(|i| {
                    let (x, z) = (i % h * 2, i / h * 2);
                    let mut s = [0.0; 3];
                    for j in [z * n + x, z * n + x + 1, (z + 1) * n + x, (z + 1) * n + x + 1] {
                        for k in 0..3 {
                            s[k] += 0.25 * p[j][k];
                        }
                    }
                    s
                })
                .collect();
            levels.push((h, q));
        }
        Self { side, levels }
    }

    /// Bilinear, as the hardware does it.
    fn read(&self, x: f32, z: f32, level: usize) -> [f32; 3] {
        let (n, p) = &self.levels[level.min(self.levels.len() - 1)];
        let m = *n as i32;
        let (fx, fz) = (x / self.side * *n as f32 - 0.5, z / self.side * *n as f32 - 0.5);
        let (ix, iz) = (fx.floor(), fz.floor());
        let (u, v) = (fx - ix, fz - iz);
        let at = |a: i32, b: i32| p[((iz as i32 + b).rem_euclid(m) * m + (ix as i32 + a).rem_euclid(m)) as usize];
        let (a, b, c, d) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
        std::array::from_fn(|k| (a[k] * (1.0 - u) + b[k] * u) * (1.0 - v) + (c[k] * (1.0 - u) + d[k] * u) * v)
    }
}

/// Bytes as the game keeps them, back as numbers.
fn bytes(high: &[f32], n: usize, px: f32) -> Vec<[f32; 3]> {
    let mean = high.iter().sum::<f32>() / high.len() as f32;
    (0..n * n)
        .map(|i| {
            let (x, z) = (i % n, i / n);
            let at = |x: usize, z: usize| high[(z % n) * n + x % n] * HIGH_M;
            let s = |a: f32, b: f32| (127.0 * ((b - a) / (2.0 * px)).clamp(-1.0, 1.0)).round() / 127.0;
            let tone = (110.0 * (high[i] - mean)).round().clamp(-128.0, 127.0) / 127.0;
            [tone, s(at(x + n - 1, z), at(x + 1, z)), s(at(x, z + n - 1), at(x, z + 1))]
        })
        .collect()
}

/// A torus of `w` by `w` corners in which each arrangement of 2 x 2 kinds is
/// there once. A plain search, row by row.
fn torus(kinds: u32) -> (usize, Vec<u32>) {
    let w = (kinds * kinds) as usize;
    let mut m = vec![0u32; w * w];
    let mut used = vec![false; w * w];
    fn code(m: &[u32], w: usize, k: u32, x: usize, z: usize) -> usize {
        let at = |x: usize, z: usize| m[(z % w) * w + x % w];
        (((at(x, z) * k + at(x + 1, z)) * k + at(x, z + 1)) * k + at(x + 1, z + 1)) as usize
    }
    fn go(m: &mut Vec<u32>, used: &mut Vec<bool>, w: usize, k: u32, i: usize) -> bool {
        if i == w * w {
            return true;
        }
        let (x, z) = (i % w, i / w);
        for v in 0..k {
            m[i] = v;
            // The windows that this corner completes.
            let mut done = Vec::new();
            if z > 0 {
                if x > 0 {
                    done.push((x - 1, z - 1));
                }
                if x == w - 1 {
                    done.push((x, z - 1));
                }
            }
            if z == w - 1 {
                if x > 0 {
                    done.push((x - 1, z));
                }
                if x == w - 1 {
                    done.push((x, z));
                }
            }
            let mut put = Vec::new();
            let ok = done.iter().all(|&(a, b)| {
                let c = code(m, w, k, a, b);
                let free = !used[c];
                if free {
                    used[c] = true;
                    put.push(c);
                }
                free
            });
            if ok && go(m, used, w, k, i + 1) {
                return true;
            }
            for c in put {
                used[c] = false;
            }
        }
        m[i] = 0;
        false
    }
    assert!(go(&mut m, &mut used, w, kinds, 0), "no torus");
    (w, m)
}

/// Moves a place a few metres along long waves (51 to 80 m), so that a
/// tile lies nowhere as it does next door.
fn bend(x: f32, z: f32, k: f32) -> [f32; 2] {
    let s = |a: f32, b: f32, at: f32| (x * a + z * b + at).sin();
    [
        x + k * (2.6 * s(0.071, 0.043, 0.0) + 1.7 * s(-0.031, 0.117, 2.0)),
        z + k * (2.6 * s(-0.047, 0.067, 1.0) + 1.7 * s(0.109, 0.037, 4.0)),
    ]
}

/// A ground: tone and slopes at a place, in a mip level.
type Ground = Box<dyn Fn(f32, f32, usize) -> [f32; 3] + Sync>;

fn corner_ground(net: &Net, n: usize) -> (Ground, f64) {
    let (w, m) = torus(net.kinds);
    let t = std::time::Instant::now();
    let (all, px) = (w * n, net.side / n as f32);
    let high: Vec<f32> = (0..all * all)
        .into_par_iter()
        .map(|i| {
            let corner = |a: i32, b: i32| m[b.rem_euclid(w as i32) as usize * w + a.rem_euclid(w as i32) as usize];
            net.high((i % all) as f32 * px, (i / all) as f32 * px, &corner)
        })
        .collect();
    // The places are the corners of the pixels, as in the game.
    let map = Map::new(net.side * w as f32, all, bytes(&high, all, px));
    let took = t.elapsed().as_secs_f64() * 1e3;
    let k = net.kinds;
    let mut find = vec![0usize; w * w];
    for i in 0..w * w {
        let at = |x: usize, z: usize| m[(z % w) * w + x % w];
        let (x, z) = (i % w, i / w);
        let c = ((at(x, z) * k + at(x + 1, z)) * k + at(x, z + 1)) * k + at(x + 1, z + 1);
        find[c as usize] = i;
    }
    let side = net.side;
    let ground = move |x: f32, z: f32, level: usize| {
        // The centre of a pixel is half a pixel off the place it was made at.
        let (tx, tz) = ((x / side).floor(), (z / side).floor());
        let kind = |a: i32, b: i32| (u64::from(hash2(tx as i32 + a, tz as i32 + b, 0xC0) >> 8) * u64::from(k) >> 24) as u32;
        let c = ((kind(0, 0) * k + kind(1, 0)) * k + kind(0, 1)) * k + kind(1, 1);
        let i = find[c as usize];
        map.read(x - tx * side + (i % w) as f32 * side, z - tz * side + (i / w) as f32 * side, level)
    };
    (Box::new(ground), took)
}

fn main() {
    lab::machine();
    let dir = std::env::args().nth(1);
    let today = || {
        let n = salt_cells::TILE_PX;
        let t = salt_cells::tile();
        let px = t.chunks_exact(4).map(|p| std::array::from_fn(|k| (f32::from(p[k]) - 128.0) / 127.0)).collect();
        Map::new(salt_cells::TILE_M, n, px)
    };
    let mut ways: Vec<(&str, u32, f32, f64, Ground)> = Vec::new();
    let m = today();
    ways.push(("today, one tile of 16 m", 1, 1.0, 0.0, Box::new(move |x, z, l| m.read(x, z, l))));
    for (name, k) in [("bent by 1.3 m", 0.3), ("bent by 2.2 m", 0.5), ("bent by 3 m", 0.7), ("bent by 4.3 m", 1.0)] {
        let m = today();
        ways.push((name, 1, 1.0, 0.0, Box::new(move |x, z, l| {
            let [x, z] = bend(x, z, k);
            m.read(x, z, l)
        })));
        // How much the bend stretches the ground: the longest over the
        // shortest way across a small circle, and the change of its area.
        let mut t: Vec<[f32; 2]> = (0..40_000)
            .map(|i| {
                let (x, z) = ((i % 200) as f32 * 5.0, (i / 200) as f32 * 5.0);
                let (o, a, b) = (bend(x, z, k), bend(x + 0.5, z, k), bend(x, z + 0.5, k));
                let (e, f, g, h) = ((a[0] - o[0]) * 2.0, (b[0] - o[0]) * 2.0, (a[1] - o[1]) * 2.0, (b[1] - o[1]) * 2.0);
                let (p, q) = ((e + h).hypot(g - f), (e - h).hypot(g + f));
                [(p + q) / (p - q), 1.0 / (e * h - f * g)]
            })
            .collect();
        t.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let (mid, most) = (t[20_000][0], t[39_600][0]);
        t.sort_by(|a, b| a[1].total_cmp(&b[1]));
        println!("{name}: a cell is {mid:.2} times as long as wide on average, {most:.2} in the worst 1%; its area is {:.2} to {:.2} (98% of the ground)", t[400][1], t[39_600][1]);
    }
    let m = today();
    ways.push(("three blended reads (hex)", 3, 1.0, 0.0, Box::new(move |x, z, l| {
        // The triangles of Mikkelsen (2022), with sides of about 6 m.
        let (sx, sz) = (x / 6.0, z / 6.0);
        let (u, v) = (sx - sz * 0.57735, sz * 1.1547);
        let (iu, iv) = (u.floor(), v.floor());
        let (fu, fv) = (u - iu, v - iv);
        let up = 1.0 - fu - fv > 0.0;
        let (iu, iv) = (iu as i32, iv as i32);
        let three = if up {
            [(iu, iv, 1.0 - fu - fv), (iu + 1, iv, fu), (iu, iv + 1, fv)]
        } else {
            [(iu + 1, iv + 1, fu + fv - 1.0), (iu, iv + 1, 1.0 - fu), (iu + 1, iv, 1.0 - fv)]
        };
        let (mut out, mut all) = ([0.0; 3], 0.0);
        for (a, b, w) in three {
            let w = w.powi(7);
            let p = m.read(x + 16.0 * hash01(a, b, 1), z + 16.0 * hash01(a, b, 2), l);
            all += w;
            for k in 0..3 {
                out[k] += w * p[k];
            }
        }
        out.map(|v| v / all)
    })));
    let net = |side: f32, cells: [i32; 2], kinds, waves| Net { side, cells, kinds, waves };
    // For comparison: each point has its own hash, with no tile at all.
    let free = net(8.0, [5, 6], 2, false);
    let w = 4096usize;
    let high: Vec<f32> = (0..w * w).into_par_iter().map(|i| free.high_free((i % w) as f32 * 0.0625, (i / w) as f32 * 0.0625)).collect();
    let m = Map::new(256.0, w, bytes(&high, w, 0.0625));
    ways.push(("(no tile: each cell its own)", 0, 256.0, 0.0, Box::new(move |x, z, l| m.read(x, z, l))));
    for (name, net, n) in [
        ("corners 8 m, 2 kinds, waves", net(8.0, [5, 6], 2, true), 128),
        ("corners 8 m, 2 kinds", net(8.0, [5, 6], 2, false), 128),
        ("corners 16 m, 2 kinds", net(16.0, [10, 12], 2, false), 256),
        ("corners 8 m, 3 kinds", net(8.0, [5, 6], 3, false), 128),
    ] {
        let (g, took) = corner_ground(&net, n);
        let all = (net.kinds.pow(4) as usize * n * n) as f32;
        ways.push((name, 1, all / 65_536.0, took, g));
    }
    let (g, took) = corner_ground(&net(8.0, [5, 6], 2, false), 128);
    ways.push(("corners 8 m, bent by 2.2 m", 1, 4.0, took, Box::new(move |x, z, l| {
        let [x, z] = bend(x, z, 0.5);
        g(x, z, l)
    })));
    let mut first = (0.0, 0.0);
    println!("{:<30} {:>5} {:>6} {:>8} | {:>7} {:>14} | {:>5} | {:>8} {:>7} | steps at a seam / 99.9% inside, by level", "", "reads", "memory", "made in", "repeat", "at a shift of", "copy", "contrast", "slopes");
    for (name, reads, memory, took, g) in &ways {
        // The ground from above, one sample for each 0.25 m.
        let (w, cell, level) = (1024usize, 0.25f32, 2usize);
        let tone: Vec<f32> = (0..w * w).into_par_iter().map(|i| g((i % w) as f32 * cell + 0.01, (i / w) as f32 * cell + 0.01, level)[0]).collect();
        let reach = 256i32;
        let best = (0..(reach * reach * 2) as usize)
            .into_par_iter()
            .map(|i| {
                let (dx, dz) = ((i as i32 % (2 * reach)) - reach, i as i32 / (2 * reach));
                if dx * dx + dz * dz < 24 * 24 {
                    return (0.0f32, 0, 0);
                }
                let (mut ab, mut a2, mut b2) = (0.0f32, 0.0f32, 0.0f32);
                let mut z = 3;
                while z < w - reach as usize {
                    let mut x = reach as usize + z % 5;
                    while x < w - reach as usize {
                        let a = tone[z * w + x];
                        let b = tone[(z + dz as usize) * w + (x as i32 + dx) as usize];
                        ab += a * b;
                        a2 += a * a;
                        b2 += b * b;
                        x += 5;
                    }
                    z += 5;
                }
                (ab / (a2 * b2).sqrt(), dx, dz)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        // The best copy of a piece of 8 m, anywhere within 64 m of it.
        let copies: Vec<f32> = (0..24)
            .into_par_iter()
            .map(|p| {
                let (px, pz) = (300 + (hash01(p, 0, 5) * 400.0) as i32, 300 + (hash01(p, 1, 5) * 400.0) as i32);
                let piece = 32;
                let mut best = 0.0f32;
                for dz in 0..=reach {
                    for dx in -reach..=reach {
                        if dx * dx + dz * dz < 24 * 24 {
                            continue;
                        }
                        let (mut ab, mut a2, mut b2) = (0.0f32, 1e-9f32, 1e-9f32);
                        for j in (0..piece).step_by(2) {
                            for i in (0..piece).step_by(2) {
                                let a = tone[((pz + j) as usize) * w + (px + i) as usize];
                                let b = tone[((pz + j + dz) as usize) * w + (px + i + dx) as usize];
                                ab += a * b;
                                a2 += a * a;
                                b2 += b * b;
                            }
                        }
                        best = best.max(ab / (a2 * b2).sqrt());
                    }
                }
                best
            })
            .collect();
        let copy = copies.iter().sum::<f32>() / copies.len() as f32;
        // Contrast close by.
        let near: Vec<[f32; 3]> = (0..1600 * 1600).into_par_iter().map(|i| g((i % 1600) as f32 * 0.0937 + 60.03, (i / 1600) as f32 * 0.0937 + 60.03, 0)).collect();
        let rms = |k: &[usize]| (near.iter().map(|p| k.iter().map(|&k| p[k] * p[k]).sum::<f32>()).sum::<f32>() / near.len() as f32).sqrt();
        let (tone_rms, slope_rms) = (rms(&[0]), rms(&[1, 2]));
        if first.0 == 0.0 {
            first = (tone_rms, slope_rms);
        }
        // The jump over the lines of the 8 m grid against jumps of one texel
        // inside.
        let seams: Vec<String> = (0..6)
            .map(|l| {
                let texel = 0.0625 * (1 << l) as f32;
                let jump = |x: f32, z: f32, e: f32| (g(x - e, z, l)[0] - g(x + e, z, l)[0]).abs();
                let mut inside: Vec<f32> = (0..20_000).map(|i| jump(3.1 + 0.37 * i as f32 % 200.0, 0.0173 * i as f32, texel * 0.5)).collect();
                let seam = (0..20_000).map(|i| jump(8.0 * (i % 25) as f32, 0.0173 * i as f32, 0.0005)).fold(0.0, f32::max);
                format!("{:.3}/{:.3}", seam, { inside.sort_by(f32::total_cmp); inside[19_980] })
            })
            .collect();
        println!(
            "{name:<30} {reads:>5} {memory:>6.1} {took:>5.0} ms | {:>7.2} {:>6.1}, {:>5.1} m | {:>5.2} | {:>8.2} {:>7.2} | {}",
            best.0, best.1 as f32 * cell, best.2 as f32 * cell, copy, tone_rms / first.0, slope_rms / first.1, seams.join("  ")
        );
        if let Some(d) = &dir {
            let file = name.replace([',', ' ', '(', ')'], "_");
            gray(&format!("{d}/far-{file}.png"), 512, &(0..512 * 512).map(|i| tone[i / 512 * w + i % 512]).collect::<Vec<_>>(), -0.35, 0.5);
            let close: Vec<f32> = (0..512 * 512).map(|i| { let p = g((i % 512) as f32 * 0.0625 + 90.0, (i / 512) as f32 * 0.0625 + 90.0, 0); p[0] - 0.6 * p[1] - 0.6 * p[2] }).collect();
            gray(&format!("{d}/near-{file}.png"), 512, &close, -0.7, 1.0);
        }
    }
}
