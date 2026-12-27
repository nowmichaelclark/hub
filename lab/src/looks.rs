//! What a world looks like: measures of a recipe, measures of a made world,
//! the distance between two worlds, and a picture for the eye (E21).

use bf_worldgen::highlands::{generate, Zone};
use bf_worldgen::recipe::{Dial, ZoneRecipe};
use rayon::prelude::*;

/// The measures of one world, in groups. A distance gives each group the same
/// weight.
pub type Groups = Vec<Vec<f32>>;

/// The recipe alone: no world is made.
pub fn of_recipe(r: &ZoneRecipe) -> Groups {
    let h = &r.highlands;
    let mut kinds = vec![0.0; 23];
    let place = |k| bf_worldgen::landform::Kind::ALL.iter().position(|q| *q == k).unwrap();
    match &h.land {
        Some(l) => {
            kinds[place(l.kind)] = 1.0;
            if let Some(s) = l.second {
                kinds[place(l.kind)] = 0.7;
                kinds[place(s)] = 0.7;
            }
        }
        None => kinds[22] = 1.0,
    }
    let g = &r.looks.ground;
    let on = |b: bool| f32::from(u8::from(b));
    vec![
        kinds,
        [g.flat, g.flat2, g.rock, g.band].concat(),
        [r.looks.haze, r.looks.sky_top].concat(),
        Dial::ALL.iter().map(|d| r.dials.get(*d)).collect(),
        vec![
            on(h.dunes.height_m > 0.0),
            on(h.lava.flows > 0),
            on(h.holes.most > 0),
            on(h.cones.most > 0),
            on(h.slots.most > 0),
            on(r.looks.mineral.is_some()),
        ],
    ]
}

/// The weights of the groups of a recipe, set after the first look and tested
/// on 40 new sets: land, ground colors, sky, dials, features.
pub const EYE: [f32; 5] = [1.0, 1.0, 2.0, 0.0, 0.0];

/// A made world: `size` samples each way over the same 2048 m.
pub fn world(r: &ZoneRecipe, size: usize) -> Zone {
    generate(r.zone_seed(), size, 2048.0 / size as f32, &r.highlands)
}

/// The number of places each way where a world is measured.
const N: usize = 128;

/// The measures of a made world: its shape, its steepness, its water, the
/// colours of the ground and of the sky.
pub fn of_world(r: &ZoneRecipe, zone: &Zone) -> Groups {
    let h = &zone.heights;
    let step = 2048.0 / N as f32;
    let at = |i: usize| (i as f32 + 0.5 - N as f32 * 0.5) * step;
    let colours = zone.ground_colours_in(&r.looks.ground);
    let (mut ys, mut wet, mut rgb, mut water) = (Vec::new(), 0.0, [0.0f32; 3], [0.0f32; 3]);
    let (mut steep, mut rough) = ([0.0f32; 4], [0.0f32; 3]);
    let (mut xx, mut zz, mut xz) = (0.0f32, 0.0f32, 0.0f32);
    for iz in 0..N {
        for ix in 0..N {
            let (x, z) = (at(ix), at(iz));
            let y = h.sample_world(x, z);
            ys.push(y);
            // Slopes over 16 m, so that a coarse map measures the same thing.
            let dx = (h.sample_world(x + 8.0, z) - h.sample_world(x - 8.0, z)) / 16.0;
            let dz = (h.sample_world(x, z + 8.0) - h.sample_world(x, z - 8.0)) / 16.0;
            let s = dx.hypot(dz);
            steep[if s < 0.2 { 0 } else if s < 0.6 { 1 } else if s < 1.2 { 2 } else { 3 }] += 1.0;
            xx += dx * dx;
            zz += dz * dz;
            xz += dx * dz;
            for (k, m) in [16.0f32, 64.0, 256.0].into_iter().enumerate() {
                let bend = h.sample_world(x + m, z) + h.sample_world(x - m, z) + h.sample_world(x, z + m) + h.sample_world(x, z - m) - 4.0 * y;
                rough[k] += bend.abs() / m;
            }
            if let Some(w) = zone.water.at(h, x, z) {
                wet += 1.0;
                for k in 0..3 {
                    water[k] += w.body.deep_colour[k];
                }
            } else {
                let c = colours[(((z / h.spacing) + h.size as f32 * 0.5) as usize).min(h.size - 1) * h.size + (((x / h.spacing) + h.size as f32 * 0.5) as usize).min(h.size - 1)];
                for k in 0..3 {
                    rgb[k] += f32::from(c[k]) / 255.0;
                }
            }
        }
    }
    let n = (N * N) as f32;
    ys.sort_by(f32::total_cmp);
    let q = |t: f32| ys[(t * (n - 1.0)) as usize];
    let range = (q(0.98) - q(0.02)).max(1.0);
    let line = ((xx - zz).powi(2) + 4.0 * xz * xz).sqrt() / (xx + zz).max(1e-6);
    vec![
        vec![(range / 100.0).ln(), 2.0 * (q(0.5) - q(0.02)) / range, 2.0 * (q(0.25) - q(0.02)) / range, 2.0 * (q(0.75) - q(0.02)) / range],
        steep.map(|s| s / n).to_vec(),
        rough.iter().map(|v| (v / n).ln()).chain([line]).collect(),
        vec![(wet / n).sqrt(), water[0] / n, water[1] / n, water[2] / n],
        rgb.map(|c| c / (n - wet).max(1.0)).to_vec(),
        [r.looks.haze, r.looks.sky_top].concat(),
    ]
}

