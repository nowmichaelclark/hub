//! E5: stones that lie evenly. `cargo run --release --bin even_stones [seeds] [folder]`
//!
//! A grid of cells, one place in each, and a rule that picks the cells. The
//! rules: a random number (today), the formula R2, and the rank of a table.

use bf_worldgen::noise::hash01;
use bf_worldgen::ranks::{rank01, TILE};
use lab::{ms, quantile, seeds};

const N: i32 = 256;

type Points = Vec<[f32; 2]>;

/// The places of the taken cells, in cells. As in the game, a place is random
/// in its cell.
fn taken(seed: u32, part: f32, free: f32, roll: &dyn Fn(i32, i32) -> f32) -> Points {
    let mut out = Vec::new();
    for y in 0..N {
        for x in 0..N {
            if roll(x, y) < part {
                out.push([
                    x as f32 + 0.5 - free * 0.5 + free * hash01(x, y, seed ^ 1),
                    y as f32 + 0.5 - free * 0.5 + free * hash01(x, y, seed ^ 3),
                ]);
            }
        }
    }
    out
}

/// Poisson disks by random tries, as many as `part` asks for (the best case).
fn disks(seed: u32, part: f32) -> Points {
    let want = (part * (N * N) as f32) as usize;
    // Densest random disks fill about 0.7 r^2 for each point.
    let r = (0.66 / part).sqrt();
    let g = N as usize;
    let cell = r / 2f32.sqrt();
    let m = (g as f32 / cell).ceil() as usize + 1;
    let mut grid = vec![usize::MAX; m * m];
    let mut out: Points = Vec::new();
    let mut rng = lab::Rng(u64::from(seed) * 77);
    for _ in 0..want * 400 {
        let p = [rng.unit() as f32 * g as f32, rng.unit() as f32 * g as f32];
        let (a, b) = ((p[0] / cell) as usize, (p[1] / cell) as usize);
        let near = |i: usize| i.saturating_sub(2);
        let ok = (near(b)..(b + 3).min(m)).all(|y| {
            (near(a)..(a + 3).min(m)).all(|x| {
                let q = grid[y * m + x];
                q == usize::MAX || (out[q][0] - p[0]).powi(2) + (out[q][1] - p[1]).powi(2) >= r * r
            })
        });
        if ok {
            grid[b * m + a] = out.len();
            out.push(p);
        }
        if out.len() >= want {
            break;
        }
    }
    out
}

struct Even {
    /// The variance of the count in windows, over the mean (1: pure chance).
    windows: f64,
    /// The largest empty circle, in mean distances between points.
    hole: f64,
    /// The nearest neighbour: the 5 percent closest, in mean distances.
    close: f64,
}

