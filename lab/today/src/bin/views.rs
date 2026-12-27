//! Pictures of today's game against the lab's patches, with sun and shadow, so
//! that a person can judge them. A drawing, not the game: no engine, no
//! shader and no fog of the game.
//! `cargo run --release --bin views DIR [rivers|scatter|tiles] [seeds]`
use bf_worldgen::highlands::{generate, HighlandsParams, Zone};
use bf_worldgen::recipe::{Base, ZoneRecipe};
use bf_worldgen::scatter::{chunk_instances, exclusions, Class, ScatterParams};
use bf_worldgen::{dunes, lava, salt_cells};
use rayon::prelude::*;

type V = [f32; 3];
fn add(a: V, b: V, k: f32) -> V {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(a: V) -> V {
    let l = dot(a, a).sqrt().max(1e-9);
    a.map(|v| v / l)
}
fn mix(a: V, b: V, t: f32) -> V {
    add(a.map(|v| v * (1.0 - t)), b, t)
}
fn srgb(v: f32) -> u8 {
    (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8
}
fn linear(v: u8) -> f32 {
    (f32::from(v) / 255.0).powf(2.2)
}

const SUN: V = [-0.62, 0.52, 0.58];
const SKY: V = [0.42, 0.58, 0.80];

struct Eye {
    at: V,
    ahead: V,
    side: V,
    up: V,
    zoom: f32,
}

impl Eye {
    fn new(at: V, to: V, zoom: f32) -> Self {
        let ahead = unit(add(to, at, -1.0));
        let side = unit([-ahead[2], 0.0, ahead[0]]);
        let up = [
            side[1] * ahead[2] - side[2] * ahead[1],
            side[2] * ahead[0] - side[0] * ahead[2],
            side[0] * ahead[1] - side[1] * ahead[0],
        ];
        Self { at, ahead, side, up, zoom }
    }
    /// The ray of a place in the picture (-1 to 1 across).
    fn ray(&self, x: f32, y: f32) -> V {
        unit(add(add(self.ahead.map(|v| v * self.zoom), self.side, x), self.up, y))
    }
}

fn picture(file: &str, w: usize, h: usize, look: impl Fn(f32, f32) -> V + Sync) {
    let px: Vec<u8> = (0..w * h)
        .into_par_iter()
        .flat_map_iter(|i| {
            let mut c = [0.0; 3];
            for s in 0..4 {
                let x = (i % w) as f32 + 0.25 + 0.5 * (s % 2) as f32;
                let y = (i / w) as f32 + 0.25 + 0.5 * (s / 2) as f32;
                let half = w as f32 * 0.5;
                c = add(c, look((x - half) / half, (h as f32 * 0.5 - y) / half), 0.25);
            }
            c.map(srgb)
        })
        .collect();
    image::save_buffer(file, &px, w as u32, h as u32, image::ColorType::Rgb8).expect("save");
    println!("{file}");
}

fn sky(d: V) -> V {
    mix([0.80, 0.84, 0.86], SKY, (d[1] * 2.5).clamp(0.0, 1.0))
}

/// The land with its water, as one height for each sample.
struct Land {
    top: Vec<f32>,
    wet: Vec<bool>,
    colour: Vec<[u8; 3]>,
    n: usize,
    high: f32,
}

impl Land {
    fn new(z: &Zone) -> Self {
        let n = z.heights.size;
        let half = n as f32 * 0.5;
        let found: Vec<(f32, bool)> = (0..n * n)
            .into_par_iter()
            .map(|i| {
                let h = z.heights.data[i];
                let at = z.water.at(&z.heights, (i % n) as f32 - half, (i / n) as f32 - half);
                at.map_or((h, false), |w| (h + w.depth, w.depth > 0.05))
            })
            .collect();
        Self {
            top: found.iter().map(|f| f.0).collect(),
            wet: found.iter().map(|f| f.1).collect(),
            colour: z.ground_colours(),
            n,
            high: found.iter().map(|f| f.0).fold(0.0, f32::max),
        }
    }
    fn at(&self, x: f32, z: f32) -> f32 {
        let half = self.n as f32 * 0.5;
        let top = self.n as f32 - 1.001;
        let (x, z) = ((x + half).clamp(0.0, top), (z + half).clamp(0.0, top));
        let (i, j) = (x as usize, z as usize);
        let (a, b) = (x - i as f32, z - j as f32);
        let g = |i: usize, j: usize| self.top[j * self.n + i];
        (g(i, j) * (1.0 - a) + g(i + 1, j) * a) * (1.0 - b)
            + (g(i, j + 1) * (1.0 - a) + g(i + 1, j + 1) * a) * b
    }
    fn inside(&self, p: V) -> bool {
        let half = self.n as f32 * 0.5 - 2.0;
        p[0].abs() < half && p[2].abs() < half
    }
    fn normal(&self, x: f32, z: f32, e: f32) -> V {
        unit([self.at(x - e, z) - self.at(x + e, z), 2.0 * e, self.at(x, z - e) - self.at(x, z + e)])
    }
    fn hit(&self, from: V, d: V, far: f32) -> Option<f32> {
        let (mut t, mut before) = (0.5, 0.0);
        while t < far {
            let p = add(from, d, t);
            if !self.inside(p) || (p[1] > self.high && d[1] > 0.0) {
                if self.inside(p) || t > 1.0 {
                    return None;
                }
            }
            let over = p[1] - self.at(p[0], p[2]);
            if over < 0.0 {
                let (mut a, mut b) = (before, t);
                for _ in 0..8 {
                    let m = 0.5 * (a + b);
                    let q = add(from, d, m);
                    if q[1] < self.at(q[0], q[2]) {
                        b = m;
                    } else {
                        a = m;
                    }
                }
                return Some(b);
            }
            before = t;
            t += (over * 0.35).clamp(0.25 + t * 0.0012, 14.0);
        }
        None
    }
    fn look(&self, from: V, d: V) -> (V, f32) {
        let Some(t) = self.hit(from, d, 2600.0) else {
            return (sky(d), f32::INFINITY);
        };
        let p = add(from, d, t);
        let half = self.n as f32 * 0.5;
        let i = (p[2] + half) as usize * self.n + (p[0] + half) as usize;
        let sun = unit(SUN);
        let n = self.normal(p[0], p[2], 0.7 + t * 0.001);
        let lit = if self.hit(add(p, n, 0.3), sun, 700.0).is_some() { 0.0 } else { dot(n, sun).max(0.0) };
        let c = if self.wet[i] {
            let r = [d[0], -d[1], d[2]];
            let f = 0.06 + 0.8 * (1.0 + d[1]).clamp(0.0, 1.0).powi(4);
            mix([0.05, 0.16, 0.19], sky(r), f)
        } else {
            let own = self.colour[i].map(linear);
            [0, 1, 2].map(|k| own[k] * (lit * [1.55, 1.42, 1.2][k] + (0.35 + 0.25 * n[1]) * [0.62, 0.72, 0.9][k]))
        };
        (mix(c, [0.68, 0.74, 0.80], 1.0 - (-t / 2600.0).exp()), t)
    }
}

fn rivers(dir: &str, seeds: &[u32]) {
    for &seed in seeds {
        for way in ["before", "after"] {
            let mut r = ZoneRecipe::plain(seed, &Base::default());
            if way == "after" {
                bf_worldgen::evolve::turn_on(&mut r.highlands);
            }
            let zone = generate(r.zone_seed(), 2048, 1.0, &r.highlands);
            let land = Land::new(&zone);
            for (k, (x, z)) in [(-760.0f32, 620.0f32), (700.0, -700.0)].into_iter().enumerate() {
                // From the highest ground near the place.
                let best = (-12..=12)
                    .flat_map(|a| (-12..=12).map(move |b| (x + a as f32 * 15.0, z + b as f32 * 15.0)))
                    .max_by(|a, b| land.at(a.0, a.1).total_cmp(&land.at(b.0, b.1)))
                    .unwrap();
                let y = land.at(best.0, best.1) + 45.0;
                let eye = Eye::new([best.0, y, best.1], [0.0, y - 260.0, 0.0], 1.25);
                picture(&format!("{dir}/rivers-{seed}-{k}-{way}.png"), 1200, 620, |a, b| land.look(eye.at, eye.ray(a, b)).0);
            }
        }
    }
}

fn scatter(dir: &str, seeds: &[u32]) {
    for &seed in seeds {
        let zone = generate(seed, 2048, 1.0, &HighlandsParams::default());
        let land = Land::new(&zone);
        // The flattest dry place for a picture.
        let (cx, cz) = (-20..=20)
            .flat_map(|a| (-20..=20).map(move |b| (a as f32 * 40.0, b as f32 * 40.0)))
            .min_by(|a, b| {
                let rough = |p: &(f32, f32)| -> f32 {
                    (0..81)
                        .map(|i| {
                            let (x, z) = (p.0 + (i % 9 - 4) as f32 * 12.0, p.1 + (i / 9 - 4) as f32 * 12.0);
                            let wet = zone.water.at(&zone.heights, x, z).is_some();
                            (land.at(x, z) - land.at(p.0, p.1)).abs() + if wet { 50.0 } else { 0.0 }
                        })
                        .sum()
                };
                rough(a).total_cmp(&rough(b))
            })
            .unwrap();
        for way in ["before", "after"] {
            let p = ScatterParams { even_ranks: way == "after", ..Default::default() };
            let ex = exclusions(&zone, &[], &p);
            let mut all = Vec::new();
            for class in [Class::Rock, Class::Pebble, Class::Shrub] {
                let c = p.chunk_m(class);
                let reach = (110.0 / c).ceil() as i32;
                let (i, j) = ((cx / c).floor() as i32, (cz / c).floor() as i32);
                for z in j - reach..=j + reach {
                    for x in i - reach..=i + reach {
                        all.extend(chunk_instances(&zone, &p, &ex, class, x, z).into_iter().map(|v| (class, v)));
                    }
                }
            }
            println!("seed {seed} {way} at {cx} {cz}: {} props", all.len());
            // A grid of 4 m with the props that reach into each cell.
            let g = 4.0f32;
            let m = 64usize;
            let cell = |x: f32, z: f32| [((x - cx) / g + 32.0) as i32, ((z - cz) / g + 32.0) as i32];
            let mut grid = vec![Vec::new(); m * m];
            for (k, (_, v)) in all.iter().enumerate() {
                let r = 0.5 * v.scale[0].max(v.scale[2]);
                let (a, b) = (cell(v.pos[0] - r, v.pos[2] - r), cell(v.pos[0] + r, v.pos[2] + r));
                for z in a[1].max(0)..=b[1].min(63) {
                    for x in a[0].max(0)..=b[0].min(63) {
                        grid[z as usize * m + x as usize].push(k);
                    }
                }
            }
            let sun = unit(SUN);
            // The nearest prop on a way: a round body for each.
            let prop = |from: V, d: V, far: f32| -> Option<(f32, V, usize)> {
                let mut best: Option<(f32, V, usize)> = None;
                let mut last = [-9, -9];
                let mut t = 0.0;
                while t < far && best.is_none_or(|b| b.0 > t - g) {
                    let q = add(from, d, t);
                    let c = cell(q[0], q[2]);
                    t += 0.4;
                    if c == last || c.iter().any(|v| !(0..64).contains(v)) {
                        continue;
                    }
                    last = c;
                    for &k in &grid[c[1] as usize * m + c[0] as usize] {
                        let v = &all[k].1;
                        let r = [0.5 * v.scale[0], 0.5 * v.scale[1].max(0.05), 0.5 * v.scale[2]];
                        let lift = if all[k].0 == Class::Shrub { 0.9 } else { 0.45 };
                        let o = [0, 1, 2].map(|i| (from[i] - v.pos[i] - if i == 1 { r[1] * lift } else { 0.0 }) / r[i]);
                        let e = [0, 1, 2].map(|i| d[i] / r[i]);
                        let (a, b, c) = (dot(e, e), dot(o, e), dot(o, o) - 1.0);
                        let s = b * b - a * c;
                        if s > 0.0 {
                            let hit = (-b - s.sqrt()) / a;
                            if hit > 0.01 && hit < far && best.is_none_or(|b| hit < b.0) {
                                let n = add(o, e, hit);
                                best = Some((hit, unit([0, 1, 2].map(|i| n[i] / r[i])), k));
                            }
                        }
                    }
                }
                best
            };
            let at = [cx - 34.0, land.at(cx - 34.0, cz + 48.0) + 15.0, cz + 48.0];
            let eye = Eye::new(at, [cx + 6.0, land.at(cx, cz), cz - 4.0], 1.5);
            picture(&format!("{dir}/scatter-{seed}-{way}.png"), 1200, 620, |a, b| {
                let d = eye.ray(a, b);
                let (mut c, t) = land.look(eye.at, d);
                if let Some((hit, n, k)) = prop(eye.at, d, t.min(260.0)) {
                    let v = &all[k];
                    let own = if v.0 == Class::Shrub { [0.10, 0.16, 0.05] } else { mix([0.30, 0.17, 0.10], [0.24, 0.23, 0.22], v.1.tone) };
                    let p = add(eye.at, d, hit);
                    let lit = if prop(add(p, n, 0.02), sun, 12.0).is_some() { 0.0 } else { dot(n, sun).max(0.0) };
                    c = [0, 1, 2].map(|i| own[i] * v.1.shade * (1.5 * lit + (0.4 + 0.3 * n[1]) * [0.62, 0.72, 0.9][i]));
                } else if t < 260.0 && prop(add(add(eye.at, d, t), [0.0, 1.0, 0.0], 0.03), sun, 12.0).is_some() {
                    c = c.map(|v| v * 0.42);
                }
                c
            });
        }
    }
}

/// A tile of the game, read as the shader reads it.
struct Tile {
    px: Vec<u8>,
    n: usize,
    m: f32,
}
impl Tile {
    /// The mean over a square of `wide` metres round a place (0 to 1).
    fn read(&self, x: f32, z: f32, wide: f32) -> [f32; 4] {
        let one = self.m / self.n as f32;
        let k = ((wide / one).ceil() as i32).clamp(1, 24);
        let mut out = [0.0; 4];
        for j in 0..k {
            for i in 0..k {
                let u = (x + ((i as f32 + 0.5) / k as f32 - 0.5) * wide) / one - 0.5;
                let v = (z + ((j as f32 + 0.5) / k as f32 - 0.5) * wide) / one - 0.5;
                let (a, b) = (u.floor(), v.floor());
                let (fu, fv) = (u - a, v - b);
                for (di, dj, w) in [(0, 0, (1.0 - fu) * (1.0 - fv)), (1, 0, fu * (1.0 - fv)), (0, 1, (1.0 - fu) * fv), (1, 1, fu * fv)] {
                    let c = |v: f32, d: i32| (v as i32 + d).rem_euclid(self.n as i32) as usize;
                    let i = (c(b, dj) * self.n + c(a, di)) * 4;
                    for (q, o) in out.iter_mut().enumerate() {
                        *o += w * f32::from(self.px[i + q]) / 255.0;
                    }
                }
            }
        }
        out.map(|v| v / (k * k) as f32)
    }
}

fn bend(x: f32, z: f32) -> [f32; 2] {
    let s = |a: f32, b: f32, c: f32| (x * a + z * b + c).sin();
    let w = [s(0.071, 0.043, 0.0), s(-0.031, 0.117, 2.0), s(-0.047, 0.067, 1.0), s(0.109, 0.037, 4.0)];
    [x + 1.3 * w[0] + 0.85 * w[1], z + 1.3 * w[2] + 0.85 * w[3]]
}

fn tiles(dir: &str) {
    let all = [
        ("salt", Tile { px: salt_cells::tile(), n: salt_cells::TILE_PX, m: salt_cells::TILE_M }),
        ("sand", Tile { px: dunes::ripples(), n: dunes::RIPPLE_TILE_PX, m: dunes::RIPPLE_TILE_M }),
        ("lava", Tile { px: lava::tile(), n: lava::TILE_PX, m: lava::TILE_M }),
    ];
    let sun = unit(SUN);
    for (name, tile) in &all {
        for way in ["before", "after"] {
            let high = if *name == "sand" { 20.0 } else { 44.0 };
            let eye = Eye::new([0.0, high, 0.0], [high * 1.45, 0.0, 0.01], 1.2);
            picture(&format!("{dir}/{name}-{way}.png"), 1200, 620, |a, b| {
                let d = eye.ray(a, b);
                if d[1] > -0.004 {
                    return sky(d);
                }
                let t = -eye.at[1] / d[1];
                let p = add(eye.at, d, t);
                let [x, z] = if way == "after" { bend(p[0], p[2]) } else { [p[0], p[2]] };
                let wide = (t * 0.0008 / (-d[1]).max(0.05)).min(tile.m * 0.8);
                let c = tile.read(x, z, wide);
                let s = c.map(|v| v * 2.0 - 1.0);
                let n = |g: f32, b: f32| unit([-g, 1.0, -b]);
                let light = |own: V, n: V| [0, 1, 2].map(|k| own[k] * (dot(n, sun).max(0.0) * [1.5, 1.4, 1.2][k] + 0.42 * [0.65, 0.75, 0.9][k]));
                let col = match *name {
                    "salt" => light([0.74, 0.71, 0.66].map(|v| v * (1.0 + s[0])), n(s[1], s[2])),
                    "sand" => light([0.56, 0.36, 0.19].map(|v| v * (1.0 + s[0])), n(s[1], s[2])),
                    _ => {
                        let heat = 0.42f32;
                        let edge = |a: f32, b: f32, v: f32| {
                            let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
                            t * t * (3.0 - 2.0 * t)
                        };
                        let open = edge(1.0 - 0.95 * heat, 1.15 - 0.6 * heat, c[0]);
                        let hot = [1.0, 0.17, 0.015].map(|v| v * (0.35 + heat));
                        add(light([0.075, 0.068, 0.065].map(|v| v * (0.5 + c[3])), n(s[1], s[2])), hot, open * 2.2)
                    }
                };
                mix(col, [0.70, 0.76, 0.82], 1.0 - (-t / 900.0).exp())
            });
        }
    }
}

fn main() {
    let dir = std::env::args().nth(1).expect("a folder");
    let part = std::env::args().nth(2).unwrap_or_default();
    let seeds: Vec<u32> = std::env::args().nth(3).map_or(vec![2, 7], |v| v.split(',').map(|s| s.parse().unwrap()).collect());
    let on = |p: &str| part.is_empty() || part == p;
    if on("tiles") {
        tiles(&dir);
    }
    if on("scatter") {
        scatter(&dir, &seeds);
    }
    if on("rivers") {
        rivers(&dir, &seeds);
    }
}