/// The distance between two worlds, with the same weight for each group.
pub struct Ruler(Vec<f32>, Vec<f32>);

impl Ruler {
    /// `many`: some worlds, to learn how far two worlds of chance are apart.
    pub fn new(many: &[Groups]) -> Self {
        let mut sum = vec![0.0f64; many[0].len()];
        for (i, a) in many.iter().enumerate() {
            for b in &many[..i] {
                for (g, s) in sum.iter_mut().enumerate() {
                    *s += f64::from(gap(&a[g], &b[g]));
                }
            }
        }
        let pairs = (many.len() * (many.len() - 1) / 2) as f64;
        Self(sum.iter().map(|s| (s / pairs) as f32).collect(), vec![1.0; sum.len()])
    }
    /// The same with a weight for each group.
    pub fn weighted(many: &[Groups], weights: &[f32]) -> Self {
        Self(Self::new(many).0, weights.to_vec())
    }
    /// 1 is the mean of two worlds of chance.
    pub fn between(&self, a: &Groups, b: &Groups) -> f32 {
        let s: f32 = (0..self.0.len()).map(|g| self.1[g] * gap(&a[g], &b[g]) / self.0[g].max(1e-9)).sum();
        s / self.1.iter().sum::<f32>()
    }
    pub fn part(&self, g: usize, a: &Groups, b: &Groups) -> f32 {
        gap(&a[g], &b[g]) / self.0[g].max(1e-9)
    }
}

fn gap(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(p, q)| (p - q).powi(2)).sum::<f32>().sqrt()
}

/// How varied the ground is inside one world: the entropy of slope, height and
/// water over the places of the zone, in bits.
pub fn inside(zone: &Zone) -> f32 {
    let h = &zone.heights;
    let (lo, hi) = h.min_max();
    let mut n = [0.0f32; 60];
    for i in 0..N * N {
        let (x, z) = ((i % N) as f32 * 16.0 - 1016.0, (i / N) as f32 * 16.0 - 1016.0);
        let dx = (h.sample_world(x + 8.0, z) - h.sample_world(x - 8.0, z)) / 16.0;
        let dz = (h.sample_world(x, z + 8.0) - h.sample_world(x, z - 8.0)) / 16.0;
        let s = dx.hypot(dz);
        let s = [0.1, 0.3, 0.7, 1.2].iter().filter(|t| s > **t).count();
        let y = (((h.sample_world(x, z) - lo) / (hi - lo).max(1.0)) * 5.99) as usize;
        let w = usize::from(zone.water.at(h, x, z).is_some());
        n[(s * 6 + y.min(5)) * 2 + w] += 1.0;
    }
    let all = (N * N) as f32;
    n.iter().filter(|c| **c > 0.0).map(|c| -(c / all) * (c / all).log2()).sum()
}

/// The width and the height of the picture of one world.
pub const SIZE: (usize, usize) = (320, 520);
const SUN: [f32; 3] = [0.52, 0.56, 0.64];