fn measure(p: &Points) -> Even {
    let n = N as f32;
    let mean = (n * n / p.len() as f32).sqrt();
    // Windows that hold 10 on average, at many places.
    let w = (10.0f32).sqrt() * mean;
    let b = 64usize;
    let mut bins = vec![Vec::new(); b * b];
    let k = b as f32 / n;
    for q in p {
        bins[(q[1] * k) as usize * b + (q[0] * k) as usize].push(*q);
    }
    let near = |x: f32, y: f32, r: f32, f: &mut dyn FnMut([f32; 2])| {
        let lo = |v: f32| ((v - r).max(0.0) * k) as usize;
        let hi = |v: f32| (((v + r) * k) as usize).min(b - 1);
        for j in lo(y)..=hi(y) {
            for i in lo(x)..=hi(x) {
                bins[j * b + i].iter().for_each(|q| f(*q));
            }
        }
    };
    let mut rng = lab::Rng(5);
    let (mut s, mut s2) = (0.0f64, 0.0f64);
    let tries = 4000;
    for _ in 0..tries {
        let (x, y) = (rng.unit() as f32 * (n - w) + w * 0.5, rng.unit() as f32 * (n - w) + w * 0.5);
        let mut c = 0;
        near(x, y, w * 0.5, &mut |q| c += i32::from((q[0] - x).abs() < w * 0.5 && (q[1] - y).abs() < w * 0.5));
        s += f64::from(c);
        s2 += f64::from(c * c);
    }
    let m = s / f64::from(tries);
    let windows = (s2 / f64::from(tries) - m * m) / m;
    let mut hole = 0.0f32;
    let r = mean * 6.0;
    for j in 0..N * 2 {
        for i in 0..N * 2 {
            let (x, y) = (i as f32 * 0.5, j as f32 * 0.5);
            if x < r || y < r || x > n - r || y > n - r {
                continue;
            }
            let mut d = r * r;
            near(x, y, mean * 2.0, &mut |q| d = d.min((q[0] - x).powi(2) + (q[1] - y).powi(2)));
            if d >= 4.0 * mean * mean {
                near(x, y, r, &mut |q| d = d.min((q[0] - x).powi(2) + (q[1] - y).powi(2)));
            }
            hole = hole.max(d.sqrt());
        }
    }
    let mut dist: Vec<f64> = p
        .iter()
        .map(|a| {
            let mut d = f32::MAX;
            near(a[0], a[1], mean * 3.0, &mut |q| {
                if q != *a {
                    d = d.min((q[0] - a[0]).powi(2) + (q[1] - a[1]).powi(2));
                }
            });
            f64::from(d.sqrt() / mean)
        })
        .collect();
    dist.sort_by(f64::total_cmp);
    Even { windows, hole: f64::from(hole / mean), close: quantile(&dist, 0.05) }
}

fn main() {
    lab::machine();
    let dir = std::env::args().nth(2);
    let (t, _) = ms(|| rank01(0, 0, 0));
    println!("the table of {TILE} x {TILE} ranks: {t:.0} ms, once");
    let list = seeds(&[1, 2, 3, 4, 5, 6, 7, 8]);
    for part in [0.05f32, 0.1, 0.2, 0.35, 0.5, 0.8] {
        println!("{:.0}% of the cells", part * 100.0);
        for name in ["today: random", "formula R2", "table of ranks", "table, half free", "Poisson disks"] {
            let mut all = [Vec::new(), Vec::new(), Vec::new()];
            for &seed in &list {
                let p = match name {
                    "today: random" => taken(seed, part, 0.8, &|x, y| hash01(x, y, seed)),
                    "formula R2" => taken(seed, part, 0.8, &|x, y| {
                        let v = f64::from(x) * 0.754_877_666_246_692_7 + f64::from(y) * 0.569_840_290_998_053_2 + f64::from(hash01(0, 0, seed));
                        (v - v.floor()) as f32
                    }),
                    "table of ranks" => taken(seed, part, 0.8, &|x, y| rank01(x, y, seed)),
                    "table, half free" => taken(seed, part, 0.4, &|x, y| rank01(x, y, seed)),
                    _ => disks(seed, part),
                };
                let e = measure(&p);
                all[0].push(e.windows);
                all[1].push(e.hole);
                all[2].push(e.close);
                if let (Some(d), 1) = (&dir, seed) {
                    let mut px = vec![1.0f32; 512 * 512];
                    for q in &p {
                        for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            let (x, y) = ((q[0] * 4.0) as usize + i, (q[1] * 4.0) as usize + j);
                            if x < 512 && y < 512 {
                                px[y * 512 + x] = 0.0;
                            }
                        }
                    }
                    lab::gray(&format!("{d}/{:.0}-{}.png", part * 100.0, name.replace([':', ' '], "_")), 512, &px, 0.0, 1.0);
                }
            }
            let m = |k: usize| lab::spread(&all[k]);
            println!(
                "  {name:<16} windows {:.3} ({:.3} to {:.3}) | largest hole {:.2} ({:.2} to {:.2}) | closest 5% {:.2}",
                m(0).1, m(0).0, m(0).2, m(1).1, m(1).0, m(1).2, m(2).1
            );
        }
    }
}