/// A map in the colours of the ground, and under it the view from the start
/// point to the highest place.
pub fn picture(r: &ZoneRecipe, zone: &Zone) -> Vec<u8> {
    let (w, map) = (SIZE.0, SIZE.0);
    let high = SIZE.1 - map - 4;
    let h = &zone.heights;
    let colours = zone.ground_colours_in(&r.looks.ground);
    let look = |x: f32, z: f32, far: f32| -> [f32; 3] {
        let e = (far * 0.004).max(1.0);
        let dx = (h.sample_world(x + e, z) - h.sample_world(x - e, z)) / (2.0 * e);
        let dz = (h.sample_world(x, z + e) - h.sample_world(x, z - e)) / (2.0 * e);
        let l = (1.0 + dx * dx + dz * dz).sqrt();
        let sun = ((-dx * SUN[0] + SUN[1] - dz * SUN[2]) / l).max(0.0);
        let i = |v: f32| ((v / h.spacing + h.size as f32 * 0.5).max(0.0) as usize).min(h.size - 1);
        let c = colours[i(z) * h.size + i(x)].map(|v| f32::from(v) / 255.0);
        if let Some(b) = zone.water.at(h, x, z) {
            let t = (b.depth / b.body.clarity_m.max(0.2)).min(1.0) * 0.5 + 0.5;
            return [0, 1, 2].map(|k| c[k] * 0.7 * (1.0 - t) + b.body.deep_colour[k] * t);
        }
        c.map(|v| v * (0.9 * sun + 0.45))
    };
    let mut out = vec![0u8; SIZE.0 * SIZE.1 * 3];
    let byte = |c: [f32; 3]| c.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
    let (sx, sz) = zone.start_point();
    let mut top = [0.0f32, f32::MIN, 0.0];
    for i in 0..100 * 100 {
        let (x, z) = ((i % 100) as f32 * 14.0 - 700.0, (i / 100) as f32 * 14.0 - 700.0);
        let y = h.sample_world(x, z);
        if y > top[1] && (x - sx).hypot(z - sz) > 250.0 {
            top = [x, y, z];
        }
    }
    let eye = [sx, h.sample_world(sx, sz) + 2.5, sz];
    let l = (top[0] - sx).hypot(top[2] - sz);
    let (fx, fz) = ((top[0] - sx) / l, (top[2] - sz) / l);
    let edge = 1020.0f32;
    out.par_chunks_mut(w * 3).enumerate().for_each(|(row, line)| {
        for px in 0..w {
            let c = if row < map {
                let at = |i: usize| (i as f32 + 0.5 - w as f32 * 0.5) * 2040.0 / w as f32;
                look(at(px), at(row), 1200.0)
            } else if row < map + 4 {
                [0.0; 3]
            } else {
                let u = (px as f32 + 0.5 - w as f32 * 0.5) / (w as f32 * 0.5) * 0.9;
                let v = (high as f32 * 0.62 - (row - map - 4) as f32) / (w as f32 * 0.5) * 0.9;
                let d = [fx - fz * u, v, fz + fx * u];
                let sky = [0, 1, 2].map(|k| {
                    let t = (v * 1.6).clamp(0.0, 1.0);
                    r.looks.haze[k] * (1.0 - t) + r.looks.sky_top[k] * t
                });
                let mut t = 0.5f32;
                let mut hit = None;
                while t < 2500.0 {
                    let p = [eye[0] + d[0] * t, eye[1] + d[1] * t, eye[2] + d[2] * t];
                    if p[0].abs() > edge || p[2].abs() > edge {
                        break;
                    }
                    let ground = h.sample_world(p[0], p[2]);
                    let ground = zone.water.at(h, p[0], p[2]).map_or(ground, |b| b.level);
                    if p[1] < ground {
                        hit = Some(p);
                        break;
                    }
                    t += ((p[1] - ground) * 0.35).max(0.1 + t * 0.003);
                }
                match hit {
                    Some(p) => {
                        let fog = 1.0 - (-t * r.looks.fog_scale * r.looks.clear / 1100.0).exp();
                        let c = look(p[0], p[2], t);
                        [0, 1, 2].map(|k| c[k] + (r.looks.haze[k] - c[k]) * fog)
                    }
                    None => sky,
                }
            };
            line[px * 3..px * 3 + 3].copy_from_slice(&byte(c));
        }
    });
    out
}

/// Pictures side by side, in rows.
pub fn sheet(path: &str, pictures: &[Vec<u8>], columns: usize, gap: usize) {
    let rows = pictures.len().div_ceil(columns);
    let (w, h) = (columns * (SIZE.0 + gap), rows * (SIZE.1 + gap));
    let mut out = vec![255u8; w * h * 3];
    for (i, p) in pictures.iter().enumerate() {
        let (x0, y0) = (i % columns * (SIZE.0 + gap), i / columns * (SIZE.1 + gap));
        for y in 0..SIZE.1 {
            let to = ((y0 + y) * w + x0) * 3;
            out[to..to + SIZE.0 * 3].copy_from_slice(&p[y * SIZE.0 * 3..(y + 1) * SIZE.0 * 3]);
        }
    }
    image::save_buffer(path, &out, w as u32, h as u32, image::ColorType::Rgb8).unwrap();
}
